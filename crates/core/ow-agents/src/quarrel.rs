//! Quarrels: two people who meet and fall out, in words, and now and then with a push.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// How often people fall out, and how that ends.
    pub struct QuarrelRules under "quarrel" {
        /// 1 has people quarrel; 0 has nobody.
        enabled: 1.0,
        /// How long it is from one quarrel near players to the next on average, in minutes.
        every_minutes: 12.0,
        /// How near each other two are who can fall out, in metres.
        within_m: 5.0,
        /// How near a player that can happen, in metres: what nobody sees is not played.
        near_player_m: 60.0,
        /// The shortest a quarrel takes, in seconds.
        least_s: 28.0,
        /// The longest it takes, in seconds.
        most_s: 50.0,
        /// How long it is from one line to the next, in seconds.
        line_s: 4.0,
        /// The share of quarrels that end with a push, from 0 to 1, unless somebody steps in.
        push_share: 0.4,
        /// How likely it is that they listen to whoever steps in, from 0 to 1, when they do not
        /// know them.
        calms_share: 0.6,
    }
}

/// What a quarrel is about: what the one says and what the other answers, by turns.
const ABOUT: [[&str; 6]; 6] = [
    [
        "You scratched my car and just walked off!",
        "I never touched your car!",
        "There is paint on your bag. I can see it!",
        "That's from my kitchen. Look at it!",
        "You could at least say sorry.",
        "For what? I wasn't even there!",
    ],
    [
        "That was my parking space and you know it.",
        "It's a street. Nobody owns it.",
        "I was waiting with my light on!",
        "Then wait a little faster.",
        "Unbelievable. Every single week!",
        "Get a bicycle!",
    ],
    [
        "You still owe me two hundred dollars.",
        "I paid you back in June!",
        "You paid me half. Half!",
        "We said half. You said it was fine!",
        "I said nothing of the kind!",
        "Then write things down!",
    ],
    [
        "Your music kept me awake until three!",
        "It was a birthday. Once a year!",
        "It was a birthday last week as well!",
        "I have a lot of friends!",
        "Well, I have to get up at five!",
        "Then buy earplugs!",
    ],
    [
        "You pushed in front of me. There's a line!",
        "I was there before you. I only went to my car.",
        "That's not how a line works!",
        "Ask anybody. They saw me!",
        "Nobody saw you!",
        "Because nobody was looking!",
    ],
    [
        "You told everybody what I said to you!",
        "I told one person. One!",
        "One is everybody with your sister!",
        "Leave my sister out of this!",
        "You promised me!",
        "And you said it was no secret!",
    ],
];
/// What they say when somebody steps in, and when they do not listen.
const CALMED: [&str; 3] = [
    "You're right. This is silly. I'm sorry.",
    "All right, all right. Let's leave it.",
    "Fine. I shouldn't have shouted.",
];
const UNMOVED: [&str; 3] = [
    "Stay out of this!",
    "This has nothing to do with you.",
    "Mind your own business!",
];
/// What the one says who has pushed the other.
const PUSHED: &str = "I've had enough of you!";
/// What they say who part without one.
const PARTED: &str = "Forget it. I'm leaving.";
/// Mixed into the numbers of two people for what they quarrel about.
const ABOUT_SALT: u64 = 0x7175_6172;

/// A quarrel between two people.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quarrel {
    about: usize,
    /// How long it takes, in seconds.
    pub for_s: f64,
    /// Whether it ends with a push if nobody steps in.
    pub ends_in_push: bool,
}

impl QuarrelRules {
    /// How likely a quarrel begins in `dt` seconds where two could fall out, 0 to 1.
    pub fn begins(&self, dt: f64) -> f64 {
        let every_s = self.every_minutes * 60.0;
        if self.enabled < 0.5 || every_s <= 0.0 {
            return 0.0;
        }
        (dt / every_s).clamp(0.0, 1.0)
    }

    /// What two people quarrel about on a day, for how long, and how it ends.
    pub fn between(&self, one: u64, other: u64, day: u64) -> Quarrel {
        let mut rng = SeededRng::new(one ^ other.rotate_left(17) ^ ABOUT_SALT).fork(day);
        let least_s = self.least_s.max(1.0);
        Quarrel {
            about: rng.index(ABOUT.len()),
            for_s: rng.range(least_s, self.most_s.max(least_s + 1.0)),
            ends_in_push: rng.next_f64() < self.push_share,
        }
    }

    /// Whether the two listen to somebody who steps in for the `times`th time, who is known to
    /// them by this much, 0 to 1. Who asks again is heard sooner.
    pub fn listens(&self, one: u64, times: u32, known: f64) -> bool {
        let mut rng = SeededRng::new(one ^ ABOUT_SALT).fork(u64::from(times) + 1);
        let share = self.calms_share + 0.4 * known.clamp(0.0, 1.0) + 0.15 * f64::from(times);
        rng.next_f64() < share
    }
}

impl Quarrel {
    /// What is said with the line of a number, and whether the first of the two says it.
    pub fn line(&self, number: usize) -> (&'static str, bool) {
        let lines = &ABOUT[self.about.min(ABOUT.len() - 1)];
        (lines[number % lines.len()], number.is_multiple_of(2))
    }

    /// What is said as it ends, with a push or without one.
    pub fn last_line(is_push: bool) -> &'static str {
        if is_push { PUSHED } else { PARTED }
    }

    /// What one of them says to whoever steps in.
    pub fn answer(who: u64, listens: bool) -> &'static str {
        let lines = if listens { &CALMED } else { &UNMOVED };
        lines[(who % 3) as usize]
    }

    /// Everything that is said in quarrels, for books of phrases to be held against.
    pub fn all_lines() -> impl Iterator<Item = &'static str> {
        let about = ABOUT.iter().flatten().copied();
        about.chain(CALMED).chain(UNMOVED).chain([PUSHED, PARTED])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_people_take_turns_and_say_everything_once() {
        let rules = QuarrelRules::default();
        let quarrel = rules.between(3, 8, 20);
        assert_eq!(quarrel, rules.between(3, 8, 20));
        assert!((rules.least_s..rules.most_s).contains(&quarrel.for_s));
        let said: std::collections::BTreeSet<&str> =
            (0..6).map(|number| quarrel.line(number).0).collect();
        assert_eq!(said.len(), 6);
        assert!(quarrel.line(0).1 && !quarrel.line(1).1);
        assert_eq!(Quarrel::all_lines().count(), 6 * 6 + 8);
    }

    #[test]
    fn some_end_in_a_push_and_most_listen_in_the_end() {
        let rules = QuarrelRules::default();
        let pushes = (0..1_000)
            .filter(|who| rules.between(*who, 9, 4).ends_in_push)
            .count();
        assert!((330..470).contains(&pushes), "{pushes}");
        let listen = |times: u32, known: f64| {
            (0..1_000)
                .filter(|who| rules.listens(*who, times, known))
                .count()
        };
        assert!((540..660).contains(&listen(0, 0.0)));
        assert!(listen(2, 0.0) > 850 && listen(0, 1.0) > 990);
        assert_eq!(rules.begins(0.0), 0.0);
        assert!(rules.begins(0.5) > 0.0);
        let none = QuarrelRules {
            enabled: 0.0,
            ..rules
        };
        assert_eq!(none.begins(100.0), 0.0);
    }
}
