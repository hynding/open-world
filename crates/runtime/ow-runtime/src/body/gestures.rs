//! What people do with their arms for a moment when something happens near them, whether they
//! stand or go on.

use super::manner::waved;
use super::pose::{Arm, Pose};
use ow_session::StandIn;

/// Arms as they hold them: forward, out, elbow and in, in radians.
const BEFORE_FACE: Arm = (1.15, 0.35, 1.75, 0.2);
const OVER_HEAD: Arm = (2.45, 0.55, 2.05, 0.9);
const AT_MOUTH: Arm = (0.95, 0.1, 2.3, 0.62);
const UP: [Arm; 2] = [(2.75, 0.45, 0.25, 0.0), (2.5, 0.6, 0.9, 0.0)];
const CLAP: [Arm; 2] = [(0.8, 0.08, 1.35, 0.52), (0.8, 0.3, 1.25, 0.2)];
const AT_IT: Arm = (1.42, 0.06, 0.08, 0.0);

/// How many times a second somebody goes through a gesture that goes on and on.
pub(super) fn turns_per_s(kind: StandIn) -> Option<f32> {
    match kind {
        StandIn::Cheering => Some(1.9),
        StandIn::Clapping => Some(2.7),
        StandIn::Waving => Some(2.2),
        _ => None,
    }
}

impl Pose {
    /// The same with the arms of somebody who makes a gesture, `turns_rad` through it. `None`
    /// for what is no gesture.
    pub(crate) fn gesturing(self, kind: StandIn, turns_rad: f32) -> Option<Self> {
        let share = 0.5 - 0.5 * turns_rad.cos();
        let both = |arm: Arm| self.with_arm(0, arm).with_arm(1, arm);
        Some(match kind {
            StandIn::Startled => {
                let mut pose = both(BEFORE_FACE);
                // Back from it, with the knees a little bent.
                pose.leans_rad -= 0.16;
                for side in &mut pose.sides {
                    side.hip_rad += 0.14;
                    side.knee_rad += 0.3;
                }
                pose
            }
            StandIn::Covering => {
                let mut pose = both(OVER_HEAD);
                pose.leans_rad += 0.3;
                pose.face_rad.1 -= 0.25;
                pose
            }
            StandIn::Cheering => both(UP[0]).toward(&both(UP[1]), share),
            StandIn::Clapping => both(CLAP[0]).toward(&both(CLAP[1]), share),
            StandIn::Pointing => self.with_arm(1, AT_IT),
            StandIn::Gasping => {
                let mut pose = both(AT_MOUTH);
                pose.leans_rad -= 0.05;
                pose
            }
            StandIn::Waving => waved(self, turns_rad),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [StandIn; 7] = [
        StandIn::Startled,
        StandIn::Covering,
        StandIn::Cheering,
        StandIn::Clapping,
        StandIn::Pointing,
        StandIn::Gasping,
        StandIn::Waving,
    ];

    #[test]
    fn no_two_gestures_look_alike_and_those_that_go_on_move() {
        let stands = Pose::standing();
        let poses: Vec<Pose> = ALL
            .iter()
            .map(|kind| stands.gesturing(*kind, 0.0).unwrap())
            .collect();
        for (number, pose) in poses.iter().enumerate() {
            assert!(pose.apart_rad(&stands) > 0.5);
            for other in &poses[..number] {
                assert!(pose.apart_rad(other) > 0.2);
            }
            let later = stands.gesturing(ALL[number], 3.0).unwrap();
            let moves = later.apart_rad(pose) > 0.05;
            assert_eq!(
                moves,
                turns_per_s(ALL[number]).is_some(),
                "{:?}",
                ALL[number]
            );
        }
        assert!(stands.gesturing(StandIn::Person, 0.0).is_none());
    }
}
