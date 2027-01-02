//! Waterspouts: columns of whirling air that reach from a low cloud down to the sea.
//!
//! One is told of once, by where and when it began and how it goes, and everyone works out the
//! same from that: where it is, how far down it has come, and how the air and the water go
//! round it. Over land it has nothing left to feed on and comes apart.

use ow_math::smoothstep;
use ow_rules::rule_struct;
use std::f64::consts::TAU;

rule_struct! {
    /// The waterspouts over the sea.
    pub struct SpoutRules under "waterspouts" {
        /// 1 has the weather make them and lets them be asked for; 0 has none.
        enabled: 1.0,
        /// How many begin in an hour of play near a player by the sea while a storm is over it.
        an_hour: 5.0,
        /// The share of those that begin under showers, rather than a storm.
        showers_share: 0.35,
        /// How long one lasts over water, in seconds.
        lasts_s: 420.0,
        /// How far from a player they begin, in metres.
        begins_m: 2200.0,
        /// How fast the air goes round the strongest, in metres per second.
        winds_m_s: 38.0,
        /// How fast the water runs toward one and round it at the most, in metres per second.
        current_m_s: 5.0,
        /// How far out a spout is felt, in metres from its middle.
        reach_m: 140.0,
        /// How fast it throws up a swimmer who gets into the middle, in metres per second.
        throws_m_s: 11.0,
    }
}

/// The most that are there at once.
pub const MOST_SPOUTS: usize = 3;
/// How long one takes to come down from its cloud, in seconds, and to come apart.
const COMES_DOWN_S: f64 = 25.0;
const COMES_APART_S: f64 = 30.0;
/// How long one still holds together once it is over land, in seconds.
const ON_LAND_S: f64 = 14.0;
/// How it wanders aside: how far, in metres, and how long it takes to and fro, in seconds.
const WANDERS_M: f64 = 35.0;
const WANDERS_S: f64 = 47.0;
/// How much of the air goes in toward it and up, against round it.
const IN_SHARE: f64 = 0.45;
const UP_SHARE: f64 = 0.55;
/// The mean radius of the Earth, in metres.
const EARTH_M: f64 = 6_371_008.8;

/// A waterspout, as it is told of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spout {
    /// Which of all of them it is.
    pub number: u32,
    /// The latitude and the longitude where it began, in radians.
    pub begins: (f64, f64),
    /// When it began, in seconds of the clock all go by.
    pub began_s: f64,
    /// How long it lasts over water, in seconds.
    pub lasts_s: f64,
    /// How fast it goes, in metres per second east and north.
    pub goes_m_s: (f64, f64),
    /// How far its foot reaches from its middle, in metres.
    pub radius_m: f64,
    /// How high its cloud is over the sea, in metres.
    pub tall_m: f64,
    /// Since when it is over land, in seconds of the same clock.
    pub landed_s: Option<f64>,
}

/// What a waterspout does to the air or the water at a place, in metres per second east, up and
/// north.
pub type Swirl = (f64, f64, f64);

impl Spout {
    /// The latitude and the longitude of its foot at a moment, in radians.
    pub fn place_at(&self, seconds: f64) -> (f64, f64) {
        let age_s = (seconds - self.began_s).max(0.0);
        let phase = f64::from(self.number % 97);
        let aside_m = WANDERS_M * ((age_s / WANDERS_S * TAU + phase).sin() - phase.sin());
        let (east, north) = self.goes_m_s;
        let speed = east.hypot(north);
        // Aside of the way it goes.
        let (right_e, right_n) = if speed > 1e-6 {
            (north / speed, -east / speed)
        } else {
            (1.0, 0.0)
        };
        let east_m = east * age_s + right_e * aside_m;
        let north_m = north * age_s + right_n * aside_m;
        let (latitude, longitude) = self.begins;
        let narrows = latitude.cos().max(0.05);
        (
            latitude + north_m / EARTH_M,
            longitude + east_m / (EARTH_M * narrows),
        )
    }

    /// How much of it there is at a moment, 0 to 1: less as it comes down and comes apart.
    pub fn share_at(&self, seconds: f64) -> f64 {
        let age_s = seconds - self.began_s;
        let comes = smoothstep(0.0, COMES_DOWN_S, age_s);
        let goes = smoothstep(self.lasts_s - COMES_APART_S, self.lasts_s, age_s);
        let lands = self
            .landed_s
            .map_or(0.0, |at_s| smoothstep(0.0, ON_LAND_S, seconds - at_s));
        (comes * (1.0 - goes) * (1.0 - lands)).clamp(0.0, 1.0)
    }

    /// Whether nothing is left of it.
    pub fn is_over(&self, seconds: f64) -> bool {
        seconds >= self.began_s + self.lasts_s
            || self
                .landed_s
                .is_some_and(|at_s| seconds >= at_s + ON_LAND_S)
    }

    /// How far a place is from its foot at a moment, in metres east and north of the foot.
    pub fn from_foot_m(&self, (latitude, longitude): (f64, f64), seconds: f64) -> (f64, f64) {
        let (foot_lat, foot_lon) = self.place_at(seconds);
        let narrows = foot_lat.cos().max(0.05);
        (
            (longitude - foot_lon) * EARTH_M * narrows,
            (latitude - foot_lat) * EARTH_M,
        )
    }

    /// How strongly it is felt so far from its middle, 0 to 1: most at its rim, less within and
    /// less and less outside.
    fn felt(&self, far_m: f64, reach_m: f64) -> f64 {
        let radius_m = self.radius_m.max(1.0);
        if far_m >= reach_m {
            return 0.0;
        }
        if far_m <= radius_m {
            return far_m / radius_m;
        }
        let ends = 1.0 - smoothstep(reach_m * 0.5, reach_m, far_m);
        radius_m / far_m * ends
    }

    /// What it does to the air at a place `over_m` metres above the sea.
    pub fn air_m_s(
        &self,
        place: (f64, f64),
        over_m: f64,
        seconds: f64,
        rules: &SpoutRules,
    ) -> Swirl {
        let (east, north) = self.from_foot_m(place, seconds);
        let far_m = east.hypot(north);
        let fades = 1.0 - smoothstep(self.tall_m, self.tall_m * 1.4, over_m);
        let winds_m_s = rules.winds_m_s.max(0.0) * self.share_at(seconds) * fades;
        let round_m_s = winds_m_s * self.felt(far_m, rules.reach_m.max(self.radius_m + 1.0));
        if round_m_s <= 1e-3 {
            return (0.0, 0.0, 0.0);
        }
        let (out_e, out_n) = (east / far_m.max(0.1), north / far_m.max(0.1));
        let in_m_s = round_m_s * IN_SHARE;
        // Against the clock, seen from above.
        (
            -out_n * round_m_s - out_e * in_m_s,
            round_m_s * UP_SHARE,
            out_e * round_m_s - out_n * in_m_s,
        )
    }

    /// How the sea runs because of it at a place, in metres per second east and north.
    pub fn water_m_s(&self, place: (f64, f64), seconds: f64, rules: &SpoutRules) -> (f64, f64) {
        let (east, north) = self.from_foot_m(place, seconds);
        let far_m = east.hypot(north);
        // The sea is slower to follow than the air, and is felt less far.
        let felt = self.felt(far_m, rules.reach_m.max(self.radius_m + 1.0));
        let runs_m_s = rules.current_m_s.max(0.0) * self.share_at(seconds) * felt.sqrt();
        if runs_m_s <= 1e-3 {
            return (0.0, 0.0);
        }
        let (out_e, out_n) = (east / far_m.max(0.1), north / far_m.max(0.1));
        let (round, inward) = (runs_m_s * 0.6, runs_m_s * 0.8);
        (
            -out_n * round - out_e * inward,
            out_e * round - out_n * inward,
        )
    }

    /// Whether a place lies within the column itself at a moment.
    pub fn holds(&self, place: (f64, f64), seconds: f64) -> bool {
        let (east, north) = self.from_foot_m(place, seconds);
        self.share_at(seconds) > 0.4 && east.hypot(north) <= self.radius_m
    }
}

/// What several waterspouts do to the air at a place together.
pub fn spouts_air_m_s(
    spouts: &[Spout],
    place: (f64, f64),
    over_m: f64,
    seconds: f64,
    rules: &SpoutRules,
) -> Swirl {
    spouts
        .iter()
        .map(|spout| spout.air_m_s(place, over_m, seconds, rules))
        .fold((0.0, 0.0, 0.0), |sum, one| {
            (sum.0 + one.0, sum.1 + one.1, sum.2 + one.2)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: (f64, f64) = (0.593, -2.068);

    fn spout() -> Spout {
        Spout {
            number: 3,
            begins: AT,
            began_s: 100.0,
            lasts_s: 300.0,
            goes_m_s: (4.0, 3.0),
            radius_m: 12.0,
            tall_m: 450.0,
            landed_s: None,
        }
    }

    /// The place so many metres east and north of its foot.
    fn beside(spout: &Spout, seconds: f64, (east, north): (f64, f64)) -> (f64, f64) {
        let (latitude, longitude) = spout.place_at(seconds);
        (
            latitude + north / EARTH_M,
            longitude + east / (EARTH_M * latitude.cos()),
        )
    }

    #[test]
    fn it_begins_where_it_says_and_goes_its_way() {
        let spout = spout();
        assert_eq!(spout.place_at(100.0), AT);
        let (east, north) = spout.from_foot_m(AT, 300.0);
        // 200 s at 5 m/s, and no further aside than it wanders.
        let (along, aside) = (
            -(east * 4.0 + north * 3.0) / 5.0,
            (east * 3.0 - north * 4.0) / 5.0,
        );
        assert!((along - 1_000.0).abs() < 2.0, "{along}");
        assert!(aside.abs() <= 2.0 * WANDERS_M, "{aside}");
    }

    #[test]
    fn it_comes_down_lasts_and_comes_apart_and_sooner_over_land() {
        let mut spout = spout();
        assert_eq!(spout.share_at(100.0), 0.0);
        assert_eq!(spout.share_at(200.0), 1.0);
        assert!(!spout.is_over(399.0) && spout.is_over(400.0));
        assert!(spout.share_at(398.0) < 0.05);
        spout.landed_s = Some(200.0);
        assert!(spout.share_at(207.0) < 0.6);
        assert!(spout.is_over(215.0) && spout.share_at(215.0) == 0.0);
    }

    #[test]
    fn it_pulls_in_and_round_and_up_and_most_at_its_rim() {
        let (spout, rules, now) = (spout(), SpoutRules::default(), 200.0);
        let air = |east: f64, over_m: f64| {
            spout.air_m_s(beside(&spout, now, (east, 0.0)), over_m, now, &rules)
        };
        let (east, up, north) = air(12.0, 20.0);
        assert!((north - rules.winds_m_s).abs() < 0.5, "{north}");
        assert!(east < -5.0 && up > 5.0, "{east} {up}");
        assert!(air(40.0, 20.0).2 < north * 0.5);
        assert!(air(3.0, 20.0).2 < north * 0.5);
        assert_eq!(air(rules.reach_m + 1.0, 20.0), (0.0, 0.0, 0.0));
        assert_eq!(air(12.0, 1_000.0), (0.0, 0.0, 0.0));
        let (east, north) = spout.water_m_s(beside(&spout, now, (30.0, 0.0)), now, &rules);
        assert!(east < -1.0 && north > 0.5, "{east} {north}");
        assert!(spout.holds(beside(&spout, now, (5.0, 5.0)), now));
        assert!(!spout.holds(beside(&spout, now, (15.0, 0.0)), now));
    }
}
