//! A driver who has turned into a street the wrong way. They come along against the traffic
//! until somebody comes toward them or a player is close by, brake hard, need a moment, turn
//! round where they are, and stand at the side until nobody is near any more.

use super::super::PlayServer;
use super::super::occasions::nearest_m;
use super::super::struck::Oncoming;
use super::super::town::festive::way_to;
use super::super::traffic::{car_transform, stood_on};
use super::{Due, Surprise};
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3, wrap_angle};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, Shape};
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
use std::f64::consts::PI;

/// How large the car is and how far over the road its middle, in metres, and its colour.
const CAR_M: Vec3 = Vec3::new(1.8, 1.54, 4.09);
const DROP_M: f32 = 0.52;
const COLOR: [f32; 4] = [0.5, 0.52, 0.5, 1.0];
/// How near a player has to be to be told of them, in metres.
const TOLD_WITHIN_M: f64 = 75.0;
/// How far to each side of their way somebody is in it, in metres.
const ASIDE_M: f64 = 3.4;
/// How near a player on foot or in a car one way or another has them wake up, in metres.
const STARTLES_M: f64 = 9.0;
/// How often drivers who meet them honk, in seconds.
const HONKS_EVERY_S: f64 = 2.2;
/// How far from everybody they are when they are gone, in metres.
const UNSEEN_M: f64 = 120.0;
/// How far to the side they pull over while they turn, in metres.
const PULLS_OVER_M: f64 = 1.1;

/// What they are about.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Does {
    /// They go on and have noticed nothing.
    Drives,
    /// They brake, or stand there for so many seconds more.
    Gathers(f64),
    /// They turn round, and have so many seconds left.
    Turns(f64),
    /// They stand at the side the right way round.
    Stands,
}

/// A driver who came the wrong way.
pub(in crate::play::server) struct Driver {
    way: Vec<(Geodetic, f64)>,
    gone_m: f64,
    does: Does,
    /// The heading they had when they began to turn, in radians.
    from_rad: f64,
    honks_in_s: f64,
    is_told: bool,
    entity: Entity,
    body: Option<BodyId>,
    pub(in crate::play::server) place: Geodetic,
    pub(in crate::play::server) heading_rad: f64,
    pub(in crate::play::server) speed_m_s: f64,
    /// Half the width and half the length of their car, in metres.
    pub(in crate::play::server) half_m: (f64, f64),
}

/// The driver there is, if any.
#[derive(Default)]
pub(super) struct Astray {
    now: Option<Driver>,
    due: Due,
}

impl Astray {
    pub(super) fn has_one(&self) -> bool {
        self.now.is_some()
    }
}

/// How far apart the places of the way are, in metres, as it was asked for.
fn apart_m(way: &[(Geodetic, f64)]) -> f64 {
    match way {
        [(a, _), (b, _), ..] => a.to_ecef().distance(b.to_ecef()).max(0.1),
        _ => 1.0,
    }
}

impl Driver {
    fn is_at(&self) -> Transform {
        car_transform(stood_on(self.place, DROP_M), self.heading_rad, 0.0)
    }

    /// The place so far along their way, and the heading there, in radians.
    fn along(&self, gone_m: f64) -> Option<(Geodetic, f64)> {
        let at = gone_m / apart_m(&self.way);
        let (from, share) = (at.floor() as usize, at.fract());
        let (a, heading_rad) = *self.way.get(from)?;
        let (b, _) = *self.way.get(from + 1)?;
        let (a_m, b_m) = (a.to_ecef(), b.to_ecef());
        Some((Geodetic::from_ecef(a_m + (b_m - a_m) * share), heading_rad))
    }

    /// Whether something at a place is before them and nearer than so many metres.
    fn has_before(&self, at: Geodetic, within_m: f64) -> bool {
        let to = LocalFrame::at(self.place).to_local(at.to_ecef());
        let way = ow_character::heading_vector(self.heading_rad);
        let ahead_m = to.x * way.x + to.z * way.z;
        let aside_m = to.x * way.z - to.z * way.x;
        (0.5..within_m).contains(&ahead_m) && aside_m.abs() < ASIDE_M && to.y.abs() < 4.0
    }

    /// Their car as whoever is in its way meets it.
    pub(in crate::play::server) fn oncoming(&self, reach_m: f32) -> Oncoming {
        let at = self.is_at();
        Oncoming {
            by: None,
            name: "a car",
            in_traffic: true,
            middle: at.translation,
            rotation: at.rotation,
            velocity: at.rotation * Vec3::new(0.0, 0.0, -(self.speed_m_s as f32)),
            half_m: (
                self.half_m.0 as f32 + reach_m,
                self.half_m.1 as f32 + reach_m,
            ),
        }
    }
}

impl PlayServer {
    /// Whoever comes the wrong way, if somebody does.
    pub(in crate::play::server) fn astray(&self) -> impl Iterator<Item = &Driver> {
        self.surprises.astray.now.iter()
    }

    /// Has a driver turn into a street the wrong way when that is due.
    pub(super) fn look_for_the_astray(
        &mut self,
        asked: Option<Surprise>,
        looked_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let players = self.watchers();
        if self.surprises.astray.has_one() || players.is_empty() {
            return;
        }
        let rules = self.surprises.rules.wrong_way;
        let lot = self.surprises.rng.next_f64();
        let often = (rules.every_s, rules.not_before_s);
        let is_due = (self.surprises.astray.due).step(looked_s, often, lot);
        if !is_due && asked != Some(Surprise::WrongWay) {
            return;
        }
        let Some(way) = self.traffic.wrong_way_near(&players) else {
            return;
        };
        let Some((place, heading_rad)) = way.first().copied() else {
            return;
        };
        self.surprises.astray.due.in_s = Some(self.surprises.waits_s(rules.every_s));
        let half_m = (f64::from(CAR_M.x) * 0.5, f64::from(CAR_M.z) * 0.5);
        let at = car_transform(stood_on(place, DROP_M), heading_rad, 0.0);
        let look = Appearance::Figure {
            kind: StandIn::Car,
            size: CAR_M,
            color: COLOR,
            ground_drop: DROP_M,
            dents: Dents::NONE,
        };
        let physics = context.ports.physics.as_mut();
        let body = physics
            .create_body(BodyDesc::new(BodyKind::Kinematic, at))
            .ok()
            .inspect(|body| {
                let half_extents_m = CAR_M * 0.5;
                let shape = Shape::Cuboid { half_extents_m };
                let _ = physics.add_collider(*body, ColliderDesc::new(shape));
            });
        let driver = Driver {
            way,
            gone_m: 0.0,
            does: Does::Drives,
            from_rad: heading_rad,
            honks_in_s: 0.0,
            is_told: false,
            entity: spawn_replicated(context.world, at, look).0,
            body,
            place,
            heading_rad,
            speed_m_s: rules.speed_m_s.max(0.5),
            half_m,
        };
        Self::log_occasion("a driver comes the wrong way", place, context);
        self.surprises.astray.now = Some(driver);
    }

    /// Whether somebody comes toward a driver, and where the nearest who could honk is.
    fn comes_toward(&self, driver: &Driver, within_m: f64) -> (bool, Option<DVec3>) {
        let cars = self.traffic.places().map(|(_, at, ..)| at);
        let ahead: Vec<Geodetic> = cars.filter(|at| driver.has_before(*at, within_m)).collect();
        let here = driver.place.to_ecef();
        let honks = (ahead.iter().map(|at| at.to_ecef()))
            .min_by(|a, b| a.distance(here).total_cmp(&b.distance(here)));
        let meets_player = self.players.values().any(|player| {
            let is_out = player.world_known && !player.is_below();
            let away_m = player.place.to_ecef().distance(here);
            is_out && (driver.has_before(player.place, within_m) || away_m < STARTLES_M)
        });
        (honks.is_some() || meets_player, honks)
    }

    pub(super) fn astray_goes_on(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.surprises.watch.wrong_way = None;
        let Some(mut driver) = self.surprises.astray.now.take() else {
            return;
        };
        let rules = self.surprises.rules.wrong_way;
        let players = self.watchers();
        let away_m = nearest_m(&players, driver.place.to_ecef());
        let is_over = driver.does == Does::Stands || driver.speed_m_s <= 0.0;
        if players.is_empty() || (is_over && away_m > UNSEEN_M) {
            context.world.despawn(driver.entity);
            if let Some(body) = driver.body {
                let _ = context.ports.physics.remove_body(body);
            }
            return;
        }
        let (is_met, honks) = self.comes_toward(&driver, rules.notices_within_m.max(6.0));
        driver.honks_in_s -= dt;
        if let Some(at) = honks.filter(|_| driver.honks_in_s <= 0.0) {
            driver.honks_in_s = HONKS_EVERY_S;
            self.noise.make(NoiseKind::Horn, at, 0.0);
        }
        if !driver.is_told && driver.does == Does::Drives && away_m < TOLD_WITHIN_M {
            driver.is_told = true;
            let at = driver.place;
            self.tell_around(at, context, |player| {
                let (far_m, way_rad) = way_to(player.place, at);
                let side = super::super::far_rescue::spots::direction_words(way_rad);
                format!("A car is coming the wrong way, {far_m:.0} m to the {side}!")
            });
        }
        driver.does = match driver.does {
            Does::Drives => {
                driver.gone_m += driver.speed_m_s * dt;
                let on = driver.along(driver.gone_m);
                if let Some((place, heading_rad)) = on {
                    (driver.place, driver.heading_rad) = (place, heading_rad);
                }
                if is_met || on.is_none() {
                    Does::Gathers(rules.gathers_s.max(0.0))
                } else {
                    Does::Drives
                }
            }
            Does::Gathers(left_s) if driver.speed_m_s > 0.0 => {
                let slower = rules.brakes_m_s2.max(0.5) * dt;
                driver.speed_m_s = (driver.speed_m_s - slower).max(0.0);
                driver.gone_m += driver.speed_m_s * dt;
                if let Some((place, _)) = driver.along(driver.gone_m) {
                    driver.place = place;
                }
                Does::Gathers(left_s)
            }
            Does::Gathers(left_s) if left_s > 0.0 => Does::Gathers(left_s - dt),
            Does::Gathers(_) => {
                driver.from_rad = driver.heading_rad;
                Does::Turns(rules.turns_s.max(0.5))
            }
            Does::Turns(left_s) => {
                let left_s = left_s - dt;
                let share = (1.0 - left_s / rules.turns_s.max(0.5)).clamp(0.0, 1.0);
                let share = share * share * (3.0 - 2.0 * share);
                driver.heading_rad = wrap_angle(driver.from_rad + PI * share);
                // They end up by the kerb of those who go the right way: on their own left.
                let left = ow_character::heading_vector(driver.from_rad - PI * 0.5);
                let step = left * (PULLS_OVER_M * dt / rules.turns_s.max(0.5));
                let frame = LocalFrame::at(driver.place);
                driver.place = Geodetic::from_ecef(frame.to_world(step));
                if left_s > 0.0 {
                    Does::Turns(left_s)
                } else {
                    self.surprises.watch.turned_round += 1;
                    Does::Stands
                }
            }
            Does::Stands => Does::Stands,
        };
        let at = driver.place;
        let height_m = (self.ground).surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
        driver.place.height_m = height_m.unwrap_or(at.height_m);
        let shown = driver.is_at();
        if let Some(transform) = context.world.get_mut::<Transform>(driver.entity) {
            *transform = shown;
        }
        if let Some(body) = driver.body {
            let _ = context.ports.physics.set_body_transform(body, shown);
        }
        let has_noticed = driver.does != Does::Drives;
        let seen = (
            driver.place,
            driver.heading_rad,
            driver.speed_m_s,
            has_noticed,
        );
        self.surprises.watch.wrong_way = Some(seen);
        self.surprises.astray.now = Some(driver);
    }
}
