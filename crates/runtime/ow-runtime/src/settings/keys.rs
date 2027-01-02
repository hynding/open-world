//! The player's own keys: which key does what another one usually does.

use ow_port_platform::Key;
use std::fmt::Write as _;

/// Everything a key can be chosen for: what it is called, its name where
/// settings are kept, and the key it is on unless the player chose another.
pub const ACTIONS: &[(&str, &str, Key)] = &[
    ("Forward", "forward", Key::W),
    ("Back", "back", Key::S),
    ("Left", "left", Key::A),
    ("Right", "right", Key::D),
    ("Run", "run", Key::ShiftLeft),
    ("Jump or handbrake", "jump", Key::Space),
    ("Crouch or dive", "crouch", Key::C),
    ("Use", "use", Key::E),
    ("Wings and packs", "gear", Key::F),
    ("Grappling hook", "hook", Key::G),
    ("Push or lift", "push", Key::Q),
    ("Strike or throw", "strike", Key::R),
    ("Guard", "guard", Key::X),
    ("Speak", "speak", Key::B),
    ("Change the view", "view", Key::V),
    ("Belongings", "belongings", Key::I),
    ("Wheel of what you can hold", "wheel", Key::Tab),
    ("Phone", "phone", Key::N),
    ("Map", "map", Key::M),
    ("Place names", "names", Key::L),
    ("Look closer", "closer", Key::Semicolon),
    ("Pin in the map", "pin", Key::K),
    ("Find a place", "find", Key::T),
    ("Photo mode", "photo", Key::P),
    ("Challenges", "runs", Key::U),
    ("Friends", "friends", Key::Y),
    ("Mark for friends", "mark", Key::J),
    ("Step out of the world", "leave", Key::Z),
    ("What you can do here", "help", Key::H),
    ("Settings", "settings", Key::O),
    ("Look at and change things", "inspect", Key::Backquote),
];

/// Keys that keep their meaning: they choose from lists, spell and get out.
fn is_fixed(key: Key) -> bool {
    matches!(
        key,
        Key::Escape
            | Key::Enter
            | Key::Backspace
            | Key::ArrowUp
            | Key::ArrowDown
            | Key::ArrowLeft
            | Key::ArrowRight
    ) || crate::play::digit(key).is_some()
}

/// The keys that are elsewhere when the right hand plays alone: what each usually does is
/// on the key after it. Whatever is held or wanted at once lies round the hand; the
/// numbers are on the block of them at the right.
const RIGHT_HAND: [(Key, Key); 21] = [
    (Key::W, Key::I),
    (Key::S, Key::K),
    (Key::A, Key::J),
    (Key::D, Key::L),
    (Key::ShiftLeft, Key::ShiftRight),
    (Key::E, Key::U),
    (Key::R, Key::O),
    (Key::X, Key::P),
    (Key::F, Key::H),
    (Key::G, Key::Y),
    (Key::C, Key::N),
    (Key::Q, Key::M),
    (Key::V, Key::Slash),
    (Key::I, Key::BracketLeft),
    (Key::Tab, Key::Quote),
    (Key::N, Key::BracketRight),
    (Key::M, Key::Minus),
    (Key::O, Key::Equal),
    (Key::L, Key::G),
    (Key::K, Key::V),
    (Key::P, Key::F),
];

/// Which key does what. Two that are changed for each other stay two, so
/// nothing is ever left without a key.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyMap {
    /// Each key that does something else than usual, with the key that
    /// usually does it.
    moved: Vec<(Key, Key)>,
}

impl KeyMap {
    /// The keys for someone who plays with their right hand alone.
    pub fn right_hand() -> Self {
        let mut map = Self::default();
        for (usual, key) in RIGHT_HAND {
            map.bind(usual, key);
        }
        map
    }

    /// Whether every key does what it usually does.
    pub fn is_usual(&self) -> bool {
        self.moved.is_empty()
    }

    /// The key that usually does what `pressed` does now.
    pub fn meant(&self, pressed: Key) -> Key {
        self.moved
            .iter()
            .find(|(from, _)| *from == pressed)
            .map_or(pressed, |(_, usual)| *usual)
    }

    /// The key to press for what `usual` usually does.
    pub fn key_for(&self, usual: Key) -> Key {
        self.moved
            .iter()
            .find(|(_, to)| *to == usual)
            .map_or(usual, |(from, _)| *from)
    }

    /// Puts what `usual` usually does on the key `pressed`. What was on that
    /// key goes to the one that is given up. Returns false, and changes
    /// nothing, for a key that keeps its meaning.
    pub fn bind(&mut self, usual: Key, pressed: Key) -> bool {
        if is_fixed(usual) || is_fixed(pressed) {
            return false;
        }
        let (given_up, was_there) = (self.key_for(usual), self.meant(pressed));
        self.moved
            .retain(|(from, _)| *from != pressed && *from != given_up);
        for (from, to) in [(pressed, usual), (given_up, was_there)] {
            if from != to && !self.moved.iter().any(|(known, _)| *known == from) {
                self.moved.push((from, to));
            }
        }
        self.moved
            .sort_by_key(|(from, _)| Key::ALL.iter().position(|key| key == from));
        true
    }

    /// Puts every key back.
    pub fn reset(&mut self) {
        self.moved.clear();
    }

    /// Writes a line for each action that is on another key than usual.
    pub(super) fn write(&self, text: &mut String) {
        for &(_, name, usual) in ACTIONS {
            let key = self.key_for(usual);
            if key != usual {
                let _ = writeln!(text, "key {name} {}", key.words());
            }
        }
    }

    /// Takes in the end of such a line, as `use J`.
    pub(super) fn read(&mut self, line: &str) {
        let action = line.split_once(' ').and_then(|(name, words)| {
            let (_, _, usual) = ACTIONS.iter().find(|(_, known, _)| *known == name)?;
            Some((*usual, Key::from_words(words.trim())?))
        });
        if let Some((usual, key)) = action {
            self.bind(usual, key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_keys_change_places_and_none_is_lost() {
        let mut map = KeyMap::default();
        assert!(map.bind(Key::E, Key::F));
        assert_eq!((map.meant(Key::F), map.meant(Key::E)), (Key::E, Key::F));
        assert!(map.bind(Key::E, Key::J));
        assert_eq!(map.key_for(Key::E), Key::J);
        // Every action still has a key of its own.
        let mut keys: Vec<Key> = ACTIONS
            .iter()
            .map(|(_, _, key)| map.key_for(*key))
            .collect();
        let count = keys.len();
        keys.sort_by_key(|key| key.words());
        keys.dedup();
        assert_eq!(keys.len(), count);
        for &(_, _, usual) in ACTIONS {
            assert_eq!(map.meant(map.key_for(usual)), usual);
        }
        map.bind(Key::E, Key::E);
        map.bind(Key::F, Key::F);
        assert!(map.is_usual(), "{map:?}");
    }

    #[test]
    fn the_right_hand_has_every_key_where_it_says() {
        let map = KeyMap::right_hand();
        for (usual, key) in RIGHT_HAND {
            assert_eq!(map.key_for(usual), key);
            assert_eq!(map.meant(key), usual);
        }
    }

    #[test]
    fn keys_that_choose_and_get_out_keep_their_meaning() {
        let mut map = KeyMap::default();
        for key in [Key::Escape, Key::Digit3, Key::Enter, Key::ArrowLeft] {
            assert!(!map.bind(Key::E, key));
        }
        assert!(map.is_usual());
    }

    #[test]
    fn any_order_of_lines_gives_the_same_keys() {
        let mut map = KeyMap::default();
        for (usual, key) in [
            (Key::W, Key::S),
            (Key::E, Key::W),
            (Key::Space, Key::ControlLeft),
            (Key::F, Key::Space),
        ] {
            map.bind(usual, key);
        }
        let mut text = String::new();
        map.write(&mut text);
        let mut read = KeyMap::default();
        for line in text.lines() {
            read.read(line.strip_prefix("key ").unwrap());
        }
        for &(_, _, usual) in ACTIONS {
            assert_eq!(read.key_for(usual), map.key_for(usual), "{text}");
        }
    }
}
