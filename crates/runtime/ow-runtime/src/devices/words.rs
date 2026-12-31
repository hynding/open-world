//! Prompts that name keys, said again for a player who has none.

use ow_port_platform::Key;

/// The key a word of a prompt names, if it can only be one.
fn key_named(word: &str) -> Option<Key> {
    Some(match word {
        "E" => Key::E,
        "F" => Key::F,
        "G" => Key::G,
        "Q" => Key::Q,
        "R" => Key::R,
        "C" => Key::C,
        "X" => Key::X,
        "B" => Key::B,
        "V" => Key::V,
        "W" => Key::W,
        "S" => Key::S,
        "D" => Key::D,
        "Space" => Key::Space,
        _ => return None,
    })
}

/// The key a word names only straight after "Press": alone they are words
/// like any other, or numbers.
fn key_pressed(word: &str) -> Option<Key> {
    match word {
        "I" => Some(Key::I),
        "A" => Some(Key::A),
        "T" => Some(Key::T),
        _ => super::digit_key(word),
    }
}

/// The letters a prompt says to press, as in "Press E to get out, Q to be there at once".
pub(super) fn letters_in(prompt: &str) -> impl Iterator<Item = (&str, Key)> {
    let words = || prompt.split(' ');
    let before = std::iter::once("").chain(words());
    let after = words().skip(1).chain(std::iter::once(""));
    before
        .zip(words())
        .zip(after)
        .filter(|((before, _), after)| matches!(*before, "Press" | "press") || *after == "to")
        .filter_map(|((_, word), _)| {
            let letter = word.trim_end_matches([',', '.', ';', ':']);
            Some((letter, key_named(letter)?))
        })
        .filter(|(letter, _)| letter.len() == 1)
}

/// A prompt with the keys in it called what `name` calls them, and "Press"
/// said as `verb` if one is given. A key without a name is left as it is.
pub(super) fn reword(
    prompt: &str,
    verb: Option<&str>,
    name: &dyn Fn(Key) -> Option<String>,
) -> String {
    let words: Vec<&str> = prompt.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let mut at = 0;
    let mut after_press = false;
    while let Some(word) = words.get(at) {
        let next = |on: usize| words.get(at + on).copied();
        // "W and S", "A and D": one thing on anything with a stick.
        let pair = match (*word, next(1), next(2)) {
            ("W", Some("and"), Some("S")) => name(Key::W),
            ("A", Some("and"), Some("D")) => name(Key::A),
            _ => None,
        };
        if let Some(stick) = pair {
            out.push(stick);
            at += 3;
            after_press = false;
            continue;
        }
        let core = word.trim_end_matches([',', '.', ';', ':']);
        let tail = word.strip_prefix(core).unwrap_or("");
        // "F Street" is a place, unless it is what to press.
        let titled = tail.is_empty()
            && next(1).is_some_and(|next| next.chars().next().is_some_and(char::is_uppercase));
        let key = if after_press {
            key_named(core).or_else(|| key_pressed(core))
        } else {
            key_named(core).filter(|_| !titled)
        };
        let presses = matches!(*word, "Press" | "press");
        out.push(match (key.and_then(name), verb) {
            (Some(name), _) => format!("{name}{tail}"),
            (None, Some(verb)) if presses => {
                if *word == "press" {
                    verb.to_lowercase()
                } else {
                    verb.to_owned()
                }
            }
            _ => (*word).to_owned(),
        });
        after_press = presses;
        at += 1;
    }
    let mut text = out.join(" ");
    // A name that opens the prompt opens it with a capital.
    if prompt.chars().next().is_some_and(char::is_uppercase)
        && let Some(first) = text.get(..1)
    {
        let first = first.to_uppercase();
        text.replace_range(..1, &first);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(key: Key) -> Option<String> {
        Some(
            match key {
                Key::E => "X",
                Key::Q => "LB",
                Key::I => "D-pad up",
                Key::Space => "A",
                Key::F => "Y",
                Key::C => "B",
                Key::A | Key::W => "the left stick",
                Key::Digit3 => "D-pad right",
                _ => return None,
            }
            .to_owned(),
        )
    }

    #[test]
    fn the_letters_to_press_are_found_in_a_prompt() {
        let letters = |prompt: &'static str| letters_in(prompt).map(|it| it.0).collect::<Vec<_>>();
        let cab = "To the pier: 1.2 km. Press E to get out, Q to be there at once";
        assert_eq!(letters(cab), ["E", "Q"]);
        assert_eq!(letters("Dip the bucket in water. Press F to wind it in"), ["F"]);
        assert!(letters("G Street is closed. Press Space, or 3 to wait").is_empty());
    }

    fn say(prompt: &str) -> String {
        reword(prompt, None, &pad)
    }

    #[test]
    fn keys_are_renamed_and_words_are_not() {
        assert_eq!(
            say("Q passes, Space and Q strikes it over"),
            "LB passes, A and LB strikes it over"
        );
        assert_eq!(
            say("Torch: yours. Press I to see what you carry."),
            "Torch: yours. Press D-pad up to see what you carry."
        );
        assert_eq!(
            say("A bite! Press E to strike"),
            "A bite! Press X to strike"
        );
        assert_eq!(
            say("Nothing I can think of, sorry."),
            "Nothing I can think of, sorry."
        );
        assert_eq!(
            say("A and D trim along the wave, C comes off"),
            "The left stick trim along the wave, B comes off"
        );
        assert_eq!(
            say("Press E to shop at F Street Books"),
            "Press X to shop at F Street Books"
        );
        assert_eq!(
            say("Press 3 to fill it up for $40, E to get out"),
            "Press D-pad right to fill it up for $40, X to get out"
        );
        // What has no other name keeps the one it has.
        assert_eq!(say("Press G to let go"), "Press G to let go");
        assert_eq!(say(""), "");
    }

    #[test]
    fn a_screen_is_tapped() {
        let tapped = reword("press E in the air", Some("Tap"), &|_| {
            Some("Use".to_owned())
        });
        assert_eq!(tapped, "tap Use in the air");
    }
}
