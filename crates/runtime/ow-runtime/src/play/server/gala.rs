//! What goes on before a hall on an evening of the awards season: a red carpet from the kerb to
//! the door, rails with people behind them, photographers, and the guests who walk up it from
//! their cars, and back to them in the end.
//!
//! The cars are the traffic's (`traffic/galas.rs`).

use super::PlayServer;
use super::occasions::{Figure, SEEN_WITHIN_M, VANISH_BEYOND_M, from_there, nearest_m};
use super::town::market::{is_by_tree, solid_of};
use super::traffic::car_transform;
use crate::{ServerContext, spawn_replicated};
use ow_agents::{GalaPhase, GalaRules};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{SeededRng, Vec3, hypot};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, PI};

/// How often it is looked what has to be put out, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How near a player it is put out, in metres.
const APPEAR_WITHIN_M: f64 = 190.0;
/// The carpet: how wide and how thick it is, how far its top is over the ground, how long each
/// piece of it is, how long all of it is at most and at least, in metres, and its colour, linear.
const CARPET_WIDE_M: f32 = 2.8;
const CARPET_THICK_M: f32 = 0.3;
const CARPET_UP_M: f64 = 0.05;
const PIECE_M: f64 = 2.0;
const LONGEST_M: f64 = 60.0;
const SHORTEST_M: f64 = 6.0;
const CARPET: [f32; 4] = [0.42, 0.01, 0.015, 1.0];
/// How far from the middle of the carpet the rails stand, how far from the kerb they begin, and
/// for how far they go, in metres.
const RAILS_ASIDE_M: f64 = 2.5;
const RAILS_FROM_M: f64 = 2.6;
const RAILS_FOR_M: f64 = 20.0;
const RAIL_COLOR: [f32; 4] = [0.3, 0.3, 0.32, 1.0];
/// How far behind the rails those stand who look on, in metres.
const BEHIND_RAILS_M: (f64, f64) = (0.6, 1.9);
/// How near to another nobody stands, in metres.
const APART_M: f64 = 0.62;
/// The share of them who jump about while guests come, and who hold something up to take a
/// picture with.
const CHEER: f64 = 0.3;
const FILM: f64 = 0.2;
/// How many photographers there are and how far along the carpet the first stands, how far apart
/// they are and how far from its middle, in metres.
const PHOTOGRAPHERS: usize = 5;
const PHOTOGRAPHERS_FROM_M: f64 = 11.0;
const PHOTOGRAPHERS_APART_M: f64 = 1.1;
const PHOTOGRAPHERS_ASIDE_M: f64 = 1.85;
/// Where the lamps stand along it, and how far from its middle, in metres.
const LAMPS_AT_M: f64 = 25.5;
const LAMPS_ASIDE_M: f64 = 4.4;
const LAMP_COLOR: [f32; 4] = [0.6, 0.6, 0.58, 1.0];
/// How fast guests walk, in metres per second, how far they are from one another, in metres, how
/// far up the carpet they stop for the photographers, in metres, and for how long, in seconds.
const GUESTS_M_S: f64 = 1.05;
const GUESTS_APART_M: f64 = 0.42;
const POSE_AT_M: f64 = 13.0;
const POSE_S: (f64, f64) = (3.0, 8.0);
/// The most guests on the carpet at once, in pairs, and the least time between two pairs, in
/// seconds.
const MOST_PAIRS: usize = 8;
const PAIRS_APART_S: f64 = 3.0;
/// What they wear.
const SUIT: [f32; 4] = [0.012, 0.012, 0.016, 1.0];
const GOWNS: [[f32; 4]; 7] = [
    [0.5, 0.02, 0.04, 1.0],
    [0.02, 0.06, 0.3, 1.0],
    [0.62, 0.5, 0.22, 1.0],
    [0.02, 0.22, 0.14, 1.0],
    [0.7, 0.68, 0.66, 1.0],
    [0.3, 0.1, 0.36, 1.0],
    [0.02, 0.02, 0.025, 1.0],
];
/// What those who look on wear.
const COATS: [[f32; 4]; 6] = [
    [0.3, 0.32, 0.36, 1.0],
    [0.1, 0.16, 0.3, 1.0],
    [0.4, 0.14, 0.12, 1.0],
    [0.2, 0.26, 0.16, 1.0],
    [0.5, 0.46, 0.38, 1.0],
    [0.08, 0.08, 0.09, 1.0],
];
/// Mixed into the number of an evening for who is there.
const THERE_SALT: u64 = 0x6361_7270;

/// Two guests who go up the carpet side by side, or back down it.
struct Pair {
    figures: [Figure; 2],
    /// How far from the kerb they are, in metres, and whether they go to their car.
    along_m: f64,
    leaves: bool,
    /// How much longer they stand for the photographers; none before they do.
    poses_s: Option<f64>,
}

/// What is put out before one hall.
struct Carpet {
    /// Where it begins at the kerb, the compass direction to the door, in radians, and how long
    /// it is, in metres.
    kerb: Geodetic,
    faces_rad: f64,
    long_m: f64,
    things: Vec<Entity>,
    solids: Vec<BodyId>,
    still: Vec<Figure>,
    pairs: Vec<Pair>,
    rng: SeededRng,
    /// The phase it was put out in.
    phase: GalaPhase,
    since_pair_s: f64,
}

/// What goes on before halls.
#[derive(Default)]
pub(super) struct Gala {
    pub(super) rules: GalaRules,
    carpets: BTreeMap<usize, Carpet>,
    /// The halls a player has been near since it was looked at last.
    seen: Vec<usize>,
    ticks: u64,
    /// How many cars had let guests out when that was last looked at.
    hall_stops: u32,
    watch: GalaWatch,
}

impl Gala {
    pub(super) fn new(rules: GalaRules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }
}

/// What there has been of such evenings in a session, kept as a resource of the server's world
/// for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GalaWatch {
    /// What goes on by now.
    pub phase: Option<GalaPhase>,
    /// Where carpets lie: where each begins, and the compass direction it leads in, in radians.
    pub carpets: Vec<(Geodetic, f64)>,
    /// How many people stand there, and how many guests are on the carpets.
    pub onlookers: usize,
    /// How many guests are on the carpets.
    pub guests: usize,
    /// How many have gone in, or been fetched.
    pub gone_in: u32,
}

impl Carpet {
    /// A place so far from the kerb and so far to the right of the middle, in metres.
    fn spot(&self, along_m: f64, right_m: f64) -> Geodetic {
        from_there(self.kerb, self.faces_rad, (right_m, along_m))
    }

    fn clear(self, physics: &mut dyn PhysicsPort, world: &mut World) {
        let guests = self.pairs.into_iter().flat_map(|pair| pair.figures);
        for figure in guests.chain(self.still) {
            world.despawn(figure.entity);
        }
        for thing in self.things {
            world.despawn(thing);
        }
        for body in self.solids {
            let _ = physics.remove_body(body);
        }
    }
}

impl PlayServer {
    /// What goes on before the halls after so many seconds of play, where there is any player
    /// with the weather for it.
    pub(super) fn gala_phase(&self, seconds: f64) -> Option<GalaPhase> {
        if self.config.halls.is_empty() {
            return None;
        }
        let (skies, hours) = (self.skies(), self.local_hours(seconds));
        let mut players = self.watchers().into_iter();
        players.find_map(|at| {
            let outdoors = skies.at(at).outdoor_share();
            self.gala.rules.phase(hours, outdoors)
        })
    }

    /// What goes on before a hall at a place, in Earth-centred metres, by the weather there.
    fn gala_phase_at(&self, seconds: f64, at: ow_math::DVec3) -> Option<GalaPhase> {
        let outdoors = self.weather_near(at).outdoor_share();
        self.gala.rules.phase(self.local_hours(seconds), outdoors)
    }

    /// One tick of what goes on before the halls.
    pub(super) fn step_gala(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if self.config.halls.is_empty() {
            return;
        }
        let phase = self.gala_phase(context.clock.simulated_seconds());
        self.gala.ticks += 1;
        if self.gala.ticks % LOOK_EVERY_TICKS == 1 {
            self.look_at_halls(context);
        }
        let person = self.person_size();
        let stops = self.traffic.hall_stops();
        let has_car = stops != self.gala.hall_stops;
        self.gala.hall_stops = stops;
        let (ground, world) = (&self.ground, &mut *context.world);
        for carpet in self.gala.carpets.values_mut() {
            carpet.since_pair_s += dt;
            let leaves = phase == Some(GalaPhase::Leaving);
            let is_open = matches!(phase, Some(GalaPhase::Arrivals | GalaPhase::Leaving));
            if is_open
                && has_car
                && carpet.since_pair_s > PAIRS_APART_S
                && carpet.pairs.len() < MOST_PAIRS
            {
                carpet.since_pair_s = 0.0;
                let along_m = if leaves { carpet.long_m } else { 0.4 };
                let way_rad = carpet.faces_rad + if leaves { PI } else { 0.0 };
                let gown = GOWNS[carpet.rng.index(GOWNS.len())];
                let looks = [(StandIn::Gowned, gown), (StandIn::Person, SUIT)];
                let figures = [(-1.0, looks[0]), (1.0, looks[1])].map(|(side, (kind, color))| {
                    let at = carpet.spot(along_m, side * GUESTS_APART_M);
                    let mut one = Figure::new(world, (kind, person, color), (at, way_rad));
                    one.goes(at, way_rad, ground, world);
                    one
                });
                carpet.pairs.push(Pair {
                    figures,
                    along_m,
                    leaves,
                    poses_s: leaves.then_some(0.0),
                });
            }
            let pose_s = carpet.rng.range(POSE_S.0, POSE_S.1);
            let (kerb, faces_rad, long_m) = (carpet.kerb, carpet.faces_rad, carpet.long_m);
            let mut gone_in = 0;
            carpet.pairs.retain_mut(|pair| {
                if pair.poses_s.is_none() && pair.along_m >= POSE_AT_M {
                    pair.poses_s = Some(pose_s);
                }
                let left_s = pair.poses_s.unwrap_or(0.0);
                let stands = left_s > 0.0;
                if stands {
                    pair.poses_s = Some(left_s - dt);
                } else {
                    let way = if pair.leaves { -1.0 } else { 1.0 };
                    pair.along_m += way * GUESTS_M_S * dt;
                }
                if !(0.2..=long_m + 0.1).contains(&pair.along_m) {
                    for figure in &pair.figures {
                        world.despawn(figure.entity);
                    }
                    gone_in += 2;
                    return false;
                }
                let turned_rad = match (stands, pair.leaves) {
                    // To the photographers, who stand on the left.
                    (true, _) => -FRAC_PI_2,
                    (false, true) => PI,
                    (false, false) => 0.0,
                };
                for (figure, side) in pair.figures.iter_mut().zip([-1.0, 1.0]) {
                    // One beside the other also as they stand.
                    let (right_m, along_m) = if stands {
                        (-0.2, pair.along_m + side * GUESTS_APART_M)
                    } else {
                        (side * GUESTS_APART_M, pair.along_m)
                    };
                    let at = from_there(kerb, faces_rad, (right_m, along_m));
                    figure.goes(at, faces_rad + turned_rad, ground, world);
                }
                true
            });
            self.gala.watch.gone_in += gone_in;
        }
        let carpets = || self.gala.carpets.values();
        let places = carpets()
            .map(|carpet| (carpet.kerb, carpet.faces_rad))
            .collect();
        let onlookers = carpets().map(|carpet| carpet.still.len()).sum();
        let guests = carpets().map(|carpet| carpet.pairs.len() * 2).sum();
        let watch = &mut self.gala.watch;
        (watch.phase, watch.carpets) = (phase, places);
        (watch.onlookers, watch.guests) = (onlookers, guests);
        context.world.insert_resource(watch.clone());
    }

    /// Puts out what belongs before the halls near players, and takes away what is over. Nobody
    /// sees either.
    fn look_at_halls(&mut self, context: &mut ServerContext<'_>) {
        let players = self.watchers();
        let seconds = context.clock.simulated_seconds();
        let physics = context.ports.physics.as_mut();
        let over: Vec<usize> = self
            .gala
            .carpets
            .iter()
            .filter(|(_, carpet)| {
                let away_m = nearest_m(&players, carpet.kerb.to_ecef());
                away_m > VANISH_BEYOND_M
                    || (away_m > SEEN_WITHIN_M * 2.0
                        && self.gala_phase_at(seconds, carpet.kerb.to_ecef()) != Some(carpet.phase))
            })
            .map(|(hall, _)| *hall)
            .collect();
        for hall in over {
            if let Some(carpet) = self.gala.carpets.remove(&hall) {
                carpet.clear(physics, context.world);
            }
        }
        let near: Vec<_> = self
            .traffic
            .kerbsides()
            .filter(|kerb| nearest_m(&players, kerb.at.to_ecef()) < APPEAR_WITHIN_M)
            .collect();
        let seen: Vec<usize> = near.iter().map(|kerb| kerb.hall).collect();
        let before = std::mem::replace(&mut self.gala.seen, seen);
        for kerb in near {
            let Some(phase) = self.gala_phase_at(seconds, kerb.at.to_ecef()) else {
                continue;
            };
            let away_m = nearest_m(&players, kerb.at.to_ecef());
            let is_first = !before.contains(&kerb.hall);
            if self.gala.carpets.contains_key(&kerb.hall)
                || !(is_first || away_m > SEEN_WITHIN_M * 2.0)
                || Self::is_ceded(&self.ceded, kerb.at.to_ecef())
            {
                continue;
            }
            if let Some(carpet) = self.lay_carpet(kerb.hall, kerb.at, phase, context) {
                Self::log_occasion("a red carpet lies before a hall", kerb.at, context);
                self.gala.carpets.insert(kerb.hall, carpet);
            }
        }
    }

    /// Lays a carpet from the kerb to the door of a hall, with all that stands beside it.
    fn lay_carpet(
        &self,
        hall: usize,
        kerb: Geodetic,
        phase: GalaPhase,
        context: &mut ServerContext<'_>,
    ) -> Option<Carpet> {
        let on_ground = |at: Geodetic| {
            let height_m =
                (self.ground).surface_m(at.latitude_rad, at.longitude_rad, kerb.height_m)?;
            Some(Geodetic { height_m, ..at })
        };
        let door = self.config.halls.get(hall)?.place;
        let kerb = on_ground(kerb)?;
        let to_door = LocalFrame::at(kerb).to_local(
            Geodetic {
                height_m: kerb.height_m,
                ..door
            }
            .to_ecef(),
        );
        let mut carpet = Carpet {
            kerb,
            faces_rad: to_door.x.atan2(-to_door.z),
            long_m: hypot(to_door.x, to_door.z).min(LONGEST_M),
            things: Vec::new(),
            solids: Vec::new(),
            still: Vec::new(),
            pairs: Vec::new(),
            rng: SeededRng::new(THERE_SALT).fork(hall as u64),
            phase,
            since_pair_s: PAIRS_APART_S,
        };
        if carpet.long_m < SHORTEST_M {
            return None;
        }
        let person = self.person_size();
        let (world, physics) = (&mut *context.world, context.ports.physics.as_mut());
        let pieces = (carpet.long_m / PIECE_M).ceil().max(1.0);
        let each_m = carpet.long_m / pieces;
        for piece in 0..pieces as usize {
            let from_m = piece as f64 * each_m;
            // It lies over the highest of the ground from one side of it to the other.
            let across = [-0.5, 0.0, 0.5].map(|share| share * f64::from(CARPET_WIDE_M));
            let over = |at_m: f64| {
                let heights = across.map(|side_m| on_ground(carpet.spot(at_m, side_m)));
                let heights = heights.into_iter().flatten().map(|at| at.height_m);
                heights.reduce(f64::max)
            };
            let (Some(from), Some(to)) = (over(from_m), over(from_m + each_m)) else {
                continue;
            };
            let rises_m = to - from;
            let mut middle = carpet.spot(from_m + each_m * 0.5, 0.0);
            middle.height_m =
                f64::midpoint(from, to) + CARPET_UP_M - f64::from(CARPET_THICK_M) * 0.5;
            let look = Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: Vec3::new(
                    CARPET_WIDE_M,
                    CARPET_THICK_M,
                    hypot(each_m, rises_m) as f32 + 0.04,
                ),
                color: CARPET,
            };
            let place = car_transform(middle, carpet.faces_rad, rises_m.atan2(each_m));
            carpet.things.push(spawn_replicated(world, place, look).0);
        }
        // What stands beside it, where there is room.
        let is_free = |at: Geodetic, clear_m: f64| {
            self.is_clear_of_buildings(at, clear_m)
                && !self.town.is_driven(at)
                && !is_by_tree(&self.ground, at, clear_m)
        };
        let rail = Prop::CrowdRail.size_m();
        let mut put = |carpet: &mut Carpet, prop: Prop, at: Geodetic, faces_rad: f64, color| {
            let size = prop.size_m();
            let mut middle = at;
            middle.height_m += f64::from(size.y) * 0.5;
            let look = Appearance::Primitive {
                shape: PrimitiveShape::Prop(prop),
                size,
                color,
            };
            let place = Self::person_transform(middle, faces_rad);
            carpet.things.push(spawn_replicated(world, place, look).0);
            let solid = [(Vec3::new(0.0, size.y * 0.5, 0.0), size)];
            carpet
                .solids
                .extend(solid_of(physics, at, faces_rad, &solid));
        };
        let rails_m = RAILS_FOR_M.min(carpet.long_m - RAILS_FROM_M - 1.0);
        for side in [-1.0, 1.0] {
            let looks_rad = carpet.faces_rad - side * FRAC_PI_2;
            for number in 0..(rails_m / f64::from(rail.x)).floor().max(0.0) as usize {
                let along_m = RAILS_FROM_M + (number as f64 + 0.5) * f64::from(rail.x);
                let at = on_ground(carpet.spot(along_m, side * RAILS_ASIDE_M));
                if let Some(at) = at.filter(|at| is_free(*at, 0.5)) {
                    put(&mut carpet, Prop::CrowdRail, at, looks_rad, RAIL_COLOR);
                }
            }
            let at = on_ground(carpet.spot(LAMPS_AT_M, side * LAMPS_ASIDE_M));
            if let Some(at) = at.filter(|at| LAMPS_AT_M < carpet.long_m && is_free(*at, 1.6)) {
                put(&mut carpet, Prop::LightTower, at, looks_rad, LAMP_COLOR);
            }
        }
        let is_loud = phase != GalaPhase::Show;
        let many = self.gala.rules.onlookers.clamp(0.0, 80.0);
        let many = if is_loud { many } else { many * 0.3 } as usize;
        for _ in 0..many * 3 {
            if carpet.still.len() >= many {
                break;
            }
            let side = if carpet.rng.chance(0.5) { 1.0 } else { -1.0 };
            let behind_m = carpet.rng.range(BEHIND_RAILS_M.0, BEHIND_RAILS_M.1);
            let along_m = RAILS_FROM_M + carpet.rng.range(0.0, rails_m.max(0.1));
            let color = COATS[carpet.rng.index(COATS.len())];
            let does = carpet.rng.next_f64();
            let Some(at) = on_ground(carpet.spot(along_m, side * (RAILS_ASIDE_M + behind_m)))
            else {
                continue;
            };
            let place = at.to_ecef();
            let is_apart =
                (carpet.still.iter()).all(|other| other.place.to_ecef().distance(place) > APART_M);
            if !is_apart || !is_free(at, 0.5) {
                continue;
            }
            let kind = if is_loud && does < CHEER {
                StandIn::Dancing
            } else if is_loud && does < CHEER + FILM {
                StandIn::Filming
            } else {
                StandIn::Person
            };
            let looks_rad = carpet.faces_rad - side * FRAC_PI_2;
            let look = (kind, person, color);
            (carpet.still).push(Figure::new(context.world, look, (at, looks_rad)));
        }
        for number in 0..PHOTOGRAPHERS {
            let along_m = PHOTOGRAPHERS_FROM_M + number as f64 * PHOTOGRAPHERS_APART_M;
            let at = on_ground(carpet.spot(along_m, -PHOTOGRAPHERS_ASIDE_M));
            let Some(at) = at.filter(|_| is_loud && along_m < carpet.long_m) else {
                continue;
            };
            let look = (StandIn::Filming, person, COATS[5]);
            let figure = Figure::new(context.world, look, (at, carpet.faces_rad + FRAC_PI_2));
            carpet.still.push(figure);
        }
        Some(carpet)
    }
}
