//! What the ground is made of, as far as it matters to what goes over it.

/// What is underfoot and under the wheels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Ground {
    /// A road, a pavement, a floor, a deck or a roof.
    #[default]
    Paved,
    /// Earth, with grass or scrub on it or bare.
    Earth,
    /// The sand of a beach.
    Sand,
}

impl Ground {
    /// Every kind of ground, in the order of their numbers in messages.
    pub const ALL: [Self; 3] = [Self::Paved, Self::Earth, Self::Sand];

    /// The number of this kind of ground in messages.
    pub fn number(self) -> u8 {
        Self::ALL
            .iter()
            .position(|ground| *ground == self)
            .unwrap_or(0) as u8
    }

    /// The kind of ground with a number, if there is one.
    pub fn from_number(number: u8) -> Option<Self> {
        Self::ALL.get(usize::from(number)).copied()
    }

    /// A word for it, such as "sand".
    pub fn word(self) -> &'static str {
        match self {
            Self::Paved => "paving",
            Self::Earth => "earth",
            Self::Sand => "sand",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_kinds_go_both_ways() {
        for ground in Ground::ALL {
            assert_eq!(Ground::from_number(ground.number()), Some(ground));
            assert!(!ground.word().is_empty());
        }
        assert_eq!(Ground::from_number(3), None);
    }
}
