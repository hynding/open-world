//! What holds a trailer to the car that pulls it, a car to the truck that lifts it, and a
//! car to the bed of the truck that carries it.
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
/// How high over the road the bed of a car carrier is, in metres.
pub const CARRIER_BED_UP_M: f32 = 0.9;
/// How far from the front of a car carrier its bed begins, as a share of its length.
pub const CARRIER_BED_FROM: f32 = 0.33;
/// How far behind the bed a car begins to climb onto it, in metres.
const RAMP_M: f32 = 3.2;
/// How far behind the bed the end of a car stands that is about to be winched up, in metres.
const WAITS_BEHIND_M: f32 = 0.9;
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
        /// How fast a car carrier winches a car onto its bed and lets it roll off, in metres
        /// per second.
        winches_m_s: 0.9,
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
        !matches!(
            self,
            Self::BoxTruck | Self::TowTruck | Self::CarCarrier | Self::Trailer
        )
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
        if let Some(aboard) = Aboard::between(ahead, behind, by_tail) {
            return Some(aboard.middle_of_end());
        }
        let lifts = ahead.0 == CarKind::TowTruck && behind.0.can_be_lifted();
        lifts.then(|| Self {
            ball_m: Vec3::new(0.0, rules.lifts_to_m as f32 - balance_m, half_m + FORK_M),
            eye_m: Vec3::new(0.0, BUMPER_UP_M - its_balance_m, end * its_half_m),
        })
    }
}

/// How a car stands on the bed of a car carrier, held at each of its wheels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aboard {
    /// Where the four wheels of the car touch what it stands on, from its balance point in its
    /// own axes, in metres. The first two are at the end that goes up first.
    pub wheels_m: [Vec3; 4],
    /// Where on the bed each of them stands in the end, from the balance point of the carrier
    /// in its axes, in metres.
    pub stands_m: [Vec3; 4],
    /// How much cable is out when the car stands on the road behind the bed, in metres.
    pub cable_m: f32,
    /// How far behind the balance point of the carrier its bed ends, and how high the bed and
    /// the road are there, in metres.
    ends_m: f32,
    bed_m: f32,
    road_m: f32,
}

impl Aboard {
    /// How `behind` stands on the bed of `ahead`, its tail first where `by_tail` says so, or
    /// nothing where `ahead` has no bed for it.
    pub fn between(
        ahead: (CarKind, &CarRules),
        behind: (CarKind, &CarRules),
        by_tail: bool,
    ) -> Option<Self> {
        if ahead.0 != CarKind::CarCarrier || !behind.0.can_be_lifted() {
            return None;
        }
        let (truck, car) = (ahead.1, behind.1);
        let half_m = truck.length_m as f32 * 0.5;
        let road_m = -truck.balance_height_m as f32;
        let bed_m = CARRIER_BED_UP_M + road_m;
        // The car stands in the middle of the bed.
        let middle_m = half_m * CARRIER_BED_FROM;
        let turns = if by_tail { -1.0 } else { 1.0 };
        let (out_m, along_m) = (car.track_m as f32 * 0.5, car.wheelbase_m as f32 * 0.5);
        let ends = [(1.0, -1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let on_bed = ends.map(|(right, back)| (out_m * right, along_m * back));
        Some(Self {
            wheels_m: on_bed
                .map(|(x, z)| Vec3::new(x * turns, -car.balance_height_m as f32, z * turns)),
            stands_m: on_bed.map(|(x, z)| Vec3::new(x, bed_m, middle_m + z)),
            cable_m: half_m + WAITS_BEHIND_M - (middle_m - car.length_m as f32 * 0.5),
            ends_m: half_m,
            bed_m,
            road_m,
        })
    }

    /// Where a wheel that stands at `stands_m` in the end is while so much cable is out, in
    /// metres: behind the bed it goes down to the road.
    pub fn held_m(&self, stands_m: Vec3, cable_m: f32) -> Vec3 {
        let z = stands_m.z + cable_m;
        let down = self.down(z);
        let y = self.bed_m + (self.road_m - self.bed_m) * down;
        Vec3::new(stands_m.x, y, z)
    }

    /// How far down the ramp a place behind the balance point is, from 0 on the bed to 1 on
    /// the road.
    fn down(&self, back_m: f32) -> f32 {
        ((back_m - self.ends_m) / RAMP_M).clamp(0.0, 1.0)
    }

    /// Where the carrier bears a wheel that is held at `held_m`, in metres, and the share of
    /// its weight that it bears. The road bears the rest.
    pub fn bears(&self, held_m: Vec3) -> (Vec3, f32) {
        let share = 1.0 - self.down(held_m.z);
        let at_m = Vec3::new(held_m.x, self.bed_m, held_m.z.min(self.ends_m));
        (at_m, share)
    }

    /// The middle of the end that goes up first, on the bed and on the car.
    fn middle_of_end(&self) -> Hung {
        let middle = |[first, second, ..]: [Vec3; 4]| (first + second) * 0.5;
        Hung {
            ball_m: middle(self.stands_m),
            eye_m: middle(self.wheels_m),
        }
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
    fn a_car_goes_up_onto_the_bed_of_a_carrier_and_fits_there() {
        let made = CarRules::realistic();
        let truck = CarKind::CarCarrier.rules(&made);
        let half_m = truck.length_m as f32 * 0.5;
        let from_m = half_m * (CARRIER_BED_FROM * 2.0 - 1.0);
        for kind in CarKind::ALL
            .iter()
            .copied()
            .filter(|kind| kind.can_be_lifted())
        {
            let car = kind.rules(&made);
            for by_tail in [false, true] {
                let ahead = (CarKind::CarCarrier, &truck);
                let aboard = Aboard::between(ahead, (kind, &car), by_tail).unwrap();
                for (wheel, stands) in aboard.wheels_m.into_iter().zip(aboard.stands_m) {
                    assert!(
                        stands.z > from_m && stands.z < half_m,
                        "{kind:?} {stands:?}"
                    );
                    assert_eq!(aboard.held_m(stands, 0.0), stands);
                    let out = aboard.held_m(stands, aboard.cable_m + 2.5);
                    assert!((out.y + truck.balance_height_m as f32).abs() < 1e-5);
                    assert_eq!(aboard.bears(out).1, 0.0);
                    assert_eq!(aboard.bears(stands), (stands, 1.0));
                    let turns = if by_tail { -1.0 } else { 1.0 };
                    assert!((wheel.x * turns - stands.x).abs() < 1e-5);
                }
            }
        }
        let ahead = (CarKind::TowTruck, &truck);
        assert!(Aboard::between(ahead, (CarKind::Saloon, &made), false).is_none());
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
