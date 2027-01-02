//! Input events as plain data, independent of any device library.

/// A key, named by its position on a standard keyboard and not by the
/// character it types, so controls stay in the same place on every layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Key {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Space,
    Enter,
    Escape,
    Tab,
    Backspace,
    ShiftLeft,
    ShiftRight,
    ControlLeft,
    ControlRight,
    AltLeft,
    AltRight,
    Minus,
    Equal,
    BracketLeft,
    BracketRight,
    Comma,
    Period,
    Slash,
    Backquote,
    /// The key right of L on most keyboards.
    Semicolon,
    /// The key after that.
    Quote,
}

impl Key {
    /// Every key, in the order they are declared.
    pub const ALL: [Self; 73] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::I,
        Self::J,
        Self::K,
        Self::L,
        Self::M,
        Self::N,
        Self::O,
        Self::P,
        Self::Q,
        Self::R,
        Self::S,
        Self::T,
        Self::U,
        Self::V,
        Self::W,
        Self::X,
        Self::Y,
        Self::Z,
        Self::Digit0,
        Self::Digit1,
        Self::Digit2,
        Self::Digit3,
        Self::Digit4,
        Self::Digit5,
        Self::Digit6,
        Self::Digit7,
        Self::Digit8,
        Self::Digit9,
        Self::F1,
        Self::F2,
        Self::F3,
        Self::F4,
        Self::F5,
        Self::F6,
        Self::F7,
        Self::F8,
        Self::F9,
        Self::F10,
        Self::F11,
        Self::F12,
        Self::ArrowUp,
        Self::ArrowDown,
        Self::ArrowLeft,
        Self::ArrowRight,
        Self::Space,
        Self::Enter,
        Self::Escape,
        Self::Tab,
        Self::Backspace,
        Self::ShiftLeft,
        Self::ShiftRight,
        Self::ControlLeft,
        Self::ControlRight,
        Self::AltLeft,
        Self::AltRight,
        Self::Minus,
        Self::Equal,
        Self::BracketLeft,
        Self::BracketRight,
        Self::Comma,
        Self::Period,
        Self::Slash,
        Self::Backquote,
        Self::Semicolon,
        Self::Quote,
    ];

    /// What a person calls the key, on a keyboard laid out as in the United
    /// States. No two keys share a name.
    pub fn words(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::I => "I",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
            Self::M => "M",
            Self::N => "N",
            Self::O => "O",
            Self::P => "P",
            Self::Q => "Q",
            Self::R => "R",
            Self::S => "S",
            Self::T => "T",
            Self::U => "U",
            Self::V => "V",
            Self::W => "W",
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Digit0 => "0",
            Self::Digit1 => "1",
            Self::Digit2 => "2",
            Self::Digit3 => "3",
            Self::Digit4 => "4",
            Self::Digit5 => "5",
            Self::Digit6 => "6",
            Self::Digit7 => "7",
            Self::Digit8 => "8",
            Self::Digit9 => "9",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
            Self::F4 => "F4",
            Self::F5 => "F5",
            Self::F6 => "F6",
            Self::F7 => "F7",
            Self::F8 => "F8",
            Self::F9 => "F9",
            Self::F10 => "F10",
            Self::F11 => "F11",
            Self::F12 => "F12",
            Self::ArrowUp => "Up arrow",
            Self::ArrowDown => "Down arrow",
            Self::ArrowLeft => "Left arrow",
            Self::ArrowRight => "Right arrow",
            Self::Space => "Space",
            Self::Enter => "Enter",
            Self::Escape => "Escape",
            Self::Tab => "Tab",
            Self::Backspace => "Backspace",
            Self::ShiftLeft => "Shift",
            Self::ShiftRight => "Right Shift",
            Self::ControlLeft => "Control",
            Self::ControlRight => "Right Control",
            Self::AltLeft => "Alt",
            Self::AltRight => "Right Alt",
            Self::Minus => "Minus",
            Self::Equal => "Equals",
            Self::BracketLeft => "Left bracket",
            Self::BracketRight => "Right bracket",
            Self::Comma => "Comma",
            Self::Period => "Full stop",
            Self::Slash => "Slash",
            Self::Backquote => "Backquote",
            Self::Semicolon => "Semicolon",
            Self::Quote => "Quote",
        }
    }

    /// The key that goes by a name, as [`Key::words`] gives it.
    pub fn from_words(words: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|key| key.words() == words)
    }
}

/// A button on a mouse or other pointer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PointerButton {
    /// The main button, usually the left.
    Primary,
    /// The secondary button, usually the right.
    Secondary,
    /// The middle button or wheel press.
    Middle,
}

/// A button on a gamepad, named by position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum GamepadButton {
    South,
    East,
    West,
    North,
    LeftShoulder,
    RightShoulder,
    LeftTrigger,
    RightTrigger,
    LeftStick,
    RightStick,
    DpadUp,
    DpadDown,
    DpadLeft,
    DpadRight,
    Start,
    Select,
}

/// An analogue axis on a gamepad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum GamepadAxis {
    LeftStickX,
    LeftStickY,
    RightStickX,
    RightStickY,
    LeftTrigger,
    RightTrigger,
}

/// What a finger on a touch screen just did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchPhase {
    /// It touched the screen.
    Started,
    /// It moved along the screen.
    Moved,
    /// It left the screen, or the device lost sight of it.
    Ended,
}

/// One thing a player did with an input device.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputEvent {
    /// A key went down or came up.
    Key {
        /// Which key.
        key: Key,
        /// True when it went down.
        pressed: bool,
    },
    /// The pointer moved by this many logical pixels, right and down.
    PointerMoved {
        /// Movement to the right in logical pixels.
        dx: f32,
        /// Movement downwards in logical pixels.
        dy: f32,
    },
    /// The pointer is now at this position in logical pixels from the top-left.
    PointerAt {
        /// Distance from the left edge in logical pixels.
        x: f32,
        /// Distance from the top edge in logical pixels.
        y: f32,
    },
    /// A pointer button went down or came up.
    PointerButton {
        /// Which button.
        button: PointerButton,
        /// True when it went down.
        pressed: bool,
    },
    /// The wheel or a two-finger scroll moved by this many lines, right and up.
    Scroll {
        /// Lines to the right.
        dx: f32,
        /// Lines upwards.
        dy: f32,
    },
    /// Two fingers moved apart or together. Above 1 is apart.
    Pinch {
        /// The ratio of the new finger spacing to the old.
        scale: f32,
    },
    /// A finger touched the screen, moved along it or left it.
    Touch {
        /// Which finger: the same for as long as it stays on the screen.
        id: u64,
        /// What it did.
        phase: TouchPhase,
        /// Distance from the left edge in logical pixels.
        x: f32,
        /// Distance from the top edge in logical pixels.
        y: f32,
    },
    /// A gamepad button went down or came up.
    GamepadButton {
        /// Which gamepad, counted from 0.
        gamepad: u8,
        /// Which button.
        button: GamepadButton,
        /// True when it went down.
        pressed: bool,
    },
    /// A gamepad axis moved to a new value: -1 to 1 for sticks, right and up,
    /// and 0 to 1 for triggers.
    GamepadAxis {
        /// Which gamepad, counted from 0.
        gamepad: u8,
        /// Which axis.
        axis: GamepadAxis,
        /// The new value.
        value: f32,
    },
    /// An axis of any game device moved, by the device's own count: of a steering wheel, a
    /// pedal, a flight stick, or a gamepad, whose axes come as [`Self::GamepadAxis`] as well,
    /// after this. Nothing is said here of what the axis is for.
    DeviceAxis {
        /// Which device, counted as gamepads are.
        gamepad: u8,
        /// A number that is the same for every device of one make and model.
        make: u32,
        /// Which axis of it: the same one for every device of its make.
        axis: u32,
        /// The new value, -1 to 1. Some axes rest at an end.
        value: f32,
    },
    /// A gamepad or another game device was plugged in, or was there at the start. It comes
    /// before anything else that is said of it.
    DeviceCame {
        /// Which device, counted as gamepads are.
        gamepad: u8,
        /// A number that is the same for every device of one make and model, and 0 for one
        /// that does not say what it is.
        make: u32,
    },
    /// A gamepad or another game device was unplugged.
    DeviceGone {
        /// Which one, counted from 0.
        gamepad: u8,
    },
    /// The device that is played on was turned in the player's hands. It is only told after
    /// [`watch_tilt`](crate::PlatformPort::watch_tilt).
    Tilted {
        /// Which way is up in the world, of length 1, in the axes of the screen as it is
        /// seen: to its right, to its top, and out of it toward the player.
        up: [f32; 3],
    },
    /// The device will not say how it is tilted, though the game asked: the player or their
    /// browser refused it, or it has nothing to feel it with. It is told once, and the
    /// platform has stopped watching.
    TiltRefused,
    /// A captured pointer was let go by the device and not by the game: a browser does
    /// that whenever it likes, and always for Escape, which it then keeps to itself.
    PointerFreed {
        /// Whether the player did it, rather than the capture having failed.
        by_player: bool,
    },
    /// The window gained or lost focus. Held keys should be released on loss.
    Focus {
        /// True when focus was gained.
        focused: bool,
    },
}

#[cfg(test)]
mod tests {
    use super::Key;

    #[test]
    fn every_key_is_found_again_by_its_name() {
        for key in Key::ALL {
            assert_eq!(Key::from_words(key.words()), Some(key));
        }
        assert_eq!(Key::from_words("Any"), None);
    }
}
