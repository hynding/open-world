//! Castles of sand: what each bucketful adds to one and where it stands.
//!
//! A keep comes first, then a tower at each corner, the walls between them, and a paper
//! flag last. Whoever builds one stands before its gate.

use ow_math::{DVec3, Vec3};
use ow_rules::rule_struct;
use std::f64::consts::FRAC_PI_2;

rule_struct! {
    /// Building sandcastles with a bucket and a spade.
    pub struct SandcastleRules under "sandcastle" {
        /// 1 lets players build them; 0 has a bucket only be carried.
        enabled: 1.0,
        /// How long there is between one bucketful and the next, in seconds.
        every_s: 1.0,
        /// How much stamina one takes, in seconds of sprinting.
        stamina_s: 0.3,
        /// How long a castle stands once nobody is near it, in seconds. The sea takes one it
        /// reaches at once.
        lasts_s: 3600.0,
    }
}

/// Something a sandcastle is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastlePart {
    /// The high one in the middle.
    Keep,
    /// One at a corner.
    Tower,
    /// One between two towers.
    Wall,
    /// The paper flag on the keep.
    Flag,
}

impl CastlePart {
    /// How wide, high and deep it is, in metres.
    pub fn size_m(self) -> Vec3 {
        match self {
            Self::Keep => Vec3::new(0.4, 0.52, 0.4),
            Self::Tower => Vec3::new(0.24, 0.3, 0.24),
            Self::Wall => Vec3::new(0.62, 0.17, 0.12),
            Self::Flag => Vec3::new(0.148, 0.26, 0.008),
        }
    }
}

/// How many parts a whole castle has.
pub const CASTLE_PARTS: usize = 10;
/// How far from the middle its towers and walls stand to the sides, in metres.
const HALF_M: f64 = 0.4;

/// What the bucketful of a number adds to a castle: what it is, where the middle of its foot
/// is, in metres to the right, up and back from the middle of the castle, and how far it is
/// turned to the left, in radians. `None` once the castle is whole.
pub fn castle_part(number: usize) -> Option<(CastlePart, DVec3, f64)> {
    let corner = |right: f64, back: f64| DVec3::new(right * HALF_M, 0.0, back * HALF_M);
    Some(match number {
        0 => (CastlePart::Keep, DVec3::ZERO, 0.0),
        1 => (CastlePart::Tower, corner(-1.0, 1.0), 0.0),
        2 => (CastlePart::Tower, corner(1.0, 1.0), 0.0),
        3 => (CastlePart::Tower, corner(1.0, -1.0), 0.0),
        4 => (CastlePart::Tower, corner(-1.0, -1.0), 0.0),
        5 => (CastlePart::Wall, corner(1.0, 0.0), FRAC_PI_2),
        6 => (CastlePart::Wall, corner(0.0, -1.0), 0.0),
        7 => (CastlePart::Wall, corner(-1.0, 0.0), FRAC_PI_2),
        8 => (CastlePart::Wall, corner(0.0, 1.0), 0.0),
        9 => {
            let top_m = f64::from(CastlePart::Keep.size_m().y);
            (CastlePart::Flag, DVec3::new(0.0, top_m - 0.05, 0.0), 0.0)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_castle_has_a_keep_four_towers_four_walls_and_a_flag() {
        let parts: Vec<_> = (0..).map_while(castle_part).collect();
        assert_eq!(parts.len(), CASTLE_PARTS);
        let count = |kind: CastlePart| parts.iter().filter(|part| part.0 == kind).count();
        assert_eq!(count(CastlePart::Tower), 4);
        assert_eq!(count(CastlePart::Wall), 4);
        // Each wall reaches the towers at its two ends, and none stands in the keep.
        for (_, middle, turn) in parts.iter().filter(|part| part.0 == CastlePart::Wall) {
            let half_m = f64::from(CastlePart::Wall.size_m().x) * 0.5;
            let along = DVec3::new(turn.cos(), 0.0, -turn.sin()) * half_m;
            for end in [*middle + along, *middle - along] {
                let nearest_m = parts
                    .iter()
                    .filter(|part| part.0 == CastlePart::Tower)
                    .map(|part| part.1.distance(end))
                    .fold(f64::MAX, f64::min);
                assert!(nearest_m < 0.12, "{nearest_m}");
            }
            assert!(middle.length() > 0.2 + 0.06);
        }
    }
}
