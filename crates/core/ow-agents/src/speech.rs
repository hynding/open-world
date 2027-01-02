//! What people say. These are the scripted lines; a dialogue adapter may
//! offer better ones and falls back to these.

use crate::daily::workplace_words;
use crate::mood::mood_line;
use crate::{Activity, Deed, Identity, Mood, Occupation, Recall, Seen};

/// What a line is about.
#[derive(Debug, Clone, PartialEq)]
pub enum Topic<'a> {
    /// The first thing said to a stranger who walks up.
    Greeting,
    /// The first thing said to someone who has done them harm.
    WaryGreeting,
    /// The first thing said to a friend.
    FriendGreeting,
    /// What someone who wants nothing to do with a player says to anything
    /// they ask.
    Refusal,
    /// The first thing said to somebody who walks up, as the day goes: what hour it is, whether
    /// it rains, and how they feel.
    GreetingNow {
        /// The hour of the day.
        hour: f64,
        /// Whether it is wet out.
        is_wet: bool,
        /// How they feel.
        mood: Mood,
        /// A number that has them say it in another way.
        turn: u64,
    },
    /// The first thing said to somebody they have met before.
    GreetingAgain(Recall),
    /// An answer to "how are you?".
    HowAreYou,
    /// The same of somebody who feels one way or another.
    Feeling(Mood),
    /// What they are out for, or what has just happened near them: what somebody adds to
    /// how they are.
    MyDay {
        /// What the hour has them doing.
        activity: Activity,
        /// What they have on their mind, and whether they were only told of it.
        news: Option<(Seen, bool)>,
        /// Whether they carry something they have just bought.
        has_shopped: bool,
    },
    /// Where something is: what it is called, the compass direction to it
    /// in radians clockwise from north, and how far in metres.
    Directions {
        /// The name of the place.
        name: &'a str,
        /// The compass direction to it, in radians clockwise from north.
        bearing_rad: f64,
        /// How far it is, in metres.
        distance_m: f64,
    },
    /// Asked the way, and knowing of nowhere to send them.
    NoDirections,
    /// The last thing said.
    Farewell,
    /// A shopkeeper to a customer at the counter of the named shop.
    Welcome {
        /// The name of the shop.
        shop: &'a str,
    },
    /// A shopkeeper after a sale of the named thing.
    Sold {
        /// The name of what was sold.
        item: &'a str,
    },
    /// A shopkeeper when the customer cannot pay or carry it.
    CannotSell {
        /// Why not, as a phrase that follows "Sorry,".
        reason: &'a str,
    },
}

/// The words for a compass direction, such as `north-east`.
pub fn compass_words(bearing_rad: f64) -> &'static str {
    const WORDS: [&str; 8] = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    let turn = bearing_rad.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU;
    WORDS[((turn * 8.0).round() as usize) % 8]
}

/// A distance as people say it: `50 metres`, `about 400 metres`,
/// `about 2 kilometres`.
pub(crate) fn distance_words(distance_m: f64) -> String {
    if distance_m < 100.0 {
        format!("{} metres", ((distance_m / 10.0).round() * 10.0).max(10.0))
    } else if distance_m < 950.0 {
        format!("about {} metres", (distance_m / 50.0).round() * 50.0)
    } else {
        let km = distance_m / 1_000.0;
        if km < 3.0 {
            format!("about {km:.1} kilometres")
        } else {
            format!("about {km:.0} kilometres")
        }
    }
}

/// What somebody says of what they saw, or were told of.
pub(crate) fn news_line(news: Seen, is_told: bool) -> &'static str {
    match (news, is_told) {
        (Seen::Harm, false) => "Somebody was attacked right in front of me!",
        (Seen::Harm, true) => "I hear somebody was attacked near here. Be careful.",
        (Seen::Fire, false) => "There's a fire over there!",
        (Seen::Fire, true) => "They say something is burning near here.",
        (Seen::Water, false) => "Did you see all that water in the street?",
        (Seen::Water, true) => "I hear a street near here is under water.",
        (Seen::Hurt, false) => "Somebody is hurt back there. I hope they are all right.",
        (Seen::Hurt, true) => "I hear somebody was hurt near here.",
        (Seen::Helpers, false) => "Did you see the flashing lights?",
        (Seen::Helpers, true) => "They say there are flashing lights down the street.",
        (Seen::Music, false) => "I've just been listening to some music. You should go.",
        (Seen::Music, true) => "They say there is music down the street.",
        (Seen::Quarrel, false) => "Two people were shouting at each other back there.",
        (Seen::Quarrel, true) => "I hear two people had a fight in the street.",
        (Seen::Film, false) => "They are shooting a film back there!",
        (Seen::Film, true) => "I hear they are shooting a film near here.",
        (Seen::Crash, false) => "A car crashed right back there. My heart is still racing.",
        (Seen::Crash, true) => "I hear there was a crash near here.",
        (Seen::Blast, false) => "Something blew up! I thought that was it.",
        (Seen::Blast, true) => "They say something blew up near here.",
        (Seen::Collapse, false) => "It just came down! I saw it fall.",
        (Seen::Collapse, true) => "I hear something big came down near here.",
        (Seen::TreeDown, false) => "A tree nearly fell on me!",
        (Seen::TreeDown, true) => "They say a tree came down near here.",
        (Seen::Hail, false) => "I still have ice in my collar.",
        (Seen::Hail, true) => "I hear it hailed here.",
        (Seen::Goal, false) => "What a shot that was! Did you see it?",
        (Seen::Goal, true) => "They say there is a good game on.",
        (Seen::Rescue, false) => "Somebody helped a stranger back there. That made my day.",
        (Seen::Rescue, true) => "I hear somebody was helped in the street. Good.",
        (Seen::Theft, false) => "Somebody was stealing, right before my eyes!",
        (Seen::Theft, true) => "I hear there is a thief about. Mind your bag.",
        (Seen::Gift, false) => "Somebody was very kind to me today.",
        (Seen::Gift, true) => "I hear people are being kind today. Imagine.",
    }
}

/// What somebody says they are out for.
fn day_line(person: &Identity, activity: Activity) -> String {
    let which = |lines: [&str; 2]| lines[((person.seed >> 8) % 2) as usize].to_owned();
    match (activity, person.occupation) {
        (Activity::Commute, occupation) => {
            format!("I'm on my way to {}.", workplace_words(occupation))
        }
        (Activity::Errand, Occupation::Visitor) => which([
            "I'm looking for a present to take home.",
            "I'm just seeing the town.",
        ]),
        (Activity::Errand, _) => which([
            "I'm out to get something to eat.",
            "I have some shopping to do.",
        ]),
        (Activity::Leisure, Occupation::Visitor) => {
            which(["I'm here on vacation.", "I'm going to see the ocean."])
        }
        (Activity::Leisure, _) => which([
            "I'm just out for a walk.",
            "I'm on my way to see some friends.",
        ]),
        (Activity::Work, _) => which(["I'm on my break.", "I should be back at work by now."]),
        (Activity::Home, _) => which(["I needed some fresh air.", "I'm on my way home."]),
        (Activity::Sleep, _) => which(["I couldn't sleep.", "It's late. I should be in bed."]),
    }
}

/// What somebody says first to whom they have met before.
fn greeting_again(person: &Identity, recall: &Recall) -> &'static str {
    let warm = person.traits.friendliness > 0.5;
    let turn = person.seed.wrapping_add(u64::from(recall.times));
    let of = |lines: [&'static str; 2]| lines[(turn % 2) as usize];
    // What was done to them is what they think of first, and every other time after that.
    let deed = recall
        .deed
        .filter(|_| recall.times < 2 || turn.is_multiple_of(2));
    match (deed, recall.days_ago) {
        (Some(Deed::Harmed), _) => of([
            "You are the one who knocked me down. I have not forgotten.",
            "I know you. I still have the bruise.",
        ]),
        (Some(Deed::Held), _) => "You grabbed me the other day. Hands off this time.",
        (Some(Deed::Saw), _) => "I saw what you did to that poor soul.",
        (Some(Deed::Helped), 0) => of([
            "My helper! I am still on my feet, thanks to you.",
            "You again! Thank you for earlier.",
        ]),
        (Some(Deed::Helped), _) => "You helped me up that day. I tell everybody about it.",
        (Some(Deed::Served), 0) => "You again! Thank you for before.",
        (Some(Deed::Served), _) => "It's you! You did me a good turn, remember?",
        (Some(Deed::Talked) | None, _) if recall.times >= 5 => of([
            "There you are! I was wondering when you would come by.",
            "My favorite stranger! Well, not a stranger any more.",
        ]),
        (Some(Deed::Talked) | None, 0) if warm => {
            of(["Hello again!", "We keep running into each other!"])
        }
        (Some(Deed::Talked) | None, 0) => of(["You again?", "Back already?"]),
        (Some(Deed::Talked) | None, 1) if warm => "Hello again! We talked yesterday.",
        (Some(Deed::Talked) | None, 1) => "You were here yesterday too.",
        (Some(Deed::Talked) | None, 2..=13) if warm => {
            "Good to see you again! It has been a few days."
        }
        (Some(Deed::Talked) | None, 2..=13) => "I know your face from somewhere.",
        (Some(Deed::Talked) | None, _) if warm => "Is that you? I have not seen you in ages!",
        (Some(Deed::Talked) | None, _) => "Have we met? It was a while ago.",
    }
}

/// What somebody says first, by how they feel and what the sky is like.
fn greeting_now(
    person: &Identity,
    (hour, is_wet): (f64, bool),
    mood: Mood,
    turn: u64,
) -> &'static str {
    let warm = person.traits.friendliness;
    let of = |lines: &[&'static str]| {
        let which = person.seed.wrapping_add(turn) % lines.len().max(1) as u64;
        lines.get(which as usize).copied().unwrap_or("Hello.")
    };
    let by_the_hour = match hour.rem_euclid(24.0) {
        hour if (4.0..11.0).contains(&hour) => "Good morning!",
        hour if (11.0..18.0).contains(&hour) => "Good day to you!",
        _ => "Good evening!",
    };
    match mood {
        Mood::Shaken => of(&["Oh! You gave me a start.", "Sorry, I'm a little shaken."]),
        Mood::Cross if warm < 0.66 => of(&["What now?", "Make it quick, please."]),
        Mood::Low => of(&["Oh, hello. I was miles away.", "Hello."]),
        _ if warm <= 0.33 => of(&["Yes?", "What is it?", "Hm?"]),
        _ if is_wet => of(&["Hello! What weather!", "Hi! Come under here a moment."]),
        Mood::Merry => of(&["Hello! Isn't it a great day?", "Hi there, friend!"]),
        _ if warm > 0.66 => of(&[
            by_the_hour,
            "Hi there! Lovely day, isn't it?",
            "Hello! How's it going?",
            "Hey! Good to see a friendly face.",
        ]),
        _ => of(&[by_the_hour, "Hello.", "Hi."]),
    }
}

/// The scripted line a person says about a topic. Warm people say more
/// and say it kindly; the same person always says the same thing.
pub fn say(person: &Identity, topic: &Topic<'_>) -> String {
    let warm = person.traits.friendliness;
    // One of a few ways of saying it, fixed for this person.
    let pick = |lines: &[&str]| lines[(person.seed % lines.len() as u64) as usize].to_owned();
    match topic {
        Topic::Greeting => {
            if warm > 0.66 {
                pick(&[
                    "Hi there! Lovely day, isn't it?",
                    "Hello! How's it going?",
                    "Hey! Good to see a friendly face.",
                ])
            } else if warm > 0.33 {
                pick(&["Hello.", "Hi.", "Morning. Or whatever it is by now."])
            } else {
                pick(&["Yes?", "What is it?", "Hm?"])
            }
        }
        Topic::GreetingNow {
            hour,
            is_wet,
            mood,
            turn,
        } => greeting_now(person, (*hour, *is_wet), *mood, *turn).to_owned(),
        Topic::GreetingAgain(recall) => greeting_again(person, recall).to_owned(),
        Topic::Feeling(mood) => {
            mood_line(person, *mood).map_or_else(|| say(person, &Topic::HowAreYou), str::to_owned)
        }
        Topic::WaryGreeting => {
            if warm > 0.5 {
                pick(&[
                    "Oh. It's you. Please keep your distance.",
                    "I remember you. Let's not do that again.",
                ])
            } else {
                pick(&["You again. Stay back.", "Not you."])
            }
        }
        Topic::FriendGreeting => {
            if warm > 0.5 {
                pick(&[
                    "Hello again! I haven't forgotten what you did for me.",
                    "There you are! Good to see you.",
                ])
            } else {
                pick(&["Oh, it's you. Good.", "Good to see you again."])
            }
        }
        Topic::Refusal => pick(&["Not after last time.", "I'd rather not.", "Leave me be."]),
        Topic::HowAreYou => {
            if warm > 0.66 {
                pick(&[
                    "Can't complain. The sea air does me good.",
                    "Really well, thanks for asking!",
                    "Good! Busy, but good.",
                ])
            } else if warm > 0.33 {
                pick(&["Fine, thanks.", "Not bad.", "Getting by."])
            } else {
                pick(&["Busy.", "I've had better days.", "Why do you ask?"])
            }
        }
        Topic::MyDay {
            activity,
            news,
            has_shopped,
        } => match news {
            Some((news, is_told)) => news_line(*news, *is_told).to_owned(),
            None if *has_shopped => "I've just been shopping.".to_owned(),
            None => day_line(person, *activity),
        },
        Topic::Directions {
            name,
            bearing_rad,
            distance_m,
        } => {
            let way = compass_words(*bearing_rad);
            let far = distance_words(*distance_m);
            if warm > 0.5 {
                format!("Try {name}. It's {far} {way} of here. You can't miss it.")
            } else {
                format!("{name}. {far}, {way}.")
            }
        }
        Topic::NoDirections => {
            if warm > 0.5 {
                "Sorry, I can't think of anywhere near here.".to_owned()
            } else {
                "No idea.".to_owned()
            }
        }
        Topic::Farewell => {
            if warm > 0.66 {
                pick(&["Take care!", "See you around!", "Have a good one!"])
            } else if warm > 0.33 {
                pick(&["Bye.", "See you."])
            } else {
                pick(&["Right.", "Bye."])
            }
        }
        Topic::Welcome { shop } => {
            if warm > 0.5 {
                format!("Welcome to {shop}! What can I get you?")
            } else {
                format!("{shop}. What do you need?")
            }
        }
        Topic::Sold { item } => {
            if warm > 0.5 {
                format!("{item}. Thank you, enjoy!")
            } else {
                format!("{item}. There you go.")
            }
        }
        Topic::CannotSell { reason } => format!("Sorry, {reason}."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;
    use std::f64::consts::PI;

    #[test]
    fn compass_directions_have_words() {
        assert_eq!(compass_words(0.0), "north");
        assert_eq!(compass_words(PI / 4.0), "north-east");
        assert_eq!(compass_words(-PI / 2.0), "west");
        assert_eq!(compass_words(PI * 2.0 - 0.01), "north");
        assert_eq!(compass_words(PI), "south");
    }

    #[test]
    fn people_speak_in_character_and_always_the_same() {
        let people: Vec<_> = (0..200).map(identity).collect();
        let warm = people.iter().find(|p| p.traits.friendliness > 0.8).unwrap();
        let cold = people.iter().find(|p| p.traits.friendliness < 0.2).unwrap();
        assert_eq!(say(warm, &Topic::Greeting), say(warm, &Topic::Greeting));
        assert!(say(warm, &Topic::Greeting).len() > say(cold, &Topic::Greeting).len());
        let directions = Topic::Directions {
            name: "Blue Wave Coffee",
            bearing_rad: PI / 2.0,
            distance_m: 420.0,
        };
        let line = say(warm, &directions);
        assert!(
            line.contains("Blue Wave Coffee") && line.contains("about 400 metres east"),
            "{line}"
        );
        assert_eq!(
            say(cold, &directions),
            "Blue Wave Coffee. about 400 metres, east."
        );
        assert_eq!(
            say(
                cold,
                &Topic::CannotSell {
                    reason: "that is more than you can carry"
                }
            ),
            "Sorry, that is more than you can carry."
        );
        // Every topic gives every person something to say.
        for person in &people {
            for topic in [
                Topic::Greeting,
                Topic::HowAreYou,
                Topic::NoDirections,
                Topic::Farewell,
                Topic::Welcome { shop: "Shop" },
                Topic::Sold { item: "thing" },
            ] {
                assert!(!say(person, &topic).is_empty());
            }
        }
    }

    #[test]
    fn people_speak_of_their_day_and_first_of_what_has_happened() {
        let day = |person: &Identity, activity, news, has_shopped| {
            let topic = Topic::MyDay {
                activity,
                news,
                has_shopped,
            };
            say(person, &topic)
        };
        for seed in 0..200 {
            let person = identity(seed);
            let lines = [
                day(&person, Activity::Commute, None, false),
                day(&person, Activity::Leisure, None, false),
                day(&person, Activity::Commute, None, true),
                day(&person, Activity::Commute, Some((Seen::Fire, false)), true),
                day(&person, Activity::Commute, Some((Seen::Fire, true)), true),
            ];
            for (number, line) in lines.iter().enumerate() {
                assert!(
                    !line.is_empty() && !lines[..number].contains(line),
                    "{line}"
                );
            }
            if person.occupation == Occupation::Student {
                assert!(lines[0].contains("class"), "{}", lines[0]);
            }
        }
    }

    #[test]
    fn distances_are_said_roundly() {
        assert_eq!(distance_words(4.0), "10 metres");
        assert_eq!(distance_words(57.0), "60 metres");
        assert_eq!(distance_words(420.0), "about 400 metres");
        assert_eq!(distance_words(1_240.0), "about 1.2 kilometres");
        assert_eq!(distance_words(7_800.0), "about 8 kilometres");
    }
}
