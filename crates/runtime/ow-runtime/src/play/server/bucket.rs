//! A bucket of water on a line under a helicopter.
//!
//! The pilot lets it down, dips it into the sea, a pond or a pool, and lets the water go
//! over a fire. It swings as a pendulum does. Trees that the water falls on stop
//! burning.

use super::craft::{Craft, frame_under};
use super::damage::Damage;
use super::haul::stretched;
use super::{Around, PlayServer};
use crate::{ServerContext, spawn_replicated};
use ow_character::Surroundings;
use ow_entity::Entity;
use ow_flight::{BucketRules, SlungLoad};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, PrimitiveShape, StandIn};

/// How far below the balance point of a helicopter the hook is, in metres.
const HOOK_DOWN_M: f64 = 1.0;
/// How much room there must be under the bucket to let it down, in metres.
const ROOM_M: f64 = 2.0;
/// How large the bucket is, in metres, and its colour, as linear red, green, blue and
/// alpha.
const SIZE_M: Vec3 = Vec3::new(1.1, 1.0, 1.1);
const ORANGE: [f32; 4] = [0.78, 0.16, 0.02, 1.0];
/// How thick the line is drawn, in metres, and its colour.
const LINE_THICK_M: f32 = 0.04;
const LINE_COLOR: [f32; 4] = [0.05, 0.05, 0.05, 1.0];
/// How far under water the bottom of the bucket must be for it to fill, in metres.
const DIPS_M: f64 = 0.25;
/// Less than this in it is nothing, as a share of what it holds.
const EMPTY_SHARE: f64 = 0.02;
/// How wide the falling water is where it leaves, in metres, and its colour.
const COLUMN_M: f32 = 0.6;
const WET: [f32; 4] = [0.05, 0.06, 0.07, 1.0];
/// How often it is looked what the water falls on, in ticks.
const LOOK_EVERY_TICKS: u64 = 6;
/// How long word of it is shown, in seconds.
const TOLD_FOR_S: f64 = 4.0;

/// What buckets have done in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BucketWatch {
    /// How many hang under a helicopter now.
    pub hanging: usize,
    /// How full the fullest is, 0 to 1.
    pub fullest: f64,
    /// How many times one was filled.
    pub filled: u32,
    /// How many trees water out of one put out.
    pub put_out: u32,
}

/// One bucket.
struct Bucket {
    /// The helicopter it hangs under.
    under: Entity,
    /// Its place and its speed, Earth-centred.
    load: SlungLoad,
    /// How full it is, 0 to 1.
    full: f64,
    pail: Entity,
    line: Entity,
    /// The water that runs out of it.
    column: Option<Entity>,
}

/// The buckets of a session.
#[derive(Default)]
pub(super) struct Buckets {
    pub(super) rules: BucketRules,
    hanging: Vec<Bucket>,
    watch: BucketWatch,
}

impl Buckets {
    pub(super) fn new(rules: BucketRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    /// Whether one hangs under a helicopter.
    pub(super) fn hangs_under(&self, helicopter: Entity) -> bool {
        self.hanging.iter().any(|one| one.under == helicopter)
    }

    /// What a pilot is told of the bucket of a flying helicopter, or nothing where there
    /// are none. Low down, where no parachute opens in time, jumping out is not offered.
    pub(super) fn prompt(&self, helicopter: Entity, jumps: bool) -> Option<&'static str> {
        if self.rules.enabled < 0.5 {
            return None;
        }
        let bucket = self.hanging.iter().find(|one| one.under == helicopter);
        Some(match bucket {
            None if !jumps => "Press F to let the water bucket down",
            None => "Press F to let the water bucket down, E to jump out",
            Some(bucket) if bucket.full > EMPTY_SHARE => "Press R to let the water go",
            Some(_) => "Dip the bucket in water. Press F to wind it in",
        })
    }
}

impl Bucket {
    fn take_away(&self, context: &mut ServerContext<'_>) {
        for entity in [self.pail, self.line].into_iter().chain(self.column) {
            context.world.despawn(entity);
        }
    }
}

impl PlayServer {
    /// The helicopter a player flies, off the ground and whole: what it is, and its
    /// place.
    fn flown_by(&self, peer: PeerId) -> Option<(Entity, Geodetic)> {
        let unit = self.crafts.iter().find(|unit| unit.rider == Some(peer))?;
        match unit.craft {
            Craft::Helicopter {
                on_ground, wrecked, ..
            } => (!on_ground && !wrecked).then_some((unit.entity, unit.place)),
            _ => None,
        }
    }

    /// Lets the bucket of the helicopter that a player flies down, or winds it in.
    /// Returns false when they fly none.
    pub(super) fn bucket_pressed(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some((helicopter, place)) = self.flown_by(peer) else {
            return false;
        };
        let rules = self.buckets.rules;
        if rules.enabled < 0.5 {
            return false;
        }
        if self.slings.carries(helicopter) {
            let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
            if let Some(player) = self.players.get_mut(&peer) {
                let words = "Let go of what hangs on the line first.".to_owned();
                player.said = Some((words, until_s));
            }
            return true;
        }
        let hangs = |one: &Bucket| one.under == helicopter;
        if let Some(index) = self.buckets.hanging.iter().position(hangs) {
            self.buckets.hanging.remove(index).take_away(context);
            return true;
        }
        let mut crafts = self.crafts.iter();
        let flown = crafts.find(|unit| unit.entity == helicopter);
        if flown.is_some_and(|unit| self.has_somebody_on_line(unit.net_id)) {
            let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((super::sling::ON_LINE.to_owned(), until_s));
            }
            return true;
        }
        let above_m = self
            .players
            .get(&peer)
            .map_or(0.0, |player| f64::from(player.above_m));
        if above_m < rules.line_m + ROOM_M {
            let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
            if let Some(player) = self.players.get_mut(&peer) {
                let words = "Go higher to let the bucket down.".to_owned();
                player.said = Some((words, until_s));
            }
            return true;
        }
        let hook = hook_of(place);
        let up = LocalFrame::at(place).up;
        let load = SlungLoad {
            at: hook - up * rules.line_m,
            velocity: DVec3::ZERO,
        };
        let pail = Appearance::Figure {
            kind: StandIn::Bucket,
            size: SIZE_M,
            color: ORANGE,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let line = Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size: Vec3::new(LINE_THICK_M, LINE_THICK_M, 1.0),
            color: LINE_COLOR,
        };
        let (pail, _) = spawn_replicated(context.world, stands(load.at), pail);
        let (line, _) = spawn_replicated(context.world, stretched(hook, load.at), line);
        let line_of_log = "a helicopter lets its water bucket down";
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", line_of_log);
        self.buckets.hanging.push(Bucket {
            under: helicopter,
            load,
            full: 0.0,
            pail,
            line,
            column: None,
        });
        true
    }

    /// Lets the water go that hangs under the helicopter a player flies. Returns false
    /// when there is none.
    pub(super) fn pour(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some((helicopter, _)) = self.flown_by(peer) else {
            return false;
        };
        let bucket = self
            .buckets
            .hanging
            .iter_mut()
            .find(|one| one.under == helicopter);
        let Some(bucket) = bucket.filter(|one| one.full > EMPTY_SHARE && one.column.is_none())
        else {
            return false;
        };
        let place = Geodetic::from_ecef(bucket.load.at);
        let falls_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)
            .map_or(0.0, |ground_m| {
                place.height_m - ground_m.max(self.config.ocean.level_m())
            });
        let look = Appearance::Figure {
            kind: StandIn::FallingWater,
            size: Vec3::new(COLUMN_M, falls_m.max(1.0) as f32, COLUMN_M),
            color: WET,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let foot = place_at(place, place.height_m - falls_m);
        let (column, _) = spawn_replicated(context.world, stands(foot.to_ecef()), look);
        bucket.column = Some(column);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a helicopter lets the water in its bucket go",
        );
        true
    }

    /// One tick of the buckets: they swing, fill and run out.
    pub(super) fn step_buckets(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.buckets.rules;
        let looks = context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS);
        let seconds = context.clock.simulated_seconds();
        let mut hanging = std::mem::take(&mut self.buckets.hanging);
        let mut watered: Vec<Geodetic> = Vec::new();
        hanging.retain_mut(|bucket| {
            let unit = self
                .crafts
                .iter()
                .find(|unit| unit.entity == bucket.under && unit.rider.is_some());
            let place = unit.and_then(|unit| match unit.craft {
                Craft::Helicopter {
                    on_ground, wrecked, ..
                } => (!on_ground && !wrecked).then_some(unit.place),
                _ => None,
            });
            let Some(place) = place else {
                bucket.take_away(context);
                return false;
            };
            let below = Geodetic::from_ecef(bucket.load.at);
            let around = Around {
                frame: frame_under(below),
                ground: &self.ground,
                physics: &*context.ports.physics,
                ocean: &self.config.ocean,
                inflow: &self.surges.inflow,
                seconds,
                ignore: None,
                rules: &self.character_rules,
                people: &[],
                ladders: &[],
                stems: &[],
                escalators: (&[], 0.0),
                carried_m_s: DVec3::ZERO,
                traffic: &[],
                others: &[],
            };
            let water_m = around.water_m(0.0, 0.0);
            let ground_m = self
                .ground
                .height_m(below.latitude_rad, below.longitude_rad);
            let frame = around.frame;
            let mut load = SlungLoad {
                at: frame.to_local(bucket.load.at),
                velocity: frame.direction_to_local(bucket.load.velocity),
            };
            load.step(
                dt,
                frame.to_local(hook_of(place)),
                &rules,
                self.gear.nature.gravity_m_s2,
                ground_m,
            );
            bucket.load = SlungLoad {
                at: frame.to_world(load.at),
                velocity: frame.direction_to_world(load.velocity),
            };
            let was_full = bucket.full >= 1.0;
            if water_m.is_some_and(|water_m| load.at.y < water_m - DIPS_M) {
                bucket.full = (bucket.full + dt / rules.fills_s.max(0.1)).min(1.0);
            }
            if bucket.full >= 1.0 && !was_full {
                self.buckets.watch.filled += 1;
            }
            if let Some(column) = bucket.column {
                bucket.full -= dt / rules.pours_s.max(0.1);
                let floor_m = ground_m
                    .unwrap_or(load.at.y)
                    .max(water_m.unwrap_or(f64::MIN));
                let foot = place_at(below, floor_m);
                if let Some(at) = context.world.get_mut::<Transform>(column) {
                    *at = stands(foot.to_ecef());
                }
                if looks && load.at.y - floor_m < rules.falls_from_m {
                    watered.push(foot);
                }
                if bucket.full <= 0.0 {
                    bucket.full = 0.0;
                    bucket.column = None;
                    context.world.despawn(column);
                }
            }
            if let Some(at) = context.world.get_mut::<Transform>(bucket.pail) {
                *at = stands(bucket.load.at);
            }
            if let Some(at) = context.world.get_mut::<Transform>(bucket.line) {
                *at = stretched(hook_of(place), bucket.load.at);
            }
            true
        });
        for place in watered {
            self.car_fires.wet(place, rules.douses_within_m);
            for (tile, index) in self.burning_beside(place, rules.douses_within_m) {
                let key = Damage::tree_key(index);
                let mut condition = self.damage.book.condition(tile, key);
                condition.burning = false;
                self.damage.book.set(tile, key, condition);
                self.buckets.watch.put_out += 1;
            }
        }
        self.buckets.watch.hanging = hanging.len();
        self.buckets.watch.fullest = hanging.iter().map(|one| one.full).fold(0.0, f64::max);
        self.buckets.hanging = hanging;
        context.world.insert_resource(self.buckets.watch);
    }
}

/// The place above or below another at such a height, in metres above the ellipsoid.
fn place_at(place: Geodetic, height_m: f64) -> Geodetic {
    Geodetic { height_m, ..place }
}

/// Where the hook of a helicopter at a place is, in Earth-centred metres.
fn hook_of(place: Geodetic) -> DVec3 {
    place_at(place, place.height_m - HOOK_DOWN_M).to_ecef()
}

/// Something that stands upright at `at`, in Earth-centred metres.
fn stands(at: DVec3) -> Transform {
    let frame = LocalFrame::at(Geodetic::from_ecef(at));
    Transform::from_translation(at).with_rotation(frame.orientation().as_quat())
}
