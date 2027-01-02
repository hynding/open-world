//! Where people on the street are going, and the places some are at every day at the same time.

use crate::daily::workplace_words;
use crate::{Activity, Identity, LivingRules, Occupation};
use ow_math::SeededRng;

/// Mixed into the number of a person for what they have a habit of, and for what they are
/// about at a time of the day.
const HABIT_SALT: u64 = 0x6861_6269;
const ABOUT_SALT: u64 = 0x6162_6f75;
/// The hours round which people are at the place they are at every day, and how far to either
/// side of them they may be, in hours.
const HABIT_HOURS: [(f64, f64); 4] = [(8.0, 1.0), (12.5, 0.75), (15.5, 1.0), (18.5, 1.0)];
/// How long before its hour somebody sets out for it, and until how long after it they do, in
/// hours.
const HABIT_OPENS_H: f64 = 0.15;
const HABIT_LASTS_H: f64 = 0.75;
/// The hour from which more and more are on their way home.
const HOMEWARD_FROM_HOUR: f64 = 16.5;

/// A part of the day, as people divide it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayPart {
    /// Until eleven.
    Morning,
    /// Around lunch.
    Noon,
    /// Until five.
    Afternoon,
    /// After that.
    Evening,
}

impl DayPart {
    /// The part of the day an hour is in.
    pub fn of(hour: f64) -> Self {
        match hour.rem_euclid(24.0) {
            hour if (4.0..11.0).contains(&hour) => Self::Morning,
            hour if (11.0..14.0).contains(&hour) => Self::Noon,
            hour if (14.0..17.0).contains(&hour) => Self::Afternoon,
            _ => Self::Evening,
        }
    }
}

/// The time at which somebody is at the same place every day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Habit {
    /// The hour of the day, to the quarter.
    pub hour: f64,
}

impl Habit {
    /// Whether it is time for it.
    pub fn is_due(&self, hour: f64) -> bool {
        let since = (hour - self.hour + 12.0).rem_euclid(24.0) - 12.0;
        (-HABIT_OPENS_H..HABIT_LASTS_H).contains(&since)
    }

    /// The part of the day it is in.
    pub fn part(&self) -> DayPart {
        DayPart::of(self.hour)
    }
}

/// What somebody is on their way to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Purpose {
    /// The shop where they are every day at this time.
    Habit,
    /// A shop, for something they need.
    Errand,
    /// Their home.
    Home,
    /// Somewhere worth seeing, or their work, past the next streets.
    Away,
}

impl LivingRules {
    /// The time at which the person of a number is at the same shop every day, if they have
    /// such a habit. Whoever only visits has none.
    pub fn habit_of(&self, person: &Identity) -> Option<Habit> {
        let mut rng = SeededRng::new(person.seed ^ HABIT_SALT);
        let has_one = rng.next_f64() < self.habit_share
            && self.goals >= 0.5
            && person.occupation != Occupation::Visitor;
        let (middle, wide) = HABIT_HOURS[rng.index(HABIT_HOURS.len())];
        let hour = rng.range(middle - wide, middle + wide);
        has_one.then(|| Habit {
            hour: (hour * 4.0).round() / 4.0,
        })
    }

    /// What somebody is on their way to at an hour of the day who has nothing they always do
    /// then. `day` has it differ from day to day.
    pub fn purpose_of(&self, person: &Identity, hour: f64, day: i64) -> Purpose {
        let part = DayPart::of(hour) as u64;
        let about = SeededRng::new(person.seed ^ ABOUT_SALT).fork(day as u64);
        let roll = about.fork(part).next_f64();
        let homeward = ((hour.rem_euclid(24.0) - HOMEWARD_FROM_HOUR) / 4.0).clamp(0.0, 1.0);
        let errands = self.errand_share * (1.0 - 0.7 * homeward);
        let home =
            (0.12 + 0.5 * homeward) * f64::from(u8::from(person.occupation != Occupation::Visitor));
        if roll < errands {
            Purpose::Errand
        } else if roll < errands + home {
            Purpose::Home
        } else {
            Purpose::Away
        }
    }

    /// Which of some places by their numbers somebody goes to: the same as long as it is
    /// among them, whatever others are.
    pub fn picks(person: &Identity, purpose: Purpose, places: &[u64]) -> Option<usize> {
        let likes = |place: u64| {
            let salt = HABIT_SALT.wrapping_mul(purpose as u64 + 3);
            SeededRng::new(person.seed ^ salt).fork(place).next_u64()
        };
        let all = places.iter().enumerate();
        all.max_by_key(|(_, place)| likes(**place))
            .map(|(index, _)| index)
    }
}

/// What somebody says of where they are going: what it is called, if it has a name, and when
/// they are there every day, if they are.
pub fn bound_line(
    person: &Identity,
    purpose: Purpose,
    name: Option<&str>,
    activity: Activity,
    habit: Option<Habit>,
) -> Option<String> {
    let said = match (purpose, name) {
        (Purpose::Home, _) => "I'm on my way home.".to_owned(),
        (Purpose::Away, _) if activity == Activity::Commute => {
            format!("I'm on my way to {}.", workplace_words(person.occupation))
        }
        (_, None) => return None,
        (Purpose::Habit, Some(name)) => {
            let every = match habit.map(|habit| habit.part()) {
                None => return None,
                Some(DayPart::Morning) => "I go there every morning.",
                Some(DayPart::Noon) => "I go there every day at noon.",
                Some(DayPart::Afternoon) => "I go there every afternoon.",
                Some(DayPart::Evening) => "I go there every evening.",
            };
            format!("I'm off to {name}. {every}")
        }
        (Purpose::Errand, Some(name)) => {
            let what = ["I need a few things.", "It won't take long."];
            let what = what[((person.seed >> 10) % 2) as usize];
            format!("I'm off to {name}. {what}")
        }
        (Purpose::Away, Some(name)) => format!("I'm walking over to {name}."),
    };
    Some(said)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;

    #[test]
    fn a_habit_is_kept_every_day_and_visitors_have_none() {
        let rules = LivingRules::default();
        let mut with = 0;
        for seed in 0..2_000 {
            let person = identity(seed);
            let habit = rules.habit_of(&person);
            assert_eq!(habit, rules.habit_of(&person));
            let Some(habit) = habit else {
                continue;
            };
            with += 1;
            assert_ne!(person.occupation, Occupation::Visitor);
            assert!((6.9..19.6).contains(&habit.hour), "{}", habit.hour);
            assert!(habit.is_due(habit.hour) && habit.is_due(habit.hour + 24.5));
            assert!(!habit.is_due(habit.hour - 1.0) && !habit.is_due(habit.hour + 3.0));
        }
        assert!((600..1_000).contains(&with), "{with}");
    }

    #[test]
    fn people_go_home_in_the_evening_and_keep_to_the_place_they_like() {
        let rules = LivingRules::default();
        let home = |hour: f64| {
            let people = (0..2_000).map(identity);
            let goes = |who: &Identity| rules.purpose_of(who, hour, 3) == Purpose::Home;
            people.filter(goes).count()
        };
        assert!(home(20.0) > 2 * home(10.0), "{} {}", home(20.0), home(10.0));
        for seed in 0..300 {
            let person = identity(seed);
            let few = [11, 12, 13];
            let many = [14, 13, 15, 12, 11];
            let of = |places: &[u64]| {
                LivingRules::picks(&person, Purpose::Habit, places).map(|index| places[index])
            };
            let (first, then) = (of(&few), of(&many));
            assert!(then == first || [Some(14), Some(15)].contains(&then));
            assert_eq!(of(&[]), None);
        }
    }

    #[test]
    fn they_say_where_they_are_going() {
        let person = identity(4);
        let habit = Some(Habit { hour: 8.25 });
        let line = |purpose, name| bound_line(&person, purpose, name, Activity::Errand, habit);
        assert_eq!(
            line(Purpose::Habit, Some("Blue Wave Coffee")).unwrap(),
            "I'm off to Blue Wave Coffee. I go there every morning."
        );
        assert_eq!(line(Purpose::Away, None), None);
        assert_eq!(line(Purpose::Home, None).unwrap(), "I'm on my way home.");
    }
}
