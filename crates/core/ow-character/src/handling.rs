//! Lifting, throwing and towing loose things: how hard a person or a rope
//! pulls on them.

use ow_math::DVec3;
use ow_rules::rule_struct;

rule_struct! {
    /// How people handle loose things.
    pub struct HandlingRules under "handling" {
        /// 1 lets people lift, throw and tow loose things; 0 does not.
        enabled: 1.0,
        /// The heaviest thing someone sound can lift, in kilograms.
        lift_kg: 45.0,
        /// How near something a person must be to lift it, in metres.
        reach_m: 2.0,
        /// How hard arms push or pull what they carry beyond its weight, in
        /// newtons.
        arms_n: 500.0,
        /// The share of their speed someone with the heaviest load keeps.
        loaded_pace: 0.5,
        /// What a bag may weigh before it slows whoever carries it, in
        /// kilograms.
        bag_free_kg: 60.0,
        /// The share of their speed someone with the fullest bag keeps.
        bag_pace: 0.7,
        /// The energy a throw gives something, in joules.
        throw_j: 140.0,
        /// The fastest anything heavy is thrown, in metres per second.
        throw_most_m_s: 9.0,
        /// How long a tow rope is, in metres.
        rope_m: 4.0,
        /// The pull that parts a tow rope, in newtons.
        rope_breaks_n: 20000.0,
    }
}

/// How fast something carried closes on the hands, per second.
const CLOSES_PER_S: f64 = 9.0;
/// The share of an error in speed that is put right in one step: less than
/// all of it, so that nothing shakes.
const PUT_RIGHT: f64 = 0.4;
/// How stiff a rope is, as the turns per second, in radians, of what hangs
/// on it.
const ROPE_RAD_S: f64 = 12.0;
/// The most force a rope takes to stretch by a metre, in newtons.
const ROPE_STIFF_N_M: f64 = 12_000.0;
/// How much of a rope's swing in and out is taken away: 1 is all of it.
const ROPE_DAMPS: f64 = 0.8;

impl HandlingRules {
    /// The heaviest thing someone with the share `strength` of their usual
    /// strength can lift, in kilograms.
    pub fn lifts_kg(&self, strength: f64) -> f64 {
        self.lift_kg.max(0.0) * strength.clamp(0.0, 1.0)
    }

    /// The share of their usual speed someone carrying `mass_kg` keeps.
    pub fn pace(&self, mass_kg: f64) -> f64 {
        let load = (mass_kg / self.lift_kg.max(1e-3)).clamp(0.0, 1.0);
        1.0 - load * (1.0 - self.loaded_pace.clamp(0.0, 1.0))
    }

    /// The share of their usual speed someone keeps whose bag weighs
    /// `mass_kg`, when it may weigh `most_kg` at the most.
    pub fn pace_with_bag(&self, mass_kg: f64, most_kg: f64) -> f64 {
        let free_kg = self.bag_free_kg.max(0.0);
        let over = ((mass_kg - free_kg) / (most_kg - free_kg).max(1e-3)).clamp(0.0, 1.0);
        1.0 - over * (1.0 - self.bag_pace.clamp(0.0, 1.0))
    }

    /// How fast something of `mass_kg` is thrown, in metres per second.
    pub fn throws_m_s(&self, mass_kg: f64) -> f64 {
        (2.0 * self.throw_j.max(0.0) / mass_kg.max(0.1))
            .sqrt()
            .min(self.throw_most_m_s.max(0.0))
    }

    /// The force in newtons with which arms move something of `mass_kg`
    /// that is `off` metres from where it should be. `velocity` is how it
    /// moves as whoever carries it sees it, in metres per second, `up` the
    /// unit vector up and `gravity` the pull of gravity.
    pub fn carries(
        &self,
        mass_kg: f64,
        off: DVec3,
        velocity: DVec3,
        (up, gravity): (DVec3, f64),
        dt: f64,
    ) -> DVec3 {
        let wanted = off * CLOSES_PER_S - velocity;
        let push = wanted * (mass_kg * PUT_RIGHT / dt.max(1e-4));
        let most = self.arms_n.max(0.0);
        let push = push * (most / push.length().max(most).max(1e-9));
        push + up * (mass_kg * gravity)
    }

    /// The pull of a tow rope in newtons, for ends that are `apart_m`
    /// metres apart and part at `parting_m_s`, between things of the two
    /// masses in kilograms. 0 while it is slack.
    pub fn rope_pull_n(&self, apart_m: f64, parting_m_s: f64, masses_kg: (f64, f64)) -> f64 {
        taut_pull_n(self.rope_m, (apart_m, parting_m_s), masses_kg)
    }
}

/// The pull in newtons of a rope `long_m` metres long whose ends are so many
/// metres apart and part at so many metres per second, between things of the
/// two masses in kilograms. 0 while it is slack.
pub(crate) fn taut_pull_n(
    long_m: f64,
    (apart_m, parting_m_s): (f64, f64),
    (a, b): (f64, f64),
) -> f64 {
    let past_m = apart_m - long_m.max(0.1);
    if past_m <= 0.0 {
        return 0.0;
    }
    let shared_kg = a * b / (a + b).max(1e-6);
    // A rope gives the more, the heavier what hangs on it.
    let rad_s = ROPE_RAD_S.min((ROPE_STIFF_N_M / shared_kg.max(1e-6)).sqrt());
    let spring = rad_s * rad_s * past_m;
    let damping = 2.0 * ROPE_DAMPS * rad_s * parting_m_s;
    // A rope only ever pulls.
    (shared_kg * (spring + damping)).max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const G: f64 = 9.806_65;

    #[test]
    fn arms_bring_a_crate_to_the_hands_and_keep_it_there() {
        let rules = HandlingRules::default();
        let (mut at, mut velocity) = (DVec3::ZERO, DVec3::ZERO);
        let hands = DVec3::new(0.0, 0.9, -0.5);
        for _ in 0..180 {
            let force = rules.carries(39.0, hands - at, velocity, (DVec3::Y, G), DT);
            velocity += (force / 39.0 - DVec3::Y * G) * DT;
            at += velocity * DT;
        }
        assert!((at - hands).length() < 0.02, "{at:?}");
        assert!(velocity.length() < 0.05);
    }

    #[test]
    fn a_bag_slows_only_once_it_is_heavy() {
        let rules = HandlingRules::default();
        assert_eq!(rules.pace_with_bag(56.0, 90.0), 1.0);
        assert!((rules.pace_with_bag(75.0, 90.0) - 0.85).abs() < 1e-9);
        assert!((rules.pace_with_bag(120.0, 90.0) - 0.7).abs() < 1e-9);
        // A bag that may never weigh more than what is free slows nobody.
        assert_eq!(rules.pace_with_bag(40.0, 40.0), 1.0);
    }

    #[test]
    fn heavy_things_slow_whoever_carries_them_and_fly_less_far() {
        let rules = HandlingRules::default();
        assert!((rules.pace(45.0) - 0.5).abs() < 1e-9 && rules.pace(4.0) > 0.9);
        assert!(rules.throws_m_s(39.0) < 3.0 && rules.throws_m_s(2.0) == 9.0);
        assert!(rules.lifts_kg(0.5) < 39.0);
    }

    #[test]
    fn a_rope_pulls_only_when_taut_and_tows_a_crate_along() {
        let rules = HandlingRules::default();
        assert_eq!(rules.rope_pull_n(3.0, 5.0, (1_400.0, 39.0)), 0.0);
        // A car that drives off at 5 m/s, and what it tows.
        let (mut car_m, mut towed_m, mut towed_m_s) = (4.0, 0.0, 0.0);
        let mut most_n: f64 = 0.0;
        for _ in 0..600 {
            car_m += 5.0 * DT;
            let pull = rules.rope_pull_n(car_m - towed_m, 5.0 - towed_m_s, (1_400.0, 39.0));
            most_n = most_n.max(pull);
            // It scrapes along the road.
            towed_m_s = (towed_m_s + pull / 39.0 * DT - 0.4 * G * DT).max(0.0);
            towed_m += towed_m_s * DT;
        }
        assert!((towed_m_s - 5.0).abs() < 0.2, "{towed_m_s}");
        assert!(car_m - towed_m < 4.6, "{}", car_m - towed_m);
        assert!(most_n < rules.rope_breaks_n, "{most_n}");
    }
}
