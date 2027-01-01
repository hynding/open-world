//! Trees that a storm blows down across a road: when one goes, how it goes over, and how long
//! it is until the road is free again.

use ow_rules::rule_struct;

rule_struct! {
    /// Trees beside roads that strong wind brings down.
    pub struct WindfallRules under "windfall" {
        /// 1 has trees blown down across roads; 0 has none.
        enabled: 1.0,
        /// The weakest gusts that bring one down, in metres per second.
        gusts_from_m_s: 14.0,
        /// About how many seconds pass between two while it blows like that and somebody is
        /// near a road with trees; 0 for never.
        every_s: 420.0,
        /// The least height of a tree that is blown down, in metres.
        least_tall_m: 5.0,
        /// How long one takes to go over, in seconds.
        falls_s: 2.2,
        /// How long a crew saws at it until the road is free, in seconds.
        sawn_s: 24.0,
        /// How many blows of an axe do the same.
        blows: 8.0,
        /// After how long it is gone where no crew could come and nobody is near, in seconds.
        gone_after_s: 900.0,
    }
}

/// How far over a tree is that began to fall `since_s` seconds ago and takes `falls_s`: 0 for
/// upright to 1 for lying. It gathers speed on the way.
pub fn fallen_share(since_s: f64, falls_s: f64) -> f64 {
    if falls_s <= 0.0 {
        return 1.0;
    }
    let share = (since_s / falls_s).clamp(0.0, 1.0);
    share * share * share.sqrt()
}

/// How a tree lies that falls over a road: how far across the road and how far along it, in
/// metres. It is `tall_m` tall and would have to reach `across_m` to lie across all of it that
/// is wanted; a taller one lies slantwise and never beyond. `None` when it falls short by more
/// than a quarter.
pub fn lies_over(tall_m: f64, across_m: f64) -> Option<(f64, f64)> {
    /// The steepest slant, as how many times farther than across it reaches in all.
    const SLANTS_TIMES: f64 = 1.8;
    if !(tall_m > 0.0 && across_m > 0.0 && tall_m >= across_m * 0.75) {
        return None;
    }
    if tall_m <= across_m {
        return Some((tall_m, 0.0));
    }
    let long_m = tall_m.min(across_m * SLANTS_TIMES);
    Some((across_m, (long_m * long_m - across_m * across_m).sqrt()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tree_gathers_speed_as_it_falls() {
        assert_eq!(fallen_share(0.0, 2.0), 0.0);
        assert_eq!(fallen_share(5.0, 2.0), 1.0);
        let (first, last) = (fallen_share(0.5, 2.0), 1.0 - fallen_share(1.5, 2.0));
        assert!(first < 0.05 && last > 0.4, "{first} {last}");
        assert_eq!(fallen_share(0.0, 0.0), 1.0);
    }

    #[test]
    fn it_lies_across_as_far_as_it_should_and_no_farther() {
        assert_eq!(lies_over(6.0, 8.0), Some((6.0, 0.0)));
        assert_eq!(lies_over(3.0, 8.0), None);
        let (across_m, along_m) = lies_over(10.0, 8.0).unwrap();
        assert!((across_m.hypot(along_m) - 10.0).abs() < 1e-9 && across_m == 8.0);
        let (across_m, along_m) = lies_over(40.0, 8.0).unwrap();
        assert!((across_m.hypot(along_m) - 14.4).abs() < 1e-9);
    }
}
