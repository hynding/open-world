//! What becomes of people over the years: they grow older, change their jobs and stop working,
//! and move from one home to another.
//!
//! Everybody is still made from a number, and what has become of them follows from that number
//! and the day alone. Nothing is kept, and every machine finds the same people on the same
//! day, however much time was skipped. In the week that counting begins with everybody is as
//! [`identity`] makes them.

use crate::identity::{Sketch, called, drawn_at_age, sketch};
use crate::{Identity, Occupation, identity};
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How people's lives go on over the years.
    pub struct LifeRules under "life" {
        /// 1 has them go on; 0 keeps everybody as they are.
        enabled: 1.0,
        /// How long the same people live in a home in the middle, in years.
        home_years: 7.0,
        /// How long somebody has the same work in the middle, in years.
        job_years: 5.0,
        /// How long somebody speaks of what has changed, in days.
        speaks_of_it_days: 60.0,
        /// The hour of a Saturday from which people move house.
        moves_from_hour: 9.0,
        /// The hour at which they are done.
        moves_until_hour: 17.0,
        /// 1 has somebody move out of or into every house every Saturday, for trying it out;
        /// 0 only where the people change.
        moves_everywhere: 0.0,
    }
}

/// Days are counted from 1 January 1970. This is Monday, 1 January 2024: the day the years
/// are counted from.
const FROM_DAY: i64 = 19_723;
const DAYS_A_WEEK: i64 = 7;
/// Which day of the week people move on, counted from 0 for Monday.
const MOVES_ON: i64 = 5;
const WEEKS_A_YEAR: f64 = 52.18;
/// How much shorter or longer than in the middle people stay, as a share of that.
const GIVE_OR_TAKE: (f64, f64) = (0.4, 1.6);
/// The age at which people stop working, and the oldest, in years.
const RETIRES_AT: f64 = 65.0;
const OLDEST: f64 = 89.0;
/// The age until which somebody may be at college, in years.
const STUDIES_UNTIL: f64 = 28.0;
/// The share of those that young who go to college rather than to work when that changes.
const STUDENT_SHARE: f64 = 0.35;
/// Mixed into the number of a home and of a person for each thing that follows from it.
const HOME_SALT: u64 = 0x6d6f_7665;
const JOB_SALT: u64 = 0x6a6f_6273;
const NEXT_SALT: u64 = 0x6e65_7874;

/// What has changed in somebody's life lately.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Change {
    /// They have other work.
    NewWork(Occupation),
    /// They have stopped working.
    Retired,
    /// They have moved here.
    MovedHere,
}

impl Change {
    /// What they say of it.
    pub fn words(self) -> &'static str {
        match self {
            Self::NewWork(Occupation::Office) => "I have just started a new job in an office.",
            Self::NewWork(Occupation::ShopStaff) => "I have just started a new job in a shop.",
            Self::NewWork(Occupation::Student) => "I have just gone back to college.",
            Self::NewWork(_) => "I have a new job. I work outdoors now!",
            Self::Retired => "I have just retired. Every day is a Sunday now!",
            Self::MovedHere => "I have only just moved here. I still get lost!",
        }
    }
}

/// The spell of something that changes every so often that a week is in: how many there were
/// before it, and how many weeks ago it began.
fn spell(number: u64, salt: u64, years: f64, week: i64) -> (i64, i64) {
    let mut rng = SeededRng::new(number ^ salt);
    let long = (years.max(0.1) * WEEKS_A_YEAR * rng.range(GIVE_OR_TAKE.0, GIVE_OR_TAKE.1))
        .round()
        .max(1.0) as i64;
    // In the first week a spell of each length has been going on for some time.
    let since = rng.index(long as usize) as i64 + week;
    (since.div_euclid(long), since.rem_euclid(long))
}

/// The number of those who come after somebody of a number, after so many others.
fn next_one(number: u64, before: i64) -> u64 {
    if before == 0 {
        return number;
    }
    SeededRng::new(number ^ NEXT_SALT)
        .fork(before as u64)
        .next_u64()
}

/// The week of a day, from Saturday to Friday, as people move on Saturdays.
fn week_of(day: i64) -> i64 {
    (day - FROM_DAY - MOVES_ON).div_euclid(DAYS_A_WEEK) + 1
}

/// How many years after the first a day is, or before it.
fn years_since(day: i64) -> f64 {
    (day - FROM_DAY) as f64 / 365.2425
}

impl LifeRules {
    /// The number of whoever is where a home, a shop or a walk of a number is, on a day counted
    /// from 1 January 1970: they are others once the ones before have moved away.
    pub fn who_now(&self, number: u64, day: i64) -> u64 {
        if self.enabled < 0.5 {
            return number;
        }
        let (before, _) = spell(number, HOME_SALT, self.home_years, week_of(day));
        next_one(number, before)
    }

    /// Whether the people of a home of a number move on a day: the ones before go in the
    /// morning, and those after them come in the afternoon.
    pub fn moves_on(&self, home: u64, day: i64) -> bool {
        let is_saturday = (day - FROM_DAY - MOVES_ON).rem_euclid(DAYS_A_WEEK) == 0;
        let (_, weeks) = spell(home, HOME_SALT, self.home_years, week_of(day));
        self.enabled >= 0.5 && is_saturday && (weeks == 0 || self.moves_everywhere >= 0.5)
    }

    /// Whether people carry their things at an hour of such a day, 0 to 24: `None` when they
    /// do not, and otherwise whether that is into the house rather than out of it.
    pub fn carries_in(&self, hour: f64) -> Option<bool> {
        let is_on = (self.moves_from_hour..self.moves_until_hour).contains(&hour);
        is_on.then_some(hour >= (self.moves_from_hour + self.moves_until_hour) * 0.5)
    }

    /// Who the person of a number is on a day: older, and with other work, than [`identity`]
    /// has them.
    pub fn person(&self, number: u64, day: i64) -> Identity {
        let first = identity(number);
        if self.enabled < 0.5 {
            return first;
        }
        let sketch = self.sketch_on(number, day);
        called(&first, &sketch)
    }

    fn sketch_on(&self, number: u64, day: i64) -> Sketch {
        let mut now = sketch(number);
        let years = years_since(day);
        let mut age = now.age + years;
        // Somebody else has the number once the one who had it would be too old, or before
        // they were grown up.
        if !(18.0..OLDEST).contains(&age) {
            let span = OLDEST - 18.0;
            let turn = ((age - 18.0) / span).floor();
            now = drawn_at_age(number, turn as i64);
            age = 18.0 + (age - 18.0).rem_euclid(span);
        }
        now.age = age;
        now.occupation = self.work_of(number, &now, day);
        now
    }

    /// What somebody does on a day, at the age they have then.
    fn work_of(&self, number: u64, now: &Sketch, day: i64) -> Occupation {
        // Those who only visit are not from here at any time.
        if now.occupation == Occupation::Visitor {
            return Occupation::Visitor;
        }
        if now.age >= RETIRES_AT {
            return Occupation::Retired;
        }
        let (before, _) = spell(number, JOB_SALT, self.job_years, week_of(day));
        let is_too_old = now.occupation == Occupation::Student && now.age > STUDIES_UNTIL;
        if before == 0 && now.occupation != Occupation::Retired && !is_too_old {
            return now.occupation;
        }
        let mut rng = SeededRng::new(number ^ JOB_SALT).fork(before as u64);
        if now.age < STUDIES_UNTIL - 3.0 && rng.next_f64() < STUDENT_SHARE {
            return Occupation::Student;
        }
        let roll = rng.next_f64();
        if roll < 0.58 {
            Occupation::Office
        } else if roll < 0.86 {
            Occupation::ShopStaff
        } else {
            Occupation::Outdoor
        }
    }

    /// What has changed lately for the person of a number, on a day. `place` is the number of
    /// the home or the walk where they are found, if they have one.
    pub fn changed(&self, number: u64, place: Option<u64>, day: i64) -> Option<Change> {
        if self.enabled < 0.5 {
            return None;
        }
        let days = self.speaks_of_it_days.max(0.0) as i64;
        let now = self.sketch_on(number, day);
        if now.occupation == Occupation::Visitor {
            return None;
        }
        let has_come = place.is_some_and(|place| {
            self.who_now(place, day) == number && self.who_now(place, day - days) != number
        });
        if has_come {
            return Some(Change::MovedHere);
        }
        let then = self.sketch_on(number, day - days).occupation;
        match now.occupation {
            occupation if occupation == then => None,
            Occupation::Retired => Some(Change::Retired),
            occupation => Some(Change::NewWork(occupation)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::month_and_day;

    const YEAR: i64 = 365;

    #[test]
    fn in_the_first_week_everybody_is_as_they_were_made() {
        let rules = LifeRules::default();
        assert_eq!(month_and_day(FROM_DAY), (1, 1));
        for number in 0..400 {
            assert_eq!(rules.who_now(number, FROM_DAY), number);
            assert_eq!(rules.person(number, FROM_DAY), identity(number));
        }
        let off = LifeRules {
            enabled: 0.0,
            ..rules
        };
        let later = FROM_DAY + 30 * YEAR;
        assert!((0..200).all(|number| off.who_now(number, later) == number
            && off.person(number, later) == identity(number)
            && off.changed(number, Some(number), later).is_none()));
    }

    #[test]
    fn homes_change_hands_on_saturdays_every_so_many_years() {
        let rules = LifeRules::default();
        let mut moves = 0;
        for home in 0..300 {
            let mut who = rules.who_now(home, FROM_DAY);
            for day in FROM_DAY + 1..FROM_DAY + 14 * YEAR {
                let now = rules.who_now(home, day);
                assert_eq!(now != who, rules.moves_on(home, day), "{home} {day}");
                moves += u32::from(now != who);
                who = now;
            }
        }
        // Twice in fourteen years, and a little more as short stays come more often.
        let each = f64::from(moves) / 300.0;
        assert!((1.6..3.2).contains(&each), "{each}");
        assert_eq!(rules.carries_in(7.0), None);
        assert_eq!(rules.carries_in(10.0), Some(false));
        assert_eq!(rules.carries_in(15.0), Some(true));
    }

    #[test]
    fn people_grow_older_change_their_work_and_retire() {
        let rules = LifeRules::default();
        let (mut others, mut retired) = (0, 0);
        for number in 0..600 {
            let (then, now) = (
                rules.person(number, FROM_DAY),
                rules.person(number, FROM_DAY + 10 * YEAR),
            );
            assert!((18..=89).contains(&now.age), "{now:?}");
            if now.age < then.age {
                // Somebody else has taken their place.
                assert_ne!(now.name, then.name);
                continue;
            }
            assert_eq!(now.name, then.name);
            assert!((9..=11).contains(&(now.age - then.age)), "{then:?} {now:?}");
            if now.occupation != Occupation::Visitor {
                assert_eq!(now.occupation == Occupation::Retired, now.age >= 65);
            }
            others += u32::from(now.occupation != then.occupation);
            retired += u32::from(
                now.occupation == Occupation::Retired && then.occupation != Occupation::Retired,
            );
        }
        assert!(others > 150 && retired > 20, "{others} {retired}");
    }

    #[test]
    fn some_speak_of_what_has_changed_and_most_do_not() {
        let rules = LifeRules::default();
        let day = FROM_DAY + 6 * YEAR;
        let mut found = [0; 3];
        for place in 0..4_000 {
            let who = rules.who_now(place, day);
            match rules.changed(who, Some(place), day) {
                Some(Change::MovedHere) => found[0] += 1,
                Some(Change::NewWork(_)) => found[1] += 1,
                Some(Change::Retired) => found[2] += 1,
                None => {}
            }
        }
        assert!(found.iter().all(|many| *many > 0), "{found:?}");
        assert!(found.iter().sum::<i32>() < 500, "{found:?}");
    }
}
