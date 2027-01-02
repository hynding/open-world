//! What becomes of a loose piece.

use crate::impact::DestructionRules;

/// A piece moving slower than this is at rest, in metres per second.
const REST_SPEED_M_S: f64 = 0.15;
/// How long a piece must be at rest before it is settled, in seconds.
const REST_SECONDS: f64 = 1.5;

/// Where a loose piece is in its life.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DebrisStage {
    /// Moving under physics.
    #[default]
    Free,
    /// At rest: physics can be switched off for it.
    Settled,
    /// Gone.
    Cleared,
}

/// One loose piece's life: free, then settled, then cleared away.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Debris {
    /// How long the piece has existed, in seconds.
    pub age_s: f64,
    /// How long it has been at rest, in seconds.
    pub still_s: f64,
    /// Where it is in its life.
    pub stage: DebrisStage,
}

impl Debris {
    /// A piece that has just come loose.
    pub fn new() -> Self {
        Self::default()
    }

    /// Advances the piece by `dt` seconds, given how fast it is moving,
    /// and returns the stage it is now in.
    pub fn step(&mut self, dt: f64, speed_m_s: f64, rules: &DestructionRules) -> DebrisStage {
        self.age_s += dt;
        match self.stage {
            DebrisStage::Free => {
                if speed_m_s.abs() < REST_SPEED_M_S {
                    self.still_s += dt;
                    if self.still_s >= REST_SECONDS {
                        self.stage = DebrisStage::Settled;
                        self.still_s = 0.0;
                    }
                } else {
                    self.still_s = 0.0;
                }
            }
            DebrisStage::Settled => {
                self.still_s += dt;
                if rules.debris_seconds >= 0.0 && self.still_s >= rules.debris_seconds {
                    self.stage = DebrisStage::Cleared;
                }
            }
            DebrisStage::Cleared => {}
        }
        self.stage
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_piece_settles_when_it_stops_and_is_cleared_in_time() {
        let rules = DestructionRules::default();
        let mut piece = Debris::new();
        for _ in 0..60 {
            assert_eq!(piece.step(0.1, 3.0, &rules), DebrisStage::Free);
        }
        // A pause shorter than the rest time does not settle it.
        piece.step(1.0, 0.0, &rules);
        assert_eq!(piece.step(0.1, 2.0, &rules), DebrisStage::Free);
        piece.step(1.0, 0.0, &rules);
        assert_eq!(piece.step(1.0, 0.0, &rules), DebrisStage::Settled);
        let mut waited = 0.0;
        while piece.step(1.0, 0.0, &rules) == DebrisStage::Settled {
            waited += 1.0;
            assert!(waited < 1_000.0);
        }
        assert!((waited - rules.debris_seconds).abs() <= 1.0);
        assert_eq!(piece.stage, DebrisStage::Cleared);
    }

    #[test]
    fn a_negative_time_leaves_debris_for_ever() {
        let rules = DestructionRules {
            debris_seconds: -1.0,
            ..DestructionRules::default()
        };
        let mut piece = Debris::new();
        for _ in 0..100_000 {
            piece.step(1.0, 0.0, &rules);
        }
        assert_eq!(piece.stage, DebrisStage::Settled);
    }
}
