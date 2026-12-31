//! Burglar alarms and fire alarms of buildings.
//!
//! When a window or a wall of a shop or a hall is broken while it is shut, or of a house that
//! has an alarm and nobody who plays lives in, a bell over its door rings and a light on it
//! flashes. Whoever broke in has then been noticed, whether anybody saw them or not. The fire
//! alarm of a hall goes off when something burns or goes off near its door, and everybody in
//! it goes out. Buildings themselves do not burn.

use super::breach::BuildingKey;
use super::{PlayServer, town};
use crate::{ServerContext, spawn_replicated};
use ow_agents::Offence;
use ow_assembly::BellRules;
use ow_built::door_of;
use ow_destruction::ObjectKind;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::{BURGLAR_ALARM, FIRE_ALARM, Prop};
use ow_session::{Appearance, PrimitiveShape, StandIn};
use std::collections::BTreeMap;

/// How often it is looked whether anything burns by a hall, in ticks.
const LOOK_EVERY_TICKS: u64 = 15;
/// How high over the floor of a doorway the box of an alarm hangs, over the awning of a shop
/// whose walls reach the second height, and how far out from the wall its middle is, in metres.
const OVER_FLOOR_M: f64 = 2.75;
const OVER_AWNING_M: (f64, f64) = (3.6, 4.2);
const OUT_M: f64 = 0.1;
/// How fast people go out, in metres a second, how far from the door they are gone, and how
/// far over or under it somebody is on another floor, in metres.
const LEAVES_M_S: f64 = 1.9;
const GONE_M: f64 = 3.0;
const FLOOR_APART_M: f64 = 1.5;

/// The two kinds of alarm.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BellKind {
    /// Somebody broke in.
    Burglar,
    /// Something burns.
    Fire,
}

/// What alarms have done in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BellWatch {
    /// Where each alarm that rings is, and its kind.
    pub ringing: Vec<(BellKind, Geodetic)>,
    /// How many burglar alarms and how many fire alarms have gone off.
    pub rang: (u32, u32),
    /// How many people have gone out of halls because of one.
    pub went_out: u32,
}

/// An alarm that rings.
struct Bell {
    entity: Entity,
    place: Geodetic,
    until_s: f64,
}

/// Somebody on their way out of a hall.
struct Leaver {
    entity: Entity,
    /// The middle of its doorway, and a place outside it, in Earth-centred metres.
    door: DVec3,
    out: DVec3,
    is_out: bool,
}

/// The alarms of the buildings near by.
pub(super) struct Bells {
    pub(super) rules: BellRules,
    ringing: BTreeMap<(BellKind, BuildingKey), Bell>,
    leavers: Vec<Leaver>,
    /// Where gas went off in this tick, in Earth-centred metres.
    smoke: Vec<DVec3>,
    ticks: u64,
    watch: BellWatch,
}

impl Bells {
    pub(super) fn new(rules: BellRules) -> Self {
        Self {
            rules,
            ringing: BTreeMap::new(),
            leavers: Vec::new(),
            smoke: Vec::new(),
            ticks: 0,
            watch: BellWatch::default(),
        }
    }

    /// Whether an alarm of a building rings.
    pub(super) fn rings(&self, kind: BellKind, key: BuildingKey) -> bool {
        self.ringing.contains_key(&(kind, key))
    }

    /// Says that something went off at a place, in Earth-centred metres.
    pub(super) fn smells_smoke(&mut self, at: DVec3) {
        self.smoke.push(at);
    }
}

/// A doorway: its middle on the floor and the compass direction out of it, in radians.
type Doorway = (Geodetic, f64);

impl PlayServer {
    /// The doorway of a building with an alarm that is on now, if it is one.
    fn guarded_door(&self, key: BuildingKey, seconds: f64) -> Option<Doorway> {
        let rules = &self.bells.rules;
        let number = u64::from(key.1) ^ u64::from(key.0.x) << 24 ^ u64::from(key.0.y) << 44;
        let mut tiles = self.ground.built_tiles();
        let tile = tiles.find(|tile| tile.id == key.0)?;
        let mut places = tile.places.iter();
        if let Some(place) = places.find(|place| place.building == key.1) {
            let is_shut = !self.trades_at(key.0, place.seed, self.hour(seconds));
            let door = door_of(tile, place)?;
            let at = Geodetic::from_degrees(
                door.point.latitude_deg,
                door.point.longitude_deg,
                f64::from(door.floor_m),
            );
            let outward = door.inward_rad + std::f64::consts::PI;
            return (is_shut && rules.has_alarm(number, false)).then_some((at, outward));
        }
        if let Some((at, outward, is_open)) = self.hall_door(key, self.hour(seconds)) {
            return (!is_open && rules.has_alarm(number, false)).then_some((at, outward));
        }
        let (at, outward) = self.house_door(key)?;
        // Whoever lives there has turned it off.
        (rules.has_alarm(number, true) && !self.is_owned(at)).then_some((at, outward))
    }

    /// Sets off the burglar alarm of a building that something broke, if it has one that is on.
    pub(super) fn burglar_alarm(&mut self, key: BuildingKey, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        if self.bells.ringing.len() as f64 >= self.bells.rules.most {
            return;
        }
        if let Some(door) = self.guarded_door(key, seconds) {
            let until_s = seconds + self.bells.rules.rings_s.max(0.0);
            self.ring(BellKind::Burglar, key, door, until_s, context);
        }
    }

    /// How high over the floor of its doorway the box of a building's alarm hangs, in metres.
    fn bell_over_m(&self, key: BuildingKey, door: Geodetic) -> f64 {
        let mut tiles = self.ground.built_tiles();
        let tile = tiles.find(|tile| tile.id == key.0);
        let top_m = tile
            .filter(|tile| {
                let mut places = tile.places.iter();
                places.any(|place| place.building == key.1)
            })
            .and_then(|tile| tile.buildings.get(key.1 as usize))
            .map(|building| f64::from(building.base_m + building.height_m) - door.height_m);
        if top_m.is_some_and(|top_m| top_m >= OVER_AWNING_M.1) {
            OVER_AWNING_M.0
        } else {
            OVER_FLOOR_M
        }
    }

    fn ring(
        &mut self,
        kind: BellKind,
        key: BuildingKey,
        (door, outward_rad): Doorway,
        until_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        if let Some(bell) = self.bells.ringing.get_mut(&(kind, key)) {
            bell.until_s = bell.until_s.max(until_s);
            return;
        }
        let (east, north) = outward_rad.sin_cos();
        let frame = LocalFrame::at(door);
        let over_m = self.bell_over_m(key, door);
        let height_m = door.height_m + over_m;
        let place = town::offset(&frame, east * OUT_M, north * OUT_M, height_m);
        let color = match kind {
            BellKind::Burglar => BURGLAR_ALARM,
            BellKind::Fire => FIRE_ALARM,
        };
        let looks = Appearance::Primitive {
            shape: PrimitiveShape::Prop(Prop::AlarmBox),
            size: Prop::AlarmBox.size_m(),
            color,
        };
        let at = Self::person_transform(place, outward_rad);
        let (entity, _) = spawn_replicated(context.world, at, looks);
        let bell = Bell {
            entity,
            place,
            until_s,
        };
        self.bells.ringing.insert((kind, key), bell);
        let (count, line) = match kind {
            BellKind::Burglar => (
                &mut self.bells.watch.rang.0,
                "the burglar alarm of a building went off",
            ),
            BellKind::Fire => (
                &mut self.bells.watch.rang.1,
                "the fire alarm of a building went off",
            ),
        };
        *count += 1;
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// The same as [`Self::offend_if_seen`] for harm to a building, whose alarm tells of it when
    /// nobody saw it, and so does whoever is at home there.
    pub(super) fn offend_at_building(
        &mut self,
        peer: PeerId,
        key: BuildingKey,
        context: &mut ServerContext<'_>,
    ) -> &'static str {
        let seconds = context.clock.simulated_seconds();
        let is_heard = self.is_heard_at_home(key, peer, seconds);
        if is_heard || self.bells.rings(BellKind::Burglar, key) {
            self.offend(peer, Offence::Damage, context)
        } else {
            self.offend_if_seen(peer, Offence::Damage, context)
        }
    }

    /// One tick of `dt` seconds of the alarms, and of those who go out because of one.
    pub(super) fn step_bells(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        self.bells.ticks += 1;
        if self.bells.ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            self.smell_for_fires(context);
            context.world.insert_resource(self.bells.watch.clone());
        }
        self.bells.ringing.retain(|(_, key), bell| {
            // A bell has a battery, and rings in a power cut. What it hung on may have come down.
            let stays = seconds < bell.until_s && !self.ground.has_fallen(key.0, key.1);
            if !stays {
                context.world.despawn(bell.entity);
            }
            stays
        });
        self.bells.watch.ringing = self
            .bells
            .ringing
            .iter()
            .map(|((kind, _), bell)| (*kind, bell.place))
            .collect();
        let mut leavers = std::mem::take(&mut self.bells.leavers);
        leavers.retain_mut(|leaver| {
            let Some(at) = context.world.get_mut::<Transform>(leaver.entity) else {
                return false;
            };
            let to = if leaver.is_out {
                leaver.out
            } else {
                leaver.door
            };
            let frame = LocalFrame::at_ecef(at.translation);
            let way = frame.to_local(to);
            let left_m = way.x.hypot(way.z);
            let goes_m = (LEAVES_M_S * dt).min(left_m);
            if left_m < 0.15 {
                if leaver.is_out {
                    context.world.despawn(leaver.entity);
                    return false;
                }
                leaver.is_out = true;
                return true;
            }
            let share = goes_m / left_m;
            let step = DVec3::new(way.x * share, way.y * share, way.z * share);
            let place = Geodetic::from_ecef(frame.origin + frame.orientation() * step);
            *at = Self::person_transform(place, way.x.atan2(-way.z));
            true
        });
        self.bells.leavers = leavers;
    }

    /// Sets off the fire alarms of the halls near a fire.
    fn smell_for_fires(&mut self, context: &mut ServerContext<'_>) {
        let rules = self.bells.rules;
        let seconds = context.clock.simulated_seconds();
        let smoke = std::mem::take(&mut self.bells.smoke);
        if rules.enabled < 0.5 {
            return;
        }
        let halls = self.halls_near();
        if halls.is_empty() {
            return;
        }
        let mut fires: Vec<DVec3> = self.gas.flames().map(|at| at.to_ecef()).collect();
        for tile in self.ground.built_tiles() {
            let Some((_, kept)) = self.damage.book.tiles().find(|(id, _)| *id == tile.id) else {
                continue;
            };
            let burning = kept
                .iter()
                .filter(|(key, condition)| key.kind == ObjectKind::Tree && condition.burning);
            fires.extend(burning.filter_map(|(key, _)| {
                let tree = tile.trees.get(key.index as usize)?;
                let height_m = f64::from(tree.base_m);
                let (latitude, longitude) = (tree.point.latitude_deg, tree.point.longitude_deg);
                Some(Geodetic::from_degrees(latitude, longitude, height_m).to_ecef())
            }));
        }
        for (key, door, outward_rad) in halls {
            let at = door.to_ecef();
            let is_by = |places: &[DVec3], within_m: f64| {
                places.iter().any(|place| place.distance(at) < within_m)
            };
            if !is_by(&fires, rules.fire_within_m) && !is_by(&smoke, rules.blast_within_m) {
                continue;
            }
            let until_s = seconds + rules.clears_in_s.max(0.0);
            self.ring(BellKind::Fire, key, (door, outward_rad), until_s, context);
            self.go_out(key, (door, outward_rad), context);
        }
    }

    /// Has everybody in a hall go out by its door.
    fn go_out(
        &mut self,
        key: BuildingKey,
        (door, outward_rad): Doorway,
        context: &mut ServerContext<'_>,
    ) {
        let (east, north) = outward_rad.sin_cos();
        let frame = LocalFrame::at(door);
        let out = town::offset(&frame, east * GONE_M, north * GONE_M, door.height_m);
        for entity in self.leave_hall(key) {
            let at = context.world.get::<Transform>(entity);
            let place = at.map(|at| Geodetic::from_ecef(at.translation));
            // Those upstairs are out of sight.
            let is_near =
                place.is_some_and(|place| (place.height_m - door.height_m).abs() < FLOOR_APART_M);
            if !is_near {
                context.world.despawn(entity);
                continue;
            }
            if let Some(Appearance::Figure { kind, .. }) =
                context.world.get_mut::<Appearance>(entity)
            {
                *kind = StandIn::Person;
            }
            self.bells.watch.went_out += 1;
            self.bells.leavers.push(Leaver {
                entity,
                door: door.to_ecef(),
                out: out.to_ecef(),
                is_out: false,
            });
        }
    }
}
