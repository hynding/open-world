//! Road works: a lane closed with cones, a barrier and a sign, new asphalt
//! behind them and a crew at work by day.
//!
//! The map does not say where works are. Some of the main roads with a lane to
//! spare have them, others every week. Drivers slow down and move over into
//! the lane beside.

use super::renewed::Renewed;
use super::{APPEAR_WITHIN_M, InTheWay, Lane, RoadClass, Track, Traffic, moved_aside, tile_seed};
use crate::play::server::{PlayServer, Prop};
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use ow_traffic::WorksRules;

/// How long the slanting row of cones is that leads cars out of the lane, in
/// metres, and how far apart its cones and those along the lane are.
pub(super) const TAPER_M: f64 = 12.0;
const TAPER_EVERY_M: f64 = 2.4;
const CONES_EVERY_M: f64 = 4.0;
/// How far before the first cone the sign stands, and how far beside the lane,
/// in metres.
const SIGN_BEFORE_M: f64 = 22.0;
const SIGN_BESIDE_M: f64 = 0.9;
/// How far works stay from where the lane begins and ends, in metres.
const FROM_ENDS_M: f64 = 18.0;
/// How far from bus stops, in metres.
const FROM_STOPS_M: f64 = 25.0;
/// How near a player they are set up only as the world is first seen, how far
/// off they are taken away, and how far apart two are, in metres.
const UNSEEN_BEYOND_M: f64 = 90.0;
const VANISH_BEYOND_M: f64 = APPEAR_WITHIN_M + 60.0;
const APART_M: f64 = 350.0;
/// No car appears this near behind the first cone or beyond the last, in
/// metres.
const CARS_CLEAR_M: f64 = 14.0;
/// How near works drivers slow down, in metres.
const SLOWS_WITHIN_M: f64 = 45.0;
/// A cone this near a player or lifted by one is left with them, in metres.
const LEFT_WITH_M: f64 = 30.0;
/// How far inside the edge of the road a water main bursts, in metres.
const KERB_INSIDE_M: f64 = 0.8;
/// How often works are looked after, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// The sizes of what stands there, in metres, and its weight in kilograms.
const CONE_M: Vec3 = Vec3::new(0.38, 0.74, 0.38);
const BARRIER_M: Vec3 = Vec3::new(1.9, 1.15, 0.6);
const SIGN_M: Vec3 = Vec3::new(1.1, 1.75, 0.7);
const CONE_KG: f32 = 4.5;
const BARRIER_KG: f32 = 28.0;
const SIGN_KG: f32 = 18.0;
/// The heap of gravel, how far the new asphalt stays inside the lane, how long
/// it is and how far it stands out of the road, in metres.
const GRAVEL_M: Vec3 = Vec3::new(2.3, 0.85, 2.4);
const ASPHALT_INSIDE_M: f64 = 0.45;
const ASPHALT_LONG_M: f64 = 9.0;
const ASPHALT_UP_M: f64 = 0.012;
const ORANGE: [f32; 4] = [0.85, 0.2, 0.02, 1.0];
const VEST: [f32; 4] = [0.8, 0.42, 0.02, 1.0];
const ASPHALT: [f32; 4] = [0.018, 0.018, 0.02, 1.0];
const GRAVEL: [f32; 4] = [0.3, 0.29, 0.27, 1.0];
/// Mixed into a road's number for its works.
const WORKS_SALT: u64 = 0x0077_6f72_6b73;

/// A stretch of a lane that is closed.
#[derive(Debug, Clone, Copy)]
pub(super) struct Closure {
    pub(super) lane: (TileId, usize),
    /// Where it begins and ends, as how far from where the lane starts, in
    /// metres.
    pub(super) from_m: f64,
    to_m: f64,
    pub(super) middle: DVec3,
    /// How fast drivers go beside it, in metres per second.
    past_m_s: f64,
}

/// The lane a stretch is of.
pub(super) fn lane_of(closure: &Closure) -> (TileId, usize) {
    closure.lane
}

/// Works that are set up.
struct Site {
    closed: Closure,
    week: i64,
    /// What stands and lies there, but for what can be knocked over.
    entities: Vec<Entity>,
    /// The crew, while it is at work.
    crew: Vec<Entity>,
    /// Where the crew stands, and where each of them looks.
    posts: Vec<(Geodetic, f64)>,
    /// What can be knocked over.
    loose: Vec<Entity>,
    /// The places a driver keeps out of.
    keep_out: Vec<Geodetic>,
}

/// What road works there are, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WorksWatch {
    /// Where each that is set up is: the middle of the closed lane.
    pub sites: Vec<Geodetic>,
    /// How many of a crew are at work.
    pub crew: usize,
    /// How many cones, barriers and signs stand or lie about.
    pub loose: usize,
    /// How many cars are inside a closed stretch of a lane, in the lane it
    /// closes.
    pub inside: usize,
    /// How many cars are on the road beside works.
    pub beside: usize,
    /// Where earlier works have left new asphalt, and how many pieces of it lie there.
    pub renewed: Vec<(Geodetic, usize)>,
}

/// The road works of a session.
pub(in crate::play::server) struct Works {
    pub(in crate::play::server) rules: WorksRules,
    sites: Vec<Site>,
    /// The new asphalt that earlier ones have left.
    pub(super) renewed: Renewed,
    /// Whether anywhere has been looked at yet.
    pub(super) has_begun: bool,
}

impl Works {
    pub(in crate::play::server) fn new(rules: WorksRules) -> Self {
        Self {
            rules,
            sites: Vec::new(),
            renewed: Renewed::default(),
            has_begun: false,
        }
    }

    /// The places a driver keeps out of.
    pub(super) fn in_the_way(&self) -> impl Iterator<Item = InTheWay> {
        let places = self.sites.iter().flat_map(|site| &site.keep_out);
        places.map(|place| InTheWay {
            half_m: None,
            place: *place,
            track: Track::None,
            parked: true,
            driven: false,
            moving: false,
            speed_m_s: 0.0,
            heading_rad: None,
        })
    }
}

/// A place in the middle of the lane by the edge of a road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct LaneEdge {
    pub(in crate::play::server) at: Geodetic,
    /// The compass direction traffic goes in there, in radians.
    pub(in crate::play::server) heading_rad: f64,
    /// Half of how wide the lane is, in metres.
    pub(in crate::play::server) half_wide_m: f64,
}

impl Traffic {
    /// Places every few metres along the lanes by the edges of the streets within so many
    /// metres of one of some places in Earth-centred metres. Freeways are not among them.
    pub(in crate::play::server) fn edges_near(
        &self,
        players: &[DVec3],
        within_m: f64,
    ) -> Vec<LaneEdge> {
        let mut found = Vec::new();
        for lane in self.lanes.values().flatten() {
            if lane.index + 1 != lane.of || lane.class == RoadClass::Motorway {
                continue;
            }
            let first_m = lane.start_back_m + FROM_ENDS_M;
            let last_m = lane.length_m - lane.end_back_m - FROM_ENDS_M;
            let steps = ((last_m - first_m) / CONES_EVERY_M).max(-1.0);
            for step in 0..(steps + 1.0) as u32 {
                let gone_m = first_m + f64::from(step) * CONES_EVERY_M;
                let Some((at, heading_rad)) = on_lane(lane, gone_m, 0.0) else {
                    continue;
                };
                if nearest_m(players, at.to_ecef()) <= within_m {
                    found.push(LaneEdge {
                        at,
                        heading_rad,
                        half_wide_m: lane.half_wide_m,
                    });
                }
            }
        }
        found
    }

    /// Whether a place so far along a lane's line is in works or just before
    /// or after them.
    pub(super) fn is_closed(
        closed: &[Closure],
        lane: &Lane,
        number: (TileId, usize),
        along_m: f64,
    ) -> bool {
        let gone_m = lane.gone_m(along_m);
        closed.iter().any(|closure| {
            closure.lane == number
                && gone_m > closure.from_m - CARS_CLEAR_M
                && gone_m < closure.to_m + CARS_CLEAR_M
        })
    }

    /// How fast a driver at a place goes for the works beside them, in metres
    /// per second.
    pub(super) fn past_works_m_s(&self, at: DVec3) -> f64 {
        self.closed
            .iter()
            .filter(|closure| closure.middle.distance(at) < SLOWS_WITHIN_M)
            .map(|closure| closure.past_m_s.max(2.0))
            .fold(f64::INFINITY, f64::min)
    }

    /// A place at the edge of a road and the way traffic goes there, in radians
    /// clockwise from north: the one that is nearest to `likes_m` from one of some
    /// places in Earth-centred metres and at most so far off as the second of them,
    /// with none of them nearer than `clear_m` and no car on it.
    pub(in crate::play::server) fn kerb_near(
        &self,
        players: &[DVec3],
        (likes_m, within_m): (f64, f64),
        clear_m: f64,
    ) -> Option<(Geodetic, f64)> {
        let mut best: Option<(f64, Geodetic, f64)> = None;
        for lane in self.lanes.values().flatten() {
            if lane.index + 1 != lane.of {
                continue;
            }
            let first_m = lane.start_back_m + FROM_ENDS_M;
            let last_m = lane.length_m - lane.end_back_m - FROM_ENDS_M;
            let steps = ((last_m - first_m) / CONES_EVERY_M).max(-1.0);
            for step in 0..(steps + 1.0) as u32 {
                let gone_m = first_m + f64::from(step) * CONES_EVERY_M;
                let aside_m = lane.half_wide_m - KERB_INSIDE_M;
                let Some((at, heading_rad)) = on_lane(lane, gone_m, aside_m) else {
                    continue;
                };
                let away_m = nearest_m(players, at.to_ecef());
                let off_m = (away_m - likes_m).abs();
                if away_m > within_m
                    || away_m < clear_m
                    || best.is_some_and(|(least_m, ..)| least_m <= off_m)
                    || self
                        .cars
                        .iter()
                        .any(|car| car.place.to_ecef().distance(at.to_ecef()) < clear_m)
                {
                    continue;
                }
                best = Some((off_m, at, heading_rad));
            }
        }
        best.map(|(_, at, heading_rad)| (at, heading_rad))
    }

    /// The stretches that have works in a week and could be set up near the
    /// players.
    pub(super) fn closures_near(
        &self,
        rules: &WorksRules,
        week: i64,
        players: &[DVec3],
    ) -> Vec<Closure> {
        let long_m = TAPER_M + rules.long_m.max(CONES_EVERY_M);
        let mut found = Vec::new();
        for (tile, list) in &self.lanes {
            for (number, lane) in list.iter().enumerate() {
                let by_the_edge = lane.of > 1 && lane.index + 1 == lane.of;
                if !by_the_edge || lane.class != RoadClass::Major {
                    continue;
                }
                let road = tile_seed(*tile) ^ WORKS_SALT ^ ((number as u64) << 8);
                let Some(share) = rules.has_works(road, week) else {
                    continue;
                };
                let first_m = lane.start_back_m + FROM_ENDS_M;
                let room_m = lane.length_m - lane.end_back_m - FROM_ENDS_M - long_m - first_m;
                if room_m < 0.0 {
                    continue;
                }
                let from_m = first_m + room_m * share;
                let is_by_stop = lane.bus_stops.iter().any(|stop_m| {
                    *stop_m > from_m - FROM_STOPS_M && *stop_m < from_m + long_m + FROM_STOPS_M
                });
                let Some((middle, _)) = on_lane(lane, from_m + long_m * 0.5, 0.0) else {
                    continue;
                };
                let middle = middle.to_ecef();
                let is_near = players
                    .iter()
                    .any(|player| player.distance(middle) < APPEAR_WITHIN_M);
                if is_near && !is_by_stop {
                    found.push(Closure {
                        lane: (*tile, number),
                        from_m,
                        to_m: from_m + long_m,
                        middle,
                        past_m_s: rules.past_m_s,
                    });
                }
            }
        }
        found
    }
}

/// The place so far from where a lane starts and so far to the right of its
/// middle, on the road, and the compass direction of travel there.
pub(super) fn on_lane(lane: &Lane, gone_m: f64, aside_m: f64) -> Option<(Geodetic, f64)> {
    let along_m = lane.gone_m(gone_m);
    let (at, heading_rad) = lane.place(along_m, lane.height_m(along_m))?;
    Some((moved_aside(at, heading_rad, aside_m), heading_rad))
}

/// Where the middle of a slab is that lies on the asphalt of a lane from a place on for `long_m`
/// metres, and `up_m` metres over it: it goes up and down with the road and leans as it does.
pub(super) fn slab(lane: &Lane, gone_m: f64, long_m: f64, up_m: f64) -> Option<Transform> {
    let end = |gone_m: f64| {
        let along_m = lane.gone_m(gone_m);
        lane.place(along_m, lane.asphalt_m(along_m, 0.0))
    };
    let ((from, way_rad), (to, _)) = (end(gone_m)?, end(gone_m + long_m)?);
    let pitch = ((to.height_m - from.height_m) / long_m).atan();
    let roll = lane.leans_right_rad(lane.gone_m(gone_m + long_m * 0.5), 0.0);
    let frame = LocalFrame::at(from);
    let turn = DQuat::from_rotation_y(-way_rad)
        * DQuat::from_rotation_x(pitch)
        * DQuat::from_rotation_z(-roll);
    let middle = (from.to_ecef() + to.to_ecef()) * 0.5 + frame.up * up_m;
    Some(Transform::from_translation(middle).with_rotation((frame.orientation() * turn).as_quat()))
}

/// Something that can be knocked over: what it looks like and weighs, and
/// where it stands.
struct Loose {
    kind: StandIn,
    size: Vec3,
    mass_kg: f32,
    at: Geodetic,
    faces_rad: f64,
}

impl PlayServer {
    /// Looks after the road works: sets up those a player comes near, has the
    /// crew come and go, and takes away what nobody is near.
    pub(in crate::play::server) fn step_works(&mut self, context: &mut ServerContext<'_>) {
        if !context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            return;
        }
        let time = self.world_time(context.clock.simulated_seconds());
        let local_hours =
            self.weather_model.local_day(time) as f64 * 24.0 + self.weather_model.local_hour(time);
        let players = self.watchers();
        let week = self.works.rules.week(local_hours);
        self.clear_works(week, &players, context);
        if self.works.rules.enabled >= 0.5 && !self.scenario_brings_its_own() {
            let near = self
                .traffic
                .closures_near(&self.works.rules, week, &players);
            for closure in near {
                self.set_up_works(closure, week, &players, context);
            }
        }
        self.step_renewed(week, &players, context);
        self.works.has_begun |= !self.traffic.lanes.is_empty();
        self.crews_come_and_go(self.works.rules.at_work(local_hours), context);
        self.traffic.closed = self.works.sites.iter().map(|site| site.closed).collect();
        self.note_works(context);
    }

    /// Sets works up, unless someone would see it happen, a car is there or
    /// others are near.
    fn set_up_works(
        &mut self,
        closure: Closure,
        week: i64,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let near_m = nearest_m(players, closure.middle);
        let is_there = |site: &Site| site.closed.middle.distance(closure.middle) < APART_M;
        if (self.works.has_begun && near_m < UNSEEN_BEYOND_M)
            || self.works.sites.iter().any(is_there)
            || Self::is_ceded(&self.ceded, closure.middle)
        {
            return;
        }
        let Some(lane) = self
            .traffic
            .lanes
            .get(&closure.lane.0)
            .and_then(|list| list.get(closure.lane.1))
        else {
            return;
        };
        let half_long_m = (closure.to_m - closure.from_m) * 0.5;
        let is_taken = self.traffic.cars.iter().any(|car| {
            (car.tile, car.lane) == closure.lane
                && Traffic::is_closed(&[closure], lane, closure.lane, car.driver.along_m)
        }) || self
            .cars
            .iter()
            .any(|unit| unit.place.to_ecef().distance(closure.middle) < half_long_m);
        if is_taken {
            return;
        }
        let loose = things_for(lane, &closure);
        let lies = lies_there(lane, &closure);
        let keep_out = (0..)
            .map(|number| closure.from_m + TAPER_M * 0.75 + f64::from(number) * CONES_EVERY_M)
            .take_while(|gone_m| *gone_m < closure.to_m)
            .filter_map(|gone_m| Some(on_lane(lane, gone_m, 0.0)?.0))
            .collect();
        let crew = self.works.rules.crew.clamp(0.0, 8.0) as u32;
        let posts = (0..crew)
            .filter_map(|number| {
                // By the new asphalt, on both sides of it and turned to it.
                let side = if number % 2 == 0 { 1.0 } else { -1.0 };
                let on_m = closure.from_m + TAPER_M + 6.0 + f64::from(number) * 3.1;
                let aside_m = side * (lane.half_wide_m - 0.55);
                let (at, way_rad) = on_lane(lane, on_m, aside_m)?;
                let turned = std::f64::consts::FRAC_PI_2 + 0.5 * f64::from(number % 3) - 0.4;
                Some((at, way_rad - side * turned))
            })
            .collect();
        let mut entities = Vec::new();
        for (place, look) in lies {
            entities.push(spawn_replicated(context.world, place, look).0);
        }
        let mut stands = Vec::new();
        for thing in &loose {
            stands.push(self.put_loose(thing, context));
        }
        let at = Geodetic::from_ecef(closure.middle);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "road works close a lane at {:.5}, {:.5}",
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
        self.works.sites.push(Site {
            closed: closure,
            week,
            entities,
            crew: Vec::new(),
            posts,
            loose: stands,
            keep_out,
        });
    }

    /// Stands something up that can be knocked over, lifted and thrown.
    fn put_loose(&mut self, thing: &Loose, context: &mut ServerContext<'_>) -> Entity {
        let half_m = f64::from(thing.size.y) * 0.5;
        let at = Geodetic::new(
            thing.at.latitude_rad,
            thing.at.longitude_rad,
            thing.at.height_m + half_m,
        );
        let place = Self::person_transform(at, thing.faces_rad);
        let look = Appearance::Figure {
            kind: thing.kind,
            size: thing.size,
            color: ORANGE,
            ground_drop: thing.size.y * 0.5,
            dents: ow_session::Dents::NONE,
        };
        let (entity, _) = spawn_replicated(context.world, place, look);
        let physics = context.ports.physics.as_mut();
        if physics.capabilities().collisions
            && let Some(prop) = loose_body(physics, place, thing, entity)
        {
            self.props.push(prop);
        }
        entity
    }

    /// Has the crews come to work and go home.
    fn crews_come_and_go(&mut self, at_work: bool, context: &mut ServerContext<'_>) {
        let size = self.person_size();
        for site in &mut self.works.sites {
            if !at_work {
                for entity in site.crew.drain(..) {
                    context.world.despawn(entity);
                }
            } else if site.crew.is_empty() {
                for (at, faces_rad) in &site.posts {
                    let look = Appearance::Figure {
                        kind: StandIn::Person,
                        size,
                        color: VEST,
                        ground_drop: 0.0,
                        dents: ow_session::Dents::NONE,
                    };
                    let place = Self::person_transform(*at, *faces_rad);
                    site.crew
                        .push(spawn_replicated(context.world, place, look).0);
                }
            }
        }
    }

    /// Takes away works that are over or that nobody is near.
    fn clear_works(&mut self, week: i64, players: &[DVec3], context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        let lanes = &self.traffic.lanes;
        let props = &mut self.props;
        self.works.sites.retain_mut(|site| {
            let near_m = nearest_m(players, site.closed.middle);
            let is_over = site.week != week && near_m > UNSEEN_BEYOND_M;
            if near_m < VANISH_BEYOND_M && !is_over && lanes.contains_key(&site.closed.lane.0) {
                return true;
            }
            for entity in site.entities.drain(..).chain(site.crew.drain(..)) {
                context.world.despawn(entity);
            }
            for entity in site.loose.drain(..) {
                let prop = props.iter().position(|prop| prop.entity == entity);
                let Some(index) = prop else {
                    context.world.despawn(entity);
                    continue;
                };
                // Whoever has carried one off keeps it.
                let body = props.get(index).map(|prop| prop.body);
                let is_kept = body
                    .and_then(|body| physics.body_state(body).ok())
                    .is_some_and(|state| {
                        nearest_m(players, state.transform.translation) < LEFT_WITH_M
                    });
                if !is_kept {
                    let prop = props.swap_remove(index);
                    let _ = physics.remove_body(prop.body);
                    context.world.despawn(entity);
                }
            }
            false
        });
    }

    /// Notes for checks and tools what works there are.
    fn note_works(&self, context: &mut ServerContext<'_>) {
        let sites = &self.works.sites;
        let mut watch = WorksWatch {
            sites: sites
                .iter()
                .map(|site| Geodetic::from_ecef(site.closed.middle))
                .collect(),
            crew: sites.iter().map(|site| site.crew.len()).sum(),
            loose: sites.iter().map(|site| site.loose.len()).sum(),
            renewed: (self.works.renewed.middles())
                .map(|(middle, pieces)| (Geodetic::from_ecef(middle), pieces))
                .collect(),
            ..WorksWatch::default()
        };
        for site in sites {
            let closed = &site.closed;
            for car in &self.traffic.cars {
                let far_m = car.place.to_ecef().distance(closed.middle);
                watch.beside += usize::from(far_m < (closed.to_m - closed.from_m) * 0.5);
                let lane = self
                    .traffic
                    .lanes
                    .get(&car.tile)
                    .and_then(|list| list.get(car.lane));
                let gone_m = lane.map(|lane| lane.gone_m(car.driver.along_m));
                watch.inside += usize::from(
                    (car.tile, car.lane) == closed.lane
                        && car.aside_m.abs() < 1.0
                        && gone_m.is_some_and(|gone_m| {
                            (closed.from_m + TAPER_M..closed.to_m).contains(&gone_m)
                        }),
                );
            }
        }
        context.world.insert_resource(watch);
    }
}

/// How far the nearest of the players is from a place, in metres.
pub(super) fn nearest_m(players: &[DVec3], at: DVec3) -> f64 {
    let far = players.iter().map(|player| player.distance(at));
    far.fold(f64::INFINITY, f64::min)
}

/// The cones, the barrier and the sign of works on a lane.
fn things_for(lane: &Lane, closure: &Closure) -> Vec<Loose> {
    let edge_m = lane.half_wide_m - 0.25;
    let mut things = Vec::new();
    let mut put = |kind, size, mass_kg, gone_m: f64, aside_m: f64| {
        if let Some((at, way_rad)) = on_lane(lane, gone_m, aside_m) {
            things.push(Loose {
                kind,
                size,
                mass_kg,
                at,
                // Whoever comes along the lane sees its face.
                faces_rad: way_rad + std::f64::consts::PI,
            });
        }
    };
    let slant = (TAPER_M / TAPER_EVERY_M) as u32;
    for number in 0..slant {
        let gone_m = f64::from(number) * TAPER_EVERY_M;
        let aside_m = edge_m - 2.0 * edge_m * gone_m / TAPER_M;
        put(
            StandIn::Cone,
            CONE_M,
            CONE_KG,
            closure.from_m + gone_m,
            aside_m,
        );
    }
    let along_m = closure.to_m - closure.from_m - TAPER_M;
    for number in 0..=(along_m / CONES_EVERY_M) as u32 {
        let gone_m = closure.from_m + TAPER_M + f64::from(number) * CONES_EVERY_M;
        put(StandIn::Cone, CONE_M, CONE_KG, gone_m, -edge_m);
    }
    put(
        StandIn::Barrier,
        BARRIER_M,
        BARRIER_KG,
        closure.from_m + TAPER_M + 1.5,
        0.1,
    );
    put(
        StandIn::WorksSign,
        SIGN_M,
        SIGN_KG,
        closure.from_m - SIGN_BEFORE_M,
        lane.half_wide_m + SIGN_BESIDE_M,
    );
    things
}

/// What lies in the closed lane: new asphalt, and gravel in a heap.
fn lies_there(lane: &Lane, closure: &Closure) -> Vec<(Transform, Appearance)> {
    let mut lies = Vec::new();
    let from_m = closure.from_m + TAPER_M + 4.5;
    if let Some(place) = slab(lane, from_m, ASPHALT_LONG_M, ASPHALT_UP_M - 0.02) {
        let wide_m = (lane.half_wide_m - ASPHALT_INSIDE_M) * 2.0;
        lies.push((
            place,
            Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: Vec3::new(wide_m as f32, 0.04, ASPHALT_LONG_M as f32),
                color: ASPHALT,
            },
        ));
    }
    if let Some((at, way_rad)) = on_lane(lane, closure.to_m - 3.0, 0.2) {
        lies.push((
            PlayServer::person_transform(at, way_rad),
            Appearance::Figure {
                kind: StandIn::Heap,
                size: GRAVEL_M,
                color: GRAVEL,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            },
        ));
    }
    lies
}

/// How dense the cones and barrels are on the whole, in kilograms per cubic metre: they
/// float.
const DENSE_KG_M3: f64 = 600.0;

/// Makes something that stands on a wide, heavy foot and can be knocked over.
fn loose_body(
    physics: &mut dyn PhysicsPort,
    place: Transform,
    thing: &Loose,
    entity: Entity,
) -> Option<Prop> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Dynamic, place))
        .ok()?;
    let size = thing.size;
    let foot = Vec3::new(size.x, size.y * 0.1, size.z);
    let rest = Vec3::new(size.x * 0.4, size.y * 0.9, size.z * 0.3);
    // Most of its weight is in the foot.
    for (part, offset_y, share) in [
        (foot, (foot.y - size.y) * 0.5, 0.7),
        (rest, (size.y - rest.y) * 0.5, 0.3),
    ] {
        let mut collider = ColliderDesc::new(Shape::Cuboid {
            half_extents_m: part * 0.5,
        });
        collider.offset_m = Vec3::new(0.0, offset_y, 0.0);
        collider.density_kg_m3 = thing.mass_kg * share / (part.x * part.y * part.z);
        collider.friction = 0.7;
        if physics.add_collider(body, collider).is_err() {
            let _ = physics.remove_body(body);
            return None;
        }
    }
    Some(Prop {
        is_wet: false,
        bursts: false,
        size_m: thing.size,
        body,
        entity,
        mass_kg: thing.mass_kg,
        loose: Some(ow_nature::Loose {
            half_m: (size * 0.5).as_dvec3(),
            middle_m: DVec3::ZERO,
            mass_kg: f64::from(thing.mass_kg),
            takes_m3: [f64::from(thing.mass_kg) / DENSE_KG_M3 * 0.5; 2],
        }),
    })
}
