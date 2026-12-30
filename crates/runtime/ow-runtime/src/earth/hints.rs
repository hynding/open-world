//! Telling a player the controls for what they do for the first time, and what the menu
//! says of where they are.

use crate::client::ClientContext;
use crate::devices::Device;
use crate::doable::{doable, hint, way_word};
use crate::settings::Whereabouts;
use ow_port_platform::Key;
use ow_session::PlayerActivity;

/// How long somebody has to be at something before they are told how it goes, in seconds:
/// longer than a hop off a kerb takes.
const AFTER_S: f64 = 1.5;
/// The lessons in the controls have titles that begin so, and need no hints.
const LESSONS: &str = "Controls:";

/// What a player is at, and for how long.
#[derive(Debug, Default)]
pub(super) struct Hints {
    at: Option<(PlayerActivity, f64)>,
}

impl Hints {
    /// Tells the player the controls for what they are at, if that is new to them. `quiet`
    /// is whether something else is being told, which goes before.
    pub(super) fn step(&mut self, context: &mut ClientContext<'_>, quiet: bool) {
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
        let words = hint(activity, &|key| context.name_of(key));
        context.settings.hints_seen.insert(word);
        if !words.is_empty() {
            context.tell(words);
        }
    }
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
    Whereabouts {
        plays,
        door: context.door(),
        in_browser: context.ports.platform.capabilities().browser,
        doable: doable(activity, &name),
        names,
    }
}
