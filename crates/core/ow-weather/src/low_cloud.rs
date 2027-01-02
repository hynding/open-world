//! Low cloud off the sea: a flat deck that lies over the water and the coast,
//! with hills standing out of it.

use ow_math::smoothstep;

/// How far from the edge of the deck its cover goes from none to all of
/// the sky, in metres.
const EDGE_M: f64 = 2_500.0;
/// The share of the sky that low cloud covers where it is.
const COVERS: f64 = 0.985;
/// How far over the deck the air is as clear and warm as it gets, in metres.
const CLEARS_WITHIN_M: f64 = 60.0;

/// A deck of low cloud at one moment. All of it is told by three numbers,
/// so whoever knows how far a place is from the sea knows how it is there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LowCloud {
    /// How far inland its edge is, in metres; less than 0 is out at sea.
    pub reach_m: f64,
    /// The height of its underside above the sea, in metres. At 0 it lies
    /// on the ground as fog.
    pub base_m: f64,
    /// The height of its top above the sea, in metres; 0 where there is
    /// none.
    pub top_m: f64,
}

impl LowCloud {
    /// No low cloud.
    pub const NONE: LowCloud = LowCloud {
        reach_m: 0.0,
        base_m: 0.0,
        top_m: 0.0,
    };

    /// Whether there is any.
    pub fn is_there(&self) -> bool {
        self.top_m > 0.0
    }

    /// The share of the sky it covers for someone under it, 0 to 1, so far
    /// from the sea in metres.
    pub fn cover(&self, coast_m: f64) -> f64 {
        if self.is_there() {
            1.0 - smoothstep(self.reach_m - EDGE_M, self.reach_m + EDGE_M, coast_m)
        } else {
            0.0
        }
    }

    /// How far a height is out of the top, from 0 within the deck and under
    /// it to 1 in the clear air above.
    pub fn above(&self, height_m: f64) -> f64 {
        if self.is_there() {
            smoothstep(self.top_m, self.top_m + CLEARS_WITHIN_M, height_m)
        } else {
            0.0
        }
    }

    /// The share of the sky it covers for someone at a place so far from the
    /// sea and at a height, both in metres: nothing for who is above it.
    pub fn over(&self, coast_m: f64, height_m: f64) -> f64 {
        COVERS * self.cover(coast_m) * (1.0 - self.above(height_m))
    }

    /// How deep in the cloud itself a height is, 0 to 1.
    pub fn within(&self, height_m: f64) -> f64 {
        if self.is_there() {
            let thins_m = ((self.top_m - self.base_m) * 0.25).max(1.0);
            // What lies on the ground is as thick there as anywhere.
            let from_below = if self.base_m > 1.0 {
                smoothstep(self.base_m - thins_m, self.base_m + thins_m, height_m)
            } else {
                1.0
            };
            from_below * (1.0 - self.above(height_m))
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_deck_covers_the_coast_and_not_what_is_behind_or_above_it() {
        let deck = LowCloud {
            reach_m: 5_000.0,
            base_m: 150.0,
            top_m: 320.0,
        };
        assert_eq!(deck.cover(0.0), 1.0);
        assert_eq!(deck.cover(9_000.0), 0.0);
        assert_eq!(deck.above(200.0), 0.0);
        assert_eq!(deck.above(500.0), 1.0);
        assert!(deck.within(240.0) > 0.9 && deck.within(20.0) == 0.0);
        assert_eq!(LowCloud::NONE.cover(0.0), 0.0);
        let fog = LowCloud {
            base_m: 0.0,
            ..deck
        };
        assert_eq!(fog.within(0.0), 1.0);
    }
}
