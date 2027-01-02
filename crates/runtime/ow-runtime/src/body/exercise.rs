//! How people hold themselves who exercise or do yoga.

use super::pose::{Pose, Side};
use ow_session::StandIn;
use std::f32::consts::PI;

/// How high the hips are of somebody who sits on a mat with their legs crossed, in metres.
const SITS_ON_MAT_M: f32 = 0.13;
/// How high they are of somebody who stands on hands and feet with the hips up, and of somebody
/// who holds themselves off the ground with straight arms and with bent ones, in metres.
const PEAK_UP_M: f32 = 0.83;
const PLANK_UP_M: (f32, f32) = (0.42, 0.2);

/// How many times a second somebody goes through a movement, for those that go on and on.
pub(super) fn turns_per_s(kind: StandIn) -> Option<f32> {
    match kind {
        StandIn::StarJumping => Some(0.85),
        StandIn::Squatting => Some(0.4),
        StandIn::PushingUp => Some(0.45),
        StandIn::SideBending => Some(0.14),
        _ => None,
    }
}

impl Pose {
    /// Somebody who does what a kind of figure says and is `turns_rad` through it, where it is a
    /// movement. `None` for what is no exercise.
    pub(crate) fn exercising(kind: StandIn, turns_rad: f32) -> Option<Self> {
        let down = 0.5 - 0.5 * turns_rad.cos();
        Some(match kind {
            StandIn::YogaReaching => Self::stands_with([overhead(2.95, 0.1); 2]),
            StandIn::YogaTree => {
                let mut pose = Self::stands_with([overhead(2.85, 0.35); 2]);
                let [_, right] = &mut pose.sides;
                (right.hip_rad, right.spread_rad) = (0.95, 0.95);
                (right.knee_rad, right.foot_rad) = (2.2, -0.7);
                pose
            }
            StandIn::YogaWarrior => {
                let mut pose = Self::stands_with(
                    [Side {
                        out_rad: 1.52,
                        elbow_rad: 0.04,
                        ..Side::default()
                    }; 2],
                );
                let [left, right] = &mut pose.sides;
                (left.hip_rad, left.knee_rad) = (1.05, 1.1);
                (right.hip_rad, right.knee_rad, right.foot_rad) = (-0.72, 0.05, 0.0);
                right.spread_rad = 0.1;
                pose
            }
            StandIn::YogaDownDog => Self {
                sides: [Side {
                    hip_rad: -0.42,
                    knee_rad: 0.06,
                    spread_rad: 0.06,
                    foot_rad: 0.3,
                    shoulder_rad: 2.95,
                    out_rad: 0.08,
                    elbow_rad: 0.04,
                    in_rad: 0.0,
                    ..Side::default()
                }; 2],
                leans_rad: 2.3,
                hips_up_m: Some(PEAK_UP_M),
                ..Self::default()
            },
            StandIn::YogaSeated => Self {
                sides: [Side {
                    hip_rad: 1.42,
                    knee_rad: 2.25,
                    spread_rad: 0.85,
                    foot_rad: -0.5,
                    shoulder_rad: 0.45,
                    out_rad: 0.34,
                    elbow_rad: 0.45,
                    in_rad: 0.0,
                    ..Side::default()
                }; 2],
                leans_rad: 0.02,
                hips_up_m: Some(SITS_ON_MAT_M),
                ..Self::default()
            },
            StandIn::StarJumping => {
                let arm = Side {
                    hip_rad: 0.05,
                    knee_rad: 0.1,
                    spread_rad: 0.38 * down,
                    out_rad: 0.15 + 2.6 * down,
                    elbow_rad: 0.15,
                    ..Side::default()
                };
                Self::stands_with([arm; 2])
            }
            StandIn::Squatting => {
                let side = Side {
                    hip_rad: 0.05 + 1.5 * down,
                    knee_rad: 0.1 + 1.75 * down,
                    spread_rad: 0.15,
                    shoulder_rad: 0.2 + 1.2 * down,
                    out_rad: 0.08,
                    elbow_rad: 0.15,
                    ..Side::default()
                };
                let mut pose = Self::stands_with([side; 2]);
                pose.leans_rad = 0.55 * down;
                pose
            }
            StandIn::PushingUp => {
                let (high_m, low_m) = PLANK_UP_M;
                let tilt = 0.3 - 0.2 * down;
                Self {
                    sides: [Side {
                        hip_rad: tilt - PI * 0.5,
                        knee_rad: 0.03,
                        spread_rad: 0.06,
                        foot_rad: -0.4,
                        // The elbows go back and out as the chest comes down.
                        shoulder_rad: PI * 0.5 - 0.9 * down,
                        out_rad: 0.15 + 0.35 * down,
                        elbow_rad: 0.05 + 1.6 * down,
                        in_rad: 0.0,
                        ..Side::default()
                    }; 2],
                    leans_rad: PI * 0.5 - tilt,
                    hips_up_m: Some(high_m + (low_m - high_m) * down),
                    ..Self::default()
                }
            }
            StandIn::SideBending => {
                let sway = turns_rad.sin();
                let mut pose = Self::stands_with([-1.0, 1.0].map(|way: f32| {
                    let over = (-way * sway).max(0.0);
                    Side {
                        hip_rad: 0.02,
                        knee_rad: 0.04,
                        spread_rad: 0.2,
                        out_rad: 0.15 + 2.55 * over,
                        elbow_rad: 0.3,
                        ..Side::default()
                    }
                }));
                pose.rolls_rad = 0.42 * sway;
                pose
            }
            _ => return None,
        })
    }

    /// Somebody on their feet with their limbs like that.
    fn stands_with(sides: [Side; 2]) -> Self {
        let still = Self::standing().sides;
        let mut pose = Self::standing();
        for ((side, wanted), still) in pose.sides.iter_mut().zip(sides).zip(still) {
            *side = Side {
                hip_rad: wanted.hip_rad.max(still.hip_rad),
                ..wanted
            };
        }
        pose
    }
}

/// An arm held up over the head, so far forward and with the elbow bent so much.
fn overhead(shoulder_rad: f32, elbow_rad: f32) -> Side {
    Side {
        hip_rad: 0.02,
        knee_rad: 0.04,
        shoulder_rad,
        out_rad: 0.1,
        elbow_rad,
        in_rad: 0.15,
        ..Side::default()
    }
}
