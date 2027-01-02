//! What people answer to what they are asked: about themselves, the weather, what goes on near
//! by and whoever asks. What they say fits who they are and what they were told of the world.

use crate::speech::distance_words;
use crate::{Identity, Occupation, Stance, compass_words};

/// What the weather does in the hours to come, as people speak of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Outlook<'a> {
    /// It rains and will not stop.
    StaysWet,
    /// It rains until a time of the day.
    DriesUp(&'a str),
    /// Rain comes at a time of the day.
    RainComes(&'a str),
    /// There is a storm.
    Storm,
    /// There is fog, or cloud low over the coast, until a time of the day.
    Lifts(&'a str),
    /// There is fog, or cloud low over the coast, all day.
    Fog,
    /// It is much too hot.
    Hot,
    /// A hot wind blows off the desert.
    HotWind,
    /// The sky is grey, and it stays dry.
    Grey,
    /// It is fine, by day.
    Fine,
    /// It is fine, at night.
    FineNight,
}

/// Something that goes on near by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Happening {
    /// Something burns.
    Fire,
    /// Somebody lies hurt.
    Hurt,
    /// Water shoots up out of the ground.
    Water,
    /// The police, the fire brigade or an ambulance are there.
    Helpers,
    /// The power is out.
    PowerOut,
    /// A parade goes through the streets.
    Parade,
    /// People march through the streets for something.
    March,
    /// Aeroplanes fly figures over the beach.
    AirShow,
    /// There are fireworks.
    Fireworks,
    /// A band plays.
    Band,
    /// A film is shot.
    Film,
    /// A market is on.
    Market,
    /// Somebody plays the guitar in the street.
    Guitar,
    /// An ice cream truck sells.
    IceCream,
}

/// What somebody makes of whoever asks them, as they stand there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Impression {
    /// Whether they have met before.
    pub is_known: bool,
    /// What they remember of them.
    pub stance: Stance,
    /// Whether the police look for them.
    pub is_wanted: bool,
    /// Whether they are badly hurt.
    pub is_hurt: bool,
    /// Whether a skunk got them.
    pub smells: bool,
}

/// What somebody is asked, with what they know of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Answer<'a> {
    /// What they are called.
    Name,
    /// What they do.
    Work,
    /// Whether they live near by.
    Home,
    /// What they think of whoever asks.
    You(Impression),
    /// What the weather will do.
    Weather(Outlook<'a>),
    /// What goes on, and the compass direction to it in radians and how far it is in metres,
    /// if it is not everywhere.
    Happening(Happening, Option<(f64, f64)>),
    /// That nothing goes on.
    NothingNew,
    /// Somewhere worth going, the compass direction to it in radians and how far it is in
    /// metres.
    Outing {
        /// What it is called.
        name: &'a str,
        /// The compass direction to it, in radians clockwise from north.
        bearing_rad: f64,
        /// How far it is, in metres.
        distance_m: f64,
    },
    /// That they know of nothing to do.
    NoOuting,
    /// The time of the day.
    Time(&'a str),
    /// The times of the next high and low water.
    Tides {
        /// When the sea is highest.
        high: &'a str,
        /// When it is lowest.
        low: &'a str,
    },
    /// The time of the next sunset.
    Sunset(&'a str),
    /// Work: they have some, if that is asked for by its line.
    ForWork,
    /// A joke.
    Joke,
    /// What they say to thanks.
    Welcome,
    /// What they say to somebody who is sorry.
    Forgiven,
    /// What they say to rude words.
    Rebuke,
    /// What they can be asked.
    Help,
    /// That they do not understand.
    Puzzled,
    /// That they do not know.
    Unknown,
    /// What comes before an answer they have just given.
    SaidBefore,
    /// What they say when somebody turns to something else.
    AnythingElse,
}

/// The least and the most years somebody has lived where they live.
const YEARS_HERE: (u64, u64) = (2, 30);
/// The age people have grown up by, in years.
const GROWN_UP: u64 = 18;

fn work_lines(occupation: Occupation) -> [&'static str; 3] {
    match occupation {
        Occupation::Office => [
            "I work in an office. Mostly I write letters.",
            "I do the books for a small firm.",
            "I draw plans for kitchens. Nobody ever likes the first one.",
        ],
        Occupation::ShopStaff => [
            "I work in a shop. My feet hurt every evening.",
            "I make coffee. Hundreds of cups a day.",
            "I wait tables. People tip better when the sun is out.",
        ],
        Occupation::Student => [
            "I'm a student. I should be reading right now.",
            "I study the sea. You would not believe what lives out there.",
            "I'm at college, and I fix bicycles on the side.",
        ],
        Occupation::Retired => [
            "I'm retired. I was a teacher for thirty years.",
            "Nothing at all, and it is wonderful. I drove a bus before.",
            "I'm retired. I used to be a nurse.",
        ],
        Occupation::Visitor => [
            "I'm on vacation. Please do not talk to me about work.",
            "At home I'm a baker. Here I only eat.",
            "I repair clocks, far away from here.",
        ],
        Occupation::Outdoor => [
            "I look after gardens. The hedges never stop growing.",
            "I build houses. That is hard work in this sun.",
            "I bring parcels to people. I know every door here.",
        ],
    }
}

fn home_line(person: &Identity, cold: bool) -> String {
    let years = YEARS_HERE.0 + (person.seed >> 5) % (YEARS_HERE.1 - YEARS_HERE.0 + 1);
    let most = u64::from(person.age).saturating_sub(GROWN_UP).max(1);
    match person.occupation {
        Occupation::Visitor => "No, I'm only visiting. I would love to stay.".to_owned(),
        _ if cold => "Somewhere near. Why?".to_owned(),
        Occupation::Student => "I share a flat with three others. It is loud.".to_owned(),
        // Some are from here and some come in for the day.
        _ if (person.seed >> 13).is_multiple_of(4) => {
            "No, I could never pay the rent here. I come in by bus.".to_owned()
        }
        _ if (person.seed >> 13) % 4 == 1 => "All my life. I was born here.".to_owned(),
        _ if years.min(most) == 1 => "Yes, for a year now.".to_owned(),
        _ => format!("Yes, for {} years now.", years.min(most)),
    }
}

fn you_line(warm: bool, turn: usize, seen: Impression) -> &'static str {
    let of = |lines: [&'static str; 2]| lines[turn % 2];
    match seen {
        Impression { is_hurt: true, .. } => of([
            "You are hurt! You should see a doctor.",
            "You look terrible. Go and see a doctor.",
        ]),
        Impression { smells: true, .. } => of([
            "You smell of skunk. The sea is that way.",
            "What is that smell? Is that you?",
        ]),
        Impression {
            is_wanted: true, ..
        } => of([
            "I think the police are looking for you.",
            "I do not want any trouble with the police.",
        ]),
        Impression {
            stance: Stance::Friend,
            ..
        } => of([
            "You are a friend. I will not forget it.",
            "I tell everybody about you. Only good things.",
        ]),
        Impression {
            stance: Stance::Wary,
            ..
        } => "I remember what you did.",
        Impression { is_known: true, .. } if warm => of([
            "We have talked before. I like that about you.",
            "I'm beginning to know you. You seem all right.",
        ]),
        Impression { is_known: true, .. } => of(["I have seen you around.", "You turn up a lot."]),
        _ if warm => of([
            "We have never met, but you seem nice.",
            "I like people who stop and talk.",
        ]),
        _ => of(["I don't know you.", "You ask a lot of questions."]),
    }
}

fn weather_line(warm: bool, outlook: Outlook<'_>) -> String {
    match outlook {
        Outlook::StaysWet if warm => "This rain is not going anywhere today.".to_owned(),
        Outlook::StaysWet => "Wet. And it stays wet.".to_owned(),
        Outlook::DriesUp(clock) => format!("The rain should stop by {clock}."),
        Outlook::RainComes(clock) if warm => {
            format!("Take a coat with you. The rain comes around {clock}.")
        }
        Outlook::RainComes(clock) => format!("Rain, around {clock}."),
        Outlook::Storm => "This is a real storm. I would stay indoors.".to_owned(),
        Outlook::Lifts(clock) => format!("This grey should be gone by {clock}."),
        Outlook::Fog => "The fog stays all day, I think.".to_owned(),
        Outlook::Hot => "It is far too hot. Drink plenty of water.".to_owned(),
        Outlook::HotWind => "That is the hot wind from the desert. Mind any fire.".to_owned(),
        Outlook::Grey => "Grey, but it should stay dry.".to_owned(),
        Outlook::Fine if warm => "It stays fine. A good day for the beach!".to_owned(),
        Outlook::Fine => "It stays dry.".to_owned(),
        Outlook::FineNight => "It stays dry tonight.".to_owned(),
    }
}

fn happening_line(what: Happening) -> &'static str {
    match what {
        Happening::Fire => "Something is on fire!",
        Happening::Hurt => "Somebody is lying there hurt.",
        Happening::Water => "Water is shooting up out of the street.",
        Happening::Helpers => "I saw flashing lights.",
        Happening::PowerOut => "The power is out. Nothing works.",
        Happening::Parade => "There is a parade today!",
        Happening::March => "People are marching through the streets today.",
        Happening::AirShow => "There is an air show at the beach. Look up!",
        Happening::Fireworks => "There are fireworks. Look at the sky!",
        Happening::Band => "A band is playing.",
        Happening::Film => "They are shooting a film.",
        Happening::Market => "The market is on today.",
        Happening::Guitar => "Somebody is playing the guitar in the street.",
        Happening::IceCream => "The ice cream truck is here.",
    }
}

/// What somebody answers. The same person always answers the same thing in the same way.
pub fn answer(person: &Identity, asked: &Answer<'_>) -> String {
    let warmth = person.traits.friendliness;
    let (warm, cold) = (warmth > 0.5, warmth < 0.25);
    // Not from the numbers that say how they greet, or two who greet alike would be alike.
    let turn = (person.seed >> 17) as usize;
    let one_of = |lines: &[&str]| lines[turn % lines.len()].to_owned();
    match *asked {
        Answer::Name => {
            let (given, _) = person.name.split_once(' ').unwrap_or((&person.name, ""));
            if cold {
                format!("{given}.")
            } else {
                format!("My name is {given}. Nice to meet you.")
            }
        }
        Answer::Work => one_of(&work_lines(person.occupation)),
        Answer::Home => home_line(person, cold),
        Answer::You(seen) => you_line(warm, turn, seen).to_owned(),
        Answer::Weather(outlook) => weather_line(warm, outlook),
        Answer::Happening(what, way) => {
            let line = happening_line(what);
            match way {
                Some((bearing_rad, distance_m)) => format!(
                    "{line} It's {} {} of here.",
                    distance_words(distance_m),
                    compass_words(bearing_rad)
                ),
                None => line.to_owned(),
            }
        }
        Answer::NothingNew if warm => one_of(&[
            "Nothing much. That is how I like it.",
            "It is quiet today. Enjoy it!",
            "I have not heard a thing.",
        ]),
        Answer::NothingNew => one_of(&["Nothing.", "Not much."]),
        Answer::Outing {
            name,
            bearing_rad,
            distance_m,
        } => {
            let line = if warm {
                format!("Have you been to {name}?")
            } else {
                format!("People go to {name}.")
            };
            format!(
                "{line} It's {} {} of here.",
                distance_words(distance_m),
                compass_words(bearing_rad)
            )
        }
        Answer::NoOuting => one_of(&[
            "Sit down somewhere and watch the people go by.",
            "Go for a walk. That is what I do.",
        ]),
        Answer::Time(clock) => format!("It is {clock} now."),
        Answer::Tides { high, low } => {
            format!("High tide is at {high}. Low tide is at {low}.")
        }
        Answer::Sunset(clock) => format!("The sun sets at {clock}."),
        Answer::ForWork => "There may be some. Ask me about work from the list.".to_owned(),
        Answer::Joke if cold => "Do I look like a clown?".to_owned(),
        Answer::Joke => one_of(&[
            "Why don't crabs share? They are shellfish.",
            "What did the sea say to the beach? Nothing. It just waved.",
            "I told my dog a joke. He had heard it.",
        ]),
        Answer::Welcome => one_of(if cold {
            &["Fine."]
        } else {
            &["You're welcome.", "Any time."]
        }),
        Answer::Forgiven => one_of(if cold {
            &["We'll see."]
        } else {
            &["That's all right.", "Don't worry about it."]
        }),
        Answer::Rebuke => one_of(if warm {
            &["There is no need for that.", "Well! Who has upset you?"]
        } else {
            &["Say that again and I'm gone.", "Charming."]
        }),
        Answer::Help => "Ask me the way, about the weather, or what there is to do.".to_owned(),
        Answer::Puzzled => one_of(if warm {
            &[
                "Sorry, I don't follow. Can you say it another way?",
                "I'm not sure what you mean.",
            ]
        } else {
            &["What?", "No idea what you mean."]
        }),
        Answer::Unknown => one_of(&["I don't know, sorry.", "I could not tell you."]),
        Answer::SaidBefore => one_of(if person.traits.patience > 0.4 {
            &["As I said."]
        } else {
            &["I have just told you."]
        }),
        Answer::AnythingElse => one_of(if warm {
            &["Anything else?", "What else would you like to know?"]
        } else {
            &["Well?", "And?"]
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity;
    use std::collections::BTreeSet;

    #[test]
    fn people_answer_as_who_they_are() {
        let mut rng = ow_math::SeededRng::new(3);
        let people: Vec<Identity> = (0..600).map(|_| identity(rng.next_u64())).collect();
        let lines = |asked: Answer<'_>| -> BTreeSet<String> {
            people.iter().map(|person| answer(person, &asked)).collect()
        };
        assert!(lines(Answer::Work).len() >= 18);
        assert!(lines(Answer::Home).len() >= 12);
        for person in &people {
            let home = answer(person, &Answer::Home);
            if person.occupation == Occupation::Visitor {
                assert!(home.contains("visiting"), "{home}");
            }
            let years = home.split(' ').find_map(|word| word.parse::<u64>().ok());
            assert!(years.is_none_or(|years| years + GROWN_UP <= u64::from(person.age)));
            assert_eq!(home, answer(person, &Answer::Home));
        }
    }

    #[test]
    fn what_they_see_first_is_said_first() {
        let person = identity(5);
        let seen = Impression {
            is_known: true,
            stance: Stance::Friend,
            is_wanted: true,
            is_hurt: true,
            smells: true,
        };
        let line = answer(&person, &Answer::You(seen));
        assert!(line.contains("doctor"), "{line}");
        let line = answer(&person, &Answer::You(Impression::default()));
        assert!(
            !line.contains("doctor") && !line.contains("police"),
            "{line}"
        );
    }

    #[test]
    fn what_goes_on_is_told_with_the_way_to_it() {
        let person = identity(5);
        let way = Some((0.0, 210.0));
        assert_eq!(
            answer(&person, &Answer::Happening(Happening::Market, way)),
            "The market is on today. It's about 200 metres north of here."
        );
    }
}
