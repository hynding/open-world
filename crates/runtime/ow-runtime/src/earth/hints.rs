//! Telling a player the controls for what they do for the first time, and what the menu
//! says of where they are.

use crate::client::ClientContext;
use crate::dates::moment_text;
use crate::devices::Device;
use crate::doable::{doable, hint, way_word};
use crate::handbook::{about, handbook};
use crate::settings::{Todo, Whereabouts};
use crate::{SaveSlot, StoredGame};
use ow_inventory::money_text;
use ow_port_platform::Key;
use ow_session::{PlayerActivity, PlayerStatus};

/// How long somebody has to be at something before they are told how it goes, in seconds:
/// longer than a hop off a kerb takes.
const AFTER_S: f64 = 1.5;
/// The lessons in the controls have titles that begin so, and need no hints.
const LESSONS: &str = "Controls:";

/// What a player is at, and for how long.
#[derive(Debug, Default)]
pub(super) struct Hints {
    at: Option<(PlayerActivity, f64)>,
    told: String,
}

impl Hints {
    /// Whether `words` are a hint for something the player is no longer at.
    pub(super) fn is_past(&self, words: &str, status: Option<&PlayerStatus>) -> bool {
        !self.told.is_empty()
            && self.told == words
            && self.at.map(|(at, _)| at) != status.map(|status| status.activity)
    }

    /// Whether `words` are the last hint that was told.
    pub(super) fn is_hint(&self, words: &str) -> bool {
        !self.told.is_empty() && self.told == words
    }

    /// Tells the player the controls for what they are at, if that is new to them. `quiet`
    /// is whether something else is being told, which goes before. `fits` says whether a line
    /// has room on the screen.
    pub(super) fn step(
        &mut self,
        context: &mut ClientContext<'_>,
        quiet: bool,
        fits: &dyn Fn(&str) -> bool,
    ) {
        let Some(status) = context.status.filter(|_| context.settings.hints) else {
            self.at = None;
            return;
        };
        let activity = status.activity;
        let lesson = status.scenario_title.starts_with(LESSONS);
        let listed = !status.panel.is_empty();
        // A person's reading: their own time.
        let seconds = match self.at {
            Some((was, seconds)) if was == activity => seconds + context.real_seconds.max(0.0),
            _ => 0.0,
        };
        self.at = Some((activity, seconds));
        if seconds < AFTER_S || lesson || listed || quiet {
            return;
        }
        let word = way_word(activity);
        if context.settings.hints_seen.contains(&word) {
            return;
        }
        let words = hint(activity, &|key| context.name_of(key), fits);
        context.settings.hints_seen.insert(word);
        if !words.is_empty() {
            self.told.clone_from(&words);
            context.tell(words);
        }
    }
}

/// What to do in the map while playing, in one line.
pub(super) fn map_help(device: Device, name: &dyn Fn(Key) -> Option<String>) -> String {
    let choose = match device {
        Device::Keyboard => Some("Click a mark to be led there".to_owned()),
        Device::Touch => Some("Tap a mark to be led there".to_owned()),
        // Nothing points at the map: the menu leads to the same places.
        Device::Gamepad => None,
    };
    let ways = [(Key::T, "Find a place"), (Key::M, "Put the map away")];
    let ways = ways
        .into_iter()
        .filter_map(|(key, words)| Some(format!("{words}: {}", name(key)?)));
    choose
        .into_iter()
        .chain(ways)
        .collect::<Vec<_>>()
        .join(". ")
}

/// The keys that open what the menu opens, to be learned from it.
const IN_THE_MENU: [Key; 11] = [
    Key::I,
    Key::N,
    Key::M,
    Key::T,
    Key::U,
    Key::Y,
    Key::H,
    Key::Enter,
    Key::P,
    Key::F9,
    Key::Z,
];

/// What the menu depends on just now. `plays` is whether the player is in the world.
pub(super) fn whereabouts(context: &ClientContext<'_>, plays: bool) -> Whereabouts {
    let activity = context
        .status
        .map_or(PlayerActivity::OnFoot, |status| status.activity);
    let name = |key: Key| context.name_of(key);
    // The buttons of a touch screen say what they are themselves.
    let names = match context.device {
        Device::Touch => Vec::new(),
        _ => IN_THE_MENU
            .into_iter()
            .filter_map(|key| Some((key, name(key)?)))
            .collect(),
    };
    let handbook = handbook(activity, &|goes, key| context.name_for(goes, key));
    Whereabouts {
        plays,
        door: context.door(),
        look: Some(context.own_look.as_figure(None)),
        characters: (context.session.mods.characters())
            .map(|it| (it.key, it.shown))
            .collect(),
        in_browser: context.ports.platform.capabilities().browser,
        doable: doable(activity, &name),
        names,
        saved: Vec::new(),
        todo: Todo::default(),
        about: about(&handbook, activity),
        handbook,
        reported: context.health.report().is_some(),
    }
}

/// How a saved game reads in a list, with what the place is called, if it is known.
pub(super) fn saved_line(game: &StoredGame, place: Option<String>) -> String {
    let by = match game.slot {
        SaveSlot::Asked => "Saved by you",
        SaveSlot::ByItself(_) => "Automatic",
        SaveSlot::Apart(_) => "Kept apart",
    };
    let when = moment_text(game.world_seconds, game.at_rad.1);
    // Without the state or the country. A line has room for no more than one thing beside
    // the time, and where it was says more than how much money there was.
    let place = place.and_then(|place| Some(place.split(',').next()?.to_owned()));
    let place = place.filter(|place| !place.is_empty());
    let what = place.unwrap_or_else(|| money_text(game.money_cents));
    format!("{by}: {when}, {what}")
}

/// The same line for whoever may go on with that game before anything else.
pub(super) fn go_on_line(saved: &str) -> String {
    match saved.split_once(": ") {
        Some((_, rest)) => format!("Go on: {rest}"),
        None => saved.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_game_is_told_by_when_and_where() {
        let game = StoredGame {
            slot: SaveSlot::Asked,
            world_seconds: 1_715_653_800.0,
            at_rad: (0.6, -118.5_f64.to_radians()),
            money_cents: 12_050,
        };
        assert_eq!(
            saved_line(&game, Some("Venice, California".to_owned())),
            "Saved by you: 13 May, 18:36, Venice"
        );
        assert_eq!(
            go_on_line(&saved_line(&game, Some("Venice, California".to_owned()))),
            "Go on: 13 May, 18:36, Venice"
        );
        assert!(saved_line(&game, None).ends_with(&money_text(12_050)));
    }

    #[test]
    fn the_map_says_what_to_do_with_what_is_in_the_hand() {
        let all = |key: Key| Some(format!("{key:?}"));
        assert_eq!(
            map_help(Device::Keyboard, &all),
            "Click a mark to be led there. Find a place: T. Put the map away: M"
        );
        let map_only = |key: Key| (key == Key::M).then(|| "Map".to_owned());
        assert_eq!(
            map_help(Device::Touch, &map_only),
            "Tap a mark to be led there. Put the map away: Map"
        );
        assert_eq!(
            map_help(Device::Gamepad, &all),
            "Find a place: T. Put the map away: M"
        );
    }

    #[test]
    fn a_hint_is_past_once_the_player_is_at_something_else() {
        let hints = Hints {
            at: Some((PlayerActivity::OnFoot, 2.0)),
            told: "On foot. Walk: W".to_owned(),
        };
        let at = |activity| PlayerStatus {
            activity,
            ..PlayerStatus::default()
        };
        let past = |words, activity| hints.is_past(words, Some(&at(activity)));
        assert!(!past("On foot. Walk: W", PlayerActivity::OnFoot));
        assert!(past("On foot. Walk: W", PlayerActivity::Driving));
        assert!(!past("You found a shell", PlayerActivity::Driving));
    }
}
