//! People at home: who is in, whether they let somebody in who rings, and what they do when
//! somebody breaks in instead.
//!
//! Who lives in a home, who is in and who opens the door follow from the numbers homes and
//! people have and from the day, so that every machine finds the same people at home.

use crate::{Stance, Traits};
use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// Visiting people's homes, and breaking into them.
    pub struct VisitRules under "visits" {
        /// 1 has people answer the bells of their homes and doors give way; 0 has every home
        /// but a player's own shut.
        enabled: 1.0,
        /// The share of people who are at home in the middle of the day, from 0 to 1.
        in_by_day: 0.45,
        /// The share of people who are at home at night, from 0 to 1.
        in_by_night: 0.95,
        /// The share of homes that two people live in, from 0 to 1.
        couple_share: 0.45,
        /// How long somebody takes to come to the door, in seconds.
        answers_in_s: 2.5,
        /// Whoever is friendlier than this, from 0 to 1, lets a stranger in.
        lets_in_above: 0.35,
        /// The hour from which nobody lets a visitor in, 0 to 24.
        late_from_hour: 21.5,
        /// The hour until which nobody does, 0 to 24.
        early_until_hour: 8.0,
        /// How long a guest may stay, in seconds.
        stays_s: 300.0,
        /// How many times as long a friend may.
        friend_stays_times: 3.0,
        /// How long somebody who has been asked to go has to do it, in seconds.
        goes_within_s: 30.0,
        /// How many shoves a front door takes.
        door_shoves: 5.0,
        /// How many blows it takes from somebody who carries a sledgehammer or an axe.
        door_blows: 2.0,
        /// How many seconds of sprinting each takes out of somebody.
        shove_takes_s: 1.5,
        /// How long people at home need to call the police, in seconds.
        calls_in_s: 8.0,
        /// Whoever is bolder than this, from 0 to 1, stands up to somebody who breaks in; the
        /// others run out.
        stands_above: 0.4,
        /// How far off somebody at home sees things being taken, in metres.
        sees_theft_m: 6.0,
        /// The share of drawers with money in them, from 0 to 1.
        money_share: 0.6,
        /// The least money there is in one of those, in dollars.
        money_least_dollars: 5.0,
        /// The most, in dollars.
        money_most_dollars: 60.0,
        /// The share of drawers with a thing in them that is worth taking, from 0 to 1.
        thing_share: 0.5,
        /// The most homes that stand open for visitors at once: each takes memory.
        most_open: 2.0,
    }
}

/// Mixed into the numbers of homes and people for each thing that follows from them.
const LIVES_SALT: u64 = 0x6c69_7665;
const IN_SALT: u64 = 0x6174_686f;
const BED_SALT: u64 = 0x6265_6473;
const DRAWER_SALT: u64 = 0x6472_6177;

/// When most people go to bed, and get up, as hours of the day, and how much earlier or later
/// some do, in hours.
const BED_HOUR: f64 = 22.75;
const UP_HOUR: f64 = 6.75;
const GIVE_OR_TAKE_H: f64 = 0.75;
/// Between these hours most are at work or out, 0 to 24, and how long it takes until all are
/// that go, in hours.
const OUT_FROM_HOUR: f64 = 8.0;
const OUT_UNTIL_HOUR: f64 = 18.0;
const GOES_OVER_H: f64 = 1.5;

/// How a visitor stands before a door.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Caller {
    /// How whoever opens takes them.
    pub stance: Stance,
    /// Whether they are hurt so that anybody sees it.
    pub is_hurt: bool,
    /// Whether the police look for them.
    pub is_sought: bool,
    /// Whether it rains on them.
    pub is_in_rain: bool,
}

/// What somebody who comes to the door says to a visitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Welcome {
    /// Comes in, as anybody may.
    ComeIn,
    /// Comes in out of the rain.
    OutOfRain,
    /// Comes in, being hurt.
    Hurt,
    /// A friend is always welcome.
    Friend,
    /// Not today.
    NotToday,
    /// It is too late, or too early.
    TooLate,
    /// Whoever does people harm stays out.
    KnowsYou,
    /// Whoever the police look for stays out.
    Sought,
}

impl Welcome {
    /// Whether the door opens.
    pub fn lets_in(self) -> bool {
        matches!(
            self,
            Self::ComeIn | Self::OutOfRain | Self::Hurt | Self::Friend
        )
    }

    /// What they say.
    pub fn words(self) -> &'static str {
        match self {
            Self::ComeIn => "Hello! Come in, come in.",
            Self::OutOfRain => "You are soaked! Come in and dry off.",
            Self::Hurt => "You are hurt! Come in and sit down.",
            Self::Friend => "It's you! Come in, make yourself at home.",
            Self::NotToday => "Not today, thank you.",
            Self::TooLate => "Do you know what time it is? Go away!",
            Self::KnowsYou => "I know who you are. Leave us alone!",
            Self::Sought => "The police are looking for you. I won't open.",
        }
    }
}

/// What there is in a drawer.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Drawer {
    /// How much money, in cents.
    pub cents: i64,
    /// A number to choose the thing by that is in it, if one is.
    pub thing: Option<u64>,
}

/// How much of a day's rhythm there is `hour`, 0 to 24: 0 when all who go are out and 1 when
/// all are back.
fn back_home(hour: f64) -> f64 {
    let hour = hour.rem_euclid(24.0);
    let gone = ((hour - OUT_FROM_HOUR) / GOES_OVER_H).clamp(0.0, 1.0);
    let back = ((hour - OUT_UNTIL_HOUR) / GOES_OVER_H).clamp(0.0, 1.0);
    1.0 - gone + back
}

/// Whether an hour is from one hour of the day until another, over midnight if need be.
fn is_within(hour: f64, from: f64, until: f64) -> bool {
    let hour = hour.rem_euclid(24.0);
    if from <= until {
        (from..until).contains(&hour)
    } else {
        hour >= from || hour < until
    }
}

/// Whether the person of a number sleeps at an hour of the day, 0 to 24.
pub fn is_asleep(who: u64, hour: f64) -> bool {
    let off_h = SeededRng::new(who ^ BED_SALT).range(-GIVE_OR_TAKE_H, GIVE_OR_TAKE_H);
    is_within(hour, BED_HOUR + off_h, UP_HOUR + off_h)
}

impl VisitRules {
    /// The numbers of the people who live in the home of a number: one or two.
    pub fn lives_in(&self, home: u64) -> Vec<u64> {
        let mut rng = SeededRng::new(home ^ LIVES_SALT);
        let count = if rng.next_f64() < self.couple_share {
            2
        } else {
            1
        };
        (0..count).map(|_| rng.next_u64()).collect()
    }

    /// Whether the person of a number is at home on the day of a number at an hour, 0 to 24.
    pub fn is_in(&self, who: u64, day: i64, hour: f64) -> bool {
        let share = self.in_by_day + (self.in_by_night - self.in_by_day) * back_home(hour);
        let mut rng = SeededRng::new(who ^ IN_SALT).fork(day as u64);
        rng.next_f64() < share
    }

    /// Whether the hour is one at which people let nobody in.
    pub fn is_late(&self, hour: f64) -> bool {
        is_within(hour, self.late_from_hour, self.early_until_hour)
    }

    /// What somebody with such traits says to whoever rings at an hour, 0 to 24.
    pub fn answers(&self, traits: &Traits, caller: &Caller, hour: f64) -> Welcome {
        if caller.is_sought {
            return Welcome::Sought;
        }
        match caller.stance {
            Stance::Wary => return Welcome::KnowsYou,
            Stance::Friend => return Welcome::Friend,
            Stance::Stranger => {}
        }
        // Who is hurt is helped at any hour.
        if caller.is_hurt {
            return Welcome::Hurt;
        }
        if self.is_late(hour) {
            return Welcome::TooLate;
        }
        if caller.is_in_rain {
            return Welcome::OutOfRain;
        }
        if traits.friendliness >= self.lets_in_above {
            Welcome::ComeIn
        } else {
            Welcome::NotToday
        }
    }

    /// How long a guest may stay, in seconds.
    pub fn may_stay_s(&self, stance: Stance) -> f64 {
        let times = if stance == Stance::Friend {
            self.friend_stays_times.max(1.0)
        } else {
            1.0
        };
        self.stays_s.max(0.0) * times
    }

    /// How many times a front door has to be struck until it gives way.
    pub fn shoves(&self, has_tool: bool) -> u32 {
        let times = if has_tool {
            self.door_blows
        } else {
            self.door_shoves
        };
        times.max(1.0).round() as u32
    }

    /// Whether somebody with such traits stands up to whoever breaks into their home.
    pub fn stands_up(&self, traits: &Traits) -> bool {
        traits.boldness >= self.stands_above
    }

    /// What there is in the drawer of a number in the home of a number on a day.
    pub fn drawer(&self, home: u64, drawer: usize, day: i64) -> Drawer {
        let mut rng = SeededRng::new(home ^ DRAWER_SALT)
            .fork(drawer as u64)
            .fork(day as u64);
        let least = self.money_least_dollars.max(0.0);
        let dollars = rng.range(least, self.money_most_dollars.max(least));
        let has_money = rng.next_f64() < self.money_share;
        let has_thing = rng.next_f64() < self.thing_share;
        Drawer {
            cents: if has_money {
                (dollars * 100.0).round() as i64
            } else {
                0
            },
            thing: has_thing.then(|| rng.next_u64()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;

    #[test]
    fn more_are_at_home_and_in_bed_at_night_than_by_day() {
        let rules = VisitRules::default();
        let share = |hour: f64| {
            let there = (0..4_000).filter(|who| rules.is_in(*who, 3, hour)).count();
            there as f64 / 4_000.0
        };
        assert!((share(13.0) - rules.in_by_day).abs() < 0.03);
        assert!((share(2.0) - rules.in_by_night).abs() < 0.03);
        assert!((0..100).all(|who| is_asleep(who, 2.0) && !is_asleep(who, 14.0)));
        // Whoever is in at noon has not gone out by the evening.
        assert!((0..500).all(|who| !rules.is_in(who, 3, 12.0) || rules.is_in(who, 3, 20.0)));
        assert_ne!(
            (0..64)
                .map(|who| rules.is_in(who, 3, 12.0))
                .collect::<Vec<_>>(),
            (0..64)
                .map(|who| rules.is_in(who, 4, 12.0))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn homes_have_one_or_two_people_and_always_the_same() {
        let rules = VisitRules::default();
        let counts: Vec<usize> = (0..2_000).map(|home| rules.lives_in(home).len()).collect();
        assert!(counts.iter().all(|count| (1..=2).contains(count)));
        let couples = counts.iter().filter(|count| **count == 2).count() as f64 / 2_000.0;
        assert!((couples - rules.couple_share).abs() < 0.04);
        assert_eq!(rules.lives_in(7), rules.lives_in(7));
        assert_ne!(rules.lives_in(7), rules.lives_in(8));
    }

    #[test]
    fn who_is_let_in_depends_on_them_and_on_the_hour() {
        let rules = VisitRules::default();
        let warm = Traits {
            boldness: 0.5,
            friendliness: 0.8,
            patience: 0.5,
        };
        let cold = Traits {
            friendliness: 0.1,
            ..warm
        };
        let stranger = Caller::default();
        let as_stance = |stance| Caller { stance, ..stranger };
        let says = |traits: &Traits, caller: Caller, hour| rules.answers(traits, &caller, hour);
        assert_eq!(says(&warm, stranger, 15.0), Welcome::ComeIn);
        assert_eq!(says(&cold, stranger, 15.0), Welcome::NotToday);
        assert_eq!(says(&warm, stranger, 23.0), Welcome::TooLate);
        assert_eq!(says(&warm, stranger, 5.0), Welcome::TooLate);
        assert_eq!(
            says(&cold, as_stance(Stance::Friend), 23.0),
            Welcome::Friend
        );
        assert_eq!(
            says(&warm, as_stance(Stance::Wary), 15.0),
            Welcome::KnowsYou
        );
        let hurt = Caller {
            is_hurt: true,
            ..stranger
        };
        assert_eq!(says(&cold, hurt, 3.0), Welcome::Hurt);
        let sought = Caller {
            is_sought: true,
            ..hurt
        };
        assert!(!says(&warm, sought, 15.0).lets_in());
        let wet = Caller {
            is_in_rain: true,
            ..stranger
        };
        assert!(says(&cold, wet, 15.0).lets_in());
        // About as many let strangers in as are that friendly.
        let open = (0..1_000)
            .filter(|who| says(&identity(*who).traits, stranger, 15.0).lets_in())
            .count();
        assert!((450..850).contains(&open), "{open}");
    }

    #[test]
    fn a_door_gives_way_sooner_to_a_tool_and_drawers_differ() {
        let rules = VisitRules::default();
        assert!(rules.shoves(true) < rules.shoves(false));
        let drawers: Vec<Drawer> = (0..1_000).map(|home| rules.drawer(home, 0, 1)).collect();
        let most = (rules.money_most_dollars * 100.0) as i64;
        assert!(drawers.iter().all(|it| (0..=most).contains(&it.cents)));
        assert!(drawers.iter().any(|it| it.cents == 0 && it.thing.is_none()));
        assert!(drawers.iter().any(|it| it.cents > 0 && it.thing.is_some()));
        assert_eq!(rules.drawer(5, 1, 1), rules.drawer(5, 1, 1));
        assert_ne!(rules.drawer(5, 1, 1), rules.drawer(5, 1, 2));
    }

    #[test]
    fn a_friend_stays_longer() {
        let rules = VisitRules::default();
        assert!(rules.may_stay_s(Stance::Friend) > rules.may_stay_s(Stance::Stranger));
    }
}
