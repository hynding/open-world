//! What holds a trailer to the car that pulls it, and a car to the truck that lifts it.
//!
//! The ball behind the one ahead and the eye at the front of the one behind are drawn
//! together by forces alone, as a rope is, so a trailer follows alike on every physics
//! adapter, swings out in a turn and folds up when it is backed the wrong way.

use crate::{CarKind, CarRules};
use ow_math::{DVec3, Vec3};
use ow_rules::rule_struct;

/// How far the drawbar of a trailer reaches ahead of its bed, in metres.
pub const DRAWBAR_M: f32 = 1.1;
/// How high the bed of a trailer is, as a share of its height.
pub const TRAILER_BED_UP: f32 = 0.55;
/// How wide its bed is between its sides, as a share of its width.
pub const TRAILER_BED_WIDE: f32 = 0.74;
/// How far behind a car the ball of its hitch is, and how high over the road, in metres.
const BALL_BEHIND_M: f32 = 0.12;
const BALL_UP_M: f32 = 0.45;
/// How far behind a tow truck its fork holds a car: far enough to turn a corner with it.
pub const FORK_M: f32 = 0.65;
/// How high the end of a car is held when nobody has lifted it, in metres.
const BUMPER_UP_M: f32 = 0.35;
/// The share of the mass of what hangs behind that its front end is felt as: it swings.
const FELT_SHARE: f64 = 0.25;
/// How stiff a hold may be for its forces to settle, against one over the step squared, and
/// how strongly it may be damped, against one over the step.
const STIFF_MOST: f64 = 0.15;
const DAMPED_MOST: f64 = 0.6;

rule_struct! {
    /// How trailers are hitched and cars are lifted.
    pub struct HitchRules under "hitch" {
        /// 1 lets cars pull trailers and tow trucks lift cars; 0 does not.
        enabled: 1.0,
        /// How far the eye of a trailer may be from the ball to be drawn onto it, in metres.
        reach_m: 3.2,
        /// How long it takes to draw it there, in seconds.
        draws_s: 2.0,
        /// How stiffly it holds, in newtons for each metre and each kilogram drawn.
        stiffness_per_s2: 400.0,
        /// How far the two are torn apart when they let go, in metres.
        lets_go_m: 0.8,
        /// How high over the road a tow truck lifts the end of a car, in metres.
        lifts_to_m: 0.85,
    }
}

/// Where two cars are held together, each from its balance point in its own axes, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hung {
    /// The ball or the fork of the one ahead.
    pub ball_m: Vec3,
    /// What it holds of the one behind.
    pub eye_m: Vec3,
}

impl CarKind {
    /// Whether it has a ball to pull a trailer with.
    pub fn has_ball(self) -> bool {
        !matches!(self, Self::Sports | Self::GolfCart | Self::Trailer)
    }

    /// Whether a tow truck can lift one end of it.
    pub fn can_be_lifted(self) -> bool {
        !matches!(self, Self::BoxTruck | Self::TowTruck | Self::Trailer)
    }
}

impl Hung {
    /// How `behind` is held by `ahead`, each a kind of car and the rules it goes by, or
    /// nothing where the one cannot take the other. A trailer has its eye in front; a car is
    /// lifted by its tail where `by_tail` says so.
    pub fn between(
        ahead: (CarKind, &CarRules),
        behind: (CarKind, &CarRules),
        by_tail: bool,
        rules: &HitchRules,
    ) -> Option<Self> {
        let of = |rules: &CarRules| (rules.length_m as f32 * 0.5, rules.balance_height_m as f32);
        let ((half_m, balance_m), (its_half_m, its_balance_m)) = (of(ahead.1), of(behind.1));
        if behind.0 == CarKind::Trailer {
            return ahead.0.has_ball().then(|| Self {
                ball_m: Vec3::new(0.0, BALL_UP_M - balance_m, half_m + BALL_BEHIND_M),
                eye_m: Vec3::new(0.0, BALL_UP_M - its_balance_m, -its_half_m - DRAWBAR_M),
            });
        }
        let end = if by_tail { 1.0 } else { -1.0 };
        let lifts = ahead.0 == CarKind::TowTruck && behind.0.can_be_lifted();
        lifts.then(|| Self {
            ball_m: Vec3::new(0.0, rules.lifts_to_m as f32 - balance_m, half_m + FORK_M),
            eye_m: Vec3::new(0.0, BUMPER_UP_M - its_balance_m, end * its_half_m),
        })
    }
}

/// The force that draws the eye of something of `mass_kg` over `off_m` onto a ball, in
/// newtons, when the ball goes at `ahead_m_s` as seen from the eye.
pub fn draws(
    rules: &HitchRules,
    off_m: DVec3,
    ahead_m_s: DVec3,
    mass_kg: f64,
    dt_seconds: f64,
) -> DVec3 {
    if !(off_m.is_finite() && ahead_m_s.is_finite() && dt_seconds > 0.0) {
        return DVec3::ZERO;
    }
    let stiff = rules
        .stiffness_per_s2
        .clamp(0.0, STIFF_MOST / (dt_seconds * dt_seconds));
    let damped = (2.0 * stiff.sqrt()).min(DAMPED_MOST / dt_seconds);
    (off_m * stiff + ahead_m_s * damped) * (mass_kg.max(0.0) * FELT_SHARE)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hung(ahead: CarKind, behind: CarKind, by_tail: bool) -> Option<Hung> {
        let made = CarRules::realistic();
        let rules = HitchRules::default();
        let (first, second) = (ahead.rules(&made), behind.rules(&made));
        Hung::between((ahead, &first), (behind, &second), by_tail, &rules)
    }

    #[test]
    fn cars_pull_trailers_and_tow_trucks_lift_cars() {
        let trailer = hung(CarKind::Pickup, CarKind::Trailer, false).unwrap();
        assert!(trailer.ball_m.z > 2.0 && trailer.eye_m.z < -2.0);
        assert!(hung(CarKind::Sports, CarKind::Trailer, false).is_none());
        assert!(hung(CarKind::Trailer, CarKind::Trailer, false).is_none());
        assert!(hung(CarKind::Pickup, CarKind::Saloon, false).is_none());
        let front = hung(CarKind::TowTruck, CarKind::Saloon, false).unwrap();
        let tail = hung(CarKind::TowTruck, CarKind::Saloon, true).unwrap();
        assert!(front.eye_m.z < 0.0 && tail.eye_m.z > 0.0);
        assert!(hung(CarKind::TowTruck, CarKind::BoxTruck, false).is_none());
    }

    #[test]
    fn what_is_drawn_comes_to_rest_on_the_ball() {
        let rules = HitchRules::default();
        let (mut at, mut speed) = (DVec3::new(0.5, 0.0, 1.0), DVec3::ZERO);
        let dt = 1.0 / 60.0;
        for _ in 0..120 {
            // Felt as a quarter of its mass, as at the end of a drawbar.
            let force = draws(&rules, -at, -speed, 600.0, dt);
            speed += force / 150.0 * dt;
            at += speed * dt;
        }
        assert!(at.length() < 0.01 && speed.length() < 0.05, "{at:?}");
        let bad = draws(&rules, DVec3::new(f64::NAN, 0.0, 0.0), DVec3::ZERO, 1.0, dt);
        assert_eq!(bad, DVec3::ZERO);
    }
}
