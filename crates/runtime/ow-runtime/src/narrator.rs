//! What is read aloud to a player who cannot read it off the screen.
//!
//! [`Narrator`] watches what the player is shown in words, and decides what
//! of it is worth saying and in what order: the whole of a list when it opens,
//! then only the line that is chosen or changed; what the player is offered
//! once it has settled; and news. Saying it is for the narrator port.

use crate::client::SessionNews;
use crate::settings::Settings;
use ow_port_voice::{NarratorPort, NarratorState};
use ow_session::PlayerStatus;
use std::collections::VecDeque;
use std::sync::Arc;

/// How long what the player is offered must stay the same before it is
/// read, in seconds, so that walking past things is not a jumble of words.
const PROMPT_SETTLES_S: f64 = 0.35;
/// How long an offer must be gone before the same one is read again, in
/// seconds: they come and go at the edge of reach.
const PROMPT_FORGOTTEN_S: f64 = 4.0;
/// How long after a key was pressed a number that changes in a list is taken
/// for what the key did, in seconds. Others count by themselves, such as a
/// price or a clock, and are not read.
const KEY_ANSWERED_S: f64 = 1.5;
/// How many lines of an open list can change and be read by themselves;
/// more than that is another list.
const LINES_CHANGED_MOST: usize = 2;
/// The most things waiting to be read. Older ones are let go.
const WAITING_MOST: usize = 6;
/// How much of what the player was told is kept for them to read again.
const KEPT_MOST: usize = 40;

/// The words in front of a player this frame.
pub(crate) struct Told<'a> {
    /// The open list, with its heading first; empty when none is.
    pub(crate) list: &'a [String],
    /// The line of it a gamepad is at, counted from 0.
    pub(crate) at_line: Option<usize>,
    /// What the player knows of the session.
    pub(crate) session: &'a SessionNews,
    /// What the server last said of the player.
    pub(crate) status: Option<&'a PlayerStatus>,
    /// What the client itself asks the player to do, under what that is called.
    pub(crate) task: Option<&'a (String, String)>,
    /// Whether a key was pressed.
    pub(crate) pressed: bool,
}

/// Reads aloud what a player is shown.
#[derive(Debug, Default)]
pub(crate) struct Narrator {
    /// Whether it was reading at the last frame.
    on: bool,
    waiting: VecDeque<String>,
    /// What the player was told, the oldest first, read aloud or not.
    told: Arc<VecDeque<String>>,
    list: Vec<String>,
    at_line: Option<usize>,
    /// What the player was last offered, and for how long, in seconds.
    prompt: (String, f64),
    /// The offer last read, and how long it has been gone, in seconds.
    prompt_read: (String, f64),
    objective: String,
    ended: String,
    notices: u64,
    chats: u64,
    /// How long ago a key was pressed, in seconds.
    since_key_s: f64,
}

/// A line without its numbers, to tell a new line from one that counts.
fn letters(line: &str) -> String {
    line.chars().filter(|c| !c.is_ascii_digit()).collect()
}

/// A line of a list as it is said: with a pause after its number.
fn spoken(line: &str) -> String {
    let line = line.trim();
    match line.split_once(' ') {
        Some((number, words))
            if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) =>
        {
            format!("{number}: {words}")
        }
        _ => line.to_owned(),
    }
}

/// Lines as one text, a sentence to each.
fn sentences<'a>(lines: impl Iterator<Item = &'a String>) -> String {
    let mut text = String::new();
    for line in lines
        .map(|line| spoken(line))
        .filter(|line| !line.is_empty())
    {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&line);
        if !line.ends_with(['.', '!', '?', ':']) {
            text.push('.');
        }
    }
    text
}

impl Narrator {
    /// What the player was told lately, the oldest first.
    pub(crate) fn told(&self) -> Arc<VecDeque<String>> {
        Arc::clone(&self.told)
    }

    /// Takes what is shown this frame, and has read of it what should be.
    /// Returns why nothing can be read, once, when it was just asked for.
    pub(crate) fn frame(
        &mut self,
        told: &Told<'_>,
        settings: &Settings,
        elapsed_seconds: f64,
        port: &mut dyn NarratorPort,
    ) -> Option<String> {
        let waited = self.waiting.len();
        self.read_news(told);
        self.read_status(told, elapsed_seconds);
        let mut new = self.waiting.split_off(waited);
        if settings.narration_percent == 0 {
            self.waiting.clear();
            if self.on {
                port.hush();
                self.on = false;
                self.list.clear();
            }
            return None;
        }
        let mut problem = None;
        if !self.on {
            self.on = true;
            self.since_key_s = KEY_ANSWERED_S;
            if let NarratorState::Failed(why) = port.state() {
                problem = Some(why);
            }
        }
        self.since_key_s = if told.pressed {
            0.0
        } else {
            self.since_key_s + elapsed_seconds
        };
        // A list goes before what is new, and does away with what waited.
        let cut_short = self.read_list(told);
        self.waiting.append(&mut new);
        while self.waiting.len() > WAITING_MOST {
            self.waiting.pop_front();
        }
        if cut_short && self.waiting.is_empty() {
            port.hush();
        }
        if (cut_short || !port.is_speaking())
            && let Some(text) = self.waiting.pop_front()
        {
            port.say(
                &settings.line(&text),
                settings.narration_percent,
                settings.language.tag(),
            );
        }
        problem
    }

    /// Reads what is new in the open list. Returns whether it goes before
    /// whatever is being read.
    fn read_list(&mut self, told: &Told<'_>) -> bool {
        let moved = told.at_line != self.at_line;
        self.at_line = told.at_line;
        if told.list == self.list {
            let line = told.at_line.filter(|_| moved);
            let Some(line) = line.and_then(|at| told.list.get(at)) else {
                return false;
            };
            self.waiting.clear();
            self.waiting.push_back(spoken(line));
            return true;
        }
        let before = std::mem::replace(&mut self.list, told.list.to_vec());
        if told.list.is_empty() {
            self.waiting.clear();
            return true;
        }
        let same_list = before.first() == told.list.first() && before.len() == told.list.len();
        let answered = self.since_key_s < KEY_ANSWERED_S;
        let changed: Vec<&String> = before
            .iter()
            .zip(told.list)
            .filter(|(old, new)| old != new && (answered || letters(old) != letters(new)))
            .map(|(_, new)| new)
            .collect();
        if same_list && changed.is_empty() {
            return false;
        }
        self.waiting.clear();
        self.waiting
            .push_back(if same_list && changed.len() <= LINES_CHANGED_MOST {
                sentences(changed.into_iter())
            } else {
                sentences(told.list.iter())
            });
        true
    }

    /// Reads what the host, the server and the other players say.
    fn read_news(&mut self, told: &Told<'_>) {
        let session = told.session;
        let ended = session.standing();
        if ended != self.ended {
            self.ended.clone_from(&ended);
            self.wait_for(ended);
        }
        if session.notice_count != self.notices {
            self.notices = session.notice_count;
            self.wait_for(session.notice.clone());
        }
        let new = session.chat_count.saturating_sub(self.chats);
        self.chats = session.chat_count;
        let old = session
            .chat
            .len()
            .saturating_sub(usize::try_from(new).unwrap_or(usize::MAX));
        for chat in session.chat.iter().skip(old) {
            self.wait_for(format!("{} says: {}", chat.from, chat.text));
        }
    }

    /// Reads what the player is offered and what there is to do.
    fn read_status(&mut self, told: &Told<'_>, elapsed_seconds: f64) {
        let (prompt, title, objective) = told.status.map_or(("", "", ""), |status| {
            (
                status.prompt.as_str(),
                status.scenario_title.as_str(),
                status.scenario_text.as_str(),
            )
        });
        let (title, objective) = match told.task {
            Some((title, task)) if objective.is_empty() => (title.as_str(), task.as_str()),
            _ => (title, objective),
        };
        if letters(objective) != letters(&self.objective) {
            objective.clone_into(&mut self.objective);
            if !objective.is_empty() {
                self.wait_for(format!("{title}. {objective}"));
            }
        }
        if letters(prompt) == letters(&self.prompt.0) {
            self.prompt.1 += elapsed_seconds;
        } else {
            self.prompt = (prompt.to_owned(), 0.0);
        }
        if !prompt.is_empty() && letters(prompt) == letters(&self.prompt_read.0) {
            self.prompt_read.1 = 0.0;
            return;
        }
        self.prompt_read.1 += elapsed_seconds;
        if self.prompt_read.1 > PROMPT_FORGOTTEN_S {
            self.prompt_read.0.clear();
        }
        if !prompt.is_empty() && self.prompt.1 >= PROMPT_SETTLES_S {
            self.prompt_read = (prompt.to_owned(), 0.0);
            self.wait_for(prompt.to_owned());
        }
    }

    fn wait_for(&mut self, text: String) {
        if !text.is_empty() {
            let told = Arc::make_mut(&mut self.told);
            while told.len() >= KEPT_MOST {
                told.pop_front();
            }
            told.push_back(text.clone());
            self.waiting.push_back(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Menu, Units};
    use ow_null::WritingNarrator;
    use ow_port_platform::Key;

    /// A narrator and what it is shown.
    struct Shown {
        narrator: Narrator,
        voice: WritingNarrator,
        settings: Settings,
        session: SessionNews,
        status: PlayerStatus,
        list: Vec<String>,
        at_line: Option<usize>,
        task: Option<(String, String)>,
    }

    impl Shown {
        fn new() -> Self {
            Self {
                narrator: Narrator::default(),
                voice: WritingNarrator::new(),
                settings: Settings {
                    narration_percent: 100,
                    ..Settings::default()
                },
                session: SessionNews::default(),
                status: PlayerStatus::default(),
                list: Vec::new(),
                at_line: None,
                task: None,
            }
        }

        /// Shows it for a second, a key pressed at first or not, and gives
        /// what was read.
        fn second(&mut self, mut pressed: bool) -> Vec<String> {
            let mut read = Vec::new();
            for _ in 0..10 {
                let told = Told {
                    list: &self.list,
                    at_line: self.at_line,
                    session: &self.session,
                    status: Some(&self.status),
                    task: self.task.as_ref(),
                    pressed: std::mem::take(&mut pressed),
                };
                self.narrator
                    .frame(&told, &self.settings, 0.1, &mut self.voice);
                read.extend(self.voice.finish());
            }
            read
        }
    }

    fn list(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_owned()).collect()
    }

    #[test]
    fn the_settings_are_read_from_the_first_page_to_a_changed_line() {
        let mut shown = Shown::new();
        let mut menu = Menu::new();
        shown.list = menu.lines(&shown.settings);
        let read = shown.second(true);
        assert_eq!(read.len(), 1, "{read:?}");
        assert!(
            read[0].starts_with("Settings. Choose by number. 1: Screen. 2: Sound."),
            "{read:?}"
        );
        menu.press(Key::Digit1, &mut shown.settings);
        shown.list = menu.lines(&shown.settings);
        assert!(shown.second(true)[0].starts_with("Settings: screen."));
        menu.press(Key::Digit1, &mut shown.settings);
        shown.list = menu.lines(&shown.settings);
        assert_eq!(shown.second(true), ["1: Text size: 120%."]);
        assert!(shown.second(false).is_empty());
    }

    #[test]
    fn a_line_that_counts_by_itself_is_not_read() {
        let mut shown = Shown::new();
        shown.list = list(&["Scooter", "So far $1.00", "0 Close"]);
        shown.second(true);
        shown.second(false);
        shown.list = list(&["Scooter", "So far $1.40", "0 Close"]);
        assert!(shown.second(false).is_empty());
        shown.list = list(&["Scooter", "So far $1.80", "0 Close"]);
        assert_eq!(shown.second(true), ["So far $1.80."]);
    }

    #[test]
    fn a_gamepad_has_the_line_it_is_at_read() {
        let mut shown = Shown::new();
        shown.list = list(&["Shop", "Hats", "1 Red hat", "2 Blue hat"]);
        shown.at_line = Some(2);
        assert_eq!(shown.second(true), ["Shop. Hats. 1: Red hat. 2: Blue hat."]);
        shown.at_line = Some(3);
        assert_eq!(shown.second(true), ["2: Blue hat"]);
    }

    #[test]
    fn what_is_offered_is_read_once_it_settles_and_not_over_again() {
        let mut shown = Shown::new();
        shown.status.prompt = "Press E to drive".to_owned();
        assert_eq!(shown.second(false), ["Press E to drive"]);
        assert!(shown.second(false).is_empty());
        shown.status.prompt.clear();
        shown.second(false);
        shown.status.prompt = "Press E to drive".to_owned();
        assert!(shown.second(false).is_empty());
        shown.status.prompt.clear();
        for _ in 0..5 {
            shown.second(false);
        }
        shown.status.prompt = "Press E to drive".to_owned();
        assert_eq!(shown.second(false), ["Press E to drive"]);
    }

    #[test]
    fn news_and_talk_are_read_in_the_players_units() {
        let mut shown = Shown::new();
        assert!(shown.second(false).is_empty());
        shown.settings.units = Units::Imperial;
        shown.session.notice = "The pier is 1600 m away".to_owned();
        shown.session.notice_count += 1;
        shown.session.chat = vec![ow_session::Chat {
            from: "Ada".to_owned(),
            text: "Hello".to_owned(),
            to_group: false,
        }];
        shown.session.chat_count += 1;
        let read = shown.second(false);
        assert_eq!(read.len(), 2, "{read:?}");
        assert!(!read[0].contains("1600 m"), "{read:?}");
        assert_eq!(read[1], "Ada says: Hello");
        assert!(shown.second(false).is_empty());
    }

    #[test]
    fn nothing_is_read_unless_it_is_asked_for() {
        let mut shown = Shown::new();
        shown.settings = Settings::default();
        shown.list = Menu::new().lines(&shown.settings);
        shown.status.prompt = "Press E to drive".to_owned();
        assert!(shown.second(true).is_empty());
    }
}
