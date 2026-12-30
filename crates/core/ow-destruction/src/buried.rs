//! What people have lost in the sand and the grass, for somebody with a metal detector to
//! find.
//!
//! The ground is ruled into squares, and a square holds one thing or none. Which hold
//! something, what, and where in the square follows from a number, so nothing has to be
//! kept until it is dug up.

use ow_math::SeededRng;
use ow_rules::rule_struct;

rule_struct! {
    /// Things of metal that lie in the ground, and the detector that finds them.
    pub struct BuriedRules under "buried" {
        /// 1 has things lie in the ground; 0 has none there.
        enabled: 1.0,
        /// How far across the squares are that hold one thing or none, in metres.
        square_m: 12.0,
        /// The share of the squares in the sand by the sea that hold something, 0 to 1.
        sand_share: 0.4,
        /// The share of the squares anywhere else that do, 0 to 1.
        earth_share: 0.06,
        /// How far off a detector tells of something, in metres.
        hears_m: 5.0,
        /// How near a hole has to be for the thing to come out of it, in metres.
        spot_on_m: 0.8,
        /// How many litres have to be dug out for what lies deepest, in litres.
        deepest_l: 40.0,
    }
}

/// The radius the squares are ruled on, in metres.
const EARTH_RADIUS_M: f64 = 6_378_137.0;
/// The least a square is across, in metres.
const LEAST_SQUARE_M: f64 = 2.0;
/// Things lie no nearer to the edge of their square than this share of it.
const EDGE_SHARE: f64 = 0.1;

/// A thing in the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Buried {
    /// The square it lies in: how many squares north and east.
    pub square: (i64, i64),
    /// Where it lies, in radians north and east.
    pub at_rad: (f64, f64),
    /// It is there where the share of squares that hold something is more than this,
    /// 0 to 1.
    pub there_above: f64,
    /// Which thing it is, 0 to 1.
    pub what: f64,
    /// How much has to be dug out before it comes to light, in litres.
    pub deep_l: f64,
}

/// What may lie in the squares around a place `(north, east)` in radians, in the ground
/// that `seed` makes. A square is as wide as a detector hears, at the least.
pub fn buried_near(
    (north_rad, east_rad): (f64, f64),
    seed: u64,
    rules: &BuriedRules,
) -> Vec<Buried> {
    let square_m = rules.square_m.max(rules.hears_m).max(LEAST_SQUARE_M);
    let tall_rad = square_m / EARTH_RADIUS_M;
    let row = (north_rad / tall_rad).floor();
    let mut found = Vec::with_capacity(9);
    for row in [row - 1.0, row, row + 1.0] {
        // Every row has squares of its own width, so that they stay square.
        let wide_rad = tall_rad / (row * tall_rad).cos().max(1e-3);
        let column = (east_rad / wide_rad).floor();
        for column in [column - 1.0, column, column + 1.0] {
            let square = (row as i64, column as i64);
            let mut rng = SeededRng::new(seed)
                .fork(square.0 as u64)
                .fork(square.1 as u64);
            let mut within = || EDGE_SHARE + rng.next_f64() * (1.0 - 2.0 * EDGE_SHARE);
            let at_rad = ((row + within()) * tall_rad, (column + within()) * wide_rad);
            found.push(Buried {
                square,
                at_rad,
                there_above: rng.next_f64(),
                what: rng.next_f64(),
                deep_l: rng.next_f64() * rules.deepest_l.max(0.0),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far apart two places are, in metres.
    fn apart_m(a: (f64, f64), b: (f64, f64)) -> f64 {
        let north_m = (a.0 - b.0) * EARTH_RADIUS_M;
        let east_m = (a.1 - b.1) * EARTH_RADIUS_M * a.0.cos();
        north_m.hypot(east_m)
    }

    #[test]
    fn a_thing_stays_where_it_is_whoever_walks_by() {
        let rules = BuriedRules::default();
        let here = (34.01_f64.to_radians(), -118.5_f64.to_radians());
        let around = buried_near(here, 7, &rules);
        assert_eq!(around.len(), 9);
        let nearest = around
            .iter()
            .min_by(|a, b| apart_m(a.at_rad, here).total_cmp(&apart_m(b.at_rad, here)))
            .unwrap();
        assert!(apart_m(nearest.at_rad, here) < rules.square_m * 1.5);
        // Seen from where it lies it is the same thing.
        assert!(buried_near(nearest.at_rad, 7, &rules).contains(nearest));
        assert!(!buried_near(here, 8, &rules).contains(nearest));
    }

    #[test]
    fn whatever_a_detector_hears_is_among_the_squares_around() {
        let rules = BuriedRules {
            square_m: 1.0,
            hears_m: 6.0,
            ..BuriedRules::default()
        };
        let here = (-33.9_f64.to_radians(), 151.2_f64.to_radians());
        let known = buried_near(here, 3, &rules);
        // From anywhere within hearing of here, no thing near here is new.
        for (north_m, east_m) in [(3.0, 0.0), (-3.0, 2.0), (0.0, -4.0)] {
            let there = (
                here.0 + north_m / EARTH_RADIUS_M,
                here.1 + east_m / (EARTH_RADIUS_M * here.0.cos()),
            );
            for thing in buried_near(there, 3, &rules) {
                let near = apart_m(thing.at_rad, here) < rules.hears_m;
                assert!(!near || known.contains(&thing), "{thing:?}");
            }
        }
    }

    #[test]
    fn as_many_squares_hold_something_as_the_rules_say() {
        let rules = BuriedRules::default();
        let mut there = 0;
        let mut all = 0;
        for step in 0..400 {
            let here = (0.5 + f64::from(step) * 1e-5, 1.0);
            for thing in buried_near(here, 11, &rules) {
                all += 1;
                there += u32::from(thing.there_above < rules.sand_share);
            }
        }
        let share = f64::from(there) / f64::from(all);
        assert!((share - rules.sand_share).abs() < 0.04, "{share}");
    }
}
