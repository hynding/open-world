//! Yards where dirt bikes, kayaks, golf carts, jets and heavy helicopters wait for whoever
//! wants one.
//!
//! They stand side by side and are put out when a player comes near. Whoever likes takes one
//! and leaves it where they like: once everybody has gone from it, it is back at its yard.

use super::PlayServer;
use super::craft::{Craft, Worked};
use super::machines::linear;
use super::open_ground::Room;
use crate::ServerContext;
use ow_character::heading_vector;
use ow_flight::{HelicopterMake, PlaneMake};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Vec3};
use ow_port_physics::BodyId;
use ow_props::Prop;
use ow_session::{NetId, PrimitiveShape};
use ow_vehicles::{Bike, CAR_CARRIER_PAINTS, GOLF_CART_PAINTS, MachineKind, Paddleboard};

/// How near a player comes before what waits in a yard is put out, in metres.
const PUT_OUT_WITHIN_M: f64 = 250.0;
/// How far everybody has gone before what was left goes back, in metres.
const GOES_BACK_BEYOND_M: f64 = 350.0;
/// The same for what is seen from far across an airfield, in metres.
const LARGE_WITHIN_M: f64 = 600.0;
const LARGE_BEYOND_M: f64 = 800.0;
/// How often the yards are looked at, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;
/// The most that wait in one yard.
const MOST: u32 = 8;
/// How far golf carts stand from trees, walls and roads beside their row, in metres.
const CART_CLEAR_M: f64 = 1.0;
/// How much room there is around the middle of a row of car carriers at least, in metres.
const CARRIER_CLEAR_M: f64 = 4.8;
/// Nothing is put out this near to the middle of a car that stands there, in metres.
const CAR_CLEAR_M: f64 = 3.8;
/// The least water there is under a kayak that waits, in metres, and how far out from the
/// place of its yard such water is looked for and in what steps, in metres.
const KAYAK_NEEDS_M: f64 = 0.8;
const LOOKS_OUT_M: f64 = 240.0;
const LOOKS_EVERY_M: f64 = 8.0;

/// What waits in a yard of machines, side by side, and what lies before them: what it is, how
/// heavy in kilograms, and its colour as sRGB.
const MACHINES: [MachineKind; 3] = [
    MachineKind::Forklift,
    MachineKind::PalletTruck,
    MachineKind::Digger,
];
const LOADS: [(Prop, f64, [u8; 3]); 3] = [
    (Prop::BrickStack, 900.0, [179, 111, 85]),
    (Prop::CementBags, 800.0, [173, 173, 170]),
    (Prop::TimberStack, 550.0, [188, 153, 111]),
];
/// How far ahead of the machines that lies, and how far apart, in metres.
const LOADS_AHEAD_M: f64 = 7.0;
const LOADS_APART_M: f64 = 3.4;

/// What waits in a yard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum YardKind {
    /// Dirt bikes, by a trail.
    DirtBikes,
    /// Kayaks, on the water.
    Kayaks,
    /// Golf carts, by a course.
    GolfCarts,
    /// Jets, on an airfield.
    Jets,
    /// Heavy helicopters, on an airfield.
    HeavyHelicopters,
    /// A forklift, a pallet truck and a small digger, and before each something to lift.
    Machines,
    /// Car carriers, beside one another.
    CarCarriers,
}

/// How far everybody has gone from something that was left before it goes back, in metres.
fn beyond_m(craft: &Craft) -> f64 {
    let is_large = matches!(craft, Craft::Plane { .. } | Craft::Helicopter { .. });
    if is_large {
        LARGE_BEYOND_M
    } else {
        GOES_BACK_BEYOND_M
    }
}

impl YardKind {
    /// How far apart they stand, from middle to middle, in metres.
    fn apart_m(self) -> f64 {
        match self {
            Self::DirtBikes => 1.5,
            Self::Kayaks => 2.2,
            Self::GolfCarts => 2.4,
            Self::Jets => 19.0,
            Self::HeavyHelicopters => 24.0,
            Self::Machines => 3.4,
            Self::CarCarriers => 4.0,
        }
    }

    /// Whether it is so large that it is seen from far, and stands on an airfield.
    fn is_large(self) -> bool {
        matches!(self, Self::Jets | Self::HeavyHelicopters)
    }

    /// How near a player comes before it is put out, and how far all have gone before it goes
    /// back, in metres.
    fn is_out_within_m(self) -> (f64, f64) {
        if self.is_large() {
            (LARGE_WITHIN_M, LARGE_BEYOND_M)
        } else {
            (PUT_OUT_WITHIN_M, GOES_BACK_BEYOND_M)
        }
    }
}

/// A place where vehicles wait, side by side.
#[derive(Debug, Clone, PartialEq)]
pub struct Yard {
    /// What it is called.
    pub name: String,
    /// What waits there.
    pub kind: YardKind,
    /// The middle of the row they stand in. Its height is not used: they stand on the
    /// ground there. Golf carts stand on the nearest level ground with room for them. Kayaks lie on the first water ahead of it that is deep enough.
    pub place: Geodetic,
    /// The compass direction they face, in radians.
    pub heading_rad: f64,
    /// How many wait there.
    pub count: u32,
}

/// What has been put out.
#[derive(Default)]
pub(super) struct Yards {
    /// Which of the yards have theirs out.
    out: Vec<bool>,
    /// Everything that came from a yard and is in the world.
    theirs: Vec<NetId>,
    /// What lies in a yard to be lifted, by the number of the yard.
    loads: Vec<(usize, BodyId)>,
}

impl Yards {
    /// Whether something came from a yard, and goes back there.
    pub(super) fn owns(&self, vehicle: NetId) -> bool {
        self.theirs.contains(&vehicle)
    }
}

/// How many vehicles from yards are in the world, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct YardWatch {
    /// How many are out.
    pub out: usize,
}

impl PlayServer {
    /// Puts vehicles out in the yards that players come near, and takes back those that have
    /// been left behind.
    pub(super) fn step_yards(&mut self, context: &mut ServerContext<'_>) {
        if self.config.yards.is_empty()
            || !context.clock.tick().0.is_multiple_of(LOOKED_AT_EVERY_TICKS)
            || !self.world_spawned
            || self.scenario_brings_its_own()
        {
            return;
        }
        self.take_yards_back(context);
        self.fill_yards(context);
        let out = self.yards.theirs.len();
        context.world.insert_resource(YardWatch { out });
    }

    fn take_yards_back(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let is_left = |at: DVec3, beyond_m: f64| {
            watchers
                .iter()
                .all(|watcher| watcher.distance(at) > beyond_m)
        };
        // From the last on, so that the numbers of those to come stay.
        for index in (0..self.crafts.len()).rev() {
            if self.crafts.get(index).is_some_and(|unit| {
                self.yards.owns(unit.net_id)
                    && unit.rider.is_none()
                    && is_left(unit.place.to_ecef(), beyond_m(&unit.craft))
            }) {
                self.send_off_craft(index, context);
            }
        }
        for index in 0..self.cars.len() {
            if self.cars.get(index).is_some_and(|unit| {
                !unit.gone
                    && self.yards.owns(unit.net_id)
                    && unit.driver.is_none()
                    && !self.is_hitched_behind(unit)
                    && is_left(unit.place.to_ecef(), GOES_BACK_BEYOND_M)
            }) {
                self.send_off_car(index, context);
            }
        }
        let (crafts, cars) = (&self.crafts, &self.cars);
        self.yards.theirs.retain(|id| {
            crafts.iter().any(|unit| unit.net_id == *id)
                || cars.iter().any(|unit| !unit.gone && unit.net_id == *id)
        });
        for (yard, out) in self.config.yards.iter().zip(&mut self.yards.out) {
            *out = *out && !is_left(yard.place.to_ecef(), yard.kind.is_out_within_m().1);
        }
        let out = &self.yards.out;
        let (stay, go): (Vec<_>, Vec<_>) = std::mem::take(&mut self.yards.loads)
            .into_iter()
            .partition(|(yard, _)| out.get(*yard).copied().unwrap_or(false));
        self.yards.loads = stay;
        for (_, body) in go {
            self.take_load_away(body, context);
        }
    }

    fn fill_yards(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        self.yards.out.resize(self.config.yards.len(), false);
        for index in 0..self.config.yards.len() {
            let Some(yard) = self.config.yards.get(index) else {
                continue;
            };
            let at = yard.place;
            let middle = at.to_ecef();
            let is_near =
                |watcher: &DVec3| watcher.distance(middle) < yard.kind.is_out_within_m().0;
            let is_out = self.yards.out.get(index).copied().unwrap_or(true);
            let is_wanted = match yard.kind {
                YardKind::Kayaks => self.gear.kayak.present >= 0.5,
                YardKind::HeavyHelicopters => self.gear.helicopter.present >= 0.5,
                YardKind::Machines => self.gear.machine.enabled >= 0.5,
                YardKind::CarCarriers => self.hitches.rules.enabled >= 0.5,
                YardKind::DirtBikes | YardKind::GolfCarts | YardKind::Jets => true,
            };
            if is_out
                || !is_wanted
                || !watchers.iter().any(is_near)
                || !self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
            {
                continue;
            }
            let yard = yard.clone();
            // A car that is put down in a tree or on a steep slope does not stay where it is.
            let half_row_m = f64::from(yard.count.min(MOST)) * 0.5 * yard.kind.apart_m();
            let room = match yard.kind {
                YardKind::GolfCarts => self.room_near(at, half_row_m + CART_CLEAR_M),
                YardKind::CarCarriers => self.room_near(at, half_row_m.max(CARRIER_CLEAR_M)),
                YardKind::Machines => self.room_near(at, half_row_m.max(LOADS_AHEAD_M)),
                _ => Room::At(at),
            };
            if room == Room::Unknown {
                continue;
            }
            if let Some(out) = self.yards.out.get_mut(index) {
                *out = true;
            }
            let at = match (yard.kind, room) {
                (YardKind::Kayaks, _) => self.afloat_from(&yard),
                (_, Room::At(at)) => Some(at),
                (_, Room::Unknown | Room::Nowhere) => None,
            };
            let Some(at) = at else { continue };
            let frame = LocalFrame::at(at);
            let aside = heading_vector(yard.heading_rad + std::f64::consts::FRAC_PI_2);
            let count = yard.count.min(MOST);
            if yard.kind == YardKind::Machines {
                self.lay_loads(index, &yard, &frame, context);
            }
            let cars: Vec<DVec3> = self.car_spots().map(|at| at.to_ecef()).collect();
            for number in 0..count {
                let along_m =
                    (f64::from(number) - f64::from(count.max(1) - 1) * 0.5) * yard.kind.apart_m();
                let spot = Geodetic::from_ecef(frame.to_world(aside * along_m));
                let here = spot.to_ecef();
                let is_taken = cars.iter().any(|car| car.distance(here) < CAR_CLEAR_M)
                    || yard.kind.is_large()
                        && self
                            .crafts
                            .iter()
                            .any(|unit| unit.place.to_ecef().distance(here) < yard.kind.apart_m());
                if is_taken {
                    continue;
                }
                if let Some(id) = self.put_out(&yard, spot, number as usize, context) {
                    self.yards.theirs.push(id);
                }
            }
        }
    }

    /// Lays what is to be lifted before the machines of a yard: pallets of bricks and of
    /// cement, and a crate on a pallet.
    fn lay_loads(
        &mut self,
        number: usize,
        yard: &Yard,
        frame: &LocalFrame,
        context: &mut ServerContext<'_>,
    ) {
        let ahead = heading_vector(yard.heading_rad);
        let aside = heading_vector(yard.heading_rad + std::f64::consts::FRAC_PI_2);
        for (place, (model, mass_kg, color)) in (0_u32..).zip(LOADS) {
            let along_m = (f64::from(place) - 1.0) * LOADS_APART_M;
            let out = ahead * LOADS_AHEAD_M + aside * along_m;
            let spot = Geodetic::from_ecef(frame.to_world(out));
            let Some(height_m) = self.ground.height_m(spot.latitude_rad, spot.longitude_rad) else {
                continue;
            };
            let foot = Geodetic { height_m, ..spot };
            let look = (PrimitiveShape::Prop(model), linear(color));
            let size_m = model.size_m();
            let at = (foot, yard.heading_rad);
            let load = self.put_load(look, size_m, mass_kg, at, context);
            self.yards.loads.extend(load.map(|body| (number, body)));
        }
    }

    /// The first place ahead of a yard where a kayak floats.
    fn afloat_from(&self, yard: &Yard) -> Option<Geodetic> {
        let frame = LocalFrame::at(yard.place);
        let ahead = heading_vector(yard.heading_rad);
        let deep_m = self.config.ocean.level_m() - KAYAK_NEEDS_M;
        (0..=(LOOKS_OUT_M / LOOKS_EVERY_M) as u32)
            .map(|step| {
                let out_m = f64::from(step) * LOOKS_EVERY_M;
                Geodetic::from_ecef(frame.to_world(ahead * out_m))
            })
            .find(|at| {
                let ground = self.ground.height_m(at.latitude_rad, at.longitude_rad);
                ground.is_some_and(|ground_m| ground_m < deep_m)
            })
    }

    /// Puts number `number` of what waits in a yard at a place. Gives the name it is known by.
    fn put_out(
        &mut self,
        yard: &Yard,
        spot: Geodetic,
        number: usize,
        context: &mut ServerContext<'_>,
    ) -> Option<NetId> {
        let ground_m = (self.ground).height_m(spot.latitude_rad, spot.longitude_rad)?;
        let craft = match yard.kind {
            YardKind::DirtBikes => Craft::DirtBike(Bike::new(yard.heading_rad)),
            YardKind::Machines => {
                let kind = MACHINES.get(number % MACHINES.len())?;
                Craft::Machine(Worked::at_rest(*kind, yard.heading_rad, 0.0))
            }
            YardKind::Kayaks => {
                let sea_m = self.config.ocean.level_m();
                Craft::Kayak(Paddleboard::new(DVec3::Y * sea_m, yard.heading_rad))
            }
            YardKind::Jets | YardKind::HeavyHelicopters => {
                let (on_wheels, made): (f64, fn(f64, f64) -> Craft) = if yard.kind == YardKind::Jets
                {
                    (self.gear.jet.gear_height_m, |height_m, heading_rad| {
                        Craft::parked_plane(PlaneMake::Jet, height_m, heading_rad)
                    })
                } else {
                    let stands_m = self.gear.heavy_helicopter.gear_height_m;
                    (stands_m, |height_m, heading_rad| {
                        Craft::parked_helicopter(HelicopterMake::Heavy, height_m, heading_rad)
                    })
                };
                made(ground_m + on_wheels, yard.heading_rad)
            }
            YardKind::GolfCarts | YardKind::CarCarriers => {
                let paints = if yard.kind == YardKind::GolfCarts {
                    GOLF_CART_PAINTS
                } else {
                    CAR_CARRIER_PAINTS
                };
                let [r, g, b] = *paints.get(number % paints.len())?;
                let heading_rad = yard.heading_rad;
                let paint = [r, g, b, 1.0];
                let index = self.put_car(spot, None, heading_rad, 1.0, paint, context)?;
                // Whatever the number stood for before has nothing to do with this.
                self.car_put_down_going(index, Vec3::ZERO);
                return self.cars.get(index).map(|unit| unit.net_id);
            }
        };
        let height_m = match yard.kind {
            YardKind::Kayaks => self.config.ocean.level_m() + craft.stands_m(&self.gear),
            _ => ground_m + craft.stands_m(&self.gear),
        };
        let place = Geodetic { height_m, ..spot };
        let index = self.add_craft(context, craft, place, yard.heading_rad);
        self.crafts.get(index).map(|unit| unit.net_id)
    }
}
