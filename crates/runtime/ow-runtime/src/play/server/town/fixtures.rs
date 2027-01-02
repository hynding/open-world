//! What opens, runs and is lain down on in the houses that players own.
//!
//! A house whose front door stands open has a garage to drive into where there is room for one,
//! doors between some of its rooms, taps and a bed. The doors are hung here, each a thing of its
//! own that moves, for the walls of a house are remade only when its record changes. The door of
//! a garage opens by itself for a car of whoever owns the house, and shuts behind them.

use super::bay_doors::Bays;
use super::flats::HomeKey;
use super::property::door_of_home;
use super::sleep::Bed;
use super::{REACH_HEIGHT_M, apart};
use crate::dates::clock_text;
use crate::play::server::offered::{BED_M, Sight, TAP_M};
use crate::play::server::{CAR_REACH_M, PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_built::{
    BuiltTile, DoorPart, HomeParts, Spot, TapKind, TapPart, home_parts, open_flats, with_hall,
};
use ow_character::{AT_EASE_C, Mode};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

/// How often the houses are looked through for what to hang, in ticks.
const LOOK_EVERY_TICKS: u64 = 10;
/// How long a garage door and a door between two rooms take to open, in seconds.
const GARAGE_OPENS_IN_S: f64 = 3.0;
const DOOR_OPENS_IN_S: f64 = 0.6;
/// How far a door between two rooms swings, in radians.
const SWINGS_RAD: f64 = 1.53;
/// How much higher and further in than its doorway a garage door lies once it is open, in metres.
const LIES_OVER_M: f64 = 0.12;
/// How thick the doors are to whoever walks into them, in metres.
const GARAGE_THICK_M: f64 = 0.1;
const DOOR_THICK_M: f64 = 0.08;
/// A garage door opens for a car or a motorcycle of whoever owns the house that is this near and no faster, in
/// metres and metres a second, and shuts once none of them is within the second distance.
const OPENS_WITHIN_M: f64 = 11.0;
const OPENS_BELOW_M_S: f32 = 9.0;
const SHUTS_BEYOND_M: f64 = 15.0;
/// How far from the doorway of a garage a car and somebody on foot keep its door from shutting,
/// in metres.
const CAR_IN_WAY_M: f64 = 2.9;
const PERSON_IN_WAY_M: f64 = 0.7;
/// How far from a garage door and from anything else somebody is who works it, in metres.
const GARAGE_REACH_M: f64 = 1.9;
const REACH_M: f64 = 1.25;
/// How much nearer what somebody looks at counts than what is at their back, in metres.
const LOOKS_AT_M: f64 = 0.6;
/// How near a door somebody opens it who goes through the rooms, in metres.
const OFFICERS_OPEN_M: f64 = 1.1;
/// How far up and down somebody reaches, in metres: not to the floor above.
const REACH_UP_M: f64 = 1.2;
/// How long water runs before the tap is shut again, in seconds.
const RUNS_FOR_S: f64 = 20.0;
/// How far down a bed from its middle the feet of whoever lies there are, how far to a side they
/// lie, which leaves room for another, and how far they sink in, in metres.
const FEET_M: f64 = 0.86;
const LIES_ASIDE_M: f64 = 0.36;
const SINKS_IN_M: f64 = 0.1;
/// The colour of running water, as linear red, green, blue and alpha.
const WATER: [f32; 4] = [0.5, 0.7, 0.85, 1.0];
/// How far into a garage and beside its doorway the ground it covers goes, in metres.
const GARAGE_DEEP_M: f64 = 5.9;
const GARAGE_ASIDE_M: f64 = 0.4;
/// How far under its floor something is that is lifted onto it, in metres.
const UNDER_FLOOR_M: f64 = 2.0;
/// For how many looks after a garage has become a room what stood there is lifted onto its
/// floor: the walls and floors change a moment after the record does.
const LIFTS_FOR_LOOKS: u32 = 12;

/// What there is to hear, see and count of the doors and taps, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FixtureWatch {
    /// The garage doors: where the middle of the foot of each is, the compass direction it looks
    /// in radians, and how far open it stands, 0 to 1.
    pub garages: Vec<(Geodetic, f64, f64)>,
    /// The doors between rooms, in the same way.
    pub doors: Vec<(Geodetic, f64, f64)>,
    /// Where somebody stands to open each tap, and whether it runs.
    pub taps: Vec<(Geodetic, bool)>,
    /// Where somebody stands beside each bed.
    pub beds: Vec<Geodetic>,
}

/// How a door moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Swing {
    /// Up under the ceiling.
    Up,
    /// Away from whoever pushes it out of a garage, about its left edge.
    Ahead,
    /// The other way about the same edge.
    Back,
}

/// A door that hangs in a house.
pub(super) struct Leaf {
    pub(super) part: DoorPart,
    frame: LocalFrame,
    swing: Swing,
    /// How far open it stands and is to stand, 0 to 1.
    pub(super) open: f64,
    pub(super) wanted: f64,
    pub(super) entity: Entity,
    body: Option<BodyId>,
}

/// The way ahead of a compass direction and the way to its right, east, up and south.
fn ways(heading_rad: f64) -> (DVec3, DVec3) {
    let (sin, cos) = heading_rad.sin_cos();
    (DVec3::new(sin, 0.0, -cos), DVec3::new(cos, 0.0, sin))
}

impl Leaf {
    /// Where the middle of the door is, and how it is turned.
    fn pose(&self) -> Transform {
        let (wide_m, high_m) = self.part.size_m;
        let (out, right) = ways(self.part.shut.heading_rad);
        let upright = DQuat::from_rotation_y(-self.part.shut.heading_rad);
        let (middle, turned) = match self.swing {
            Swing::Up => {
                let angle = self.open * FRAC_PI_2;
                let (sin, cos) = angle.sin_cos();
                let in_m = sin * (high_m * 0.5 + LIES_OVER_M);
                let up_m = high_m * (1.0 - cos * 0.5) + sin * LIES_OVER_M;
                (-out * in_m + DVec3::Y * up_m, DQuat::from_rotation_x(angle))
            }
            Swing::Ahead | Swing::Back => {
                let way = if self.swing == Swing::Ahead {
                    1.0
                } else {
                    -1.0
                };
                let angle = way * self.open * SWINGS_RAD;
                let (sin, cos) = angle.sin_cos();
                let hinge = -right * (wide_m * 0.5);
                let leaf = (right * cos + out * sin) * (wide_m * 0.5);
                (
                    hinge + leaf + DVec3::Y * (high_m * 0.5),
                    DQuat::from_rotation_y(angle),
                )
            }
        };
        let orientation = self.frame.orientation();
        Transform::from_translation(self.frame.origin + orientation * middle)
            .with_rotation((orientation * upright * turned).as_quat())
    }

    /// Whether it has stopped, open or shut.
    fn is_still(&self) -> bool {
        self.open == self.wanted
    }

    /// Whether whoever walks into it as it stands is held up.
    fn is_solid(&self) -> bool {
        self.is_still() && (self.swing != Swing::Up || self.open < 0.5)
    }

    fn step(&mut self, dt: f64) {
        let takes_s = if self.swing == Swing::Up {
            GARAGE_OPENS_IN_S
        } else {
            DOOR_OPENS_IN_S
        };
        let most = dt / takes_s;
        self.open += (self.wanted - self.open).clamp(-most, most);
    }

    /// How far a place is from its doorway: to its right, up from its foot and out, in metres.
    fn off_foot(&self, at: DVec3) -> (f64, f64, f64) {
        let local = self.frame.to_local(at);
        let (out, right) = ways(self.part.shut.heading_rad);
        (local.dot(right), local.y, local.dot(out))
    }

    /// How far from it somebody is, in metres, or `None` where they cannot reach it. A door that
    /// stands open is reached at its doorway.
    pub(super) fn away_m(&self, at: DVec3) -> Option<f64> {
        let (right_m, up_m, out_m) = self.off_foot(at);
        let beside_m = (right_m.abs() - self.part.size_m.0 * 0.5).max(0.0);
        let away_m = beside_m.hypot(out_m);
        let reach_m = if self.swing == Swing::Up {
            GARAGE_REACH_M
        } else {
            REACH_M
        };
        (away_m <= reach_m && up_m.abs() <= REACH_UP_M).then_some(away_m)
    }

    /// Whether a place is on its inner side.
    pub(super) fn is_behind(&self, at: DVec3) -> bool {
        self.off_foot(at).2 < 0.0
    }

    /// Whether somebody on foot stands where it is while it is as far open as it is to be.
    pub(super) fn would_hit(&self, at: DVec3) -> bool {
        let (right_m, up_m, out_m) = self.off_foot(at);
        let half_m = self.part.size_m.0 * 0.5;
        if up_m.abs() > REACH_UP_M {
            return false;
        }
        if self.swing == Swing::Up || self.wanted < 0.5 {
            return right_m.abs() < half_m + PERSON_IN_WAY_M && out_m.abs() < PERSON_IN_WAY_M;
        }
        let ahead_m = if self.swing == Swing::Ahead {
            out_m
        } else {
            -out_m
        };
        (right_m + half_m).abs() < PERSON_IN_WAY_M * 0.6
            && (-0.2..half_m * 2.0 + 0.3).contains(&ahead_m)
    }

    fn make_solid(&mut self, physics: &mut dyn PhysicsPort) {
        if self.body.is_some() || !physics.capabilities().collisions {
            return;
        }
        let (wide_m, high_m) = self.part.size_m;
        let thick_m = if self.swing == Swing::Up {
            GARAGE_THICK_M
        } else {
            DOOR_THICK_M
        };
        let half = DVec3::new(wide_m, high_m, thick_m) * 0.5;
        let leaf = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: half.as_vec3(),
        });
        let Ok(body) = physics.create_body(BodyDesc::new(BodyKind::Static, self.pose())) else {
            return;
        };
        if physics.add_collider(body, leaf).is_err() {
            let _ = physics.remove_body(body);
            return;
        }
        self.body = Some(body);
    }

    fn give_way(&mut self, physics: &mut dyn PhysicsPort) {
        if let Some(body) = self.body.take() {
            let _ = physics.remove_body(body);
        }
    }

    /// Goes on opening or shutting for `dt` seconds, and holds nobody up on the way.
    pub(super) fn moves(&mut self, dt: f64, on_foot: &[DVec3], context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        if !self.is_still() {
            self.give_way(physics);
            self.step(dt);
            if let Some(at) = context.world.get_mut::<Transform>(self.entity) {
                *at = self.pose();
            }
        }
        // Nobody is stuck in a door that comes to rest where they stand.
        if self.is_solid() && self.body.is_none() && !on_foot.iter().any(|at| self.would_hit(*at)) {
            self.make_solid(physics);
        }
    }

    pub(super) fn take_down(mut self, context: &mut ServerContext<'_>) {
        self.give_way(context.ports.physics.as_mut());
        context.world.despawn(self.entity);
    }

    pub(super) fn watched(&self) -> (Geodetic, f64, f64) {
        let place = Geodetic::from_ecef(self.part.shut.at);
        (place, self.part.shut.heading_rad, self.open)
    }
}

/// A tap, and the water that runs from it.
struct Tap {
    part: TapPart,
    /// The water, and the second of play at which it stops.
    runs: Option<(Entity, f64)>,
}

/// What hangs, runs and stands in one house.
struct Fittings {
    /// The record of the house they are of.
    record: u64,
    /// Its front door.
    door: Geodetic,
    garage: Option<Leaf>,
    doors: Vec<Leaf>,
    taps: Vec<Tap>,
    bed: Option<(Spot, DVec3)>,
    looks: u32,
}

/// Everything of the kind in the houses that stand open.
#[derive(Default)]
pub(in crate::play::server) struct Fixtures {
    houses: BTreeMap<HomeKey, Fittings>,
    /// The doors of fire stations.
    pub(in crate::play::server) bays: Bays,
    ticks: u64,
}

impl Fixtures {
    /// Has the fixtures of the houses that were put into a tile be hung anew: another may have
    /// the number of one that was taken out.
    pub(in crate::play::server) fn forget_added(&mut self, tile: &BuiltTile) {
        let first = ((tile.id, tile.changed.had.0), 0);
        let last = ((tile.id, u32::MAX), u8::MAX);
        for (_, house) in self.houses.range_mut(first..=last) {
            house.record = NO_RECORD;
        }
    }
}

/// A record that no house has.
pub(super) const NO_RECORD: u64 = u64::MAX;

/// One of the things in a house, by its place in the list of those.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Garage,
    Door(usize),
    Tap(usize),
    Bed,
}

impl Fixtures {
    /// Opens the doors between rooms that stand shut before somebody at a place. Returns
    /// whether there was one.
    pub(super) fn opens_for(&mut self, at: Geodetic) -> bool {
        let at = at.to_ecef();
        let houses = self.houses.values_mut();
        let mut is_opened = false;
        for leaf in houses.flat_map(|house| &mut house.doors) {
            if leaf.wanted < 0.5
                && leaf
                    .away_m(at)
                    .is_some_and(|away_m| away_m < OFFICERS_OPEN_M)
            {
                leaf.wanted = 1.0;
                is_opened = true;
            }
        }
        is_opened
    }

    /// What somebody who stands and looks so could open, run or, where the night passes, lie down on, and how far from it
    /// they are, in metres.
    fn near(
        &self,
        place: Geodetic,
        facing_rad: f64,
        has_nights: bool,
    ) -> Option<(HomeKey, Which, f64)> {
        let at = place.to_ecef();
        let frame = LocalFrame::at(place);
        let (ahead, _) = ways(facing_rad);
        // What is looked at comes before what is behind them.
        let counts_as = |away_m: f64, it: DVec3| {
            let to = frame.to_local(it);
            let flat_m = to.x.hypot(to.z).max(1e-3);
            let share = (to.x * ahead.x + to.z * ahead.z) / flat_m;
            away_m + LOOKS_AT_M * (1.0 - share)
        };
        let stood_by = |it: DVec3| {
            let (over_m, up_m) = apart(place, Geodetic::from_ecef(it));
            (over_m <= REACH_M && up_m.abs() <= REACH_UP_M).then_some(over_m)
        };
        self.houses
            .iter()
            .filter(|(_, house)| apart(place, house.door).0 < 40.0)
            .flat_map(|(key, house)| {
                let garage = house.garage.iter().map(|leaf| (Which::Garage, leaf));
                let doors = house.doors.iter().enumerate();
                let doors = doors.map(|(index, leaf)| (Which::Door(index), leaf));
                let leaves = garage.chain(doors).filter_map(move |(which, leaf)| {
                    let away_m = leaf.away_m(at)?;
                    Some((*key, which, counts_as(away_m, leaf.part.shut.at), away_m))
                });
                let taps = house
                    .taps
                    .iter()
                    .enumerate()
                    .filter_map(move |(index, tap)| {
                        let away_m = stood_by(tap.part.before)?;
                        let counts = counts_as(away_m, tap.part.spout.at);
                        Some((*key, Which::Tap(index), counts, away_m))
                    });
                let bed =
                    house
                        .bed
                        .iter()
                        .filter(move |_| has_nights)
                        .filter_map(move |(_, beside)| {
                            let away_m = stood_by(*beside)?;
                            Some((*key, Which::Bed, away_m + LOOKS_AT_M, away_m))
                        });
                leaves.chain(taps).chain(bed)
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(key, which, _, away_m)| (key, which, away_m))
    }
}

/// Where the water of a tap is drawn.
fn water(tap: &TapPart) -> Transform {
    let Spot { at, heading_rad } = tap.spout;
    let middle = Geodetic::from_ecef(at);
    let middle = Geodetic {
        height_m: middle.height_m - tap.falls_m * 0.5,
        ..middle
    };
    PlayServer::person_transform(middle, heading_rad)
}

/// Hangs a door that looks like a prop.
pub(super) fn hang(
    part: DoorPart,
    swing: Swing,
    prop: Prop,
    context: &mut ServerContext<'_>,
) -> Leaf {
    let thick_m = prop.size_m().z;
    let size = Vec3::new(part.size_m.0 as f32, part.size_m.1 as f32, thick_m);
    let foot = Geodetic::from_ecef(part.shut.at);
    let middle = Geodetic {
        height_m: foot.height_m + part.size_m.1 * 0.5,
        ..foot
    };
    let looks = Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size,
        color: part.color,
    };
    let shut = PlayServer::person_transform(middle, part.shut.heading_rad);
    let (entity, _) = spawn_replicated(context.world, shut, looks);
    let mut leaf = Leaf {
        frame: LocalFrame::at_ecef(part.shut.at),
        swing,
        open: 0.0,
        wanted: 0.0,
        entity,
        body: None,
        part,
    };
    leaf.make_solid(context.ports.physics.as_mut());
    leaf
}

/// Where the feet of somebody are who lies in a bed: on this side of its middle, 0 for the left
/// and 1 for the right as they look.
fn feet_in(bed: Spot, side: usize) -> Bed {
    let (ahead, right) = ways(bed.heading_rad);
    let aside_m = if side.is_multiple_of(2) {
        -LIES_ASIDE_M
    } else {
        LIES_ASIDE_M
    };
    let feet = ahead * FEET_M + right * aside_m - DVec3::Y * SINKS_IN_M;
    let feet = LocalFrame::at_ecef(bed.at).to_world(feet);
    Bed::Seen(Geodetic::from_ecef(feet), bed.heading_rad)
}

/// How far the front door is from somebody, in metres, for whether they mean it rather than
/// what else is near: never, from the floor above it.
fn front_door_m(place: Geodetic, door: Geodetic) -> f64 {
    let (flat_m, up_m) = apart(place, door);
    if up_m.abs() <= REACH_HEIGHT_M {
        flat_m
    } else {
        f64::INFINITY
    }
}

impl PlayServer {
    /// The free side of the bed in a home.
    fn bed_of(&self, key: HomeKey) -> Bed {
        let bed = self.fixtures.houses.get(&key).and_then(|house| house.bed);
        let Some((bed, _)) = bed else {
            return Bed::None;
        };
        let is_free = |side: &usize| {
            let there = feet_in(bed, *side);
            let mut sleepers = self.players.values().filter_map(|player| player.asleep);
            !sleepers.any(|asleep| asleep.bed() == there)
        };
        feet_in(bed, (0..2).find(is_free).unwrap_or_default())
    }

    /// The free side of the bed in the home behind a front door.
    pub(super) fn bed_behind(&self, door: Geodetic) -> Bed {
        let mut houses = self.fixtures.houses.iter();
        houses
            .find(|(_, house)| {
                let (over_m, up_m) = apart(house.door, door);
                over_m < 1.0 && up_m.abs() <= REACH_UP_M
            })
            .map_or(Bed::None, |(key, _)| self.bed_of(*key))
    }

    /// Hangs the doors of the houses that have come to stand open and takes down those of the
    /// others, moves the doors, and shuts taps that have run long enough.
    pub(in crate::play::server) fn step_fixtures(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        self.fixtures.ticks += 1;
        if self.fixtures.ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            self.hang_fixtures(context);
            self.hang_bays(context);
            self.drives_home(context);
        }
        self.step_bays(dt, context);
        self.step_shutters(dt, context);
        let seconds = context.clock.simulated_seconds();
        let on_foot = self.on_foot();
        for house in self.fixtures.houses.values_mut() {
            for leaf in house.garage.iter_mut().chain(&mut house.doors) {
                leaf.moves(dt, &on_foot, context);
            }
            for tap in &mut house.taps {
                if let Some((entity, _)) = tap.runs.filter(|(_, until_s)| seconds >= *until_s) {
                    context.world.despawn(entity);
                    tap.runs = None;
                }
            }
        }
    }

    /// Where the players are who do not drive, in Earth-centred metres.
    pub(super) fn on_foot(&self) -> Vec<DVec3> {
        let players = self.players.values();
        players
            .filter(|player| player.driving.is_none())
            .map(|player| player.place.to_ecef())
            .collect()
    }

    fn hang_fixtures(&mut self, context: &mut ServerContext<'_>) {
        let mut stand: BTreeMap<HomeKey, (u64, Geodetic)> = BTreeMap::new();
        for (tile, building, door) in self.houses.all() {
            let record = self.ground.open_record(tile, building);
            let Some(record) = record.filter(|_| !self.ground.has_fallen(tile, building)) else {
                continue;
            };
            let key = (tile, building);
            let Some(flats) = open_flats(record) else {
                stand.insert((key, 0), (record, door));
                continue;
            };
            // A flat that opens or shuts leaves what is in the other as it is.
            for house in self.houses.flats.get(&key).into_iter().flatten() {
                if flats.contains(&house.flat) {
                    let alone = with_hall(record, &[house.flat]);
                    stand.insert(house.home_key(), (alone, house.door));
                }
            }
        }
        let gone: Vec<HomeKey> = self
            .fixtures
            .houses
            .iter()
            .filter(|(key, house)| stand.get(key).is_none_or(|it| it.0 != house.record))
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            let Some(house) = self.fixtures.houses.remove(&key) else {
                continue;
            };
            for leaf in house.garage.into_iter().chain(house.doors) {
                leaf.take_down(context);
            }
            for (water, _) in house.taps.iter().filter_map(|tap| tap.runs) {
                context.world.despawn(water);
            }
        }
        for (key, (record, door)) in stand {
            if self.fixtures.houses.contains_key(&key) {
                continue;
            }
            let tile = self.ground.built_tile(key.0.0);
            let Some(parts) = tile.and_then(|tile| home_parts(tile, key.0.1, record, key.1)) else {
                continue;
            };
            let HomeParts {
                garage,
                doors,
                taps,
                bed,
            } = parts;
            // The first of its doors is the one to its garage, if it has any.
            let bathrooms = taps
                .iter()
                .filter(|tap| tap.kind == TapKind::Shower)
                .count();
            let to_garage = doors.len().saturating_sub(bathrooms);
            let fittings = Fittings {
                record,
                door,
                garage: garage
                    .map(|garage| hang(garage.door, Swing::Up, Prop::GarageDoor, context)),
                doors: doors
                    .into_iter()
                    .enumerate()
                    .map(|(index, part)| {
                        let swing = if index < to_garage {
                            Swing::Ahead
                        } else {
                            Swing::Back
                        };
                        hang(part, swing, Prop::InsideDoor, context)
                    })
                    .collect(),
                taps: taps
                    .into_iter()
                    .map(|part| Tap { part, runs: None })
                    .collect(),
                bed,
                looks: 0,
            };
            self.fixtures.houses.insert(key, fittings);
        }
        self.lift_onto_floors(context);
        let houses = || self.fixtures.houses.values();
        let watch = FixtureWatch {
            garages: houses()
                .filter_map(|house| house.garage.as_ref().map(Leaf::watched))
                .collect(),
            doors: houses()
                .flat_map(|house| house.doors.iter().map(Leaf::watched))
                .collect(),
            taps: houses()
                .flat_map(|house| &house.taps)
                .map(|tap| (Geodetic::from_ecef(tap.part.before), tap.runs.is_some()))
                .collect(),
            beds: houses()
                .filter_map(|house| house.bed.map(|(_, beside)| Geodetic::from_ecef(beside)))
                .collect(),
        };
        context.world.insert_resource(watch);
    }

    /// Lifts the cars and the people that are where a garage has become a room onto its floor.
    fn lift_onto_floors(&mut self, context: &mut ServerContext<'_>) {
        for house in self.fixtures.houses.values_mut() {
            house.looks = house.looks.saturating_add(1);
            let Some(garage) = house
                .garage
                .as_ref()
                .filter(|_| house.looks <= LIFTS_FOR_LOOKS)
            else {
                continue;
            };
            let lift_m = |at: DVec3, stands_m: f64| {
                let (right_m, up_m, out_m) = garage.off_foot(at);
                let is_in = (-GARAGE_DEEP_M..0.0).contains(&out_m)
                    && right_m.abs() < garage.part.size_m.0 * 0.5 + GARAGE_ASIDE_M;
                let under_m = stands_m - up_m;
                (is_in && (0.03..UNDER_FLOOR_M).contains(&under_m)).then_some(under_m)
            };
            for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
                let rests_m = f64::from(unit.car.rest_height_m());
                let physics = context.ports.physics.as_mut();
                let Ok(mut state) = physics.body_state(unit.body) else {
                    continue;
                };
                let Some(up_m) = lift_m(state.transform.translation, rests_m) else {
                    continue;
                };
                let over = garage.frame.orientation() * DVec3::new(0.0, up_m + 0.03, 0.0);
                state.transform.translation += over;
                if physics
                    .set_body_transform(unit.body, state.transform)
                    .is_ok()
                {
                    unit.place.height_m += up_m + 0.03;
                }
            }
            for player in self.players.values_mut() {
                let is_on_foot = player.driving.is_none() && player.riding.is_none();
                if let Some(up_m) = lift_m(player.place.to_ecef(), 0.0).filter(|_| is_on_foot) {
                    player.place.height_m += up_m;
                }
            }
        }
    }

    /// Opens the garage of whoever drives home, shuts it behind them, and keeps it from coming
    /// down on anything.
    fn drives_home(&mut self, context: &mut ServerContext<'_>) {
        let cars: Vec<DVec3> = self
            .cars
            .iter()
            .filter(|unit| !unit.gone)
            .map(|unit| unit.place.to_ecef())
            .collect();
        // How fast whoever drives or rides goes, in metres a second.
        let speeds: BTreeMap<PeerId, f32> = self
            .players
            .iter()
            .filter_map(|(peer, player)| {
                let car = player.driving.and_then(|index| self.cars.get(index));
                let speed = car.map(|unit| unit.car.speed_m_s.abs());
                Some((*peer, speed.or_else(|| self.ridden_at_m_s(player))?))
            })
            .collect();
        for house in self.fixtures.houses.values_mut() {
            let Some(garage) = &mut house.garage else {
                continue;
            };
            let owners = self.players.iter().filter(|(_, player)| {
                let mut homes = player.homes.iter();
                homes.any(|home| apart(door_of_home(home), house.door).0 < 1.0)
            });
            let mut is_owner_near = false;
            let mut comes_home = false;
            for (peer, owner) in owners {
                let away_m = owner.place.to_ecef().distance(garage.part.shut.at);
                is_owner_near |= away_m < SHUTS_BEYOND_M;
                comes_home |= away_m < OPENS_WITHIN_M
                    && speeds
                        .get(peer)
                        .is_some_and(|speed| *speed < OPENS_BELOW_M_S);
            }
            let in_way = |at: &DVec3, within_m: f64| {
                let (right_m, up_m, out_m) = garage.off_foot(*at);
                right_m.abs() < garage.part.size_m.0 * 0.5 + PERSON_IN_WAY_M
                    && up_m.abs() < garage.part.size_m.1
                    && out_m.abs() < within_m
            };
            let is_blocked = cars.iter().any(|at| in_way(at, CAR_IN_WAY_M))
                || self
                    .players
                    .values()
                    .any(|player| in_way(&player.place.to_ecef(), PERSON_IN_WAY_M));
            let was = garage.wanted;
            if comes_home || (is_blocked && garage.open > 0.0) {
                garage.wanted = 1.0;
            } else if !is_owner_near {
                garage.wanted = 0.0;
            }
            if garage.wanted != was {
                let kind = NoiseKind::GarageDoor;
                self.noise.make(kind, garage.part.shut.at, 0.0);
                if comes_home && was < 0.5 {
                    let line = "a garage door opens for a player who drives home";
                    context.ports.telemetry.log(Severity::Info, "play", line);
                }
            }
        }
    }

    /// Whether a player is on their feet and can work a door.
    pub(super) fn has_hands_free_at_door(&self, player: &Player) -> bool {
        player.character.mode == Mode::OnFoot
            && player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.composure.is_down()
            && player.character.is_alive()
    }

    /// Whether no car or motorcycle to get on is nearer to a player than `away_m` metres.
    pub(super) fn is_nearest(&self, player: &Player, away_m: f64) -> bool {
        let here = player.place.to_ecef();
        let car_m = self
            .cars
            .iter()
            .filter(|unit| !unit.gone && unit.driver.is_none())
            .filter(|unit| !player.behind_walls.has(unit.net_id))
            .map(|unit| unit.away_m(here))
            .filter(|car_m| *car_m <= CAR_REACH_M)
            .fold(f64::INFINITY, f64::min);
        let craft_m = self.craft_in_reach(player).map_or(f64::INFINITY, |it| it.1);
        away_m <= car_m && away_m <= craft_m
    }

    /// What in a house a player on foot could open, run or lie down on.
    fn fixture_near(&self, player: &Player) -> Option<(HomeKey, Which)> {
        let is_free = self.has_hands_free_at_door(player);
        let (key, which, away_m) = self
            .fixtures
            .near(player.place, player.character.facing_rad, self.has_nights())
            .filter(|_| is_free)?;
        // A car, a motorcycle or the front door that is nearer comes first.
        let here = player.place.to_ecef();
        let house = self.fixtures.houses.get(&key)?;
        let door_m = front_door_m(player.place, house.door);
        if !self.is_nearest(player, away_m) || away_m > door_m {
            return None;
        }
        // From the street a garage door is locked to all but whoever lives there.
        let is_locked = which == Which::Garage
            && house.garage.as_ref().is_some_and(|leaf| {
                let (.., out_m) = leaf.off_foot(here);
                leaf.wanted < 0.5
                    && out_m > 0.0
                    && !player
                        .homes
                        .iter()
                        .any(|home| apart(door_of_home(home), house.door).0 < 1.0)
            });
        // Nobody lies down in the bed of people they do not know.
        let is_theirs = which == Which::Bed && !self.is_owned(house.door);
        (!is_locked && !is_theirs).then_some((key, which))
    }

    /// What the use control would do with what is in a house.
    pub(in crate::play::server) fn fixture_prompt(
        &self,
        player: &Player,
        hour: f64,
    ) -> Option<String> {
        if player.panel != super::Panel::Closed {
            return None;
        }
        if let Some(words) = self.bay_prompt(player) {
            return Some(words.to_owned());
        }
        let (key, which) = self.fixture_near(player)?;
        let house = self.fixtures.houses.get(&key)?;
        let words = match which {
            Which::Garage if house.garage.as_ref()?.wanted < 0.5 => {
                "Press E to open the garage door"
            }
            Which::Garage => "Press E to shut the garage door",
            Which::Door(index) if house.doors.get(index)?.wanted < 0.5 => {
                "Press E to open the door"
            }
            Which::Door(_) => "Press E to shut the door",
            Which::Tap(index) => {
                let tap = house.taps.get(index)?;
                match (tap.part.kind, tap.runs.is_some()) {
                    (TapKind::Shower, false) => "Press E to take a shower",
                    (TapKind::Shower, true) => "Press E to turn the shower off",
                    (_, false) => "Press E to turn the tap on",
                    (_, true) => "Press E to turn the tap off",
                }
            }
            Which::Bed => {
                let until = clock_text(self.wakes_at(self.sleeps_until(hour)));
                return Some(format!("Press E to sleep until {until}"));
            }
        };
        Some(words.to_owned())
    }

    /// The door, the tap or the bed those words are about.
    pub(in crate::play::server) fn fixture_sight(&self, player: &Player) -> Option<Sight> {
        if let Some(sight) = self.bay_sight(player) {
            return Some(sight);
        }
        let (key, which) = self.fixture_near(player)?;
        let house = self.fixtures.houses.get(&key)?;
        Some(match which {
            Which::Garage => Sight::Entity(house.garage.as_ref()?.entity),
            Which::Door(index) => Sight::Entity(house.doors.get(index)?.entity),
            Which::Tap(index) => {
                let Spot { at, heading_rad } = house.taps.get(index)?.part.spout;
                Sight::spot(Geodetic::from_ecef(at), heading_rad, TAP_M)
            }
            Which::Bed => {
                let (bed, _) = house.bed?;
                Sight::spot(Geodetic::from_ecef(bed.at), bed.heading_rad, BED_M)
            }
        })
    }

    /// The use control by a door, a tap or the bed of a house. Returns whether the press was
    /// used up.
    pub(in crate::play::server) fn use_fixture(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if self.use_bay(peer, context) {
            return true;
        }
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let found = self
            .players
            .get(&peer)
            .and_then(|player| self.fixture_near(player));
        let Some((key, which)) = found else {
            return false;
        };
        let has_water = (self.players.get(&peer)).is_some_and(|it| self.has_water_at(it.place));
        let Some(house) = self.fixtures.houses.get_mut(&key) else {
            return false;
        };
        let turned = |leaf: &mut Leaf| {
            leaf.wanted = if leaf.wanted < 0.5 { 1.0 } else { 0.0 };
            leaf.part.shut.at
        };
        match which {
            Which::Garage => {
                if let Some(at) = house.garage.as_mut().map(turned) {
                    self.noise.make(NoiseKind::GarageDoor, at, 0.0);
                    let line = "a player worked a garage door";
                    context.ports.telemetry.log(Severity::Info, "play", line);
                }
            }
            Which::Door(index) => {
                if let Some(at) = house.doors.get_mut(index).map(turned) {
                    self.noise.make(NoiseKind::RoomDoor, at, 0.0);
                }
            }
            Which::Tap(index) => {
                let Some(tap) = house.taps.get_mut(index) else {
                    return false;
                };
                if let Some((water, _)) = tap.runs.take() {
                    context.world.despawn(water);
                    return true;
                }
                if !has_water {
                    if let Some(player) = self.players.get_mut(&peer) {
                        let dry = "Nothing comes out: there is no water.";
                        player.said = Some((dry.to_owned(), seconds + 5.0));
                    }
                    return true;
                }
                let is_shower = tap.part.kind == TapKind::Shower;
                let wide = if is_shower { 6.0 } else { 1.0 };
                let size = Prop::RunningWater.size_m();
                let looks = Appearance::Primitive {
                    shape: PrimitiveShape::Prop(Prop::RunningWater),
                    size: Vec3::new(size.x * wide, tap.part.falls_m as f32, size.z * wide),
                    color: WATER,
                };
                let (entity, _) = spawn_replicated(context.world, water(&tap.part), looks);
                tap.runs = Some((entity, seconds + RUNS_FOR_S));
                // Warm water puts right whoever came in cold or hot.
                if let Some(player) = self.players.get_mut(&peer).filter(|_| is_shower) {
                    player.warmth.body_c = AT_EASE_C;
                }
            }
            Which::Bed => {
                let bed = self.bed_of(key);
                if let Some(cannot) = self.falls_asleep(peer, self.sleeps_until(hour), bed)
                    && let Some(player) = self.players.get_mut(&peer)
                {
                    player.said = Some((cannot, seconds + 5.0));
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_front_door_is_not_meant_from_the_floor_above_it() {
        let door = Geodetic::from_degrees(34.03, -118.47, 40.0);
        let at = |up_m: f64| Geodetic::from_degrees(34.03, -118.470_01, 40.0 + up_m);
        assert!((0.8..1.1).contains(&front_door_m(at(0.0), door)));
        assert_eq!(front_door_m(at(2.7), door), f64::INFINITY);
    }
}
