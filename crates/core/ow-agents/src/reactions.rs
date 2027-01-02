//! What people do and say the moment something happens near them.

use crate::{Identity, Seen};
use ow_math::SeededRng;

/// Something that everybody near turns to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Event {
    /// Something blows up.
    Blast,
    /// A car runs into something.
    Crash,
    /// A building or a bridge comes down.
    Collapse,
    /// A tree falls.
    TreeFalls,
    /// Hail begins to fall.
    Hail,
    /// A player scores, or wins something.
    Goal,
    /// Somebody helps another up, or brings them to safety.
    Rescue,
    /// Somebody takes what is not theirs.
    Theft,
}

/// What somebody does with their hands for a moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gesture {
    /// Starts back with the hands up before them.
    Startle,
    /// Holds both hands over the head.
    Cover,
    /// Throws both arms up.
    Cheer,
    /// Claps.
    Clap,
    /// Points at it.
    Point,
    /// Holds both hands before the mouth.
    Gasp,
    /// Waves to somebody.
    Wave,
}

/// How somebody answers to something that happens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reaction {
    /// What they do.
    pub gesture: Gesture,
    /// How long it takes them to, in seconds.
    pub after_s: f64,
    /// How long they do, in seconds.
    pub for_s: f64,
}

impl Event {
    /// Every kind there is.
    pub const ALL: [Self; 8] = [
        Self::Blast,
        Self::Crash,
        Self::Collapse,
        Self::TreeFalls,
        Self::Hail,
        Self::Goal,
        Self::Rescue,
        Self::Theft,
    ];

    /// How far off people notice it, in metres. Hail falls on everybody.
    pub fn noticed_within_m(self) -> f64 {
        match self {
            Self::Blast => 110.0,
            Self::Crash => 45.0,
            Self::Collapse => 140.0,
            Self::TreeFalls => 40.0,
            Self::Hail => f64::INFINITY,
            Self::Goal => 26.0,
            Self::Rescue => 22.0,
            Self::Theft => 16.0,
        }
    }

    /// What people have on their mind afterwards.
    pub fn leaves(self) -> Seen {
        match self {
            Self::Blast => Seen::Blast,
            Self::Crash => Seen::Crash,
            Self::Collapse => Seen::Collapse,
            Self::TreeFalls => Seen::TreeDown,
            Self::Hail => Seen::Hail,
            Self::Goal => Seen::Goal,
            Self::Rescue => Seen::Rescue,
            Self::Theft => Seen::Theft,
        }
    }

    /// What somebody does about it, seen from so many metres off. It differs from one to the
    /// next, and nobody is as quick as their neighbour.
    pub fn reaction_of(self, person: &Identity, away_m: f64) -> Reaction {
        let mut rng = SeededRng::new(person.seed).fork(self as u64 + 1);
        let roll = rng.next_f64();
        // Whoever is near starts back, and those farther off have the time to show others.
        let is_near = away_m < self.noticed_within_m() * 0.45;
        let is_timid = person.traits.boldness < 0.45;
        let gesture = match self {
            Self::Hail => Gesture::Cover,
            Self::Blast | Self::Collapse if is_near && is_timid => Gesture::Cover,
            Self::Goal if roll < 0.5 => Gesture::Cheer,
            Self::Goal | Self::Rescue => Gesture::Clap,
            Self::Blast | Self::Crash | Self::Collapse | Self::TreeFalls if is_near => {
                if roll < 0.6 {
                    Gesture::Startle
                } else {
                    Gesture::Gasp
                }
            }
            Self::Blast | Self::Crash | Self::Collapse | Self::TreeFalls | Self::Theft => {
                if roll < 0.55 {
                    Gesture::Point
                } else {
                    Gesture::Gasp
                }
            }
        };
        let for_s = match gesture {
            Gesture::Startle => rng.range(1.4, 2.4),
            Gesture::Cover | Gesture::Gasp | Gesture::Point => rng.range(2.4, 4.5),
            Gesture::Cheer | Gesture::Clap | Gesture::Wave => rng.range(2.8, 5.0),
        };
        Reaction {
            gesture,
            after_s: rng.range(0.12, 0.75),
            for_s,
        }
    }
}

/// What somebody calls out the moment something happens.
pub fn exclaims(person: &Identity, event: Event) -> &'static str {
    let lines: [&'static str; 3] = match event {
        Event::Blast => ["What was that?", "Get down!", "Something blew up!"],
        Event::Crash => [
            "Oh no! Is everybody all right?",
            "Did you see that? Right into it!",
            "Somebody call an ambulance!",
        ],
        Event::Collapse => [
            "It's coming down!",
            "Get away from there!",
            "Was anybody in there?",
        ],
        Event::TreeFalls => [
            "Watch out, the tree!",
            "That was close!",
            "There goes the tree.",
        ],
        Event::Hail => [
            "Ouch! That's ice!",
            "Hail! Get under a roof!",
            "My poor head!",
        ],
        Event::Goal => ["Yes! What a shot!", "Well played!", "Did you see that one?"],
        Event::Rescue => [
            "That was kind of you!",
            "Good on you!",
            "People can still be good.",
        ],
        Event::Theft => [
            "Hey! That is not yours!",
            "Did you just take that?",
            "I saw that!",
        ],
    };
    lines[((person.seed >> 6) % 3) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;
    use std::collections::BTreeSet;

    #[test]
    fn people_answer_to_what_has_happened_and_not_all_alike() {
        for event in Event::ALL {
            let people = (0..300).map(identity);
            let reactions: Vec<Reaction> = people.map(|who| event.reaction_of(&who, 9.0)).collect();
            let after: BTreeSet<u64> = reactions
                .iter()
                .map(|reaction| (reaction.after_s * 1e6) as u64)
                .collect();
            assert!(after.len() > 250, "{event:?}");
            for reaction in &reactions {
                assert!((1.0..=5.0).contains(&reaction.for_s));
                let is_glad = matches!(reaction.gesture, Gesture::Cheer | Gesture::Clap);
                assert_eq!(is_glad, matches!(event, Event::Goal | Event::Rescue));
            }
        }
        let crash = |away_m| {
            let people = (0..300).map(identity);
            let points =
                |who: &Identity| Event::Crash.reaction_of(who, away_m).gesture == Gesture::Point;
            people.filter(points).count()
        };
        assert!(crash(5.0) == 0 && crash(40.0) > 100);
    }

    #[test]
    fn everybody_has_something_to_call_out() {
        let mut all = BTreeSet::new();
        for event in Event::ALL {
            all.extend((0..400).map(|seed| exclaims(&identity(seed << 6), event)));
        }
        assert_eq!(all.len(), Event::ALL.len() * 3);
    }
}
