//! The named kinds of weather.

/// A kind of weather, as a person would name it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WeatherKind {
    /// Blue sky.
    Clear,
    /// Scattered cloud.
    PartlyCloudy,
    /// A grey sky with no rain.
    Overcast,
    /// Low cloud off the sea that sits over the coast.
    MarineLayer,
    /// Cloud at the ground; sight is cut to a few hundred metres.
    Fog,
    /// Fine light rain.
    Drizzle,
    /// Steady rain.
    Rain,
    /// Heavy rain, strong wind and lightning.
    Storm,
    /// Clear, still and much hotter than the season's average.
    HeatWave,
    /// A hot, dry, gusty wind off the desert.
    SantaAna,
}

impl WeatherKind {
    /// Every kind, in the order of their numbers.
    pub const ALL: [WeatherKind; 10] = [
        WeatherKind::Clear,
        WeatherKind::PartlyCloudy,
        WeatherKind::Overcast,
        WeatherKind::MarineLayer,
        WeatherKind::Fog,
        WeatherKind::Drizzle,
        WeatherKind::Rain,
        WeatherKind::Storm,
        WeatherKind::HeatWave,
        WeatherKind::SantaAna,
    ];

    /// The kind's number, 0 to 9, as it is written in messages and rules.
    pub fn number(self) -> u8 {
        match self {
            WeatherKind::Clear => 0,
            WeatherKind::PartlyCloudy => 1,
            WeatherKind::Overcast => 2,
            WeatherKind::MarineLayer => 3,
            WeatherKind::Fog => 4,
            WeatherKind::Drizzle => 5,
            WeatherKind::Rain => 6,
            WeatherKind::Storm => 7,
            WeatherKind::HeatWave => 8,
            WeatherKind::SantaAna => 9,
        }
    }

    /// The kind with a number, if there is one.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// The kind in a few plain words, such as "low cloud off the sea".
    pub fn words(self) -> &'static str {
        match self {
            WeatherKind::Clear => "clear",
            WeatherKind::PartlyCloudy => "partly cloudy",
            WeatherKind::Overcast => "overcast",
            WeatherKind::MarineLayer => "low cloud off the sea",
            WeatherKind::Fog => "fog",
            WeatherKind::Drizzle => "drizzle",
            WeatherKind::Rain => "rain",
            WeatherKind::Storm => "a storm",
            WeatherKind::HeatWave => "a heat wave",
            WeatherKind::SantaAna => "a Santa Ana wind",
        }
    }

    /// The kind that [`WeatherKind::words`] gives these words for.
    pub fn from_words(words: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.words() == words)
    }

    /// Whether water falls from the sky.
    pub fn is_wet(self) -> bool {
        matches!(
            self,
            WeatherKind::Drizzle | WeatherKind::Rain | WeatherKind::Storm
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_round_trip() {
        for kind in WeatherKind::ALL {
            assert_eq!(WeatherKind::from_number(kind.number()), Some(kind));
        }
        assert_eq!(WeatherKind::from_number(10), None);
        assert_eq!(WeatherKind::from_words("a storm"), Some(WeatherKind::Storm));
        assert_eq!(WeatherKind::from_words("hail"), None);
    }
}
