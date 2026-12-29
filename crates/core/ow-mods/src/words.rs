//! Reading words and numbers that a stranger wrote.

/// The longest identifier, in characters.
const LONGEST_ID: usize = 40;

/// Whether a word can name a mod, a model or a place: lower-case letters,
/// digits and hyphens, and not too many.
pub(crate) fn is_id(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= LONGEST_ID
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// A word that names something, or why it does not.
pub(crate) fn id(word: Option<&str>, what: &str) -> Result<String, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    if is_id(word) {
        Ok(word.to_owned())
    } else {
        Err(format!(
            "{what} is up to {LONGEST_ID} lower-case letters, digits and hyphens, not {word:?}"
        ))
    }
}

/// Characters that are not seen but change how what is beside them is shown,
/// so that a line could read as something it is not.
fn is_hidden(letter: char) -> bool {
    letter.is_control()
        || matches!(letter,
            '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
}

/// Text to be shown to players, of at most `most` characters.
pub(crate) fn shown(text: &str, what: &str, most: usize) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() {
        return Err(format!("{what} is empty"));
    }
    if text.chars().count() > most {
        return Err(format!("{what} is longer than {most} characters"));
    }
    if text.chars().any(is_hidden) {
        return Err(format!("{what} has characters in it that cannot be seen"));
    }
    Ok(text.to_owned())
}

/// A number from `least` to `most`.
pub(crate) fn number(
    word: Option<&str>,
    what: &str,
    (least, most): (f64, f64),
) -> Result<f64, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    match word.parse::<f64>() {
        Ok(value) if (least..=most).contains(&value) => Ok(value),
        Ok(_) => Err(format!("{what} is {least} to {most}, not {word}")),
        Err(_) => Err(format!("{what} is not a number: {word:?}")),
    }
}

/// Fails when a line has more words than it takes.
pub(crate) fn ends<'a>(mut words: impl Iterator<Item = &'a str>) -> Result<(), String> {
    match words.next() {
        Some(word) => Err(format!("too many words, from {word:?}")),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_that_hides_something_is_refused() {
        assert_eq!(shown(" Kite stand ", "a title", 20).unwrap(), "Kite stand");
        assert_eq!(
            shown("Café ñandú 風", "a title", 20).unwrap(),
            "Café ñandú 風"
        );
        for bad in ["", "  ", "a\u{202e}b", "a\u{200b}b", "a\u{7}b", "a\u{feff}"] {
            assert!(shown(bad, "a title", 20).is_err(), "{bad:?}");
        }
        assert!(shown("abcdef", "a title", 5).is_err());
    }

    #[test]
    fn numbers_keep_to_their_range_and_are_finite() {
        let range = (-2.0, 2.0);
        assert_eq!(number(Some("1.5"), "it", range), Ok(1.5));
        for bad in ["nan", "inf", "2.1", "x", "1e999"] {
            assert!(number(Some(bad), "it", range).is_err(), "{bad}");
        }
        assert!(number(None, "it", range).is_err());
    }
}
