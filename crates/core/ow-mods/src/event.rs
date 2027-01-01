//! Happenings of a mod's own, and the panels its script shows.

use crate::words::{ends, id, number, shown};
use std::str::SplitWhitespace;

/// The most happenings one mod defines.
pub const MOST_EVENTS: usize = 16;
/// The most panels one mod defines.
pub const MOST_PANELS: usize = 16;
/// The most lines of text a panel has, and the most buttons. With its title and the line that
/// closes it they fill what a player is shown at once.
pub const MOST_PANEL_TEXTS: usize = 2;
/// The most buttons a panel has.
pub const MOST_BUTTONS: usize = 8;
/// The longest line of a panel, in characters.
pub const LONGEST_PANEL_LINE: usize = 100;

/// The longest title of a happening or a panel, and the longest line about one, in characters.
const LONGEST_TITLE: usize = 48;
const LONGEST_ABOUT: usize = 120;
/// How long anything may take or wait, in seconds: up to a week of play.
const TIME_S: (f64, f64) = (1.0, 604_800.0);
/// How far from a place somebody still is part of what happens there, in metres.
const NEAR_M: (f64, f64) = (1.0, 5_000.0);

/// Something that happens in the world now and then because a mod says so. What comes of it is
/// for the mod's script.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Event {
    /// What the script calls it.
    pub name: String,
    /// What players read.
    pub title: String,
    /// A line about it for when it begins, or nothing.
    pub about: String,
    /// How often it may begin, in seconds of play. Without it only the script begins it.
    pub every_s: Option<f64>,
    /// How likely it is to begin each time that it may, 0 to 1.
    pub chance: f64,
    /// The hours of the day it may begin in: from one to the other, past midnight if the
    /// second is the smaller.
    pub between_h: Option<(f64, f64)>,
    /// The kind of weather it needs, in the words for it. Empty for any.
    pub weather: String,
    /// How long it goes on, in seconds of play; 0 for one that is over as it begins.
    pub lasts_s: f64,
    /// The place it is at and how near players have to be, in metres, to be part of it.
    /// Without it, it is everywhere.
    pub near: Option<(String, f64)>,
}

impl Event {
    /// Whether it may begin at an hour of the day.
    pub fn is_hour(&self, hour: f64) -> bool {
        self.between_h.is_none_or(|(from, to)| {
            if from <= to {
                (from..to).contains(&hour)
            } else {
                hour >= from || hour < to
            }
        })
    }

    /// Reads the lines of an `event` block. An error has the number of its line, from 1, or 0
    /// for the whole.
    pub(crate) fn parse(name: &str, lines: &[&str]) -> Result<Self, (usize, String)> {
        let mut event = Self {
            name: id(Some(name), "the name of what happens").map_err(|why| (0, why))?,
            chance: 1.0,
            ..Self::default()
        };
        let mut had: Vec<&str> = Vec::new();
        for (index, (word, rest)) in told(lines) {
            let at = |why: String| (index, why);
            if had.contains(&word) {
                return Err(at(format!("{word:?} is there twice")));
            }
            had.push(word);
            let mut words = rest.split_whitespace();
            match word {
                "title" => {
                    event.title = shown(rest, "the title", LONGEST_TITLE).map_err(at)?;
                    continue;
                }
                "about" => {
                    event.about = shown(rest, "what it is", LONGEST_ABOUT).map_err(at)?;
                    continue;
                }
                "weather" => {
                    event.weather = shown(rest, "the weather", LONGEST_TITLE).map_err(at)?;
                    continue;
                }
                "every" => event.every_s = Some(time_s(&mut words).map_err(at)?),
                "lasts" => event.lasts_s = time_s(&mut words).map_err(at)?,
                "chance" => {
                    let percent = number(words.next(), "the chance, in percent,", (0.1, 100.0));
                    event.chance = percent.map_err(at)? / 100.0;
                }
                "between" => {
                    let mut hour = || number(words.next(), "an hour of the day", (0.0, 24.0));
                    event.between_h = Some((hour().map_err(at)?, hour().map_err(at)?));
                }
                "near" => {
                    let place = id(words.next(), "the place it is near").map_err(at)?;
                    let metres = number(words.next(), "how near, in metres,", NEAR_M);
                    event.near = Some((place, metres.map_err(at)?));
                }
                other => {
                    return Err(at(format!(
                        "an event has title, about, every, chance, between, weather, lasts and \
                         near lines and ends with \"end event\", not {other:?}"
                    )));
                }
            }
            ends(words).map_err(at)?;
        }
        if event.title.is_empty() {
            return Err((0, format!("the event {name:?} has no title line")));
        }
        if event.every_s.is_none() {
            let of_every = ["chance", "between", "weather"];
            if let Some(word) = had.iter().find(|word| of_every.contains(word)) {
                return Err((
                    0,
                    format!(
                        "{word:?} is for an event that comes by itself: it needs an every line"
                    ),
                ));
            }
        }
        Ok(event)
    }
}

/// A panel that a mod's script shows a player: words, and buttons to choose from.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Panel {
    /// What the script calls it.
    pub name: String,
    /// What it is headed.
    pub title: String,
    /// What it says.
    pub texts: Vec<String>,
    /// Its buttons: what the script calls each, and what players read on it.
    pub buttons: Vec<(String, String)>,
}

impl Panel {
    /// Reads the lines of a `panel` block, with errors as [`Event::parse`] has them.
    pub(crate) fn parse(name: &str, lines: &[&str]) -> Result<Self, (usize, String)> {
        let mut panel = Self {
            name: id(Some(name), "the panel's name").map_err(|why| (0, why))?,
            ..Self::default()
        };
        for (index, (word, rest)) in told(lines) {
            let at = |why: String| (index, why);
            match word {
                "title" if panel.title.is_empty() => {
                    panel.title = shown(rest, "the title", LONGEST_TITLE).map_err(at)?;
                }
                "title" => return Err(at("\"title\" is there twice".to_owned())),
                "text" => {
                    if panel.texts.len() >= MOST_PANEL_TEXTS {
                        return Err(at(format!(
                            "a panel has at most {MOST_PANEL_TEXTS} text lines"
                        )));
                    }
                    let words = shown(rest, "the text", LONGEST_PANEL_LINE).map_err(at)?;
                    panel.texts.push(words);
                }
                "button" => {
                    let (name, words) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                    let name = id(Some(name), "the button's name").map_err(at)?;
                    if panel.buttons.iter().any(|(had, _)| *had == name) {
                        return Err(at(format!("there are two buttons called {name:?}")));
                    }
                    if panel.buttons.len() >= MOST_BUTTONS {
                        return Err(at(format!("a panel has at most {MOST_BUTTONS} buttons")));
                    }
                    let words = shown(words, "what is on the button", LONGEST_PANEL_LINE);
                    panel.buttons.push((name, words.map_err(at)?));
                }
                other => {
                    return Err(at(format!(
                        "a panel has title, text and button lines and ends with \"end panel\", \
                         not {other:?}"
                    )));
                }
            }
        }
        if panel.title.is_empty() {
            return Err((0, format!("the panel {name:?} has no title line")));
        }
        Ok(panel)
    }

    /// Whether the script may give a part of it other words: its title, one of its buttons, or
    /// a line of text as `text` and `text-2`.
    pub fn has_part(&self, part: &str) -> bool {
        part == "title"
            || (1..=MOST_PANEL_TEXTS).any(|number| part == text_part(number))
            || self.buttons.iter().any(|(name, _)| name == part)
    }

    /// What a player reads, with the words `instead` has for some of its parts: the title, the
    /// lines of text, and then each button that has words on it, with its name.
    pub fn read(
        &self,
        instead: impl Fn(&str) -> Option<String>,
    ) -> (String, Vec<String>, Vec<(String, String)>) {
        let title = instead("title").unwrap_or_else(|| self.title.clone());
        let texts = (1..=MOST_PANEL_TEXTS)
            .filter_map(|number| {
                let own = || self.texts.get(number - 1).cloned();
                instead(&text_part(number)).or_else(own)
            })
            .filter(|words| !words.is_empty())
            .collect();
        let buttons = (self.buttons.iter())
            .map(|(name, words)| {
                let words = instead(name).unwrap_or_else(|| words.clone());
                (name.clone(), words)
            })
            .filter(|(_, words)| !words.is_empty())
            .collect();
        (title, texts, buttons)
    }
}

/// What the script calls the line of text of this number, from 1.
fn text_part(number: usize) -> String {
    match number {
        1 => "text".to_owned(),
        _ => format!("text-{number}"),
    }
}

/// The lines of a block that say something: the number of each from 1, its first word and the
/// rest.
fn told<'a>(lines: &'a [&'a str]) -> impl Iterator<Item = (usize, (&'a str, &'a str))> {
    let trimmed = lines.iter().enumerate();
    trimmed
        .map(|(index, line)| (index + 1, line.trim()))
        .filter(|(_, line)| !line.is_empty() && !line.starts_with('#'))
        .map(|(number, line)| {
            let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
            (number, (word, rest.trim()))
        })
}

/// Reads `NUMBER seconds|minutes|hours` into seconds.
fn time_s(words: &mut SplitWhitespace<'_>) -> Result<f64, String> {
    let (count, unit) = (words.next(), words.next().unwrap_or_default());
    let unit_s = match unit {
        "second" | "seconds" => 1.0,
        "minute" | "minutes" => 60.0,
        "hour" | "hours" => 3_600.0,
        other => {
            return Err(format!(
                "a time is a number of seconds, minutes or hours, not {other:?}"
            ));
        }
    };
    let range = (TIME_S.0 / unit_s, TIME_S.1 / unit_s);
    Ok(number(count, "how long", range)? * unit_s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(text: &str) -> Result<Event, (usize, String)> {
        Event::parse("kites", &text.lines().collect::<Vec<_>>())
    }

    fn panel(text: &str) -> Result<Panel, (usize, String)> {
        Panel::parse("menu", &text.lines().collect::<Vec<_>>())
    }

    #[test]
    fn an_event_says_when_it_comes_and_how_long_it_stays() {
        let read = event(
            "title Kite day\nabout Everybody flies one.\n# often\nevery 2 hours\nchance 50\n\
             between 22 4.5\nweather clear\nlasts 20 minutes\nnear stand 300",
        )
        .unwrap();
        assert_eq!((read.every_s, read.lasts_s), (Some(7_200.0), 1_200.0));
        assert_eq!(read.chance, 0.5);
        assert!(read.is_hour(23.0) && read.is_hour(1.0) && !read.is_hour(12.0));
        assert_eq!(read.near, Some(("stand".to_owned(), 300.0)));
        assert!(event("title A").unwrap().is_hour(3.0));
        for (text, line, why) in [
            ("about A", 0, "no title"),
            ("title A\ntitle B", 2, "twice"),
            ("title A\nevery 2", 2, "seconds, minutes or hours"),
            ("title A\nevery 0 seconds", 2, "how long"),
            ("title A\nlasts 1 hour more", 2, "too many"),
            ("title A\nchance 50", 0, "every line"),
            ("title A\nevery 1 hour\nbetween 5", 3, "hour of the day"),
            ("title A\ncolour red", 2, "colour"),
        ] {
            let (at, reason) = event(text).unwrap_err();
            assert_eq!(at, line, "{text:?}: {reason}");
            assert!(reason.contains(why), "{text:?}: {reason}");
        }
    }

    #[test]
    fn a_panel_is_read_with_what_the_script_has_put_in() {
        let read =
            panel("title Menu\ntext What will it be?\nbutton small Small\nbutton large Large")
                .unwrap();
        assert!(read.has_part("text-2") && read.has_part("large") && !read.has_part("text-3"));
        let (title, texts, buttons) = read.read(|part| match part {
            "small" => Some(String::new()),
            "text-2" => Some("Cash only.".to_owned()),
            _ => None,
        });
        assert_eq!(title, "Menu");
        assert_eq!(texts, ["What will it be?", "Cash only."]);
        assert_eq!(buttons, [("large".to_owned(), "Large".to_owned())]);
        for (text, line, why) in [
            ("text A", 0, "no title"),
            ("title A\nbutton a", 2, "empty"),
            ("title A\nbutton a A\nbutton a B", 3, "two buttons"),
            ("title A\ntext a\ntext b\ntext c", 4, "at most 2"),
            ("title A\nslider a", 2, "slider"),
        ] {
            let (at, reason) = panel(text).unwrap_err();
            assert_eq!(at, line, "{text:?}: {reason}");
            assert!(reason.contains(why), "{text:?}: {reason}");
        }
    }
}
