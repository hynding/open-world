//! What people say. These are the scripted lines; a dialogue adapter may
//! offer better ones and falls back to these.

use crate::Identity;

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
    /// An answer to "how are you?".
    HowAreYou,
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
fn distance_words(distance_m: f64) -> String {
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
                pick(&["Oh, it's you. Good.", "You again. That's all right."])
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
                format!("One {item}. Thank you, enjoy!")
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
    fn distances_are_said_roundly() {
        assert_eq!(distance_words(4.0), "10 metres");
        assert_eq!(distance_words(57.0), "60 metres");
        assert_eq!(distance_words(420.0), "about 400 metres");
        assert_eq!(distance_words(1_240.0), "about 1.2 kilometres");
        assert_eq!(distance_words(7_800.0), "about 8 kilometres");
    }
}
