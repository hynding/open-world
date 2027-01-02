//! Where drivers go, and the quickest way there.
//!
//! The streets are a net of lanes, each numbered from 0, with the lanes that a driver may take
//! from the end of each. For a place to go to, the time left from the start of every lane is
//! worked out at once. A driver who knows where they go then needs only look at the lanes before
//! them at each junction and take the one from which it is the least. Nobody keeps a route, so
//! where a street is shut or full, everybody who comes to a junction before it knows another way.

use ow_rules::rule_struct;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

rule_struct! {
    /// Where drivers go.
    pub struct Journeys under "journeys" {
        /// The share of drivers who go from somewhere to somewhere, 0 to 1. The others turn as it
        /// comes at each junction.
        share: 1.0,
        /// The share of journeys that end in the streets near by, 0 to 1; the others lead on
        /// through the town.
        local_share: 0.25,
        /// How long it is until drivers know of a jam that has come or gone, in seconds: about
        /// so often the quickest ways are worked out again.
        hears_within_s: 20.0,
        /// How much drivers mind a line of cars before them, as a multiple of the time that it
        /// takes; 0 has them drive into every jam.
        minds_jams: 1.0,
        /// How far drivers are off when they guess how long a way takes, in seconds: of two ways
        /// that are about as quick some take the one and some the other.
        guesses_within_s: 8.0,
        /// How much longer it is for a driver to turn round in the street than to go on, in
        /// seconds.
        turning_round_s: 40.0,
    }
}

/// The time left from a lane from which no way leads to the place, in milliseconds.
pub const NO_WAY: u32 = u32::MAX;

/// A lane that may be taken from another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The number of the lane it leads to.
    pub to: u32,
    /// How long the turn into it takes more than driving on, in milliseconds.
    pub takes_ms: u32,
}

/// Lanes and which lead on to which.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RoadNet {
    /// The lanes that lead to each, one after the other, with where those of each begin.
    from: Vec<Step>,
    from_at: Vec<usize>,
    /// The lanes each leads to, in the same way.
    onward: Vec<Step>,
    onward_at: Vec<usize>,
}

impl RoadNet {
    /// The net of lanes of which each leads on to those in the list with its number. A step to a
    /// lane that is not there is left out.
    pub fn of(onward: &[Vec<Step>]) -> Self {
        let mut into: Vec<Vec<Step>> = vec![Vec::new(); onward.len()];
        for (number, steps) in onward.iter().enumerate() {
            for step in steps {
                if let Some(list) = into.get_mut(step.to as usize) {
                    list.push(Step {
                        to: number as u32,
                        takes_ms: step.takes_ms,
                    });
                }
            }
        }
        let laid = |lists: &[Vec<Step>]| {
            let mut at = vec![0];
            let mut all = Vec::new();
            for list in lists {
                all.extend_from_slice(list);
                at.push(all.len());
            }
            (all, at)
        };
        let (from, from_at) = laid(&into);
        let (onward, onward_at) = laid(onward);
        Self {
            from,
            from_at,
            onward,
            onward_at,
        }
    }

    /// How many lanes there are.
    pub fn len(&self) -> usize {
        self.onward_at.len().saturating_sub(1)
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn part<'a>(all: &'a [Step], at: &[usize], lane: u32) -> &'a [Step] {
        let lane = lane as usize;
        let ends = at.get(lane).zip(at.get(lane + 1));
        ends.and_then(|(from, to)| all.get(*from..*to))
            .unwrap_or_default()
    }

    /// The lanes that a lane leads on to.
    pub fn onward(&self, lane: u32) -> &[Step] {
        Self::part(&self.onward, &self.onward_at, lane)
    }

    /// How long it is from the start of each lane to the end of the lane `goal`, in
    /// milliseconds, where each lane takes as long as `takes_ms` says and one that takes
    /// [`NO_WAY`] is shut. Ways that take longer than `most_ms` are not looked for.
    pub fn times_to(&self, goal: u32, takes_ms: &[u32], most_ms: u32) -> Vec<u32> {
        let mut left = vec![NO_WAY; self.len()];
        let takes = |lane: u32| takes_ms.get(lane as usize).copied().unwrap_or(NO_WAY);
        let Some(at_goal) = left.get_mut(goal as usize) else {
            return left;
        };
        if takes(goal) == NO_WAY {
            return left;
        }
        *at_goal = takes(goal);
        let mut open = BinaryHeap::from([Reverse((takes(goal), goal))]);
        while let Some(Reverse((left_ms, lane))) = open.pop() {
            if left.get(lane as usize).is_none_or(|best| *best < left_ms) {
                continue;
            }
            for step in Self::part(&self.from, &self.from_at, lane) {
                let own_ms = takes(step.to);
                if own_ms == NO_WAY {
                    continue;
                }
                let from_ms = left_ms
                    .saturating_add(step.takes_ms)
                    .saturating_add(own_ms)
                    .min(NO_WAY - 1);
                if from_ms <= most_ms
                    && let Some(known) = left.get_mut(step.to as usize)
                    && from_ms < *known
                {
                    *known = from_ms;
                    open.push(Reverse((from_ms, step.to)));
                }
            }
        }
        left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn to(to: u32, takes_ms: u32) -> Step {
        Step { to, takes_ms }
    }

    /// From lane 0 two ways lead to lane 4: by 1 and, longer, by 2 and 3. From 5 nothing does.
    fn net() -> RoadNet {
        RoadNet::of(&[
            vec![to(1, 0), to(2, 500)],
            vec![to(4, 0)],
            vec![to(3, 0)],
            vec![to(4, 1_000), to(99, 0)],
            vec![],
            vec![to(5, 0)],
        ])
    }

    #[test]
    fn the_time_left_is_that_of_the_quickest_way() {
        let takes = [1_000; 6];
        let left = net().times_to(4, &takes, NO_WAY);
        assert_eq!(left, [3_000, 2_000, 4_000, 3_000, 1_000, NO_WAY]);
        assert_eq!(net().onward(0), [to(1, 0), to(2, 500)]);
        assert_eq!(net().onward(77), []);
        assert_eq!(net().len(), 6);
    }

    #[test]
    fn a_street_that_is_shut_or_full_is_gone_round() {
        let mut takes = [1_000; 6];
        takes[1] = NO_WAY;
        let left = net().times_to(4, &takes, NO_WAY);
        assert_eq!(left, [5_500, NO_WAY, 4_000, 3_000, 1_000, NO_WAY]);
        takes[1] = 9_000;
        assert_eq!(net().times_to(4, &takes, NO_WAY)[0], 5_500);
        assert_eq!(net().times_to(4, &takes, 5_500)[0], 5_500);
        assert_eq!(net().times_to(4, &takes, 5_499)[0], NO_WAY);
        // Nobody gets to a street that is shut itself, or to one that is not there.
        takes[4] = NO_WAY;
        assert!(
            net()
                .times_to(4, &takes, NO_WAY)
                .iter()
                .all(|ms| *ms == NO_WAY)
        );
        assert!(
            net()
                .times_to(80, &takes, NO_WAY)
                .iter()
                .all(|ms| *ms == NO_WAY)
        );
        assert!(RoadNet::default().is_empty());
    }
}
