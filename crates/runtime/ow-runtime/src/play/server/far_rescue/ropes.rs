//! The crew with ropes: two come to the top of a cliff, one goes down the face to whoever is
//! stuck there, and the other brings both up.

use super::super::PlayServer;
use super::super::town::apart;
use super::crew::{Crew, Line, bearing_rad, raised};
use super::spots::aside;
use super::{COMES_WITHIN_S, Call, Stage, Who, pose};
use crate::ServerContext;
use ow_geo::Geodetic;
use ow_math::{SeededRng, Transform};
use ow_session::StandIn;

/// Mixed into the seed of who comes to a cliff.
const ROPES_SALT: u64 = 0x0072_6f70_6573;
/// How far from whoever is stuck the top of a cliff may be over the ground, in metres, how far
/// apart the places looked at are, and how much higher the top is at least and at most.
const TOP_WITHIN_M: f64 = 70.0;
const LOOKS_EVERY_M: f64 = 2.0;
const TOP_OVER_M: (f64, f64) = (3.0, 60.0);
/// How level the top is, as a slope in radians, and how far back from its edge that is so too,
/// in metres.
const TOP_LEVEL_RAD: f64 = 0.3;
const STANDS_BACK_M: f64 = 3.0;
/// How far from the edge the crew comes into the world, in metres, at most and at least, and
/// how far they go on foot for each step that is looked at.
const COMES_FROM_M: (f64, f64) = (45.0, 8.0);
const COMES_EVERY_M: f64 = 3.0;
/// How steep a way they go, as a slope in radians, and how much room there is, in metres.
const WALKS_UP_RAD: f64 = 0.4;
const ROOM_M: f64 = 1.5;
/// How fast they come and go, in metres per second.
const COMES_M_S: f64 = 2.4;
const GOES_M_S: f64 = 1.3;
/// How high over the feet the rope is held and made fast, in metres.
const HANDS_UP_M: f64 = 1.05;
/// How far beside the one on the rope whoever they fetched is, in metres.
const BESIDE_M: f64 = 0.6;
/// How far from every player the crew has to be to be gone, in metres.
const GONE_M: f64 = 90.0;

impl PlayServer {
    /// Where a crew with ropes lets one down to a place on a cliff, and where they come from.
    /// `None` where nobody can stand over it, for somebody who is badly hurt, and in the share
    /// of cases in which a helicopter comes.
    pub(super) fn ropes_for(&self, call: &Call, at: Geodetic) -> Option<(Geodetic, Geodetic)> {
        let seed = self.config.weather_seed ^ ROPES_SALT;
        let mut rng = SeededRng::new(seed).fork(call.at.longitude_rad.to_bits());
        let is_hurt = matches!(&call.who, Who::Player(peer) if self.is_hurt(*peer));
        if is_hurt || rng.next_f64() >= self.far.rules.ropes_share {
            return None;
        }
        let frame = ow_geo::LocalFrame::at(Geodetic {
            height_m: 0.0,
            ..at
        });
        let clear = self.clear_around(&frame, TOP_WITHIN_M + COMES_FROM_M.0 + ROOM_M);
        let (sin, cos) = self.uphill_rad(at).sin_cos();
        let on = |away_m: f64| {
            let there = aside(at, sin * away_m, cos * away_m);
            let height_m = self
                .ground
                .height_m(there.latitude_rad, there.longitude_rad)?;
            Some(Geodetic { height_m, ..there })
        };
        let stands = |away_m: f64, most_rad: f64| {
            on(away_m).filter(|there| {
                self.slope_rad(*there).is_some_and(|slope| slope < most_rad)
                    && clear.is_free(&frame, *there, ROOM_M)
            })
        };
        let (least_m, most_m) = TOP_OVER_M;
        let steps = (TOP_WITHIN_M / LOOKS_EVERY_M) as u32;
        let (edge_m, edge) = (1..=steps).find_map(|step| {
            let away_m = f64::from(step) * LOOKS_EVERY_M;
            let edge = stands(away_m, TOP_LEVEL_RAD)?;
            stands(away_m + STANDS_BACK_M, TOP_LEVEL_RAD)?;
            let over_m = edge.height_m - at.height_m;
            (least_m..=most_m)
                .contains(&over_m)
                .then_some((away_m, edge))
        })?;
        let (farthest_m, nearest_m) = COMES_FROM_M;
        let from = (1..=(farthest_m / COMES_EVERY_M) as u32)
            .map(|step| f64::from(step) * COMES_EVERY_M)
            .map_while(|back_m| Some((back_m, stands(edge_m + back_m, WALKS_UP_RAD)?)))
            .last()
            .filter(|(back_m, _)| *back_m >= nearest_m)?
            .1;
        Some((edge, from))
    }

    /// Moves a crew with ropes on by a tick, given where whoever they came for is. Returns the
    /// call unless it is over.
    pub(super) fn ropes_go_on(
        &mut self,
        mut call: Call,
        mut crew: Crew,
        at: Geodetic,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Call> {
        let edge = crew.edge.unwrap_or(crew.from);
        match call.stage {
            Stage::Rung | Stage::Coming => {
                if call.for_s > COMES_WITHIN_S {
                    call.crew = Some(crew);
                    self.end_far_with(call, "They could not get through to you.", context);
                    return None;
                }
                let left_m = crew.walks(edge, COMES_M_S, dt);
                self.stands_or_swims(&mut crew.place, context);
                if left_m < 0.3 {
                    crew.heading_rad = bearing_rad(edge, at);
                    crew.line = Some(Line::from(raised(edge, HANDS_UP_M), 0.1, context.world));
                    call.goes_on_to(Stage::LineDown);
                }
            }
            // Down the face to them, and up again with them.
            _ => {
                let foot = if call.has_them() { call.at } else { at };
                let whole_m = edge.to_ecef().distance(foot.to_ecef()).max(0.1);
                let step_m = self.far.rules.climbs_m_s.max(0.1) * dt;
                let is_down = call.stage == Stage::LineDown;
                let out_m = crew.line.as_mut().map_or(0.0, |line| {
                    let out_m = if is_down { step_m } else { -step_m };
                    line.out_m = (line.out_m + out_m).clamp(0.0, whole_m);
                    line.out_m
                });
                let share = out_m / whole_m;
                let climber = self.on_the_face(edge, foot, share);
                let uphill_rad = bearing_rad(foot, edge);
                if let Some(other) = crew.helmsman {
                    if let Some(shown) = context.world.get_mut::<Transform>(other) {
                        *shown = Self::person_transform(climber, uphill_rad);
                    }
                    pose(other, StandIn::Climbing, context.world);
                }
                if let Some(line) = &crew.line {
                    let (hands, belt) = (raised(edge, HANDS_UP_M), raised(climber, HANDS_UP_M));
                    line.show_to(hands, belt, context.world);
                }
                if is_down && apart(climber, at).0 < BESIDE_M * 1.5 {
                    self.is_taken_up(&call, at, context);
                    call.at = at;
                    call.goes_on_to(Stage::LineUp);
                } else if !is_down {
                    let (sin, cos) = uphill_rad.sin_cos();
                    let mut feet = aside(climber, cos * BESIDE_M, -sin * BESIDE_M);
                    self.stands_or_swims(&mut feet, context);
                    if out_m <= 0.0 {
                        // On level ground, a step or two back from the edge.
                        feet = aside(edge, sin * STANDS_BACK_M, cos * STANDS_BACK_M);
                        self.stands_or_swims(&mut feet, context);
                    }
                    self.carry(&mut call, feet, dt);
                    if let Who::Stranded(someone) = &mut call.who {
                        someone.heading_rad = uphill_rad;
                    }
                    if out_m <= 0.0 {
                        if let Some(other) = crew.helmsman {
                            pose(other, StandIn::Person, context.world);
                        }
                        call.crew = Some(crew);
                        self.is_safe(call, context);
                        return None;
                    }
                }
            }
        }
        if let Some(shown) = context.world.get_mut::<Transform>(crew.entity) {
            *shown = Self::person_transform(crew.place, crew.heading_rad);
        }
        self.show_crew(&crew, context.world);
        call.crew = Some(crew);
        self.show_fetched(&call, context);
        Some(call)
    }

    /// The place on the ground so large a share of the way from the top of a cliff down to
    /// another.
    fn on_the_face(&self, edge: Geodetic, foot: Geodetic, share: f64) -> Geodetic {
        let (sin, cos) = bearing_rad(edge, foot).sin_cos();
        let away_m = apart(edge, foot).0 * share;
        let there = aside(edge, sin * away_m, cos * away_m);
        let level_m = edge.height_m + (foot.height_m - edge.height_m) * share;
        let ground_m = self
            .ground
            .height_m(there.latitude_rad, there.longitude_rad);
        Geodetic {
            height_m: ground_m.unwrap_or(level_m),
            ..there
        }
    }

    /// Has a crew with ropes walk back to where they came from. Returns how far that still is
    /// and how far from every player they are gone, in metres.
    pub(super) fn ropes_go_home(
        &self,
        crew: &mut Crew,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> (f64, f64) {
        let left_m = crew.walks(crew.from, GOES_M_S, dt);
        self.stands_or_swims(&mut crew.place, context);
        if let Some(shown) = context.world.get_mut::<Transform>(crew.entity) {
            *shown = Self::person_transform(crew.place, crew.heading_rad);
        }
        if let Some(other) = crew.helmsman {
            pose(other, StandIn::Person, context.world);
        }
        (left_m, GONE_M)
    }
}
