//! The cameras that follow a character or a vehicle.

use crate::Surroundings;
use ow_math::DVec3;

/// The steepest the camera looks down or up, in radians.
const PITCH_LIMIT_RAD: f64 = 1.45;
/// The nearest and farthest the third-person camera sits, in metres.
const DISTANCE_RANGE_M: (f64, f64) = (1.5, 40.0);
/// How far the camera stays above the ground, in metres.
const GROUND_CLEARANCE_M: f64 = 0.3;
/// How far above the point it follows the third-person camera aims, in metres.
const SHOULDER_LIFT_M: f64 = 0.25;

/// Where the camera sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CameraKind {
    /// Behind and above, looking past what it follows.
    ThirdPerson,
    /// At the eyes.
    FirstPerson,
    /// Beside the way of a vehicle, filming it as it goes by. The rig sits
    /// behind it, for when there is nowhere to stand.
    Film,
}

/// A camera that follows a point and is turned by the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraRig {
    /// Where the camera sits.
    pub kind: CameraKind,
    /// The compass direction it looks, in radians clockwise from north.
    pub heading_rad: f64,
    /// How far it looks up (positive) or down, in radians.
    pub pitch_rad: f64,
    /// How far behind the point it follows the third-person camera sits, in metres.
    pub distance_m: f64,
}

/// Where a camera is and where it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigView {
    /// The camera's position in metres.
    pub eye: DVec3,
    /// The unit direction it looks.
    pub forward: DVec3,
}

impl CameraRig {
    /// A third-person camera looking along a heading, slightly down.
    pub fn new(heading_rad: f64) -> Self {
        Self {
            kind: CameraKind::ThirdPerson,
            heading_rad,
            pitch_rad: -0.22,
            distance_m: 4.5,
        }
    }

    /// Turns the camera right (positive) and up (positive), in radians.
    pub fn look(&mut self, right_rad: f64, up_rad: f64) {
        if right_rad.is_finite() {
            self.heading_rad = ow_math::wrap_angle(self.heading_rad + right_rad);
        }
        if up_rad.is_finite() {
            self.pitch_rad = (self.pitch_rad + up_rad).clamp(-PITCH_LIMIT_RAD, PITCH_LIMIT_RAD);
        }
    }

    /// Moves the third-person camera nearer (a factor below 1) or farther.
    pub fn zoom(&mut self, factor: f64) {
        if factor.is_finite() && factor > 0.0 {
            self.distance_m =
                (self.distance_m * factor).clamp(DISTANCE_RANGE_M.0, DISTANCE_RANGE_M.1);
        }
    }

    /// Goes on to the next kind. Only a vehicle is filmed.
    pub fn toggle(&mut self, in_vehicle: bool) {
        self.kind = match self.kind {
            CameraKind::ThirdPerson => CameraKind::FirstPerson,
            CameraKind::FirstPerson if in_vehicle => CameraKind::Film,
            CameraKind::FirstPerson | CameraKind::Film => CameraKind::ThirdPerson,
        };
    }

    /// The unit direction the camera looks.
    pub fn forward(&self) -> DVec3 {
        let level = self.pitch_rad.cos();
        DVec3::new(
            self.heading_rad.sin() * level,
            self.pitch_rad.sin(),
            -self.heading_rad.cos() * level,
        )
    }

    /// Where the camera is when following `focus` (a character's eyes, or
    /// the middle of a vehicle), kept above the ground.
    pub fn view(&self, focus: DVec3, world: &dyn Surroundings) -> RigView {
        let forward = self.forward();
        let mut eye = match self.kind {
            CameraKind::FirstPerson => focus,
            CameraKind::ThirdPerson | CameraKind::Film => {
                focus + DVec3::new(0.0, SHOULDER_LIFT_M, 0.0) - forward * self.distance_m
            }
        };
        if self.kind != CameraKind::FirstPerson
            && let Some(ground) = world.ground(eye.x, eye.z, focus.y + self.distance_m)
        {
            eye.y = eye.y.max(ground.height_m + GROUND_CLEARANCE_M);
        }
        RigView { eye, forward }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Blocked, Ground};
    use ow_math::Vec3;

    struct Hill;

    impl Surroundings for Hill {
        fn ground(&self, _east_m: f64, south_m: f64, _below_m: f64) -> Option<Ground> {
            // Level, with a bank rising to the south.
            Some(Ground {
                height_m: if south_m > 2.0 { 5.0 } else { 0.0 },
                normal: Vec3::Y,
            })
        }
        fn water_m(&self, _east_m: f64, _south_m: f64) -> Option<f64> {
            None
        }
        fn sweep(&self, _feet: DVec3, _motion: DVec3) -> Option<Blocked> {
            None
        }
    }

    #[test]
    fn third_person_sits_behind_and_looks_past_the_focus() {
        let rig = CameraRig::new(0.0);
        let focus = DVec3::new(0.0, 1.7, -30.0);
        let view = rig.view(focus, &Hill);
        assert!(
            view.eye.z > focus.z + 4.0,
            "behind means south when facing north"
        );
        assert!(view.eye.y > focus.y);
        assert!((view.forward.length() - 1.0).abs() < 1e-12);
        assert!(view.forward.z < -0.9);
    }

    #[test]
    fn the_camera_stays_above_the_ground_behind_it() {
        let rig = CameraRig::new(0.0);
        // The focus is just north of the bank; the camera would be inside it.
        let view = rig.view(DVec3::new(0.0, 1.7, 0.0), &Hill);
        assert!(view.eye.y >= 5.0 + GROUND_CLEARANCE_M);
    }

    #[test]
    fn first_person_is_at_the_eyes_and_looking_is_limited() {
        let mut rig = CameraRig::new(1.0);
        rig.toggle(false);
        let focus = DVec3::new(3.0, 1.7, 4.0);
        assert_eq!(rig.view(focus, &Hill).eye, focus);
        rig.look(0.0, 10.0);
        assert_eq!(rig.pitch_rad, PITCH_LIMIT_RAD);
        rig.look(f64::NAN, f64::NAN);
        assert_eq!(rig.heading_rad, 1.0);
        rig.zoom(0.0001);
        assert_eq!(rig.distance_m, DISTANCE_RANGE_M.0);
        rig.toggle(false);
        assert_eq!(rig.kind, CameraKind::ThirdPerson);
        // In a vehicle it is filmed from outside as well.
        rig.toggle(true);
        rig.toggle(true);
        assert_eq!(rig.kind, CameraKind::Film);
        assert!(rig.view(focus, &Hill).eye.y > focus.y);
        rig.toggle(true);
        assert_eq!(rig.kind, CameraKind::ThirdPerson);
    }
}
