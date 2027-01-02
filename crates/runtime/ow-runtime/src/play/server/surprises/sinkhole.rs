//! A road that falls in: some minutes after a water main has burst under it, or when the
//! ground is soaked. It cracks and sags first, which gives whoever stands there the time to get
//! away. Then the ground is open: one can fall in, and walk out where the earth has slipped.
//! Drivers keep out of the lane, cones are put round it, and it is filled in once nobody has
//! been near for long.

use super::super::PlayServer;
use super::super::occasions::nearest_m;
use super::super::scenes::{ReportScene, SceneKind};
use super::super::town::festive::way_to;
use super::{Due, Surprise};
use crate::opening::Opening;
use crate::play::server::far_rescue::spots::{aside, direction_words};
use crate::surprise_mesh::SAGS_M;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::Material;
use ow_entity::Entity;
use ow_geo::Geodetic;
use ow_math::{SeededRng, Transform, Vec3};
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
use std::f64::consts::TAU;

/// How far off a player it likes best to be, and at most, in metres, and how far from one it
/// stays.
const LIKES_M: f64 = 24.0;
const WITHIN_M: f64 = 95.0;
const CLEAR_OF_PLAYERS_M: f64 = 9.0;
/// How far into the road from its edge its middle is, in metres.
const INTO_ROAD_M: f64 = 0.7;
/// How steep a road may be that falls in, in radians.
const LEVEL_RAD: f64 = 0.07;
/// It is as deep as this share of how wide it is at the most.
const DEEP_SHARE: f64 = 0.46;
/// How near anybody keeps it from being filled in, in metres.
const NEAR_M: f64 = 130.0;
/// How many cones stand round it, how far out, in metres, and how far players are when they
/// are put there.
const CONES: u32 = 9;
const CONES_OUT_M: f64 = 1.3;
const UNSEEN_M: f64 = 45.0;
const CONE_M: Vec3 = Vec3::new(0.38, 0.74, 0.38);
const ORANGE: [f32; 4] = [0.85, 0.2, 0.02, 1.0];
/// Mixed into the session's seed for the hours in which the ground gives way.
const WET_SALT: u64 = 0x7365_6570_7300;

struct Hole {
    at: Geodetic,
    size: Vec3,
    /// Which one of the session it is.
    number: u64,
    sags_for_s: f64,
    is_open: bool,
    minded_s: f64,
    entity: Entity,
    cones: Vec<Entity>,
}

/// The hole there is, if any.
#[derive(Default)]
pub(super) struct Sinkholes {
    now: Option<Hole>,
    /// Where and when a main that burst has washed the ground out, in seconds of play.
    washed_out: Option<(Geodetic, f64)>,
    hour: Option<i64>,
    due: Due,
    many: u64,
}

impl Sinkholes {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

fn look_of(kind: StandIn, size: Vec3) -> Appearance {
    Appearance::Figure {
        kind,
        size,
        color: ORANGE,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

impl PlayServer {
    /// A water main has burst at a place: the ground there may give way later.
    pub(in crate::play::server) fn is_washed_out(&mut self, at: Geodetic, now_s: f64) {
        let rules = self.surprises.rules.sinkhole;
        let gives_way = self
            .surprises
            .rng
            .chance(rules.after_main_share.clamp(0.0, 1.0));
        if rules.enabled >= 0.5 && gives_way {
            self.surprises.holes.washed_out = Some((at, now_s + rules.after_main_s.max(0.0)));
        }
    }

    /// Where a road has fallen in and how far across that is, in metres.
    pub(in crate::play::server) fn fallen_in(&self) -> impl Iterator<Item = (Geodetic, f64)> {
        let hole = self.surprises.holes.now.iter();
        hole.map(|hole| (hole.at, f64::from(hole.size.x)))
    }

    /// Has a road fall in when it is due, and fills in what nobody is near.
    pub(super) fn look_for_sinkholes(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let now_s = context.clock.simulated_seconds();
        let players = self.watchers();
        let rules = self.surprises.rules.sinkhole;
        if let Some(hole) = &mut self.surprises.holes.now {
            if nearest_m(&players, hole.at.to_ecef()) < NEAR_M {
                hole.minded_s = now_s;
            } else if hole.is_open && now_s - hole.minded_s > rules.open_s.max(0.0) {
                context.world.despawn(hole.entity);
                for cone in &hole.cones {
                    context.world.despawn(*cone);
                }
                self.ground.open_at(Vec::new());
                self.surprises.holes.now = None;
            }
            return;
        }
        let is_asked = asked == Some(Surprise::Sinkhole);
        let mut at = None;
        if let Some((washed_out, due_s)) = self.surprises.holes.washed_out
            && now_s >= due_s
        {
            self.surprises.holes.washed_out = None;
            at = Some(washed_out);
        }
        let hour = (self.world_time(now_s).julian_day() * 24.0).floor() as i64;
        let is_new_hour = self
            .surprises
            .holes
            .hour
            .replace(hour)
            .is_some_and(|last| last != hour);
        let gives_way = is_new_hour && {
            let growth = self.year.growth();
            let wet = 0.3 * growth.topsoil + 0.7 * growth.subsoil;
            let seed = self.config.weather_seed ^ WET_SALT;
            SeededRng::new(seed)
                .fork(hour.unsigned_abs())
                .chance(rules.chance(1.0, wet))
        };
        let lot = self.surprises.rng.next_f64();
        let is_due = !players.is_empty()
            && (self.surprises.holes.due).step(looked_s, (rules.every_s, 0.0), lot);
        if is_due {
            let next_s = self.surprises.waits_s(rules.every_s);
            self.surprises.holes.due.in_s = Some(next_s);
        }
        if at.is_none() && (is_asked || gives_way || is_due) {
            let kerb = self
                .traffic
                .kerb_near(&players, (LIKES_M, WITHIN_M), CLEAR_OF_PLAYERS_M);
            at = kerb.map(|(at, way_rad)| {
                let (sin, cos) = way_rad.sin_cos();
                // To the left of who drives there is the road.
                aside(at, -cos * INTO_ROAD_M, sin * INTO_ROAD_M)
            });
        }
        if let Some(at) = at {
            self.begins_to_sag(at, now_s, context);
        }
    }

    fn begins_to_sag(&mut self, at: Geodetic, now_s: f64, context: &mut ServerContext<'_>) {
        let rules = self.surprises.rules.sinkhole;
        let across_m = rules.across_m(self.surprises.rng.next_f64());
        let deep_m = rules.deep_m.clamp(0.8, 6.0).min(across_m * DEEP_SHARE);
        let Some(height_m) = self.ground.height_m(at.latitude_rad, at.longitude_rad) else {
            return;
        };
        let at = Geodetic { height_m, ..at };
        // To the millimetre, as it comes over the wire.
        let across_m = (across_m * 1_000.0).round() / 1_000.0;
        let size = Vec3::new(across_m as f32, deep_m as f32, across_m as f32);
        let lies = self.as_the_ground_lies(at, 0.0);
        let is_level = self.slope_rad(at).is_some_and(|slope| slope < LEVEL_RAD);
        let has_nothing_near = self.is_clear_of_buildings(at, across_m * 0.5 + 1.0)
            && !self.ground.has_tunnel(at.latitude_rad, at.longitude_rad)
            && self.ground.has_whole(&Opening::new(lies, size));
        if !is_level || !has_nothing_near {
            context.ports.telemetry.log(
                ow_port_telemetry::Severity::Info,
                "play",
                "a road would have fallen in, but not where it is steep or something stands",
            );
            return;
        }
        let sags = look_of(StandIn::Sagging, Vec3::new(size.x, SAGS_M, size.z));
        let (entity, _) = spawn_replicated(context.world, lies, sags);
        self.surprises.holes.many += 1;
        self.surprises.holes.now = Some(Hole {
            at,
            size,
            number: self.surprises.holes.many,
            sags_for_s: 0.0,
            is_open: false,
            minded_s: now_s,
            entity,
            cones: Vec::new(),
        });
        self.noise
            .make(NoiseKind::Broke(Material::Concrete), at.to_ecef(), 2.0e4);
        Self::log_occasion("a road sags", at, context);
        self.tell_around(at, context, |player| {
            let (away_m, way_rad) = way_to(player.place, at);
            format!(
                "The road cracks and sags, {away_m:.0} m to the {}. Keep away!",
                direction_words(way_rad)
            )
        });
    }

    pub(super) fn sinkhole_goes_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let sags_s = self.surprises.rules.sinkhole.sags_s.max(0.0);
        self.surprises.watch.sinkhole = None;
        let Some(mut hole) = self.surprises.holes.now.take() else {
            return;
        };
        hole.sags_for_s += dt;
        if !hole.is_open && hole.sags_for_s >= sags_s {
            let lies = context.world.get::<Transform>(hole.entity).copied();
            let lies = lies.unwrap_or_else(|| self.as_the_ground_lies(hole.at, 0.0));
            self.ground
                .open_at(vec![(hole.number, Opening::new(lies, hole.size))]);
            // Shown once there is something to fall into.
            if self.ground.is_opened(hole.number) {
                hole.is_open = true;
                if let Some(shown) = context.world.get_mut::<Appearance>(hole.entity) {
                    *shown = look_of(StandIn::Sinkhole, hole.size);
                }
                self.surprises.watch.sinkholes += 1;
                self.noise.make(
                    NoiseKind::Broke(Material::Concrete),
                    hole.at.to_ecef(),
                    4.0e5,
                );
                Self::log_occasion("a road falls in", hole.at, context);
                self.tell_near(hole.at, "The road has fallen in!", context);
                let asked = ReportScene {
                    place: hole.at,
                    reaches_m: f64::from(hole.size.x) * 0.5,
                    kind: SceneKind::Sinkhole,
                };
                self.report_scene(asked, context);
            }
        }
        if hole.is_open && hole.cones.is_empty() {
            let players = self.watchers();
            if nearest_m(&players, hole.at.to_ecef()) > UNSEEN_M {
                hole.cones = self.cones_round(&hole, context);
            }
        }
        let across_m = f64::from(hole.size.x);
        self.surprises.watch.sinkhole = Some((hole.at, across_m, hole.is_open));
        self.surprises.holes.now = Some(hole);
    }

    fn cones_round(&self, hole: &Hole, context: &mut ServerContext<'_>) -> Vec<Entity> {
        let out_m = f64::from(hole.size.x) * 0.55 + CONES_OUT_M;
        (0..CONES)
            .map(|cone| {
                let turn = f64::from(cone) / f64::from(CONES) * TAU;
                let at = aside(hole.at, turn.sin() * out_m, turn.cos() * out_m);
                let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad);
                let at = Geodetic {
                    height_m: height_m.unwrap_or(hole.at.height_m),
                    ..at
                };
                let place = Self::person_transform(at, turn);
                spawn_replicated(context.world, place, look_of(StandIn::Cone, CONE_M)).0
            })
            .collect()
    }
}
