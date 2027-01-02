//! The units a player reads.
//!
//! Every line of the game is written in metric units, by the server as well,
//! which never hears of settings. Those who would rather have the units used in
//! the United States get each measure in a line turned as the line is drawn.

use ow_port_ui::{PlacedWidget, Widget};
use std::fmt::Write as _;

/// Feet in a metre.
const FEET_A_METRE: f64 = 3.280_84;
/// Miles in a kilometre.
const MILES_A_KILOMETRE: f64 = 0.621_371;
/// Pounds in a kilogram.
const POUNDS_A_KILOGRAM: f64 = 2.204_62;
/// Feet in a mile.
const FEET_A_MILE: f64 = 5_280.0;
/// The length from which feet become miles, in feet.
const MILES_FROM_FEET: f64 = 1_000.0;
/// The length from which feet are rounded to tens, in feet.
const TENS_FROM_FEET: f64 = 300.0;

/// Which units lengths, speeds, weights and temperatures are read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Units {
    /// Metres, kilometres, kilograms and degrees Celsius.
    #[default]
    Metric,
    /// Feet, miles, pounds and degrees Fahrenheit.
    Imperial,
}

/// A number as it was written.
struct Written<'a> {
    /// The words before it.
    before: &'a str,
    value: f64,
    /// How many digits it has after the point.
    decimals: usize,
    /// It was written with a plus.
    plus: bool,
}

impl<'a> Written<'a> {
    /// The number a text ends with.
    fn at_end(text: &'a str) -> Option<Self> {
        let digits = text
            .char_indices()
            .rev()
            .take_while(|(_, letter)| letter.is_ascii_digit() || *letter == '.')
            .last()?
            .0;
        let signed = text
            .get(..digits)?
            .char_indices()
            .next_back()
            .filter(|(_, letter)| matches!(letter, '+' | '-'))
            .map_or(digits, |(place, _)| place);
        // What is part of a word or a longer sign is no measure.
        let before = text.get(..signed)?;
        if before.ends_with(|letter: char| letter.is_alphanumeric() || letter == ':') {
            return None;
        }
        let number = text.get(signed..)?;
        Some(Self {
            before,
            value: number.parse().ok()?,
            decimals: number.split_once('.').map_or(0, |(_, after)| after.len()),
            plus: number.starts_with('+'),
        })
    }

    /// Writes another value the way this one was written.
    fn write(&self, value: f64, decimals: usize, out: &mut String) {
        let _ = if self.plus {
            write!(out, "{value:+.decimals$}")
        } else {
            write!(out, "{value:.decimals$}")
        };
    }
}

/// The word a text begins with.
fn first_word(text: &str) -> &str {
    let end = text
        .find(|letter: char| !(letter.is_alphanumeric() || matches!(letter, '/' | '°')))
        .unwrap_or(text.len());
    text.get(..end).unwrap_or_default()
}

/// Writes a measure in the units of the United States after what is in `out`,
/// and gives how much of `rest`, which begins with its unit, that took. `None`
/// for a word that is no unit, with nothing written.
fn turn(number: &Written<'_>, rest: &str, out: &mut String) -> Option<usize> {
    const SQUARE_METRES: &str = "square metres";
    let word = first_word(rest);
    let mut plain = |value: f64, unit: &str| {
        number.write(value, number.decimals, out);
        out.push(' ');
        out.push_str(unit);
    };
    match word {
        "km/h" => plain(number.value * MILES_A_KILOMETRE, "mph"),
        "m/s" => plain(number.value * FEET_A_METRE, "ft/s"),
        "km" => plain(number.value * MILES_A_KILOMETRE, "mi"),
        "kg" => plain(number.value * POUNDS_A_KILOGRAM, "lb"),
        "C" => plain(number.value * 1.8 + 32.0, "F"),
        "°C" => plain(number.value * 1.8 + 32.0, "°F"),
        "square" if rest.starts_with(SQUARE_METRES) => {
            plain(number.value * FEET_A_METRE * FEET_A_METRE, "square feet");
            return Some(SQUARE_METRES.len());
        }
        "m" | "metre" | "metres" => {
            let (foot, mile) = if word == "m" {
                ("ft", "mi")
            } else {
                ("feet", "miles")
            };
            let feet = number.value * FEET_A_METRE;
            if feet.abs() >= MILES_FROM_FEET {
                number.write(feet / FEET_A_MILE, 1, out);
                out.push(' ');
                out.push_str(mile);
            } else if feet.abs() >= TENS_FROM_FEET {
                plain((feet / 10.0).round() * 10.0, foot);
            } else {
                plain(feet, foot);
            }
        }
        _ => return None,
    }
    Some(word.len())
}

impl Units {
    /// A line with each measure in these units. Lines are given in metric.
    pub fn line(self, text: &str) -> String {
        let mut line = String::with_capacity(text.len());
        if self == Self::Metric {
            line.push_str(text);
            return line;
        }
        // Up to where the text is in the line already.
        let mut done = 0;
        for (space, _) in text.match_indices(' ') {
            let (Some(so_far), Some(rest)) = (text.get(done..space), text.get(space + 1..)) else {
                continue;
            };
            let Some(number) = Written::at_end(so_far) else {
                continue;
            };
            let mut turned = String::new();
            let Some(taken) = turn(&number, rest, &mut turned) else {
                continue;
            };
            // "3 of 90 kg" gives both numbers in the one unit.
            let first = number
                .before
                .strip_suffix(" of ")
                .and_then(Written::at_end)
                .and_then(|first| {
                    let mut both = String::new();
                    turn(&first, rest, &mut both)?;
                    let unit = both.find(' ')?;
                    both.truncate(unit);
                    Some((first.before, both))
                });
            if let Some((before, first)) = first {
                let _ = write!(line, "{before}{first} of ");
            } else {
                line.push_str(number.before);
            }
            line.push_str(&turned);
            done = space + 1 + taken;
        }
        line.push_str(text.get(done..).unwrap_or_default());
        line
    }

    /// Turns what widgets say into these units.
    pub fn reword<'a>(self, widgets: impl Iterator<Item = &'a mut PlacedWidget>) {
        if self == Self::Metric {
            return;
        }
        for placed in widgets {
            match &mut placed.widget {
                Widget::Text { text, .. } => *text = self.line(text),
                Widget::Button { label, .. } | Widget::Progress { label, .. } => {
                    *label = self.line(label);
                }
                Widget::Image { .. } => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metric_lines_stay_as_they_are() {
        let line = "Sailing  12 km/h   wind 20 km/h from the west";
        assert_eq!(Units::Metric.line(line), line);
    }

    #[test]
    fn measures_are_turned_and_the_rest_is_kept() {
        for (metric, imperial) in [
            ("100 km/h   gear 3   2500 rpm", "62 mph   gear 3   2500 rpm"),
            (
                "Sailing  12 km/h   wind 20 km/h from the west",
                "Sailing  7 mph   wind 12 mph from the west",
            ),
            ("09:30  Clear, 20 C", "09:30  Clear, 68 F"),
            ("-10 °C", "14 °F"),
            (
                "Corner Shop: 90 m, about 9 min on foot",
                "Corner Shop: 295 ft, about 9 min on foot",
            ),
            ("Pier: 700 m", "Pier: 0.4 mi"),
            ("Pier: 1.6 km.", "Pier: 1.0 mi."),
            ("57 m up   +2.0 m/s", "187 ft up   +6.6 ft/s"),
            (
                "You carry 3.0 of 90 kg and have $5.",
                "You carry 6.6 of 198 lb and have $5.",
            ),
            ("about 150 metres on", "about 490 feet on"),
            ("Floor: 100 square metres", "Floor: 1076 square feet"),
        ] {
            assert_eq!(Units::Imperial.line(metric), imperial);
        }
    }

    #[test]
    fn what_only_looks_like_a_measure_is_left() {
        for line in [
            "I'm here",
            "Building A1 m",
            "3 more",
            "5 minutes",
            "2 crates",
            "Main St 12",
            " m",
            "",
            "é 3 é",
            "1.2.3 m",
        ] {
            assert_eq!(Units::Imperial.line(line), line);
        }
    }
}
