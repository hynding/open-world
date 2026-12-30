//! Sandcastles that players build on the beach with a bucket and a spade.
//!
//! Each bucketful adds what comes next to the castle in front of the player, or begins one.
//! It lasts as long as nobody walks or drives over it, nothing goes off beside it and the sea
//! does not come up to it. What is left is a heap of sand, which the sea or some time levels.

use super::PlayServer;
use super::town::apart;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::{
    CASTLE_PARTS, CastlePart, Material, SandcastleRules, castle_part, heap_size_m,
};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::Effect;
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, Dents, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::f64::consts::PI;

/// How far in front of the player a new castle has its middle, and how far from there one
/// that stands is still built on, in metres.
const AHEAD_M: f64 = 1.3;
const SAME_CASTLE_M: f64 = 0.9;
/// How near the middle of a castle somebody treads on it, and how near the middle of a car
/// runs it down, in metres.
const TROD_M: f64 = 0.5;
const RUN_DOWN_M: f64 = 1.6;
/// How far above or below it whoever treads on it may be, in metres.
const UP_DOWN_M: f64 = 0.8;
/// The pressure of a blast that levels one, in kilopascals.
const BLOWN_KPA: f64 = 2.0;
/// How high over the tide the swell runs up the sand, in metres.
const RUNS_UP_M: f64 = 0.25;
/// Somebody nearer than this keeps a castle from going, in metres.
const NEAR_M: f64 = 60.0;
/// The most castles there are at once; the oldest makes way.
const MOST: usize = 24;
/// How often it is looked whether somebody treads on one, in ticks.
const LOOK_EVERY_TICKS: u64 = 6;
/// How long the heap that is left of one stays, in seconds.
const HEAP_LASTS_S: f64 = 180.0;
/// How much sand each part of one leaves, in litres.
const PART_L: f64 = 9.0;
/// How far the foot of a part goes into the sand, in metres.
const SUNK_M: f64 = 0.012;
/// How long word of a castle is shown, in seconds.
const TOLD_FOR_S: f64 = 3.0;
/// How hard a bucket is clapped down, in joules.
const CLAP_J: f64 = 12.0;
/// Damp sand and dry, as linear red, green, blue and alpha.
const DAMP: [f32; 4] = [0.42, 0.33, 0.2, 1.0];
const DRY: [f32; 4] = [0.6, 0.52, 0.36, 1.0];
/// The red of the flag.
const PAPER: [f32; 4] = [0.75, 0.06, 0.05, 1.0];

/// What has come of sandcastles in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SandcastleWatch {
    /// How many stand, and how many parts they have together.
    pub standing: usize,
    /// See `standing`.
    pub parts: usize,
    /// How many were finished.
    pub finished: u32,
    /// How many were trodden, driven or blown down.
    pub levelled: u32,
    /// How many the sea took.
    pub washed_away: u32,
}

/// One castle, or the heap that is left of one.
struct Castle {
    at: Geodetic,
    heading_rad: f64,
    parts: Vec<Entity>,
    /// The second of play in which it became a heap.
    heap_since_s: Option<f64>,
    /// When somebody last built on it or was near it, in seconds of play.
    minded_s: f64,
}

/// The sandcastles of a session.
pub(super) struct Castles {
    pub(super) rules: SandcastleRules,
    castles: Vec<Castle>,
    watch: SandcastleWatch,
}

impl Castles {
    pub(super) fn new(rules: SandcastleRules) -> Self {
        Self {
            rules,
            castles: Vec::new(),
            watch: SandcastleWatch::default(),
        }
    }
}

fn look_of(part: CastlePart) -> Appearance {
    let (prop, color) = match part {
        CastlePart::Keep => (Prop::SandKeep, DAMP),
        CastlePart::Tower => (Prop::SandTower, DAMP),
        CastlePart::Wall => (Prop::SandWall, DAMP),
        CastlePart::Flag => (Prop::PaperFlag, PAPER),
    };
    Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size: part.size_m(),
        color,
    }
}

impl PlayServer {
    /// The strike control of somebody with a bucket and spade in the hand, who looks along
    /// `heading_rad`: builds on the castle in front of them. Returns false when they have
    /// none, or cannot use it.
    pub(super) fn mould(
        &mut self,
        peer: PeerId,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.castles.rules;
        let seconds = context.clock.simulated_seconds();
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let has_bucket = player
            .inventory
            .held(&self.town.catalogue)
            .is_some_and(|item| item.effect == Effect::Mould);
        if rules.enabled < 0.5
            || !has_bucket
            || !Self::has_hands_free(player)
            || player.holds.is_some()
        {
            return false;
        }
        if seconds < player.digs_from_s {
            return true;
        }
        if player.character.stamina_s < rules.stamina_s {
            self.tell_builder(peer, "You have to catch your breath first.", seconds);
            return true;
        }
        let frame = LocalFrame::at(player.place);
        let ahead = ow_character::heading_vector(heading_rad) * AHEAD_M;
        let spot = self
            .soft_ground_at(&frame, ahead, player.place.height_m)
            .filter(|at| self.is_sand(*at));
        let Some(spot) = spot else {
            self.tell_builder(peer, "It takes the sand of a beach.", seconds);
            return true;
        };
        let here = spot.to_ecef();
        let near = self.castles.castles.iter().position(|castle| {
            castle.heap_since_s.is_none() && castle.at.to_ecef().distance(here) < SAME_CASTLE_M
        });
        let index = near.unwrap_or_else(|| self.begin_castle(spot, heading_rad, context));
        let Some(castle) = self.castles.castles.get(index) else {
            return false;
        };
        let number = castle.parts.len();
        let Some((part, out_m, turn_rad)) = castle_part(number) else {
            self.tell_builder(peer, "It is finished. Mind your feet.", seconds);
            return true;
        };
        let lies = self.on_the_sand(castle, out_m, turn_rad, part.size_m());
        let entity = spawn_replicated(context.world, lies, look_of(part)).0;
        self.noise
            .make(NoiseKind::Broke(Material::Soil), here, CLAP_J);
        if let Some(castle) = self.castles.castles.get_mut(index) {
            castle.parts.push(entity);
            castle.minded_s = seconds;
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.digs_from_s = seconds + rules.every_s.max(0.0);
            player.character.facing_rad = heading_rad;
            player.character.stamina_s -= rules.stamina_s.max(0.0);
        }
        if number + 1 == CASTLE_PARTS {
            self.castles.watch.finished += 1;
            self.tell_builder(
                peer,
                "The flag is up: your sandcastle is finished.",
                seconds,
            );
            let told = format!(
                "a player finished a sandcastle at {:.6}, {:.6}",
                spot.latitude_deg(),
                spot.longitude_deg()
            );
            context.ports.telemetry.log(Severity::Info, "play", &told);
        }
        true
    }

    fn tell_builder(&mut self, peer: PeerId, what: &str, seconds: f64) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((what.to_owned(), seconds + TOLD_FOR_S));
        }
    }

    /// Begins a castle whose gate faces whoever looks at it along `heading_rad`, and returns
    /// its number.
    fn begin_castle(
        &mut self,
        at: Geodetic,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> usize {
        if self.castles.castles.len() >= MOST {
            for part in self.castles.castles.remove(0).parts {
                context.world.despawn(part);
            }
        }
        self.castles.castles.push(Castle {
            at,
            heading_rad: heading_rad + PI,
            parts: Vec::new(),
            heap_since_s: None,
            minded_s: context.clock.simulated_seconds(),
        });
        self.castles.castles.len() - 1
    }

    /// Something of a size, in metres, that stands on the sand by a castle, so far out from
    /// its middle.
    fn on_the_sand(&self, castle: &Castle, out_m: DVec3, turn_rad: f64, size_m: Vec3) -> Transform {
        let frame = LocalFrame::at(castle.at);
        let turned = DQuat::from_rotation_y(-castle.heading_rad);
        let flat = turned * DVec3::new(out_m.x, 0.0, out_m.z);
        let there = Geodetic::from_ecef(frame.to_world(flat));
        let ground_m = self
            .ground
            .height_m(there.latitude_rad, there.longitude_rad)
            .unwrap_or(castle.at.height_m);
        let up_m = ground_m - castle.at.height_m + out_m.y + f64::from(size_m.y) * 0.5 - SUNK_M;
        let middle = flat + DVec3::new(0.0, up_m, 0.0);
        let turned = frame.orientation() * turned * DQuat::from_rotation_y(turn_rad);
        Transform::from_translation(frame.to_world(middle)).with_rotation(turned.as_quat())
    }

    /// Makes a heap of a castle.
    fn level_castle(&mut self, index: usize, how: &str, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let Some(castle) = self.castles.castles.get_mut(index) else {
            return;
        };
        let (at, heading_rad) = (castle.at, castle.heading_rad);
        let parts = std::mem::take(&mut castle.parts);
        castle.heap_since_s = Some(seconds);
        let (across_m, high_m) = heap_size_m(parts.len() as f64 * PART_L);
        for part in parts {
            context.world.despawn(part);
        }
        let look = Appearance::Figure {
            kind: StandIn::Heap,
            size: Vec3::new(across_m as f32, high_m as f32, across_m as f32),
            color: DRY,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let lies = self.as_the_ground_lies(at, heading_rad);
        let heap = spawn_replicated(context.world, lies, look).0;
        if let Some(castle) = self.castles.castles.get_mut(index) {
            castle.parts.push(heap);
        }
        self.castles.watch.levelled += 1;
        self.noise
            .make(NoiseKind::Broke(Material::Soil), at.to_ecef(), CLAP_J);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", &format!("a sandcastle was {how}"));
    }

    /// Levels the castles where a blast, as the pressure in kilopascals at a place, is too
    /// strong for them.
    pub(super) fn blow_castles_down(
        &mut self,
        kpa_at: &dyn Fn(DVec3) -> f64,
        context: &mut ServerContext<'_>,
    ) {
        for index in 0..self.castles.castles.len() {
            let is_hit = self.castles.castles.get(index).is_some_and(|castle| {
                castle.heap_since_s.is_none() && kpa_at(castle.at.to_ecef()) >= BLOWN_KPA
            });
            if is_hit {
                self.level_castle(index, "blown down", context);
            }
        }
    }

    /// Who or what is on a castle, if anybody is.
    fn treads_on(&self, castle: &Castle) -> Option<&'static str> {
        let is_on = |at: Geodetic, within_m: f64| {
            let (away_m, up_m) = apart(castle.at, at);
            away_m < within_m && up_m.abs() < UP_DOWN_M
        };
        let mut people = self
            .players
            .values()
            .map(|player| player.place)
            .chain(self.town.people_at().map(Geodetic::from_ecef));
        if people.any(|at| is_on(at, TROD_M)) {
            return Some("trodden down");
        }
        self.car_spots()
            .into_iter()
            .any(|at| is_on(at, RUN_DOWN_M))
            .then_some("run down")
    }

    /// One tick of the castles: levels those that somebody is on, and takes those away that
    /// the sea has reached or that have been left for long.
    pub(super) fn step_castles(&mut self, context: &mut ServerContext<'_>) {
        if !self.castles.castles.is_empty()
            && context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS)
        {
            let on: Vec<(usize, &'static str)> = (0..)
                .zip(&self.castles.castles)
                .filter(|(_, castle)| castle.heap_since_s.is_none())
                .filter_map(|(index, castle)| Some((index, self.treads_on(castle)?)))
                .collect();
            for (index, how) in on {
                self.level_castle(index, how, context);
            }
            self.clear_castles(context);
        }
        let standing = self.castles.castles.iter();
        let standing = standing.filter(|castle| castle.heap_since_s.is_none());
        self.castles.watch.standing = standing.clone().count();
        self.castles.watch.parts = standing.map(|castle| castle.parts.len()).sum();
        context.world.insert_resource(self.castles.watch);
    }

    fn clear_castles(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let reaches_m = self.config.ocean.level_m() + RUNS_UP_M;
        let watchers = self.watchers();
        let lasts_s = self.castles.rules.lasts_s.max(0.0);
        let mut washed_away = 0;
        self.castles.castles.retain_mut(|castle| {
            let here = castle.at.to_ecef();
            if watchers.iter().any(|at| at.distance(here) < NEAR_M) {
                castle.minded_s = seconds;
            }
            let is_dry = castle.at.height_m > reaches_m;
            let stays = is_dry
                && seconds - castle.minded_s <= lasts_s
                && castle
                    .heap_since_s
                    .is_none_or(|since_s| seconds - since_s <= HEAP_LASTS_S);
            if !stays {
                washed_away += u32::from(!is_dry && castle.heap_since_s.is_none());
                for part in &castle.parts {
                    context.world.despawn(*part);
                }
            }
            stays
        });
        if washed_away > 0 {
            self.castles.watch.washed_away += washed_away;
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "the sea took a sandcastle");
        }
    }
}
