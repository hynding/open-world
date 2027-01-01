//! Buildings of flats that people walk into: the halls behind their street doors, the flats off
//! them on every storey, and the lift between them.
//!
//! What a building looks like inside follows from its record, as that of a house does. Here is
//! what of it moves: the doors of the lift, each a thing of its own, and the lift itself. There
//! is a cabin on every storey behind doors that open only where the lift is. Whoever is in it
//! when it arrives stands in the cabin of the storey they chose. A building is one of these while
//! its street door stands open, which it does as long as somebody is near.

use super::fixtures::NO_RECORD;
use super::property::{House, LOOKS_AT_M, counts_as_m};
use super::residents::is_within;
use super::shelves::{NEXT_PAGE, PER_PAGE, page_after, page_of};
use super::{Panel, apart, offset};
use crate::play::server::breach::BuildingKey;
use crate::play::server::noise::is_said_anew;
use crate::play::server::offered::Sight;
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_assembly::lift_share;
use ow_built::{
    BuiltTile, DoorPart, FlatsInside, HomeInside, flats_inside, home_inside, with_hall,
};
use ow_character::{Character, Mode};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3, hypot};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// What a home is known by: its building, and its number among the flats off the halls there, or
/// 0 for one with a street door.
pub(super) type HomeKey = (BuildingKey, u8);

/// How often it is looked which buildings stand open, in ticks.
const LOOK_EVERY_TICKS: u64 = 5;
/// How long the doors of a lift take to open, and how long they stand open, in seconds.
const OPENS_IN_S: f64 = 1.1;
const STANDS_OPEN_S: f64 = 7.0;
/// How long they stand open at the least while it is wanted on another floor, in seconds: whoever
/// rides to this one has to get out first, and whoever called it here to get in.
const LETS_OUT_S: f64 = 4.0;
/// How thick the doors are, and how much of its width each goes aside, 0 to 1.
const DOOR_THICK_M: f64 = 0.05;
const GOES_ASIDE: f64 = 0.96;
/// How near the doors somebody has to stand to call the lift, in metres.
const CALLS_WITHIN_M: f64 = 1.5;
/// How near the place before the doors an officer who looks for somebody has them open, in metres.
const OFFICERS_CALL_WITHIN_M: f64 = 2.2;
/// How far up and down somebody is on another storey, in metres.
const STOREY_APART_M: f64 = 1.4;
/// How far to either side of the middle of the doorway, and before and behind it, somebody keeps
/// the doors from shutting, in metres.
const IN_WAY_M: (f64, f64) = (0.5, 0.45);
/// How far behind a street door, and from it, somebody is within the building, in metres.
/// How far before the door of a flat somebody stands in the hall who was in it, in metres.
const BEFORE_FLAT_M: f64 = 0.7;
const BEHIND_DOOR_M: f64 = 0.6;
const WITHIN_BLOCK_M: f64 = 16.0;
/// How far over the roof somebody is put down, in metres.
const PUT_DOWN_M: f64 = 0.02;
/// How far from where the lift ends on a roof somebody is on that roof, over it and up or down,
/// in metres.
const ROOF_WITHIN_M: f64 = 35.0;
const ROOF_LEVEL_M: f64 = 4.0;
/// How long a player is told that the lift does not go, in seconds.
const SAID_FOR_S: f64 = 4.0;
/// What players are told.
const DARK: &str = "The lift is dark: there is no power";
const COMES: &str = "The lift is on its way";
const CALL: &str = "Press E to call the lift";
const CHOOSE: &str = "Press E to choose a floor";
const IN_WAY: &str = "The lift waits: somebody is in the doorway";
const WHICH_FLOOR: &str = "Which floor?";
const ROOF: &str = "The roof";

/// Where a lift stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// A storey, 0 for that of the street door.
    Storey(usize),
    Roof,
}

/// A ride from one storey to another.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ride {
    to: Stop,
    is_up: bool,
    gone_s: f64,
    takes_s: f64,
    /// How long it has been without power, in seconds, if it is.
    dark_s: Option<f64>,
    /// How many ticks its motor has run.
    runs_ticks: u64,
}

/// One half of the doors of a lift on one storey.
struct Leaf {
    part: DoorPart,
    frame: LocalFrame,
    /// The way it slides, in the axes of `frame`.
    aside: DVec3,
    entity: Entity,
    body: Option<BodyId>,
}

impl Leaf {
    fn hang(part: DoorPart, other: DVec3, context: &mut ServerContext<'_>) -> Self {
        let frame = LocalFrame::at_ecef(part.shut.at);
        let away = -frame.to_local(other);
        let aside = DVec3::new(away.x, 0.0, away.z).normalize_or(DVec3::X);
        let size = Vec3::new(
            part.size_m.0 as f32,
            part.size_m.1 as f32,
            DOOR_THICK_M as f32,
        );
        let looks = Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size,
            color: part.color,
        };
        let at = pose(&part, &frame, aside, 0.0);
        let (entity, _) = spawn_replicated(context.world, at, looks);
        let mut leaf = Self {
            part,
            frame,
            aside,
            entity,
            body: None,
        };
        leaf.make_solid(context.ports.physics.as_mut());
        leaf
    }

    fn make_solid(&mut self, physics: &mut dyn PhysicsPort) {
        if self.body.is_some() || !physics.capabilities().collisions {
            return;
        }
        let (wide_m, high_m) = self.part.size_m;
        let half = DVec3::new(wide_m, high_m, DOOR_THICK_M) * 0.5;
        let leaf = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: half.as_vec3(),
        });
        let at = pose(&self.part, &self.frame, self.aside, 0.0);
        let Ok(body) = physics.create_body(BodyDesc::new(BodyKind::Static, at)) else {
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

    fn take_down(mut self, context: &mut ServerContext<'_>) {
        self.give_way(context.ports.physics.as_mut());
        context.world.despawn(self.entity);
    }
}

/// Where the middle of one half of the doors is that stands so far open, 0 to 1.
fn pose(part: &DoorPart, frame: &LocalFrame, aside: DVec3, open: f64) -> Transform {
    let middle = aside * (part.size_m.0 * GOES_ASIDE * open) + DVec3::Y * (part.size_m.1 * 0.5);
    let orientation = frame.orientation();
    let turned = ow_math::DQuat::from_rotation_y(-part.shut.heading_rad);
    Transform::from_translation(frame.origin + orientation * middle)
        .with_rotation((orientation * turned).as_quat())
}

/// The lift of a building.
struct Lift {
    /// The storey it is on, or sets off from.
    at: usize,
    /// How far the doors there stand open, 0 to 1, and how much longer they are to, in seconds.
    open: f64,
    stays_s: f64,
    /// How much longer they are to at the least, wherever else it is wanted, in seconds.
    lets_out_s: f64,
    ride: Option<Ride>,
    called: VecDeque<Stop>,
    /// The two halves of the doors of every storey.
    doors: Vec<[Leaf; 2]>,
}

impl Lift {
    /// Has the doors open where it is, for as long as people take to get out and in.
    fn opens_here(&mut self) {
        self.stays_s = STANDS_OPEN_S;
        self.lets_out_s = LETS_OUT_S;
    }

    /// Takes a stop into the list. The roof comes last: whoever is in the lift gets out there.
    fn call(&mut self, stop: Stop) {
        if self.called.contains(&stop) {
            return;
        }
        match self.called.back() {
            Some(Stop::Roof) => self.called.insert(self.called.len() - 1, stop),
            _ => self.called.push_back(stop),
        }
    }

    /// Opens, holds or shuts the doors for `dt` seconds, with somebody in the way of them or
    /// not. Returns where it is wanted next, if that is not where it is, and whether the doors
    /// begin to move.
    fn step_doors(&mut self, is_blocked: bool, dt: f64) -> (Option<Stop>, bool) {
        let here = Stop::Storey(self.at);
        if self.called.contains(&here) {
            self.called.retain(|stop| *stop != here);
            self.opens_here();
        }
        let next = self.called.front().copied();
        if is_blocked {
            self.stays_s = self.stays_s.max(1.0);
        } else if next.is_some() {
            self.stays_s = self.stays_s.min(self.lets_out_s);
        }
        let was = self.open;
        let wanted = if self.stays_s > 0.0 { 1.0 } else { 0.0 };
        if was == wanted {
            self.stays_s = (self.stays_s - dt).max(0.0);
            self.lets_out_s = (self.lets_out_s - dt).max(0.0);
        }
        let most = dt / OPENS_IN_S;
        self.open += (wanted - was).clamp(-most, most);
        (next, was != wanted && (was <= 0.0 || was >= 1.0))
    }
}

/// A building of flats whose street door stands open.
struct Block {
    /// Its record without the flats that stand open.
    record: u64,
    inside: FlatsInside,
    /// Its street door and the compass direction out of it, in radians.
    street: (Geodetic, f64),
    /// Where a lift ends on its roof, and the compass direction out of that door, in radians.
    roof: Option<(Geodetic, f64)>,
    /// The flats that stand open.
    open: Vec<(u8, HomeInside)>,
    lift: Lift,
}

impl Block {
    /// The storeys the lift stops at, the lowest first, and the roof.
    fn stops(&self) -> impl Iterator<Item = Stop> + '_ {
        let storeys = (0..self.inside.storeys.len()).map(Stop::Storey);
        storeys.chain(self.roof.map(|_| Stop::Roof))
    }

    fn height_m(&self, stop: Stop) -> f64 {
        match stop {
            Stop::Storey(storey) => (self.inside.storeys.get(storey)).map_or(0.0, |it| it.floor_m),
            Stop::Roof => self.roof.map_or(0.0, |(place, _)| place.height_m),
        }
    }

    /// Whether a place is behind the street door, on whichever storey.
    fn holds(&self, at: Geodetic) -> bool {
        let (door, outward_rad) = self.street;
        let local = LocalFrame::at(door).to_local(at.to_ecef());
        let out_m = local.x * outward_rad.sin() - local.z * outward_rad.cos();
        out_m < -BEHIND_DOOR_M
            && hypot(local.x, local.z) < WITHIN_BLOCK_M
            && local.y > -STOREY_APART_M
            && (self.inside.storeys.last()).is_some_and(|top| at.height_m < top.ceiling_m)
    }

    /// The storey in whose cabin a place is.
    fn cabin_of(&self, at: Geodetic) -> Option<usize> {
        let is_on = |storey: &ow_built::FlatsStorey| {
            (-0.5..STOREY_APART_M).contains(&(at.height_m - storey.floor_m))
        };
        let index = self.inside.storeys.iter().position(is_on)?;
        let (in_m, aside_m) = self.off_cabin(self.inside.storeys.get(index)?, at);
        let (half_wide_m, half_deep_m) = self.inside.cabin_half_m;
        // The doorway is no part of it.
        (in_m.abs() < half_deep_m && aside_m.abs() < half_wide_m).then_some(index)
    }

    /// How far a place is from the middle of the cabin of a storey, in from the hall and aside,
    /// in metres.
    fn off_cabin(&self, storey: &ow_built::FlatsStorey, at: Geodetic) -> (f64, f64) {
        let local = LocalFrame::at_ecef(storey.cabin).to_local(at.to_ecef());
        // The street door looks the way out of the lift too.
        let (sin, cos) = self.street.1.sin_cos();
        let out_m = local.x * sin - local.z * cos;
        let aside_m = local.x * cos + local.z * sin;
        (-out_m, aside_m)
    }

    /// The middle of the doorway of the lift on a storey, on the floor, in Earth-centred metres.
    fn lift_door(storey: &ow_built::FlatsStorey) -> DVec3 {
        let [left, right] = &storey.lift_doors;
        (left.shut.at + right.shut.at) * 0.5
    }

    /// Whether a place is in the doorway of the lift on the storey where that is.
    fn is_in_way(&self, at: Geodetic) -> bool {
        self.inside.storeys.get(self.lift.at).is_some_and(|storey| {
            let local = LocalFrame::at_ecef(Self::lift_door(storey)).to_local(at.to_ecef());
            let (sin, cos) = self.street.1.sin_cos();
            let out_m = local.x * sin - local.z * cos;
            let along_m = local.x * cos + local.z * sin;
            out_m.abs() < IN_WAY_M.1 && along_m.abs() < IN_WAY_M.0 && local.y.abs() < STOREY_APART_M
        })
    }

    /// The storey on which somebody who stands and looks so is before the doors of the lift, and
    /// how far off those count, in metres.
    fn before_lift(&self, at: Geodetic, facing_rad: f64) -> Option<(usize, f64)> {
        self.inside
            .storeys
            .iter()
            .enumerate()
            .find_map(|(index, storey)| {
                let door = Geodetic::from_ecef(Self::lift_door(storey));
                let (away_m, up_m) = apart(at, door);
                if away_m > CALLS_WITHIN_M || up_m.abs() > STOREY_APART_M {
                    return None;
                }
                let to = LocalFrame::at(at).to_local(door.to_ecef());
                let ahead = to.x * facing_rad.sin() - to.z * facing_rad.cos();
                let share = ahead / hypot(to.x, to.z).max(1e-3);
                Some((index, away_m + LOOKS_AT_M * (1.0 - share)))
            })
    }
}

/// A building of flats whose street door stands open, for checks and tools.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenFlats {
    /// The step before its street door, and the compass direction out of that, in radians.
    pub street: (Geodetic, f64),
    /// What there is inside.
    pub inside: FlatsInside,
    /// The numbers of the flats that stand open.
    pub open: Vec<u8>,
    /// The storey the lift is on, 0 for that of the street door, how far its doors there stand
    /// open, 0 to 1, and whether it is on its way to another.
    pub lift: (usize, f64, bool),
}

/// The buildings of flats that stand open, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlatsWatch {
    /// Each of them.
    pub blocks: Vec<OpenFlats>,
    /// How many times a lift has arrived with somebody in it.
    pub rides: u32,
}

/// The buildings of flats that stand open.
#[derive(Default)]
pub(in crate::play::server) struct Blocks {
    known: BTreeMap<BuildingKey, Block>,
    /// Those whose street door somebody has just opened.
    asked: BTreeSet<BuildingKey>,
    rides: u32,
    ticks: u64,
}

impl Blocks {
    /// Has the halls of the buildings that were put into a tile be looked at anew: another may
    /// have the number of one that was taken out.
    pub(in crate::play::server) fn forget_added(&mut self, tile: &BuiltTile) {
        let first = (tile.id, tile.changed.had.0);
        for (_, block) in self.known.range_mut(first..=(tile.id, u32::MAX)) {
            block.record = NO_RECORD;
        }
    }

    /// Whether somebody has opened the street door of a building and it does not stand open yet.
    pub(super) fn is_asked(&self, key: BuildingKey) -> bool {
        self.asked.contains(&key)
    }

    /// Those asked for have been seen to.
    pub(super) fn note_asked(&mut self) {
        self.asked.clear();
    }

    /// The doors of lifts that stand shut.
    pub(super) fn shut_doors(&self) -> Vec<BodyId> {
        let lifts = self.known.values().map(|block| &block.lift);
        let doors = lifts.flat_map(|lift| lift.doors.iter().flatten());
        doors.filter_map(|leaf| leaf.body).collect()
    }

    /// Where to look for somebody who was seen at a place: before the doors of the lift for one
    /// in its cabin.
    pub(super) fn out_of_lift(&self, at: Geodetic) -> Geodetic {
        let mut blocks = self.known.values();
        let hall = blocks.find_map(|block| {
            let storey = block.cabin_of(at)?;
            Some(block.inside.storeys.get(storey)?.before_lift)
        });
        hall.map_or(at, Geodetic::from_ecef)
    }

    /// Has the doors of a lift open for an officer who stands before them and looks for somebody,
    /// or who is in it. It has to be on their storey, or it stays where it is.
    pub(super) fn opens_lift_for(&mut self, at: Geodetic, is_looking: bool) {
        for block in self.known.values_mut() {
            let is_in = block.cabin_of(at) == Some(block.lift.at);
            let (lift, storeys) = (&mut block.lift, &block.inside.storeys);
            let is_by = storeys.get(lift.at).is_some_and(|storey| {
                let (away_m, up_m) = apart(at, Geodetic::from_ecef(storey.before_lift));
                away_m < OFFICERS_CALL_WITHIN_M && up_m.abs() < STOREY_APART_M
            });
            let here = Stop::Storey(lift.at);
            if (is_by && is_looking || is_in)
                && lift.ride.is_none()
                && lift.open <= 0.0
                && !lift.called.contains(&here)
            {
                lift.called.push_front(here);
            }
        }
    }

    /// Where in the halls somebody would stand who is in the cabin of a lift, or in a flat,
    /// which is shut once nobody is in it.
    pub(super) fn in_hall_of(&self, at: Geodetic) -> Option<Geodetic> {
        self.known.values().find_map(|block| {
            if let Some(storey) = block.cabin_of(at) {
                let storey = block.inside.storeys.get(storey)?;
                return Some(Geodetic::from_ecef(storey.before_lift));
            }
            let (number, _) = block.open.iter().find(|(_, home)| is_within(home, at))?;
            let mut flats = block.inside.flats.iter();
            let flat = flats.find(|flat| flat.number == *number)?;
            let (east, north) = flat.outward_rad.sin_cos();
            let door = Geodetic::from_ecef(flat.door);
            let frame = LocalFrame::at(door);
            let (east_m, north_m) = (east * BEFORE_FLAT_M, north * BEFORE_FLAT_M);
            Some(offset(&frame, east_m, north_m, door.height_m))
        })
    }

    /// Where somebody waits for the lift who has to ride to a roof or from one to get from one
    /// place to another, and where it lets them out.
    pub(super) fn roof_ride(&self, from: Geodetic, to: Geodetic) -> Option<(Geodetic, Geodetic)> {
        self.known.values().find_map(|block| {
            let (roof, _) = block.roof?;
            let top = block.inside.storeys.last()?;
            let is_on = |at: Geodetic| {
                let (away_m, up_m) = apart(at, roof);
                at.height_m > top.ceiling_m - PUT_DOWN_M
                    && away_m < ROOF_WITHIN_M
                    && up_m.abs() < ROOF_LEVEL_M
            };
            let hall = Geodetic::from_ecef(top.before_lift);
            match (is_on(from), is_on(to)) {
                (false, true) => Some((hall, roof)),
                (true, false) => Some((roof, hall)),
                _ => None,
            }
        })
    }

    /// Whether the building whose lift ends at such a place on its roof stands open.
    pub(in crate::play::server) fn has_roof(&self, lift_ends: Geodetic) -> bool {
        let mut blocks = self.known.values();
        blocks.any(|block| block.roof.is_some_and(|(place, _)| place == lift_ends))
    }

    /// Whether a place is inside one of them.
    pub(in crate::play::server) fn holds(&self, at: Geodetic) -> bool {
        self.known.values().any(|block| block.holds(at))
    }
}

/// Whether a player walks about, so that they use lifts and are carried by them.
pub(super) fn is_on_foot(player: &Player) -> bool {
    player.driving.is_none()
        && player.riding.is_none()
        && player.air.is_none()
        && !player.is_carried()
        && player.world_known
        && player.character.is_alive()
}

fn name_of(stop: Stop) -> String {
    match stop {
        Stop::Storey(storey) => format!("Floor {}", storey + 1),
        Stop::Roof => ROOF.to_owned(),
    }
}

impl PlayServer {
    /// Opens the street door of a building of flats for a player.
    pub(super) fn go_into_block(&mut self, peer: PeerId, key: BuildingKey) {
        self.blocks.asked.insert(key);
        if let Some((door, _)) = self.door_of(key) {
            self.noise.make(NoiseKind::RoomDoor, door.to_ecef(), 0.0);
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
        }
    }

    /// Whether a player is in a flat that stands open, or may be: nothing is known yet of a
    /// building that a session begins in.
    pub(super) fn is_somebody_in(&self, (building, flat): HomeKey) -> bool {
        let Some(block) = self.blocks.known.get(&building) else {
            return true;
        };
        let inside = block.open.iter().find(|(open, _)| *open == flat);
        inside.is_some_and(|(_, inside)| {
            let players = self.players.values().map(|player| player.place);
            let mut places = players.chain(self.town.officers_inside());
            places.any(|at| is_within(inside, at))
        })
    }

    /// Where somebody at a place indoors stands who leaves: in the hall, or outside the home of
    /// somebody else, for that is shut once they have gone. `None` for where they can stay.
    pub(in crate::play::server) fn outside_of(&self, at: Geodetic) -> Option<Geodetic> {
        let in_hall = self.blocks.in_hall_of(at);
        in_hall.or_else(|| self.households.step_before(at))
    }

    /// Has the street door of a building of flats open for somebody who comes back to a place
    /// that may be on one of its floors. Returns whether it may, or that the doors there are
    /// not known yet.
    pub(in crate::play::server) fn opens_halls_for(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let (at, deck_m) = (player.place, player.deck_m);
        let may_be_in = self.houses.in_street().filter(|house| {
            let local = LocalFrame::at(house.door).to_local(at.to_ecef());
            let out_m = local.x * house.outward_rad.sin() - local.z * house.outward_rad.cos();
            house.is_flat
                && out_m < -BEHIND_DOOR_M
                && hypot(local.x, local.z) < WITHIN_BLOCK_M
                && deck_m.is_some_and(|deck_m| deck_m > house.door.height_m - STOREY_APART_M)
        });
        let keys: Vec<BuildingKey> = may_be_in.map(House::key).collect();
        let mut is_any = !self
            .houses
            .are_known(self.ground.built_tiles().map(|tile| tile.id));
        for key in keys {
            if self.can_walk_in((key, 0)) {
                self.blocks.asked.insert(key);
                is_any = true;
            }
        }
        is_any
    }

    /// Takes up the buildings of flats that have come to stand open and lets go of the others.
    fn look_for_blocks(&mut self, context: &mut ServerContext<'_>) {
        let mut stand: BTreeMap<BuildingKey, (u64, House)> = BTreeMap::new();
        for house in self.houses.in_street().filter(|house| house.is_flat) {
            let (tile, building) = house.key();
            let record = self.ground.open_record(tile, building);
            if let Some(record) = record.filter(|_| !self.ground.has_fallen(tile, building)) {
                stand.insert(house.key(), (record, *house));
            }
        }
        let gone: Vec<BuildingKey> = self
            .blocks
            .known
            .iter()
            .filter(|(key, block)| {
                let record = stand.get(key).map(|(record, _)| with_hall(*record, &[]));
                record != Some(block.record)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            self.houses.flats.remove(&key);
            if let Some(block) = self.blocks.known.remove(&key) {
                for leaf in block.lift.doors.into_iter().flatten() {
                    leaf.take_down(context);
                }
            }
        }
        for (key, (record, house)) in stand {
            let Some(tile) = self.ground.built_tile(key.0) else {
                continue;
            };
            let flats = ow_built::open_flats(record);
            let numbers: Vec<u8> = flats.into_iter().flatten().filter(|it| *it != 0).collect();
            if let Some(block) = self.blocks.known.get_mut(&key) {
                let is_same = numbers.iter().eq(block.open.iter().map(|(open, _)| open));
                if !is_same {
                    block.open = open_homes(tile, key.1, record, &numbers);
                }
                continue;
            }
            let Some(inside) = flats.and_then(|_| flats_inside(tile, key.1, record)) else {
                continue;
            };
            let roof = self
                .ground
                .built_worked()
                .flat_map(|(_, worked)| worked.lifts.iter())
                .find(|lift| apart(lift.street.0, house.door).0 < 1.0)
                .map(|lift| lift.roof);
            let doors = inside
                .storeys
                .iter()
                .map(|storey| {
                    let [left, right] = &storey.lift_doors;
                    [
                        Leaf::hang(*left, right.shut.at, context),
                        Leaf::hang(*right, left.shut.at, context),
                    ]
                })
                .collect();
            let flats = inside.flats.iter().map(|flat| house.with_flat(flat));
            self.houses.flats.insert(key, flats.collect());
            let block = Block {
                record: with_hall(record, &[]),
                street: (house.door, house.outward_rad),
                roof,
                open: open_homes(tile, key.1, record, &numbers),
                inside,
                lift: Lift {
                    at: 0,
                    open: 0.0,
                    stays_s: 0.0,
                    lets_out_s: 0.0,
                    ride: None,
                    called: VecDeque::new(),
                    doors,
                },
            };
            self.blocks.known.insert(key, block);
            let line = "a building of flats is there to walk about in";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
    }

    /// One tick of `dt` seconds of the buildings of flats that stand open.
    pub(in crate::play::server) fn step_flats(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.blocks.ticks += 1;
        if self.blocks.ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            self.look_for_blocks(context);
        }
        let mut known = std::mem::take(&mut self.blocks.known);
        for block in known.values_mut() {
            self.step_lift(block, dt, context);
        }
        self.blocks.known = known;
        if self.blocks.ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            let blocks = self.blocks.known.values().map(|block| OpenFlats {
                street: block.street,
                inside: block.inside.clone(),
                open: block.open.iter().map(|(flat, _)| *flat).collect(),
                lift: (block.lift.at, block.lift.open, block.lift.ride.is_some()),
            });
            let watch = FlatsWatch {
                blocks: blocks.collect(),
                rides: self.blocks.rides,
            };
            context.world.insert_resource(watch);
        }
    }

    /// One tick of the lift of a building: its doors, and its rides.
    fn step_lift(&mut self, block: &mut Block, dt: f64, context: &mut ServerContext<'_>) {
        let is_dark = !self.has_power_at(block.street.0);
        if is_dark {
            // Nobody has called it once the light is back.
            let here = Stop::Storey(block.lift.at);
            block.lift.called.retain(|stop| *stop == here);
        }
        if let Some(ride) = &mut block.lift.ride {
            ride.dark_s = is_dark.then(|| ride.dark_s.map_or(0.0, |dark_s| dark_s + dt));
            let goes_on = self.lift_rules.goes_on(ride.dark_s);
            ride.gone_s += dt * goes_on;
            let is_said = goes_on > 0.0 && is_said_anew(ride.runs_ticks);
            ride.runs_ticks += u64::from(goes_on > 0.0);
            let ride = *ride;
            if is_said && let Some(at) = self.lift_is_heard_at(block, &ride) {
                self.noise.make(NoiseKind::LiftRuns, at, 0.0);
            }
            if ride.gone_s >= ride.takes_s {
                self.arrive(block, ride.to, context);
            }
            return;
        }
        let is_blocked = block.lift.open > 0.0
            && (self.players.values()).any(|player| block.is_in_way(player.place));
        let lift = &mut block.lift;
        let was = lift.open;
        let (next, begins) = lift.step_doors(is_blocked, dt);
        if begins && let Some(storey) = block.inside.storeys.get(lift.at) {
            let door = Block::lift_door(storey);
            self.noise.make(NoiseKind::LiftDoors, door, 0.0);
        }
        let physics = context.ports.physics.as_mut();
        for leaf in lift.doors.get_mut(lift.at).into_iter().flatten() {
            if lift.open > 0.0 {
                leaf.give_way(physics);
            } else {
                leaf.make_solid(physics);
            }
            if lift.open != was
                && let Some(at) = context.world.get_mut::<Transform>(leaf.entity)
            {
                *at = pose(&leaf.part, &leaf.frame, leaf.aside, lift.open);
            }
        }
        if let Some(to) = next.filter(|_| lift.open <= 0.0 && lift.stays_s <= 0.0) {
            lift.called.pop_front();
            let from = Stop::Storey(lift.at);
            let rise_m = block.height_m(to) - block.height_m(from);
            block.lift.ride = Some(Ride {
                to,
                is_up: rise_m > 0.0,
                gone_s: 0.0,
                takes_s: self.lift_rules.takes_s(rise_m),
                dark_s: None,
                runs_ticks: 0,
            });
        }
    }

    /// Where the motor of a lift is heard, in Earth-centred metres: round whoever rides in it,
    /// who stay on the storey they got in on until it arrives, or else where the cabin is.
    fn lift_is_heard_at(&self, block: &Block, ride: &Ride) -> Option<DVec3> {
        let from = block.lift.at;
        let cabin = block.inside.storeys.get(from)?.cabin;
        let has_somebody =
            (self.players.values()).any(|player| block.cabin_of(player.place) == Some(from));
        if has_somebody {
            return Some(cabin);
        }
        let rise_m = block.height_m(ride.to) - block.height_m(Stop::Storey(from));
        let share = lift_share(ride.gone_s / ride.takes_s.max(1e-3));
        Some(cabin + LocalFrame::at_ecef(cabin).up * (rise_m * share))
    }

    /// Lets whoever is in a lift out where it has come to.
    fn arrive(&mut self, block: &mut Block, to: Stop, context: &mut ServerContext<'_>) {
        block.lift.ride = None;
        let from = block.lift.at;
        let storeys = &block.inside.storeys;
        let in_it: Vec<PeerId> = self
            .players
            .iter()
            .filter(|(_, player)| is_on_foot(player) && block.cabin_of(player.place) == Some(from))
            .map(|(peer, _)| *peer)
            .collect();
        let left = storeys
            .get(from)
            .map(|it| Geodetic::from_ecef(it.before_lift));
        let lets_out = match to {
            Stop::Storey(to) => storeys
                .get(to)
                .map(|it| Geodetic::from_ecef(it.before_lift)),
            Stop::Roof => block.roof.map(|(roof, _)| roof),
        };
        // Officers who got in with them.
        if let Some(lets_out) = lets_out {
            for officer in &mut self.town.officers {
                if officer.entity.is_some() && block.cabin_of(officer.place) == Some(from) {
                    officer.is_let_out(lets_out);
                }
            }
        }
        for peer in &in_it {
            if let Some((left, lets_out)) = left.zip(lets_out) {
                self.town.lift_is_watched(*peer, left, lets_out);
            }
            let Some(player) = self.players.get_mut(peer) else {
                continue;
            };
            match (to, block.roof) {
                (Stop::Storey(storey), _) => {
                    let (Some(from), Some(to)) = (storeys.get(from), storeys.get(storey)) else {
                        continue;
                    };
                    let moved = player.place.to_ecef() + (to.cabin - from.cabin);
                    player.place = Geodetic::from_ecef(moved);
                    player.character.forget_floor();
                }
                (Stop::Roof, Some((roof, facing_rad))) => {
                    player.place = Geodetic {
                        height_m: roof.height_m + PUT_DOWN_M,
                        ..roof
                    };
                    let (health, stamina_s) = (player.character.health, player.character.stamina_s);
                    player.character =
                        Character::new(DVec3::ZERO, facing_rad, &self.character_rules);
                    player.character.health = health;
                    player.character.stamina_s = stamina_s;
                }
                (Stop::Roof, None) => {}
            }
            player.character.position = DVec3::new(0.0, player.place.height_m, 0.0);
            player.character.velocity = DVec3::ZERO;
            player.speed_m_s = 0.0;
        }
        match to {
            Stop::Storey(storey) => {
                block.lift.at = storey;
                block.lift.opens_here();
                if let Some(storey) = block.inside.storeys.get(storey) {
                    self.noise
                        .make(NoiseKind::LiftBell, storey.before_lift, 0.0);
                }
            }
            Stop::Roof => {
                block.lift.at = block.inside.storeys.len().saturating_sub(1);
                if let Some((roof, _)) = block.roof {
                    for kind in [NoiseKind::LiftBell, NoiseKind::LiftDoors] {
                        self.noise.make(kind, roof.to_ecef(), 0.0);
                    }
                }
            }
        }
        if !in_it.is_empty() {
            self.blocks.rides += 1;
            if to == Stop::Roof {
                self.lift_watch.up += 1;
            }
            let line = "a lift let somebody out on another floor of a building of flats";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
    }

    /// The building in whose lift a player is, or before the doors of which they stand, the
    /// storey, and whether they are in it. The door of a flat that they rather mean comes first.
    fn lift_by(&self, player: &Player) -> Option<(BuildingKey, &Block, usize, bool)> {
        if !is_on_foot(player)
            || player.character.mode != Mode::OnFoot
            || player.composure.is_down()
            || self.lift_rules.enabled < 0.5
        {
            return None;
        }
        let facing_rad = player.character.facing_rad;
        self.blocks.known.iter().find_map(|(key, block)| {
            if let Some(storey) = block.cabin_of(player.place) {
                return Some((*key, block, storey, true));
            }
            let (storey, counts_m) = block.before_lift(player.place, facing_rad)?;
            let mut flats = self.houses.flats.get(key).into_iter().flatten();
            let is_flat_nearer = flats.any(|flat| {
                let is_shut = !self.bell_lines(flat).is_empty();
                is_shut
                    && counts_as_m(player.place, facing_rad, flat.door)
                        .is_some_and(|flat_m| flat_m < counts_m)
            });
            (!is_flat_nearer).then_some((*key, block, storey, false))
        })
    }

    /// What the use control would do in the lift of a building of flats, or before its doors.
    pub(in crate::play::server) fn block_lift_prompt(&self, player: &Player) -> Option<String> {
        if player.panel != Panel::Closed {
            return None;
        }
        let (_, block, storey, is_in) = self.lift_by(player)?;
        let lift = &block.lift;
        let is_there = lift.at == storey && lift.ride.is_none();
        if let Some(ride) = lift.ride.filter(|_| is_in && lift.at == storey) {
            return Some(self.on_ride(ride.is_up, ride.dark_s).to_owned());
        }
        if is_in {
            let waits = lift.at == storey
                && !lift.called.is_empty()
                && (self.players.values()).any(|other| block.is_in_way(other.place));
            return Some(if waits {
                IN_WAY.to_owned()
            } else {
                // In the lift there is nothing to see of where it has come to.
                format!("{}. {CHOOSE}", name_of(Stop::Storey(storey)))
            });
        }
        if is_there && lift.open > 0.5 {
            return None;
        }
        let words = if !self.has_power_at(block.street.0) && !is_there {
            DARK
        } else if lift.called.contains(&Stop::Storey(storey))
            || (lift.ride).is_some_and(|ride| ride.to == Stop::Storey(storey))
        {
            COMES
        } else {
            CALL
        };
        Some(words.to_owned())
    }

    /// The doors of the lift those words are about.
    pub(in crate::play::server) fn block_lift_sight(&self, player: &Player) -> Option<Sight> {
        let (_, block, storey, is_in) = self.lift_by(player)?;
        let [leaf, _] = block.lift.doors.get(storey).filter(|_| !is_in)?;
        let door = Geodetic::from_ecef(Block::lift_door(block.inside.storeys.get(storey)?));
        let size_m = (leaf.part.size_m.0 * 2.0, leaf.part.size_m.1, DOOR_THICK_M);
        Some(Sight::spot(door, leaf.part.shut.heading_rad, size_m))
    }

    /// The use control in the lift of a building of flats, or before its doors. Returns whether
    /// the press was used up.
    pub(in crate::play::server) fn use_block_lift(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some((key, block, storey, is_in)) = self.lift_by(player) else {
            return false;
        };
        let lift = &block.lift;
        if is_in {
            if lift.ride.is_some() && lift.at == storey {
                return true;
            }
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = Panel::Lift {
                    block: key,
                    page: storey / PER_PAGE,
                };
            }
            return true;
        }
        if lift.at == storey && lift.ride.is_none() && lift.open > 0.5 {
            return false;
        }
        self.call_lift(key, Stop::Storey(storey));
        true
    }

    /// Has the lift of a building come or go to a stop. Without power it goes nowhere, but its
    /// doors open where it is. Returns whether it does.
    fn call_lift(&mut self, key: BuildingKey, stop: Stop) -> bool {
        let grid = self.grid();
        let Some(block) = self.blocks.known.get_mut(&key) else {
            return false;
        };
        let is_on = grid.is_on_at(block.street.0);
        let lift = &mut block.lift;
        let is_here = stop == Stop::Storey(lift.at) && lift.ride.is_none();
        if !is_on && !is_here {
            return false;
        }
        let is_coming = lift.ride.is_some_and(|ride| ride.to == stop);
        if !is_coming {
            lift.call(stop);
        }
        true
    }

    /// Whether a player still stands where the buttons of a lift are, and it has not set off.
    pub(super) fn is_at_buttons(blocks: &Blocks, player: &Player, key: BuildingKey) -> bool {
        blocks.known.get(&key).is_some_and(|block| {
            let storey = block.cabin_of(player.place);
            storey.is_some_and(|storey| block.lift.ride.is_none() || block.lift.at != storey)
        })
    }

    /// The lines of the buttons in a lift.
    pub(super) fn button_lines(&self, key: BuildingKey, page: usize) -> Vec<String> {
        let block = self.blocks.known.get(&key);
        let names: Vec<String> = block
            .into_iter()
            .flat_map(Block::stops)
            .map(name_of)
            .collect();
        let mut lines = vec![WHICH_FLOOR.to_owned()];
        lines.extend(page_of(&names, page));
        lines.push("0 Leave".to_owned());
        lines
    }

    /// Acts on a line chosen from the buttons in a lift.
    pub(super) fn choose_button(
        &mut self,
        peer: PeerId,
        (key, page): (BuildingKey, usize),
        line: usize,
        seconds: f64,
    ) {
        let place = self.players.get(&peer).map(|player| player.place);
        let Some(block) = self.blocks.known.get_mut(&key) else {
            return;
        };
        let stops: Vec<Stop> = block.stops().collect();
        if line == NEXT_PAGE && stops.len() > PER_PAGE {
            if let Some(player) = self.players.get_mut(&peer) {
                let page = page_after(page, stops.len());
                player.panel = Panel::Lift { block: key, page };
            }
            return;
        }
        let Some(stop) = stops
            .get(page * PER_PAGE + line)
            .filter(|_| line < PER_PAGE)
        else {
            return;
        };
        // Whoever a session begins with in a cabin has the lift where they are.
        let storey = place.and_then(|place| block.cabin_of(place));
        if let Some(storey) = storey.filter(|_| {
            let is_idle = block.lift.ride.is_none() && block.lift.open <= 0.0;
            let mut others = self.players.values();
            is_idle && !others.any(|other| block.cabin_of(other.place) == Some(block.lift.at))
        }) {
            block.lift.at = storey;
        }
        let goes = self.call_lift(key, *stop);
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
            if !goes {
                player.said = Some((DARK.to_owned(), seconds + SAID_FOR_S));
            }
        }
    }
}

/// The rooms of the flats of a building of these numbers, that stand open by its record.
fn open_homes(
    tile: &ow_built::BuiltTile,
    building: u32,
    record: u64,
    numbers: &[u8],
) -> Vec<(u8, HomeInside)> {
    let homes = numbers.iter();
    homes
        .filter_map(|flat| Some((*flat, home_inside(tile, building, record, *flat)?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;

    /// Runs the doors of a lift until it wants to set off. Returns how long they stood wide
    /// open, in seconds, and where it goes.
    fn stands(lift: &mut Lift) -> (f64, Option<Stop>) {
        let dt = 1.0 / 60.0;
        let mut open_s = 0.0;
        for _ in 0..3_000 {
            let (next, _) = lift.step_doors(false, dt);
            open_s += if lift.open >= 1.0 { dt } else { 0.0 };
            if lift.open <= 0.0 && lift.stays_s <= 0.0 {
                lift.called.pop_front();
                return (open_s, next);
            }
        }
        (open_s, None)
    }

    fn lift() -> Lift {
        Lift {
            at: 2,
            open: 0.0,
            stays_s: 0.0,
            lets_out_s: 0.0,
            ride: None,
            called: VecDeque::new(),
            doors: Vec::new(),
        }
    }

    #[test]
    fn a_lift_lets_people_out_before_it_goes_on_to_another_floor() {
        let mut lift = lift();
        lift.called.push_back(Stop::Storey(4));
        lift.opens_here();
        let (open_s, next) = stands(&mut lift);
        assert!((open_s - LETS_OUT_S).abs() < 0.1, "{open_s}");
        assert_eq!(next, Some(Stop::Storey(4)));
    }

    #[test]
    fn whoever_waits_where_a_lift_is_gets_in_before_it_goes_on() {
        let mut lift = lift();
        lift.call(Stop::Storey(4));
        lift.call(Stop::Storey(2));
        let (open_s, next) = stands(&mut lift);
        assert!((open_s - LETS_OUT_S).abs() < 0.1, "{open_s}");
        assert_eq!(next, Some(Stop::Storey(4)));
        // With nobody elsewhere they stand open longer.
        lift.call(Stop::Storey(2));
        let (open_s, next) = stands(&mut lift);
        assert!((open_s - STANDS_OPEN_S).abs() < 0.1, "{open_s}");
        assert_eq!(next, None);
    }

    #[test]
    fn a_lift_goes_to_the_roof_last() {
        let mut lift = lift();
        for stop in [Stop::Roof, Stop::Storey(4), Stop::Storey(5), Stop::Roof] {
            lift.call(stop);
        }
        assert_eq!(lift.called, [Stop::Storey(4), Stop::Storey(5), Stop::Roof]);
    }

    #[test]
    fn everything_said_in_a_lift_is_in_every_book() {
        let floors = [Stop::Storey(2), Stop::Roof].map(name_of);
        let mut lines: Vec<String> = [DARK, COMES, CALL, CHOOSE, IN_WAY, WHICH_FLOOR]
            .map(str::to_owned)
            .to_vec();
        lines.extend(page_of(&floors, 0));
        for line in &lines {
            assert!(Language::Spanish.line(line) != *line, "{line}");
            let arabic = Language::Arabic.line(line).replace('E', "");
            let missed = arabic.contains(|letter: char| letter.is_ascii_alphabetic());
            assert!(!missed, "{line}: {arabic}");
        }
    }
}
