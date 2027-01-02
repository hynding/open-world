//! Rule sets.
//!
//! Every number that shapes how the world behaves (how fast a person runs,
//! how much grip a tyre has) has a name and lives in a rule set, not in the
//! logic. A rule set is plain text, one `name value` pair per line, so a
//! player or a scenario can change the feel of the world without code:
//!
//! ```text
//! # Higher jumps and no fall damage.
//! character.jump_height_m 1.2
//! character.fall_damage_per_m_s 0
//! ```
//!
//! Models declare the names they read and their defaults with
//! [`rule_struct!`]; a rule set laid over the defaults gives the values in
//! force. Unknown names are reported, never ignored silently.

mod chance;

pub use chance::ChanceRules;

use std::collections::BTreeMap;
use std::fmt;

/// Why a rule set could not be read.
#[derive(Debug, Clone, PartialEq)]
pub enum RuleError {
    /// A line was not a name followed by a number. Lines count from 1.
    BadLine {
        /// The line number.
        line: usize,
        /// The text of the line.
        text: String,
    },
    /// A value was not a finite number.
    NotFinite {
        /// The rule's name.
        name: String,
    },
    /// A model was given a name it does not read.
    UnknownRule {
        /// The rule's name.
        name: String,
    },
    /// A value was past what the model can work with.
    OutOfRange {
        /// The rule's name.
        name: String,
        /// The value it was given.
        value: f64,
        /// The least it may be.
        least: f64,
        /// The most it may be.
        most: f64,
    },
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadLine { line, text } => {
                write!(f, "line {line} is not a name and a number: {text:?}")
            }
            Self::NotFinite { name } => write!(f, "rule {name} is not a finite number"),
            Self::UnknownRule { name } => write!(f, "no model reads a rule named {name}"),
            Self::OutOfRange {
                name,
                value,
                least,
                most,
            } => write!(f, "rule {name} may be {least} to {most} and not {value}"),
        }
    }
}

impl std::error::Error for RuleError {}

/// What is written of a rule where it is declared.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RuleNote {
    /// The rule's name.
    pub name: &'static str,
    /// What it is, with its unit.
    pub about: &'static str,
    /// The least and the most it may be, if there is such a limit.
    pub range: Option<(f64, f64)>,
}

/// A set of named numbers.
#[derive(Debug, Clone, Default)]
pub struct RuleSet {
    values: BTreeMap<String, f64>,
    /// What is known of them: for each model whose values these are, its rules.
    notes: Vec<&'static [RuleNote]>,
}

/// Two are the same if they name the same rules with the same values.
impl PartialEq for RuleSet {
    fn eq(&self, other: &Self) -> bool {
        self.values == other.values
    }
}

impl RuleSet {
    /// An empty rule set, which changes nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads a rule set from text: one `name value` per line. Blank lines and
    /// anything after a `#` are ignored. A later line for the same name wins.
    pub fn parse(text: &str) -> Result<Self, RuleError> {
        let mut values = BTreeMap::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let mut words = line.split_whitespace();
            let (Some(name), Some(value), None) = (words.next(), words.next(), words.next()) else {
                return Err(RuleError::BadLine {
                    line: index + 1,
                    text: raw.to_owned(),
                });
            };
            let Ok(number) = value.parse::<f64>() else {
                return Err(RuleError::BadLine {
                    line: index + 1,
                    text: raw.to_owned(),
                });
            };
            if !number.is_finite() {
                return Err(RuleError::NotFinite {
                    name: name.to_owned(),
                });
            }
            values.insert(name.to_owned(), number);
        }
        Ok(Self {
            values,
            notes: Vec::new(),
        })
    }

    /// Sets one rule. A value that is not finite is refused.
    pub fn set(&mut self, name: &str, value: f64) -> Result<(), RuleError> {
        if !value.is_finite() {
            return Err(RuleError::NotFinite {
                name: name.to_owned(),
            });
        }
        self.values.insert(name.to_owned(), value);
        Ok(())
    }

    /// The value of a rule, if this set names it.
    pub fn get(&self, name: &str) -> Option<f64> {
        self.values.get(name).copied()
    }

    /// Lays another rule set over this one; its values win.
    pub fn overlay(&mut self, other: &RuleSet) {
        for (name, value) in &other.values {
            self.values.insert(name.clone(), *value);
        }
        self.notes.extend(&other.notes);
    }

    /// Adds what is written of the rules of a model. [`rule_struct!`] does so for its own.
    pub fn add_notes(&mut self, notes: &'static [RuleNote]) {
        self.notes.push(notes);
    }

    /// What is written of a rule of this set, if it is known. A browser build leaves the words
    /// out, which nobody reads there.
    pub fn note(&self, name: &str) -> Option<&'static RuleNote> {
        let mut all = self.notes.iter().copied().flatten();
        all.find(|note| note.name == name)
    }

    /// Every rule in the set, in name order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, f64)> {
        self.values
            .iter()
            .map(|(name, value)| (name.as_str(), *value))
    }

    /// How many rules the set names.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// True when the set names no rule.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// The names in this set that start with `prefix` and are not in `known`.
    pub fn unknown_under<'a>(&'a self, prefix: &str, known: &[&str]) -> Vec<&'a str> {
        self.values
            .keys()
            .map(String::as_str)
            .filter(|name| name.starts_with(prefix) && !known.contains(name))
            .collect()
    }

    /// The set as text that [`RuleSet::parse`] reads back.
    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for (name, value) in &self.values {
            text.push_str(&format!("{name} {value}\n"));
        }
        text
    }
}

/// Declares a struct of tunable numbers, each with a rule name, a default and
/// a description that says its unit.
///
/// Each field has nothing but its documentation before it, which is what [`RuleSet::note`]
/// tells.
///
/// A default may be followed by the least and the most the number may be, as
/// in `share: 0.5 => (0.0, 1.0)`. A rule set that goes past them is refused.
///
/// The struct gets `Default`, `RULES` (every rule name), `apply` (take the
/// values a rule set names, and report names under the struct's prefix that
/// it does not read), `rule_set` and `range`.
#[macro_export]
macro_rules! rule_struct {
    (
        $(#[$meta:meta])*
        pub struct $name:ident under $prefix:literal {
            $(
                $(#[doc = $about:literal])*
                $field:ident: $default:expr $(=> ($least:expr, $most:expr))?,
            )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            $(
                $(#[doc = $about])*
                pub $field: f64,
            )+
        }

        impl Default for $name {
            fn default() -> Self {
                Self { $($field: $default,)+ }
            }
        }

        impl $name {
            /// The name of every rule this model reads.
            pub const RULES: &'static [&'static str] = &[
                $(concat!($prefix, ".", stringify!($field)),)+
            ];

            /// What is written of each of them where they are declared.
            pub const NOTES: &'static [$crate::RuleNote] = &[
                $($crate::RuleNote {
                    name: concat!($prefix, ".", stringify!($field)),
                    about: concat!($($about,)*),
                    range: $crate::first_range!($(($least, $most))?),
                },)+
            ];

            /// Takes the values a rule set names. A name under this model's
            /// prefix that it does not read is an error, so a misspelt rule
            /// is noticed.
            ///
            /// Nothing is taken from a rule set with an error in it.
            pub fn apply(&mut self, rules: &$crate::RuleSet) -> Result<(), $crate::RuleError> {
                if let Some(name) = rules
                    .unknown_under(concat!($prefix, "."), Self::RULES)
                    .first()
                {
                    return Err($crate::RuleError::UnknownRule { name: (*name).to_owned() });
                }
                for name in Self::RULES {
                    if let (Some(value), Some((least, most))) = (rules.get(name), Self::range(name))
                        && !(least..=most).contains(&value)
                    {
                        return Err($crate::RuleError::OutOfRange {
                            name: (*name).to_owned(),
                            value,
                            least,
                            most,
                        });
                    }
                }
                $(
                    if let Some(value) = rules.get(concat!($prefix, ".", stringify!($field))) {
                        self.$field = value;
                    }
                )+
                Ok(())
            }

            /// The least and the most a rule of this model may be, by its name, if there
            /// is such a limit.
            pub fn range(name: &str) -> Option<(f64, f64)> {
                $($(
                    if name == concat!($prefix, ".", stringify!($field)) {
                        return Some(($least, $most));
                    }
                )?)+
                let _ = name;
                None
            }

            /// Every value as a rule set.
            pub fn rule_set(&self) -> $crate::RuleSet {
                let mut rules = $crate::RuleSet::new();
                #[cfg(not(target_arch = "wasm32"))]
                rules.add_notes(Self::NOTES);
                $(
                    // Values that are not finite cannot be written; they are
                    // left out, and the default is used when read back.
                    let _ = rules.set(concat!($prefix, ".", stringify!($field)), self.$field);
                )+
                rules
            }
        }
    };
}

/// The range that a rule is declared with, or `None`. For [`rule_struct!`] alone.
#[doc(hidden)]
#[macro_export]
macro_rules! first_range {
    () => {
        None
    };
    (($least:expr, $most:expr)) => {
        Some(($least, $most))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    rule_struct! {
        /// A model for the tests.
        pub struct Sample under "sample" {
            /// Speed in metres per second.
            speed_m_s: 3.0,
            /// Height in metres.
            height_m: 1.8 => (0.5, 2.5),
        }
    }

    #[test]
    fn text_is_read_with_comments_and_later_lines_winning() {
        let rules = RuleSet::parse("# feel\nsample.speed_m_s 4 # faster\n\nsample.speed_m_s 5.5\n")
            .unwrap();
        assert_eq!(rules.get("sample.speed_m_s"), Some(5.5));
        assert_eq!(rules.len(), 1);
        assert_eq!(RuleSet::parse(&rules.to_text()).unwrap(), rules);
    }

    #[test]
    fn bad_lines_are_refused_with_their_number() {
        assert_eq!(
            RuleSet::parse("a 1\nb\n"),
            Err(RuleError::BadLine {
                line: 2,
                text: "b".to_owned()
            })
        );
        assert!(matches!(
            RuleSet::parse("a one"),
            Err(RuleError::BadLine { line: 1, .. })
        ));
        assert!(matches!(
            RuleSet::parse("a 1 2"),
            Err(RuleError::BadLine { line: 1, .. })
        ));
        assert!(matches!(
            RuleSet::parse("a inf"),
            Err(RuleError::NotFinite { .. })
        ));
    }

    #[test]
    fn a_model_takes_its_rules_and_refuses_misspelt_ones() {
        let mut sample = Sample::default();
        let rules = RuleSet::parse("sample.height_m 2\nother.thing 9\n").unwrap();
        sample.apply(&rules).unwrap();
        assert_eq!(sample.height_m, 2.0);
        assert_eq!(sample.speed_m_s, 3.0);
        let wrong = RuleSet::parse("sample.hieght_m 2").unwrap();
        assert_eq!(
            sample.apply(&wrong),
            Err(RuleError::UnknownRule {
                name: "sample.hieght_m".to_owned()
            })
        );
        assert_eq!(Sample::RULES, ["sample.speed_m_s", "sample.height_m"]);
        let mut back = Sample::default();
        back.apply(&sample.rule_set()).unwrap();
        assert_eq!(back, sample);
    }

    #[test]
    fn a_value_past_its_range_is_refused_and_nothing_is_taken() {
        let mut sample = Sample::default();
        let wrong = RuleSet::parse("sample.speed_m_s 9\nsample.height_m 40").unwrap();
        let refused = sample.apply(&wrong).unwrap_err();
        assert_eq!(
            refused.to_string(),
            "rule sample.height_m may be 0.5 to 2.5 and not 40"
        );
        assert_eq!(sample, Sample::default());
        assert_eq!(Sample::range("sample.height_m"), Some((0.5, 2.5)));
        assert_eq!(Sample::range("sample.speed_m_s"), None);
    }

    #[test]
    fn overlays_win() {
        let mut base = RuleSet::parse("a 1\nb 2").unwrap();
        base.overlay(&RuleSet::parse("b 3\nc 4").unwrap());
        assert_eq!(
            base.iter().collect::<Vec<_>>(),
            [("a", 1.0), ("b", 3.0), ("c", 4.0)]
        );
    }

    #[test]
    fn what_is_written_of_a_rule_goes_with_it() {
        let mut all = RuleSet::parse("other.thing 1").unwrap();
        all.overlay(&Sample::default().rule_set());
        let note = all.note("sample.height_m").unwrap();
        assert_eq!(note.about, " Height in metres.");
        assert_eq!(note.range, Some((0.5, 2.5)));
        assert_eq!(all.note("sample.speed_m_s").unwrap().range, None);
        assert!(all.note("other.thing").is_none());
        // It is no part of what a set says.
        let read = RuleSet::parse(&all.to_text()).unwrap();
        assert_eq!(read, all);
    }
}
