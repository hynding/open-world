//! How somebody carries themselves: the walk that is theirs, how they stand about, where they
//! look, and when they breathe, blink and wave.
//!
//! All of it follows from who they are and the time, so everybody who looks sees the same.

use super::looks::Looks;
use super::pose::{Arm, Pose, mix};
use ow_session::{Age, Bag, Feature, Frame};
use std::f32::consts::TAU;

/// How long somebody stands one way before they shift, at least and at most, in seconds.
const STANCE_S: (f64, f64) = (8.0, 17.0);
/// How long a glance lasts, in seconds.
const GLANCE_S: f64 = 2.3;
/// How often somebody blinks, and how long the lids are down, in seconds.
const BLINKS_S: (f64, f64) = (3.7, 0.14);
/// How far aside and how far up and down somebody glances who stands, and how much of that
/// somebody does who walks, in radians.
const GLANCES_RAD: (f32, f32) = (0.95, 0.22);
const GLANCES_WALKING: f32 = 0.45;
/// How often a hand goes to and fro in a wave, per second.
const WAVES_PER_S: f64 = 2.2;
/// One in so many greets another whom they come upon, and one in so many of those waves.
const GREETS_ONE_IN: u64 = 5;
const WAVES_ONE_IN: u64 = 2;

/// Arms that stand about: forward, out, elbow and in, in radians.
const IN_POCKET: Arm = (-0.335, 0.302, 1.036, 0.586);
const ON_HIP: Arm = (-0.191, 0.857, 1.675, 1.255);
const CROSSED: [Arm; 2] = [(0.372, 0.014, 1.687, 1.246), (0.418, -0.001, 1.523, 1.2)];
const AT_PHONE: Arm = (0.261, 0.054, 1.738, 0.48);
const BEHIND: Arm = (-0.306, 0.254, 0.933, 1.661);
const AT_STRAP: Arm = (-0.08, 0.403, 2.488, 0.471);
const AT_CHIN: Arm = (0.866, -0.172, 2.349, 0.793);
/// Both ends of a wave of the right hand.
const WAVE: [Arm; 2] = [(0.301, 1.438, 2.119, -1.252), (0.212, 1.149, 1.758, -1.34)];

/// How somebody holds their arms while they stand about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arms {
    Hanging,
    InPockets,
    /// The right hand in a pocket.
    InPocket,
    OnHip,
    Crossed,
    /// The left hand holds a phone that they read.
    AtPhone,
    Behind,
    AtStrap,
    AtChin,
}

/// How somebody stands about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stance {
    pub(super) arms: Arms,
    /// The leg their weight is on, the left one (0) or the right one (1), if not both.
    pub(super) rests_on: Option<usize>,
}

impl Stance {
    /// Upright, with the arms hanging.
    pub(super) const PLAIN: Self = Self {
        arms: Arms::Hanging,
        rests_on: None,
    };
}

/// What there is for somebody to do with their hands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) struct Hands {
    /// Whether the right one is taken.
    pub(super) carries: bool,
    /// Whether they talk with somebody.
    pub(super) talks: bool,
    /// Whether they are played by whoever looks.
    pub(super) is_own: bool,
}

/// The ways of one person.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Manner {
    number: u64,
    /// How long their strides are, as a share of most people's.
    pub(super) long: f32,
    /// How far their arms swing, as a share of the same.
    swings: f32,
    /// How far their shoulders go from side to side as they walk, how far they stoop, how far
    /// their toes point out and how far their arms hang from their sides, in radians.
    sways_rad: f32,
    stoops_rad: f32,
    toes_out_rad: f32,
    arms_out_rad: f32,
    is_young: bool,
    is_old: bool,
    has_bag: bool,
}

/// A number stirred with another, the same each time.
fn stirred(number: u64, with: u64) -> u64 {
    let mut own = number.wrapping_add(with.wrapping_mul(0x9e37_79b9_7f4a_7c15));
    own = (own ^ (own >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    own = (own ^ (own >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    own ^ (own >> 31)
}

/// A share from 0 to 1 out of a number stirred with another.
fn share_of(number: u64, with: u64) -> f32 {
    (stirred(number, with) % 1024) as f32 / 1023.0
}

impl Manner {
    /// The ways of somebody with a number and these looks.
    pub(super) fn of(number: u64, looks: &Looks) -> Self {
        let guise = looks.guise();
        let is_old = guise.age() == Age::Old;
        let girth = f32::from(guise.kind(Feature::Girth));
        let is_curved = guise.frame() == Frame::Curved;
        let stoops = if is_old {
            0.05 + 0.1 * share_of(number, 3)
        } else {
            0.0
        };
        Self {
            number,
            long: mix(0.92, 1.08, share_of(number, 1)) * if is_old { 0.82 } else { 1.0 },
            swings: mix(0.65, 1.3, share_of(number, 2)) * if is_old { 0.7 } else { 1.0 },
            sways_rad: 0.012 + 0.03 * share_of(number, 4) + 0.012 * (girth - 1.0).max(0.0),
            stoops_rad: stoops,
            toes_out_rad: 0.03 + 0.13 * share_of(number, 5) + 0.02 * (girth - 1.0).max(0.0),
            arms_out_rad: 0.035 * (girth - 1.0).max(0.0) + if is_curved { 0.05 } else { 0.0 },
            is_young: guise.age() == Age::Young,
            is_old,
            has_bag: looks.bag() != Bag::Bare,
        }
    }

    /// Their own way to go in strides that everybody has, `turns_rad` through one.
    pub(super) fn walked(&self, mut pose: Pose, speed_m_s: f32, turns_rad: f32) -> Pose {
        let speed = speed_m_s.abs();
        let moves = (speed / 0.4).min(1.0);
        // Runners keep straight.
        let ambles = (1.0 - (speed - 1.9) / 1.3).clamp(0.0, 1.0);
        let swings = mix(1.0, self.swings, ambles);
        for side in &mut pose.sides {
            side.shoulder_rad *= swings;
            side.out_rad += self.arms_out_rad;
            side.spread_rad += self.toes_out_rad * moves * mix(0.3, 1.0, ambles);
        }
        // Over the foot that stands: the left one first.
        pose.rolls_rad -= self.sways_rad * (turns_rad - 0.3).sin() * moves * mix(0.4, 1.0, ambles);
        pose.leans_rad += self.stoops_rad;
        pose.face_rad.1 += self.stoops_rad * 0.35;
        pose
    }

    /// How they stand at a time in seconds, with this for their hands to do.
    pub(super) fn stance(&self, seconds: f64, hands: Hands) -> Stance {
        use Arms as A;
        let long_s = mix(
            STANCE_S.0 as f32,
            STANCE_S.1 as f32,
            share_of(self.number, 7),
        );
        let begins_s = f64::from(share_of(self.number, 8)) * STANCE_S.1;
        let slot = ((seconds + begins_s) / f64::from(long_s)) as u64;
        let pick = stirred(self.number ^ 0x51ed_270b, slot);
        let rests_on = match (pick >> 24) % 5 {
            0 => None,
            1 | 2 => Some(0),
            _ => Some(1),
        };
        // What each does with their hands comes up more than once.
        let kinds: &[Arms] = if hands.carries {
            if hands.talks || hands.is_own {
                &[A::Hanging]
            } else {
                &[A::Hanging, A::Hanging, A::AtPhone]
            }
        } else if hands.talks {
            &[A::Hanging, A::Hanging, A::InPocket, A::OnHip, A::InPocket]
        } else if hands.is_own {
            &[A::Hanging, A::Hanging, A::InPockets, A::OnHip, A::Crossed]
        } else if self.is_old {
            &[
                A::Hanging,
                A::Behind,
                A::Behind,
                A::InPockets,
                A::Crossed,
                A::AtChin,
            ]
        } else if self.is_young {
            &[
                A::Hanging,
                A::AtPhone,
                A::AtPhone,
                A::InPockets,
                A::InPocket,
                A::Crossed,
                A::OnHip,
            ]
        } else {
            &[
                A::Hanging,
                A::AtPhone,
                A::InPockets,
                A::Crossed,
                A::OnHip,
                A::AtChin,
                A::Behind,
            ]
        };
        let arms = kinds.get((pick % kinds.len() as u64) as usize).copied();
        let arms = if self.has_bag && !hands.carries && (pick >> 32).is_multiple_of(3) {
            A::AtStrap
        } else {
            arms.unwrap_or(A::Hanging)
        };
        Stance { arms, rests_on }
    }

    /// Somebody who stands so.
    pub(super) fn stood(&self, stance: Stance) -> Pose {
        let mut pose = self.walked(Pose::standing(), 0.0, 0.0);
        if let Some(on) = stance.rests_on {
            for (index, side) in pose.sides.iter_mut().enumerate() {
                if index == on {
                    (side.hip_rad, side.knee_rad, side.spread_rad) = (0.0, 0.01, 0.06);
                } else {
                    (side.hip_rad, side.knee_rad, side.spread_rad) = (0.15, 0.29, 0.2);
                    side.foot_rad = -0.05;
                }
            }
            pose.rolls_rad += if on == 0 { 0.028 } else { -0.028 };
        }
        let held = |(shoulder, out, elbow, inside): Arm| {
            (shoulder, out + self.arms_out_rad, elbow, inside)
        };
        match stance.arms {
            Arms::Hanging => pose,
            Arms::InPockets => pose
                .with_arm(0, held(IN_POCKET))
                .with_arm(1, held(IN_POCKET)),
            Arms::InPocket => pose.with_arm(1, held(IN_POCKET)),
            Arms::OnHip => pose.with_arm(1, held(ON_HIP)),
            Arms::Crossed => pose.with_arm(0, CROSSED[0]).with_arm(1, CROSSED[1]),
            Arms::AtPhone => pose.with_arm(0, AT_PHONE),
            Arms::Behind => pose.with_arm(0, held(BEHIND)).with_arm(1, held(BEHIND)),
            Arms::AtStrap => pose.with_arm(1, AT_STRAP),
            Arms::AtChin => pose.with_arm(0, CROSSED[0]).with_arm(1, AT_CHIN),
        }
    }

    /// How far into a sway they are when others begin one, in radians, so that a crowd does not
    /// dance as one.
    pub(super) fn beat_rad(&self) -> f32 {
        share_of(self.number, 23) * TAU
    }

    /// Where they glance at a time, to the left and up, in radians.
    pub(super) fn glances(&self, seconds: f64, walks: bool) -> (f32, f32) {
        let begins_s = f64::from(share_of(self.number, 9)) * GLANCE_S;
        let slot = ((seconds + begins_s) / GLANCE_S) as u64;
        let pick = stirred(self.number ^ 0x2545_f491, slot);
        if pick % 5 < if walks { 3 } else { 2 } {
            return (0.0, if walks { -0.05 } else { 0.0 });
        }
        let of = |bits: u32| ((pick >> bits) % 1024) as f32 / 511.5 - 1.0;
        let share = if walks { GLANCES_WALKING } else { 1.0 };
        (
            of(16) * GLANCES_RAD.0 * share,
            (of(32) - 0.3) * GLANCES_RAD.1 * share,
        )
    }

    /// Whether their lids are down at a time.
    pub(super) fn blinks(&self, seconds: f64) -> bool {
        let (every_s, shut_s) = BLINKS_S;
        let slot = (seconds / every_s) as u64;
        let into_s = seconds - slot as f64 * every_s;
        let at_s = f64::from(share_of(self.number ^ 0x7f4a, slot)) * (every_s - shut_s);
        (at_s..at_s + shut_s).contains(&into_s)
    }

    /// Whether they greet somebody else whom they come upon, and if so whether they wave
    /// rather than nod.
    pub(super) fn greets(&self, other: u64) -> Option<bool> {
        let pick = stirred(self.number, other ^ 0x0bad_cafe);
        let waves = (pick >> 16).is_multiple_of(WAVES_ONE_IN);
        pick.is_multiple_of(GREETS_ONE_IN).then_some(waves)
    }
}

/// The right arm in a wave at a time in seconds.
pub(super) fn waving(pose: Pose, seconds: f64) -> Pose {
    waved(pose, (seconds * WAVES_PER_S).fract() as f32 * TAU)
}

/// The same, `turned` radians through one wave.
pub(super) fn waved(pose: Pose, turned: f32) -> Pose {
    let share = 0.5 - 0.5 * turned.cos();
    pose.with_arm(1, WAVE[0])
        .toward(&pose.with_arm(1, WAVE[1]), share)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn somebody(number: u64) -> Manner {
        Manner::of(number, &Looks::of(number))
    }

    #[test]
    fn nobody_stands_or_walks_quite_like_another() {
        let hands = Hands::default();
        let mut stances: Vec<Stance> = Vec::new();
        for number in 0..40 {
            let manner = somebody(number);
            let stance = manner.stance(100.0, hands);
            if !stances.contains(&stance) {
                stances.push(stance);
            }
            assert!((0.7..1.1).contains(&manner.long));
        }
        assert!(stances.len() > 10, "{}", stances.len());
        // The same person changes how they stand, but not all the time.
        let manner = somebody(3);
        let over = (0..600).map(|tenth| manner.stance(f64::from(tenth) * 0.1, hands));
        let over: Vec<Stance> = over.collect();
        let changes = over.windows(2).filter(|two| two[0] != two[1]).count();
        assert!((2..9).contains(&changes), "{changes}");
    }

    #[test]
    fn whoever_has_a_hand_full_or_talks_keeps_the_other_ways_to_themselves() {
        for number in 0..60 {
            let manner = somebody(number);
            for slot in 0..20 {
                let seconds = f64::from(slot) * 18.0;
                let carries = Hands {
                    carries: true,
                    ..Hands::default()
                };
                let arms = manner.stance(seconds, carries).arms;
                assert!(matches!(arms, Arms::Hanging | Arms::AtPhone), "{arms:?}");
                let own = Hands {
                    is_own: true,
                    ..Hands::default()
                };
                assert_ne!(manner.stance(seconds, own).arms, Arms::AtPhone);
            }
        }
    }

    #[test]
    fn eyes_blink_for_a_moment_now_and_then() {
        let manner = somebody(8);
        let shut = (0..6_000).filter(|frame| manner.blinks(f64::from(*frame) * 0.01));
        let shut = shut.count();
        assert!((150..330).contains(&shut), "{shut} of 6000");
    }
}
