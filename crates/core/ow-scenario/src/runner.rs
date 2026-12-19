//! Following a player through a scenario.

use crate::{Goal, Scenario};

/// The mean radius of the Earth in metres, for distances between two places.
const EARTH_RADIUS_M: f64 = 6_371_008.8;

/// What the player is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Activity {
    /// On foot, on the ground or in the air.
    #[default]
    OnFoot,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScenarioEvent {
    /// The step with this index, counted from 0, is done.
    StepDone(usize),
    /// Every step is done.
    Finished,
}

/// A scenario in progress.
#[derive(Debug, Clone, PartialEq)]
pub struct Runner {
    scenario: Scenario,
    step: usize,
    progress: f64,
    was: Activity,
}

fn distance_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (lat_a, lat_b) = (a.0.to_radians(), b.0.to_radians());
    let d_lat = lat_b - lat_a;
    let d_lon = (b.1 - a.1).to_radians();
    let h = (d_lat / 2.0).sin().powi(2) + lat_a.cos() * lat_b.cos() * (d_lon / 2.0).sin().powi(2);
    2.0 * EARTH_RADIUS_M * h.sqrt().min(1.0).asin()
}

impl Runner {
    /// Starts a scenario at its first step.
    pub fn new(scenario: Scenario) -> Self {
        Self {
            scenario,
            step: 0,
            progress: 0.0,
            was: Activity::OnFoot,
        }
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
        let Some(step) = self.scenario.steps.get(self.step) else {
            return events;
        };
        let dt = seen.dt_seconds.max(0.0);
        let moved = seen.moved_m.max(0.0);
        let done = match step.goal {
            Goal::Travel(m) => {
                if seen.activity == Activity::OnFoot {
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
            } => {
                distance_m(
                    (seen.latitude_deg, seen.longitude_deg),
                    (latitude_deg, longitude_deg),
                ) <= within_m
            }
        };
        if done {
            events.push(ScenarioEvent::StepDone(self.step));
            self.step += 1;
            self.progress = 0.0;
            if self.step >= self.scenario.steps.len() {
                events.push(ScenarioEvent::Finished);
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
            [ScenarioEvent::StepDone(9), ScenarioEvent::Finished]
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
            [ScenarioEvent::StepDone(0), ScenarioEvent::Finished]
        );
    }

    #[test]
    fn free_play_never_finishes() {
        let mut runner = Runner::new(Scenario::parse("scenario free-play").unwrap());
        assert!(runner.observe(&tick()).is_empty());
        assert!(!runner.is_finished());
        assert_eq!(runner.current_step(), None);
        assert_eq!(runner.progress(), 0.0);
    }
}
