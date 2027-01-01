//! A light aeroplane whose engine quits over the beach. It glides in along the sand and rolls
//! out there, or comes down in the water just off it. Whoever stands in the way is knocked
//! over. The pilot gets out and can be asked how they are; from the water a rescue crew
//! fetches them, or a player does.

use super::super::PlayServer;
use super::super::decks::plane_parts;
use super::super::far_rescue::Plight;
use super::super::far_rescue::spots::{aside, direction_words};
use super::super::occasions::{Figure, is_in_reach, nearest_m};
use super::super::open_ground::level;
use super::super::struck::Oncoming;
use super::super::town::festive::way_to;
use super::{Due, Offer, Surprise};
use crate::play::server::Player;
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_flight::Descent;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{Quat, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
use std::f64::consts::{FRAC_PI_2, TAU};

/// How high over the sea whoever sees it is at the most, in metres.
const SEES_FROM_M: f64 = 45.0;
/// How far from a player the place where it touches down may be, in metres.
const TOUCHES_AT_M: (f64, f64) = (45.0, 210.0);
/// How far players have to be from its way over the ground when it is chosen, in metres.
const CLEAR_OF_PLAYERS_M: f64 = 14.0;
/// How high over the sea the sand it lands on is, in metres, how steep it may be along the
/// way, as metres up for each metre along, and how far from its way there is nothing that
/// stands, in metres.
const SAND_M: (f64, f64) = (0.7, 5.0);
const SAND_STEEP: f64 = 0.045;
const CLEAR_M: f64 = 9.0;
/// How deep the sea is where it comes down in the water, in metres.
const DEEP_M: f64 = 1.9;
/// Over how much of the way in there is nothing under it, in metres, how far apart the places
/// looked at are, and how far under it everything is at least.
const LOOKED_BACK_M: f64 = 420.0;
const LOOKED_EVERY_M: f64 = 14.0;
const OVER_ALL_M: f64 = 5.0;
/// Over how many metres before it touches down it no longer comes down as steeply.
const FLARES_OVER_M: f64 = 45.0;
/// Over how many metres to each side it is looked which way the ground falls.
const FALLS_OVER_M: f64 = 12.0;
/// How many places and ways are tried at a time.
const TRIES: usize = 90;
/// How often its engine coughs, in seconds, and for how long after it is down.
const COUGHS_EVERY_S: f64 = 1.7;
/// How long after it stands the pilot gets out, in seconds, how far beside it they stand, in
/// metres, and how near one has to be to talk to them.
const GETS_OUT_S: f64 = 3.5;
const BESIDE_M: f64 = 3.4;
const REACH_M: f64 = 3.0;
/// How fast it sinks, in metres per second, how far its nose goes down for each second, in
/// radians, and how deep it is gone, in metres.
const SINKS_M_S: f64 = 0.16;
const NOSE_SINKS_RAD_S: f64 = 0.02;
const GONE_DEEP_M: f64 = 5.0;
/// How far from every player it is no longer there, in metres.
const LEFT_BEYOND_M: f64 = 500.0;
/// How deep it lies in the water while it floats, in metres.
const DRAUGHT_M: f64 = 0.75;
/// Half of how wide and long what hits people is as it rolls, in metres.
const HITS_M: (f32, f32) = (1.0, 4.0);
/// How fast it touches down, in metres per second: it leans as the ground does the more, the
/// slower it rolls.
const ROLLS_FROM_M_S: f64 = 26.0;
const PAINT: [f32; 4] = [0.78, 0.6, 0.08, 1.0];
const PILOT: [f32; 4] = [0.05, 0.09, 0.2, 1.0];

/// How far it has come.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    Coming,
    /// It has stood on the sand or floated for so many seconds.
    Stands(f64),
    /// It has gone down into the water for so many seconds.
    Sinks(f64),
}

pub(super) struct Landing {
    entity: Entity,
    /// Where it touches down and which way it goes.
    touches: Geodetic,
    heading_rad: f64,
    is_ditch: bool,
    since_s: f64,
    coughs_in_s: f64,
    stage: Stage,
    place: Geodetic,
    speed_m_s: f64,
    body: Option<BodyId>,
    pub(super) pilot: Option<Figure>,
}

/// The aeroplane in trouble there is, if any.
#[derive(Default)]
pub(super) struct Landings {
    pub(super) now: Option<Landing>,
    due: Due,
}

impl Landings {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

/// What one runs into of an aeroplane that stands.
fn solid(physics: &mut dyn PhysicsPort, at: Transform, parts: &[(Vec3, Vec3)]) -> Option<BodyId> {
    if !physics.capabilities().collisions {
        return None;
    }
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, at))
        .ok()?;
    for (offset_m, size_m) in parts {
        let shape = Shape::Cuboid {
            half_extents_m: *size_m * 0.5,
        };
        let _ = physics.add_collider(
            body,
            ColliderDesc {
                offset_m: *offset_m,
                ..ColliderDesc::new(shape)
            },
        );
    }
    Some(body)
}

impl PlayServer {
    /// Has an aeroplane have to come down near a player by the sea when it is time.
    pub(super) fn look_for_landings(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let players = self.watchers();
        self.surprises.landing.now.take_if(|landing| {
            let is_gone =
                matches!(landing.stage, Stage::Sinks(sunk_s) if sunk_s * SINKS_M_S > GONE_DEEP_M);
            let is_over = is_gone
                || (landing.stage != Stage::Coming
                    && nearest_m(&players, landing.place.to_ecef()) > LEFT_BEYOND_M);
            if is_over {
                context.world.despawn(landing.entity);
                if let Some(pilot) = &landing.pilot {
                    context.world.despawn(pilot.entity);
                }
                if let Some(body) = landing.body {
                    let _ = context.ports.physics.remove_body(body);
                }
            }
            is_over
        });
        if self.surprises.landing.now.is_some() {
            return;
        }
        let sea_m = self.config.ocean.level_m();
        let near: Vec<Geodetic> = self
            .players
            .values()
            .filter(|player| Self::is_about(player))
            .map(|player| player.place)
            .filter(|at| (at.height_m - sea_m).abs() < SEES_FROM_M)
            .collect();
        let Some(near) = self.place_among(&near) else {
            return;
        };
        let rules = self.surprises.rules.landing;
        let lot = self.surprises.rng.next_f64();
        let when_s = (rules.every_s, rules.not_before_s);
        let is_due = self.surprises.landing.due.step(looked_s, when_s, lot);
        let is_ditch = match asked {
            Some(Surprise::Landing) => false,
            Some(Surprise::Ditching) => true,
            _ if !is_due => return,
            _ => self.surprises.rng.chance(rules.ditch_share.clamp(0.0, 1.0)),
        };
        self.surprises.landing.due.in_s = Some(20.0);
        let weather = self.weather_near(near.to_ecef());
        let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
        if wind_m_s > rules.wind_most_m_s && asked.is_none() {
            return;
        }
        let Some((touches, heading_rad)) = self.runway_near(near, is_ditch, &players) else {
            return;
        };
        let next_s = self.surprises.waits_s(rules.every_s);
        self.surprises.landing.due.in_s = Some(next_s);
        let plane = &self.gear.plane;
        let look = Appearance::Figure {
            kind: StandIn::TroubledPlane,
            size: Vec3::new(
                plane.span_m as f32,
                (plane.gear_height_m * 2.2) as f32,
                plane.length_m as f32,
            ),
            color: PAINT,
            ground_drop: plane.gear_height_m as f32,
            dents: Dents::NONE,
        };
        let runs_m = if is_ditch {
            rules.slides_m
        } else {
            rules.rolls_m
        };
        let descent = rules.descent(0.0, runs_m);
        let (place, at) = self.plane_at(&(touches, heading_rad, is_ditch), &descent, 0.0);
        let (entity, _) = spawn_replicated(context.world, at, look);
        self.surprises.landing.now = Some(Landing {
            entity,
            touches,
            heading_rad,
            is_ditch,
            since_s: 0.0,
            coughs_in_s: 0.0,
            stage: Stage::Coming,
            place,
            speed_m_s: descent.speed_m_s,
            body: None,
            pilot: None,
        });
        Self::log_occasion("an aeroplane comes down", touches, context);
        self.tell_around(touches, context, |player| {
            let (away_m, way_rad) = way_to(player.place, touches);
            let where_to = if is_ditch {
                "in the water"
            } else {
                "on the beach"
            };
            format!(
                "An aeroplane is in trouble! It comes down {where_to}, {away_m:.0} m to the {}.",
                direction_words(way_rad)
            )
        });
    }

    /// Where one can touch down near a place, and which way it goes from there.
    fn runway_near(
        &mut self,
        near: Geodetic,
        is_ditch: bool,
        players: &[ow_math::DVec3],
    ) -> Option<(Geodetic, f64)> {
        let sea_m = self.config.ocean.level_m();
        let rules = self.surprises.rules.landing;
        let frame = level(near);
        let clear = self.clear_around(&frame, TOUCHES_AT_M.1 + 160.0);
        for _ in 0..TRIES {
            let rng = &mut self.surprises.rng;
            let (sin, cos) = rng.range(0.0, TAU).sin_cos();
            let away_m = rng.range(TOUCHES_AT_M.0, TOUCHES_AT_M.1);
            let (either, off_rad) = (rng.chance(0.5), rng.range(-0.06, 0.06));
            let touches = aside(near, sin * away_m, cos * away_m);
            // Along the beach, which is where the ground neither rises nor falls.
            let Some(downhill_rad) = self.downhill_rad(touches) else {
                continue;
            };
            let along_rad = if either { FRAC_PI_2 } else { -FRAC_PI_2 };
            let heading_rad = downhill_rad + along_rad + off_rad;
            let on = |along_m: f64| {
                let (east, north) = heading_rad.sin_cos();
                aside(touches, east * along_m, north * along_m)
            };
            let ground_m = |at: Geodetic| self.ground.height_m(at.latitude_rad, at.longitude_rad);
            let runs_m = if is_ditch {
                rules.slides_m
            } else {
                rules.rolls_m
            } + 20.0;
            let steps = (runs_m / LOOKED_EVERY_M).ceil() as u32;
            let places: Vec<(Geodetic, f64)> = (0..=steps)
                .map(|step| on(f64::from(step) * LOOKED_EVERY_M))
                .map_while(|at| Some((at, ground_m(at)?)))
                .collect();
            if places.len() <= steps as usize {
                continue;
            }
            let has_room = places.iter().all(|(at, _)| {
                clear.is_free(&frame, *at, CLEAR_M)
                    && nearest_m(players, at.to_ecef()) > CLEAR_OF_PLAYERS_M
            });
            let is_right = if is_ditch {
                places.iter().all(|(_, floor_m)| sea_m - floor_m > DEEP_M)
            } else {
                places
                    .iter()
                    .all(|(_, height_m)| (SAND_M.0..SAND_M.1).contains(&(height_m - sea_m)))
                    && places
                        .windows(2)
                        .all(|pair| (pair[0].1 - pair[1].1).abs() < SAND_STEEP * LOOKED_EVERY_M)
            };
            if !has_room || !is_right {
                continue;
            }
            // Nothing is in the way in the last part of its glide.
            let touch_m = if is_ditch { sea_m } else { places[0].1 };
            let back = (LOOKED_BACK_M / LOOKED_EVERY_M) as u32;
            let is_open = (2..back).all(|step| {
                let left_m = f64::from(step) * LOOKED_EVERY_M;
                let at = on(-left_m);
                let glides_m = (left_m - FLARES_OVER_M).max(0.0);
                let up_m = rules.slope * glides_m;
                let ground_m = ground_m(at).unwrap_or(touch_m);
                // A house or a tree under it is no higher than this over the ground.
                let stands_m = if clear.is_free(&frame, at, CLEAR_M) {
                    0.0
                } else {
                    14.0
                };
                ground_m.max(sea_m) + stands_m + OVER_ALL_M * (glides_m / 100.0).min(1.0)
                    <= touch_m + up_m + 1.0
            });
            if is_open {
                let touches = Geodetic {
                    height_m: touch_m,
                    ..touches
                };
                return Some((touches, heading_rad));
            }
        }
        None
    }

    /// Which way the ground falls at a place, as a compass direction in radians.
    fn downhill_rad(&self, at: Geodetic) -> Option<f64> {
        let up_m = |east_m: f64, north_m: f64| {
            let at = aside(at, east_m, north_m);
            self.ground.height_m(at.latitude_rad, at.longitude_rad)
        };
        let east = up_m(FALLS_OVER_M, 0.0)? - up_m(-FALLS_OVER_M, 0.0)?;
        let north = up_m(0.0, FALLS_OVER_M)? - up_m(0.0, -FALLS_OVER_M)?;
        Some((-east).atan2(-north))
    }

    /// Where the aeroplane is on its way down, on the ground under its wheels, and how it is
    /// turned, `sunk_s` seconds after it began to sink.
    fn plane_at(
        &self,
        (touches, heading_rad, is_ditch): &(Geodetic, f64, bool),
        descent: &Descent,
        sunk_s: f64,
    ) -> (Geodetic, Transform) {
        let (sin, cos) = heading_rad.sin_cos();
        let at = aside(*touches, sin * descent.along_m, cos * descent.along_m);
        let gear_m = self.gear.plane.gear_height_m;
        let (mut height_m, mut pitch_rad) = (touches.height_m + descent.up_m, descent.pitch_rad);
        if *is_ditch {
            // It settles into the water as it slows down.
            let settles = if descent.is_down() {
                1.0 - (descent.speed_m_s / ROLLS_FROM_M_S).clamp(0.0, 1.0)
            } else {
                0.0
            };
            height_m = height_m.max(self.config.ocean.level_m());
            height_m -= (gear_m + DRAUGHT_M) * settles + sunk_s * SINKS_M_S;
            pitch_rad -= (sunk_s * NOSE_SINKS_RAD_S).min(0.5);
        } else if descent.is_down() {
            height_m = self
                .ground
                .height_m(at.latitude_rad, at.longitude_rad)
                .unwrap_or(height_m);
        }
        let place = Geodetic { height_m, ..at };
        let wheels = Geodetic {
            height_m: height_m + gear_m,
            ..at
        };
        let mut level = Self::person_transform(wheels, *heading_rad);
        if descent.is_down() && !*is_ditch {
            let lies = self.as_the_ground_lies(place, *heading_rad);
            let share = 1.0 - (descent.speed_m_s / ROLLS_FROM_M_S).clamp(0.0, 1.0);
            let leans = level.rotation.slerp(lies.rotation, share as f32);
            // It stands on its wheels, whichever way is up for it.
            let up = leans.rotate(Vec3::Y).as_dvec3() * gear_m;
            level = Transform::from_translation(place.to_ecef() + up).with_rotation(leans);
        }
        let turned = level.rotation * Quat::from_rotation_x(pitch_rad as f32);
        (place, level.with_rotation(turned))
    }

    pub(super) fn pilot_offer(&self, player: &Player) -> Option<Offer> {
        let pilot = self.surprises.landing.now.as_ref()?.pilot.as_ref()?;
        is_in_reach(player, pilot.place, REACH_M).then_some(Offer::AskPilot)
    }

    pub(super) fn ask_pilot(&mut self) -> String {
        self.surprises.watch.pilots_asked += 1;
        "I am all right. The engine quit over the bay, and this was the only flat place. \
         Thank you for coming!"
            .to_owned()
    }

    pub(super) fn landing_goes_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let watch = &mut self.surprises.watch;
        (watch.aeroplane, watch.pilot) = (None, None);
        let Some(mut landing) = self.surprises.landing.now.take() else {
            return;
        };
        let rules = self.surprises.rules.landing;
        landing.since_s += dt;
        let runs_m = if landing.is_ditch {
            rules.slides_m
        } else {
            rules.rolls_m
        };
        let descent = rules.descent(landing.since_s, runs_m);
        let way = (landing.touches, landing.heading_rad, landing.is_ditch);
        let sunk_s = match landing.stage {
            Stage::Sinks(sunk_s) => sunk_s,
            _ => 0.0,
        };
        let (place, at) = self.plane_at(&way, &descent, sunk_s);
        if (place != landing.place || sunk_s > 0.0)
            && let Some(shown) = context.world.get_mut::<Transform>(landing.entity)
        {
            *shown = at;
        }
        let was_down = landing.speed_m_s <= 0.0;
        (landing.place, landing.speed_m_s) = (place, descent.speed_m_s);
        match &mut landing.stage {
            Stage::Coming => {
                landing.coughs_in_s -= dt;
                if landing.coughs_in_s <= 0.0 && !descent.is_down() {
                    landing.coughs_in_s = COUGHS_EVERY_S;
                    let middle = at.translation;
                    self.noise.make(NoiseKind::Sputter, middle, 0.0);
                }
                if descent.is_down() && descent.speed_m_s > 1.5 {
                    self.is_run_into(&landing, at, descent.speed_m_s);
                }
                if descent.is_still() && !was_down {
                    landing.stage = Stage::Stands(0.0);
                    Self::log_occasion("an aeroplane has come to a stop", place, context);
                    let came_down = &mut self.surprises.watch.came_down;
                    if landing.is_ditch {
                        came_down.1 += 1;
                        let words = "The aeroplane is in the water and does not float for long.";
                        self.tell_near(place, words, context);
                    } else {
                        came_down.0 += 1;
                        let parts = plane_parts(&self.gear);
                        landing.body = solid(context.ports.physics.as_mut(), at, &parts);
                    }
                }
            }
            Stage::Stands(for_s) => {
                *for_s += dt;
                let for_s = *for_s;
                if landing.is_ditch {
                    if for_s > rules.floats_s.max(1.0) {
                        landing.stage = Stage::Sinks(0.0);
                    }
                    // The pilot is out before it goes under.
                    let gets_out_s = GETS_OUT_S.min(rules.floats_s * 0.5);
                    if for_s > gets_out_s && for_s - dt <= gets_out_s {
                        let beside = beside_door(place, landing.heading_rad, BESIDE_M + 3.0);
                        let who = self.surprises.rng.next_u64();
                        self.gets_stuck(Some(who), beside, beside, Plight::OutOfAPlane, context);
                    }
                } else if for_s > GETS_OUT_S && landing.pilot.is_none() {
                    // On the side from which somebody comes.
                    let players = self.watchers();
                    let sides = [BESIDE_M, -BESIDE_M]
                        .map(|out_m| beside_door(place, landing.heading_rad, out_m));
                    let [left_m, right_m] = sides.map(|at| nearest_m(&players, at.to_ecef()));
                    let beside = sides[usize::from(right_m < left_m)];
                    let height_m = self
                        .ground
                        .height_m(beside.latitude_rad, beside.longitude_rad);
                    let beside = Geodetic {
                        height_m: height_m.unwrap_or(beside.height_m),
                        ..beside
                    };
                    let look = (StandIn::Person, self.person_size(), PILOT);
                    let faces_rad = way_to(beside, place).1;
                    landing.pilot = Some(Figure::new(context.world, look, (beside, faces_rad)));
                }
            }
            Stage::Sinks(sunk_s) => *sunk_s += dt,
        }
        let watch = &mut self.surprises.watch;
        watch.aeroplane = Some((landing.place, landing.speed_m_s));
        watch.pilot = landing.pilot.as_ref().map(|pilot| pilot.place);
        self.surprises.landing.now = Some(landing);
    }

    /// Knocks over whoever is in its way on the ground.
    fn is_run_into(&mut self, landing: &Landing, at: Transform, speed_m_s: f64) {
        let ahead = LocalFrame::at(landing.place)
            .direction_to_world(ow_character::heading_vector(landing.heading_rad));
        self.blasts.push(Oncoming {
            by: None,
            name: "an aeroplane",
            in_traffic: false,
            middle: at.translation,
            rotation: at.rotation,
            velocity: (ahead * speed_m_s).as_vec3(),
            half_m: HITS_M,
        });
    }
}

/// The place so far to the left, or less than nothing for the right, of an aeroplane, just behind its wing.
fn beside_door(place: Geodetic, heading_rad: f64, out_m: f64) -> Geodetic {
    super::super::occasions::from_there(place, heading_rad, (-out_m, -1.2))
}
