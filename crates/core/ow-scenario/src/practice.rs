//! Places to try things out in, where nothing that happens to a player counts.
//!
//! ```text
//! scenario try-it-out
//! title The practice field
//! start 34.01 -118.49 45
//! practice 300
//! lend first-aid-kit 2
//! place car 34.0101 -118.49 45
//! step tasks 2 | Try what you like. Nothing here counts.
//! task drive 200 | Drive the car about.
//! task jump 3 | Press Space to jump.
//! ```
//!
//! Whoever is in one has only what they are lent, cannot be hurt, and gets back what they had
//! when they leave. Its steps may have tasks, which are done in any order.

use crate::Scenario;
use crate::parse::{at_end, positive};

/// The most kinds of thing a place to practise in lends.
const MAX_LENDS: usize = 32;
/// The farthest such a place reaches, in metres.
const MAX_REACH_M: f64 = 20_000.0;

/// What makes a scenario a place to practise in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Practice {
    /// How far from its start a player may go, in metres.
    pub reach_m: f64,
    /// What they are lent: each item's identifier and how many.
    pub lends: Vec<(String, u32)>,
}

impl Practice {
    /// Reads the rest of a `practice` line.
    pub(crate) fn read(rest: &str) -> Result<Self, String> {
        let mut words = rest.split_whitespace();
        let reach_m = positive(words.next(), "how far it reaches in metres")?;
        at_end(&mut words)?;
        if reach_m > MAX_REACH_M {
            return Err(format!("it reaches no farther than {MAX_REACH_M} m"));
        }
        Ok(Self {
            reach_m,
            lends: Vec::new(),
        })
    }

    /// Reads the rest of a `lend` line.
    pub(crate) fn read_lend(&mut self, rest: &str) -> Result<(), String> {
        let mut words = rest.split_whitespace();
        let item = words.next().ok_or("the item is missing")?;
        let count = match words.next() {
            None => 1,
            Some(word) => (word.parse::<u32>().ok())
                .filter(|count| (1..=99).contains(count))
                .ok_or_else(|| format!("{word:?} is not a number from 1 to 99"))?,
        };
        at_end(&mut words)?;
        if self.lends.len() >= MAX_LENDS {
            return Err(format!("no more than {MAX_LENDS} things can be lent"));
        }
        self.lends.push((item.to_owned(), count));
        Ok(())
    }

    /// The lines of it.
    pub(crate) fn text(&self) -> String {
        let lends = self.lends.iter();
        let lends = lends.map(|(item, count)| format!("lend {item} {count}\n"));
        format!("practice {}\n{}", self.reach_m, lends.collect::<String>())
    }
}

impl Scenario {
    /// What is wrong with a scenario that is a place to practise in, if anything.
    pub(crate) fn practice_problem(&self) -> Option<String> {
        self.practice.as_ref()?;
        if self.start.is_none() {
            return Some("a place to practise in needs a `start` line".to_owned());
        }
        if self.is_mission() || self.timing.is_timed() {
            return Some("a place to practise in is no mission and has no clock".to_owned());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Activity, Observation, Runner, ScenarioEvent};

    const FIELD: &str = "scenario field\ntitle The field\nstart 34 -118 45\npractice 300\n\
                         lend water 2\nlend bat\nplace car 34.001 -118 0\n\
                         step tasks 2 | Try what you like.\ntask drive 20 | Drive about.\n\
                         task jump 1 | Jump.\ntask try bat | Swing the bat.\n\
                         task ride jet 90 | Fly the jet.\n";

    #[test]
    fn a_place_to_practise_in_reads_and_its_tasks_come_in_any_order() {
        let field = Scenario::parse(FIELD).unwrap();
        let practice = field.practice.clone().unwrap();
        assert_eq!(practice.reach_m, 300.0);
        assert_eq!(
            practice.lends,
            [("water".to_owned(), 2), ("bat".to_owned(), 1)]
        );
        assert_eq!(Scenario::parse(&field.to_text()).unwrap(), field);
        let mut runner = Runner::new(field.clone());
        let jump = Observation {
            activity: Activity::OnFoot,
            jumped: true,
            ..Observation::default()
        };
        assert!(runner.observe(&jump).is_empty());
        let done = |runner: &Runner| runner.tasks().iter().filter(|(_, done)| *done).count();
        assert_eq!(done(&runner), 1);
        let drive = Observation {
            activity: Activity::Driving,
            moved_m: 25.0,
            ..Observation::default()
        };
        assert!(
            runner
                .observe(&drive)
                .contains(&ScenarioEvent::Finished(None))
        );
        // The bat is swung, and the jet flown; a car is no jet.
        let mut runner = Runner::new(field);
        runner.tried("bat");
        runner.observe(&Observation::default());
        assert_eq!(done(&runner), 1);
        let fly = Observation {
            activity: Activity::Driving,
            moved_m: 95.0,
            vehicle: Some(crate::PropKind::Car),
            ..Observation::default()
        };
        runner.observe(&Observation {
            vehicle: Some(crate::PropKind::Jet),
            ..fly
        });
        assert!(runner.is_finished());
    }

    #[test]
    fn one_that_makes_no_sense_does_not_read() {
        let but = |from: &str, to: &str| Scenario::parse(&FIELD.replace(from, to)).is_err();
        assert!(but("practice 300\n", ""), "lent with no practice");
        assert!(but("practice 300", "practice -1"));
        assert!(but("practice 300", "practice 90000"));
        assert!(but("water 2", "water 0"));
        assert!(but("start 34 -118 45\n", ""));
        assert!(but("practice 300", "practice 300\nlimit 60"));
        // Nobody can bring one along to be safe in.
        assert!(Scenario::from_player(FIELD).is_err());
    }
}
