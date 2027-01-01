//! How still the view is kept, and when what can be used is framed.

/// How still the view is kept for somebody whom a moving one makes ill.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Steadiness {
    /// It moves with whatever moves the player.
    #[default]
    Moves,
    /// It does not shake with the ground.
    NoShaking,
    /// Nor does it rise and fall with waves, hooves and bumps.
    Level,
    /// The same, with the horizon and the middle of the view drawn while something carries them.
    Horizon,
}

impl Steadiness {
    const ALL: [Self; 4] = [Self::Moves, Self::NoShaking, Self::Level, Self::Horizon];

    pub(super) fn numbered(number: u32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }

    /// The next one, going round.
    pub(super) fn next(self) -> Self {
        Self::numbered(self as u32 + 1).unwrap_or_default()
    }

    /// What the settings call it.
    pub(super) fn words(self) -> &'static str {
        match self {
            Self::Moves => "moves with you",
            Self::NoShaking => "does not shake in earthquakes",
            Self::Level => "nor rise and fall with waves",
            Self::Horizon => "the same with the horizon drawn",
        }
    }

    /// Whether the view stays where it is when the ground shakes.
    pub fn ignores_shaking(self) -> bool {
        self != Self::Moves
    }

    /// Whether it does not rise and fall with what carries the player.
    pub fn is_level(self) -> bool {
        matches!(self, Self::Level | Self::Horizon)
    }

    /// Whether the horizon is drawn.
    pub fn has_horizon(self) -> bool {
        self == Self::Horizon
    }
}

/// When corners are drawn round what the use control would do something with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Framing {
    /// While the player takes their first steps.
    #[default]
    Learning,
    /// Always.
    Always,
    /// Never.
    Never,
}

impl Framing {
    const ALL: [Self; 3] = [Self::Learning, Self::Always, Self::Never];

    pub(super) fn numbered(number: u32) -> Option<Self> {
        Self::ALL.get(usize::try_from(number).ok()?).copied()
    }

    /// The next one, going round.
    pub(super) fn next(self) -> Self {
        Self::numbered(self as u32 + 1).unwrap_or_default()
    }

    /// What the settings call it.
    pub(super) fn words(self) -> &'static str {
        match self {
            Self::Learning => "with the first steps",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    /// Whether they are drawn for somebody who takes their first steps or not.
    pub fn is_on(self, is_learning: bool) -> bool {
        match self {
            Self::Learning => is_learning,
            Self::Always => true,
            Self::Never => false,
        }
    }
}
