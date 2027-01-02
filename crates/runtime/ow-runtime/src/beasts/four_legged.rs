//! The bodies of animals on four legs, and where their parts are as they go.

use super::{Motion, Stride, Way, hangs, leaps};
use crate::primitives::push_box;
use crate::tube::{Ring, Tube, push_tube};
use ow_math::{Quat, Transform, Vec3};
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How many corners the trunk and the head have round them, and a leg, a tail or an ear.
const SIDES: usize = 16;
const SIDES_THIN: usize = 7;
/// How many rings the trunk and the tail are drawn with for each of those they are given by.
const RINGS_BETWEEN: usize = 4;
/// How fast the tail of an animal that wags it goes, in times a second, and how far to each
/// side, in radians.
const WAGS_HZ: f32 = 2.6;
const WAGS_RAD: f32 = 0.55;
/// How far the tail of any other swings, in radians.
const SWINGS_TAIL_RAD: f32 = 0.09;
/// How high a gallop, a bound and a hop take the body, as a share of how long its legs are,
/// and how far it tips up and down in each, in radians.
const GALLOP: (f32, f32) = (0.09, 0.07);
const BOUND: (f32, f32) = (0.5, 0.05);
const HOP: (f32, f32) = (0.85, 0.2);

/// How far it goes up and down at a walk and a trot, as a share of the same, and how far its head
/// nods with each step at a walk and at a gallop, in radians.
const BOBS: f32 = 0.018;
const NODS_RAD: (f32, f32) = (0.05, 0.1);

/// How much further its legs are drawn up in a bound or a hop, as a share of the same.
const TUCKS: f32 = 0.5;
/// How far its thighs and its shins turn forward as an animal sits, in radians, how high its
/// hips are then, as a share of half the depth of its thigh, and how much of the way its head
/// is turned back to level.
const SITS_RAD: (f32, f32) = (1.85, -0.45);
const HAUNCH_SHARE: f32 = 1.9;
const HEAD_UPRIGHT: f32 = 0.6;

/// A part that moves by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LimbPart {
    /// The neck with the head on it.
    Head,
    Tail,
    /// A leg from the shoulder or the hip to the knee or the hock, and from there down.
    ForeUpper,
    ForeLower,
    HindUpper,
    HindLower,
}

/// Where on an animal a bit of its skin is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum On {
    Trunk,
    Head,
    Ear,
    Tail,
    Leg,
}

/// A bit of skin to be coloured: what it is on, where on the whole animal, in metres at the
/// size it is made at, which way it faces and the colour of most of the animal.
#[derive(Debug, Clone, Copy)]
pub(super) struct Skin {
    pub(super) on: On,
    pub(super) at: Vec3,
    pub(super) out: Vec3,
    pub(super) color: [f32; 4],
}

/// A leg, in metres.
#[derive(Debug, Clone, Copy)]
pub(super) struct Leg {
    /// How far aside, how high and how far behind the middle it hangs.
    pub(super) joint: Vec3,
    /// How far down and behind from there the knee or the hock is.
    pub(super) bend: (f32, f32),
    /// Half the width and half the depth of it at the top, at the bend and at the foot.
    pub(super) top: (f32, f32),
    pub(super) middle: (f32, f32),
    pub(super) foot: (f32, f32),
}

/// The ears: where the root of one is, aside, up and behind; how long, how wide and how deep
/// it is, and how far aside it leans for each metre up.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ears {
    pub(super) root: Vec3,
    pub(super) long_m: f32,
    pub(super) wide_m: f32,
    pub(super) leans: f32,
    /// How far back each goes for each metre up.
    pub(super) back: f32,
}

/// What an animal on four legs is made of.
#[derive(Debug, Clone, Copy)]
pub(super) struct Build {
    /// The size it is made at: how wide, high and long, in metres.
    pub(super) made_m: Vec3,
    pub(super) way: Way,
    pub(super) trunk: &'static [Ring],
    /// Where the neck turns: how high and how far behind the middle.
    pub(super) neck_at: (f32, f32),
    pub(super) neck: &'static [Ring],
    pub(super) head: &'static [Ring],
    pub(super) ears: Ears,
    /// Where the eyes are, aside, up and behind, and how large each is.
    pub(super) eye: Vec3,
    pub(super) eye_m: f32,
    /// Where the tip of the nose is, up and behind, and how wide it is, with its colour.
    pub(super) nose: (f32, f32, f32),
    pub(super) nose_color: [f32; 4],
    pub(super) tail: &'static [Ring],
    /// How far the tail goes up as the animal runs, in radians, and whether it wags it.
    pub(super) tail_up_rad: f32,
    pub(super) wags: bool,
    pub(super) fore: Leg,
    pub(super) hind: Leg,
    /// How far the head goes down to feed, in radians, the share of its time standing that it
    /// feeds, and how far down it carries its head as it goes, 0 to 1.
    pub(super) feeds_rad: f32,
    pub(super) feeds_share: f32,
    pub(super) carries_low: f32,
    /// How near somebody comes before it looks up at them, in metres.
    pub(super) wary_m: f32,
    /// The share of its time standing that it sits down.
    pub(super) sits_share: f32,
    pub(super) coat: fn(Skin) -> [f32; 4],
}

/// The rings with others between them on a smooth curve through them all, close enough for
/// the marks of a coat to be drawn on.
fn smoothed(rings: &[Ring]) -> Vec<Ring> {
    let at = |index: usize| rings[index.min(rings.len() - 1)];
    let mut all = Vec::with_capacity(rings.len() * RINGS_BETWEEN);
    for index in 0..rings.len().saturating_sub(1) {
        let (before, from) = (at(index.saturating_sub(1)), at(index));
        let (to, after) = (at(index + 1), at(index + 2));
        for step in 0..RINGS_BETWEEN {
            let share = step as f32 / RINGS_BETWEEN as f32;
            let curve = |a: f32, b: f32, c: f32, d: f32| {
                let bends = (2.0 * a - 5.0 * b + 4.0 * c - d) + (3.0 * b - a - 3.0 * c + d) * share;
                b + 0.5 * share * ((c - a) + share * bends)
            };
            all.push((
                curve(before.0, from.0, to.0, after.0),
                curve(before.1, from.1, to.1, after.1),
                curve(before.2, from.2, to.2, after.2),
                curve(before.3, from.3, to.3, after.3),
            ));
        }
    }
    all.extend(rings.last());
    all
}

/// Adds a small round thing of one colour.
fn push_ball(mesh: &mut MeshData, at: Vec3, radius_m: f32, color: [f32; 4]) {
    let thick = radius_m * 0.8;
    let rings = [
        (at.y, at.z - radius_m * 0.75, thick * 0.6, thick * 0.6),
        (at.y, at.z, radius_m, radius_m),
        (at.y, at.z + radius_m * 0.75, thick * 0.6, thick * 0.6),
    ];
    let tube = Tube {
        rings: &rings,
        sides: SIDES_THIN,
        moved: Vec3::X * at.x,
    };
    push_tube(mesh, tube, |_, _| color);
}

impl Build {
    /// How much larger each way an animal of `size` is than it is made.
    fn scale(&self, size: Vec3) -> Vec3 {
        let made = self.made_m;
        Vec3::new(size.x / made.x, size.y / made.y, size.z / made.z)
    }

    /// How long the legs of one of `size` are, in metres.
    pub(super) fn leg_m(&self, size: Vec3) -> f32 {
        self.hind.joint.y * self.scale(size).y
    }

    /// Where the feet of one of `size` are as it stands, from the ground under its middle: the
    /// hind and the fore one of the left side, then those of the right, in metres.
    pub(super) fn homes(&self, size: Vec3) -> [Vec3; 4] {
        let scale = self.scale(size);
        [
            (&self.hind, -1.0),
            (&self.fore, -1.0),
            (&self.hind, 1.0),
            (&self.fore, 1.0),
        ]
        .map(|(leg, side)| {
            let behind = leg.joint.z + leg.bend.1;
            Vec3::new(leg.joint.x * side, 0.0, behind).mul_elements(scale)
        })
    }

    /// How it strides at a speed in metres per second.
    pub(super) fn stride(&self, size: Vec3, speed_m_s: f32) -> Stride {
        Stride::of(self.way, self.leg_m(size), speed_m_s)
    }

    fn painted(&self, on: On, color: [f32; 4]) -> impl Fn(Vec3, Vec3) -> [f32; 4] + use<> {
        let coat = self.coat;
        move |at, out| coat(Skin { on, at, out, color })
    }

    /// Adds the trunk of one of `size` over the ground at `floor`.
    pub(super) fn push_trunk(&self, mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
        let from = mesh.positions.len();
        let rings = smoothed(self.trunk);
        let trunk = Tube {
            rings: &rings,
            sides: SIDES,
            moved: Vec3::ZERO,
        };
        push_tube(mesh, trunk, self.painted(On::Trunk, color));
        let scale = self.scale(size);
        for at in mesh.positions.iter_mut().skip(from) {
            let [x, y, z] = *at;
            *at = [x * scale.x, y * scale.y + floor, z * scale.z];
        }
    }

    /// A part that moves, hanging from its joint at the origin, at the size it is made at.
    pub(super) fn part(&self, part: LimbPart, color: [f32; 4]) -> MeshData {
        let mut mesh = MeshData::default();
        match part {
            LimbPart::Head => self.push_head(&mut mesh, color),
            LimbPart::Tail => {
                let rings = smoothed(self.tail);
                let tube = Tube {
                    rings: &rings,
                    sides: SIDES_THIN + 1,
                    moved: self.tail_root() * -1.0,
                };
                push_tube(&mut mesh, tube, self.painted(On::Tail, color));
            }
            LimbPart::ForeUpper => self.push_upper(&mut mesh, &self.fore, color),
            LimbPart::HindUpper => self.push_upper(&mut mesh, &self.hind, color),
            LimbPart::ForeLower => self.push_lower(&mut mesh, &self.fore, color),
            LimbPart::HindLower => self.push_lower(&mut mesh, &self.hind, color),
        }
        mesh
    }

    fn tail_root(&self) -> Vec3 {
        let root = self.tail.first().copied().unwrap_or_default();
        Vec3::new(0.0, root.0, root.1)
    }

    fn push_head(&self, mesh: &mut MeshData, color: [f32; 4]) {
        let moved = Vec3::new(0.0, -self.neck_at.0, -self.neck_at.1);
        for (rings, sides) in [(self.neck, SIDES), (self.head, SIDES)] {
            let tube = Tube {
                rings,
                sides,
                moved,
            };
            push_tube(mesh, tube, self.painted(On::Head, color));
        }
        let ears = self.ears;
        let (up, behind) = (ears.root.y, ears.root.z);
        let ring = |share: f32, wide: f32| {
            (
                up + ears.long_m * share,
                behind + ears.back * ears.long_m * share,
                ears.wide_m * wide,
                ears.wide_m * wide * 0.4,
            )
        };
        let rings = [
            ring(-0.1, 0.55),
            ring(0.35, 1.0),
            ring(0.7, 0.75),
            ring(1.0, 0.15),
        ];
        for side in [-1.0, 1.0] {
            let from = mesh.positions.len();
            let tube = Tube {
                rings: &rings,
                sides: SIDES_THIN,
                moved,
            };
            push_tube(mesh, tube, self.painted(On::Ear, color));
            for [x, y, _] in mesh.positions.iter_mut().skip(from) {
                let over_root_m = *y - moved.y - up;
                *x += side * (ears.root.x + ears.leans * over_root_m);
            }
            let eye = Vec3::new(self.eye.x * side, self.eye.y, self.eye.z) + moved;
            push_ball(mesh, eye, self.eye_m, [0.008, 0.007, 0.007, 1.0]);
        }
        let (up, behind, wide_m) = self.nose;
        push_box(
            mesh,
            Vec3::new(0.0, up, behind) + moved,
            Vec3::new(wide_m, wide_m * 0.7, wide_m * 0.6),
            self.nose_color,
        );
    }

    fn push_upper(&self, mesh: &mut MeshData, leg: &Leg, color: [f32; 4]) {
        let (down, behind) = leg.bend;
        let mix = |share: f32| {
            (
                leg.top.0 + (leg.middle.0 - leg.top.0) * share,
                leg.top.1 + (leg.middle.1 - leg.top.1) * share,
            )
        };
        let ring = |share: f32, thick: f32| {
            let (wide, deep) = mix(share);
            // It goes back to the hock only below the thigh.
            let out = behind * share * share;
            (-down * share, out, wide * thick, deep * thick)
        };
        let joint = leg.joint;
        let rings = [
            (leg.top.1 * 0.7, 0.0, leg.top.0 * 0.6, leg.top.1 * 0.6),
            ring(0.0, 1.0),
            ring(0.35, 0.98),
            ring(0.7, 0.9),
            ring(1.0, 1.0),
        ];
        let coat = self.painted(On::Leg, color);
        let tube = Tube {
            rings: &rings,
            sides: SIDES_THIN + 1,
            moved: Vec3::ZERO,
        };
        push_tube(mesh, tube, |at, out| coat(at + joint, out));
    }

    fn push_lower(&self, mesh: &mut MeshData, leg: &Leg, color: [f32; 4]) {
        let long_m = leg.joint.y - leg.bend.0;
        let (wide, deep) = leg.middle;
        let (foot_wide, foot_deep) = leg.foot;
        let high = foot_wide * 0.8;
        let shin = [
            (deep * 0.4, 0.0, wide * 0.8, deep * 0.8),
            (0.0, 0.0, wide, deep),
            (-long_m * 0.3, 0.0, wide * 0.8, deep * 0.75),
            (-long_m + high, 0.0, wide * 0.78, deep * 0.72),
        ];
        let sole = -long_m + high;
        let foot = [
            (sole, foot_deep * 0.55, foot_wide * 0.7, high * 0.75),
            (sole, foot_deep * -0.2, foot_wide * 0.95, high),
            (sole - high * 0.1, foot_deep * -0.9, foot_wide, high * 0.9),
            (
                sole - high * 0.35,
                foot_deep * -1.35,
                foot_wide * 0.7,
                high * 0.6,
            ),
        ];
        let coat = self.painted(On::Leg, color);
        let knee = leg.joint - Vec3::Y * leg.bend.0;
        for rings in [&shin, &foot] {
            let tube = Tube {
                rings,
                sides: SIDES_THIN + 1,
                moved: Vec3::ZERO,
            };
            push_tube(mesh, tube, |at, out| coat(at + knee, out));
        }
    }

    /// Where the whole of it is, from the ground under its middle: off the ground in a bound,
    /// with its head up or down.
    pub(super) fn posed(&self, size: Vec3, motion: &Motion) -> Transform {
        let stride = self.stride(size, motion.speed_m_s);
        let (high, tips_rad) = match self.way {
            Way::Gallops => GALLOP,
            Way::Stots => BOUND,
            Way::Hops => HOP,
        };
        let leg_m = self.leg_m(size);
        let moves = (stride.bend_rad / 1.35).min(1.0) * stride.gallops;
        let (leaps, tips) = leaps(self.way, motion.strides);
        // A slow hop is a low one.
        let leaps_m = (leaps * high * leg_m).min(stride.long_m * 0.2) * moves;
        // It rides over the two feet that bear it at a walk and a trot, up and down twice.
        let bobs = (motion.strides * 2.0 * TAU).cos() * (1.0 - stride.gallops);
        let bobs_m = bobs * BOBS * leg_m * (stride.bend_rad / 0.7).min(1.0);
        let up_m = leaps_m + bobs_m - motion.paces.lowers_m(self.way, &stride, leg_m);
        if motion.sat <= 0.0 {
            return motion.paces.rides(up_m, tips * tips_rad * moves);
        }
        let level = Quat::from_rotation_x(-motion.told_rad);
        // It leans back over its hips, which come down to the ground.
        let leans = Quat::from_rotation_x(self.leans_back_rad(motion.sat));
        let hip =
            Vec3::new(0.0, self.hind.joint.y, self.hind.joint.z).mul_elements(self.scale(size));
        let lowers_m = (self.hind.joint.y - self.hip_m(motion.sat)) * self.scale(size).y;
        let at = hip - Vec3::Y * lowers_m - leans.rotate(hip);
        Transform::from_translation(level.rotate(at).as_dvec3()).with_rotation(level * leans)
    }

    /// How high its hips are as it sits, in metres at the size it is made at.
    fn sitting_hip_m(&self) -> f32 {
        self.hind.top.1 * HAUNCH_SHARE
    }

    /// How high they are when it has so much of sitting down done, 0 to 1: its hind legs fold
    /// under it and never go into the ground.
    fn hip_m(&self, sat: f32) -> f32 {
        let leg = &self.hind;
        let (thigh_rad, shin_rad) = (SITS_RAD.0 * sat, SITS_RAD.1 * sat);
        let (down, behind) = leg.bend;
        let hock = Quat::from_rotation_x(thigh_rad).rotate(Vec3::new(0.0, -down, behind));
        let sole_m = hock.y - (leg.joint.y - down) * shin_rad.cos();
        (leg.joint.y + (self.sitting_hip_m() - leg.joint.y) * sat).max(-sole_m)
    }

    /// How far it leans back when it has so much of sitting down done, in radians: until its front legs, straight under
    /// it, just reach the ground.
    fn leans_back_rad(&self, sat: f32) -> f32 {
        let (hind, fore) = (self.hind.joint, self.fore.joint);
        let apart_m = (hind.z - fore.z).max(1e-3);
        let over_m = hind.y + (fore.y - hind.y) * sat - self.hip_m(sat);
        (over_m / apart_m).clamp(-0.95, 0.95).asin()
    }

    /// Where the parts of one of `size` are, from the ground under its middle.
    pub(super) fn limbs(&self, size: Vec3, motion: &Motion) -> [(LimbPart, Transform); 10] {
        let scale = self.scale(size);
        let placed = |at: Vec3, rotation: Quat| Transform {
            translation: at.mul_elements(scale).as_dvec3(),
            rotation,
            scale,
        };
        let stride = self.stride(size, motion.speed_m_s);
        let mut parts = [(LimbPart::Head, Transform::IDENTITY); 10];
        // Its head goes down as a forefoot comes down, and reaches on with a gallop.
        let (walks, gallops) = NODS_RAD;
        let moves = (stride.bend_rad / 0.7).min(1.0);
        let nods = (walks * (1.0 - stride.gallops) * (motion.strides * 2.0 * TAU).cos()
            - gallops * stride.gallops * leaps(self.way, motion.strides).1)
            * moves;
        // What does not lean back with the trunk as it sits is turned forward again.
        let upright_rad = -self.leans_back_rad(motion.sat);
        let head = Quat::from_rotation_x(upright_rad * HEAD_UPRIGHT)
            * Quat::from_rotation_y(motion.turned_rad * (1.0 - motion.lowered * 0.5))
            * Quat::from_rotation_x(nods - motion.lowered * self.feeds_rad);
        let wags = if self.wags && motion.speed_m_s < 3.0 {
            WAGS_RAD * motion.wave(WAGS_HZ)
        } else {
            SWINGS_TAIL_RAD * motion.wave(0.35)
        };
        let lifted = self.tail_up_rad * stride.gallops * (stride.swing_rad / 0.68).min(1.0);
        // What hangs behind goes up by a turn the other way than what is ahead.
        let tail = Quat::from_rotation_x(upright_rad)
            * Quat::from_rotation_y(wags)
            * Quat::from_rotation_x(-lifted);
        let neck = Vec3::new(0.0, self.neck_at.0, self.neck_at.1);
        parts[0] = (LimbPart::Head, placed(neck, head));
        parts[1] = (LimbPart::Tail, placed(self.tail_root(), tail));
        let legs = [
            (&self.hind, -1.0, LimbPart::HindUpper, LimbPart::HindLower),
            (&self.fore, -1.0, LimbPart::ForeUpper, LimbPart::ForeLower),
            (&self.hind, 1.0, LimbPart::HindUpper, LimbPart::HindLower),
            (&self.fore, 1.0, LimbPart::ForeUpper, LimbPart::ForeLower),
        ];
        let rides = self.posed(size, motion);
        let (leg_m, homes) = (self.leg_m(size), self.homes(size));
        // In a bound its legs are drawn up under it.
        let tucks_m = match self.way {
            Way::Gallops => 0.0,
            Way::Stots | Way::Hops => {
                let moves = (stride.bend_rad / 1.35).min(1.0) * stride.gallops;
                (leaps(self.way, motion.strides).0 * TUCKS * leg_m).min(stride.long_m * 0.2) * moves
            }
        };
        let legs = legs.into_iter().enumerate().zip(parts[2..].chunks_mut(2));
        for ((index, (leg, side, upper, lower)), parts) in legs {
            let joint = Vec3::new(leg.joint.x * side, leg.joint.y, leg.joint.z);
            let is_hind = upper == LimbPart::HindUpper;
            let sole = motion.paces.sole(index, &rides, leg_m, &stride, tucks_m);
            let sole = sole.unwrap_or(homes[index]);
            let sole = Vec3::new(sole.x / scale.x, sole.y / scale.y, sole.z / scale.z);
            let lower_m = leg.joint.y - leg.bend.0;
            let (mut upper_turned, mut lower_turned) =
                hangs(sole - joint, leg.bend, lower_m, is_hind);
            if motion.sat > 0.0 {
                // As it sits its thighs lie forward and its shins back under them, and its
                // forelegs are straight.
                let (thigh_rad, shin_rad) = if is_hind { SITS_RAD } else { (0.0, 0.0) };
                let sits = |rad: f32| Quat::from_rotation_x(rad + upright_rad);
                upper_turned = upper_turned.slerp(sits(thigh_rad), motion.sat);
                lower_turned = lower_turned.slerp(sits(shin_rad), motion.sat);
            }
            let (down, behind) = leg.bend;
            let knee = joint + upper_turned.rotate(Vec3::new(0.0, -down, behind));
            if let [first, second] = parts {
                *first = (upper, placed(joint, upper_turned));
                *second = (lower, placed(knee, lower_turned));
            }
        }
        parts
    }
}
