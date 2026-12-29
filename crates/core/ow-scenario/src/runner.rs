//! Following a player through a scenario.

use crate::timing::minutes;
use crate::{Goal, Outcome, Scenario};

/// The mean radius of the Earth in metres, for distances between two places.
const EARTH_RADIUS_M: f64 = 6_371_008.8;

/// How long the result of a timed scenario is shown before it can be tried
/// again, in seconds.
const RESULT_FOR_S: f64 = 10.0;

/// How long a player is told why an attempt failed, in seconds.
const FAILURE_FOR_S: f64 = 6.0;

/// Distances from here up are told in kilometres, in metres.
const KILOMETRES_FROM_M: f64 = 1_000.0;

/// The eight compass directions, clockwise from north.
const COMPASS: [&str; 8] = [
    "north",
    "north-east",
    "east",
    "south-east",
    "south",
    "south-west",
    "west",
    "north-west",
];

/// What the player is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Activity {
    /// On foot, on the ground or in a jump.
    #[default]
    OnFoot,
    /// Off the ground without a vehicle: falling from high up, gliding,
    /// under a parachute, on a jetpack or on a rope.
    Airborne,
    /// Afloat.
    Swimming,
    /// At the controls of a vehicle.
    Driving,
}

/// What the player did during one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Observation {
    /// The length of the tick in seconds.
    pub dt_seconds: f64,
    /// What the player is doing.
    pub activity: Activity,
    /// How far the player moved over the ground, in metres.
    pub moved_m: f64,
    /// How fast the player is moving, in metres per second.
    pub speed_m_s: f64,
    /// True while sprinting.
    pub sprinting: bool,
    /// True on the tick a jump begins.
    pub jumped: bool,
    /// How far the camera turned, in radians.
    pub looked_rad: f64,
    /// Where the player is: latitude in degrees.
    pub latitude_deg: f64,
    /// Where the player is: longitude in degrees.
    pub longitude_deg: f64,
    /// True when the scenario's script says the step in progress is
    /// done. Only a `script` step reads it.
    pub script_done: bool,
}

/// Something the runner has to tell.
#[derive(Debug, Clone, PartialEq)]
pub enum ScenarioEvent {
    /// The step with this index, counted from 0, is done.
    StepDone(usize),
    /// Every step is done. A timed scenario says how it went.
    Finished(Option<Outcome>),
    /// The attempt failed, for the reason given, and the scenario is back
    /// at its first step.
    Failed(String),
    /// A finished timed scenario is back at its first step, to be tried
    /// again.
    Again,
}

/// A scenario in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct Runner {
    scenario: Scenario,
    step: usize,
    progress: f64,
    was: Activity,
    /// How long this attempt has taken, in seconds, once its first step is
    /// done.
    clock_s: f64,
    /// How the last attempt went, while it is shown.
    outcome: Option<Outcome>,
    /// How long the last thing that ended an attempt has been shown, in
    /// seconds.
    ended_for_s: f64,
    /// Why the last attempt failed, while the player is told.
    failure: Option<String>,
    /// Whether the player still stands at the start line, where they finished the last
    /// attempt: the next begins when they come back to it.
    lingers: bool,
}

/// The distance over the ground between two places, each a latitude and a
/// longitude in degrees, in metres.
pub fn distance_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat_a, lat_b) = (a.0.to_radians(), b.0.to_radians());
    let d_lat = lat_b - lat_a;
    let d_lon = (b.1 - a.1).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat_a.cos() * lat_b.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

/// Which way one place lies from another, in compass words. Both are a
/// latitude and a longitude in degrees.
fn direction(from: (f64, f64), to: (f64, f64)) -> &'static str {
    let north = to.0 - from.0;
    let east = (to.1 - from.1) * from.0.to_radians().cos();
    let turns = east.atan2(north) / std::f64::consts::TAU;
    let index = (turns * COMPASS.len() as f64).round() as i64;
    COMPASS[index.rem_euclid(COMPASS.len() as i64) as usize]
}

/// A distance in words, coarse enough to read at a glance.
fn far(metres: f64) -> String {
    if metres >= KILOMETRES_FROM_M {
        format!("{:.1} km", metres / 1_000.0)
    } else if metres >= 100.0 {
        format!("{:.0} m", (metres / 10.0).round() * 10.0)
    } else {
        format!("{metres:.0} m")
    }
}

impl Runner {
    /// Starts a scenario at its first step.
    pub fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            step: 0,
            progress: 0.0,
            was: Activity::OnFoot,
            clock_s: 0.0,
            outcome: None,
            ended_for_s: 0.0,
            failure: None,
            lingers: false,
        }
    }

    /// Puts the scenario at a step, counted from 0, so much of it done and
    /// so many seconds into the attempt. A step past the last finishes it.
    pub fn resume(&mut self, step: Option<usize>, progress: f64, clock_s: f64) {
        self.step = step.unwrap_or(self.scenario.steps.len());
        self.progress = progress;
        self.clock_s = clock_s;
        self.failure = None;
        self.lingers = false;
        self.ended_for_s = 0.0;
        self.outcome = if self.is_finished() {
            self.finish()
        } else {
            None
        };
    }

    /// How far into the step in progress the player is, in the unit of its
    /// goal: metres, seconds, radians or times.
    pub fn step_progress(&self) -> f64 {
        self.progress
    }

    /// How long this attempt has taken, in seconds. Zero before the first
    /// step is done, and always in a scenario that is not timed.
    pub fn clock_s(&self) -> f64 {
        self.clock_s
    }

    /// How the last attempt at a timed scenario went, while it is shown.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Where the step in progress asks the player to go: a latitude and a
    /// longitude in degrees, and how near counts, in metres.
    pub fn target(&self) -> Option<(f64, f64, f64)> {
        match self.scenario.steps.get(self.step)?.goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                ..
            } => Some((latitude_deg, longitude_deg, within_m)),
            _ => None,
        }
    }

    /// Whether a latitude and longitude in degrees are where the step in progress asks the
    /// player to go.
    fn is_at_target(&self, here: (f64, f64)) -> bool {
        self.target()
            .is_some_and(|(latitude_deg, longitude_deg, within_m)| {
                distance_m(here, (latitude_deg, longitude_deg)) <= within_m
            })
    }

    /// Ends the attempt as a failure: the scenario is back at its first
    /// step, and the player is told why for a while. Nothing happens to a
    /// scenario that is finished or has no steps.
    pub fn fail(&mut self, reason: &str) -> Option<ScenarioEvent> {
        self.current_step()?;
        self.rewind();
        self.failure = Some(reason.to_owned());
        Some(ScenarioEvent::Failed(reason.to_owned()))
    }

    fn rewind(&mut self) {
        self.step = 0;
        self.progress = 0.0;
        self.clock_s = 0.0;
        self.outcome = None;
        self.failure = None;
        self.lingers = false;
        self.ended_for_s = 0.0;
    }

    /// How the attempt that has just been finished went, if it was timed.
    fn finish(&self) -> Option<Outcome> {
        let timing = self.scenario.timing;
        timing.is_timed().then(|| Outcome {
            seconds: self.clock_s,
            medal: timing.earned(self.clock_s),
        })
    }

    /// What to tell a player who stands at a latitude and longitude in
    /// degrees: the step's text, how far off and which way its place is,
    /// and the clock.
    pub fn told(&self, latitude_deg: f64, longitude_deg: f64) -> String {
        let here = (latitude_deg, longitude_deg);
        if let Some(outcome) = self.outcome {
            let medal = outcome
                .medal
                .map_or("Finished".to_owned(), |medal| match medal.word() {
                    "gold" => "Gold".to_owned(),
                    "silver" => "Silver".to_owned(),
                    _ => "Bronze".to_owned(),
                });
            return format!("{medal}! {:.1} seconds.", outcome.seconds);
        }
        let Some(step) = self.scenario.steps.get(self.step) else {
            return String::new();
        };
        let mut told = String::new();
        if let Some(reason) = &self.failure {
            told.push_str(reason);
            told.push(' ');
        }
        if self.lingers && self.is_at_target(here) {
            told.push_str("Step away from the start line to go again.");
            return told;
        }
        told.push_str(&step.text);
        if let Some((latitude_deg, longitude_deg, _)) = self.target() {
            let there = (latitude_deg, longitude_deg);
            told.push_str(&format!(
                " ({} {})",
                far(distance_m(here, there)),
                direction(here, there)
            ));
        }
        if self.scenario.timing.is_timed() && self.step > 0 {
            let of = self
                .scenario
                .timing
                .limit_s
                .map_or(String::new(), |limit| format!(" of {}", minutes(limit)));
            told.push_str(&format!("  {}{of}", minutes(self.clock_s)));
        }
        told
    }

    /// The scenario being run.
    pub fn scenario(&self) -> &Scenario {
        &self.scenario
    }

    /// The index of the step in progress, or `None` when all are done (or
    /// there were none, as in free play).
    pub fn current_step(&self) -> Option<usize> {
        (self.step < self.scenario.steps.len()).then_some(self.step)
    }

    /// The text of the step in progress.
    pub fn text(&self) -> Option<&str> {
        self.scenario
            .steps
            .get(self.step)
            .map(|step| step.text.as_str())
    }

    /// The script function that decides the step in progress, when it
    /// is a `script` step.
    pub fn script_function(&self) -> Option<&str> {
        self.scenario
            .steps
            .get(self.step)
            .filter(|step| step.goal == Goal::Script)
            .map(|step| step.function.as_str())
    }

    /// True when the scenario had steps and all are done.
    pub fn is_finished(&self) -> bool {
        !self.scenario.steps.is_empty() && self.step >= self.scenario.steps.len()
    }

    /// How much of the step in progress is done, 0 to 1.
    pub fn progress(&self) -> f64 {
        let Some(step) = self.scenario.steps.get(self.step) else {
            return if self.is_finished() { 1.0 } else { 0.0 };
        };
        let needed = match step.goal {
            Goal::Travel(m) | Goal::Swim(m) | Goal::Drive(m) => m,
            Goal::Sprint(s) | Goal::Wait(s) => s,
            Goal::Jump(n) => n,
            Goal::Look(rad) => rad,
            Goal::Speed(m_s) => m_s,
            Goal::Enter | Goal::Exit | Goal::Reach { .. } | Goal::Script => 1.0,
        };
        (self.progress / needed.max(f64::EPSILON)).clamp(0.0, 1.0)
    }

    /// Takes in one tick of what the player did.
    pub fn observe(&mut self, seen: &Observation) -> Vec<ScenarioEvent> {
        let mut events = Vec::new();
        let was = self.was;
        self.was = seen.activity;
        let dt = seen.dt_seconds.max(0.0);
        self.ended_for_s += dt;
        if self.failure.is_some() && self.ended_for_s >= FAILURE_FOR_S {
            self.failure = None;
        }
        if self.outcome.is_some() && self.ended_for_s >= RESULT_FOR_S {
            self.rewind();
            let here = (seen.latitude_deg, seen.longitude_deg);
            self.lingers = self.is_at_target(here);
            events.push(ScenarioEvent::Again);
            return events;
        }
        let timing = self.scenario.timing;
        if timing.is_timed() && self.step > 0 && self.current_step().is_some() {
            self.clock_s += dt;
            if timing.limit_s.is_some_and(|limit| self.clock_s > limit) {
                events.extend(self.fail("Out of time. Try again."));
                return events;
            }
        }
        let Some(step) = self.scenario.steps.get(self.step) else {
            return events;
        };
        let moved = seen.moved_m.max(0.0);
        let done = match step.goal {
            Goal::Travel(m) => {
                if matches!(seen.activity, Activity::OnFoot | Activity::Airborne) {
                    self.progress += moved;
                }
                self.progress >= m
            }
            Goal::Swim(m) => {
                if seen.activity == Activity::Swimming {
                    self.progress += moved;
                }
                self.progress >= m
            }
            Goal::Drive(m) => {
                if seen.activity == Activity::Driving {
                    self.progress += moved;
                }
                self.progress >= m
            }
            Goal::Sprint(s) => {
                if seen.sprinting {
                    self.progress += dt;
                }
                self.progress >= s
            }
            Goal::Wait(s) => {
                self.progress += dt;
                self.progress >= s
            }
            Goal::Jump(n) => {
                if seen.jumped {
                    self.progress += 1.0;
                }
                self.progress >= n
            }
            Goal::Look(rad) => {
                self.progress += seen.looked_rad.abs();
                self.progress >= rad
            }
            Goal::Speed(m_s) => {
                if seen.activity == Activity::Driving {
                    self.progress = self.progress.max(seen.speed_m_s);
                }
                self.progress >= m_s
            }
            Goal::Script => seen.script_done,
            Goal::Enter => seen.activity == Activity::Driving,
            Goal::Exit => was == Activity::Driving && seen.activity != Activity::Driving,
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                on_foot,
            } => {
                let is_there = distance_m(
                    (seen.latitude_deg, seen.longitude_deg),
                    (latitude_deg, longitude_deg),
                ) <= within_m;
                self.lingers &= is_there;
                (!on_foot || seen.activity == Activity::OnFoot) && is_there && !self.lingers
            }
        };
        if done {
            events.push(ScenarioEvent::StepDone(self.step));
            self.step += 1;
            self.progress = 0.0;
            if self.step >= self.scenario.steps.len() {
                self.outcome = self.finish();
                self.ended_for_s = 0.0;
                self.failure = None;
                events.push(ScenarioEvent::Finished(self.outcome));
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Medal;

    fn tick() -> Observation {
        Observation {
            dt_seconds: 0.5,
            ..Observation::default()
        }
    }

    #[test]
    fn steps_complete_in_order_and_only_for_the_right_activity() {
        let text = "scenario t\nstep travel 3 | Walk.\nstep enter | Get in.\n\
                    step drive 10 | Drive.\nstep speed 36 | Faster.\nstep exit | Get out.\n\
                    step swim 2 | Swim.\nstep jump 2 | Jump.\nstep sprint 1 | Sprint.\n\
                    step look 90 | Look.\nstep wait 1 | Wait.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        assert_eq!(runner.text(), Some("Walk."));
        let walk = Observation {
            moved_m: 2.0,
            ..tick()
        };
        // Driving does not count as walking.
        let drive = Observation {
            activity: Activity::Driving,
            moved_m: 6.0,
            speed_m_s: 5.0,
            ..tick()
        };
        assert!(
            runner
                .observe(&Observation {
                    activity: Activity::Swimming,
                    ..walk
                })
                .is_empty()
        );
        assert!(runner.observe(&walk).is_empty());
        assert!((runner.progress() - 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(runner.observe(&walk), [ScenarioEvent::StepDone(0)]);
        assert_eq!(runner.observe(&walk), []);
        assert_eq!(runner.observe(&drive), [ScenarioEvent::StepDone(1)]);
        assert_eq!(runner.observe(&drive), []);
        assert_eq!(runner.observe(&drive), [ScenarioEvent::StepDone(2)]);
        assert_eq!(runner.observe(&drive), []);
        let fast = Observation {
            speed_m_s: 11.0,
            ..drive
        };
        assert_eq!(runner.observe(&fast), [ScenarioEvent::StepDone(3)]);
        assert_eq!(runner.observe(&drive), []);
        assert_eq!(runner.observe(&walk), [ScenarioEvent::StepDone(4)]);
        let swim = Observation {
            activity: Activity::Swimming,
            moved_m: 2.5,
            ..tick()
        };
        assert_eq!(runner.observe(&swim), [ScenarioEvent::StepDone(5)]);
        let jump = Observation {
            jumped: true,
            ..tick()
        };
        assert_eq!(runner.observe(&jump), []);
        assert_eq!(runner.observe(&jump), [ScenarioEvent::StepDone(6)]);
        let sprint = Observation {
            sprinting: true,
            ..tick()
        };
        assert_eq!(runner.observe(&sprint), []);
        assert_eq!(runner.observe(&sprint), [ScenarioEvent::StepDone(7)]);
        let look = Observation {
            looked_rad: -1.0,
            ..tick()
        };
        assert_eq!(runner.observe(&look), []);
        assert_eq!(runner.observe(&look), [ScenarioEvent::StepDone(8)]);
        assert_eq!(runner.observe(&tick()), []);
        assert_eq!(
            runner.observe(&tick()),
            [ScenarioEvent::StepDone(9), ScenarioEvent::Finished(None)]
        );
        assert!(runner.is_finished());
        assert_eq!(runner.text(), None);
        assert_eq!(runner.observe(&tick()), []);
    }

    #[test]
    fn reaching_a_place_uses_distance_over_the_ground() {
        let text = "scenario t\nstep reach 34.0100 -118.4960 30 | Go there.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        let far = Observation {
            latitude_deg: 34.0110,
            longitude_deg: -118.4960,
            ..tick()
        };
        // 0.001 degrees of latitude is about 111 m.
        assert!(runner.observe(&far).is_empty());
        let near = Observation {
            latitude_deg: 34.0102,
            ..far
        };
        assert_eq!(
            runner.observe(&near),
            [ScenarioEvent::StepDone(0), ScenarioEvent::Finished(None)]
        );
    }

    const DASH: &str = "scenario dash\nlimit 10\nmedal gold 3\nmedal bronze 8\n\
                        step reach 34.0100 -118.4960 30 | Go to the line.\n\
                        step wait 2 | Hold on.\nstep reach 34.0110 -118.4960 30 | Go north.\n";

    fn at(latitude_deg: f64) -> Observation {
        Observation {
            latitude_deg,
            longitude_deg: -118.4960,
            ..tick()
        }
    }

    #[test]
    fn a_challenge_is_timed_from_its_first_step_to_its_last_and_can_be_tried_again() {
        let mut runner = Runner::new(Scenario::parse(DASH).unwrap());
        for _ in 0..50 {
            assert!(runner.observe(&at(34.0)).is_empty());
        }
        assert_eq!(runner.clock_s(), 0.0);
        assert_eq!(
            runner.told(34.0, -118.4960),
            "Go to the line. (1.1 km north)"
        );
        assert_eq!(runner.observe(&at(34.01)), [ScenarioEvent::StepDone(0)]);
        for _ in 0..4 {
            runner.observe(&at(34.01));
        }
        assert_eq!(
            runner.told(34.01, -118.4960),
            "Go north. (110 m north)  0:02 of 0:10"
        );
        let events = runner.observe(&at(34.011));
        let ScenarioEvent::Finished(Some(outcome)) = &events[1] else {
            panic!("{events:?}");
        };
        assert_eq!((outcome.seconds, outcome.medal), (2.5, Some(Medal::Gold)));
        assert_eq!(runner.told(34.011, -118.4960), "Gold! 2.5 seconds.");
        assert!(runner.is_finished());
        let again = (0..20).flat_map(|_| runner.observe(&at(34.011))).count();
        assert_eq!((again, runner.current_step()), (1, Some(0)));
        // The second attempt has a clock of its own.
        runner.observe(&at(34.01));
        for _ in 0..8 {
            runner.observe(&at(34.01));
        }
        runner.observe(&at(34.011));
        let outcome = runner.outcome().unwrap();
        assert_eq!((outcome.seconds, outcome.medal), (4.5, Some(Medal::Bronze)));
    }

    #[test]
    fn an_attempt_that_takes_too_long_or_is_failed_begins_again() {
        let mut runner = Runner::new(Scenario::parse(DASH).unwrap());
        runner.observe(&at(34.01));
        let events: Vec<_> = (0..21).flat_map(|_| runner.observe(&at(34.01))).collect();
        assert_eq!(events[0], ScenarioEvent::StepDone(1));
        assert!(matches!(&events[1], ScenarioEvent::Failed(why) if why.starts_with("Out of")));
        assert_eq!((runner.current_step(), runner.clock_s()), (Some(0), 0.0));
        assert!(
            runner
                .told(34.01, -118.4960)
                .starts_with("Out of time. Try again. Go")
        );
        runner.observe(&at(34.01));
        assert!(runner.fail("You sank.").is_some());
        assert_eq!(runner.current_step(), Some(0));
        let mut free = Runner::new(Scenario::parse("scenario free-play").unwrap());
        assert_eq!(free.fail("No."), None);
    }

    #[test]
    fn a_place_to_stand_at_is_not_reached_from_the_air() {
        let text = "scenario land\ntitle Land\nstep stand 34 -118 10 | Land.\n";
        let scenario = Scenario::parse(text).unwrap();
        assert_eq!(Scenario::parse(&scenario.to_text()).unwrap(), scenario);
        let mut runner = Runner::new(scenario);
        let over = Observation {
            activity: Activity::Airborne,
            latitude_deg: 34.0,
            longitude_deg: -118.0,
            ..Observation::default()
        };
        assert!(runner.observe(&over).is_empty());
        let down = Observation {
            activity: Activity::OnFoot,
            ..over
        };
        assert_eq!(runner.observe(&down)[0], ScenarioEvent::StepDone(0));
    }

    #[test]
    fn a_scenario_can_be_taken_up_where_it_was() {
        let mut runner = Runner::new(Scenario::parse(DASH).unwrap());
        runner.resume(Some(1), 1.5, 4.0);
        assert_eq!((runner.step_progress(), runner.clock_s()), (1.5, 4.0));
        assert_eq!(runner.observe(&tick()), [ScenarioEvent::StepDone(1)]);
        runner.resume(None, 0.0, 7.0);
        assert!(runner.is_finished());
        assert_eq!(runner.outcome().unwrap().medal, Some(Medal::Bronze));
    }

    #[test]
    fn directions_go_round_the_compass() {
        let from = (34.0, -118.0);
        assert_eq!(direction(from, (34.1, -118.0)), "north");
        assert_eq!(direction(from, (34.0, -117.9)), "east");
        assert_eq!(direction(from, (33.9, -118.0)), "south");
        assert_eq!(direction(from, (34.1, -118.12)), "north-west");
    }

    #[test]
    fn free_play_never_finishes() {
        let mut runner = Runner::new(Scenario::parse("scenario free-play").unwrap());
        assert!(runner.observe(&tick()).is_empty());
        assert!(!runner.is_finished());
        assert_eq!(runner.current_step(), None);
        assert_eq!(runner.progress(), 0.0);
    }

    #[test]
    fn whoever_finishes_at_the_start_line_goes_again_when_they_come_back_to_it() {
        let text = "scenario t\nmedal gold 5\nstep reach 34.0 -118.5 5 | To the line.\n\
                    step reach 34.001 -118.5 5 | Out.\nstep reach 34.0 -118.5 5 | Home.\n";
        let mut runner = Runner::new(Scenario::parse(text).unwrap());
        let at = |latitude_deg| Observation {
            latitude_deg,
            longitude_deg: -118.5,
            ..tick()
        };
        // Whoever starts there need not leave first.
        for latitude_deg in [34.0, 34.001, 34.0] {
            runner.observe(&at(latitude_deg));
        }
        assert!(runner.is_finished());
        for _ in 0..100 {
            runner.observe(&at(34.0));
        }
        assert_eq!((runner.current_step(), runner.clock_s()), (Some(0), 0.0));
        assert!(runner.told(34.0, -118.5).starts_with("Step away"));
        runner.observe(&at(34.0002));
        assert!(runner.told(34.0002, -118.5).starts_with("To the line."));
        runner.observe(&at(34.0));
        assert_eq!(runner.current_step(), Some(1));
    }
}
