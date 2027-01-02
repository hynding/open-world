//! What people on the same streets are to each other, and what two of them say when they meet.

use crate::mood::small_thing;
use crate::speech::news_line;
use crate::{Identity, Mood, Seen};
use ow_math::SeededRng;

/// Mixed into the numbers of two people for what they are to each other, and into those of
/// two who talk for what they say.
const TIE_SALT: u64 = 0x7469_6573;
const TALK_SALT: u64 = 0x7461_6c6b;
/// The shares of those who live next to each other, and who are at the same place every day,
/// that know each other, from 0 to 1.
const NEIGHBOURS_KNOW: f64 = 0.6;
const REGULARS_KNOW: f64 = 0.7;

/// What two people who know each other are to each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tie {
    /// They live next to each other.
    Neighbors,
    /// They are at the same place every day.
    Regulars,
    /// They work together.
    Colleagues,
    /// They are friends.
    Friends,
    /// They are out together.
    Together,
}

impl Tie {
    /// Every one there is.
    pub const ALL: [Self; 5] = [
        Self::Neighbors,
        Self::Regulars,
        Self::Colleagues,
        Self::Friends,
        Self::Together,
    ];
}

/// What may tie somebody to others.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Roots {
    /// The number they are made from.
    pub id: u64,
    /// The number of the shop where they are every day, if they have one.
    pub shop: Option<u64>,
}

/// What two people are to each other. `lives_near` says whether they set out from next to each
/// other, and `is_known` whether they know each other whatever else ties them. It is the same
/// whichever of them asks.
pub fn tie_between(one: Roots, other: Roots, lives_near: bool, is_known: bool) -> Option<Tie> {
    if one.id == other.id {
        return None;
    }
    let (first, second) = (one.id.min(other.id), one.id.max(other.id));
    let mut rng = SeededRng::new(first ^ TIE_SALT).fork(second);
    let (roll, which) = (rng.next_f64(), rng.next_f64());
    if one.shop.is_some() && one.shop == other.shop && roll < REGULARS_KNOW {
        Some(Tie::Regulars)
    } else if lives_near && roll < NEIGHBOURS_KNOW {
        Some(Tie::Neighbors)
    } else if is_known && which < 0.35 {
        Some(Tie::Colleagues)
    } else {
        is_known.then_some(Tie::Friends)
    }
}

/// One of two who talk.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Talker<'a> {
    /// Who they are.
    pub who: &'a Identity,
    /// What is on their mind, and whether they were only told of it.
    pub news: Option<(Seen, bool)>,
}

/// What two people say to each other.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SmallTalk {
    /// Each thing said, in order, and whether it is the first of the two who says it.
    pub lines: Vec<(bool, String)>,
}

/// What one of two says first to the other one, whose given name is put in, and what that one
/// answers.
fn hello_lines(tie: Tie) -> &'static [(&'static str, &'static str)] {
    match tie {
        Tie::Neighbors => &[
            ("{}, how is the garden?", "The snails love it."),
            (
                "{}, was that your music last night?",
                "Was it too loud? Sorry!",
            ),
            (
                "{}, I still have your ladder.",
                "Keep it. I'm afraid of heights.",
            ),
        ],
        Tie::Regulars => &[
            (
                "{}, they were asking where you were.",
                "I overslept, for once.",
            ),
            ("{}, the usual today?", "Always the usual."),
            ("{}, I kept your table warm.", "You are a true friend."),
        ],
        Tie::Colleagues => &[
            ("{}, not at work?", "Don't tell anybody."),
            ("{}, did you finish that thing?", "Which thing? Oh no."),
            ("{}, is the boss in a good mood?", "Is a boss ever?"),
        ],
        Tie::Friends => &[
            (
                "{}, I was just thinking of you.",
                "Only good things, I hope!",
            ),
            ("{}, it has been too long.", "Far too long. How are you?"),
            (
                "{}, you have a new haircut.",
                "You are the first to notice!",
            ),
        ],
        Tie::Together => &[
            ("Are you hungry yet, {}?", "I'm always hungry."),
            ("Which way now, {}?", "I thought you knew the way."),
            ("Look at that, {}!", "Where? Oh, I see it."),
            ("You're quiet today, {}.", "I'm listening. Go on."),
            (
                "Slow down a little, {}!",
                "You are the one who wanted exercise.",
            ),
        ],
    }
}

/// What two people talk of who have nothing new to tell.
const CHATS: [(&str, &str); 10] = [
    ("Are you coming on Saturday?", "I wouldn't miss it."),
    ("They say the rent goes up again.", "It always does."),
    (
        "Did you see the sunset yesterday?",
        "I took forty pictures of it.",
    ),
    ("How is your knee?", "It knows when rain is coming."),
    ("I'm trying to walk more.", "And? Do your feet agree?"),
    ("Have you read that book?", "I have read the back of it."),
    (
        "I saw a dolphin this week.",
        "You always see them. I never do!",
    ),
    ("We should go for a swim.", "You first. It's cold."),
    ("My cousin lives in the valley now.", "In this heat? Brave."),
    ("I have started to bake bread.", "So that was the smoke!"),
];

/// What people say to a friend who tells them how a small thing has made them feel.
fn comfort(mood: Mood, which: u64) -> &'static str {
    let lines: [&'static str; 2] = match mood {
        Mood::Merry => ["That is wonderful!", "I'm so glad for you."],
        Mood::Low => [
            "Oh no. I'm sorry to hear that.",
            "Come over tonight. I'll cook.",
        ],
        Mood::Cross => ["Some days are like that.", "I would have shouted."],
        Mood::Content | Mood::Shaken => ["Really?", "Is that so?"],
    };
    lines[(which % 2) as usize]
}

/// What people say who are told of something that has happened.
fn taken_in(news: Seen, which: u64) -> &'static str {
    let lines: [&'static str; 2] = match news {
        Seen::Harm | Seen::Hurt | Seen::Crash | Seen::Blast | Seen::Collapse => {
            ["Was anybody hurt?", "That is awful. Are you all right?"]
        }
        Seen::Theft | Seen::Quarrel => ["What is the world coming to?", "And nobody did a thing?"],
        Seen::Rescue | Seen::Gift => ["How lovely!", "That gives me hope."],
        Seen::Goal | Seen::Music | Seen::Film => ["I have to see that!", "And I missed it again."],
        Seen::Fire | Seen::Water | Seen::Helpers | Seen::TreeDown | Seen::Hail => {
            ["I wondered what was going on.", "So that was the noise."]
        }
    };
    lines[(which % 2) as usize]
}

/// What two people say to each other when they meet, in no more than so many lines. `turn` has
/// them say something else another time.
pub fn small_talk(
    (one, other): (Talker<'_>, Talker<'_>),
    tie: Tie,
    day: i64,
    turn: u64,
    most: usize,
) -> SmallTalk {
    let seed = one.who.seed ^ other.who.seed.rotate_left(17) ^ TALK_SALT;
    let mut rng = SeededRng::new(seed).fork(turn);
    let mut lines: Vec<(bool, String)> = Vec::new();
    let given = |who: &Identity| who.name.split(' ').next().unwrap_or_default().to_owned();
    let hellos = hello_lines(tie);
    if let Some((opens, answers)) = hellos.get(rng.index(hellos.len())) {
        lines.push((true, opens.replace("{}", &given(other.who))));
        lines.push((false, (*answers).to_owned()));
    }
    // What has just happened comes before everything else, and what one saw before what one was
    // told.
    let fresh = |is_first: bool, talker: &Talker<'_>| {
        let (news, _) = talker.news.filter(|(_, is_told)| !is_told)?;
        Some((is_first, news))
    };
    let which = rng.next_u64();
    if let Some((teller, news)) = fresh(true, &one).or_else(|| fresh(false, &other)) {
        lines.push((teller, news_line(news, false).to_owned()));
        lines.push((!teller, taken_in(news, which).to_owned()));
    } else {
        let things = [(true, one.who), (false, other.who)];
        let small = things
            .iter()
            .find_map(|(is_first, who)| Some((*is_first, small_thing(who, day)?)));
        if let Some((teller, (mood, thing))) = small {
            lines.push((teller, thing.to_owned()));
            lines.push((!teller, comfort(mood, which).to_owned()));
        }
    }
    if let Some((says, answers)) = CHATS.get(rng.index(CHATS.len())) {
        let first = rng.next_f64() < 0.5;
        lines.push((first, (*says).to_owned()));
        lines.push((!first, (*answers).to_owned()));
    }
    // Those who walk on together do not take their leave.
    let parts = tie != Tie::Together;
    let room = most.saturating_sub(if parts { 2 } else { 0 });
    lines.truncate(room - room % 2);
    if parts && most >= 2 {
        let byes = [
            ("Well, I have to go.", "See you around!"),
            ("Say hello at home!", "I will. Take care!"),
            ("Call me!", "I always say I will."),
        ];
        let (says, answers) = byes[(which >> 8) as usize % byes.len()];
        lines.push((true, says.to_owned()));
        lines.push((false, answers.to_owned()));
    }
    SmallTalk { lines }
}

/// What the keeper of a shop and somebody who is there every day say when they come in.
pub fn the_usual(keeper: &Identity, guest: &Identity, day: i64) -> SmallTalk {
    let given = guest.name.split(' ').next().unwrap_or_default();
    let turn = keeper
        .seed
        .wrapping_add(guest.seed)
        .wrapping_add(day as u64);
    let (says, answers) = match turn % 3 {
        0 => (format!("The usual, {given}?"), "Yes, the usual."),
        1 => (
            format!("There you are, {given}. Right on time."),
            "You know me too well.",
        ),
        _ => (
            format!("Good to see you, {given}. It's ready."),
            "What would I do without you?",
        ),
    };
    SmallTalk {
        lines: vec![(true, says), (false, answers.to_owned())],
    }
}

/// What the keeper of a shop says of somebody who is there every day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expected<'a> {
    /// They come at a time of the day, later on.
    Later(&'a str),
    /// They should be there now.
    Now,
    /// They have been there.
    Been,
}

/// What the keeper of a shop says of a guest of the given name who is there every day.
pub fn regular_line(given: &str, when: Expected<'_>) -> String {
    match when {
        Expected::Later(clock) => {
            format!("{given} comes in every day around {clock}. Never late.")
        }
        Expected::Now => format!("{given} should be here any minute. Every day, like a clock."),
        Expected::Been => format!("{given} was here today, as always."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;

    fn roots(id: u64, shop: Option<u64>) -> Roots {
        Roots { id, shop }
    }

    #[test]
    fn a_tie_holds_both_ways_and_says_what_ties() {
        let mut regulars = 0;
        for one in 0..40_u64 {
            assert_eq!(
                tie_between(roots(one, None), roots(one, None), true, true),
                None
            );
            for other in 0..one {
                for near in [false, true] {
                    for known in [false, true] {
                        let a = roots(one, Some(3));
                        let b = roots(other, Some(3 + other % 2));
                        let tie = tie_between(a, b, near, known);
                        assert_eq!(tie, tie_between(b, a, near, known));
                        assert!(tie.is_some() || !known);
                        regulars += u32::from(tie == Some(Tie::Regulars));
                        assert!(tie != Some(Tie::Neighbors) || near);
                        assert!(tie != Some(Tie::Regulars) || other % 2 == 0);
                    }
                }
            }
        }
        assert!(regulars > 500, "{regulars}");
    }

    #[test]
    fn they_take_turns_and_speak_first_of_what_has_happened() {
        let (ana, ben) = (identity(4), identity(9));
        let talker = |who, news| Talker { who, news };
        let news = Some((Seen::Crash, false));
        for turn in 0..40 {
            let talk = small_talk(
                (talker(&ana, None), talker(&ben, news)),
                Tie::Friends,
                7,
                turn,
                8,
            );
            let given = ben.name.split(' ').next().unwrap();
            assert!(talk.lines[0].1.contains(given), "{talk:?}");
            assert!(talk.lines[2].1.contains("crashed"), "{talk:?}");
            assert_eq!(talk.lines.len(), 8);
            for two in talk.lines.chunks(2) {
                assert_ne!(two[0].0, two[1].0, "{talk:?}");
            }
        }
        let short = small_talk(
            (talker(&ana, None), talker(&ben, None)),
            Tie::Together,
            7,
            1,
            2,
        );
        assert_eq!(short.lines.len(), 2);
        let first = |turn| {
            small_talk(
                (talker(&ana, None), talker(&ben, None)),
                Tie::Friends,
                7,
                turn,
                8,
            )
        };
        assert!((1..9).any(|turn| first(turn) != first(0)));
    }

    #[test]
    fn a_keeper_knows_who_comes_every_day() {
        let (keeper, guest) = (identity(2), identity(4));
        let given = guest.name.split(' ').next().unwrap();
        for day in 0..3 {
            let talk = the_usual(&keeper, &guest, day);
            assert!(talk.lines[0].1.contains(given));
        }
        assert!(regular_line("Ana", Expected::Later("8 AM")).contains("8 AM"));
    }
}
