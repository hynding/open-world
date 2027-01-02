//! Digging by hand: how much a spade takes out of sand and earth, and how large the
//! hole and the heap beside it are.
//!
//! The ground of the world is not cut into. A hole is a bowl drawn on it, and what came
//! out of it lies beside it in a heap at the slope loose sand keeps.

use ow_rules::rule_struct;
use std::f64::consts::PI;

rule_struct! {
    /// Digging in sand and earth with a spade.
    pub struct DigRules under "dig" {
        /// 1 lets players dig; 0 has a spade only swing.
        enabled: 1.0,
        /// How much one spadeful takes out, in litres.
        spadeful_l: 10.0,
        /// How long there is between one and the next, in seconds.
        every_s: 0.8,
        /// How much stamina one takes, in seconds of sprinting.
        stamina_s: 0.8,
        /// The most that comes out of one hole, in litres.
        most_l: 160.0,
        /// How likely a spadeful has something in it that somebody lost, 0 to 1.
        find_share: 0.03,
        /// How long a hole stays once nobody is near it, in seconds. The sea
        /// fills one it reaches at once.
        lasts_s: 1200.0,
        /// How long a spadeful of sand takes, and how much stamina, against one of earth.
        sand_effort: 0.75,
        /// The same for clay.
        clay_effort: 2.2,
        /// The same for earth full of stones.
        stony_effort: 1.7,
        /// How likely the rock at the bottom of a hole shows something that lived on the
        /// floor of an old sea, where it was laid down there, 0 to 1.
        fossil_share: 0.2,
    }
}

/// How deep a hole is, as a share of its radius.
const DEEP: f64 = 0.8;
/// How much more room what is dug out takes up than it did in the ground.
const LOOSENED: f64 = 1.2;
/// The slope loose sand keeps, as metres it rises for each metre along.
const SLOPE: f64 = 0.62;

/// How far across the hole is that `litres` have come out of, in metres.
pub fn hole_across_m(litres: f64) -> f64 {
    // Half of a ball pressed flat.
    let radius_m = (litres.max(0.0) / 1_000.0 * 3.0 / (2.0 * PI * DEEP)).cbrt();
    radius_m * 2.0
}

/// How deep the hole is in its middle that `litres` have come out of, in metres.
pub fn hole_deep_m(litres: f64) -> f64 {
    hole_across_m(litres) * 0.5 * DEEP
}

/// How much has come out of a hole that is `deep_m` metres deep, in litres.
pub fn hole_holds_l(deep_m: f64) -> f64 {
    let radius_m = deep_m.max(0.0) / DEEP;
    2.0 / 3.0 * PI * radius_m.powi(3) * DEEP * 1_000.0
}

/// How much of its radius a hole `hole_m` metres deep still has at a depth of `deep_m`
/// metres, as a share: none where it is not as deep.
pub fn hole_share_at(hole_m: f64, deep_m: f64) -> f64 {
    let share = deep_m.max(0.0) / hole_m.max(1e-6);
    (1.0 - share * share).max(0.0).sqrt()
}

/// How far across and how high the heap is that `litres` dug out of the ground make, in
/// metres.
pub fn heap_size_m(litres: f64) -> (f64, f64) {
    let radius_m = (litres.max(0.0) * LOOSENED / 1_000.0 * 3.0 / (PI * SLOPE)).cbrt();
    (radius_m * 2.0, radius_m * SLOPE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hole_and_its_heap_hold_what_was_dug() {
        let litres = 100.0;
        let radius_m = hole_across_m(litres) * 0.5;
        let held_l = 2.0 / 3.0 * PI * radius_m.powi(3) * DEEP * 1_000.0;
        assert!((held_l - litres).abs() < 1e-6);
        let (across_m, high_m) = heap_size_m(litres);
        let lies_l = PI * (across_m * 0.5).powi(2) * high_m / 3.0 * 1_000.0;
        assert!((lies_l - litres * LOOSENED).abs() < 1e-6);
        // A hundred litres is a hole somebody can sit in, not a pond.
        assert!((0.6..0.9).contains(&(radius_m * 2.0)), "{radius_m}");
        assert_eq!(hole_across_m(-5.0), 0.0);
    }

    #[test]
    fn a_hole_is_as_deep_as_what_came_out_of_it_says() {
        for litres in [1.0, 40.0, 160.0, 1_500.0] {
            assert!((hole_holds_l(hole_deep_m(litres)) - litres).abs() < 1e-6);
        }
        assert!((0.3..0.45).contains(&hole_deep_m(160.0)));
        assert_eq!(hole_holds_l(-1.0), 0.0);
        assert_eq!(hole_share_at(0.3, 0.0), 1.0);
        assert!((hole_share_at(0.5, 0.3) - 0.8).abs() < 1e-9);
        assert_eq!(hole_share_at(0.2, 0.3), 0.0);
        assert_eq!(hole_share_at(0.0, 0.3), 0.0);
    }
}
