//! What a player can do just now, and with which of their controls: the list to look it up
//! in, and the hint the first time they do something new.

use ow_port_platform::Key;
use ow_session::PlayerActivity;

/// How many controls are named in a hint.
const HINTS_NAME: usize = 4;

/// How a control is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Use {
    /// Pressed once, so that choosing it from a list does it.
    Press,
    /// Held, or pressed in time: that is for the player's own hands.
    Hold,
}

/// One thing that can be done: what it is, the keys that do it and how they are used.
type Doing = (&'static str, &'static [Key], Use);

/// What can be done in one way of going about, with the most needed first.
struct Ways {
    /// What going about like that is called.
    title: &'static str,
    /// What is only done there.
    own: &'static [Doing],
    /// Whether whatever else a person does with their hands and feet can be done.
    on_foot: bool,
}

const MOVE: &[Key] = &[Key::W, Key::A, Key::S, Key::D];
const SIDES: &[Key] = &[Key::A, Key::D];
const AHEAD: &[Key] = &[Key::W, Key::S];
const UP: &[Key] = &[Key::Space];
const DOWN: &[Key] = &[Key::C];
const COVER: &[Key] = &[Key::C, Key::W, Key::A, Key::D];
const LEAP: &[Key] = &[Key::Space, Key::A, Key::D, Key::S];
const USE: &[Key] = &[Key::E];

const GET_OUT: Doing = ("Get out", USE, Use::Press);
const HOOK: Doing = ("Grappling hook", &[Key::G], Use::Press);

/// What somebody standing on the ground can do beside walking.
const ON_FOOT: &[Doing] = &[
    ("Strike or throw", &[Key::R], Use::Press),
    ("Guard", &[Key::X], Use::Hold),
    ("Push", &[Key::Q], Use::Press),
    HOOK,
    ("Wings and packs", &[Key::F], Use::Press),
    ("Wheel of what you can hold", &[Key::Tab], Use::Press),
];

/// What can be done whatever else is.
const ALWAYS: &[Doing] = &[
    ("Belongings", &[Key::I], Use::Press),
    ("Phone", &[Key::N], Use::Press),
    ("Map", &[Key::M], Use::Press),
    ("Find a place", &[Key::T], Use::Press),
    ("Take a picture", &[Key::P], Use::Press),
    ("Change the view", &[Key::V], Use::Press),
    ("Speak to those nearby", &[Key::B], Use::Hold),
    ("Write to those nearby", &[Key::Enter], Use::Press),
    ("Place names", &[Key::L], Use::Press),
    ("Pin in the map", &[Key::K], Use::Press),
    ("Mark for friends", &[Key::J], Use::Press),
    ("Look at and change things", &[Key::Backquote], Use::Press),
];

fn ways(activity: PlayerActivity) -> Ways {
    let (title, own): (&'static str, &'static [Doing]) = match activity {
        PlayerActivity::OnFoot | PlayerActivity::Down => {
            return Ways {
                title: "On foot",
                own: &[
                    ("Walk", MOVE, Use::Hold),
                    ("Run", &[Key::ShiftLeft], Use::Hold),
                    ("Jump or climb", UP, Use::Hold),
                    ("Use what is near", USE, Use::Press),
                    ("Crouch or slide from a run", DOWN, Use::Hold),
                    ("Take cover by a wall and look out", COVER, Use::Hold),
                ],
                on_foot: true,
            };
        }
        PlayerActivity::Climbing => (
            "Climbing",
            &[
                ("Climb", MOVE, Use::Hold),
                ("Roll on landing or hang off an edge", DOWN, Use::Hold),
                ("Leap to another edge while hanging", LEAP, Use::Hold),
            ],
        ),
        PlayerActivity::Swimming | PlayerActivity::Diving => (
            "Swimming",
            &[
                ("Swim", MOVE, Use::Hold),
                ("Dive", DOWN, Use::Hold),
                ("Come up", UP, Use::Hold),
                ("Swim faster", &[Key::ShiftLeft], Use::Hold),
                ("Use what is near", USE, Use::Press),
                HOOK,
            ],
        ),
        PlayerActivity::Freefall | PlayerActivity::Falling => (
            "Falling",
            &[
                ("Steer", MOVE, Use::Hold),
                ("Wingsuit, then parachute", &[Key::F], Use::Press),
                ("Dive", DOWN, Use::Hold),
                HOOK,
            ],
        ),
        PlayerActivity::Wingsuit => (
            "In the wingsuit",
            &[
                ("Dive and flare", AHEAD, Use::Hold),
                ("Turn", SIDES, Use::Hold),
                ("Open the parachute", &[Key::F], Use::Press),
            ],
        ),
        PlayerActivity::Parachute => (
            "Under the parachute",
            &[
                ("Turn", SIDES, Use::Hold),
                ("Slow down and flare", UP, Use::Hold),
            ],
        ),
        PlayerActivity::Jetpack => (
            "With the jetpack",
            &[
                ("Climb", UP, Use::Hold),
                ("Descend", DOWN, Use::Hold),
                ("Fly along", MOVE, Use::Hold),
                ("Turn it off", &[Key::F], Use::Press),
            ],
        ),
        PlayerActivity::Swinging => (
            "On the grappling line",
            &[
                ("Climb the line", UP, Use::Hold),
                ("Let the line out", DOWN, Use::Hold),
                ("Let go", &[Key::G], Use::Press),
            ],
        ),
        PlayerActivity::Driving => (
            "Driving",
            &[
                ("Go and brake", AHEAD, Use::Hold),
                ("Steer", SIDES, Use::Hold),
                ("Handbrake", UP, Use::Hold),
                GET_OUT,
                ("Next radio station", &[Key::Period], Use::Press),
            ],
        ),
        PlayerActivity::Riding => (
            "Riding",
            &[
                ("Go and brake", AHEAD, Use::Hold),
                ("Steer", SIDES, Use::Hold),
                ("Handbrake", UP, Use::Hold),
                ("Get off", USE, Use::Press),
                (
                    "Lift the front wheel or flip back in the air",
                    DOWN,
                    Use::Hold,
                ),
                ("Lean forward", &[Key::ShiftLeft], Use::Hold),
            ],
        ),
        PlayerActivity::Boating => (
            "On the water",
            &[
                ("Go and go back", AHEAD, Use::Hold),
                ("Steer", SIDES, Use::Hold),
                ("Trim the bow up", UP, Use::Hold),
                ("Trim the bow down", DOWN, Use::Hold),
                ("Get off", USE, Use::Press),
            ],
        ),
        PlayerActivity::JetSkiing | PlayerActivity::Paddling | PlayerActivity::Kayaking => (
            "On the water",
            &[
                ("Go and go back", AHEAD, Use::Hold),
                ("Steer", SIDES, Use::Hold),
                ("Get off", USE, Use::Press),
            ],
        ),
        PlayerActivity::Sailing | PlayerActivity::Windsurfing => (
            "Under sail",
            &[
                ("Haul and ease the sail", AHEAD, Use::Hold),
                ("Steer", SIDES, Use::Hold),
                ("Get off", USE, Use::Press),
            ],
        ),
        PlayerActivity::Surfing => (
            "On a wave",
            &[
                ("Trim along the wave", SIDES, Use::Hold),
                ("Come off", DOWN, Use::Hold),
            ],
        ),
        PlayerActivity::Flying => (
            "Flying an aeroplane",
            &[
                ("Faster and slower", AHEAD, Use::Hold),
                ("Turn", SIDES, Use::Hold),
                ("Nose up", UP, Use::Hold),
                ("Nose down", DOWN, Use::Hold),
                ("Flaps out and in", &[Key::F], Use::Press),
                ("Fold the wheels or lower them", &[Key::G], Use::Press),
                GET_OUT,
            ],
        ),
        PlayerActivity::Helicopter => (
            "Flying a helicopter",
            &[
                ("Climb", UP, Use::Hold),
                ("Descend", DOWN, Use::Hold),
                ("Forward and back", AHEAD, Use::Hold),
                ("Turn", SIDES, Use::Hold),
                ("Water bucket down and in", &[Key::F], Use::Press),
                ("Lift what is below or let it go", &[Key::G], Use::Press),
                GET_OUT,
            ],
        ),
        PlayerActivity::Operating => (
            "Working a machine",
            &[
                ("Drive, or reach with a crane", AHEAD, Use::Hold),
                ("Steer, or turn a crane", SIDES, Use::Hold),
                ("Lift", UP, Use::Hold),
                ("Lower", DOWN, Use::Hold),
                ("Hook up or let go", &[Key::G], Use::Press),
                ("Dig or empty the bucket", &[Key::F], Use::Press),
                GET_OUT,
            ],
        ),
        PlayerActivity::Submerged => (
            "In a submersible",
            &[
                ("Forward and back", AHEAD, Use::Hold),
                ("Turn", SIDES, Use::Hold),
                ("Rise", UP, Use::Hold),
                ("Sink", DOWN, Use::Hold),
                GET_OUT,
            ],
        ),
        PlayerActivity::OnRings => (
            "On the rings",
            &[("Swing", AHEAD, Use::Hold), ("Let go", USE, Use::Press)],
        ),
        PlayerActivity::AtGame => (
            "Playing a game",
            &[
                ("Throw, roll or strike", &[Key::Q], Use::Press),
                ("Steer or choose", MOVE, Use::Hold),
                ("Leave the game", USE, Use::Press),
            ],
        ),
        PlayerActivity::OnSwing => (
            "On a swing",
            &[
                ("Swing higher", AHEAD, Use::Hold),
                ("Leap off", UP, Use::Press),
                ("Get off", USE, Use::Press),
            ],
        ),
        PlayerActivity::OnSlide => ("On a slide", &[]),
        PlayerActivity::OnSeesaw => (
            "On a seesaw",
            &[("Kick off", AHEAD, Use::Hold), ("Get off", USE, Use::Press)],
        ),
        PlayerActivity::InTree => (
            "Up a tree",
            &[("Climb down", USE, Use::Press), ("Jump", UP, Use::Press)],
        ),
        PlayerActivity::InDrain => (
            "In a storm drain",
            &[
                ("Walk", MOVE, Use::Hold),
                ("Climb up, pick up", USE, Use::Press),
            ],
        ),
        PlayerActivity::InSewer => (
            "In a sewer",
            &[
                ("Walk", MOVE, Use::Hold),
                ("Climb up, clear a way", USE, Use::Press),
            ],
        ),
        PlayerActivity::Exercising => ("Exercising", &[("Stop", USE, Use::Press)]),
        PlayerActivity::OnBars => (
            "On the bars",
            &[("Swing", AHEAD, Use::Hold), ("Let go", USE, Use::Press)],
        ),
        PlayerActivity::OnBoard => (
            "On a diving board",
            &[
                ("Walk, turn over", MOVE, Use::Hold),
                ("Bounce, tuck up", UP, Use::Hold),
                ("Get off", USE, Use::Press),
            ],
        ),
        PlayerActivity::OnDome => ("On the dome", &[("Climb down", USE, Use::Press)]),
        PlayerActivity::Sleeping => ("Asleep", &[("Get up", USE, Use::Press)]),
        PlayerActivity::DrivingTrain => (
            "Driving a train",
            &[
                ("Go and brake", AHEAD, Use::Hold),
                ("Set the points", SIDES, Use::Press),
                ("Horn", UP, Use::Press),
                ("Other end", &[Key::Q], Use::Press),
                GET_OUT,
            ],
        ),
        PlayerActivity::OnBus
        | PlayerActivity::Passenger
        | PlayerActivity::OnTrain
        | PlayerActivity::OnCarousel
        | PlayerActivity::OnWheel
        | PlayerActivity::OnLift
        | PlayerActivity::Rescued
        | PlayerActivity::Waiting => ("Along for the ride", &[GET_OUT]),
    };
    Ways {
        title,
        own,
        on_foot: false,
    }
}

/// Something a player can do, as they read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Doable {
    /// What it is, and what they do it with.
    pub(crate) words: String,
    /// The key that does it, where one press does.
    pub(crate) press: Option<Key>,
}

/// What a player calls the controls behind some keys, each named once. `None` when they have
/// none.
pub(crate) fn named(keys: &[Key], name: &dyn Fn(Key) -> Option<String>) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    for key in keys {
        let name = name(*key)?;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Some(match names.as_slice() {
        [one, other] => format!("{one} and {other}"),
        names => names.join(" "),
    })
}

/// What somebody at an activity can do, under what that is called. `name` is what their
/// device calls the control behind a key, if it has it. What they have no control for is
/// there as long as choosing it is enough.
pub(crate) fn doable(
    activity: PlayerActivity,
    name: &dyn Fn(Key) -> Option<String>,
) -> (&'static str, Vec<Doable>) {
    let ways = ways(activity);
    let beside: &[Doing] = if ways.on_foot { ON_FOOT } else { &[] };
    // A key that does something else at this activity is not told for what it does elsewhere.
    let is_free = |(_, keys, _): &&Doing| {
        let taken = |(_, own, _): &Doing| own.iter().any(|key| keys.contains(key));
        !ways.own.iter().any(taken)
    };
    let others = beside.iter().chain(ALWAYS).filter(is_free);
    let doable = (ways.own.iter().chain(others))
        .filter_map(|(words, keys, uses)| {
            let press = keys.first().copied().filter(|_| *uses == Use::Press);
            let words = match named(keys, name) {
                Some(name) => format!("{words}: {name}"),
                None if press.is_some() => (*words).to_owned(),
                None => return None,
            };
            Some(Doable { words, press })
        })
        .collect();
    (ways.title, doable)
}

/// The hint for somebody who does something for the first time: the controls it needs most.
/// Empty for what needs none. The last ones are left out until `fits` says the line fits the
/// screen, down to one.
pub(crate) fn hint(
    activity: PlayerActivity,
    name: &dyn Fn(Key) -> Option<String>,
    fits: &dyn Fn(&str) -> bool,
) -> String {
    let ways = ways(activity);
    if ways.own.len() < 2 {
        return String::new();
    }
    let named = ways.own.iter().filter_map(|(words, keys, _)| {
        let name = named(keys, name)?;
        // A button that says what it does needs no hint.
        (name != *words).then(|| format!("{words}: {name}"))
    });
    let mut said = vec![ways.title.to_owned()];
    said.extend(named.take(HINTS_NAME));
    if said.len() == 1 {
        return String::new();
    }
    loop {
        let line = said.join(". ");
        if said.len() <= 2 || fits(&line) {
            return line;
        }
        said.pop();
    }
}

/// The word a way of going about is remembered by once its hint was seen. Those that need
/// the same controls share one.
pub(crate) fn way_word(activity: PlayerActivity) -> String {
    ways(activity).title.to_lowercase().replace(' ', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keyboard(key: Key) -> Option<String> {
        Some(key.words().to_owned())
    }

    #[test]
    fn no_key_is_told_for_two_things_at_once() {
        for activity in PlayerActivity::ALL.iter().copied() {
            let (_, can) = doable(activity, &|key| Some(format!("{key:?}")));
            let own = ways(activity).own.len();
            for (at, one) in can.iter().enumerate().skip(own) {
                let keys = one.words.rsplit_once(": ").map_or("", |(_, keys)| keys);
                let is_told = |it: &Doable| {
                    let (_, told) = it.words.rsplit_once(": ").unwrap_or_default();
                    told.split(' ')
                        .any(|key| keys.split(' ').any(|it| it == key && it != "and"))
                };
                let twice = can[..own.min(at)].iter().find(|it| is_told(it));
                assert!(twice.is_none(), "{activity:?}: {one:?} and {twice:?}");
            }
        }
    }

    #[test]
    fn the_controls_of_a_car_are_named_as_the_player_has_them() {
        let (title, all) = doable(PlayerActivity::Driving, &keyboard);
        assert_eq!(title, "Driving");
        assert_eq!(all[0].words, "Go and brake: W and S");
        assert_eq!(all[0].press, None);
        assert_eq!(
            (all[3].words.as_str(), all[3].press),
            ("Get out: E", Some(Key::E))
        );
        let pad = |key: Key| match key {
            Key::W | Key::S => Some("the triggers".to_owned()),
            Key::A | Key::D => Some("the left stick".to_owned()),
            _ => None,
        };
        let (_, all) = doable(PlayerActivity::Driving, &pad);
        assert_eq!(all[0].words, "Go and brake: the triggers");
        // It has no button for the handbrake here, but whatever a press does can be chosen.
        assert!(all.iter().all(|one| !one.words.starts_with("Handbrake")));
        assert!(all.iter().any(|one| one.words == "Get out"));
        let whole = hint(PlayerActivity::Driving, &keyboard, &|_| true);
        assert_eq!(
            whole,
            "Driving. Go and brake: W and S. Steer: A and D. Handbrake: Space. Get out: E"
        );
        // A narrow screen has room for less, and still for one.
        let short = |most| {
            hint(PlayerActivity::Driving, &keyboard, &|line| {
                line.len() <= most
            })
        };
        assert_eq!(short(55), "Driving. Go and brake: W and S. Steer: A and D");
        assert_eq!(short(5), "Driving. Go and brake: W and S");
    }

    #[test]
    fn every_activity_has_something_to_do_and_a_word_of_its_own_kind() {
        for activity in PlayerActivity::ALL.iter().copied() {
            let (title, all) = doable(activity, &keyboard);
            assert!(!title.is_empty() && !all.is_empty(), "{activity:?}");
            assert!(!way_word(activity).contains(' '));
        }
        let word = way_word;
        assert_eq!(word(PlayerActivity::Swimming), word(PlayerActivity::Diving));
        assert_ne!(word(PlayerActivity::Flying), word(PlayerActivity::OnFoot));
        // Nobody is told how to sit in a bus.
        assert_eq!(hint(PlayerActivity::OnBus, &keyboard, &|_| true), "");
    }
}
