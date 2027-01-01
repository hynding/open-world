//! Where the parts of a machine are, from how its joints stand.

use super::{JOINTS, MachineKind};
use ow_math::{DVec3, Quat, Vec3};

/// The most parts that one machine is drawn from.
pub const MOST_LINKS: usize = 5;

/// Where the arm of a small digger is held, how long its two halves are and how they stand in
/// the model: how high and how far ahead, in metres, and how steep, in radians from level.
pub(super) const BOOM_FOOT: (f64, f64) = (0.7, 0.2);
pub(super) const BOOM_ASIDE_M: f64 = 0.42;
const BOOM: (f64, f64) = (1.25, 0.85);
const STICK: (f64, f64) = (-0.95, 0.8);
/// How far under the end of its arm the teeth of the bucket are, in metres.
const TEETH_UNDER_M: f64 = 0.45;
/// How far the bucket is turned from open to curled up, in radians.
const CURL_RAD: f64 = 1.7;

/// Where the arm of a crane on a quay is held, in metres over the quay, and where its end is
/// from there in the model: how high and how far ahead, in metres.
const JIB_FOOT_M: f64 = 2.5;
const JIB: (f64, f64) = (1.55, 2.66);
/// The lowest its arm goes before its end slides out instead, in radians from level.
const JIB_LOWEST_RAD: f64 = 0.3;

/// Where a part is in the machine's own axes, and how it is turned. The part's own origin is
/// where it is held.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Link {
    /// Where its origin is, in metres.
    pub at_m: Vec3,
    /// How it is turned.
    pub turn: Quat,
    /// How much longer it is upwards than it was made: a line is made one metre long.
    pub long: f32,
}

impl Link {
    const STILL: Self = Self {
        at_m: Vec3::ZERO,
        turn: Quat::IDENTITY,
        long: 1.0,
    };

    fn at(x: f64, y: f64, z: f64) -> Self {
        Self {
            at_m: Vec3::new(x as f32, y as f32, z as f32),
            ..Self::STILL
        }
    }

    fn turned(self, turn: Quat) -> Self {
        Self { turn, ..self }
    }

    /// This part where the one that carries it is turned by `slew` about the upright through
    /// the middle.
    fn carried(self, slew: Quat) -> Self {
        Self {
            at_m: slew * self.at_m,
            turn: slew * self.turn,
            ..self
        }
    }

    /// A line of a length in metres, from its upper end down.
    fn line(self, long_m: f64) -> Self {
        Self {
            long: long_m.max(0.01) as f32,
            ..self
        }
    }
}

/// How the two halves of a digger's arm stand for the end of it to be `reach_m` ahead and
/// `height_m` up, each as an angle from level upwards, in radians. What is out of reach is
/// reached for.
fn arm(reach_m: f64, height_m: f64) -> (f64, f64) {
    let (long, short) = (BOOM.0.hypot(BOOM.1), STICK.0.hypot(STICK.1));
    let (up, out) = (height_m - BOOM_FOOT.0, reach_m - BOOM_FOOT.1);
    let far = up
        .hypot(out)
        .clamp((long - short).abs() + 0.02, long + short - 0.02);
    let to = up.atan2(out);
    let inner = (long * long + far * far - short * short) / (2.0 * long * far);
    let boom = to + inner.clamp(-1.0, 1.0).acos();
    let elbow = (long * boom.sin(), long * boom.cos());
    let end = (far * to.sin(), far * to.cos());
    (boom, (end.0 - elbow.0).atan2(end.1 - elbow.1))
}

/// Where the end of a digger's arm truly is for where it is asked to be: how far ahead and how
/// high, in metres.
fn wrist(reach_m: f64, height_m: f64) -> (f64, f64) {
    let (boom, stick) = arm(reach_m, height_m);
    let (long, short) = (BOOM.0.hypot(BOOM.1), STICK.0.hypot(STICK.1));
    (
        BOOM_FOOT.1 + long * boom.cos() + short * stick.cos(),
        BOOM_FOOT.0 + long * boom.sin() + short * stick.sin(),
    )
}

/// How steep the arm of a crane on a quay is for its end to be `reach_m` ahead, in radians, and
/// how far that end is slid out, in metres.
fn jib(reach_m: f64) -> (f64, f64) {
    let long = JIB.0.hypot(JIB.1);
    let steep = (reach_m / long).clamp(0.0, 1.0).acos().max(JIB_LOWEST_RAD);
    (steep, (reach_m / steep.cos() - long).max(0.0))
}

/// Turned to the right by an angle, as a compass turns, in radians.
fn slewed(right_rad: f64) -> Quat {
    Quat::from_rotation_y(-right_rad as f32)
}

/// Raised ahead by an angle in radians.
fn raised(up_rad: f64) -> Quat {
    Quat::from_rotation_x(up_rad as f32)
}

/// Where each part of a machine is, for how its joints stand; see
/// [`Machine::joints`](super::Machine::joints). `None` for a part that is not drawn.
///
/// - A forklift: itself, the upper half of its mast, and its forks.
/// - A pallet truck: itself and its forks.
/// - A digger: its tracks, its cab, the two halves of its arm and its bucket.
/// - A crane on a quay: its column, its arm, the end that slides out, its line and its hook.
/// - A tower crane: its arm, its trolley, its line and its hook.
pub fn links(kind: MachineKind, joints: &[f64; JOINTS]) -> [Option<Link>; MOST_LINKS] {
    let still = Some(Link::STILL);
    let hangs = joints[2] > 0.0;
    match kind {
        MachineKind::Forklift => [
            still,
            Some(Link::at(0.0, (joints[0] - 1.4).max(0.0), 0.0)),
            Some(Link::at(0.0, joints[0], 0.0)),
            None,
            None,
        ],
        MachineKind::PalletTruck => [
            still,
            Some(Link::at(0.0, joints[0], 0.0)),
            None,
            None,
            None,
        ],
        MachineKind::Digger => {
            let slew = slewed(joints[0]);
            let (boom, stick) = arm(joints[1], joints[2]);
            let long = BOOM.0.hypot(BOOM.1);
            let (up, out) = (
                BOOM_FOOT.0 + long * boom.sin(),
                BOOM_FOOT.1 + long * boom.cos(),
            );
            let (wrist_out, wrist_up) = wrist(joints[1], joints[2]);
            [
                still,
                Some(Link::STILL.turned(slew)),
                Some(
                    Link::at(BOOM_ASIDE_M, BOOM_FOOT.0, -BOOM_FOOT.1)
                        .turned(raised(boom - BOOM.0.atan2(BOOM.1)))
                        .carried(slew),
                ),
                Some(
                    Link::at(BOOM_ASIDE_M, up, -out)
                        .turned(raised(stick - STICK.0.atan2(STICK.1)))
                        .carried(slew),
                ),
                Some(
                    Link::at(BOOM_ASIDE_M, wrist_up, -wrist_out)
                        .turned(raised(-CURL_RAD * (joints[3] - 0.35)))
                        .carried(slew),
                ),
            ]
        }
        MachineKind::QuayCrane => {
            let slew = slewed(joints[0]);
            let (steep, out_m) = jib(joints[1]);
            let tilt = raised(steep - JIB.0.atan2(JIB.1));
            let tip = hangs_from(kind, joints).unwrap_or(DVec3::ZERO).as_vec3();
            let slid = slew
                * Vec3::new(
                    0.0,
                    (out_m * steep.sin()) as f32,
                    -(out_m * steep.cos()) as f32,
                );
            let foot = Link::at(0.0, JIB_FOOT_M, 0.0).turned(tilt).carried(slew);
            let line = Link {
                at_m: tip,
                turn: slew,
                long: 1.0,
            };
            [
                still,
                Some(foot),
                Some(Link {
                    at_m: foot.at_m + slid,
                    ..foot
                }),
                hangs.then(|| line.line(joints[2])),
                hangs.then(|| Link {
                    at_m: tip - Vec3::Y * joints[2] as f32,
                    ..line
                }),
            ]
        }
        MachineKind::TowerCrane => {
            let slew = slewed(joints[0]);
            let tip = hangs_from(kind, joints).unwrap_or(DVec3::ZERO).as_vec3();
            let line = Link {
                at_m: tip,
                turn: slew,
                long: 1.0,
            };
            [
                Some(Link::at(0.0, joints[3], 0.0).turned(slew)),
                Some(line),
                hangs.then(|| line.line(joints[2])),
                hangs.then(|| Link {
                    at_m: tip - Vec3::Y * joints[2] as f32,
                    ..line
                }),
                None,
            ]
        }
    }
}

/// Where the line of a machine hangs from, in its own axes, in metres: the end of the arm of a
/// crane, or the bucket of a digger. Nothing for one with forks.
pub fn hangs_from(kind: MachineKind, joints: &[f64; JOINTS]) -> Option<DVec3> {
    let out = |aside: f64, up: f64, ahead: f64| {
        let (sin, cos) = joints[0].sin_cos();
        DVec3::new(aside * cos + ahead * sin, up, aside * sin - ahead * cos)
    };
    match kind {
        MachineKind::Forklift | MachineKind::PalletTruck => None,
        MachineKind::Digger => {
            let (ahead, up) = wrist(joints[1], joints[2]);
            Some(out(BOOM_ASIDE_M, up - TEETH_UNDER_M, ahead))
        }
        MachineKind::QuayCrane => {
            let (steep, slid_m) = jib(joints[1]);
            let long = JIB.0.hypot(JIB.1) + slid_m;
            Some(out(
                0.0,
                JIB_FOOT_M + long * steep.sin(),
                long * steep.cos(),
            ))
        }
        MachineKind::TowerCrane => Some(out(0.0, joints[3], joints[1])),
    }
}

/// Where what lies on the forks of a machine is held, in its own axes, in metres: the middle of
/// the upper side of the forks. Nothing for one without.
pub fn holds_at(kind: MachineKind, joints: &[f64; JOINTS]) -> Option<DVec3> {
    match kind {
        MachineKind::Forklift => Some(DVec3::new(0.0, 0.12 + joints[0], -1.55)),
        MachineKind::PalletTruck => Some(DVec3::new(0.0, 0.085 + joints[0], -1.1)),
        _ => None,
    }
}
