//! How people feel, and why: by what has just happened to them, or else by some small thing of
//! their day.

use crate::{Identity, Seen};
use ow_math::SeededRng;

/// Mixed into the number of a person for how a day of theirs goes.
const DAY_SALT: u64 = 0x6d6f_6f64;
/// The share of their days on which something small colours how somebody feels, from 0 to 1.
const COLOURED_DAYS: f64 = 0.55;
/// Whoever is less bold than this, from 0 to 1, is shaken by what they are only told of.
const SHAKEN_BY_WORD_BELOW: f64 = 0.3;

/// How somebody feels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Mood {
    /// Glad about something.
    Merry,
    /// As on any day.
    #[default]
    Content,
    /// Sad or tired.
    Low,
    /// Frightened by something that has happened.
    Shaken,
    /// Annoyed.
    Cross,
}

impl Mood {
    /// Every one there is.
    pub const ALL: [Self; 5] = [
        Self::Merry,
        Self::Content,
        Self::Low,
        Self::Shaken,
        Self::Cross,
    ];

    /// How many times as fast as usual somebody walks who feels so.
    pub fn pace_times(self) -> f64 {
        match self {
            Self::Merry => 1.06,
            Self::Content => 1.0,
            Self::Low => 0.84,
            Self::Shaken => 1.12,
            Self::Cross => 1.18,
        }
    }

    /// How somebody feels about something they have seen or were told of, if it matters to
    /// how they feel.
    pub fn from_news(person: &Identity, news: Seen, is_told: bool) -> Option<Self> {
        let mood = match news {
            Seen::Harm | Seen::Hurt | Seen::Crash | Seen::Blast | Seen::Collapse | Seen::Theft => {
                Self::Shaken
            }
            Seen::Rescue | Seen::Goal | Seen::Gift | Seen::Music => Self::Merry,
            Seen::Hail => Self::Cross,
            Seen::Fire
            | Seen::Water
            | Seen::Helpers
            | Seen::Film
            | Seen::Quarrel
            | Seen::TreeDown => return None,
        };
        let is_shaken = mood == Self::Shaken;
        let is_moved = !is_told || is_shaken && person.traits.boldness < SHAKEN_BY_WORD_BELOW;
        is_moved.then_some(mood)
    }

    /// How somebody feels now, by what is on their mind, if anything is, or else by their day.
    pub fn of(person: &Identity, day: i64, news: Option<(Seen, bool)>) -> Self {
        let moved = news.and_then(|(news, is_told)| Self::from_news(person, news, is_told));
        let of_the_day = || small_thing(person, day).map(|(mood, _)| mood);
        moved.or_else(of_the_day).unwrap_or_default()
    }
}

/// What has made somebody's day what it is, how it has them feel and how they tell it: nothing
/// on many days. `day` is counted from any day.
pub fn small_thing(person: &Identity, day: i64) -> Option<(Mood, &'static str)> {
    const THINGS: [(Mood, &str); 18] = [
        (Mood::Merry, "My team won last night!"),
        (Mood::Merry, "My sister is coming to stay with me."),
        (Mood::Merry, "I found the keys I lost a week ago."),
        (Mood::Merry, "Somebody paid for my coffee this morning."),
        (Mood::Merry, "I fixed my bicycle all by myself."),
        (Mood::Merry, "My plants have started to flower."),
        (Mood::Merry, "I have tickets for the concert."),
        (Mood::Low, "I hardly slept last night."),
        (Mood::Low, "My best friend is moving away."),
        (Mood::Low, "I miss my old dog."),
        (Mood::Low, "I broke my favorite cup."),
        (Mood::Low, "My back hurts when I get up."),
        (Mood::Cross, "My neighbor drilled holes all morning."),
        (Mood::Cross, "The bus left right in front of me."),
        (Mood::Cross, "My phone fell in the sink."),
        (Mood::Cross, "I stepped in something, and it was not mud."),
        (Mood::Cross, "They got my order wrong twice."),
        (Mood::Cross, "I have lost my glasses again."),
    ];
    let mut rng = SeededRng::new(person.seed ^ DAY_SALT).fork(day as u64);
    if rng.next_f64() >= COLOURED_DAYS {
        return None;
    }
    THINGS.get(rng.index(THINGS.len())).copied()
}

/// What somebody says to "how are you?" who feels so. Nothing of those who feel as always: they
/// say what they always do.
pub(crate) fn mood_line(person: &Identity, mood: Mood) -> Option<&'static str> {
    let lines: [&'static str; 2] = match mood {
        Mood::Content => return None,
        Mood::Merry => ["Never better!", "I could sing today."],
        Mood::Low => ["Oh, so-so.", "It has been a long day."],
        Mood::Shaken => ["My hands are still shaking.", "Not so good, after that."],
        Mood::Cross => ["Don't ask.", "Annoyed, if you want to know."],
    };
    Some(lines[((person.seed >> 4) % 2) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;

    #[test]
    fn what_has_happened_counts_for_more_than_the_day() {
        for seed in 0..200 {
            let person = identity(seed);
            let of = |news| Mood::of(&person, 9, news);
            assert_eq!(of(Some((Seen::Crash, false))), Mood::Shaken);
            assert_eq!(of(Some((Seen::Gift, false))), Mood::Merry);
            // Flashing lights leave everybody as they were.
            assert_eq!(of(Some((Seen::Helpers, false))), of(None));
            assert_eq!(of(None), of(None));
        }
    }

    #[test]
    fn days_differ_and_most_people_are_much_as_always() {
        let (mut content, mut changes) = (0, 0);
        for seed in 0..1_000 {
            let person = identity(seed);
            let mood = Mood::of(&person, 20_000, None);
            content += u32::from(mood == Mood::Content);
            changes += u32::from(mood != Mood::of(&person, 20_001, None));
            assert!((0.8..1.2).contains(&mood.pace_times()));
        }
        assert!((380..520).contains(&content), "{content}");
        assert!(changes > 400, "{changes}");
    }
}
