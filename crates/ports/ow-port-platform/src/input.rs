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
    /// The window gained or lost focus. Held keys should be released on loss.
    Focus {
        /// True when focus was gained.
        focused: bool,
    },
}
