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
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadLine { line, text } => {
                write!(f, "line {line} is not a name and a number: {text:?}")
            }
            Self::NotFinite { name } => write!(f, "rule {name} is not a finite number"),
            Self::UnknownRule { name } => write!(f, "no model reads a rule named {name}"),
        }
    }
}

impl std::error::Error for RuleError {}

/// A set of named numbers.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RuleSet {
    values: BTreeMap<String, f64>,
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
        Ok(Self { values })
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
/// The struct gets `Default`, `RULES` (every rule name), `apply` (take the
/// values a rule set names, and report names under the struct's prefix that
/// it does not read) and `rule_set`.
#[macro_export]
macro_rules! rule_struct {
    (
        $(#[$meta:meta])*
        pub struct $name:ident under $prefix:literal {
            $(
                $(#[$field_meta:meta])*
                $field:ident: $default:expr,
            )+
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $name {
            $(
                $(#[$field_meta])*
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

            /// Takes the values a rule set names. A name under this model's
            /// prefix that it does not read is an error, so a misspelt rule
            /// is noticed.
            pub fn apply(&mut self, rules: &$crate::RuleSet) -> Result<(), $crate::RuleError> {
                if let Some(name) = rules
                    .unknown_under(concat!($prefix, "."), Self::RULES)
                    .first()
                {
                    return Err($crate::RuleError::UnknownRule { name: (*name).to_owned() });
                }
                $(
                    if let Some(value) = rules.get(concat!($prefix, ".", stringify!($field))) {
                        self.$field = value;
                    }
                )+
                Ok(())
            }

            /// Every value as a rule set.
            pub fn rule_set(&self) -> $crate::RuleSet {
                let mut rules = $crate::RuleSet::new();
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

#[cfg(test)]
mod tests {
    use super::*;

    rule_struct! {
        /// A model for the tests.
        pub struct Sample under "sample" {
            /// Speed in metres per second.
            speed_m_s: 3.0,
            /// Height in metres.
            height_m: 1.8,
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
    fn overlays_win() {
        let mut base = RuleSet::parse("a 1\nb 2").unwrap();
        base.overlay(&RuleSet::parse("b 3\nc 4").unwrap());
        assert_eq!(
            base.iter().collect::<Vec<_>>(),
            [("a", 1.0), ("b", 3.0), ("c", 4.0)]
        );
    }
}
