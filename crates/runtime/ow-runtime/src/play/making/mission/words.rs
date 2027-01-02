//! What is in a mission that is being made, in words for a list.

use ow_scenario::{
    Effect, Goal, Happening, MissionDraft, Need, Next, Part, Pose, Scenario, StuntKind, Subject,
    minutes,
};

/// The models that an object of a mission can have, by their words in the model library, and
/// what they are called.
pub(super) const MODELS: [(&str, &str); 24] = [
    ("standby-generator", "Standby generator"),
    ("drinking-fountain", "Drinking fountain"),
    ("coffee-cart", "Coffee cart"),
    ("lemonade-stand", "Lemonade stand"),
    ("fruit-stand", "Fruit stand"),
    ("phone-booth", "Phone booth"),
    ("ticket-machine", "Ticket machine"),
    ("snack-machine", "Snack machine"),
    ("jukebox", "Jukebox"),
    ("radio", "Old radio"),
    ("street-piano", "Street piano"),
    ("bandstand", "Bandstand"),
    ("guard-booth", "Guard booth"),
    ("light-tower", "Light tower"),
    ("utility-box", "Utility box"),
    ("pool-pump", "Water pump"),
    ("large-dish-antenna", "Dish antenna"),
    ("traffic-light", "Traffic light"),
    ("balloon-arch", "Balloon arch"),
    ("beach-tent", "Beach tent"),
    ("rowing-boat", "Rowing boat"),
    ("bear-statue", "Statue of a bear"),
    ("dolphin-fountain", "Dolphin fountain"),
    ("plaza-fountain", "Plaza fountain"),
];
/// The items a mission can have to do with, by their short names and what they are called.
pub(super) const ITEMS: [(&str, &str); 31] = [
    ("parcel", "Parcel"),
    ("rose", "Rose"),
    ("coffee", "Cup of coffee"),
    ("sandwich", "Sandwich"),
    ("fruit", "Bag of fruit"),
    ("water", "Bottle of water"),
    ("rope", "Coil of rope"),
    ("torch", "Torch"),
    ("crowbar", "Crowbar"),
    ("spade", "Spade"),
    ("metal-detector", "Metal detector"),
    ("binoculars", "Binoculars"),
    ("first-aid-kit", "First aid kit"),
    ("repair-kit", "Repair kit"),
    ("wrench", "Wrench"),
    ("axe", "Axe"),
    ("petrol-can", "Can of petrol"),
    ("lumber", "Lumber"),
    ("fishing-rod", "Fishing rod"),
    ("skateboard", "Skateboard"),
    ("surfboard", "Surfboard"),
    ("line-launcher", "Line launcher"),
    ("grappling-line", "Grappling line"),
    ("parachute", "Parachute"),
    ("sun-hat", "Sun hat"),
    ("beach-towel", "Beach towel"),
    ("sand-bucket", "Bucket and spade"),
    ("pet-treats", "Pet treats"),
    ("tennis-ball", "Tennis ball"),
    ("toy-bear", "Teddy bear"),
    ("plush-dolphin", "Plush dolphin"),
];
/// Kilometres per hour in a metre per second.
const KMH: f64 = 3.6;
/// Cents in a dollar.
const CENTS: f64 = 100.0;

/// Something that an earlier mission can leave behind, for this one to ask about.
#[derive(Debug, Clone, PartialEq)]
pub(in super::super) struct Earlier {
    /// The fact, as a mission asks for it.
    pub(super) fact: String,
    /// What it is called in a list.
    pub(super) words: String,
    /// The word of the story that mission is a part of, or its own if it is of none.
    pub(super) story: String,
}

/// Everything that missions can leave behind: that each was done, how it ended, and what was
/// noted in it.
pub(in super::super) fn earlier_of<'a>(
    missions: impl Iterator<Item = &'a Scenario>,
) -> Vec<Earlier> {
    let all = missions.filter(|it| it.is_mission()).flat_map(|it| {
        let (id, title) = (&it.id, &it.title);
        let story = Some(&it.plot.story).filter(|it| !it.is_empty());
        let story = story.unwrap_or(id).clone();
        let ended = it.plot.endings.iter();
        let ended = ended.map(|end| (format!("{id}/{}", end.id), format!("{title}: {}", end.text)));
        let noted = it.noted().into_iter();
        let noted = noted.map(|word| (format!("{id}/{word}"), format!("{title}: {word}")));
        let all: Vec<(String, String)> = std::iter::once((id.clone(), title.clone()))
            .chain(ended)
            .chain(noted)
            .collect();
        all.into_iter().map(move |(fact, words)| Earlier {
            fact,
            words,
            story: story.clone(),
        })
    });
    all.collect()
}

/// What an item is called.
pub(super) fn item_words(item: &str) -> &str {
    let known = ITEMS.iter().find(|(id, _)| *id == item);
    known.map_or(item, |(_, words)| words)
}

/// What a model is called.
pub(super) fn model_words(model: &str) -> &str {
    let known = MODELS.iter().find(|(id, _)| *id == model);
    known.map_or(model, |(_, words)| words)
}

fn who(draft: &MissionDraft, person: usize) -> &str {
    draft.people().get(person).map_or("?", |it| &it.name)
}

fn thing(draft: &MissionDraft, thing: usize) -> &str {
    draft.things().get(thing).map_or("?", |it| &it.name)
}

fn object(draft: &MissionDraft, object: usize) -> &str {
    draft.objects().get(object).map_or("?", |it| &it.name)
}

fn team(draft: &MissionDraft, team: usize) -> &str {
    draft.teams().get(team).map_or("?", |it| &it.name)
}

/// What there is a picture of.
fn subject(draft: &MissionDraft, subject: Subject) -> &str {
    match subject {
        Subject::Sight(sight) => draft.sights().get(sight).map_or("?", |it| &it.name),
        Subject::Member(person) => who(draft, person),
        Subject::Object(it) => object(draft, it),
    }
}

fn dollars(cents: i64) -> String {
    format!("${:.2}", cents.unsigned_abs() as f64 / CENTS)
}

/// An hour of the day as a clock shows it.
fn clock(hour: f64) -> String {
    let all = (hour * 60.0).round() as i64;
    format!("{}:{:02}", (all / 60).rem_euclid(24), all.rem_euclid(60))
}

/// What brings something about, as it stands before what then happens.
pub(super) fn when_words(draft: &MissionDraft, goal: Goal, item: &str) -> String {
    match goal {
        Goal::Wait(seconds) => format!("After {}", minutes(seconds)),
        Goal::Reach { .. } => "At a place".to_owned(),
        Goal::Take(it) => format!("With {} picked up", thing(draft, it)),
        Goal::Harm(person) => format!("If {} is hurt", who(draft, person)),
        Goal::Near { member, .. } => format!("Near {}", who(draft, member)),
        Goal::Far { member, .. } => format!("Far from {}", who(draft, member)),
        Goal::Arrive { member, .. } => format!("With {} at a place", who(draft, member)),
        Goal::Escort { member, .. } => format!("With {} brought safely", who(draft, member)),
        Goal::Disheartened(person) => format!("If it is too much for {}", who(draft, person)),
        Goal::Have(_) => format!("With this in hand: {}", item_words(item)),
        Goal::Enter => "In a vehicle".to_owned(),
        Goal::Exit => "Out of a vehicle".to_owned(),
        Goal::Travel(_) => "After a walk".to_owned(),
        Goal::Sprint(_) => "After a run".to_owned(),
        Goal::Jump(_) => "After a jump".to_owned(),
        Goal::Swim(_) => "After a swim".to_owned(),
        Goal::Drive(_) | Goal::Ride(..) => "After a drive".to_owned(),
        Goal::Try => format!("With this tried: {}", item_words(item)),
        Goal::Speed(_) => "At that speed".to_owned(),
        Goal::Stunt(..) => "After a stunt".to_owned(),
        Goal::Seen { member, .. } => format!("If {} sees them", who(draft, member)),
        Goal::Photo(of) => format!("With a picture of {}", subject(draft, of)),
        Goal::Repair(it) => format!("With {} mended", object(draft, it)),
        Goal::Defend { object: it, .. } => format!("With {} kept whole", object(draft, it)),
        Goal::Ruined(it) => format!("If {} is broken", object(draft, it)),
        Goal::Direct { .. } => "With the traffic directed".to_owned(),
        Goal::Score(points) => format!("Once a team has so many points: {points:.0}"),
        Goal::Leads(it) => format!("If this team is ahead: {}", team(draft, it)),
        Goal::Tasks(_) => "With all of it done".to_owned(),
        Goal::Look(_) | Goal::Script | Goal::Talk(_) => "Then".to_owned(),
    }
}

/// How much a goal asks for, if it is more or less.
pub(super) fn amount_words(goal: Goal) -> Option<String> {
    Some(match goal {
        Goal::Reach { within_m, .. }
        | Goal::Arrive { within_m, .. }
        | Goal::Escort { within_m, .. } => {
            format!("Within {within_m:.0} m")
        }
        Goal::Near {
            within_m, for_s, ..
        } => {
            format!("Within {within_m:.0} m, for {}", minutes(for_s))
        }
        Goal::Wait(seconds)
        | Goal::Sprint(seconds)
        | Goal::Seen { for_s: seconds, .. }
        | Goal::Defend { for_s: seconds, .. } => format!("For {}", minutes(seconds)),
        Goal::Far { beyond_m, .. } => format!("More than {beyond_m:.0} m away"),
        Goal::Jump(count)
        | Goal::Have(count)
        | Goal::Score(count)
        | Goal::Direct { cars: count, .. }
        | Goal::Stunt(StuntKind::Flips, count) => {
            format!("How many: {count:.0}")
        }
        Goal::Travel(metres)
        | Goal::Swim(metres)
        | Goal::Drive(metres)
        | Goal::Ride(_, metres)
        | Goal::Stunt(_, metres) => format!("For {metres:.0} m"),
        Goal::Speed(m_s) => format!("At {:.0} km/h", m_s * KMH),
        _ => return None,
    })
}

pub(super) fn event_words(happening: Happening) -> String {
    match happening {
        Happening::Quake(size) => format!("An earthquake of {size:.1}"),
        Happening::Surge(size) => format!("The sea rises by {size:.1} m"),
        Happening::Tsunami(size) => format!("A tsunami of {size:.1} m"),
        Happening::PowerCut(size) => format!("The power fails for {}", minutes(size)),
        Happening::Landslide => "A slope slides down".to_owned(),
        Happening::WaterMain => "A water main bursts".to_owned(),
        Happening::GasLeak => "Gas leaks in a street".to_owned(),
        Happening::Waterspout => "A waterspout comes down over the sea".to_owned(),
        Happening::LostHiker => "A walker is missing".to_owned(),
        Happening::Bees => "Bees settle in a tree".to_owned(),
        Happening::Landing => "An aeroplane comes down on a beach".to_owned(),
        Happening::Ditching => "An aeroplane comes down in the water".to_owned(),
        Happening::Sinkhole => "A road falls in".to_owned(),
        Happening::WrongWay => "A driver comes the wrong way".to_owned(),
    }
}

pub(super) fn effect_words(draft: &MissionDraft, effect: &Effect) -> String {
    let of = |person: &usize| who(draft, *person).to_owned();
    match effect {
        Effect::Pay(cents) if *cents < 0 => format!("They pay {}", dollars(*cents)),
        Effect::Pay(cents) => format!("They get {}", dollars(*cents)),
        Effect::Give(item, count) => format!("They get {count} of this: {}", item_words(item)),
        Effect::Take(item, count) => format!("They give {count} of this: {}", item_words(item)),
        Effect::Follow(person) => format!("{} comes along", of(person)),
        Effect::Stay(person) => format!("{} stays behind", of(person)),
        Effect::Send(person, ..) => format!("{} walks to a place", of(person)),
        Effect::Come(person) => format!("{} turns up", of(person)),
        Effect::Go(person) => format!("{} goes away", of(person)),
        Effect::Pose(person, Pose::Dances) => format!("{} dances", of(person)),
        Effect::Pose(person, _) => format!("{} stands where they are", of(person)),
        Effect::Thank(person) => format!("{} is grateful", of(person)),
        Effect::Wrong(person) => format!("{} holds it against them", of(person)),
        Effect::Mark(word) => format!("Noted: {word}"),
        Effect::Tell(line) => line.clone(),
        Effect::Message(person, line) => format!("{} writes: {line}", of(person)),
        Effect::Weather(Some(kind)) => format!("The weather: {}", kind.words()),
        Effect::Weather(None) => "The weather goes its own way".to_owned(),
        Effect::Hour(hour) => format!("It is {}", clock(*hour)),
        Effect::Happen(happening) => event_words(*happening),
        Effect::Score(points) => format!("Points for their team: {points}"),
        Effect::Raid(person, it) => format!("{} goes to break {}", of(person), object(draft, *it)),
        Effect::Menace(person, whom) => format!("{} goes after {}", of(person), of(whom)),
        Effect::Break(it) => format!("This breaks: {}", object(draft, *it)),
    }
}

/// What a need is, where `before` has what the facts about earlier missions are called.
pub(super) fn need_words(need: &Need, before: &[Earlier]) -> String {
    let earlier = |fact: &String| {
        let known = before.iter().find(|it| it.fact == *fact);
        known.map_or_else(|| fact.clone(), |it| it.words.clone())
    };
    match need {
        Need::Money(cents) => format!("with {} in hand", dollars(*cents)),
        Need::Item(item, _) => format!("with this in hand: {}", item_words(item)),
        Need::Mark(word) => format!("if noted: {word}"),
        Need::NoMark(word) => format!("if not noted: {word}"),
        Need::Done(fact) => format!("after this: {}", earlier(fact)),
        Need::NotDone(fact) => format!("without this before: {}", earlier(fact)),
    }
}

/// Where something leads.
pub(super) fn next_words(draft: &MissionDraft, part: Part) -> String {
    match draft.next(part) {
        None => match part {
            Part::When(_) => "The scene goes on".to_owned(),
            _ => "The next scene".to_owned(),
        },
        Some(next) => lead_words(draft, next),
    }
}

pub(super) fn lead_words(draft: &MissionDraft, next: Next) -> String {
    match next {
        Next::Step(scene) => scene_words(draft, scene),
        Next::End(ending) => {
            let text = draft.endings().get(ending).map_or("?", |it| &it.text);
            format!("The end: {text}")
        }
        Next::Fail(failure) => {
            let text = draft.failures().get(failure).map_or("?", |it| &it.text);
            format!("It goes wrong: {text}")
        }
        Next::Leave => "They walk away from it".to_owned(),
    }
}

pub(super) fn scene_words(draft: &MissionDraft, scene: usize) -> String {
    let text = draft.scenes().get(scene).map_or("?", |it| &it.text);
    format!("Scene {}: {text}", scene + 1)
}
