//! The crew of a fire engine with its ladder: for whoever is stuck on a roof or at a window.
//!
//! The engine stops on the road before the building, its ladder turns and goes out to them,
//! and one of the crew climbs it, goes over the roof to them if that is needed, and brings
//! them down ahead of the ladder's foot. Then the ladder is taken in and the crew drives off.

use super::super::medics::{CREW_RUNS_M_S, CREW_WALKS_M_S, gets_out_at, is_near_enough};
use super::super::noise::winches_sound;
use super::super::traffic::{Responder, Service};
use super::super::{PlayServer, brigade};
use super::crew::{Crew, Kind, bearing_rad, raised};
use super::heights::{HighPlace, TURNTABLE_UP_M};
use super::spots::aside;
use super::{COMES_WITHIN_S, Call, Stage, Who, pose};
use crate::{ServerContext, spawn_replicated};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3, hypot, wrap_angle};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;

/// The numbers of fire engines that come with their ladder, which no place on a lane is
/// likely to have.
const ENGINE_IDS: u64 = 0x6c61_6464_0000_0000;
/// How long each section of a ladder is, how wide the lowest one and how high its rails are,
/// how much narrower each next one is, and how far two lie in each other at least, in metres.
const SECTION_M: f64 = 6.6;
const WIDE_M: f32 = 0.86;
const RAILS_M: f32 = 0.3;
const NARROWER_M: f32 = 0.07;
const LAPS_M: f64 = 0.6;
/// The most sections one has.
const MOST_SECTIONS: usize = 7;
/// How far behind the middle of the engine its foot is, in metres.
const FOOT_BACK_M: f64 = 1.9;
/// How much farther than the rules say a ladder goes where the engine could not stop any
/// nearer, in metres.
const A_LITTLE_M: f64 = 3.0;
/// What a ladder is painted.
const PAINT: [f32; 4] = [0.62, 0.64, 0.66, 1.0];
/// For which share of the time it takes to raise a ladder it turns; then it goes out.
const TURNS_FOR: f64 = 0.45;
/// How far over the rungs the feet of somebody on them are, and how far above whoever helps
/// them somebody on the way down is, in metres.
const FEET_OVER_M: f64 = 0.1;
const AHEAD_M: f64 = 1.1;
/// At which shares of the way up whoever brings somebody down speaks to them again, and how high
/// over their feet, in metres.
const TALKS_AT: [f64; 2] = [0.66, 0.33];
const MOUTH_M: f64 = 1.6;
/// How near somebody on a roof one of the crew takes hold of them, in metres.
const TAKES_M: f64 = 0.9;
/// How far beside the engine somebody is put down, in metres.
const PUT_DOWN_M: f64 = 1.3;

/// A ladder on its engine.
pub(super) struct Raised {
    sections: Vec<Entity>,
    foot: Geodetic,
    tip: Geodetic,
    /// The way the engine faces, as a compass direction in radians.
    heading_rad: f64,
    /// How far it has been raised, as a share: it turns first and then goes out.
    share: f64,
    /// How far up whoever climbs it is, as a share, and whether they are on the roof.
    up: f64,
    is_over: bool,
}

/// What a crew with a ladder has besides itself.
#[derive(Default)]
pub(super) struct Engine {
    /// The number of the fire engine.
    number: u64,
    ladder: Option<Raised>,
}

/// How a figure of `kind` as large as `size` looks in the paint of a ladder.
fn section(number: usize) -> Appearance {
    Appearance::Figure {
        kind: StandIn::RaisedLadder,
        size: Vec3::new(
            WIDE_M - NARROWER_M * number as f32,
            RAILS_M - 0.02 * number as f32,
            SECTION_M as f32,
        ),
        color: PAINT,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

impl Raised {
    fn new(engine: &Responder, foot: Geodetic, tip: Geodetic, world: &mut World) -> Self {
        let long_m = foot.to_ecef().distance(tip.to_ecef());
        let step_m = SECTION_M - LAPS_M;
        let count = ((long_m - LAPS_M) / step_m).ceil().max(1.0) as usize;
        let sections = (0..count.min(MOST_SECTIONS))
            .map(|number| spawn_replicated(world, Transform::IDENTITY, section(number)).0)
            .collect();
        let raised = Self {
            sections,
            foot,
            tip,
            heading_rad: engine.heading_rad,
            share: 0.0,
            up: 0.0,
            is_over: false,
        };
        raised.show(world);
        raised
    }

    /// The way it points, as a compass direction and a slope, both in radians, and how far
    /// its tip is from its foot, in metres, as far as it has been raised.
    fn points(&self) -> (f64, f64, f64) {
        let way = LocalFrame::at(self.foot).to_local(self.tip.to_ecef());
        let eased = |share: f64| {
            let share = share.clamp(0.0, 1.0);
            share * share * (3.0 - 2.0 * share)
        };
        let turned = eased(self.share / TURNS_FOR);
        let out = eased((self.share - TURNS_FOR) / (1.0 - TURNS_FOR));
        let turn_rad = wrap_angle(way.x.atan2(-way.z) - self.heading_rad);
        let slope_rad = way.y.atan2(hypot(way.x, way.z));
        let long_m = way.length().max(SECTION_M);
        (
            self.heading_rad + turn_rad * turned,
            slope_rad * turned,
            SECTION_M + (long_m - SECTION_M) * out,
        )
    }

    /// Draws it as far as it has been raised.
    fn show(&self, world: &mut World) {
        let (heading_rad, slope_rad, long_m) = self.points();
        let (sin, cos) = heading_rad.sin_cos();
        let (rises, level) = slope_rad.sin_cos();
        let gaps = self.sections.len().saturating_sub(1).max(1) as f64;
        let step_m = (long_m - SECTION_M) / gaps;
        for (number, entity) in self.sections.iter().enumerate() {
            let along_m = step_m * number as f64;
            let at = aside(self.foot, sin * level * along_m, cos * level * along_m);
            // Each next one lies in the one before.
            let at = raised(at, rises * along_m + 0.02 * number as f64);
            if let Some(shown) = world.get_mut::<Transform>(*entity) {
                *shown = super::super::traffic::car_transform(at, heading_rad, slope_rad);
            }
        }
    }

    /// What is heard of it, and where, that had been raised by a share of `was`: its turntable and
    /// its sections, said anew while `is_due`, and its pawls as it stands or lies where it has to.
    fn sounds(&self, was: f64, is_due: bool) -> [Option<(NoiseKind, DVec3)>; 2] {
        let now = self.share;
        let has_passed = |at: f64| (was < at) != (now < at);
        let goes = if now.max(was) <= TURNS_FOR {
            (NoiseKind::LadderTurns, self.foot)
        } else {
            (NoiseKind::LadderSlides, self.foot)
        };
        let goes_on = (0.0..1.0).contains(&now) && (is_due || has_passed(TURNS_FOR));
        let locks = has_passed(1.0) || (was > 0.0 && now <= 0.0);
        let heard = |(kind, at): (NoiseKind, Geodetic)| (kind, at.to_ecef());
        [
            goes_on.then(|| heard(goes)),
            locks.then(|| heard((NoiseKind::LadderLocks, self.foot))),
        ]
    }

    /// The place of the feet of somebody on it, as a share of the way up.
    fn rung(&self, share: f64) -> Geodetic {
        let share = share.clamp(0.0, 1.0);
        let at = self.foot.to_ecef().lerp(self.tip.to_ecef(), share);
        raised(Geodetic::from_ecef(at), FEET_OVER_M)
    }

    fn long_m(&self) -> f64 {
        self.foot.to_ecef().distance(self.tip.to_ecef()).max(1.0)
    }

    fn goes_away(self, world: &mut World) {
        for section in self.sections {
            world.despawn(section);
        }
    }
}

impl PlayServer {
    /// Sends a fire engine with its ladder to somebody high up. Nothing while none can come.
    pub(super) fn send_ladder(
        &mut self,
        high: HighPlace,
        context: &mut ServerContext<'_>,
    ) -> Option<Crew> {
        let players = self.watchers();
        let shapes = self.traffic_shapes();
        let number = ENGINE_IDS + u64::from(self.far.watch.sent);
        let to = (number, high.tip.to_ecef(), self.far.rules.ladder_m);
        let sent = self.traffic.send_responder(
            Service::Fire,
            to,
            &players,
            &shapes,
            context.world,
            &mut *context.ports.physics,
        )?;
        let car = self.traffic.responder(sent)?;
        let mut crew = self.crew_appears(Kind::Ladder, car.place, car.heading_rad, context);
        // They sit in the engine.
        for entity in [Some(crew.entity), crew.helmsman].into_iter().flatten() {
            if let Some(look) = context.world.get_mut::<Appearance>(entity) {
                *look = Appearance::Hidden;
            }
        }
        crew.edge = Some(high.tip);
        crew.engine = Some(Engine {
            number: sent,
            ladder: None,
        });
        Some(crew)
    }

    /// Moves a crew with a ladder on by a tick, given where whoever they came for is. Returns
    /// the call unless it is over.
    pub(super) fn ladder_goes_on(
        &mut self,
        mut call: Call,
        mut crew: Crew,
        at: Geodetic,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Call> {
        let rules = self.far.rules;
        let Some(mut engine) = crew.engine.take() else {
            self.end_far(call, context);
            return None;
        };
        let car = self.traffic.responder(engine.number);
        let (Some(car), Some(tip)) = (car, crew.edge) else {
            crew.engine = Some(engine);
            call.crew = Some(crew);
            self.end_far_with(call, "They could not get through to you.", context);
            return None;
        };
        let mut is_down = false;
        let Some(ladder) = &mut engine.ladder else {
            crew.place = car.place;
            crew.heading_rad = car.heading_rad;
            let foot = foot_on(&car);
            let long_m = foot.to_ecef().distance(tip.to_ecef());
            let stands = car.is_there || is_near_enough(&car, tip);
            if stands && long_m <= rules.ladder_m + A_LITTLE_M {
                self.traffic.halt_responder(engine.number);
                self.gets_to_work(&crew, &car, context);
                engine.ladder = Some(Raised::new(&car, foot, tip, context.world));
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a fire engine raises its ladder {long_m:.0} m after {:.0} s",
                        call.since_s
                    ),
                );
                let radius_m = self.cordons.rules.radius_m;
                self.close_off(engine.number, (car.place, radius_m), context);
                call.goes_on_to(Stage::LineDown);
            } else if call.for_s > COMES_WITHIN_S || (stands && car.is_there) {
                crew.engine = Some(engine);
                call.crew = Some(crew);
                self.end_far_with(call, "They could not get through to you.", context);
                return None;
            }
            crew.engine = Some(engine);
            call.crew = Some(crew);
            return Some(call);
        };
        let climbs = rules.climbs_ladder_m_s.max(0.1) * dt / ladder.long_m();
        if call.stage == Stage::LineDown {
            if ladder.share < 1.0 {
                let was = ladder.share;
                ladder.share = (ladder.share + dt / rules.ladder_raised_s.max(0.1)).min(1.0);
                ladder.show(context.world);
                let sounds = ladder.sounds(was, winches_sound(context.clock));
                for (kind, at) in sounds.into_iter().flatten() {
                    self.noise.make(kind, at, 0.0);
                }
            } else if !ladder.is_over {
                ladder.up = (ladder.up + climbs).min(1.0);
                crew.place = ladder.rung(ladder.up);
                ladder.is_over = ladder.up >= 1.0;
            } else {
                // Over the roof to whoever does not wait at its edge.
                let left_m = crew.walks(at, CREW_WALKS_M_S, dt);
                if left_m > TAKES_M {
                    crew.place.height_m = at.height_m;
                }
                if left_m <= TAKES_M || call.is_at_window() {
                    self.is_taken_up(&call, at, context);
                    self.noise.make(NoiseKind::EasyNow, mouth(crew.place), 0.0);
                    call.at = at;
                    call.goes_on_to(Stage::LineUp);
                }
            }
        } else if ladder.is_over {
            let left_m = crew.walks(ladder.tip, CREW_WALKS_M_S, dt);
            crew.place.height_m = call.at.height_m;
            self.carry(&mut call, crew.place, dt);
            if left_m < TAKES_M + 0.6 || call.is_at_window() {
                ladder.is_over = false;
            }
        } else {
            let was = ladder.up;
            ladder.up = (ladder.up - climbs).max(0.0);
            crew.place = ladder.rung(ladder.up);
            if TALKS_AT.iter().any(|at| (ladder.up..was).contains(at)) {
                self.noise.make(NoiseKind::EasyNow, mouth(crew.place), 0.0);
            }
            let over = ladder.rung(ladder.up + AHEAD_M / ladder.long_m());
            is_down = ladder.up <= 0.0;
            let feet = if is_down {
                self.beside_engine(&car)
            } else {
                over
            };
            self.carry(&mut call, feet, dt);
        }
        let (foot, is_over) = (ladder.foot, ladder.is_over);
        let on_rungs = ladder.share >= 1.0 && !is_over;
        crew.heading_rad = if on_rungs {
            bearing_rad(foot, tip)
        } else {
            crew.heading_rad
        };
        if let Who::Stranded(someone) = &mut call.who
            && call.stage != Stage::LineDown
        {
            someone.heading_rad = crew.heading_rad;
        }
        let posed = if on_rungs {
            StandIn::OnLadder
        } else {
            StandIn::Person
        };
        if ladder.share >= 1.0 {
            pose(crew.entity, posed, context.world);
            self.show_crew(&crew, context.world);
        }
        crew.engine = Some(engine);
        call.crew = Some(crew);
        if is_down {
            self.is_safe(call, context);
            return None;
        }
        self.show_fetched(&call, context);
        Some(call)
    }

    /// Has the crew get out of its engine: one to climb, and one who stays beside it.
    fn gets_to_work(&self, crew: &Crew, car: &Responder, context: &mut ServerContext<'_>) {
        let look = self.dressed(brigade::CREW_COLOR);
        let by_foot = raised(foot_on(car), FEET_OVER_M);
        let mut beside = gets_out_at(car, 1.6);
        beside.height_m = self
            .ground
            .height_m(beside.latitude_rad, beside.longitude_rad)
            .unwrap_or(car.place.height_m);
        for (entity, place) in [(Some(crew.entity), by_foot), (crew.helmsman, beside)] {
            let Some(entity) = entity else { continue };
            if let Some(shown) = context.world.get_mut::<Transform>(entity) {
                *shown = Self::person_transform(place, car.heading_rad);
            }
            if let Some(shown) = context.world.get_mut::<Appearance>(entity) {
                *shown = look.clone();
            }
        }
    }

    /// The ground beside a fire engine, on the side away from the middle of the road.
    fn beside_engine(&self, car: &Responder) -> Geodetic {
        let (sin, cos) = car.heading_rad.sin_cos();
        let out_m = car.half_m.0 + PUT_DOWN_M;
        let mut at = aside(car.place, cos * out_m, -sin * out_m);
        at.height_m = self
            .ground
            .surface_m(at.latitude_rad, at.longitude_rad, car.place.height_m)
            .unwrap_or(car.place.height_m);
        at
    }

    /// Has a crew with a ladder take it in and drive off. Returns it until it has.
    pub(super) fn ladder_goes_home(
        &mut self,
        mut crew: Crew,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<Crew> {
        let Some(mut engine) = crew.engine.take() else {
            crew.goes_away(context.world);
            return None;
        };
        let car = self.traffic.responder(engine.number);
        if let (Some(car), Some(ladder)) = (&car, &mut engine.ladder) {
            // Whoever is still up on it comes down first.
            let is_up = ladder.up > 0.0;
            if is_up {
                let climbs = self.far.rules.climbs_ladder_m_s.max(0.1) * dt / ladder.long_m();
                ladder.up = (ladder.up - climbs).max(0.0);
                crew.place = ladder.rung(ladder.up);
                crew.heading_rad = bearing_rad(ladder.foot, ladder.tip);
            } else {
                let was = ladder.share;
                ladder.share -= dt / self.far.rules.ladder_raised_s.max(0.1);
                ladder.show(context.world);
                let sounds = ladder.sounds(was, winches_sound(context.clock));
                for (kind, at) in sounds.into_iter().flatten() {
                    self.noise.make(kind, at, 0.0);
                }
                let to = gets_out_at(car, -1.0);
                crew.walks(to, CREW_RUNS_M_S, dt);
                crew.place.height_m = self
                    .ground
                    .height_m(crew.place.latitude_rad, crew.place.longitude_rad)
                    .unwrap_or(car.place.height_m);
            }
            let posed = if is_up {
                StandIn::OnLadder
            } else {
                StandIn::Person
            };
            pose(crew.entity, posed, context.world);
            self.show_crew(&crew, context.world);
            if ladder.share > 0.0 {
                crew.engine = Some(engine);
                return Some(crew);
            }
        }
        if let Some(ladder) = engine.ladder.take() {
            ladder.goes_away(context.world);
        }
        self.open_up(engine.number, context);
        self.traffic.dismiss_responder(engine.number);
        crew.goes_away(context.world);
        None
    }
}

/// Where somebody whose feet are at a place speaks, in Earth-centred metres.
fn mouth(feet: Geodetic) -> DVec3 {
    raised(feet, MOUTH_M).to_ecef()
}

/// Where the foot of the ladder of a fire engine is.
fn foot_on(car: &Responder) -> Geodetic {
    let (sin, cos) = car.heading_rad.sin_cos();
    let foot = aside(car.place, -sin * FOOT_BACK_M, -cos * FOOT_BACK_M);
    raised(foot, TURNTABLE_UP_M)
}

#[cfg(test)]
mod tests {
    use super::*;

    use super::super::super::town::apart;

    #[test]
    fn a_ladder_turns_first_and_then_goes_out_to_its_tip() {
        let foot = Geodetic::from_degrees(34.01, -118.49, 23.0);
        let tip = raised(aside(foot, 15.0, 0.0), 12.0);
        let mut ladder = Raised {
            sections: Vec::new(),
            foot,
            tip,
            heading_rad: 0.0,
            share: 0.0,
            up: 0.0,
            is_over: false,
        };
        let (heading_rad, slope_rad, long_m) = ladder.points();
        assert!(heading_rad.abs() < 1e-9 && slope_rad.abs() < 1e-9);
        assert!((long_m - SECTION_M).abs() < 1e-9);
        ladder.share = TURNS_FOR;
        let (heading_rad, _, long_m) = ladder.points();
        assert!((heading_rad.to_degrees() - 90.0).abs() < 0.1);
        assert!((long_m - SECTION_M).abs() < 1e-9);
        ladder.share = 1.0;
        let (_, slope_rad, long_m) = ladder.points();
        assert!((long_m - ladder.long_m()).abs() < 1e-6);
        assert!((slope_rad.tan() - 0.8).abs() < 0.01, "{slope_rad}");
        assert!(apart(ladder.rung(1.0), tip).0 < 1e-3);
    }

    #[test]
    fn a_ladder_turns_slides_and_locks_by_ear() {
        let foot = Geodetic::from_degrees(34.01, -118.49, 23.0);
        let mut ladder = Raised {
            sections: Vec::new(),
            foot,
            tip: raised(aside(foot, 15.0, 0.0), 12.0),
            heading_rad: 0.0,
            share: 0.0,
            up: 0.0,
            is_over: false,
        };
        let mut heard = |was: f64, now: f64, is_due: bool| {
            ladder.share = now;
            let sounds = ladder.sounds(was, is_due).into_iter().flatten();
            sounds.map(|(kind, _)| kind).collect::<Vec<_>>()
        };
        assert_eq!(heard(0.1, 0.11, true), [NoiseKind::LadderTurns]);
        assert!(heard(0.1, 0.11, false).is_empty());
        // It is heard at once that the sections begin to run.
        assert_eq!(heard(0.449, 0.451, false), [NoiseKind::LadderSlides]);
        assert_eq!(heard(0.99, 1.0, true), [NoiseKind::LadderLocks]);
        // And the other way round as it is taken in.
        assert_eq!(heard(1.0, 0.99, true).len(), 2);
        assert_eq!(heard(0.2, 0.19, true), [NoiseKind::LadderTurns]);
        assert_eq!(heard(0.01, -0.01, false), [NoiseKind::LadderLocks]);
    }
}
