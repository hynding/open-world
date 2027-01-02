//! The language a player reads.
//!
//! Every line of the game is written in English, by the server as well, which
//! never hears of settings. Another language is a book of phrases: each line is
//! looked up as it is shown, whole if the book has it, and otherwise a sentence
//! or a part of one at a time. What a book does not have stays in English, so
//! that a player reads too much rather than too little.

use crate::play::text_width_px;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::PlayerStatus;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// The phrases in Spanish.
const SPANISH: &str = include_str!("es.phrases");
/// The phrases in Arabic.
const ARABIC: &str = include_str!("ar.phrases");
/// What stands in a phrase for whatever is there.
const GAP: &str = "{}";
/// How deep a phrase inside a phrase is looked up.
const DEEPEST: usize = 6;
/// Where a line may be cut between sentences, the widest cut first.
const SENTENCES: [&str; 6] = ["\n", "   ", "  ", ". ", "! ", "? "];
/// Where a sentence may be cut to look its parts up, the widest cut first.
const CLAUSES: [&str; 4] = ["; ", ": ", ", ", " and "];
/// The units a length is written with. They stay with their number.
const LENGTHS: [&str; 4] = ["m", "km", "ft", "mi"];
/// How wide the label of a button can be, in logical pixels: they stand 60 apart.
const LABEL_WIDE_PX: f32 = 54.0;
/// How many lines already looked up are remembered.
const REMEMBERED: usize = 512;

/// A language the game can be read in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    /// English, as the game is written.
    #[default]
    English,
    /// Spanish.
    Spanish,
    /// Arabic.
    Arabic,
}

impl Language {
    /// Every language, in the order they are offered.
    pub const ALL: [Self; 3] = [Self::English, Self::Spanish, Self::Arabic];

    /// What the language calls itself.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Spanish => "Español",
            Self::Arabic => "العربية",
        }
    }

    /// Its tag, as in BCP 47.
    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Spanish => "es",
            Self::Arabic => "ar",
        }
    }

    /// Whether it is read from the right to the left, and the screen laid out that way.
    pub fn is_from_the_right(self) -> bool {
        self == Self::Arabic
    }

    /// The language with a tag such as "es" or "es-MX", if the game has it.
    pub fn of_tag(tag: &str) -> Option<Self> {
        let primary = tag.split(['-', '_', '.']).next()?;
        Self::ALL
            .into_iter()
            .find(|language| language.tag().eq_ignore_ascii_case(primary))
    }

    /// The language offered after this one, going round.
    pub(super) fn next(self) -> Self {
        match self {
            Self::English => Self::Spanish,
            Self::Spanish => Self::Arabic,
            Self::Arabic => Self::English,
        }
    }

    /// A line of the game in this language, by the game's own book alone.
    pub fn line(self, text: &str) -> String {
        static BOOKS: OnceLock<Phrasebooks> = OnceLock::new();
        BOOKS.get_or_init(Phrasebooks::default).line(self, text)
    }

    /// What the game's own book says for one whole phrase, without reading the book.
    ///
    /// To read a book takes some milliseconds and keeps it in memory, too much only to know a
    /// line of a language that nobody here reads.
    pub(crate) fn whole_phrase(self, phrase: &str) -> Option<&'static str> {
        let book: &'static str = match self {
            Self::English => return None,
            Self::Spanish => SPANISH,
            Self::Arabic => ARABIC,
        };
        let mut entries = book.lines().rev();
        entries.find_map(|line| line.strip_prefix(phrase)?.strip_prefix(" = "))
    }
}

/// The books of phrases that a player reads by: the game's own, and what the world they are in
/// adds for its missions, its guides and its places.
///
/// A copy reads from the same books. A book is read when something is first looked up in it.
#[derive(Debug, Clone, Default)]
pub struct Phrasebooks {
    added: Vec<(Language, Arc<str>)>,
    read: Arc<[OnceLock<Phrasebook>; 2]>,
}

impl PartialEq for Phrasebooks {
    fn eq(&self, other: &Self) -> bool {
        self.added == other.added
    }
}

impl Phrasebooks {
    /// The same books with more phrases in one of them, a line `ENGLISH = SAID` for each.
    /// English has no book, so that what is added to it is never looked at.
    pub fn with(mut self, language: Language, phrases: &str) -> Self {
        self.added.push((language, phrases.into()));
        self.read = Arc::default();
        self
    }

    fn book(&self, language: Language) -> Option<&Phrasebook> {
        let [spanish, arabic] = &*self.read;
        let (book, own) = match language {
            Language::English => return None,
            Language::Spanish => (spanish, SPANISH),
            Language::Arabic => (arabic, ARABIC),
        };
        Some(book.get_or_init(|| {
            let added = self.added.iter().filter(|(of, _)| *of == language);
            let added = added.flat_map(|(_, phrases)| phrases.lines());
            Phrasebook::read(own.lines().chain(added))
        }))
    }

    /// A line of the game in a language.
    pub fn line(&self, language: Language, text: &str) -> String {
        self.book(language)
            .and_then(|book| book.say(text, 0))
            .unwrap_or_else(|| text.to_owned())
    }
}

/// Lines in the language of a player, remembered while they are on the screen.
#[derive(Debug, Default)]
pub(crate) struct Interpreter {
    language: Language,
    books: Phrasebooks,
    said: RefCell<HashMap<String, String>>,
}

impl Interpreter {
    /// Speaks a language from now on, by these books.
    pub(crate) fn speak(&mut self, language: Language, books: &Phrasebooks) {
        if self.language != language || self.books != *books {
            self.language = language;
            self.books.clone_from(books);
            self.said.get_mut().clear();
        }
    }

    /// Puts a line in the language.
    pub(crate) fn turn(&self, line: &mut String) {
        if self.language == Language::English || line.is_empty() {
            return;
        }
        let mut remembered = self.said.borrow_mut();
        if let Some(said) = remembered.get(line.as_str()) {
            line.clone_from(said);
            return;
        }
        if remembered.len() >= REMEMBERED {
            remembered.clear();
        }
        let said = self.books.line(self.language, line);
        remembered.insert(std::mem::replace(line, said.clone()), said);
    }

    /// What a player is told, in the language. `None` when it reads well as it is.
    pub(crate) fn status(&self, status: &PlayerStatus) -> Option<PlayerStatus> {
        if self.language == Language::English {
            return None;
        }
        let mut told = status.clone();
        for line in [
            &mut told.prompt,
            &mut told.scenario_title,
            &mut told.scenario_text,
        ]
        .into_iter()
        .chain(&mut told.panel)
        {
            self.turn(line);
        }
        Some(told)
    }

    /// Puts the labels of buttons on the screen in the language, each about the same
    /// middle as before and no wider than there is room for.
    pub(crate) fn label(&self, widgets: &mut [PlacedWidget]) {
        if self.language == Language::English {
            return;
        }
        for placed in widgets {
            let Widget::Text { text, size_px, .. } = &mut placed.widget else {
                continue;
            };
            let was_px = text_width_px(text, *size_px);
            self.turn(text);
            let is_px = text_width_px(text, *size_px);
            let share = (was_px.max(LABEL_WIDE_PX) / is_px.max(1.0)).min(1.0);
            *size_px *= share;
            placed.offset_px[0] += (was_px - is_px * share) * 0.5;
        }
    }

    /// Puts the words of widgets in the language.
    pub(crate) fn reword<'a>(&self, widgets: impl Iterator<Item = &'a mut PlacedWidget>) {
        if self.language == Language::English {
            return;
        }
        for placed in widgets {
            match &mut placed.widget {
                Widget::Text { text, size_px, .. } => {
                    let was_px = text_width_px(text, *size_px);
                    self.turn(text);
                    // Those over the bars keep their middle.
                    if placed.anchor == Anchor::BottomCenter {
                        placed.offset_px[0] += (was_px - text_width_px(text, *size_px)) * 0.5;
                    }
                }
                Widget::Button { label, .. } | Widget::Progress { label, .. } => self.turn(label),
                _ => {}
            }
        }
    }
}

/// A phrase with gaps in it.
#[derive(Debug)]
struct Pattern {
    /// The words around the gaps, one more than there are gaps.
    around: Vec<String>,
    said: String,
}

/// Phrases of the game and how they are said in another language.
#[derive(Debug)]
struct Phrasebook {
    whole: HashMap<String, String>,
    /// Those with gaps, the ones with the most words first.
    patterns: Vec<Pattern>,
}

impl Phrasebook {
    fn read<'a>(lines: impl Iterator<Item = &'a str>) -> Self {
        let mut whole = HashMap::new();
        let mut patterns = Vec::new();
        let mut twins: Vec<[&str; 4]> = Vec::new();
        for line in lines {
            if line.starts_with('#') {
                continue;
            }
            let Some((phrase, said)) = line.split_once(" = ") else {
                continue;
            };
            if let Some(words) = phrase.strip_prefix("~ ") {
                if let (Some((word, twin)), Some((said, twin_said))) =
                    (words.split_once(' '), said.split_once(' '))
                {
                    twins.push([word, twin, said, twin_said]);
                }
                continue;
            }
            let mut add = |phrase: &str, said: &str| {
                if phrase.contains(GAP) {
                    patterns.push(Pattern {
                        around: phrase.split(GAP).map(str::to_owned).collect(),
                        said: said.to_owned(),
                    });
                } else {
                    whole.insert(phrase.to_owned(), said.to_owned());
                }
            };
            add(phrase, said);
            for [word, twin, word_said, twin_said] in &twins {
                if phrase.split(' ').any(|part| part == *word) {
                    add(
                        &phrase.replace(word, twin),
                        &said.replace(word_said, twin_said),
                    );
                }
            }
        }
        patterns.sort_by_key(|pattern: &Pattern| {
            std::cmp::Reverse(pattern.around.iter().map(String::len).sum::<usize>())
        });
        Self { whole, patterns }
    }

    /// A line in the language, or `None` when nothing of it is in the book.
    fn say(&self, text: &str, depth: usize) -> Option<String> {
        if depth > DEEPEST || !text.contains(char::is_alphabetic) {
            return None;
        }
        if let Some(said) = self.whole.get(text) {
            return Some(said.clone());
        }
        // What somebody says may be several sentences that the book has together.
        if let Some((who, words)) = text.split_once(": ")
            && words.contains(['.', '!', '?'])
            && let Some(said) = self.whole.get(words)
        {
            let who = self.say(who, depth + 1).unwrap_or_else(|| who.to_owned());
            return Some(format!("{who}: {said}"));
        }
        // The book leaves out the full stop at the end of a sentence.
        if let Some(sentence) = text.strip_suffix('.').filter(|rest| !rest.ends_with('.')) {
            return self.say(sentence, depth).map(|said| said + ".");
        }
        // The number of a line in a list is not part of what the line says.
        if let Some((number, line)) = text
            .split_once(' ')
            .filter(|(number, _)| number.parse::<u32>().is_ok())
            && let Some(said) = self.known(line, depth)
        {
            return Some(format!("{number} {said}"));
        }
        self.known(text, depth)
            .or_else(|| {
                self.known(&turn_first(text)?, depth)
                    .map(|said| like(&said, text))
            })
            .or_else(|| self.sentences(text, depth))
            .or_else(|| self.cut(text, &SENTENCES, depth))
            .or_else(|| self.shorn(text, depth))
            .or_else(|| self.cut(text, &CLAUSES, depth))
    }

    /// A line the book has as it stands, or with something in its gaps.
    fn known(&self, text: &str, depth: usize) -> Option<String> {
        if let Some(said) = self.whole.get(text) {
            return Some(said.clone());
        }
        let mut found = Vec::new();
        self.patterns.iter().find_map(|pattern| {
            found.clear();
            let [first, rest @ ..] = pattern.around.as_slice() else {
                return None;
            };
            let inside = text.strip_prefix(first.as_str())?;
            // Two gaps with only a space between them can be filled in more ways than
            // one: best with what the book knows.
            let sure = rest.iter().any(|between| between == " ")
                && fill(rest, inside, &mut found, &|part| {
                    self.reads(part, depth + 1)
                });
            let filled = sure || fill(rest, inside, &mut found, &|_| true);
            filled.then(|| {
                let parts: Vec<String> = found
                    .iter()
                    .map(|part| {
                        self.say(part, depth + 1)
                            .unwrap_or_else(|| (*part).to_owned())
                    })
                    .collect();
                fitted(&pattern.said, &parts)
            })
        })
    }

    /// Whether something that fills a gap is a number or in the book.
    fn reads(&self, part: &str, depth: usize) -> bool {
        !part.contains(char::is_alphabetic) || self.say(part, depth).is_some()
    }

    /// A line without what stands around it: its number in a list, brackets, spaces,
    /// or the mark at its end.
    fn shorn(&self, text: &str, depth: usize) -> Option<String> {
        let numbered = text
            .split_once(' ')
            .filter(|(first, _)| *first == ">" || first.parse::<u32>().is_ok())
            .map(|(first, _)| first.len() + 1);
        let bracketed = (text.starts_with('[') && text.ends_with(']')).then_some(1);
        let spaced = text.len() - text.trim_start().len();
        let from = numbered.or(bracketed).unwrap_or(spaced);
        let to = if bracketed.is_some() {
            text.len() - 1
        } else if from > 0 {
            // The mark at the end may belong to the phrase: that is seen to next.
            text.len()
        } else {
            text.trim_end_matches([' ', '.', ',', ':', ';', '!', '?'])
                .len()
        };
        let (before, inside, after) = (text.get(..from)?, text.get(from..to)?, text.get(to..)?);
        if before.is_empty() && after.is_empty() {
            return None;
        }
        let said = self.say(inside, depth + 1)?;
        Some(format!("{before}{said}{after}"))
    }

    /// A line that begins with sentences the book has together, and what follows them.
    fn sentences(&self, text: &str, depth: usize) -> Option<String> {
        text.rmatch_indices(' ')
            .map(|(at, _)| text.split_at(at))
            .filter(|(before, _)| before.ends_with(['.', '!', '?']))
            .find_map(|(before, after)| {
                // The book leaves out the last full stop.
                let (words, stop) = match before.strip_suffix('.') {
                    Some(words) => (words, "."),
                    None => (before, ""),
                };
                let said = self.whole.get(words)?;
                let after = after.trim_start();
                let rest = self.say(after, depth);
                let rest = rest.as_deref().unwrap_or(after);
                Some(format!("{said}{stop} {rest}"))
            })
    }

    fn cut(&self, text: &str, at: &[&str], depth: usize) -> Option<String> {
        at.iter().find_map(|cut| self.in_parts(text, cut, depth))
    }

    /// A line cut in two, each part looked up by itself. Joined by "and", both must be
    /// in the book: names have the word in them too.
    fn in_parts(&self, text: &str, cut: &str, depth: usize) -> Option<String> {
        // The mark that ends a sentence stays with it.
        let ends = usize::from(cut.starts_with(['.', '!', '?']));
        let at = text.find(cut)?;
        let (before, after) = (text.get(..at + ends)?, text.get(at + cut.len()..)?);
        let (first, rest) = (self.say(before, depth), self.say(after, depth));
        if let Some(word) = cut.strip_prefix(' ').and_then(|cut| cut.strip_suffix(' '))
            && !word.trim().is_empty()
        {
            let word = self.whole.get(word)?;
            return Some(format!("{} {word} {}", first?, rest?));
        }
        if first.is_none() && rest.is_none() {
            return None;
        }
        Some(format!(
            "{}{}{}",
            first.as_deref().unwrap_or(before),
            cut.get(ends..)?,
            rest.as_deref().unwrap_or(after)
        ))
    }
}

/// Whether a text reads as words around gaps, with what is in each gap added to
/// `found`. What fills a gap is never empty, never more than a sentence, and only what
/// `may` allows.
fn fill<'a>(
    around: &[String],
    text: &'a str,
    found: &mut Vec<&'a str>,
    may: &dyn Fn(&str) -> bool,
) -> bool {
    let fits = |part: &str| {
        !part.is_empty()
            && ![". ", "! ", "? ", "\n", "   "]
                .iter()
                .any(|end| part.contains(end))
            && may(part)
    };
    match around {
        [] => false,
        [last] => text
            .strip_suffix(last.as_str())
            .filter(|part| fits(part))
            .inspect(|part| found.push(part))
            .is_some(),
        [next, rest @ ..] => text.match_indices(next.as_str()).any(|(at, _)| {
            let (Some(part), Some(after)) = (text.get(..at), text.get(at + next.len()..)) else {
                return false;
            };
            // The space after a full stop is between sentences, not within the phrase.
            let is_an_end = next.starts_with(' ') && part.ends_with(['.', '!', '?']);
            let is_a_length = next == " "
                && part.ends_with(|last: char| last.is_ascii_digit())
                && after
                    .split(' ')
                    .next()
                    .is_some_and(|word| LENGTHS.contains(&word));
            if is_an_end || is_a_length || !fits(part) {
                return false;
            }
            let had = found.len();
            found.push(part);
            let filled = fill(rest, after, found, may);
            if !filled {
                found.truncate(had);
            }
            filled
        }),
    }
}

/// A phrase with its gaps filled in turn.
fn fitted(phrase: &str, parts: &[String]) -> String {
    let mut text = String::with_capacity(phrase.len());
    let mut parts = parts.iter();
    for (place, words) in phrase.split(GAP).enumerate() {
        if place > 0 {
            text.push_str(parts.next().map_or(GAP, String::as_str));
        }
        text.push_str(words);
    }
    text
}

/// A text with its first letter small if it was a capital, and the other way round.
/// `None` for one that begins with something else.
fn turn_first(text: &str) -> Option<String> {
    let first = text.chars().next().filter(|first| first.is_alphabetic())?;
    let turned = if first.is_uppercase() {
        first.to_lowercase().to_string()
    } else {
        first.to_uppercase().to_string()
    };
    Some(turned + text.get(first.len_utf8()..)?)
}

/// A text whose first letter is a capital if that of another is.
fn like(said: &str, other: &str) -> String {
    let capital = other.starts_with(char::is_uppercase);
    let Some((at, first)) = said
        .char_indices()
        .find(|(_, letter)| !matches!(letter, '¿' | '¡' | '"'))
    else {
        return said.to_owned();
    };
    if first.is_uppercase() == capital || !first.is_alphabetic() {
        return said.to_owned();
    }
    let (before, rest) = said.split_at(at);
    turn_first(rest).map_or_else(|| said.to_owned(), |rest| format!("{before}{rest}"))
}

#[cfg(test)]
mod tests;
