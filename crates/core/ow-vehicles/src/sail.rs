//! A sailing dinghy: the wind on its sail drives it, its centreboard keeps
//! it from sliding away sideways, and its crew leans out against the heel.
//!
//! The crew trims the sail by itself, as well as it can be for the wind there
//! is over the moving boat, so whoever sails it only says whether the sail
//! is to draw and where to steer. It cannot sail straight into the wind and
//! has to tack, and before the wind it is no faster than the wind.

use crate::Boat;
use ow_math::DVec3;
use ow_rules::rule_struct;
use std::f64::consts::FRAC_PI_2;

/// The density of the air over the sea, in kilograms per cubic metre.
const AIR_KG_M3: f64 = 1.225;
/// How the sail lifts: the steepest lift slope per radian, the angle it
/// stalls at, in radians, and the drag of a sail that lies along the wind and
/// of one square to it.
const LIFT_PER_RAD: f64 = 4.2;
const STALLS_AT_RAD: f64 = 0.36;
const DRAG: (f64, f64) = (0.06, 1.25);
/// How much of the square of the lift is paid for in drag, for a sail as tall
/// and narrow as this.
const DRAG_OF_LIFT: f64 = 0.12;
/// What the hull, the mast and the crew hold against the wind over them, as an
/// area in square metres.
const WINDAGE_M2: f64 = 0.9;
/// How far the boom goes: hauled in, and let out until it meets the stays, in
/// radians from the middle of the boat.
const BOOM_RAD: (f64, f64) = (0.14, 1.4);
/// How many places of the boom are weighed up to trim the sail.
const TRIMS: u32 = 16;
/// How quickly a hull that has run aground stops, per second.
const AGROUND_DRAG_PER_S: f64 = 6.0;
/// The speed at which the rudder has its full effect, in metres per second.
const RUDDER_SPEED_M_S: f64 = 2.0;
/// The slowest the centreboard is reckoned with, in metres per second: a
/// board that hardly moves holds little.
const BOARD_SPEED_M_S: f64 = 0.8;
/// How quickly the hull takes up the height of the water, and the heel the
/// push of the wind, per second.
const HEAVE_PER_S: f64 = 10.0;
const HEEL_PER_S: f64 = 1.5;

rule_struct! {
    /// One sailing dinghy. The defaults are a boat for two of 4.2 m.
    pub struct DinghyRules under "dinghy" {
        /// Mass with one aboard, in kilograms.
        mass_kg: 210.0,
        /// Overall length in metres.
        length_m: 4.2,
        /// Overall width in metres.
        width_m: 1.6,
        /// Height from keel to the top of the hull, in metres.
        height_m: 0.65,
        /// How deep the hull sits in the water with the board up, in metres.
        draught_m: 0.2,
        /// The area of the sail, in square metres.
        sail_m2: 9.0,
        /// The height of the mast over the keel, in metres.
        mast_m: 6.0,
        /// The water's resistance going ahead, in newtons per (metre per
        /// second) squared.
        hull_drag_n_s2_per_m2: 20.0,
        /// How hard the centreboard holds, in newtons per (metre per second)
        /// squared, the one speed being that ahead and the other sideways.
        board_n_s2_per_m2: 900.0,
        /// How far the middle of the sail is above that of the centreboard,
        /// in metres.
        heeling_arm_m: 2.9,
        /// The most the hull and a crew that leans out can hold against, in
        /// newton metres. The sail is eased beyond it.
        righting_nm: 1_500.0,
        /// How far it heels when they hold as hard as they can, in radians.
        heel_rad: 0.4,
        /// How fast full helm turns it at speed, in radians per second.
        turn_rate_rad_s: 0.9,
        /// How fast the rudder can be worked to turn it when it lies still,
        /// in radians per second.
        sculled_rad_s: 0.22,
        /// 1 when one is moored near where players start by the sea, else 0.
        present: 1.0,
    }
}

impl DinghyRules {
    /// A boat for two, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// Faster, and stiffer against the wind.
    pub fn arcade() -> Self {
        Self {
            hull_drag_n_s2_per_m2: 9.0,
            righting_nm: 3_000.0,
            turn_rate_rad_s: 1.4,
            sculled_rad_s: 0.5,
            ..Self::default()
        }
    }
}

/// What whoever sails asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DinghyControls {
    /// How much of the sail draws, 0 to 1. At 0 it is let fly.
    pub sheet: f64,
    /// Helm to starboard (positive, turning right) or port, -1 to 1.
    pub helm: f64,
}

/// What the wind does to the sail.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Push {
    ahead_n: f64,
    /// To starboard.
    aside_n: f64,
}

/// A dinghy on the water. Its frame is that of [`Boat`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dinghy {
    /// The hull: where it is, where it points and how it moves.
    pub hull: Boat,
    /// How far it leans to starboard, in radians.
    pub heel_rad: f64,
}

/// How far a sail's boom is let out, in radians, to starboard positive, for a
/// wind that blows from `off_bow_rad` clockwise from the bow. It goes to the
/// side the wind blows to.
pub fn boom_rad(off_bow_rad: f64) -> f64 {
    let off = ow_math::wrap_angle(off_bow_rad);
    let (hauled, out) = BOOM_RAD;
    // Half as far out as the wind is round, and a little less.
    let let_out = (off.abs() * 0.5 - 0.15).clamp(hauled, out);
    if off > 0.0 { -let_out } else { let_out }
}

/// The push of the wind on a sail whose boom is `boom_rad` out to the lee
/// side, for a wind of `speed_m_s` from `off_bow_rad` off the bow, both
/// angles at least 0. The sideways part is to the lee side.
fn push_of(area_m2: f64, speed_m_s: f64, off_bow_rad: f64, boom_rad: f64) -> Push {
    let meets_rad = off_bow_rad - boom_rad;
    if meets_rad <= 0.0 {
        // It flaps, and only drags.
        let drag = 0.5 * AIR_KG_M3 * speed_m_s * speed_m_s * area_m2 * DRAG.0;
        return Push {
            ahead_n: -drag * off_bow_rad.cos(),
            aside_n: drag * off_bow_rad.sin(),
        };
    }
    let lift = if meets_rad < STALLS_AT_RAD {
        LIFT_PER_RAD * meets_rad
    } else {
        // What is left once the wind has let go of the sail.
        let past = ((meets_rad - STALLS_AT_RAD) / (FRAC_PI_2 - STALLS_AT_RAD)).min(1.0);
        LIFT_PER_RAD * STALLS_AT_RAD * (1.0 - past)
    };
    let square = meets_rad.sin().powi(2);
    let drag = DRAG.0 + (DRAG.1 - DRAG.0) * square + DRAG_OF_LIFT * lift * lift;
    let force = 0.5 * AIR_KG_M3 * speed_m_s * speed_m_s * area_m2;
    let (sin, cos) = off_bow_rad.sin_cos();
    Push {
        ahead_n: force * (lift * sin - drag * cos),
        aside_n: force * (lift * cos + drag * sin),
    }
}

impl Dinghy {
    /// A dinghy lying still at a place.
    pub fn new(position: DVec3, heading_rad: f64) -> Self {
        Self {
            hull: Boat::new(position, heading_rad),
            heel_rad: 0.0,
        }
    }

    /// The push of the wind on the sail, trimmed as well as can be, and eased
    /// where the crew could not hold the boat up.
    fn driven_by(&self, rules: &DinghyRules, sheet: f64, wind: DVec3) -> Push {
        let over = wind - self.hull.velocity();
        let speed_m_s = over.x.hypot(over.z);
        if speed_m_s < 1e-3 {
            return Push::default();
        }
        // Where it comes from, which is against the way it blows.
        let from_rad = (-over.x).atan2(over.z);
        let off_rad = ow_math::wrap_angle(from_rad - self.hull.heading_rad);
        let lee = if off_rad > 0.0 { -1.0 } else { 1.0 };
        let off_rad = off_rad.abs();
        let slack = push_of(rules.sail_m2, speed_m_s, off_rad, off_rad);
        let (hauled, out) = BOOM_RAD;
        let best = (0..=TRIMS)
            .map(|trim| hauled + (out - hauled) * f64::from(trim) / f64::from(TRIMS))
            .map(|boom| push_of(rules.sail_m2, speed_m_s, off_rad, boom))
            .max_by(|a, b| a.ahead_n.total_cmp(&b.ahead_n))
            .unwrap_or(slack);
        let most_n = rules.righting_nm / rules.heeling_arm_m.max(0.1);
        let held = (most_n / best.aside_n.abs().max(1e-6)).min(1.0);
        let drawn = sheet * held;
        let blown_n = 0.5 * AIR_KG_M3 * speed_m_s * speed_m_s * WINDAGE_M2;
        let (sin, cos) = off_rad.sin_cos();
        Push {
            ahead_n: slack.ahead_n + (best.ahead_n - slack.ahead_n) * drawn - blown_n * cos,
            aside_n: lee * (slack.aside_n + (best.aside_n - slack.aside_n) * drawn + blown_n * sin),
        }
    }

    /// Advances the dinghy by `dt_seconds` in a `wind`, in metres per second.
    ///
    /// `surface_m` is the height of the water under it and `depth_m` how deep
    /// the water is there, both in metres. Where it is shallower than the
    /// hull's draught the boat runs aground. Whoever is in it can push it off
    /// again: with the sail let fly it drifts back out.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &DinghyRules,
        controls: &DinghyControls,
        wind: DVec3,
        surface_m: f64,
        depth_m: f64,
    ) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return;
        }
        let clean = |v: f64, least: f64| {
            if v.is_finite() {
                v.clamp(least, 1.0)
            } else {
                0.0
            }
        };
        let (sheet, helm) = (clean(controls.sheet, 0.0), clean(controls.helm, -1.0));
        let mass = rules.mass_kg.max(1.0);
        let count = (dt_seconds * 60.0).ceil().clamp(1.0, 120.0);
        let dt = dt_seconds / count;
        for _ in 0..count as u32 {
            let push = self.driven_by(rules, sheet, wind);
            let hull = &mut self.hull;
            hull.aground = depth_m < rules.draught_m;
            let drag = rules.hull_drag_n_s2_per_m2 * hull.speed_m_s * hull.speed_m_s.abs();
            hull.speed_m_s += (push.ahead_n - drag) / mass * dt;
            // The board holds the harder the faster water runs over it. It
            // is stiff, so it is worked out for the end of the step.
            let holds = rules.board_n_s2_per_m2 * hull.speed_m_s.abs().max(BOARD_SPEED_M_S);
            hull.drift_m_s =
                (hull.drift_m_s + push.aside_n / mass * dt) / (1.0 + holds / mass * dt);
            if hull.aground {
                let stop = (AGROUND_DRAG_PER_S * dt).min(1.0);
                hull.speed_m_s -= hull.speed_m_s.max(0.0) * stop;
                hull.drift_m_s -= hull.drift_m_s * stop;
                if sheet <= 0.0 {
                    hull.speed_m_s = hull.speed_m_s.min(-0.5);
                }
            }

            let rudder = (hull.speed_m_s / RUDDER_SPEED_M_S).clamp(0.0, 1.0);
            let turn =
                helm * (rules.turn_rate_rad_s * rudder + rules.sculled_rad_s * (1.0 - rudder));
            hull.heading_rad = ow_math::wrap_angle(hull.heading_rad + turn * dt);

            let velocity = hull.velocity();
            hull.position.x += velocity.x * dt;
            hull.position.z += velocity.z * dt;
            hull.position.y += (surface_m - hull.position.y) * (HEAVE_PER_S * dt).min(1.0);

            let heeled = push.aside_n * rules.heeling_arm_m / rules.righting_nm.max(1.0);
            let wanted = heeled.clamp(-1.0, 1.0) * rules.heel_rad;
            self.heel_rad += (wanted - self.heel_rad) * (HEEL_PER_S * dt).min(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const DT: f64 = 1.0 / 60.0;
    /// A breeze of 6 m/s from the north.
    const BREEZE: DVec3 = DVec3::new(0.0, 0.0, 6.0);

    /// Sails for half a minute on a heading, from rest.
    fn sailed(heading_deg: f64, wind: DVec3, sheet: f64) -> Dinghy {
        let mut dinghy = Dinghy::new(DVec3::ZERO, heading_deg.to_radians());
        let controls = DinghyControls { sheet, helm: 0.0 };
        for _ in 0..(30.0 / DT) as u32 {
            dinghy.step(DT, &DinghyRules::realistic(), &controls, wind, 0.0, 20.0);
        }
        dinghy
    }

    #[test]
    fn it_is_fastest_across_the_wind_and_makes_no_way_into_it() {
        let speed = |heading_deg| sailed(heading_deg, BREEZE, 1.0).hull.speed_m_s;
        assert!(speed(0.0) < 0.0, "{}", speed(0.0));
        assert!(speed(20.0) < 0.5, "{}", speed(20.0));
        let (close, across, before) = (speed(50.0), speed(100.0), speed(180.0));
        assert!((1.4..3.0).contains(&close), "{close}");
        assert!((2.3..4.5).contains(&across), "{across}");
        assert!((1.5..3.0).contains(&before), "{before}");
        assert!(across > close && across > before);
        // The same on the other side.
        assert!((speed(310.0) - close).abs() < 1e-6);
    }

    #[test]
    fn it_gains_ground_to_windward_and_slides_a_little_to_leeward() {
        // Heading north-east with the wind from the north.
        let sailed = sailed(50.0, BREEZE, 1.0);
        assert!(sailed.hull.position.z < -15.0, "{:?}", sailed.hull);
        let leeway = (sailed.hull.drift_m_s / sailed.hull.speed_m_s)
            .atan()
            .to_degrees();
        assert!((1.0..12.0).contains(&leeway), "{leeway}");
        // It heels away from the wind, which is on its left.
        assert!(
            (0.05..0.4).contains(&sailed.heel_rad),
            "{}",
            sailed.heel_rad
        );
    }

    #[test]
    fn a_strong_wind_is_eased_out_of_the_sail_and_does_not_push_it_over() {
        let strong = sailed(90.0, BREEZE * 2.5, 1.0);
        assert!(strong.heel_rad <= DinghyRules::realistic().heel_rad + 1e-9);
        assert!(
            (3.5..9.0).contains(&strong.hull.speed_m_s),
            "{}",
            strong.hull.speed_m_s
        );
    }

    #[test]
    fn with_the_sail_let_fly_or_no_wind_it_goes_nowhere() {
        let flying = sailed(90.0, BREEZE, 0.0);
        assert!(flying.hull.speed_m_s.abs() < 0.5, "{:?}", flying.hull);
        let calm = sailed(90.0, DVec3::ZERO, 1.0);
        assert!(calm.hull.position.x.abs() < 1e-6);
    }

    #[test]
    fn it_can_be_turned_out_of_the_wind_and_goes_about() {
        let rules = DinghyRules::realistic();
        let mut dinghy = Dinghy::new(DVec3::ZERO, 0.0);
        let steer = |dinghy: &mut Dinghy, helm: f64, seconds: f64| {
            let controls = DinghyControls { sheet: 1.0, helm };
            for _ in 0..(seconds / DT) as u32 {
                dinghy.step(DT, &rules, &controls, BREEZE, 0.0, 20.0);
            }
        };
        // Head to wind with no way on: it is worked round with the rudder.
        steer(&mut dinghy, 1.0, 6.0);
        steer(&mut dinghy, 0.0, 15.0);
        assert!(dinghy.hull.speed_m_s > 1.5, "{:?}", dinghy.hull);
        // Through the wind onto the other side.
        steer(&mut dinghy, -1.0, 5.0);
        steer(&mut dinghy, 0.0, 15.0);
        assert!(dinghy.heel_rad < -0.05, "{dinghy:?}");
        assert!(dinghy.hull.speed_m_s > 1.5, "{:?}", dinghy.hull);
    }

    #[test]
    fn the_boom_goes_to_the_lee_side() {
        assert!(boom_rad(1.0) < 0.0 && boom_rad(-1.0) > 0.0);
        assert!(boom_rad(3.0).abs() > boom_rad(0.8).abs());
        assert!((boom_rad(1.0) - boom_rad(1.0 + 2.0 * PI)).abs() < 1e-9);
    }

    #[test]
    fn on_the_sand_it_stops_and_backs_off_with_the_sail_let_fly() {
        let rules = DinghyRules::realistic();
        let mut dinghy = sailed(90.0, BREEZE, 1.0);
        let mut step = |sheet: f64| {
            let controls = DinghyControls { sheet, helm: 0.0 };
            for _ in 0..120 {
                dinghy.step(DT, &rules, &controls, BREEZE, 0.0, 0.1);
            }
            (dinghy.hull.aground, dinghy.hull.speed_m_s)
        };
        let (aground, stopped) = step(1.0);
        assert!(aground && stopped.abs() < 0.3, "{stopped}");
        assert!(step(0.0).1 < -0.3);
    }
}
