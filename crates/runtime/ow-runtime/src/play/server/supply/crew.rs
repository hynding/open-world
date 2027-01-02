//! The crew that mends what a quarter is supplied with: somebody in a vest who walks up,
//! puts a cone down, kneels at the work and walks away again.

use super::super::PlayServer;
use super::super::far_rescue::spots::aside;
use super::super::occasions::{APPEAR_WITHIN_M, Figure, SEEN_WITHIN_M, nearest_m};
use super::super::town::festive::way_to;
use super::which;
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_math::{DVec3, Vec3};
use ow_session::StandIn;
use ow_sound::NoiseKind;
use std::f64::consts::TAU;

/// How far off they come from, in metres, how fast they walk, in metres per second, and how
/// near they kneel, in metres.
const COMES_FROM_M: (f64, f64) = (45.0, 120.0);
const WALKS_M_S: f64 = 1.8;
const STANDS_M: f64 = 1.9;
/// How long their way takes at most for which they set out early, in seconds.
const ON_THE_WAY_S: f64 = 60.0;
/// The least time there has to be left for that beside their work, in seconds: what is mended
/// sooner is mended out of sight.
const ON_THE_WAY_LEAST_S: f64 = 20.0;
/// How often their tools are heard, in seconds.
const HEARD_EVERY_S: f64 = 1.5;
/// How far beside them their cone stands, in metres, and its size and colour.
const CONE_BESIDE_M: f64 = 0.9;
const CONE_M: Vec3 = Vec3::new(0.38, 0.74, 0.38);
const CONE: [f32; 4] = [0.85, 0.2, 0.02, 1.0];
const VEST: [f32; 4] = [0.8, 0.42, 0.02, 1.0];

/// Somebody who mends it, and their cone while they are at it.
pub(super) struct Crew {
    figure: Figure,
    cone: Option<Figure>,
    from: Geodetic,
    works_s: f64,
}

impl Crew {
    /// Whether they are there and at work.
    pub(super) fn is_at_work(&self) -> bool {
        self.works_s > 0.0
    }

    /// Where they are, in Earth-centred metres, and whether they work.
    pub(super) fn seen(&self) -> (DVec3, bool) {
        (self.figure.place.to_ecef(), self.cone.is_some())
    }
}

impl PlayServer {
    /// Has crews come where a fault is soon to be mended and somebody is there to see it, work,
    /// and go.
    pub(super) fn step_crews(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        if self.supplies.jobs.is_empty() && self.supplies.leaving.is_empty() {
            return;
        }
        let players = self.watchers();
        let works_s = self.supplies.rules.works_s.max(0.0);
        let due: Vec<_> = (self.supplies.utilities.faults())
            .filter_map(|fault| Some((which(fault), fault.at?, fault.left_s)))
            .collect();
        for (key, at, left_s) in due {
            let Some(job) = self.supplies.jobs.get_mut(&key) else {
                continue;
            };
            let crew = job.crew.take();
            let crew = match crew {
                None if !(ON_THE_WAY_LEAST_S..=ON_THE_WAY_S).contains(&(left_s - works_s))
                    || nearest_m(&players, at.to_ecef()) > APPEAR_WITHIN_M =>
                {
                    continue;
                }
                None => self.crew_sets_out(at, &players, context),
                Some(mut crew) => {
                    let is_done = self.crew_works(&mut crew, at, (dt, works_s), context);
                    let left_s = if is_done { 0.0 } else { left_s.max(1.0) };
                    self.supplies.utilities.takes(key.0, key.1, left_s);
                    Some(crew)
                }
            };
            if let Some(job) = self.supplies.jobs.get_mut(&key) {
                job.crew = crew;
            }
        }
        let mut leaving = std::mem::take(&mut self.supplies.leaving);
        leaving.retain_mut(|crew| {
            if let Some(cone) = crew.cone.take() {
                context.world.despawn(cone.entity);
                crew.figure.becomes(StandIn::Person, context.world);
            }
            let (away_m, way_rad) = way_to(crew.figure.place, crew.from);
            if away_m > STANDS_M {
                self.walks(&mut crew.figure, (WALKS_M_S * dt, way_rad), context);
            }
            let from_m = nearest_m(&players, crew.figure.place.to_ecef());
            let is_gone = away_m <= STANDS_M || from_m > SEEN_WITHIN_M;
            if is_gone {
                context.world.despawn(crew.figure.entity);
            }
            !is_gone
        });
        self.supplies.leaving = leaving;
    }

    fn walks(
        &self,
        figure: &mut Figure,
        (step_m, way_rad): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        let (sin, cos) = way_rad.sin_cos();
        let next = aside(figure.place, sin * step_m, cos * step_m);
        figure.goes(next, way_rad, &self.ground, context.world);
    }

    /// Somebody comes round a corner that nobody looks at, if there is one.
    fn crew_sets_out(
        &self,
        at: Geodetic,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) -> Option<Crew> {
        let unseen = |from: &Geodetic| nearest_m(players, from.to_ecef()) > COMES_FROM_M.0;
        let ways = self.town.footways_near(at, COMES_FROM_M);
        let nearest = ways
            .into_iter()
            .filter(unseen)
            .min_by(|a, b| way_to(at, *a).0.total_cmp(&way_to(at, *b).0));
        // Where no path is known they come from any side.
        let mut around = (0..12).map(|side| {
            let (sin, cos) = (f64::from(side) / 12.0 * TAU).sin_cos();
            aside(at, sin * COMES_FROM_M.0 * 1.2, cos * COMES_FROM_M.0 * 1.2)
        });
        let from = nearest.or_else(|| around.find(unseen))?;
        let height_m = self.ground.height_m(from.latitude_rad, from.longitude_rad);
        let from = Geodetic {
            height_m: height_m.unwrap_or(from.height_m),
            ..from
        };
        let look = (StandIn::Person, self.person_size(), VEST);
        let faces_rad = way_to(from, at).1;
        Some(Crew {
            figure: Figure::new(context.world, look, (from, faces_rad)),
            cone: None,
            from,
            works_s: 0.0,
        })
    }

    /// Walks up to the fault and works at it. Returns whether it is done.
    fn crew_works(
        &mut self,
        crew: &mut Crew,
        at: Geodetic,
        (dt, works_s): (f64, f64),
        context: &mut ServerContext<'_>,
    ) -> bool {
        let (away_m, way_rad) = way_to(crew.figure.place, at);
        if away_m > STANDS_M {
            let step_m = (WALKS_M_S * dt).min(away_m - STANDS_M + 1e-3);
            self.walks(&mut crew.figure, (step_m, way_rad), context);
            return false;
        }
        if crew.cone.is_none() {
            let (sin, cos) = way_rad.sin_cos();
            let foot = crew.figure.place;
            let beside = aside(foot, cos * CONE_BESIDE_M, -sin * CONE_BESIDE_M);
            let up_m = f64::from(CONE_M.y) * 0.5;
            let middle = Geodetic {
                height_m: foot.height_m + up_m,
                ..beside
            };
            let look = (StandIn::Cone, CONE_M, CONE);
            crew.cone = Some(Figure::new(context.world, look, (middle, 0.0)));
            crew.figure.becomes(StandIn::Kneeling, context.world);
        }
        let before = (crew.works_s / HEARD_EVERY_S).floor();
        crew.works_s += dt;
        if (crew.works_s / HEARD_EVERY_S).floor() > before {
            (self.noise).make(NoiseKind::Ratchet, crew.figure.place.to_ecef(), 0.0);
        }
        crew.works_s >= works_s
    }
}
