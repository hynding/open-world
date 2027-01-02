//! The handbook: everything there is to do in the game, a few lines to each thing, to read in the
//! menu and to find by typing.
//!
//! The words are in `handbook.text`, which says how they are written.

use crate::doable::named;
use ow_port_platform::Key;
use ow_session::PlayerActivity;

/// The handbook as it is written.
const TEXT: &str = include_str!("handbook.text");

/// One thing there is to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Topic {
    /// What it is called.
    pub(crate) title: String,
    /// What there is to know of it, with the player's own controls.
    pub(crate) lines: Vec<String>,
    /// Other words it may be looked for by, with spaces between them.
    pub(crate) also: &'static str,
    /// The words of the ways of going about that it is about, as [`word_of`] gives them.
    about: &'static str,
}

/// Topics that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Theme {
    /// What they are about.
    pub(crate) title: String,
    /// The topics.
    pub(crate) topics: Vec<Topic>,
}

/// The word for a way of going about in the text of the handbook.
fn word_of(activity: PlayerActivity) -> String {
    format!("{activity:?}")
}

/// The key a word of the text means.
fn key_of(word: &str) -> Option<Key> {
    Some(match word {
        "A" => Key::A,
        "B" => Key::B,
        "C" => Key::C,
        "D" => Key::D,
        "E" => Key::E,
        "F" => Key::F,
        "G" => Key::G,
        "H" => Key::H,
        "I" => Key::I,
        "J" => Key::J,
        "K" => Key::K,
        "L" => Key::L,
        "M" => Key::M,
        "N" => Key::N,
        "P" => Key::P,
        "Q" => Key::Q,
        "R" => Key::R,
        "S" => Key::S,
        "T" => Key::T,
        "U" => Key::U,
        "V" => Key::V,
        "W" => Key::W,
        "X" => Key::X,
        "Y" => Key::Y,
        "Z" => Key::Z,
        "Space" => Key::Space,
        "ShiftLeft" => Key::ShiftLeft,
        "Tab" => Key::Tab,
        "Enter" => Key::Enter,
        "Comma" => Key::Comma,
        "Period" => Key::Period,
        "Backquote" => Key::Backquote,
        "F9" => Key::F9,
        _ => return None,
    })
}

/// The handbook for a player. `name` is what their device calls the control behind a key for
/// whoever goes about in a way, if it has one; `now` is how they go about themselves, which
/// counts for whatever is about no way in particular.
pub(crate) fn handbook(
    now: PlayerActivity,
    name: &dyn Fn(PlayerActivity, Key) -> Option<String>,
) -> Vec<Theme> {
    let mut themes: Vec<Theme> = Vec::new();
    let mut goes = now;
    for line in TEXT.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(title) = line.strip_prefix("== ") {
            themes.push(Theme {
                title: title.to_owned(),
                topics: Vec::new(),
            });
            continue;
        }
        let Some(theme) = themes.last_mut() else {
            continue;
        };
        if let Some(title) = line.strip_prefix("= ") {
            goes = PlayerActivity::OnFoot;
            theme.topics.push(Topic {
                title: title.to_owned(),
                lines: Vec::new(),
                also: "",
                about: "",
            });
            continue;
        }
        let Some(topic) = theme.topics.last_mut() else {
            continue;
        };
        if let Some(about) = line.strip_prefix("@ ") {
            topic.about = about;
            let is_first = |it: &&PlayerActivity| about.split(' ').next() == Some(&word_of(**it));
            goes = PlayerActivity::ALL
                .iter()
                .find(is_first)
                .copied()
                .unwrap_or(now);
        } else if let Some(also) = line.strip_prefix("? ") {
            topic.also = also;
        } else if let Some((words, keys)) = line.split_once(" | ") {
            let keys: Vec<Key> = keys.split(' ').filter_map(key_of).collect();
            let with = named(&keys, &|key| name(goes, key));
            topic
                .lines
                .extend(with.map(|control| format!("{words}: {control}")));
        } else {
            topic.lines.push(line.to_owned());
        }
    }
    themes
}

/// Where the topic about a way of going about is: its theme, and its place in that.
pub(crate) fn about(themes: &[Theme], activity: PlayerActivity) -> Option<(usize, usize)> {
    let word = word_of(activity);
    themes.iter().enumerate().find_map(|(theme, it)| {
        let is_it = |topic: &Topic| topic.about.split(' ').any(|about| about == word);
        Some((theme, it.topics.iter().position(is_it)?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn whole() -> Vec<Theme> {
        handbook(PlayerActivity::OnFoot, &|_, key| {
            Some(key.words().to_owned())
        })
    }

    #[test]
    fn every_page_of_the_handbook_fits_a_list() {
        let themes = whole();
        // The line before them leads to what can be done just now.
        assert!(themes.len() <= 8);
        for theme in &themes {
            assert!((1..=8).contains(&theme.topics.len()), "{}", theme.title);
            for topic in &theme.topics {
                assert!((1..=6).contains(&topic.lines.len()), "{}", topic.title);
                assert!(topic.title.chars().count() <= 40, "{}", topic.title);
                for line in &topic.lines {
                    assert!(line.chars().count() <= 72, "{line}");
                    assert!(!line.contains('|'), "{line}");
                }
            }
        }
    }

    #[test]
    fn every_way_of_going_about_has_a_topic() {
        let themes = whole();
        for activity in PlayerActivity::ALL {
            assert!(about(&themes, *activity).is_some(), "{activity:?}");
        }
        let known: BTreeSet<String> = PlayerActivity::ALL.iter().map(|it| word_of(*it)).collect();
        for topic in themes.iter().flat_map(|theme| &theme.topics) {
            for word in topic.about.split_whitespace() {
                assert!(known.contains(word), "{}: {word}", topic.title);
            }
        }
    }

    #[test]
    fn every_key_of_the_game_is_in_the_handbook() {
        let said: BTreeSet<&str> = TEXT
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split_once(" | "))
            .flat_map(|(_, keys)| keys.split(' '))
            .collect();
        for word in &said {
            assert!(key_of(word).is_some(), "{word} is no key");
        }
        let told: Vec<Key> = said.iter().filter_map(|word| key_of(word)).collect();
        for (words, _, key) in crate::settings::ACTIONS {
            // The menu that it is in has a line for the settings.
            if *key != Key::O {
                assert!(told.contains(key), "{words}");
            }
        }
    }

    #[test]
    fn what_a_device_has_no_control_for_is_left_out() {
        let none = handbook(PlayerActivity::OnFoot, &|_, _| None);
        let lines = none.iter().flat_map(|theme| &theme.topics);
        assert!(lines.flat_map(|topic| &topic.lines).count() > 60);
        let touch = handbook(PlayerActivity::OnFoot, &|goes, _| {
            Some(
                if goes == PlayerActivity::Flying {
                    "Up"
                } else {
                    "Jump"
                }
                .to_owned(),
            )
        });
        let flying = about(&touch, PlayerActivity::Flying).unwrap();
        let lines = &touch[flying.0].topics[flying.1].lines;
        assert!(
            lines.contains(&"Nose up and down: Up".to_owned()),
            "{lines:?}"
        );
    }
}
