//! What a mod's script says it needs to do.

/// A kind of thing a script may change. A script that asks for none can only
/// look at the world, talk to players and remember.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Permission {
    /// What players have and where they are.
    Players,
    /// The hour and the weather.
    Weather,
    /// Fires, earthquakes, floods, leaks and power cuts.
    Disasters,
}

impl Permission {
    /// Every permission.
    pub const ALL: [Self; 3] = [Self::Players, Self::Weather, Self::Disasters];

    /// The word for it on a mod's `may` line.
    pub fn word(self) -> &'static str {
        match self {
            Self::Players => "players",
            Self::Weather => "weather",
            Self::Disasters => "disasters",
        }
    }

    /// The permission with this word.
    pub fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|it| it.word() == word)
    }

    /// What it allows, in words that follow "may".
    pub fn allows(self) -> &'static str {
        match self {
            Self::Players => "give and take money and things, and move players",
            Self::Weather => "change the hour and the weather",
            Self::Disasters => "start fires, earthquakes, floods, leaks and power cuts",
        }
    }
}
