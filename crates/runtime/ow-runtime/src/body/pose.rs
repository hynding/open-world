//! How the joints of a body bend, and where that puts its parts.
//!
//! All of it is for someone 1.8 m tall facing -Z with their feet at the
//! origin, in metres and radians.

use super::head::MOUTH;
use super::mesh::{ANKLE_M, FOREARM_M, MADE_FOR_M, SHIN_M, THIGH_M, UPPER_ARM_M};
use crate::gait::two_bones;
use ow_math::{Quat, Vec3};
use ow_session::StandIn;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How high the hips are of someone who stands straight.
pub(super) const HIPS_UP_M: f32 = THIGH_M + SHIN_M + ANKLE_M;
/// How far from the middle the legs hang, and the arms.
pub(super) const HIP_OUT_M: f32 = 0.09;
/// How far under the elbow a long sleeve ends, in metres.
const SLEEVE_M: f32 = 0.24;
const SHOULDER_OUT_M: f32 = 0.182;
/// How high above the hips the shoulders and the neck are.
const SHOULDERS_UP_M: f32 = 0.5;
const NECK_UP_M: f32 = 0.59;
/// How high the hips are of someone who sits.
const SITS_UP_M: f32 = 0.52;
/// The same in a low chair on the beach.
const LOUNGES_UP_M: f32 = 0.36;

/// The speeds between which a walk becomes a run, in metres per second.
const RUNS_FROM_M_S: (f32, f32) = (1.9, 3.2);
/// How far someone has come up when their hands are beside their hips, in
/// metres, and how far their feet step meanwhile, in radians for each metre.
const PULLED_UP_M: f32 = 1.7;
const CLIMBS_RAD_PER_M: f32 = 5.5;
/// How fast the hands and feet go up a ladder: a turn is four rungs, in radians
/// per metre.
const RUNGS_RAD_PER_M: f32 = 5.2;

/// How long a stride of two steps is at a standstill, how much longer it gets
/// with speed, in metres per metre per second, and the longest there is.
const STRIDE_M: (f32, f32, f32) = (0.75, 0.5, 4.2);
/// How much of a stride each foot stands on the ground, walking and running.
const STANDS_FOR: (f32, f32) = (0.6, 0.34);
/// The furthest a foot is put ahead of the hips, as a share of the leg.
const REACH_MOST: f32 = 0.72;

/// How one leg and the arm on its side bend.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Side {
    /// How far forward the thigh is swung, and how far the knee bends.
    pub(crate) hip_rad: f32,
    pub(crate) knee_rad: f32,
    /// How far the leg is turned out to its side.
    pub(crate) spread_rad: f32,
    /// How far the toes are off level, down where it is negative.
    pub(crate) foot_rad: f32,
    /// How far the whole leg goes aside from the hip, how far the toes point out beside what the
    /// leg is turned, and how far the inner edge of the sole is up.
    pub(crate) aside_rad: f32,
    pub(crate) toes_rad: f32,
    pub(crate) edge_rad: f32,
    /// How far forward the upper arm is, how far out to the side, how far
    /// the elbow bends and how far the forearm turns in.
    pub(crate) shoulder_rad: f32,
    pub(crate) out_rad: f32,
    pub(crate) elbow_rad: f32,
    pub(crate) in_rad: f32,
}

impl Side {
    /// Part of the way from here to another.
    fn toward(&self, to: &Self, share: f32) -> Self {
        Self {
            hip_rad: mix(self.hip_rad, to.hip_rad, share),
            knee_rad: mix(self.knee_rad, to.knee_rad, share),
            spread_rad: mix(self.spread_rad, to.spread_rad, share),
            foot_rad: mix(self.foot_rad, to.foot_rad, share),
            aside_rad: mix(self.aside_rad, to.aside_rad, share),
            toes_rad: mix(self.toes_rad, to.toes_rad, share),
            edge_rad: mix(self.edge_rad, to.edge_rad, share),
            shoulder_rad: mix(self.shoulder_rad, to.shoulder_rad, share),
            out_rad: mix(self.out_rad, to.out_rad, share),
            elbow_rad: mix(self.elbow_rad, to.elbow_rad, share),
            in_rad: mix(self.in_rad, to.in_rad, share),
        }
    }
}

/// How an arm is held: how far forward and how far out the upper arm is, how
/// far the elbow bends and how far the forearm turns in, in radians.
pub(super) type Arm = (f32, f32, f32, f32);

/// The left arm of someone with a guitar, and the right arm at the top and at
/// the bottom of a stroke.
const ON_THE_FRETS: Arm = (-0.127, 0.474, 1.801, -0.37);
const OVER_THE_STRINGS: (Arm, Arm) = ((0.286, 0.827, 1.978, 0.836), (0.072, 0.581, 1.549, 0.844));

/// Each arm of someone who holds a phone up.
const AT_A_PHONE: Arm = (1.345, 0.79, 1.259, -0.204);

/// Each arm of someone who directs traffic: straight out to the side.
const OUT_TO_THE_SIDE: Arm = (0.0, 1.5, 0.06, 0.0);

/// How a whole body is held: the left side first, then the right.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Pose {
    pub(crate) sides: [Side; 2],
    /// How far the body leans forward from the hips.
    pub(crate) leans_rad: f32,
    /// How far the shoulders turn to the left against the hips.
    pub(crate) twists_rad: f32,
    /// How high the hips are, in metres, where the feet do not say.
    pub(crate) hips_up_m: Option<f32>,
    /// How far to the right and how far behind the place the body is at they are, in metres.
    pub(crate) hips_off_m: (f32, f32),
    /// How far the whole body is tipped over forwards, about a point as high as
    /// a rolled up body's middle, and how far it leans to the right from the feet.
    pub(crate) tips_rad: f32,
    pub(crate) banks_rad: f32,
    /// How far the shoulders lean to the right against the hips.
    pub(crate) rolls_rad: f32,
    /// How far the head turns to the left and looks up, against the way the body goes.
    pub(crate) face_rad: (f32, f32),
    /// How full the chest is of air, how far the mouth is open and how far the lids are down,
    /// each from 0 to 1.
    pub(crate) breath: f32,
    pub(crate) mouth: f32,
    pub(crate) lids: f32,
}

/// How much of a turn a whole breath counts for, in radians.
const STILL_BREATH: f32 = 0.05;
/// How much deeper a chest full of air is than an empty one, as a share.
const BREATH_DEEPER: f32 = 0.03;
/// How small what is not to be seen is drawn, inside the neck.
const UNSEEN: f32 = 0.002;
/// How far down a skirt goes over the thighs, how deep a leg is, and how deep the skirt is
/// from its middle, in metres.
const SKIRT_REACH_M: (f32, f32, f32) = (0.47, 0.115, 0.19);

/// How high the middle of somebody rolled up is, in metres.
const ROLLS_UP_M: f32 = 0.5;
/// How far that is ahead of the hips.
const ROLLS_AHEAD_M: f32 = 0.22;
/// How high the hips are of someone who slides on them.
const SLIDES_UP_M: f32 = 0.2;
/// How far someone who hangs goes along an edge from one hand's move to its next,
/// in metres.
pub(crate) const SHIMMIES_M: f32 = 0.55;

/// How much of the swing of an arm is left with something in its hand, as a share.
const CARRIED_SWINGS: f32 = 0.35;
/// How far somebody leans ahead on the way down to a seat and up from it, in radians.
const BENDS_OVER_RAD: f32 = 0.5;

/// The right arm of someone under an umbrella.
const UNDER_UMBRELLA: Arm = (0.3, 0.1, 1.9, 0.0);
/// How somebody holds a paddle at a point of a stroke.
struct Held {
    /// How far through the stroke that is, from 0 to 1.
    at: f32,
    /// The left arm, on top of the paddle, and the right one.
    arms: [Arm; 2],
    leans_rad: f32,
    twists_rad: f32,
}

/// A stroke on the right: the blade goes in ahead, comes out by the feet, and is carried
/// forward over the water.
const PADDLE_STROKE: [Held; 3] = [
    Held {
        at: 0.0,
        arms: [(2.128, 0.618, 1.476, 0.673), (0.405, 0.793, 0.692, -0.041)],
        leans_rad: 0.36,
        twists_rad: 0.4,
    },
    Held {
        at: 0.55,
        arms: [(1.575, 0.547, 1.297, 0.943), (0.537, 0.189, 0.15, 0.201)],
        leans_rad: 0.12,
        twists_rad: -0.12,
    },
    Held {
        at: 0.78,
        arms: [(1.302, 0.297, 1.643, 0.709), (0.418, 0.611, 0.477, -0.079)],
        leans_rad: 0.16,
        twists_rad: 0.1,
    },
];
/// How far a paddleboard goes with one stroke, in metres, and how far it turns with one on
/// the spot, in radians.
pub(crate) const PADDLES_M: f32 = 2.15;
pub(crate) const PADDLES_RAD: f32 = 0.9;
/// How far a kayak goes with a stroke on the right and one on the left, in metres.
pub(crate) const KAYAKS_M: f32 = 4.2;
/// How far a swimmer goes with one stroke of each arm, in metres.
pub(crate) const STROKES_M: f32 = 1.9;
/// How many times each leg kicks meanwhile.
const KICKS: f32 = 3.0;
/// Between these speeds a swimmer goes from upright to lying down, in metres
/// per second.
const LIES_FROM_M_S: (f32, f32) = (0.2, 0.8);
/// How far a swimmer under way leans ahead and how far their legs trail, in
/// radians.
const LIES_RAD: f32 = 1.42;
const LIES_LEGS_RAD: f32 = -1.4;
/// How high the hips are over where the feet of someone afloat would hang,
/// in metres: under way, and treading water with the face out. The water
/// comes to 1.73 m.
const LIES_UP_M: f32 = 1.62;
/// The same of somebody who sits on a surfboard.
const SITS_AFLOAT_M: f32 = 1.87;
const TREADS_UP_M: f32 = HIPS_UP_M + 0.18;

/// How long a stride of two steps is at a speed, in metres.
pub(crate) fn stride_m(speed_m_s: f32) -> f32 {
    let (least, grows, most) = STRIDE_M;
    (least + grows * speed_m_s.abs()).min(most)
}

pub(super) fn mix(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// What someone sits or stands on that they steer by its bars.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mount {
    Motorcycle,
    Bicycle,
    Scooter,
    Skateboard,
    /// Roller skates.
    Skates,
    Horse,
}

/// How far a bicycle goes for each turn of its pedals, in metres.
pub(crate) const PEDALS_TURN_M: f32 = 4.6;

/// Where the bars and the rests for the feet are from the hips of whoever is
/// there: how far ahead, how far down and how far aside, in metres.
struct Reach {
    leans_rad: f32,
    hands_m: (f32, f32, f32),
    ankles_m: (f32, f32),
    /// How long the cranks are, or how far one foot is before the middle and
    /// the other behind it.
    cranks_m: f32,
    spread_rad: f32,
    /// How high the hips are over what the figure stands on.
    hips_up_m: f32,
}

const ON_MOTORCYCLE: Reach = Reach {
    leans_rad: 0.12,
    hands_m: (0.46, -0.1, 0.33),
    ankles_m: (0.05, 0.37),
    cranks_m: 0.0,
    spread_rad: 0.42,
    hips_up_m: SITS_UP_M,
};
const ON_BICYCLE: Reach = Reach {
    leans_rad: 0.27,
    hands_m: (0.47, -0.12, 0.26),
    ankles_m: (0.2, 0.51),
    cranks_m: 0.17,
    spread_rad: 0.05,
    hips_up_m: SITS_UP_M,
};
/// The reins are held low before the saddle, and the feet hang in the stirrups.
const ON_HORSE: Reach = Reach {
    leans_rad: 0.05,
    hands_m: (0.36, -0.12, 0.1),
    ankles_m: (0.1, 0.66),
    cranks_m: 0.0,
    spread_rad: 0.42,
    hips_up_m: SITS_UP_M,
};
/// Someone stands on it with one foot before the other and the knees a little
/// bent.
const ON_SCOOTER: Reach = Reach {
    leans_rad: 0.04,
    hands_m: (0.36, -0.08, 0.19),
    ankles_m: (0.0, 0.82),
    cranks_m: 0.14,
    spread_rad: 0.02,
    hips_up_m: 0.82 + ANKLE_M,
};

/// How the arm of somebody who leans ahead by `leans_rad` is held for its hand to be so far
/// ahead of their hips, below them and aside, in metres: how far it is swung ahead at the
/// shoulder and out, and how far the elbow bends.
fn reaching(
    leans_rad: f32,
    (hands_ahead_m, hands_down_m, hands_out_m): (f32, f32, f32),
) -> (f32, f32, f32) {
    let (sin, cos) = leans_rad.sin_cos();
    let ahead_m = hands_ahead_m - SHOULDERS_UP_M * sin;
    let down_m = hands_down_m + SHOULDERS_UP_M * cos;
    // The same as whoever leans has it, and aside.
    let (ahead_m, down_m) = (ahead_m * cos + down_m * sin, down_m * cos - ahead_m * sin);
    let aside_m = hands_out_m - SHOULDER_OUT_M;
    let out_rad = aside_m.atan2(down_m);
    let bones_m = (UPPER_ARM_M, FOREARM_M);
    let (shoulder_rad, elbow_rad) = two_bones((ahead_m, down_m.hypot(aside_m)), bones_m, -1.0);
    (shoulder_rad, out_rad, elbow_rad)
}

/// How somebody in a kayak holds their paddle: how far ahead of their hips, over them and
/// aside each hand is with the paddle level, how far one goes down and the other up for a
/// blade to go in, and how far each goes ahead and back, in metres.
const KAYAK_HANDS_M: (f32, f32, f32) = (0.42, 0.24, 0.31);
const KAYAK_DIPS_M: f32 = 0.2;
const KAYAK_PULLS_M: f32 = 0.13;
const KAYAK_LEANS_RAD: f32 = 0.08;

impl Pose {
    /// Where a joint of somebody `height_m` tall is, in metres from the middle between their
    /// feet.
    pub(crate) fn place_of(&self, joint: Joint, height_m: f32) -> Vec3 {
        Frames::of(self).at(joint).0 * (height_m / MADE_FOR_M)
    }

    /// Someone on a motorcycle, on a scooter, or on a bicycle whose pedals have
    /// turned `turns_rad`.
    pub(crate) fn on(mount: Mount, turns_rad: f32) -> Self {
        let reach = match mount {
            Mount::Motorcycle => ON_MOTORCYCLE,
            Mount::Bicycle => ON_BICYCLE,
            Mount::Scooter => ON_SCOOTER,
            Mount::Skateboard => return Self::on_skateboard(),
            Mount::Skates => return Self::on_skates(turns_rad),
            Mount::Horse => ON_HORSE,
        };
        // Only pedals go round.
        let turns_rad = if mount == Mount::Bicycle {
            turns_rad
        } else {
            0.0
        };
        let (shoulder_rad, out_rad, elbow_rad) = reaching(reach.leans_rad, reach.hands_m);
        let side = |turns_rad: f32| {
            // The upper pedal goes ahead.
            let (up, on) = (-turns_rad).sin_cos();
            let (ankle_ahead_m, ankle_down_m) = reach.ankles_m;
            let ankle_m = (
                ankle_ahead_m + on * reach.cranks_m,
                ankle_down_m - up * reach.cranks_m,
            );
            let (hip_rad, knee_rad) = two_bones(ankle_m, (THIGH_M, SHIN_M), 1.0);
            Side {
                hip_rad,
                knee_rad,
                spread_rad: reach.spread_rad,
                foot_rad: 0.0,
                shoulder_rad,
                out_rad,
                elbow_rad,
                in_rad: 0.0,
                ..Side::default()
            }
        };
        Self {
            sides: [side(turns_rad), side(turns_rad + PI)],
            leans_rad: reach.leans_rad,
            twists_rad: 0.0,
            hips_up_m: Some(reach.hips_up_m),
            ..Self::default()
        }
    }

    /// Someone across a skateboard, a foot over each pair of wheels, with the knees bent
    /// and the arms out.
    fn on_skateboard() -> Self {
        let side = Side {
            hip_rad: 0.5,
            knee_rad: 0.85,
            spread_rad: 0.27,
            foot_rad: 0.0,
            shoulder_rad: 0.2,
            out_rad: 0.75,
            elbow_rad: 0.55,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            leans_rad: 0.2,
            ..Self::default()
        }
    }

    /// Someone in roller skates, both of them on the ground, with the knees bent and the
    /// arms going to and fro.
    fn on_skates(turns_rad: f32) -> Self {
        let swings_rad = 0.45 * turns_rad.sin();
        let side = |swings_rad: f32| Side {
            hip_rad: 0.46,
            knee_rad: 0.8,
            spread_rad: 0.02,
            foot_rad: 0.0,
            shoulder_rad: swings_rad,
            out_rad: 0.3,
            elbow_rad: 0.8,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side(swings_rad), side(-swings_rad)],
            leans_rad: 0.3,
            ..Self::default()
        }
    }

    /// Someone standing about.
    pub(crate) fn standing() -> Self {
        let side = Side {
            hip_rad: 0.02,
            knee_rad: 0.04,
            spread_rad: 0.0,
            foot_rad: 0.0,
            shoulder_rad: 0.02,
            out_rad: 0.1,
            elbow_rad: 0.2,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            ..Self::default()
        }
    }

    /// Someone lying back in a low chair on the beach.
    pub(crate) fn lounging() -> Self {
        let side = Side {
            hip_rad: 1.15,
            knee_rad: 0.75,
            spread_rad: 0.06,
            foot_rad: 0.35,
            shoulder_rad: 0.15,
            out_rad: 0.18,
            elbow_rad: 0.8,
            in_rad: 0.2,
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            leans_rad: -0.5,
            twists_rad: 0.0,
            hips_up_m: Some(LOUNGES_UP_M),
            ..Self::default()
        }
    }

    /// Someone who has gone `turns_rad` through their stride at a speed in
    /// metres per second, backwards where it is negative.
    #[cfg(test)]
    pub(crate) fn walking(speed_m_s: f32, turns_rad: f32) -> Self {
        Self::striding(speed_m_s, turns_rad, 1.0)
    }

    /// The same with strides that are a share as long as those of most people.
    pub(crate) fn striding(speed_m_s: f32, turns_rad: f32, long: f32) -> Self {
        let speed = speed_m_s.abs();
        let (from, to) = RUNS_FROM_M_S;
        let runs = ((speed - from) / (to - from)).clamp(0.0, 1.0);
        let runs = runs * runs * (3.0 - 2.0 * runs);
        // The foot on the ground goes back as fast as the body goes on, for
        // as much of the stride as it stands there. A runner flies between.
        let stands_for = mix(STANDS_FOR.0, STANDS_FOR.1, runs);
        let reach = (stride_m(speed) * long * stands_for * 0.5 / HIPS_UP_M).min(REACH_MOST);
        // Slow steps are small ones.
        let moves = (speed / 0.4).min(1.0);
        let on = if speed_m_s < 0.0 { -1.0 } else { 1.0 };
        let stands = Self::standing();
        let leg = |turns: f32, still: &Side| {
            let through = (turns / TAU).rem_euclid(1.0);
            // How far ahead of the hips the foot is, from 1 to -1, and how
            // far it is lifted, from 0 to 1.
            let (ahead, lifts) = if through < stands_for {
                (1.0 - 2.0 * through / stands_for, 0.0)
            } else {
                let share = (through - stands_for) / (1.0 - stands_for);
                let eased = share * share * (3.0 - 2.0 * share);
                (2.0 * eased - 1.0, (share * PI).sin())
            };
            let bends = mix(0.85, 1.6, runs) * lifts + mix(0.05, 0.3, runs);
            // A bent knee leaves the foot behind, so the thigh goes further.
            let hip_rad = (ahead * reach).asin() + bends * 0.5;
            Side {
                hip_rad: mix(still.hip_rad, hip_rad, moves),
                knee_rad: mix(still.knee_rad, bends, moves),
                spread_rad: 0.0,
                // The toes hang while the foot is off the ground.
                foot_rad: -0.55 * lifts * moves,
                // The arm goes against the leg on its side.
                shoulder_rad: mix(
                    still.shoulder_rad,
                    -ahead * on * mix(0.38, 0.75, runs),
                    moves,
                ),
                out_rad: mix(still.out_rad, mix(0.08, 0.16, runs), moves),
                elbow_rad: mix(still.elbow_rad, mix(0.3, 1.5, runs), moves),
                in_rad: 0.25 * runs * moves,
                ..Side::default()
            }
        };
        Self {
            sides: [
                leg(turns_rad, &stands.sides[0]),
                leg(turns_rad + PI, &stands.sides[1]),
            ],
            leans_rad: mix(0.02, 0.16, runs) * moves,
            twists_rad: 0.12 * turns_rad.cos() * moves,
            hips_up_m: None,
            ..Self::default()
        }
    }

    /// How a figure of a kind holds itself while it goes nowhere.
    pub(crate) fn of(kind: StandIn) -> Self {
        let stands = Self::standing();
        if let Some(pose) = Self::exercising(kind, 0.0) {
            return pose;
        }
        match kind {
            StandIn::Sitting | StandIn::Riding => {
                let rides = kind == StandIn::Riding;
                let side = Side {
                    hip_rad: 1.45,
                    knee_rad: 1.4,
                    spread_rad: 0.0,
                    foot_rad: 0.0,
                    shoulder_rad: if rides { 1.0 } else { 0.45 },
                    out_rad: if rides { 0.2 } else { 0.08 },
                    elbow_rad: if rides { 0.35 } else { 0.95 },
                    in_rad: if rides { 0.0 } else { 0.35 },
                    ..Side::default()
                };
                Self {
                    sides: [side; 2],
                    leans_rad: if rides { 0.18 } else { 0.0 },
                    twists_rad: 0.0,
                    hips_up_m: Some(SITS_UP_M),
                    ..Self::default()
                }
            }
            StandIn::Striking => {
                // A step forward with the left, and the right arm straight out.
                let mut pose = stands;
                pose.sides[0] = Side {
                    hip_rad: 0.5,
                    knee_rad: 0.45,
                    spread_rad: 0.0,
                    foot_rad: 0.0,
                    shoulder_rad: 0.75,
                    elbow_rad: 2.0,
                    in_rad: 0.4,
                    out_rad: 0.1,
                    ..Side::default()
                };
                pose.sides[1] = Side {
                    hip_rad: -0.35,
                    knee_rad: 0.2,
                    spread_rad: 0.0,
                    foot_rad: 0.0,
                    shoulder_rad: FRAC_PI_2,
                    elbow_rad: 0.05,
                    in_rad: 0.0,
                    out_rad: 0.0,
                    ..Side::default()
                };
                pose.leans_rad = 0.12;
                pose.twists_rad = 0.45;
                pose
            }
            StandIn::Guarding => Self::guarding(stands),
            StandIn::Strumming => stands.strumming(0.0),
            StandIn::Dancing => Self::dancing(0.0),
            StandIn::Drumming => stands.drumming(0.0),
            StandIn::BearingFlag | StandIn::Placard => stands.holding(true),
            StandIn::Gowned => stands.holding(false),
            StandIn::Filming => Self::filming(),
            StandIn::Directing => Self::directing(),
            StandIn::Climbing => Self::climbing(0.0),
            StandIn::Struggling => Self::struggling(0.0),
            StandIn::Floating => Self::floating(),
            StandIn::OnLadder => Self::on_ladder(0.0),
            StandIn::OnRings => Self::on_rings(),
            StandIn::SwingingOut => Self::on_swing(true),
            StandIn::SwingingBack => Self::on_swing(false),
            StandIn::GoingDown => Self::going_down(),
            StandIn::Vaulting => Self::vaulting(),
            StandIn::Kneeling => Self::kneeling(),
            StandIn::Crouching => stands.crouching(),
            StandIn::Sliding => Self::sliding(),
            StandIn::Rolling => Self::rolling(PI),
            StandIn::Hanging => Self::hanging(0.0),
            StandIn::InCover => Self::in_cover(0.0),
            StandIn::LookingLeft => Self::looking_round(-1.0),
            StandIn::LookingRight => Self::looking_round(1.0),
            StandIn::LookingOver => Self::looking_over(),
            StandIn::Leaping => Self::leaping(),
            StandIn::Hosing => Self::hosing(),
            StandIn::Swimming => Self::swimming(0.0, 0.0),
            StandIn::Paddling => Self::paddling(0.0),
            StandIn::Kayaking => Self::kayaking(0.0),
            StandIn::Windsurfing => Self::hanging_on(),
            StandIn::Surfer => {
                // Crouched across the board with the arms out.
                let mut pose = stands;
                for (side, hip_rad) in pose.sides.iter_mut().zip([0.75, 0.35]) {
                    *side = Side {
                        hip_rad,
                        knee_rad: hip_rad + 0.35,
                        spread_rad: 0.0,
                        foot_rad: 0.0,
                        shoulder_rad: 0.35,
                        out_rad: 1.05,
                        elbow_rad: 0.35,
                        in_rad: 0.0,
                        ..Side::default()
                    };
                }
                pose.leans_rad = 0.25;
                pose
            }
            StandIn::Wingsuit => {
                // Arms out and down a little, which spreads the wings under them.
                let mut pose = stands;
                for side in &mut pose.sides {
                    side.hip_rad = -0.03;
                    side.knee_rad = 0.04;
                    side.foot_rad = -1.4;
                    side.shoulder_rad = -0.05;
                    side.out_rad = 1.05;
                    side.elbow_rad = 0.04;
                }
                pose
            }
            StandIn::Flier => {
                let mut pose = stands;
                for side in &mut pose.sides {
                    side.hip_rad = -0.03;
                    side.knee_rad = 0.12;
                    side.foot_rad = -1.4;
                    side.shoulder_rad = -0.05;
                    side.out_rad = 1.3;
                    side.elbow_rad = 0.08;
                }
                pose
            }
            StandIn::Parachutist => {
                // Hands on the risers overhead.
                let mut pose = stands;
                for (side, hip_rad) in pose.sides.iter_mut().zip([0.35, 0.2]) {
                    side.hip_rad = hip_rad;
                    side.knee_rad = 0.45;
                    side.foot_rad = -0.4;
                    side.shoulder_rad = 2.75;
                    side.elbow_rad = 0.35;
                }
                pose
            }
            StandIn::Jetpacker => {
                let mut pose = stands;
                for (side, hip_rad) in pose.sides.iter_mut().zip([0.3, 0.1]) {
                    side.hip_rad = hip_rad;
                    side.knee_rad = 0.5;
                    side.foot_rad = -0.5;
                    side.shoulder_rad = 0.15;
                    side.elbow_rad = 1.35;
                }
                pose
            }
            _ => stands,
        }
    }

    /// Someone in the water who has gone `turns_rad` through a stroke of each
    /// arm at a speed in metres per second: upright, treading water, while
    /// they stay, and lying along the surface in a crawl under way.
    pub(crate) fn swimming(speed_m_s: f32, turns_rad: f32) -> Self {
        let tread = |hip_rad: f32| Side {
            hip_rad,
            knee_rad: hip_rad + 0.6,
            spread_rad: 0.0,
            foot_rad: -0.7,
            shoulder_rad: 0.55,
            out_rad: 0.75,
            elbow_rad: 0.8,
            in_rad: 0.0,
            ..Side::default()
        };
        let treads = Self {
            sides: [tread(0.6), tread(0.25)],
            leans_rad: 0.1,
            hips_up_m: Some(TREADS_UP_M),
            ..Self::default()
        };
        let stroke = |turns: f32| {
            // The arm goes round: down through the water from ahead to the
            // hip, and over it with a bent elbow back to the front.
            let shoulder_rad = PI - turns.rem_euclid(TAU);
            let kick = (turns * KICKS).sin();
            Side {
                hip_rad: LIES_LEGS_RAD + 0.2 * kick,
                knee_rad: 0.15 + 0.15 * kick,
                spread_rad: 0.0,
                foot_rad: -PI * 0.88,
                shoulder_rad,
                out_rad: 0.12,
                elbow_rad: 0.25 + 0.9 * (-shoulder_rad.sin()).max(0.0),
                in_rad: 0.0,
                ..Side::default()
            }
        };
        let crawls = Self {
            sides: [stroke(turns_rad), stroke(turns_rad + PI)],
            leans_rad: LIES_RAD,
            twists_rad: 0.35 * turns_rad.sin(),
            hips_up_m: Some(LIES_UP_M),
            ..Self::default()
        };
        let (from, to) = LIES_FROM_M_S;
        let lies = ((speed_m_s.abs() - from) / (to - from)).clamp(0.0, 1.0);
        treads.toward(&crawls, lies)
    }

    /// Somebody up to the hips or the chest in the sea, with the arms held out of it.
    pub(crate) fn wading() -> Self {
        let mut pose = Self::standing();
        for side in &mut pose.sides {
            side.shoulder_rad = 0.5;
            side.out_rad = 0.55;
            side.elbow_rad = 0.9;
        }
        pose
    }

    /// Somebody who sits astride a surfboard with their legs in the water, whose surface is where
    /// it is for a swimmer, and with their hands on their thighs.
    pub(crate) fn astride() -> Self {
        let side = Side {
            hip_rad: 1.1,
            knee_rad: 1.75,
            spread_rad: 0.42,
            foot_rad: -0.3,
            shoulder_rad: 0.45,
            out_rad: 0.2,
            elbow_rad: 0.75,
            in_rad: 0.1,
            ..Side::default()
        };
        Self {
            sides: [side, side],
            leans_rad: 0.16,
            hips_up_m: Some(SITS_AFLOAT_M),
            ..Self::default()
        }
    }

    /// Someone standing on a board who is `turns_rad` through a stroke with a paddle on their
    /// right: it goes in far ahead of them, is pulled back to their feet, and comes round
    /// through the air.
    pub(crate) fn paddling(turns_rad: f32) -> Self {
        let through = turns_rad.rem_euclid(TAU) / TAU;
        let next = PADDLE_STROKE
            .iter()
            .position(|held| held.at > through)
            .unwrap_or(0);
        let last = (next + PADDLE_STROKE.len() - 1) % PADDLE_STROKE.len();
        let (from, to) = (&PADDLE_STROKE[last], &PADDLE_STROKE[next]);
        let long = (to.at - from.at).rem_euclid(1.0);
        let share = ((through - from.at).rem_euclid(1.0) / long).clamp(0.0, 1.0);
        let share = share * share * (3.0 - 2.0 * share);
        let side = |(shoulder_rad, out_rad, elbow_rad, in_rad): Arm| Side {
            hip_rad: 0.25,
            knee_rad: 0.42,
            spread_rad: 0.12,
            foot_rad: 0.0,
            shoulder_rad,
            out_rad,
            elbow_rad,
            in_rad,
            ..Side::default()
        };
        let pose = |held: &Held| Self {
            sides: held.arms.map(side),
            leans_rad: held.leans_rad,
            twists_rad: held.twists_rad,
            hips_up_m: None,
            ..Self::default()
        };
        pose(from).toward(&pose(to), share)
    }

    /// Someone who sits in a kayak, `turns_rad` through a stroke on the right and one on the
    /// left: each blade goes in ahead of them and is pulled back past their hips.
    pub(crate) fn kayaking(turns_rad: f32) -> Self {
        let (dips, pulls) = turns_rad.sin_cos();
        let (ahead_m, up_m, out_m) = KAYAK_HANDS_M;
        let side = |of: f32| {
            let hand_m = (
                ahead_m + of * pulls * KAYAK_PULLS_M,
                -(up_m - of * dips * KAYAK_DIPS_M),
                out_m,
            );
            let (shoulder_rad, out_rad, elbow_rad) = reaching(KAYAK_LEANS_RAD, hand_m);
            Side {
                hip_rad: 1.62,
                knee_rad: 0.5,
                spread_rad: 0.12,
                foot_rad: 0.3,
                shoulder_rad,
                out_rad,
                elbow_rad,
                in_rad: 0.0,
                ..Side::default()
            }
        };
        Self {
            sides: [side(-1.0), side(1.0)],
            leans_rad: KAYAK_LEANS_RAD,
            twists_rad: 0.0,
            hips_up_m: Some(SITS_UP_M),
            ..Self::default()
        }
    }

    /// Someone who holds on to something at the height of their shoulders and hangs back from
    /// it, with their knees a little bent.
    pub(crate) fn hanging_on() -> Self {
        let side = Side {
            hip_rad: 0.42,
            knee_rad: 0.5,
            spread_rad: 0.22,
            foot_rad: 0.0,
            shoulder_rad: 1.25,
            out_rad: 0.08,
            elbow_rad: 0.3,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            leans_rad: 0.12,
            ..Self::default()
        }
    }

    /// Upright in the water with the head just out of it, waving one arm and beating
    /// the water with the other.
    pub(crate) fn struggling(turns_rad: f32) -> Self {
        let (wave, kick) = (turns_rad.sin(), (turns_rad * 2.0).sin());
        let side = |shoulder_rad: f32, out_rad: f32, elbow_rad: f32, kick: f32| Side {
            hip_rad: 0.5 + 0.35 * kick,
            knee_rad: 1.0 + 0.3 * kick,
            spread_rad: 0.1,
            foot_rad: -0.7,
            shoulder_rad,
            out_rad,
            elbow_rad,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [
                side(0.9 + 0.35 * kick, 0.8, 0.6, kick),
                side(2.85, 0.3 + 0.35 * wave, 0.2, -kick),
            ],
            leans_rad: -0.12,
            twists_rad: 0.12 * wave,
            hips_up_m: Some(TREADS_UP_M),
            ..Self::default()
        }
    }

    /// On the back at the surface, limp, as someone towed is.
    pub(crate) fn floating() -> Self {
        let side = Side {
            hip_rad: -LIES_LEGS_RAD,
            knee_rad: 0.15,
            spread_rad: 0.08,
            foot_rad: -0.6,
            shoulder_rad: 0.0,
            out_rad: 0.45,
            elbow_rad: 0.2,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side, side],
            leans_rad: -LIES_RAD,
            hips_up_m: Some(LIES_UP_M),
            ..Self::default()
        }
    }

    /// On a ladder, `up_m` metres up from where they took it: a hand and the
    /// other foot move at a time, two rungs each.
    pub(crate) fn on_ladder(up_m: f32) -> Self {
        let step = (up_m * RUNGS_RAD_PER_M).sin();
        let side = |step: f32| Side {
            hip_rad: 0.75 + 0.45 * step,
            knee_rad: 1.15 + 0.6 * step,
            spread_rad: 0.08,
            foot_rad: 0.25,
            shoulder_rad: 2.0 - 0.45 * step,
            out_rad: 0.1,
            elbow_rad: 0.9 + 0.35 * step,
            in_rad: 0.1,
            ..Side::default()
        };
        Self {
            sides: [side(step), side(-step)],
            leans_rad: 0.08,
            hips_up_m: Some(HIPS_UP_M),
            ..Self::default()
        }
    }

    /// Someone who has come `up_m` metres up to an edge: the hands on it, first
    /// overhead and at last beside the hips, and the feet against the wall.
    pub(crate) fn climbing(up_m: f32) -> Self {
        let share = (up_m / PULLED_UP_M).clamp(0.0, 1.0);
        let step = (up_m * CLIMBS_RAD_PER_M).sin() * (1.0 - share * 0.6);
        let side = |step: f32| {
            let lifted = (0.55 + 0.75 * step).max(0.0);
            // The elbows bend most half way, as the chest comes to the edge.
            let bent = (share * PI).sin();
            Side {
                hip_rad: lifted,
                knee_rad: lifted * 1.5,
                spread_rad: 0.0,
                foot_rad: 0.2,
                shoulder_rad: mix(2.85, 0.25, share),
                out_rad: 0.15 + 0.3 * bent,
                elbow_rad: 0.25 + 1.7 * bent,
                in_rad: 0.0,
                ..Side::default()
            }
        };
        Self {
            sides: [side(step), side(-step)],
            leans_rad: 0.05 + 0.55 * share,
            hips_up_m: Some(HIPS_UP_M),
            ..Self::default()
        }
    }

    /// Someone going over something low: the weight on the left hand, and the
    /// legs drawn up and to the other side.
    pub(crate) fn vaulting() -> Self {
        let legs = |hip_rad: f32, spread_rad: f32| Side {
            hip_rad,
            knee_rad: hip_rad + 0.35,
            spread_rad,
            foot_rad: -0.3,
            ..Side::default()
        };
        let mut sides = [legs(1.35, -0.45), legs(1.0, 0.75)];
        sides[0].shoulder_rad = 0.45;
        sides[0].out_rad = 0.25;
        sides[0].elbow_rad = 0.1;
        sides[1].shoulder_rad = 0.9;
        sides[1].out_rad = 0.9;
        sides[1].elbow_rad = 0.7;
        Self {
            sides,
            leans_rad: 0.45,
            twists_rad: -0.25,
            hips_up_m: Some(HIPS_UP_M),
            ..Self::default()
        }
    }

    /// The same legs with the knees bent and the back low, as someone goes who
    /// keeps down.
    pub(crate) fn crouching(mut self) -> Self {
        for side in &mut self.sides {
            // A step is smaller with bent knees.
            side.hip_rad = 1.2 + 0.7 * side.hip_rad;
            side.knee_rad = 2.0 + 0.45 * side.knee_rad;
            side.spread_rad = 0.16;
            side.shoulder_rad = 0.75 + 0.5 * side.shoulder_rad;
            side.out_rad = 0.2;
            side.elbow_rad = 1.1;
            side.in_rad = 0.25;
        }
        self.leans_rad = 0.72;
        self
    }

    /// Someone who squats with their back to what they hide behind and their hands on it,
    /// and has gone `turns_rad` through a step to the side.
    pub(crate) fn in_cover(turns_rad: f32) -> Self {
        let step = turns_rad.sin();
        let side = |step: f32| Side {
            hip_rad: 1.86 + 0.12 * step,
            knee_rad: 2.36 + 0.1 * step,
            spread_rad: 0.16 + 0.16 * step,
            foot_rad: 0.0,
            shoulder_rad: -0.25,
            out_rad: 0.42,
            elbow_rad: 0.5,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side(step), side(-step)],
            // Shoulders to the wall, and the head turned along it.
            leans_rad: 0.05,
            face_rad: (0.9, 0.0),
            ..Self::default()
        }
    }

    /// Someone low before the end of something who leans out past it: to the right where
    /// `side` is 1, to the left where it is -1.
    pub(crate) fn looking_round(side: f32) -> Self {
        let mut pose = Self::standing().crouching();
        let (inner, outer) = if side > 0.0 { (0, 1) } else { (1, 0) };
        // The leg on that side is put out, and the other hand stays at the wall.
        pose.sides[outer].hip_rad = 1.0;
        pose.sides[outer].knee_rad = 1.75;
        pose.sides[outer].spread_rad = 0.5;
        pose.sides[inner].shoulder_rad = 1.2;
        pose.sides[inner].elbow_rad = 0.9;
        pose.leans_rad = 0.62;
        pose.banks_rad = 0.36 * side;
        pose.face_rad = (0.0, 0.25);
        pose
    }

    /// Someone with bent knees who looks over something low, with both hands on it.
    pub(crate) fn looking_over() -> Self {
        let side = |hip_rad: f32| Side {
            hip_rad,
            knee_rad: 1.0,
            spread_rad: 0.08,
            foot_rad: 0.0,
            shoulder_rad: 0.75,
            out_rad: 0.18,
            elbow_rad: 1.15,
            in_rad: 0.3,
            ..Side::default()
        };
        Self {
            sides: [side(0.75), side(0.6)],
            leans_rad: 0.3,
            face_rad: (0.0, 0.2),
            ..Self::default()
        }
    }

    /// Someone in the air on the way to an edge: hands up ahead, one knee drawn up and the
    /// other leg behind.
    pub(crate) fn leaping() -> Self {
        let side = |hip_rad: f32, knee_rad: f32, out_rad: f32| Side {
            hip_rad,
            knee_rad,
            spread_rad: 0.12,
            foot_rad: -0.6,
            shoulder_rad: 2.35,
            out_rad,
            elbow_rad: 0.25,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side(1.0, 1.5, 0.3), side(-0.25, 0.7, 0.2)],
            leans_rad: 0.22,
            hips_up_m: Some(HIPS_UP_M + 0.05),
            ..Self::default()
        }
    }

    /// Someone sliding on a hip: a leg stretched out ahead, the other folded under
    /// it, and a hand on the ground behind.
    pub(crate) fn sliding() -> Self {
        let ahead = Side {
            hip_rad: 1.62,
            knee_rad: 0.12,
            spread_rad: 0.05,
            foot_rad: 0.9,
            shoulder_rad: 0.9,
            out_rad: 0.5,
            elbow_rad: 0.6,
            in_rad: 0.2,
            ..Side::default()
        };
        let folded = Side {
            hip_rad: 2.0,
            knee_rad: 2.6,
            spread_rad: 0.3,
            foot_rad: -0.3,
            shoulder_rad: -0.55,
            out_rad: 0.45,
            elbow_rad: 0.25,
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [ahead, folded],
            leans_rad: -0.62,
            hips_up_m: Some(SLIDES_UP_M),
            ..Self::default()
        }
    }

    /// Someone rolled up who has tipped `turns_rad` over forwards.
    pub(crate) fn rolling(turns_rad: f32) -> Self {
        let side = Side {
            hip_rad: 2.1,
            knee_rad: 2.3,
            spread_rad: 0.1,
            foot_rad: 0.0,
            shoulder_rad: 1.2,
            out_rad: 0.15,
            elbow_rad: 1.5,
            in_rad: 0.4,
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            leans_rad: 1.0,
            hips_up_m: Some(ROLLS_UP_M - 0.12),
            tips_rad: turns_rad,
            ..Self::default()
        }
    }

    /// Someone who hangs by their hands and is `turns_rad` through moving one and
    /// then the other along.
    pub(crate) fn hanging(turns_rad: f32) -> Self {
        let step = turns_rad.sin();
        let side = |step: f32, hip_rad: f32| Side {
            hip_rad: hip_rad + 0.08 * step,
            knee_rad: hip_rad + 0.3,
            spread_rad: 0.04 + 0.08 * step.abs(),
            foot_rad: -0.6,
            // The wall is before them, an arm's width away.
            shoulder_rad: 2.6,
            out_rad: 0.12 + 0.12 * step,
            elbow_rad: 0.04 + 0.2 * step.max(0.0),
            in_rad: 0.0,
            ..Side::default()
        };
        Self {
            sides: [side(step, 0.22), side(-step, 0.12)],
            leans_rad: 0.04,
            hips_up_m: Some(HIPS_UP_M + 0.14),
            ..Self::default()
        }
    }

    /// The same with an arm held so, the left one (0) or the right one (1).
    pub(super) fn with_arm(mut self, side: usize, arm: Arm) -> Self {
        if let Some(side) = self.sides.get_mut(side) {
            (side.shoulder_rad, side.out_rad, side.elbow_rad, side.in_rad) = arm;
        }
        self
    }

    /// The same body `tips_rad` farther forward from the hips and leaning
    /// `banks_rad` to the right from the feet, as runners do who speed up or turn.
    pub(crate) fn swayed(mut self, tips_rad: f32, banks_rad: f32) -> Self {
        self.leans_rad += tips_rad;
        self.banks_rad += banks_rad;
        self
    }

    /// On the right knee, bent forward with both hands low in front.
    pub(crate) fn kneeling() -> Self {
        let legs = |hip_rad: f32, knee_rad: f32, foot_rad: f32| Side {
            hip_rad,
            knee_rad,
            foot_rad,
            shoulder_rad: 0.75,
            elbow_rad: 0.45,
            in_rad: 0.2,
            ..Side::default()
        };
        Self {
            sides: [legs(1.5, 1.5, 0.0), legs(0.05, 1.55, -0.9)],
            leans_rad: 0.5,
            twists_rad: 0.0,
            hips_up_m: Some(SITS_UP_M),
            ..Self::default()
        }
    }

    /// Braced with one foot ahead and both hands on a hose at the hip.
    pub(crate) fn hosing() -> Self {
        let side = |hip_rad: f32, shoulder_rad: f32, in_rad: f32| Side {
            hip_rad,
            knee_rad: 0.3,
            shoulder_rad,
            elbow_rad: 0.75,
            in_rad,
            ..Side::default()
        };
        Self {
            sides: [side(0.45, 0.75, 0.45), side(-0.25, 0.4, 0.15)],
            leans_rad: 0.16,
            twists_rad: 0.0,
            hips_up_m: None,
            ..Self::default()
        }
    }

    /// The same legs with both fists up before the face.
    pub(crate) fn guarding(mut self) -> Self {
        for side in &mut self.sides {
            side.shoulder_rad = 0.95;
            side.out_rad = 0.12;
            side.elbow_rad = 2.0;
            side.in_rad = 0.3;
        }
        self
    }

    /// Somebody who hangs by the right hand and reaches ahead with the left, the knees drawn
    /// up a little behind.
    fn on_rings() -> Self {
        let mut pose = Self::default();
        let [left, right] = &mut pose.sides;
        *left = Side {
            hip_rad: 0.35,
            knee_rad: 0.95,
            foot_rad: -0.5,
            shoulder_rad: 2.1,
            out_rad: 0.1,
            elbow_rad: 0.3,
            ..Side::default()
        };
        *right = Side {
            hip_rad: 0.1,
            knee_rad: 0.75,
            foot_rad: -0.5,
            shoulder_rad: PI,
            elbow_rad: 0.0,
            ..Side::default()
        };
        pose
    }

    /// On the seat of a swing with the hands on its chains: with the legs out and leaning back,
    /// or with them folded under it and leaning ahead.
    fn on_swing(goes_out: bool) -> Self {
        let (hip_rad, knee_rad, leans_rad) = if goes_out {
            (1.62, 0.25, -0.38)
        } else {
            (1.25, 1.95, 0.2)
        };
        // The chains go up on both sides, beside the shoulders, whichever way they lean.
        let side = Side {
            hip_rad,
            knee_rad,
            shoulder_rad: if goes_out { 1.2 } else { 0.35 },
            elbow_rad: if goes_out { 1.25 } else { 2.2 },
            out_rad: 0.2,
            foot_rad: if goes_out { -0.4 } else { -0.6 },
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            leans_rad,
            hips_up_m: Some(SITS_UP_M),
            ..Self::default()
        }
    }

    /// Down a slide: sitting with the legs straight ahead, leaning back, a hand at each side.
    fn going_down() -> Self {
        let side = Side {
            hip_rad: 1.5,
            knee_rad: 0.12,
            shoulder_rad: 0.05,
            out_rad: 0.3,
            elbow_rad: 0.45,
            ..Side::default()
        };
        Self {
            sides: [side; 2],
            leans_rad: -0.35,
            hips_up_m: Some(SITS_UP_M),
            ..Self::default()
        }
    }

    /// The same with a guitar before the chest: the left hand on its neck, and
    /// the right hand `turns_rad` through a stroke down and up over its strings.
    pub(crate) fn strumming(mut self, turns_rad: f32) -> Self {
        let arm = |side: &Side, (shoulder_rad, out_rad, elbow_rad, in_rad)| Side {
            shoulder_rad,
            out_rad,
            elbow_rad,
            in_rad,
            ..*side
        };
        let [left, right] = &mut self.sides;
        *left = arm(left, ON_THE_FRETS);
        let down = 0.5 - 0.5 * turns_rad.cos();
        *right = arm(right, OVER_THE_STRINGS.0).toward(&arm(right, OVER_THE_STRINGS.1), down);
        self.leans_rad = 0.04;
        self.twists_rad = 0.0;
        self
    }

    /// The same with a drum before them, `turns_rad` through a stride: each hand comes down
    /// on it in its turn, four times in a stride.
    pub(crate) fn drumming(mut self, turns_rad: f32) -> Self {
        let beats = (turns_rad * 2.0).sin();
        for (side, way) in self.sides.iter_mut().zip([-1.0, 1.0]) {
            side.shoulder_rad = 0.3;
            side.out_rad = 0.32;
            side.elbow_rad = 1.3 + 0.28 * way * beats;
            side.in_rad = 0.5;
        }
        self.twists_rad = 0.0;
        self
    }

    /// The same with both hands before them, one over the other round the pole of a flag, or
    /// side by side round flowers.
    pub(crate) fn holding(mut self, is_flag: bool) -> Self {
        let hands = if is_flag {
            [(0.35, 0.05, 1.5), (0.75, 0.1, 1.65)]
        } else {
            [(0.12, 0.1, 1.45); 2]
        };
        for (side, (shoulder_rad, out_rad, elbow_rad)) in self.sides.iter_mut().zip(hands) {
            (side.shoulder_rad, side.out_rad, side.elbow_rad) = (shoulder_rad, out_rad, elbow_rad);
            side.in_rad = 0.62;
        }
        self.twists_rad = 0.0;
        self
    }

    /// Someone who holds a phone up before their face with both hands.
    pub(crate) fn filming() -> Self {
        let mut pose = Self::standing();
        for side in &mut pose.sides {
            (side.shoulder_rad, side.out_rad, side.elbow_rad, side.in_rad) = AT_A_PHONE;
        }
        pose
    }

    /// Someone who directs traffic: whoever comes from before or behind them waits.
    pub(crate) fn directing() -> Self {
        let mut pose = Self::standing();
        for side in &mut pose.sides {
            (side.shoulder_rad, side.out_rad, side.elbow_rad, side.in_rad) = OUT_TO_THE_SIDE;
        }
        pose
    }

    /// Someone who moves to music with their feet where they are, `turns_rad`
    /// through a sway to the right and back: the knees give twice in it, and
    /// the arms swing before them.
    pub(crate) fn dancing(turns_rad: f32) -> Self {
        let mut pose = Self::standing();
        let gives = 0.5 - 0.5 * (turns_rad * 2.0).cos();
        let sway = turns_rad.sin();
        for (side, way) in pose.sides.iter_mut().zip([-1.0, 1.0]) {
            side.hip_rad = 0.12 + 0.16 * gives;
            side.knee_rad = 0.24 + 0.32 * gives;
            side.foot_rad = 0.0;
            side.shoulder_rad = 0.45 + 0.3 * way * sway;
            side.out_rad = 0.25;
            side.elbow_rad = 1.45 + 0.25 * gives;
        }
        pose.twists_rad = 0.16 * sway;
        pose.leans_rad = 0.03 + 0.05 * gives;
        pose
    }

    /// The same with the left hand moving as somebody's does who tells something, `turns_rad`
    /// through a gesture.
    pub(crate) fn telling(mut self, turns_rad: f32) -> Self {
        let opens = 0.5 - 0.5 * turns_rad.cos();
        // Twice as quick and half as far, so that no two gestures look alike.
        let beats = (turns_rad * 2.3).sin();
        let side = &mut self.sides[0];
        side.shoulder_rad = 0.3 + 0.2 * opens;
        side.out_rad = 0.15 + 0.25 * opens;
        side.elbow_rad = 1.45 + 0.25 * beats;
        side.in_rad = 0.25 - 0.3 * opens;
        self.leans_rad += 0.04 * opens;
        self.twists_rad = 0.05 * beats;
        self
    }

    /// The same with the right arm hanging, for what is in its hand: it swings a little.
    pub(crate) fn carrying(mut self) -> Self {
        let still = Self::standing().sides[1];
        let side = &mut self.sides[1];
        side.shoulder_rad = mix(still.shoulder_rad, side.shoulder_rad, CARRIED_SWINGS);
        side.out_rad = still.out_rad;
        side.elbow_rad = still.elbow_rad;
        side.in_rad = still.in_rad;
        self.twists_rad *= CARRIED_SWINGS;
        self
    }

    /// Someone in the air after a jump or on the way down from a ledge: a knee drawn up, the
    /// other leg behind it, and the arms out.
    pub(crate) fn in_air(mut self) -> Self {
        let legs = [(0.85, 1.15, -0.35), (0.2, 0.95, -0.6)];
        for (side, (hip_rad, knee_rad, foot_rad)) in self.sides.iter_mut().zip(legs) {
            *side = Side {
                hip_rad,
                knee_rad,
                foot_rad,
                spread_rad: 0.08,
                shoulder_rad: 0.35 - side.shoulder_rad * 0.3,
                out_rad: side.out_rad.max(0.55),
                elbow_rad: side.elbow_rad.max(0.7),
                ..Side::default()
            };
        }
        self.leans_rad += 0.12;
        self.hips_up_m = Some(HIPS_UP_M);
        self.hips_off_m = (0.0, 0.0);
        self
    }

    /// Part of the way from this pose to another by bending the knees: the feet go from where
    /// they are to where they will be, near the ground, and the body leans ahead over them.
    /// That is how somebody sits down and stands up.
    pub(super) fn bending_to(&self, to: &Self, share: f32, wide: f32) -> Self {
        let mut pose = self.toward(to, share);
        let hips_m = mix(self.hips_m(), to.hips_m(), share);
        pose.hips_up_m = Some(hips_m);
        let over = (share * PI).sin();
        pose.leans_rad += BENDS_OVER_RAD * over;
        let (from, to) = (
            Frames::built(self, (1.0, wide)),
            Frames::built(to, (1.0, wide)),
        );
        for (index, side) in pose.sides.iter_mut().enumerate() {
            let out = if index == 0 { -1.0 } else { 1.0 };
            let ankle = |frames: &Frames| frames.at(Joint::Ankle(index)).0;
            let goes = ankle(&to) - ankle(&from);
            // A foot with far to go is lifted a little.
            let lifts_m = (goes.length() * 0.25).min(0.07) * over;
            let at = ankle(&from) + goes * share + Vec3::Y * lifts_m;
            let hip = Vec3::new(
                pose.hips_off_m.0 + out * HIP_OUT_M * wide,
                hips_m,
                pose.hips_off_m.1,
            );
            let turned = Quat::from_rotation_y(out * side.spread_rad);
            let leg = turned.rotate(at - hip);
            let down_m = -leg.y;
            let ends = (-leg.z, leg.x.hypot(down_m));
            (side.hip_rad, side.knee_rad) = two_bones(ends, (THIGH_M, SHIN_M), 1.0);
            side.aside_rad = out * leg.x.atan2(down_m.max(0.05));
        }
        pose
    }

    /// The same with the right hand before the shoulder, at the stick of an umbrella or with an
    /// ice cream.
    pub(crate) fn under_umbrella(mut self) -> Self {
        let side = &mut self.sides[1];
        side.shoulder_rad = UNDER_UMBRELLA.0;
        side.out_rad = UNDER_UMBRELLA.1;
        side.elbow_rad = UNDER_UMBRELLA.2;
        side.in_rad = UNDER_UMBRELLA.3;
        self.twists_rad = 0.0;
        self
    }

    /// Part of the way from this pose to another.
    pub(crate) fn toward(&self, to: &Self, share: f32) -> Self {
        let hips = (self.hips_up_m, to.hips_up_m);
        Self {
            sides: [
                self.sides[0].toward(&to.sides[0], share),
                self.sides[1].toward(&to.sides[1], share),
            ],
            leans_rad: mix(self.leans_rad, to.leans_rad, share),
            twists_rad: mix(self.twists_rad, to.twists_rad, share),
            hips_up_m: match hips {
                (None, None) => None,
                _ => Some(mix(self.hips_m(), to.hips_m(), share)),
            },
            hips_off_m: (
                mix(self.hips_off_m.0, to.hips_off_m.0, share),
                mix(self.hips_off_m.1, to.hips_off_m.1, share),
            ),
            tips_rad: mix(self.tips_rad, to.tips_rad, share),
            banks_rad: mix(self.banks_rad, to.banks_rad, share),
            rolls_rad: mix(self.rolls_rad, to.rolls_rad, share),
            face_rad: (
                mix(self.face_rad.0, to.face_rad.0, share),
                mix(self.face_rad.1, to.face_rad.1, share),
            ),
            breath: mix(self.breath, to.breath, share),
            mouth: mix(self.mouth, to.mouth, share),
            lids: mix(self.lids, to.lids, share),
        }
    }

    /// The same with the legs of another, and the hips where those have them.
    pub(super) fn with_legs_of(mut self, legs: &Self) -> Self {
        for (side, leg) in self.sides.iter_mut().zip(&legs.sides) {
            *side = Side {
                shoulder_rad: side.shoulder_rad,
                out_rad: side.out_rad,
                elbow_rad: side.elbow_rad,
                in_rad: side.in_rad,
                ..*leg
            };
        }
        (self.hips_up_m, self.hips_off_m) = (legs.hips_up_m, legs.hips_off_m);
        self
    }

    /// How far below the hips the lower foot is, in metres.
    fn reaches_m(&self) -> f32 {
        let leg = |side: &Side| {
            THIGH_M * side.hip_rad.cos() + SHIN_M * (side.hip_rad - side.knee_rad).cos() + ANKLE_M
        };
        leg(&self.sides[0]).max(leg(&self.sides[1]))
    }

    pub(super) fn hips_m(&self) -> f32 {
        self.hips_up_m.unwrap_or_else(|| self.reaches_m())
    }

    /// The largest turn of any joint between two poses, in radians.
    pub(crate) fn apart_rad(&self, other: &Self) -> f32 {
        let side = |a: &Side, b: &Side| {
            [
                a.hip_rad - b.hip_rad,
                a.knee_rad - b.knee_rad,
                a.spread_rad - b.spread_rad,
                a.foot_rad - b.foot_rad,
                a.aside_rad - b.aside_rad,
                a.toes_rad - b.toes_rad,
                a.edge_rad - b.edge_rad,
                a.shoulder_rad - b.shoulder_rad,
                a.out_rad - b.out_rad,
                a.elbow_rad - b.elbow_rad,
                a.in_rad - b.in_rad,
            ]
            .into_iter()
            .fold(0.0_f32, |most, apart| most.max(apart.abs()))
        };
        side(&self.sides[0], &other.sides[0])
            .max(side(&self.sides[1], &other.sides[1]))
            .max((self.leans_rad - other.leans_rad).abs())
            .max((self.twists_rad - other.twists_rad).abs())
            .max((self.hips_m() - other.hips_m()).abs())
            .max((self.hips_off_m.0 - other.hips_off_m.0).abs())
            .max((self.hips_off_m.1 - other.hips_off_m.1).abs())
            .max((self.tips_rad - other.tips_rad).abs())
            .max((self.banks_rad - other.banks_rad).abs())
            .max((self.rolls_rad - other.rolls_rad).abs())
            .max((self.face_rad.0 - other.face_rad.0).abs())
            .max((self.face_rad.1 - other.face_rad.1).abs())
            // A breath is seen when it is a good part of a whole one.
            .max((self.breath - other.breath).abs() * STILL_BREATH)
            .max((self.mouth - other.mouth).abs() * STILL_BREATH)
            .max((self.lids - other.lids).abs())
    }
}

/// What a part of a body hangs on. The number is 0 for the left side and 1
/// for the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Joint {
    Hips,
    Chest,
    Neck,
    /// The eyes, their lids and the mouth, which go with the head.
    Eyes,
    Lids,
    Mouth,
    /// What hangs from the hips over both legs.
    Skirt,
    Shoulder(usize),
    Elbow(usize),
    Hip(usize),
    Knee(usize),
    Ankle(usize),
    /// The lower hand of somebody who holds a paddle, turned so that down is
    /// the way from the upper hand to it.
    Paddle,
}

/// Where the sleeves of somebody `height_m` tall end, the left one first, in metres from the
/// middle between their feet.
pub(crate) fn sleeve_ends(pose: &Pose, height_m: f32) -> [Vec3; 2] {
    let frames = Frames::of(pose);
    [0, 1].map(|side| {
        let (elbow, turned) = frames.at(Joint::Elbow(side));
        let wrist = elbow + turned.rotate(Vec3::new(0.0, -SLEEVE_M, 0.0));
        wrist * (height_m / MADE_FOR_M)
    })
}

/// Where every joint of a pose is and how what hangs on it is turned.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Frames {
    hips: (Vec3, Quat),
    chest: (Vec3, Quat),
    neck: (Vec3, Quat),
    shoulders: [(Vec3, Quat); 2],
    elbows: [(Vec3, Quat); 2],
    thighs: [(Vec3, Quat); 2],
    knees: [(Vec3, Quat); 2],
    ankles: [(Vec3, Quat); 2],
    skirt: (Vec3, Quat),
    /// How much deeper and longer the skirt and how much deeper the chest is than they are made,
    /// and how far the mouth
    /// is open and the lids are down, from 0 to 1.
    skirt_deep: f32,
    skirt_long: f32,
    chest_deep: f32,
    mouth: f32,
    lids: f32,
}

impl Frames {
    /// Works out the frames of a pose.
    pub(crate) fn of(pose: &Pose) -> Self {
        Self::built(pose, (1.0, 1.0))
    }

    /// The same of somebody whose shoulders and hips are so much further out than usual.
    pub(crate) fn built(pose: &Pose, (shoulders, hip_joints): (f32, f32)) -> Self {
        let hips = Vec3::new(pose.hips_off_m.0, pose.hips_m(), pose.hips_off_m.1);
        // A turn about X swings what hangs forward for a positive angle, and
        // tips what stands back.
        let trunk = Quat::from_rotation_z(-pose.rolls_rad)
            * Quat::from_rotation_x(-pose.leans_rad)
            * Quat::from_rotation_y(pose.twists_rad);
        let up = |height: f32| hips + trunk.rotate(Vec3::new(0.0, height, 0.0));
        // The head looks where the body goes.
        let (turns_rad, looks_up_rad) = pose.face_rad;
        let neck = (
            up(NECK_UP_M),
            Quat::from_rotation_z(-pose.rolls_rad * 0.3)
                * Quat::from_rotation_y(turns_rad)
                * Quat::from_rotation_x(looks_up_rad - pose.leans_rad * 0.35),
        );
        let side_of = |index: usize| if index == 0 { -1.0 } else { 1.0 };
        let arm = |index: usize| {
            let side = &pose.sides[index];
            let out = side_of(index);
            let from = hips
                + trunk.rotate(Vec3::new(
                    out * SHOULDER_OUT_M * shoulders,
                    SHOULDERS_UP_M,
                    0.0,
                ));
            let turned = trunk
                * Quat::from_rotation_z(out * side.out_rad)
                * Quat::from_rotation_x(side.shoulder_rad);
            let elbow = from + turned.rotate(Vec3::new(0.0, -UPPER_ARM_M, 0.0));
            let fore = turned
                * Quat::from_rotation_y(out * side.in_rad)
                * Quat::from_rotation_x(side.elbow_rad);
            ((from, turned), (elbow, fore))
        };
        let leg = |index: usize| {
            let side = &pose.sides[index];
            let from = hips + Vec3::new(side_of(index) * HIP_OUT_M * hip_joints, 0.0, 0.0);
            let spread = Quat::from_rotation_y(-side_of(index) * side.spread_rad);
            let plane = spread * Quat::from_rotation_z(side_of(index) * side.aside_rad);
            let turned = plane * Quat::from_rotation_x(side.hip_rad);
            let knee = from + turned.rotate(Vec3::new(0.0, -THIGH_M, 0.0));
            let shin = plane * Quat::from_rotation_x(side.hip_rad - side.knee_rad);
            let ankle = knee + shin.rotate(Vec3::new(0.0, -SHIN_M, 0.0));
            let foot = spread
                * Quat::from_rotation_y(-side_of(index) * side.toes_rad)
                * Quat::from_rotation_z(side_of(index) * side.edge_rad)
                * Quat::from_rotation_x(side.foot_rad);
            ((from, turned), (knee, shin), (ankle, foot))
        };
        let (arms, legs) = ([arm(0), arm(1)], [leg(0), leg(1)]);
        // A skirt hangs between both thighs, and is as deep as they are apart.
        let [left, right] = pose.sides.map(|side| side.hip_rad);
        let (down_m, leg_m, deep_m) = SKIRT_REACH_M;
        let apart_m = down_m * ((left - right).abs() * 0.5).min(FRAC_PI_2).sin() + leg_m;
        // It lies on the thighs of somebody who sits.
        let sits = super::form::eased((left.min(right) - 0.4) / 0.8);
        let frames = Self {
            skirt: (hips, Quat::from_rotation_x((left + right) * 0.5)),
            skirt_deep: (apart_m / deep_m).max(1.0) * mix(1.0, 0.58, sits),
            skirt_long: mix(1.0, 0.92, sits),
            chest_deep: 1.0 + BREATH_DEEPER * pose.breath,
            mouth: pose.mouth,
            lids: pose.lids,
            hips: (hips, Quat::from_rotation_x(-pose.leans_rad * 0.5)),
            chest: (hips, trunk),
            neck,
            shoulders: arms.map(|(shoulder, _)| shoulder),
            elbows: arms.map(|(_, elbow)| elbow),
            thighs: legs.map(|(thigh, _, _)| thigh),
            knees: legs.map(|(_, knee, _)| knee),
            ankles: legs.map(|(_, _, ankle)| ankle),
        };
        if pose.tips_rad == 0.0 && pose.banks_rad == 0.0 {
            return frames;
        }
        let tips = Quat::from_rotation_x(-pose.tips_rad);
        let banks = Quat::from_rotation_z(-pose.banks_rad);
        let middle = Vec3::new(0.0, ROLLS_UP_M, -ROLLS_AHEAD_M);
        frames.each(|(at, turned)| {
            let tipped = middle + tips.rotate(at - middle);
            (banks.rotate(tipped), banks * tips * turned)
        })
    }

    /// Every joint put somewhere else.
    fn each(self, put: impl Fn((Vec3, Quat)) -> (Vec3, Quat)) -> Self {
        Self {
            hips: put(self.hips),
            chest: put(self.chest),
            neck: put(self.neck),
            shoulders: self.shoulders.map(&put),
            elbows: self.elbows.map(&put),
            thighs: self.thighs.map(&put),
            knees: self.knees.map(&put),
            ankles: self.ankles.map(&put),
            skirt: put(self.skirt),
            ..self
        }
    }

    /// Where a joint is and how it is turned.
    pub(crate) fn at(&self, joint: Joint) -> (Vec3, Quat) {
        match joint {
            Joint::Hips => self.hips,
            Joint::Chest => self.chest,
            Joint::Neck | Joint::Eyes | Joint::Lids => self.neck,
            Joint::Mouth => {
                let (at, turned) = self.neck;
                (at + turned.rotate(MOUTH), turned)
            }
            Joint::Skirt => self.skirt,
            Joint::Shoulder(side) => self.shoulders[side.min(1)],
            Joint::Elbow(side) => self.elbows[side.min(1)],
            Joint::Hip(side) => self.thighs[side.min(1)],
            Joint::Knee(side) => self.knees[side.min(1)],
            Joint::Ankle(side) => self.ankles[side.min(1)],
            Joint::Paddle => self.paddle(),
        }
    }

    /// How much larger what hangs on a joint is each way than it is made.
    pub(crate) fn stretch(&self, joint: Joint) -> Vec3 {
        let seen = |share: f32| if share > 0.05 { share.min(1.0) } else { UNSEEN };
        match joint {
            Joint::Chest => Vec3::new(1.0, 1.0, self.chest_deep),
            Joint::Skirt => Vec3::new(self.skirt_long, self.skirt_long, self.skirt_deep),
            Joint::Lids if self.lids < 0.5 => Vec3::splat(UNSEEN),
            Joint::Mouth => {
                let open = seen(self.mouth);
                Vec3::new((0.55 + 0.45 * open).min(open * 8.0), open, open.sqrt())
            }
            _ => Vec3::ONE,
        }
    }

    /// The middle of the right hand.
    pub(crate) fn hand(&self) -> Vec3 {
        self.hand_on(1)
    }

    /// The middle of the hand on a side.
    fn hand_on(&self, side: usize) -> Vec3 {
        let (elbow, turned) = self.elbows[side.min(1)];
        elbow + turned.rotate(Vec3::new(0.0, -FOREARM_M, 0.0))
    }

    /// Where a paddle is held that goes through both hands, the right one lower.
    fn paddle(&self) -> (Vec3, Quat) {
        let lower = self.hand_on(1);
        let down = (lower - self.hand_on(0)).normalize_or(-Vec3::Y);
        let turned = Quat::from_rotation_z(down.x.atan2(-down.y))
            * Quat::from_rotation_x((-down.z).clamp(-1.0, 1.0).asin());
        (lower, turned)
    }
}

/// The middle of the right hand of a figure of a kind `height_m` tall that
/// goes nowhere, from the ground between its feet, in metres.
pub(crate) fn hand_of(kind: StandIn, height_m: f32) -> Vec3 {
    let pose = match kind {
        StandIn::Person => Pose::standing().carrying(),
        kind => Pose::of(kind),
    };
    Frames::of(&pose).hand() * (height_m / MADE_FOR_M)
}

/// The same of somebody who holds that hand up before the shoulder.
pub(crate) fn raised_hand_of(height_m: f32) -> Vec3 {
    Frames::of(&Pose::standing().under_umbrella()).hand() * (height_m / MADE_FOR_M)
}

/// How much lower the head of someone `height_m` tall is while they sit, in
/// metres.
pub(crate) fn sits_lower_m(height_m: f32) -> f32 {
    (HIPS_UP_M - SITS_UP_M) * height_m / MADE_FOR_M
}

#[cfg(test)]
mod tests {
    use super::super::mesh::{PHONE_AT, STICK};
    use super::*;

    #[test]
    fn swimmers_lie_along_the_water_and_tread_it_with_the_face_out() {
        let water_m = 1.73;
        let treads = Frames::of(&Pose::swimming(0.0, 1.0));
        assert!(treads.neck.0.y > water_m - 0.1 && treads.hips.0.y < water_m - 0.5);
        for turns_rad in [0.0, 1.0, 2.5, 4.0, 5.5] {
            let under_way = Frames::of(&Pose::swimming(1.5, turns_rad));
            for (at, _) in [
                under_way.hips,
                under_way.neck,
                under_way.ankles[0],
                under_way.ankles[1],
            ] {
                assert!((at.y - water_m).abs() < 0.45, "{at:?}");
            }
            assert!(under_way.neck.0.z < -0.4 && under_way.ankles[0].0.z > 0.6);
        }
        // An arm comes over the water and goes back under it.
        let hand = |turns_rad| Frames::of(&Pose::swimming(1.5, turns_rad)).hand().y;
        assert!(hand(1.6) > water_m + 0.1 && hand(4.7) < water_m - 0.3);
    }

    #[test]
    fn a_paddle_is_pulled_back_through_the_water_and_carried_forward_over_it() {
        // The water is a hand's breadth under the feet, and the blade 1.2 m under the hand.
        let tip = |through: f32| {
            let frames = Frames::of(&Pose::paddling(through * TAU));
            let (hand, turned) = frames.at(Joint::Paddle);
            let upper = frames.hand_on(0);
            // It goes through both hands, which stay as far apart to a few centimetres.
            let along = turned.inverse().rotate(upper - hand);
            assert!(along.x.abs() < 1e-3 && along.z.abs() < 1e-3, "{along:?}");
            assert!((0.5..0.72).contains(&along.y), "{along:?}");
            hand + turned.rotate(Vec3::new(0.0, -1.24, 0.0))
        };
        let (goes_in, passes, comes_out, returns) = (tip(0.0), tip(0.3), tip(0.55), tip(0.78));
        for wet in [goes_in, passes, comes_out] {
            assert!(wet.y < -0.12, "{wet:?}");
        }
        assert!(goes_in.z < -0.7 && comes_out.z > goes_in.z + 0.7);
        assert!((goes_in.z..comes_out.z).contains(&passes.z));
        assert!(returns.y > -0.02 && returns.x > comes_out.x, "{returns:?}");
        // The stroke closes on itself.
        assert!((tip(0.999) - goes_in).length() < 0.02);
    }

    #[test]
    fn whoever_keeps_low_is_lower_and_a_roll_goes_all_the_way_over() {
        let head_m = |pose: &Pose| Frames::of(pose).neck.0.y + 0.25;
        let crouched = Pose::standing().crouching();
        assert!(
            (1.0..1.3).contains(&head_m(&crouched)),
            "{}",
            head_m(&crouched)
        );
        // A step is seen in the legs and stays on the ground.
        let steps = [0.0, 1.5, 3.0, 4.5].map(|at| Pose::walking(1.3, at).crouching());
        assert!(steps[0].apart_rad(&steps[2]) > 0.2);
        assert!(steps.iter().all(|pose| (0.9..1.35).contains(&head_m(pose))));
        let slides = Frames::of(&Pose::sliding());
        assert!(slides.ankles[0].0.z < -0.7 && slides.neck.0.z > 0.2);
        for (at, _) in [slides.ankles[0], slides.ankles[1], slides.knees[1]] {
            assert!(at.y > 0.02, "{at:?}");
        }
        for step in 0..12 {
            let rolls = Frames::of(&Pose::rolling(step as f32 / 12.0 * TAU));
            for (at, _) in [rolls.hips, rolls.neck, rolls.knees[0], rolls.ankles[1]] {
                assert!((0.0..1.0).contains(&at.y), "{at:?} at {step}");
            }
        }
        let over = Frames::of(&Pose::rolling(PI));
        assert!(over.neck.0.y < over.hips.0.y);
        // Whoever hides is as low, and whoever looks out is where they look from.
        let hides = Frames::of(&Pose::in_cover(1.0));
        assert!((0.95..1.25).contains(&(hides.neck.0.y + 0.25)), "{hides:?}");
        for side in [-1.0, 1.0] {
            let looks = Frames::of(&Pose::looking_round(side));
            assert!(looks.neck.0.x * side > 0.2, "{looks:?}");
            assert!((0.9..1.3).contains(&(looks.neck.0.y + 0.25)), "{looks:?}");
        }
        assert!((1.45..1.7).contains(&head_m(&Pose::looking_over())));
        // Hands are where the edge is that somebody hangs from.
        let hands = [0, 1].map(|side| Frames::of(&Pose::hanging(0.0)).hand_on(side));
        assert!(
            hands.iter().all(|at| (at.y - 2.1).abs() < 0.12),
            "{hands:?}"
        );
    }

    #[test]
    fn a_body_that_leans_does_so_from_its_feet() {
        let upright = Frames::of(&Pose::standing());
        let leans = Frames::of(&Pose::standing().swayed(0.0, 0.2));
        assert!(leans.neck.0.x > upright.neck.0.x + 0.2);
        assert!((leans.ankles[0].0 - upright.ankles[0].0).length() < 0.05);
    }

    #[test]
    fn who_plays_a_guitar_has_both_hands_at_it() {
        let hands = |turns_rad| {
            let pose = Pose::standing().strumming(turns_rad);
            let frames = Frames::of(&pose);
            let (hips, trunk) = frames.at(Joint::Chest);
            [0, 1].map(|side| {
                let (elbow, turned) = frames.at(Joint::Elbow(side));
                let hand = elbow + turned.rotate(Vec3::new(0.0, -FOREARM_M, 0.0));
                trunk.inverse().rotate(hand - hips)
            })
        };
        let ([frets, up], [still, down]) = (hands(0.0), hands(PI));
        assert_eq!(frets, still);
        // The neck runs up and away to the left.
        assert!(
            (frets - Vec3::new(-0.4, 0.33, -0.27)).length() < 0.02,
            "{frets:?}"
        );
        assert!((up.y - down.y - 0.14).abs() < 0.02, "{up:?} {down:?}");
        for hand in [up, down] {
            assert!((0.05..0.2).contains(&hand.x) && (-0.27..-0.2).contains(&hand.z));
        }
    }

    #[test]
    fn who_films_has_a_hand_at_each_end_of_the_phone() {
        let frames = Frames::of(&Pose::filming());
        let (hips, trunk) = frames.at(Joint::Chest);
        for (side, way) in [(0, -1.0), (1, 1.0)] {
            let (elbow, turned) = frames.at(Joint::Elbow(side));
            let hand = elbow + turned.rotate(Vec3::new(0.0, -0.31, 0.0));
            let hand = trunk.inverse().rotate(hand - hips);
            let end = PHONE_AT + Vec3::new(way * 0.085, -0.02, 0.0);
            assert!((hand - end).length() < 0.03, "{hand:?} {end:?}");
        }
    }

    #[test]
    fn who_is_under_an_umbrella_has_a_hand_at_its_stick() {
        let frames = Frames::of(&Pose::walking(1.4, 1.0).under_umbrella());
        let (hips, trunk) = frames.at(Joint::Chest);
        let hand = trunk.inverse().rotate(frames.hand() - hips);
        let (low, high) = STICK;
        let along = (high - low).normalize_or(Vec3::Y);
        let on_stick = low + along * (hand - low).dot(along).max(0.0);
        assert!((hand - on_stick).length() < 0.04, "{hand:?} {on_stick:?}");
    }

    fn soles(pose: &Pose) -> [Vec3; 2] {
        let frames = Frames::of(pose);
        [0, 1].map(|side| {
            let (ankle, turned) = frames.at(Joint::Ankle(side));
            ankle + turned.rotate(Vec3::new(0.0, -ANKLE_M, 0.0))
        })
    }

    #[test]
    fn a_walkers_foot_stays_where_it_is_put() {
        // Through the middle of a step the lower foot goes back under the
        // body as fast as the body goes on.
        let speed = 1.4;
        let per_metre = std::f32::consts::TAU / stride_m(speed);
        let ahead_m = 0.01;
        let mut stood = 0;
        for step in 0..60 {
            let turns = step as f32 * TAU / 60.0;
            let now = soles(&Pose::walking(speed, turns));
            let then = soles(&Pose::walking(speed, turns + ahead_m * per_metre));
            for (now, then) in now.into_iter().zip(then) {
                assert!(now.y > -1e-3 && then.y > -1e-3);
                let slides = (then.z - now.z - ahead_m) / ahead_m;
                stood += usize::from(now.y < 0.05 && slides.abs() < 0.15);
            }
        }
        // Of 120 feet, those that stand for their six tenths of a stride.
        assert!(stood > 60, "{stood}");
    }

    #[test]
    fn a_runner_bends_knees_and_arms_and_leans_on() {
        let bend = |speed: f32| {
            (0..20)
                .map(|i| Pose::walking(speed, i as f32 * 0.3).sides[0].knee_rad)
                .fold(0.0_f32, f32::max)
        };
        assert!(bend(5.0) > bend(1.2) + 0.5);
        let runs = Pose::walking(5.0, 1.0);
        assert!(runs.sides[1].elbow_rad > 1.2 && runs.leans_rad > 0.1);
        // A leg and the arm on its side go opposite ways.
        assert!(runs.sides[0].hip_rad * runs.sides[0].shoulder_rad < 0.0);
    }

    #[test]
    fn feet_go_round_with_the_pedals_and_hands_stay_on_the_bars() {
        for (mount, reach) in [
            (Mount::Motorcycle, ON_MOTORCYCLE),
            (Mount::Bicycle, ON_BICYCLE),
            (Mount::Scooter, ON_SCOOTER),
        ] {
            for step in 0..12 {
                let turned = step as f32 / 12.0 * TAU;
                let pose = Pose::on(mount, turned);
                let frames = Frames::of(&pose);
                let hips = Vec3::new(0.0, reach.hips_up_m, 0.0);
                let hand = frames.hand() - hips;
                let (ahead, down, out) = reach.hands_m;
                assert!((hand.z + ahead).abs() < 0.03, "{mount:?} {hand:?}");
                assert!((hand.y + down).abs() < 0.03, "{mount:?} {hand:?}");
                assert!((hand.x - out).abs() < 0.04, "{mount:?} {hand:?}");
                let feet = [0, 1].map(|side| frames.at(Joint::Ankle(side)).0 - hips);
                let middle = (feet[0] + feet[1]) * 0.5;
                let (ahead, down) = reach.ankles_m;
                let spread = reach.spread_rad.cos();
                assert!((middle.z + ahead * spread).abs() < 0.03, "{middle:?}");
                assert!((middle.y + down).abs() < 0.03, "{middle:?}");
                let apart = Vec3::new(0.0, feet[0].y - feet[1].y, feet[0].z - feet[1].z);
                assert!((apart.length() - reach.cranks_m * 2.0).abs() < 0.03);
            }
        }
        // The upper foot goes ahead.
        let foot = |turned: f32| {
            Frames::of(&Pose::on(Mount::Bicycle, turned))
                .at(Joint::Ankle(0))
                .0
        };
        let (now, next) = (foot(-FRAC_PI_2), foot(-FRAC_PI_2 + 0.1));
        assert!(now.y > foot(FRAC_PI_2).y && next.z < now.z);
    }

    #[test]
    fn the_feet_are_in_the_roller_skates() {
        let (out_m, ahead_m) = crate::bike_mesh::SKATES_ANKLES_M;
        for turns_rad in [0.0, 1.5, 3.0] {
            let pose = Pose::on(Mount::Skates, turns_rad);
            for (foot, side) in [(0, -1.0), (1, 1.0)] {
                let ankle = Frames::of(&pose).at(Joint::Ankle(foot)).0;
                assert!((ankle.x - side * out_m).abs() < 0.015, "{ankle:?}");
                assert!((-ankle.z - ahead_m).abs() < 0.03, "{ankle:?}");
            }
        }
    }

    #[test]
    fn hands_are_where_each_pose_has_them() {
        let hand = |kind| Frames::of(&Pose::of(kind)).hand();
        let (hangs, strikes) = (hand(StandIn::Person), hand(StandIn::Striking));
        assert!(hangs.y < 1.0 && hangs.x > 0.2);
        assert!(strikes.z < -0.55 && strikes.y > 1.2);
        assert!(hand(StandIn::Guarding).y > 1.35);
        assert!(hand(StandIn::Riding).z < -0.4);
        // Someone who stops comes to stand as everybody does.
        let stops = Pose::walking(3.0, 1.0).toward(&Pose::standing(), 1.0);
        assert!(stops.apart_rad(&Pose::standing()) < 1e-6);
    }
}
