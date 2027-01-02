//! A horse with a rider on it.

use crate::{Bike, BikeControls, BikeRules};
use ow_nature::{EARTH_GRAVITY_M_S2, NatureRules};
use ow_rules::rule_struct;

/// Below this speed a horse turns where it stands, in metres per second.
const TURNS_BELOW_M_S: f64 = 0.6;
/// The steepest a horse goes straight up, as a rise for each metre.
const CLIMBS_UP_TO: f64 = 0.9;

rule_struct! {
    /// A riding horse and the stables where some wait. The defaults are a quarter
    /// horse that knows its work.
    pub struct HorseRules under "horse" {
        /// 1 has horses wait at the stables; 0 leaves them out.
        present: 1.0,
        /// Mass with a rider and a saddle, in kilograms.
        mass_kg: 580.0,
        /// Length from the nose to the tail in metres.
        length_m: 2.45,
        /// Width across the barrel in metres.
        width_m: 0.6,
        /// Height at the top of the head in metres.
        height_m: 2.15,
        /// How fast it walks, in metres per second.
        walk_m_s: 1.7,
        /// How fast it trots, in metres per second.
        trot_m_s: 3.9,
        /// How fast it gallops, in metres per second.
        gallop_m_s: 13.0,
        /// How quickly it gathers speed, in metres per second squared.
        gathers_m_s2: 2.4,
        /// How quickly it slows when nobody asks it to go on, in metres per second
        /// squared.
        eases_m_s2: 1.3,
        /// How quickly it stops when the reins are drawn in, in metres per second squared.
        stops_m_s2: 4.5,
        /// The tightest circle it goes round, by its radius in metres.
        turn_radius_m: 1.6,
        /// The furthest it leans in a turn, in radians.
        max_lean_rad: 0.4,
        /// How fast it turns where it stands, in radians per second.
        turns_rad_s: 1.4,
        /// The deepest water it goes into, in metres.
        wades_m: 1.1,
        /// How high it jumps, in metres.
        jumps_m: 1.25,
        /// The slowest it goes and still jumps, in metres per second.
        jumps_from_m_s: 3.0,
        /// How long it needs between two jumps, in seconds.
        gathers_itself_s: 0.6,
    }
}

/// How a horse is asked to go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pace {
    /// At a walk.
    Walk,
    /// At a trot.
    #[default]
    Trot,
    /// At a gallop.
    Gallop,
}

/// A horse off the ground, or on it since a while.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Leap {
    /// How fast it rises, in metres per second, or falls when below 0. `None`
    /// on the ground.
    pub rises_m_s: Option<f64>,
    /// How long until it can jump again, in seconds.
    pub rests_s: f64,
}

impl Leap {
    /// Whether all four hooves are off the ground.
    pub fn is_up(&self) -> bool {
        self.rises_m_s.is_some()
    }

    /// Moves on by `dt_seconds`, with a horse at `speed_m_s` that is asked to jump or not,
    /// and returns how much higher it is, in metres. Its legs throw it up as fast in any
    /// world; how high it comes is for `gravity_m_s2`, in metres per second squared.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        asked: bool,
        speed_m_s: f64,
        rules: &HorseRules,
        gravity_m_s2: f64,
    ) -> f64 {
        let dt = if dt_seconds.is_finite() {
            dt_seconds.max(0.0)
        } else {
            0.0
        };
        if self.rises_m_s.is_none() {
            self.rests_s = (self.rests_s - dt).max(0.0);
            let can = self.rests_s <= 0.0 && speed_m_s >= rules.jumps_from_m_s;
            if asked && can && rules.jumps_m > 0.0 {
                self.rises_m_s = Some((2.0 * EARTH_GRAVITY_M_S2 * rules.jumps_m).sqrt());
            }
        }
        let Some(rises) = &mut self.rises_m_s else {
            return 0.0;
        };
        let was = *rises;
        *rises -= gravity_m_s2 * dt;
        (was + *rises) * 0.5 * dt
    }

    /// Sets it down.
    pub fn land(&mut self, rules: &HorseRules) {
        self.rises_m_s = None;
        self.rests_s = rules.gathers_itself_s;
    }
}

impl HorseRules {
    /// How fast it goes at a pace, in metres per second.
    pub fn speed_m_s(&self, pace: Pace) -> f64 {
        match pace {
            Pace::Walk => self.walk_m_s,
            Pace::Trot => self.trot_m_s,
            Pace::Gallop => self.gallop_m_s,
        }
    }

    /// Whatever it is asked for, the horse as something [`Bike`] can move.
    fn moving(&self, speed_m_s: f64, pace: Pace, slope: f64, nature: &NatureRules) -> BikeRules {
        let is_slower = speed_m_s < self.speed_m_s(pace);
        // Going up it pushes that much harder.
        let up = slope.clamp(0.0, CLIMBS_UP_TO);
        let hill_n = self.mass_kg * nature.gravity_m_s2 * up / (1.0 + up * up).sqrt();
        let eases = self.eases_m_s2.max(0.0);
        // Hooves dig in: a horse pushes and stops as hard however little it weighs.
        let pressed = nature.pull_share().min(1.0);
        let drive_n = (self.mass_kg * (self.gathers_m_s2 + eases) + hill_n) / pressed;
        BikeRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            // With the bars as far round as one radian.
            wheelbase_m: self.turn_radius_m.max(0.1) * 1.0_f64.tan(),
            max_steer_rad: 1.0,
            power_w: if is_slower { f64::MAX } else { 0.0 },
            drive_n,
            braking_m_s2: self.stops_m_s2 / pressed,
            drag_area_m2: 0.0,
            rolling_drag: eases / nature.gravity_m_s2,
            max_lean_rad: self.max_lean_rad,
            sinks: 0.0,
            ..BikeRules::default()
        }
    }

    /// Moves a horse for `dt_seconds` as [`Bike::step`] does, and returns how far it
    /// went over the ground, in metres east and south. Unlike a bike it turns where it
    /// stands, holds its speed downhill, and goes as well on grass and sand as on a road.
    pub fn step(
        &self,
        horse: &mut Bike,
        dt_seconds: f64,
        controls: &BikeControls,
        pace: Pace,
        slope: f64,
        nature: &NatureRules,
    ) -> (f64, f64) {
        let slope = if slope.is_finite() { slope } else { 0.0 };
        let moving = self.moving(horse.speed_m_s, pace, slope, nature);
        if horse.speed_m_s < TURNS_BELOW_M_S && controls.steer.is_finite() && dt_seconds.is_finite()
        {
            let turned = controls.steer.clamp(-1.0, 1.0) * self.turns_rad_s * dt_seconds.max(0.0);
            horse.heading_rad = ow_math::wrap_angle(horse.heading_rad + turned);
        }
        horse.step(dt_seconds, &moving, controls, slope.max(0.0), nature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const DT: f64 = 1.0 / 60.0;

    fn ride(horse: &mut Bike, seconds: f64, controls: BikeControls, pace: Pace, slope: f64) -> f64 {
        let rules = HorseRules::default();
        let mut went_m = 0.0;
        for _ in 0..(seconds / DT) as u32 {
            let (east, south) =
                rules.step(horse, DT, &controls, pace, slope, &NatureRules::default());
            went_m += east.hypot(south);
        }
        went_m
    }

    fn on() -> BikeControls {
        BikeControls {
            throttle: 1.0,
            ..BikeControls::default()
        }
    }

    #[test]
    fn a_horse_goes_as_fast_as_each_pace_is_and_no_faster() {
        let rules = HorseRules::default();
        for pace in [Pace::Walk, Pace::Trot, Pace::Gallop] {
            for slope in [-0.2, 0.0, 0.3] {
                let mut horse = Bike::new(0.0);
                ride(&mut horse, 12.0, on(), pace, slope);
                let is_near = (horse.speed_m_s - rules.speed_m_s(pace)).abs() < 0.1;
                assert!(is_near, "{pace:?} on {slope}: {}", horse.speed_m_s);
            }
        }
    }

    #[test]
    fn it_slows_by_itself_and_stops_sooner_when_the_reins_are_drawn_in() {
        let mut gallops = Bike::new(0.0);
        ride(&mut gallops, 12.0, on(), Pace::Gallop, 0.0);
        let mut reined = gallops;
        let eased_m = ride(&mut gallops, 15.0, BikeControls::default(), Pace::Trot, 0.0);
        let brake = BikeControls {
            brake: 1.0,
            ..BikeControls::default()
        };
        let reined_m = ride(&mut reined, 15.0, brake, Pace::Trot, 0.0);
        assert_eq!((gallops.speed_m_s, reined.speed_m_s), (0.0, 0.0));
        assert!(
            (50.0..80.0).contains(&eased_m) && reined_m < 20.0,
            "{eased_m} and {reined_m}"
        );
    }

    #[test]
    fn a_horse_jumps_as_high_as_the_rules_say_and_only_at_a_trot_or_faster() {
        let rules = HorseRules::default();
        let mut leap = Leap::default();
        assert_eq!(
            leap.step(DT, true, rules.walk_m_s, &rules, EARTH_GRAVITY_M_S2),
            0.0
        );
        let (mut height_m, mut top_m, mut up_s) = (0.0_f64, 0.0_f64, 0.0);
        while up_s < 5.0 {
            height_m += leap.step(DT, true, rules.gallop_m_s, &rules, EARTH_GRAVITY_M_S2);
            top_m = top_m.max(height_m);
            up_s += DT;
            if height_m <= 0.0 {
                leap.land(&rules);
                break;
            }
        }
        assert!((top_m - rules.jumps_m).abs() < 0.02, "{top_m}");
        assert!((0.9..1.1).contains(&up_s), "{up_s}");
        // It has to gather itself first.
        assert_eq!(
            leap.step(DT, true, rules.gallop_m_s, &rules, EARTH_GRAVITY_M_S2),
            0.0
        );
        assert!(!leap.is_up());
        for _ in 0..60 {
            leap.step(DT, true, rules.gallop_m_s, &rules, EARTH_GRAVITY_M_S2);
        }
        assert!(leap.is_up());
    }

    #[test]
    fn it_turns_where_it_stands_and_in_a_small_circle() {
        let mut stands = Bike::new(0.0);
        let steer = BikeControls {
            steer: 1.0,
            ..BikeControls::default()
        };
        assert_eq!(ride(&mut stands, 1.0, steer, Pace::Trot, 0.0), 0.0);
        assert!((stands.heading_rad - 1.4).abs() < 0.1, "{stands:?}");

        // Once round a circle of 1.6 m takes six seconds at 1.7 m/s.
        let rules = HorseRules::default();
        let mut walks = Bike::new(0.0);
        walks.speed_m_s = rules.walk_m_s;
        let goes = BikeControls {
            throttle: 1.0,
            ..steer
        };
        let once_s = TAU * rules.turn_radius_m / rules.walk_m_s;
        ride(&mut walks, once_s, goes, Pace::Walk, 0.0);
        assert!(walks.heading_rad.cos() > 0.95, "{walks:?}");
    }
}
