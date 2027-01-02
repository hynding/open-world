//! A load on a line under a helicopter, such as a bucket of water.

use ow_math::DVec3;
use ow_rules::rule_struct;

rule_struct! {
    /// The bucket that a helicopter carries water in.
    pub struct BucketRules under "bucket" {
        /// 1 has helicopters carry a bucket; 0 has none do.
        enabled: 1.0,
        /// How long the line it hangs on is, in metres.
        line_m: 10.0,
        /// How long it takes to fill while it is in water, in seconds.
        fills_s: 3.0,
        /// How long all of it takes to run out, in seconds.
        pours_s: 2.5,
        /// How far from the middle of the falling water a burning tree is still put
        /// out, in metres.
        douses_within_m: 6.0,
        /// From higher than this it comes down as mist and puts nothing out, in metres.
        falls_from_m: 70.0,
        /// How fast the air slows its swinging, as a share a second.
        drag_a_second: 0.15,
    }
}

rule_struct! {
    /// The line that a helicopter lifts cars and loose things on.
    pub struct SlingRules under "sling" {
        /// 1 has helicopters lift things; 0 has none do.
        enabled: 1.0,
        /// How long the line is, in metres.
        line_m: 9.0,
        /// How far to the side of the hook something may stand to be hooked up, in metres.
        aside_m: 4.0,
        /// How hard the line may be pulled before it parts, in newtons.
        breaks_n: 180_000.0,
        /// How fast the crew steady what swings, as a share a second.
        steadies_a_second: 0.35,
    }
}

/// How stiff the line is: how fast a load bounces on it, in radians per second.
const BOUNCES_RAD_S: f64 = 11.0;
/// How soon that bouncing dies away, as a share of the soonest it can.
const DAMPED_SHARE: f64 = 0.8;

impl SlingRules {
    /// The pull in newtons on a load of `mass_kg` kilograms that is `apart_m` metres from the
    /// hook and leaves it at `parting_m_s` metres per second. 0 while the line is slack.
    pub fn pull_n(&self, apart_m: f64, parting_m_s: f64, mass_kg: f64) -> f64 {
        let past_m = apart_m - self.line_m.max(0.1);
        if past_m <= 0.0 {
            return 0.0;
        }
        let back = past_m * BOUNCES_RAD_S * BOUNCES_RAD_S;
        let held = parting_m_s * 2.0 * DAMPED_SHARE * BOUNCES_RAD_S;
        (mass_kg.max(0.0) * (back + held)).max(0.0)
    }
}

/// A load that hangs on a line and swings, in a frame with Y up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlungLoad {
    /// Where it is, in metres.
    pub at: DVec3,
    /// How fast it goes, in metres per second.
    pub velocity: DVec3,
}

impl SlungLoad {
    /// One that hangs still `line_m` metres under `hook`.
    pub fn under(hook: DVec3, line_m: f64) -> Self {
        Self {
            at: hook - DVec3::Y * line_m,
            velocity: DVec3::ZERO,
        }
    }

    /// Goes on for `dt` seconds while the line holds it within its length of `hook`. It
    /// does not sink below `floor_m`, a height in metres, if there is one. Gravity pulls it
    /// down at `gravity_m_s2`, in metres per second squared.
    pub fn step(
        &mut self,
        dt: f64,
        hook: DVec3,
        rules: &BucketRules,
        gravity_m_s2: f64,
        floor_m: Option<f64>,
    ) {
        if dt <= 0.0 {
            return;
        }
        let was = self.at;
        let slowed = (1.0 - rules.drag_a_second * dt).clamp(0.0, 1.0);
        let velocity = (self.velocity - DVec3::Y * (gravity_m_s2 * dt)) * slowed;
        let mut at = was + velocity * dt;
        if let Some(floor_m) = floor_m.filter(|floor_m| at.y < *floor_m) {
            at.y = floor_m;
        }
        let way = at - hook;
        let line_m = rules.line_m.max(0.1);
        if way.length() > line_m {
            at = hook + way * (line_m / way.length());
        }
        self.velocity = (at - was) * (1.0 / dt);
        self.at = at;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_nature::EARTH_GRAVITY_M_S2;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn it_hangs_still_and_trails_behind_one_who_sets_off() {
        let rules = BucketRules::default();
        let mut hook = DVec3::new(0.0, 40.0, 0.0);
        let mut load = SlungLoad::under(hook, rules.line_m);
        for _ in 0..300 {
            load.step(DT, hook, &rules, EARTH_GRAVITY_M_S2, Some(0.0));
        }
        assert!(load.at.distance(DVec3::new(0.0, 30.0, 0.0)) < 0.01);
        let mut furthest_m: f64 = 0.0;
        for step in 0..240 {
            // Speeds up north by 3 m/s each second.
            hook.z -= 3.0 * DT * f64::from(step) * DT;
            load.step(DT, hook, &rules, EARTH_GRAVITY_M_S2, Some(0.0));
            furthest_m = furthest_m.max(load.at.z - hook.z);
            assert!(load.at.distance(hook) < rules.line_m + 1e-6);
        }
        assert!((2.0..7.0).contains(&furthest_m), "{furthest_m} m behind");
    }

    #[test]
    fn it_swings_as_a_pendulum_does_and_comes_to_rest() {
        let rules = BucketRules::default();
        let hook = DVec3::ZERO;
        let mut load = SlungLoad::under(hook, rules.line_m);
        load.velocity = DVec3::new(2.0, 0.0, 0.0);
        // Half a swing of a pendulum ten metres long takes 3.2 s.
        let mut crossed_s = 0.0;
        for step in 1..600 {
            let was_m = load.at.x;
            load.step(DT, hook, &rules, EARTH_GRAVITY_M_S2, None);
            if was_m > 0.0 && load.at.x <= 0.0 {
                crossed_s = f64::from(step) * DT;
                break;
            }
        }
        assert!((2.9..3.6).contains(&crossed_s), "{crossed_s} s");
        for _ in 0..3600 {
            load.step(DT, hook, &rules, EARTH_GRAVITY_M_S2, None);
        }
        assert!(load.at.x.abs() < 0.05, "{:?}", load.at);
    }

    #[test]
    fn it_lies_on_the_ground_while_the_line_is_slack() {
        let rules = BucketRules::default();
        let hook = DVec3::new(0.0, 6.0, 0.0);
        let mut load = SlungLoad::under(hook, 5.0);
        for _ in 0..120 {
            load.step(DT, hook, &rules, EARTH_GRAVITY_M_S2, Some(0.0));
        }
        assert!(load.at.y.abs() < 1e-9);
    }

    #[test]
    fn a_line_holds_what_hangs_on_it_near_its_own_length() {
        const DT: f64 = 1.0 / 60.0;
        let rules = SlingRules::default();
        let (mass_kg, gravity_m_s2) = (1_500.0, 9.81);
        // It falls the last metre into the line.
        let (mut down_m, mut falls_m_s) = (rules.line_m - 1.0, 0.0);
        let mut most_n = 0.0_f64;
        for _ in 0..600 {
            let pull_n = rules.pull_n(down_m, falls_m_s, mass_kg);
            most_n = most_n.max(pull_n);
            falls_m_s += (gravity_m_s2 - pull_n / mass_kg) * DT;
            down_m += falls_m_s * DT;
        }
        assert!((down_m - rules.line_m - 0.08).abs() < 0.02, "{down_m} m");
        assert!(
            falls_m_s.abs() < 0.01 && most_n < rules.breaks_n,
            "{most_n} N"
        );
        assert_eq!(rules.pull_n(rules.line_m - 0.1, 5.0, mass_kg), 0.0);
    }
}
