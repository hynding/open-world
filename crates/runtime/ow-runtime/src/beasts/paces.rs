//! Four legs that hold the ground: each foot stays where it is set down until it is lifted, the
//! knees and the hocks bend so that the legs reach, and the body rides over them.

use super::{Stride, Way, set_down};
use crate::gait::{Does, Feet, Footing, Gait, Going, Home, two_bones};
use ow_math::{DVec3, Quat, Transform, Vec3};
use std::f32::consts::{PI, TAU};

/// How much of a stride each foot is on the ground at a walk, a trot and a gallop, and in a
/// bound or a hop, and the longest way the body goes over a foot, as a share of a leg.
const STANDS_FOR: [f32; 3] = [0.62, 0.45, 0.28];
const LEAPS_STAND_FOR: f32 = 0.24;
const GOES_OVER: f32 = 0.92;
/// How high a foot is carried at each, as a share of a leg.
const LIFTS: [f32; 3] = [0.1, 0.2, 0.3];
/// How long a step on the spot takes, in seconds, for a leg as long as that of a horse.
const STEPS_S: f32 = 0.34;
/// How far off a foot is before such a step is taken, as a share of a leg and in radians.
const STRAYS: (f32, f32) = (0.14, 0.5);
/// How far from its place a foot stays at most, as a share of a leg.
const REACH: f32 = 0.85;
/// How much of what the legs fall short of at the ends of a step the body is lower, as a share.
const LOWERS: f32 = 0.55;
/// Slower than this an animal stands, in metres per second, and for how long it has to.
const STANDS_M_S: f32 = 0.1;
const STANDS_AFTER_S: f32 = 0.05;
/// How quickly what the feet know of the speed and of turning follows, and how quickly the body
/// follows the ground under the feet, per second.
const FOLLOWS_PER_S: f32 = 10.0;
const LEVELS_PER_S: f32 = 9.0;
/// The steepest an animal leans along a slope, in radians, and the most its body is raised or
/// lowered with the ground, as a share of a leg.
const LEANS_MOST_RAD: f32 = 0.6;
const RAISED_MOST: f32 = 0.35;
/// One that is further on at the next frame has been put there, in metres.
const PUT_THERE_M: f32 = 2.5;
/// How much shorter strides are on the spot, as a share.
const TURNS_SHORTER: f32 = 0.5;
/// How much of a leg is stretched at most.
const STRETCHED: f32 = 0.998;

/// The four feet of an animal: the hind and the fore one of the left side, then those of the
/// right.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Paces {
    pub(crate) feet: Feet<4>,
    velocity_m_s: Vec3,
    turns_rad_s: f32,
    stood_s: f32,
    /// Where the feet are by now, seen level from the ground under the animal, and how that is
    /// turned against how the animal is.
    footing: Option<[Footing; 4]>,
    level: Quat,
    /// How far up the slope the animal leans, in radians, and how much higher the ground under
    /// its feet is than it is, in metres.
    leans_rad: f32,
    raised_m: f32,
}

/// An animal that goes on.
pub(crate) struct Goes<'a> {
    pub(crate) way: Way,
    /// How long its legs are, and where each foot is when it stands, in metres.
    pub(crate) leg_m: f32,
    pub(crate) homes: [Vec3; 4],
    pub(crate) from: &'a Transform,
    pub(crate) to: &'a Transform,
    pub(crate) dt: f32,
    /// How it strides, and how many strides it has gone, 0 to 1.
    pub(crate) stride: &'a Stride,
    pub(crate) strides: f32,
}

/// The same turn about the vertical with its feet level.
fn level_of(rotation: Quat, up: Vec3) -> Quat {
    let ahead = rotation.rotate(-Vec3::Z);
    let level = (ahead - up * ahead.dot(up)).normalize_or(-Vec3::Z);
    Quat::look_to(level, up)
}

/// How far an animal steps on the spot for how far it turns, in metres for each radian: as far
/// as its feet are from its middle.
fn turning_m(homes: &[Vec3; 4]) -> f32 {
    homes.iter().map(|home| home.x.hypot(home.z)).sum::<f32>() * 0.25
}

impl Paces {
    /// How far its legs take it for what it turns on the spot between two frames, in metres.
    pub(crate) fn turned_m(homes: &[Vec3; 4], from: &Transform, to: &Transform) -> f32 {
        let (was, is) = (from.rotation.rotate(-Vec3::Z), to.rotation.rotate(-Vec3::Z));
        was.cross(is).length().clamp(0.0, 1.0).asin() * turning_m(homes)
    }

    /// How long its strides are, as a share of what they are straight on: it takes short ones to
    /// turn on the spot.
    pub(crate) fn shortens(&self, homes: &[Vec3; 4]) -> f32 {
        let round_m_s = self.turns_rad_s.abs() * turning_m(homes);
        let all_m_s = (round_m_s + self.velocity_m_s.length()).max(STANDS_M_S);
        1.0 - TURNS_SHORTER * round_m_s / all_m_s
    }

    /// Steps on.
    pub(crate) fn go(&mut self, goes: &Goes<'_>) {
        let Goes { leg_m, dt, .. } = *goes;
        let up = goes.to.translation.normalize_or(DVec3::Y).as_vec3();
        let went = (goes.to.translation - goes.from.translation).as_vec3();
        if went.length() > PUT_THERE_M || dt <= 0.0 {
            *self = Self::default();
            return;
        }
        let rotation = level_of(goes.to.rotation, up);
        let level_m = went - up * went.dot(up);
        let (was, is) = (level_of(goes.from.rotation, up), rotation);
        let (was, is) = (was.rotate(-Vec3::Z), is.rotate(-Vec3::Z));
        let turned = was.cross(is).dot(up).atan2(was.dot(is));
        let share = (FOLLOWS_PER_S * dt).min(1.0);
        self.velocity_m_s += (level_m * (1.0 / dt) - self.velocity_m_s) * share;
        self.turns_rad_s += (turned / dt - self.turns_rad_s) * share;
        let round_m = turning_m(&goes.homes);
        let pace_m_s = (level_m.length() + turned.abs() * round_m) / dt;
        if pace_m_s < STANDS_M_S {
            self.stood_s += dt;
        } else {
            self.stood_s = 0.0;
        }
        let stands = self.stood_s >= STANDS_AFTER_S;
        let long_m = goes.stride.long_m.max(0.05);
        let stands_for = if goes.way == Way::Gallops {
            goes.stride.at(STANDS_FOR)
        } else {
            STANDS_FOR[0] + (LEAPS_STAND_FOR - STANDS_FOR[0]) * goes.stride.gallops
        };
        let gait = Gait {
            stands_for: stands_for.min(GOES_OVER * leg_m / long_m),
            long_m,
            ahead: 0.5,
            steps_s: STEPS_S * (leg_m / super::stride::HORSE_LEG_M).sqrt(),
            strays: (STRAYS.0 * leg_m, STRAYS.1),
            reach_m: REACH * leg_m,
        };
        let going = Going {
            at: goes.to.translation,
            rotation,
            velocity_m_s: if stands {
                Vec3::ZERO
            } else {
                self.velocity_m_s
            },
            turns_rad_s: self.turns_rad_s,
            pace_m_s: self.velocity_m_s.length() + self.turns_rad_s.abs() * round_m,
            carried_m: DVec3::ZERO,
            dt,
        };
        let homes = goes.homes.map(|at| Home {
            at: Vec3::new(at.x, 0.0, at.z),
            turned_rad: 0.0,
        });
        let phase = set_down(goes.way)
            .map(|set_down| (goes.strides - goes.stride.at(set_down)).rem_euclid(1.0));
        let footing = self
            .feet
            .go(&going, &gait, &homes, (!stands).then_some(phase));
        let [left_hind, left_fore, right_hind, right_fore] = footing.map(|foot| foot.at);
        let (hind, fore) = (left_hind + right_hind, left_fore + right_fore);
        let (rises_m, long_m) = ((fore.y - hind.y) * 0.5, (hind.z - fore.z) * 0.5);
        let leans = rises_m.atan2(long_m.max(leg_m * 0.3));
        let raised_m = (fore.y + hind.y) * 0.25;
        let most_m = RAISED_MOST * leg_m;
        let share = (LEVELS_PER_S * dt).min(1.0);
        let leans = leans.clamp(-LEANS_MOST_RAD, LEANS_MOST_RAD);
        self.leans_rad += (leans - self.leans_rad) * share;
        self.raised_m += (raised_m.clamp(-most_m, most_m) - self.raised_m) * share;
        self.level = goes.to.rotation.normalize().inverse() * rotation;
        self.footing = Some(footing);
    }

    /// Where its body is, from where the animal is said to be: over its feet, `up_m` metres
    /// higher, and with its nose `tips_rad` up.
    pub(crate) fn rides(&self, up_m: f32, tips_rad: f32) -> Transform {
        let up_m = up_m + self.raised_m;
        Transform::from_translation(self.level.rotate(Vec3::Y * up_m).as_dvec3())
            .with_rotation(self.level * Quat::from_rotation_x(self.leans_rad + tips_rad))
    }

    /// How much lower an animal goes at a stride so that its legs reach the ground, in metres.
    pub(crate) fn lowers_m(&self, way: Way, stride: &Stride, leg_m: f32) -> f32 {
        if self.stood_s >= STANDS_AFTER_S || self.footing.is_none() {
            return 0.0;
        }
        let stands_for = if way == Way::Gallops {
            stride.at(STANDS_FOR)
        } else {
            LEAPS_STAND_FOR
        };
        // A slow one takes the same strides, but is soon on its way.
        let half_m = (stands_for * stride.long_m).min(GOES_OVER * leg_m) * 0.5;
        let speed = (self.velocity_m_s.length() / 0.4).min(1.0);
        (leg_m - (leg_m * leg_m - half_m * half_m).max(0.0).sqrt()) * LOWERS * speed
    }

    /// Where the sole of a foot is on a body that is at `rides`, in metres from what is said to
    /// be the ground under it, if it has gone anywhere yet. Those in the air are `tucks_m` higher.
    pub(crate) fn sole(
        &self,
        foot: usize,
        rides: &Transform,
        leg_m: f32,
        stride: &Stride,
        tucks_m: f32,
    ) -> Option<Vec3> {
        let footing = self.footing.as_ref()?.get(foot)?;
        let lifts_m = match footing.does {
            Does::Rests | Does::Stands(_) => 0.0,
            Does::Steps(share) => LIFTS[0] * (share * PI).sin(),
            Does::Swings(share) => {
                stride.at(LIFTS) * (share.powf(0.85) * PI).sin().max(0.0) + tucks_m / leg_m
            }
        };
        let at = self.level.rotate(footing.at + Vec3::Y * (lifts_m * leg_m));
        Some(
            rides
                .rotation
                .inverse()
                .rotate(at - rides.translation.as_vec3()),
        )
    }
}

/// How the two parts of a leg hang that goes from its joint to its sole, which is at `sole` from
/// there. `bend` is how far down and how far behind the joint the knee is on a leg that stands,
/// and `lower_m` how long the part below is that then hangs straight down. A knee points
/// ahead, and a hock back.
pub(crate) fn hangs(sole: Vec3, bend: (f32, f32), lower_m: f32, is_hind: bool) -> (Quat, Quat) {
    let (down_m, behind_m) = bend;
    let upper_m = down_m.hypot(behind_m);
    let aside = Quat::from_rotation_z(sole.x.atan2((-sole.y).max(0.05)).clamp(-0.6, 0.6));
    let along = aside.inverse().rotate(sole);
    let (ahead_m, down) = (-along.z, -along.y);
    let most_m = (upper_m + lower_m) * STRETCHED;
    let short = (most_m / ahead_m.hypot(down).max(1e-3)).min(1.0);
    let folds = if is_hind { -1.0 } else { 1.0 };
    let (swung, bent) = two_bones((ahead_m * short, down * short), (upper_m, lower_m), folds);
    let rests = (-behind_m).atan2(down_m);
    (
        aside * Quat::from_rotation_x(swung - rests),
        aside * Quat::from_rotation_x(swung - folds * bent),
    )
}

/// How far a gallop, a bound or a hop has the whole animal off the ground, 0 to 1, and how far its
/// nose is up, -1 to 1, so far through a stride.
pub(crate) fn leaps(way: Way, strides: f32) -> (f32, f32) {
    let turn = strides * TAU;
    match way {
        // Off the ground after its forefeet, with its nose up as they reach out.
        Way::Gallops => (
            0.5 + 0.5 * (turn - 0.94 * TAU).cos(),
            (turn - 0.38 * TAU).cos(),
        ),
        Way::Stots => (arc(strides, LEAPS_STAND_FOR, 1.0), -turn.cos()),
        Way::Hops => (arc(strides, 0.3, 0.68), (turn - 0.42 * TAU).cos()),
    }
}

/// A rise and a fall from one share of a stride to another.
fn arc(at: f32, from: f32, to: f32) -> f32 {
    (((at - from) / (to - from)).clamp(0.0, 1.0) * PI).sin()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::beasts::Motion;
    use ow_session::{NetId, StandIn};

    /// How high the feet are, and how far they slid on the ground for each metre the animal
    /// went, of one that goes on at a speed for a few seconds: the lowest and the highest place
    /// and the most of any foot. `soles` gives where the soles are on a body that is at where
    /// it says itself.
    pub(crate) fn steps_along(
        (kind, size): (StandIn, Vec3),
        speed_m_s: f32,
        soles: impl Fn(&Motion) -> ([Vec3; 4], Transform),
    ) -> (f32, f32, f32) {
        let place =
            |metres: f32| Transform::from_translation(DVec3::new(0.0, 6.4e6, -f64::from(metres)));
        let mut motion = Motion::new(NetId(4));
        let (dt, mut went_m) = (1.0 / 60.0, 0.0);
        let (mut low_m, mut high_m, mut slid_m) = (f32::MAX, f32::MIN, [0.0_f32; 4]);
        let mut was: Option<[Vec3; 4]> = None;
        for frame in 0..360 {
            let (from, to) = (place(went_m), place(went_m + speed_m_s * dt));
            went_m += speed_m_s * dt;
            motion.go((kind, size, [1.0; 4]), (&from, &to), f64::from(dt), None);
            if frame < 180 {
                continue;
            }
            let (on_body, body) = soles(&motion);
            let now = on_body.map(|sole| {
                let at = body.translation.as_vec3() + body.rotation.rotate(sole);
                at - Vec3::Z * went_m
            });
            for (foot, slid_m) in slid_m.iter_mut().enumerate() {
                low_m = low_m.min(now[foot].y);
                high_m = high_m.max(now[foot].y);
                let was = was.map_or(now[foot], |was| was[foot]);
                if now[foot].y < 0.004 * size.y && was.y < 0.004 * size.y {
                    *slid_m += (now[foot].z - was.z).abs();
                }
            }
            was = Some(now);
        }
        let most = slid_m.into_iter().fold(0.0, f32::max);
        (low_m, high_m, most / (speed_m_s * dt * 180.0))
    }

    #[test]
    fn a_leg_reaches_where_its_sole_is_to_be() {
        let (bend, lower_m) = ((0.62, 0.12), 0.54);
        for (sole, is_hind) in [
            (Vec3::new(0.0, -1.16, 0.12), true),
            (Vec3::new(0.04, -1.0, -0.3), true),
            (Vec3::new(-0.05, -0.8, 0.4), false),
        ] {
            let (upper, lower) = hangs(sole, bend, lower_m, is_hind);
            let knee = upper.rotate(Vec3::new(0.0, -bend.0, bend.1));
            let at = knee + lower.rotate(Vec3::Y * -lower_m);
            assert!((at - sole).length() < 0.01, "{at:?} for {sole:?}");
        }
    }

    #[test]
    fn one_that_turns_on_the_spot_lifts_its_feet() {
        let size = Vec3::new(0.32, 0.62, 0.95);
        let mut motion = Motion::new(NetId(4));
        let place = |turned: f32| {
            Transform::from_translation(DVec3::new(0.0, 6.4e6, 0.0))
                .with_rotation(Quat::from_rotation_y(turned))
        };
        let mut lifted = [false; 4];
        for frame in 0..60 {
            let at = |frame: i32| place(frame as f32 / 60.0 * 2.5);
            let dog = (StandIn::Dog, size, [1.0; 4]);
            motion.go(dog, (&at(frame), &at(frame + 1)), 1.0 / 60.0, None);
            for (foot, lifted) in motion.paces.footing.iter().flatten().zip(&mut lifted) {
                *lifted |= matches!(foot.does, Does::Swings(_) | Does::Steps(_));
            }
        }
        assert_eq!(lifted, [true; 4]);
    }
}
