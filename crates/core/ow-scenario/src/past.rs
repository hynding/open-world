//! What came of earlier missions, for later ones to ask about.
//!
//! Each mission somebody has been through leaves behind how it ended and what was noted on the
//! way. A later one can wait for that, have people say other things because of it, and lead
//! elsewhere. It is asked about in facts:
//!
//! - `lost-ring` is that they have been through that mission;
//! - `lost-ring/returned` is that it ended so, or that this was noted in it.
//!
//! ```text
//! scenario two-rings
//! title Two rings
//! story the-rings
//! after lost-ring
//! cast rosa 34.0101 -118.4960 180 | Rosa Delgado
//! step call rosa | Answer your phone.
//! say It is Rosa. You brought me my ring back, remember?
//! need done lost-ring/returned
//! say It is Rosa. My ring has turned up, no thanks to you.
//! need not-done lost-ring/returned
//! answer What can I do for you?
//! answer I am busy.
//! then leave
//! ```
//!
//! An `after` line has one fact or several, any of which will do, and a mission with more than
//! one such line waits for all of them. Missions of one `story` have their people in common:
//! whoever goes by the same word in two of them is the same person, looks the same and thinks
//! of a player what they came to think of them.
//!
//! To try a later mission as if an earlier one had gone some way, `supposing lost-ring/kept`
//! has it be so for that mission alone.

use std::collections::{BTreeMap, BTreeSet};

/// What stands between a mission and how it went in a fact.
const OF: char = '/';

/// How a mission somebody has been through went.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Went {
    /// The word of its ending.
    pub ending: String,
    /// What had been noted by then.
    pub notes: BTreeSet<String>,
}

/// The missions somebody has been through, and how each went when they were last.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Past {
    missions: BTreeMap<String, Went>,
}

impl Past {
    /// A past in which all of these facts hold, and nothing else.
    pub fn supposing<'a>(facts: impl IntoIterator<Item = &'a String>) -> Self {
        let mut past = Self::default();
        for fact in facts {
            let (mission, word) = halves(fact);
            let went = past.missions.entry(mission.to_owned()).or_default();
            went.notes.extend(word.map(str::to_owned));
        }
        past
    }

    /// Takes in how a mission went, in place of how it did any time before.
    pub fn went(&mut self, mission: &str, went: Went) {
        self.missions.insert(mission.to_owned(), went);
    }

    /// How a mission went; `None` for one they have not been through.
    pub fn of(&self, mission: &str) -> Option<&Went> {
        self.missions.get(mission)
    }

    /// Each mission they have been through and how it went, by the word it is known by.
    pub fn all(&self) -> impl Iterator<Item = (&str, &Went)> {
        self.missions.iter().map(|(id, went)| (id.as_str(), went))
    }

    /// Whether a fact holds.
    pub fn holds(&self, fact: &str) -> bool {
        let (mission, word) = halves(fact);
        self.missions.get(mission).is_some_and(|went| {
            word.is_none_or(|word| went.ending == word || went.notes.contains(word))
        })
    }

    /// This past with the facts of another that are not in it.
    #[must_use]
    pub fn with(mut self, other: Self) -> Self {
        for (mission, more) in other.missions {
            match self.missions.get_mut(&mission) {
                Some(went) => went.notes.extend(more.notes),
                None => {
                    self.missions.insert(mission, more);
                }
            }
        }
        self
    }
}

/// The mission a fact is about, and how it has to have gone if it says so.
pub(crate) fn halves(fact: &str) -> (&str, Option<&str>) {
    match fact.split_once(OF) {
        Some((mission, word)) => (mission, Some(word)),
        None => (fact, None),
    }
}

/// Reads a fact.
pub(crate) fn fact(word: Option<&str>) -> Result<String, String> {
    let word = word.ok_or("the earlier mission is missing")?;
    let (mission, went) = halves(word);
    // A mission may be called anything that is one word, as it is where it begins.
    let is_plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-' || letter == '_';
    let is_word = |word: &str| !word.is_empty() && word.chars().all(is_plain);
    if is_word(mission) && went.is_none_or(is_word) {
        Ok(word.to_owned())
    } else {
        Err(format!(
            "{word:?} is not a mission, nor one and how it went, such as lost-ring/returned"
        ))
    }
}

/// What has to be so of what came before on a way through a mission, and what not, where nobody
/// knows yet what did.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Supposed {
    /// The facts that hold.
    pub(crate) holds: BTreeSet<String>,
    /// The facts that do not.
    pub(crate) fails: BTreeSet<String>,
}

impl Supposed {
    /// Takes a fact to hold, or not to. Returns whether that goes with all before.
    pub(crate) fn suppose(&mut self, fact: &str, holds: bool) -> bool {
        let (mission, word) = halves(fact);
        let clashes = if holds {
            self.fails.contains(fact) || self.fails.contains(mission)
        } else if word.is_some() {
            self.holds.contains(fact)
        } else {
            self.holds.iter().any(|other| halves(other).0 == mission)
        };
        if !clashes {
            let all = if holds {
                &mut self.holds
            } else {
                &mut self.fails
            };
            all.insert(fact.to_owned());
        }
        !clashes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn past(facts: &[&str]) -> Past {
        Past::supposing(&facts.iter().map(|it| (*it).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn a_fact_is_a_mission_or_how_it_went() {
        let mut past = past(&["ring/kind"]);
        assert!(past.holds("ring") && past.holds("ring/kind"));
        assert!(!past.holds("ring/kept") && !past.holds("tail"));
        let notes = BTreeSet::from(["late".to_owned()]);
        let ending = "kept".to_owned();
        past.went("ring", Went { ending, notes });
        assert!(past.holds("ring/kept") && past.holds("ring/late"));
        assert!(!past.holds("ring/kind"), "it went otherwise the last time");
        for bad in ["", "/kept", "ring/", "a b", "a/b/c"] {
            assert!(fact(Some(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn what_is_supposed_has_to_go_together() {
        let mut supposed = Supposed::default();
        assert!(supposed.suppose("ring/kept", true));
        assert!(!supposed.suppose("ring", false));
        assert!(!supposed.suppose("ring/kept", false));
        assert!(supposed.suppose("ring/returned", false));
        assert!(supposed.suppose("tail", false));
        assert!(!supposed.suppose("tail/seen", true));
    }
}
