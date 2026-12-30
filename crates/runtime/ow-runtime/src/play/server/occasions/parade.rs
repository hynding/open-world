//! The parade on 4 July: up one side of a street without cars and down the other, again and
//! again, with people along both sides.

use super::super::PlayServer;
use super::super::town::festive::Route;
use super::super::town::market::is_by_tree;
use super::{APPEAR_WITHIN_M, Figure, SEEN_WITHIN_M, VANISH_BEYOND_M, nearest_m};
use crate::ServerContext;
use crate::occasion_mesh::FLOAT_M;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_session::StandIn;
use std::f64::consts::PI;

/// How far apart those who watch are along each side, how far outside the way of the parade
/// they stand, and how far trees have to be from them, in metres.
const WATCHERS_EVERY_M: f64 = 2.6;
const WATCHERS_ASIDE_M: f64 = 2.7;
const CLEAR_OF_TREES_M: f64 = 0.9;
/// The most who watch, and the share of the places taken.
const WATCHERS_MOST: usize = 56;
const PLACES_TAKEN: f64 = 0.6;
/// Every so many of them hold a phone up.
const FILMS_ONE_IN: usize = 7;

const RED: [f32; 4] = [0.6, 0.02, 0.05, 1.0];
const WHITE: [f32; 4] = [0.78, 0.78, 0.76, 1.0];
const BLUE: [f32; 4] = [0.03, 0.08, 0.4, 1.0];
/// The band's own cloth.
const BAND: [f32; 4] = [0.32, 0.03, 0.05, 1.0];

/// Who goes in it: how far behind the first and how far to the right of the middle, in metres,
/// what they are and in which colour. A child is smaller.
const MARCH: [(f64, f64, StandIn, [f32; 4]); 27] = [
    (0.0, -1.0, StandIn::BearingFlag, WHITE),
    (0.0, 0.4, StandIn::BearingFlag, WHITE),
    (3.4, -1.1, StandIn::Drumming, BAND),
    (3.4, 0.0, StandIn::Drumming, BAND),
    (3.4, 1.1, StandIn::Drumming, BAND),
    (5.2, -1.1, StandIn::Drumming, BAND),
    (5.2, 0.0, StandIn::Drumming, BAND),
    (5.2, 1.1, StandIn::Drumming, BAND),
    (13.0, 0.0, StandIn::Float, RED),
    (20.0, -0.9, StandIn::Person, RED),
    (20.3, 0.9, StandIn::BearingFlag, BLUE),
    (21.8, 0.0, StandIn::Person, WHITE),
    (23.4, -0.9, StandIn::BearingFlag, WHITE),
    (23.7, 0.9, StandIn::Person, BLUE),
    (25.2, 0.1, StandIn::Person, RED),
    (32.0, 0.0, StandIn::Float, BLUE),
    (39.0, -1.0, StandIn::Person, BLUE),
    (39.2, 1.0, StandIn::Person, RED),
    (40.6, 0.0, StandIn::BearingFlag, RED),
    (42.0, -1.0, StandIn::Person, WHITE),
    (42.2, 1.0, StandIn::Person, BLUE),
    (43.6, 0.1, StandIn::Person, RED),
    (46.4, -1.1, StandIn::Drumming, BAND),
    (46.4, 0.0, StandIn::Drumming, BAND),
    (46.4, 1.1, StandIn::Drumming, BAND),
    (48.4, -0.6, StandIn::BearingFlag, BLUE),
    (48.4, 0.7, StandIn::BearingFlag, RED),
];
/// Those of these numbers are children, and how tall they are against a grown person.
const CHILDREN: [usize; 4] = [11, 14, 18, 21];
const CHILD_SHARE: f32 = 0.7;

/// Up one side of a street, round, and down the other.
struct Loop {
    frame: LocalFrame,
    /// The middle of the street in metres east and north, with how far along it each point is.
    line: Vec<((f64, f64), f64)>,
    lane_m: f64,
}

impl Loop {
    fn new(route: &Route) -> Option<Self> {
        let frame = LocalFrame::at(*route.middle.first()?);
        let mut line: Vec<((f64, f64), f64)> = Vec::new();
        for at in &route.middle {
            let local = frame.to_local(at.to_ecef());
            let at = (local.x, -local.z);
            let along_m = line.last().map_or(0.0, |(was, along_m)| {
                along_m + hypot(at.0 - was.0, at.1 - was.1)
            });
            line.push((at, along_m));
        }
        let route = Self {
            frame,
            line,
            lane_m: route.lane_m,
        };
        (route.long_m() > 0.0).then_some(route)
    }

    /// How long the street is, and how long it is all the way round, in metres.
    fn long_m(&self) -> f64 {
        self.line.last().map_or(0.0, |(_, along_m)| *along_m)
    }

    fn round_m(&self) -> f64 {
        2.0 * (self.long_m() + PI * self.lane_m)
    }

    /// The middle of the street so far along it, and the way it goes there, in radians.
    fn middle(&self, along_m: f64) -> ((f64, f64), f64) {
        let next = self.line.partition_point(|(_, at_m)| *at_m <= along_m);
        let next = next.clamp(1, self.line.len() - 1);
        let ((from, from_m), (to, to_m)) = (self.line[next - 1], self.line[next]);
        let share = ((along_m - from_m) / (to_m - from_m).max(1e-6)).clamp(0.0, 1.0);
        let way = (to.0 - from.0, to.1 - from.1);
        (
            (from.0 + way.0 * share, from.1 + way.1 * share),
            way.0.atan2(way.1),
        )
    }

    /// The place so far round, and so far to the right of whoever goes there, in metres, with
    /// the way they go, in radians.
    fn place(&self, round_m: f64, aside_m: f64) -> ((f64, f64), f64) {
        let round_m = round_m.rem_euclid(self.round_m());
        let (long_m, turn_m) = (self.long_m(), PI * self.lane_m);
        let beside = |at: (f64, f64), way_rad: f64, right_m: f64| {
            let (sin, cos) = way_rad.sin_cos();
            (at.0 + cos * right_m, at.1 - sin * right_m)
        };
        if round_m < long_m {
            let (at, way_rad) = self.middle(round_m);
            (beside(at, way_rad, self.lane_m + aside_m), way_rad)
        } else if round_m < long_m + turn_m {
            // To the left about the end of the street.
            let turned = (round_m - long_m) / self.lane_m;
            let (at, way_rad) = self.middle(long_m);
            let way_rad = way_rad - turned;
            (beside(at, way_rad, self.lane_m + aside_m), way_rad)
        } else if round_m < 2.0 * long_m + turn_m {
            let (at, way_rad) = self.middle(2.0 * long_m + turn_m - round_m);
            let way_rad = way_rad + PI;
            (beside(at, way_rad, self.lane_m + aside_m), way_rad)
        } else {
            let turned = (round_m - 2.0 * long_m - turn_m) / self.lane_m;
            let (at, way_rad) = self.middle(0.0);
            let way_rad = way_rad + PI - turned;
            (beside(at, way_rad, self.lane_m + aside_m), way_rad)
        }
    }

    fn world(&self, at: (f64, f64)) -> Geodetic {
        Geodetic::from_ecef(self.frame.to_world(DVec3::new(at.0, 0.0, -at.1)))
    }
}

struct Parade {
    route: Loop,
    /// Each who goes in it, by their place in [`MARCH`].
    march: Vec<(usize, Figure)>,
    floats: Vec<(usize, BodyId)>,
    watching: Vec<Figure>,
    /// Places along the street, for how near a player is, in Earth-centred metres.
    along: Vec<DVec3>,
}

/// The parade, if there is one.
#[derive(Default)]
pub(super) struct Marching {
    now: Option<Parade>,
    /// Whether it was looked at since a player came near.
    seen: bool,
}

impl Marching {
    pub(super) fn places(&self) -> impl Iterator<Item = Geodetic> {
        let march = self.now.iter().flat_map(|parade| &parade.march);
        march.map(|(_, figure)| figure.place)
    }

    pub(super) fn watching(&self) -> usize {
        self.now.as_ref().map_or(0, |parade| parade.watching.len())
    }
}

/// A float that carries nobody over, but that nobody walks through.
fn float_body(physics: &mut dyn PhysicsPort, at: ow_math::Transform) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    let shape = Shape::Cuboid {
        half_extents_m: FLOAT_M * 0.5,
    };
    let _ = physics.add_collider(
        body,
        ColliderDesc {
            offset_m: Vec3::Y * (FLOAT_M.y * 0.5),
            ..ColliderDesc::new(shape)
        },
    );
    Some(body)
}

impl PlayServer {
    /// Has the parade begin on a street without cars near a player, and end.
    pub(super) fn look_for_parade(&mut self, players: &[DVec3], context: &mut ServerContext<'_>) {
        let is_on = self.has_parade(context.clock.simulated_seconds());
        let near_m = |along: &[DVec3]| {
            along
                .iter()
                .map(|at| nearest_m(players, *at))
                .fold(f64::MAX, f64::min)
        };
        if let Some(parade) = &self.occasions.parade.now {
            let away_m = near_m(&parade.along);
            if away_m < VANISH_BEYOND_M && (is_on || away_m < SEEN_WITHIN_M) {
                return;
            }
            if let Some(parade) = self.occasions.parade.now.take() {
                let physics = context.ports.physics.as_mut();
                for (_, body) in parade.floats {
                    let _ = physics.remove_body(body);
                }
                let march = parade.march.into_iter().map(|(_, figure)| figure);
                for figure in march.chain(parade.watching) {
                    context.world.despawn(figure.entity);
                }
            }
        }
        if !is_on {
            // One that begins later on begins before the eyes of whoever is there.
            self.occasions.parade.seen = true;
            return;
        }
        let route = self
            .town
            .parade_street(players, APPEAR_WITHIN_M, &self.ground);
        let Some(route) = route else {
            self.occasions.parade.seen = false;
            return;
        };
        let along: Vec<DVec3> = route.middle.iter().map(|at| at.to_ecef()).collect();
        let is_first = !self.occasions.parade.seen;
        let is_seen = near_m(&along) < SEEN_WITHIN_M;
        let is_ceded = along.iter().any(|at| Self::is_ceded(&self.ceded, *at));
        if is_ceded || (is_seen && !is_first) {
            self.occasions.parade.seen = true;
            return;
        }
        // Until the ground is there whoever has just come is still to find it going.
        let parade = self.set_marching(&route, along, context);
        self.occasions.parade.seen = parade.is_some();
        if let Some(parade) = parade {
            let at = parade.march.first().map(|(_, figure)| figure.place);
            if let Some(at) = at {
                Self::log_occasion("a parade goes", at, context);
            }
            self.occasions.parade.now = Some(parade);
        }
    }

    fn set_marching(
        &self,
        route: &Route,
        along: Vec<DVec3>,
        context: &mut ServerContext<'_>,
    ) -> Option<Parade> {
        let height_m = route.middle.first()?.height_m;
        let is_clear = route.is_clear;
        let route = Loop::new(route)?;
        let person = self.person_size();
        let world = &mut *context.world;
        let on_ground = |at: Geodetic| {
            let height = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, height_m);
            Geodetic {
                height_m: height.unwrap_or(height_m),
                ..at
            }
        };
        let gone_m = context.clock.simulated_seconds() * self.occasions.holiday.parade_m_s;
        let mut march = Vec::new();
        let mut floats = Vec::new();
        for (number, (behind_m, aside_m, kind, color)) in MARCH.into_iter().enumerate() {
            // It has to end before it begins.
            let is_float = kind == StandIn::Float;
            if (is_float && !is_clear) || behind_m > route.round_m() - 8.0 {
                continue;
            }
            let size = if is_float {
                FLOAT_M
            } else if CHILDREN.contains(&number) {
                Vec3::new(person.x, person.y, person.z) * CHILD_SHARE
            } else {
                person
            };
            let (at, way_rad) = route.place(gone_m - behind_m, aside_m);
            let place = on_ground(route.world(at));
            let figure = Figure::new(world, (kind, size, color), (place, way_rad));
            if is_float {
                let at = Self::person_transform(place, way_rad);
                let body = float_body(context.ports.physics.as_mut(), at);
                floats.extend(body.map(|body| (number, body)));
            }
            march.push((number, figure));
        }
        let mut rng = SeededRng::new(route.long_m().to_bits());
        let mut watching = Vec::new();
        let steps = (route.long_m() / WATCHERS_EVERY_M).floor() as u32;
        for (step, side) in (0..=steps).flat_map(|step| [(step, -1.0), (step, 1.0)]) {
            let aside_m = side * (route.lane_m + WATCHERS_ASIDE_M + rng.range(-0.35, 0.5));
            let along_m = (f64::from(step) + rng.range(-0.3, 0.3)) * WATCHERS_EVERY_M;
            if watching.len() >= WATCHERS_MOST || !rng.chance(PLACES_TAKEN) {
                continue;
            }
            let (middle, way_rad) = route.middle(along_m.max(0.0));
            let (sin, cos) = way_rad.sin_cos();
            let at = route.world((middle.0 + cos * aside_m, middle.1 - sin * aside_m));
            let place = on_ground(at);
            let has_room = !is_by_tree(&self.ground, place, CLEAR_OF_TREES_M)
                && self.is_clear_of_buildings(place, 0.6);
            if !has_room {
                continue;
            }
            let color = [RED, WHITE, BLUE][rng.index(3)];
            let kind = if watching.len() % FILMS_ONE_IN == 3 {
                StandIn::Filming
            } else {
                StandIn::Person
            };
            let faces_rad = way_rad - side * PI * 0.5 + rng.range(-0.3, 0.3);
            watching.push(Figure::new(
                world,
                (kind, person, color),
                (place, faces_rad),
            ));
        }
        Some(Parade {
            route,
            march,
            floats,
            watching,
            along,
        })
    }

    pub(super) fn parade_goes_on(&mut self, context: &mut ServerContext<'_>) {
        let gone_m = context.clock.simulated_seconds() * self.occasions.holiday.parade_m_s;
        let Some(parade) = &mut self.occasions.parade.now else {
            return;
        };
        for (number, figure) in &mut parade.march {
            let Some((behind_m, aside_m, ..)) = MARCH.get(*number) else {
                continue;
            };
            let (at, way_rad) = parade.route.place(gone_m - behind_m, *aside_m);
            let at = parade.route.world(at);
            figure.goes(at, way_rad, &self.ground, context.world);
            let body = parade.floats.iter().find(|(float, _)| float == number);
            if let Some((_, body)) = body {
                let at = Self::person_transform(figure.place, figure.heading_rad);
                let _ = context.ports.physics.set_body_transform(*body, at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parade_goes_up_one_side_and_down_the_other_without_a_leap() {
        let start = Geodetic::from_degrees(34.015, -118.497, 10.0);
        let frame = LocalFrame::at(start);
        let middle = [(0.0, 0.0), (30.0, 60.0), (45.0, 120.0)].map(|(east, north)| {
            Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)))
        });
        let route = Route {
            middle: middle.to_vec(),
            lane_m: 3.0,
            is_clear: true,
        };
        let route = Loop::new(&route).unwrap();
        assert!((route.long_m() - 128.9).abs() < 0.2, "{}", route.long_m());
        let round_m = route.round_m();
        let (mut was, _) = route.place(-0.25, 0.0);
        for step in 0..(round_m / 0.25) as u32 {
            let (now, _) = route.place(f64::from(step) * 0.25, 0.0);
            let went_m = hypot(now.0 - was.0, now.1 - was.1);
            // Where the street bends, the outer way is a little longer.
            assert!(went_m < 2.0, "{went_m} at {step}");
            was = now;
        }
        let (up, down) = (route.place(20.0, 0.0), route.place(round_m - 29.42, 0.0));
        let apart_m = hypot(up.0.0 - down.0.0, up.0.1 - down.0.1);
        assert!((apart_m - 6.0).abs() < 0.1, "{apart_m}");
        // Down the other side they go the other way, and still on the right.
        assert!((up.1 - down.1).abs() - PI < 1e-9);
    }
}
