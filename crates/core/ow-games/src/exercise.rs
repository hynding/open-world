//! Yoga and exercise in the parks: when people meet, what they do one after another, and what
//! it does for whoever joins in.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// Those who meet on the grass for yoga or to exercise.
    pub struct ExerciseRules under "exercise" {
        /// 1 has people meet; 0 has none.
        enabled: 1.0,
        /// The hour yoga begins in the morning, 0 to 24, and the one it ends.
        yoga_from_hour: 7.0,
        /// See `yoga_from_hour`.
        yoga_until_hour: 10.5,
        /// The hour people begin to exercise in the afternoon, 0 to 24, and the one they stop.
        fit_from_hour: 16.0,
        /// See `fit_from_hour`.
        fit_until_hour: 18.5,
        /// The share of the days, 0 to 1, on which they meet on a lawn.
        meets_share: 0.65,
        /// The fewest and the most who come, without the one who leads them.
        fewest: 3.0,
        /// See `fewest`.
        most: 7.0,
        /// How long a position of yoga is held, in seconds.
        holds_s: 14.0,
        /// How long one exercise goes on, and how long they stand after it, in seconds.
        set_s: 16.0,
        /// See `set_s`.
        breather_s: 5.0,
        /// How long somebody has to join in until it has done them good, in seconds.
        good_after_s: 60.0,
        /// How much of their health it gives back, as a share of all there is.
        heals: 0.15,
    }
}

/// What people meet for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Meeting {
    /// Yoga, in the morning.
    Yoga,
    /// Exercise, in the afternoon.
    Fitness,
}

/// One position or movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    /// Standing at ease.
    Stands,
    /// Standing with both arms up.
    Reaches,
    /// On one leg, with the other foot against it.
    Tree,
    /// A long step with the arms out.
    Warrior,
    /// On hands and feet with the hips up.
    DownDog,
    /// Seated with the legs crossed.
    Seated,
    /// Jumping with arms and legs out and in.
    StarJumps,
    /// Down with bent knees and up again.
    Squats,
    /// Down on the hands and up again.
    PushUps,
    /// Bending to one side and the other.
    SideBends,
}

const YOGA: [Move; 7] = [
    Move::Seated,
    Move::Reaches,
    Move::DownDog,
    Move::Warrior,
    Move::Reaches,
    Move::Tree,
    Move::DownDog,
];
const FITNESS: [Move; 4] = [
    Move::SideBends,
    Move::StarJumps,
    Move::Squats,
    Move::PushUps,
];

impl ExerciseRules {
    /// What people meet for at an hour, 0 to 24, if for anything.
    pub fn meeting_at(&self, hour: f64) -> Option<Meeting> {
        if self.enabled < 0.5 {
            None
        } else if (self.yoga_from_hour..self.yoga_until_hour).contains(&hour) {
            Some(Meeting::Yoga)
        } else if (self.fit_from_hour..self.fit_until_hour).contains(&hour) {
            Some(Meeting::Fitness)
        } else {
            None
        }
    }

    /// How many come to the lawn with this number on a day, without who leads them: 0 when they
    /// do not meet.
    pub fn come(&self, number: u64, meeting: Meeting, day: u64) -> usize {
        let salt = match meeting {
            Meeting::Yoga => 0x0079_6f67_61,
            Meeting::Fitness => 0x0066_6974,
        };
        let mut rng = SeededRng::new(number ^ salt).fork(day);
        if !rng.chance(self.meets_share.clamp(0.0, 1.0)) {
            return 0;
        }
        let (fewest, most) = (self.fewest.max(1.0), self.most.max(1.0));
        rng.range(fewest, most.max(fewest) + 1.0) as usize
    }

    /// What is done so many seconds into a meeting.
    pub fn move_at(&self, meeting: Meeting, seconds: f64) -> Move {
        let pick = |moves: &[Move], each_s: f64| {
            let number = (seconds.max(0.0) / each_s.max(1.0)) as usize;
            moves[number % moves.len()]
        };
        match meeting {
            Meeting::Yoga => pick(&YOGA, self.holds_s),
            Meeting::Fitness => {
                let whole_s = (self.set_s + self.breather_s).max(1.0);
                if seconds.max(0.0).rem_euclid(whole_s) >= self.set_s {
                    Move::Stands
                } else {
                    pick(&FITNESS, whole_s)
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yoga_is_in_the_morning_and_exercise_in_the_afternoon() {
        let rules = ExerciseRules::default();
        assert_eq!(rules.meeting_at(8.0), Some(Meeting::Yoga));
        assert_eq!(rules.meeting_at(17.0), Some(Meeting::Fitness));
        assert_eq!(rules.meeting_at(13.0), None);
        let off = ExerciseRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(off.meeting_at(8.0), None);
    }

    #[test]
    fn they_meet_on_most_days_and_never_more_than_there_are_places() {
        let rules = ExerciseRules::default();
        let days: Vec<usize> = (0..400)
            .map(|day| rules.come(9, Meeting::Yoga, day))
            .collect();
        let met = days.iter().filter(|many| **many > 0).count();
        assert!((220..300).contains(&met), "{met}");
        assert!(days.iter().all(|many| *many == 0 || (3..=7).contains(many)));
    }

    #[test]
    fn one_thing_follows_another_with_a_rest_between_exercises() {
        let rules = ExerciseRules::default();
        assert_eq!(rules.move_at(Meeting::Yoga, 1.0), Move::Seated);
        assert_eq!(rules.move_at(Meeting::Yoga, 15.0), Move::Reaches);
        assert_eq!(rules.move_at(Meeting::Fitness, 1.0), Move::SideBends);
        assert_eq!(rules.move_at(Meeting::Fitness, 18.0), Move::Stands);
        assert_eq!(rules.move_at(Meeting::Fitness, 22.0), Move::StarJumps);
        assert_eq!(rules.move_at(Meeting::Fitness, 84.5), Move::SideBends);
    }
}
