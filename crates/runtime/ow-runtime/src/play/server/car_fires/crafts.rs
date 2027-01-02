//! What a fire does to motorcycles, boats and aircraft. It comes and goes as on a car; what is
//! different is where the engine sits, that one in the air or at sea leaves no pool, and that
//! a boat goes down in the end and another lies where it was moored.

use super::{Hull, PlayServer, SOOT_STEP, charred};
use crate::ServerContext;
use crate::play::server::craft::{Craft, CraftUnit, GearRules};
use crate::play::server::noise::is_said_anew;
use ow_destruction::{CarFireRules, Flaming};
use ow_entity::World;
use ow_flight::{HelicopterMake, PlaneMake};
use ow_geo::Geodetic;
use ow_math::{DVec3, Quat, Transform};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId};
use ow_sound::NoiseKind;

/// How deep the middle of a boat is when nothing of it is to be seen any more, in metres.
const GONE_DEPTH_M: f64 = 2.2;
/// How deep one lies that has taken in water, in metres, and how far over, to the stern and to
/// one side, in radians.
const LIES_LOW_M: f64 = 0.55;
const LIES_LOW_RAD: (f32, f32) = (0.1, 0.2);
/// How far under the sea something that is no boat has to be for the sea to put it out, in
/// metres.
const PUT_OUT_DEPTH_M: f64 = 0.4;

/// How a motorcycle, a boat or an aircraft of this kind burns. Nothing for what has no engine
/// that could.
fn flaming(craft: &Craft) -> Option<Flaming> {
    Some(match craft {
        Craft::Bike(_) | Craft::DirtBike(_) => Flaming::MOTORCYCLE,
        Craft::Boat(_) => Flaming::BOAT,
        Craft::JetSki(_) => Flaming::JET_SKI,
        Craft::Plane { make, .. } => match make {
            PlaneMake::Light | PlaneMake::Seaplane => Flaming::AEROPLANE,
            PlaneMake::Jet => Flaming::JET,
        },
        Craft::Helicopter { make, .. } => match make {
            HelicopterMake::Light => Flaming::HELICOPTER,
            HelicopterMake::Heavy => Flaming::HEAVY_HELICOPTER,
        },
        _ => return None,
    })
}

/// Half the width and half the length of its body, without wings and rotors, in metres.
fn half_m(craft: &Craft, gear: &GearRules) -> (f64, f64) {
    let (wide_m, long_m) = match craft {
        Craft::Bike(_) | Craft::DirtBike(_) => (gear.bike.width_m, gear.bike.length_m),
        Craft::Plane { make, .. } => {
            let long_m = gear.plane_of(*make).length_m;
            (long_m * 0.16, long_m)
        }
        Craft::Helicopter { make, .. } => {
            let rules = gear.helicopter_of(*make);
            (rules.width_m, rules.length_m)
        }
        _ => craft.hull_size_m(gear).unwrap_or((1.0, 1.0)),
    };
    (wide_m * 0.5, long_m * 0.5)
}

/// Whether it can go under.
fn floats(craft: &Craft) -> bool {
    matches!(craft, Craft::Boat(_) | Craft::JetSki(_))
}

impl PlayServer {
    /// One of these as a fire sees it, if it could burn at all.
    pub(super) fn craft_hull(&self, unit: &CraftUnit) -> Option<Hull> {
        if self.car_fires.rules.crafts < 0.5 {
            return None;
        }
        let flaming = flaming(&unit.craft)?;
        let under_m = unit.craft.stands_m(&self.gear);
        let is_up = matches!(
            unit.craft,
            Craft::Plane {
                on_ground: false,
                ..
            } | Craft::Helicopter {
                on_ground: false,
                ..
            }
        );
        Some(Hull {
            place: Geodetic {
                height_m: unit.place.height_m - under_m,
                ..unit.place
            },
            heading_rad: unit.craft.heading_rad(),
            half_m: half_m(&unit.craft, &self.gear),
            speed_m_s: unit.craft.velocity().length(),
            is_electric: false,
            fuel: unit.fuel,
            has_driver: false,
            flaming,
            on_land: !is_up && !floats(&unit.craft) && !self.is_awash(unit.place),
        })
    }

    /// Whether a place lies under the sea.
    fn is_awash(&self, place: Geodetic) -> bool {
        place.height_m < self.config.ocean.level_m() - PUT_OUT_DEPTH_M
    }

    /// Puts out what has gone into the sea, which a boat does not by lying on it.
    pub(super) fn sea_puts_crafts_out(&mut self) {
        let wet: Vec<NetId> = self
            .crafts
            .iter()
            .filter(|unit| !floats(&unit.craft) && self.is_awash(unit.place))
            .map(|unit| unit.net_id)
            .collect();
        for number in self.car_fires.alight_among(&wet) {
            self.car_fires.put_out(number);
        }
    }

    /// Whether what somebody rides or flies smokes or burns.
    pub(in crate::play::server) fn is_craft_alight(&self, unit: &CraftUnit) -> bool {
        !self.car_fires.alight_among(&[unit.net_id]).is_empty()
    }

    /// Rings the bell in the cockpit of whoever flies something that burns, about once a second.
    pub(super) fn warn_of_fire(&mut self, tick: u64) {
        if !is_said_anew(tick) || self.car_fires.cases.is_empty() {
            return;
        }
        for unit in &self.crafts {
            let flies = matches!(unit.craft, Craft::Plane { .. } | Craft::Helicopter { .. });
            if flies && unit.rider.is_some() && self.is_craft_alight(unit) {
                let at = unit.place.to_ecef();
                self.noise.make(NoiseKind::FireWarning, at, 0.0);
            }
        }
    }

    /// Takes the strength of one that burns and blackens it: `spread` of it burns, and `black`
    /// of its paint is gone, both 0 to 1.
    pub(super) fn burn_craft(&mut self, id: NetId, (spread, black): (f64, f64), world: &mut World) {
        let Some(unit) = self.crafts.iter_mut().find(|unit| unit.net_id == id) else {
            return;
        };
        unit.wear.health = unit.wear.health.min(1.0 - spread).max(0.0);
        if spread >= 0.5
            && let Craft::Plane { wrecked, .. } | Craft::Helicopter { wrecked, .. } =
                &mut unit.craft
        {
            // It coughs once more and is still.
            if !*wrecked {
                self.noise
                    .make(NoiseKind::Sputter, unit.place.to_ecef(), 0.0);
            }
            *wrecked = true;
        }
        if black < SOOT_STEP {
            return;
        }
        if let Some(Appearance::Figure { color, .. }) = world.get_mut::<Appearance>(unit.entity) {
            let paint = *unit.painted.get_or_insert(*color);
            let burnt = charred(paint, black);
            if *color != burnt {
                *color = burnt;
            }
        }
    }

    /// Has one that was put out as a boat which took in water lie low.
    pub(in crate::play::server) fn swamp_craft(&mut self, index: usize) {
        if let Some(unit) = self.crafts.get_mut(index) {
            (unit.sunk_m, unit.lies_low) = (Some(LIES_LOW_M), true);
        }
    }

    /// Lets boats that are burnt out go down, and puts another where each was moored.
    pub(super) fn sink_burnt_boats(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let sinks_s = self.car_fires.rules.sinks_s.max(0.1);
        let mut gone = None;
        for (index, unit) in self.crafts.iter_mut().enumerate() {
            let Some(deep_m) = &mut unit.sunk_m else {
                continue;
            };
            if !unit.lies_low {
                *deep_m += GONE_DEPTH_M * dt / sinks_s;
            }
            if *deep_m >= GONE_DEPTH_M {
                gone = Some(index);
            } else if let Some(shown) = context.world.get_mut::<Transform>(unit.entity) {
                // Nobody rides it any more, and it is set on the water anew each tick.
                let up = ow_geo::LocalFrame::at(unit.place).up;
                let under: DVec3 = up * *deep_m;
                shown.translation -= under;
                if unit.lies_low {
                    // The water in it has run to one side and to the stern.
                    shown.rotation = shown.rotation
                        * Quat::from_rotation_x(LIES_LOW_RAD.0)
                        * Quat::from_rotation_z(LIES_LOW_RAD.1);
                }
            }
        }
        let Some(index) = gone else {
            return;
        };
        let Some((craft, (place, heading_rad))) =
            self.crafts.get(index).map(|unit| (unit.craft, unit.moored))
        else {
            return;
        };
        self.car_fires.watch.sunk += 1;
        self.send_off_craft(index, context);
        self.add_craft(
            context,
            craft.moored_anew(place, heading_rad),
            place,
            heading_rad,
        );
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a burnt boat has gone down");
    }

    /// Has one that is burnt out begin to go down, if it lies on the sea. Whoever is on it is
    /// in the water.
    pub(super) fn burnt_craft_sinks(&mut self, id: NetId) {
        let index = self.crafts.iter().position(|unit| unit.net_id == id);
        let Some((index, unit)) = index.and_then(|at| Some((at, self.crafts.get_mut(at)?))) else {
            return;
        };
        if !floats(&unit.craft) {
            return;
        }
        unit.sunk_m = Some(0.0);
        let for_s = self.car_fires.rules.sinks_s.clamp(1.0, 600.0).ceil() as u32;
        let at = unit.place.to_ecef();
        self.noise.goes_on(NoiseKind::HullSinks, at, 0, for_s);
        if let Some(peer) = unit.rider {
            self.helm_put_out(peer, index);
        }
        self.all_put_out(id);
    }
}

/// The chance that a blow on one of these lights it: a wrecked aircraft burns sooner than a
/// motorcycle that fell.
pub(super) fn lights_a_blow(rules: &CarFireRules, hull: &Hull) -> f64 {
    let flies = hull.flaming.flies;
    if flies {
        rules.aircraft_lights_a_blow
    } else {
        rules.lights_a_blow
    }
}
