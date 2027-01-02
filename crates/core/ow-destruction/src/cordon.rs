//! The tape a crew puts up round what it works at.

use ow_rules::rule_struct;
use std::f64::consts::TAU;

rule_struct! {
    /// How crews close off the place they work at.
    pub struct CordonRules under "cordon" {
        /// 1 has crews put tape up; 0 has them leave everything open.
        enabled: 1.0,
        /// How far from the middle of it the tape of a fire crew runs, in metres.
        radius_m: 12.0,
        /// How far from somebody who lies in a street that of an ambulance crew runs, in
        /// metres. 0 has them put none up.
        aid_radius_m: 7.0,
        /// How near to the middle of a lane they have to lie for that, in metres.
        aid_from_lane_m: 4.5,
        /// How long it takes to put up one length of tape, in seconds.
        puts_up_s: 0.5,
        /// How far before the tape a driver stops, in metres.
        stops_before_m: 2.0,
        /// How long it is until somebody who walks about inside is told again to leave, in
        /// seconds.
        told_every_s: 15.0,
    }
}

/// How long a length of tape is at the most, in metres.
const TAPE_M: f64 = 4.2;

/// How many lengths of tape go round a circle of so many metres, and how long each is, in
/// metres, from post to post.
pub fn tape_round(radius_m: f64) -> (u32, f64) {
    let radius_m = radius_m.max(1.0);
    let count = (TAU * radius_m / TAPE_M).ceil().max(3.0);
    let long_m = 2.0 * radius_m * (std::f64::consts::PI / count).sin();
    (count as u32, long_m)
}

/// How far ahead somebody at `from` who faces `towards` comes to a circle about the origin,
/// all in metres on the level and `towards` as long as 1. None when they are within it or go
/// past it.
pub fn comes_to_circle_m(from: (f64, f64), towards: (f64, f64), radius_m: f64) -> Option<f64> {
    let out_m = from.0.hypot(from.1);
    let along_m = -(from.0 * towards.0 + from.1 * towards.1);
    let aside_m = (from.0 * towards.1 - from.1 * towards.0).abs();
    if out_m <= radius_m || along_m <= 0.0 || aside_m >= radius_m {
        return None;
    }
    Some(along_m - (radius_m * radius_m - aside_m * aside_m).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tape_closes_the_circle() {
        for radius_m in [3.0, 12.0, 30.0] {
            let (count, long_m) = tape_round(radius_m);
            assert!(long_m <= TAPE_M && long_m > 1.0, "{long_m}");
            let round_m = f64::from(count) * long_m;
            assert!((round_m / (TAU * radius_m) - 1.0).abs() < 0.2, "{round_m}");
        }
    }

    #[test]
    fn somebody_comes_to_the_tape_only_from_outside_and_ahead() {
        let ahead = comes_to_circle_m((0.0, -30.0), (0.0, 1.0), 12.0);
        assert!(ahead.is_some_and(|ahead_m| (ahead_m - 18.0).abs() < 1e-9));
        assert_eq!(comes_to_circle_m((0.0, -30.0), (0.0, -1.0), 12.0), None);
        assert_eq!(comes_to_circle_m((13.0, -30.0), (0.0, 1.0), 12.0), None);
        assert_eq!(comes_to_circle_m((0.0, -5.0), (0.0, 1.0), 12.0), None);
    }
}
