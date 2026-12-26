//! A free camera that flies anywhere from orbit down to street level.

use crate::Steering;
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M, horizon_distance_m};
use ow_math::{DVec3, Transform, wrap_angle};
use ow_port_platform::{InputEvent, Key, PointerButton, Viewport};
use ow_port_render::{CameraDesc, Projection};
use ow_world::View;
use std::collections::HashSet;
use std::f64::consts::FRAC_PI_2;

/// The full vertical field of view, in radians.
const FOV_Y_RAD: f64 = 0.96;
/// The closest the camera comes to the ground, in metres: about eye height.
const MIN_CLEARANCE_M: f64 = 1.7;
/// The greatest height above the ellipsoid, in metres: far enough to see the
/// whole globe with room around it.
const MAX_HEIGHT_M: f64 = 40_000_000.0;
/// The steepest the camera looks up or down, in radians.
const MAX_PITCH_RAD: f64 = 1.553;
/// Speed as a multiple of the height above the ground, per second, so the
/// ground passes at the same apparent rate at every height.
const SPEED_PER_HEIGHT_PER_SECOND: f64 = 0.9;
/// The slowest the camera flies, in metres per second: a brisk walk.
const MIN_SPEED_M_PER_S: f64 = 3.0;
/// The fastest the camera flies, in metres per second.
const MAX_SPEED_M_PER_S: f64 = 4_000_000.0;
/// How much faster the camera flies while a shift key is held.
const BOOST: f64 = 5.0;
/// How far the view turns per logical pixel of pointer movement, in radians.
const LOOK_RAD_PER_PIXEL: f64 = 0.0028;
/// How fast the arrow keys turn the view, in radians per second.
const KEY_TURN_RAD_PER_S: f64 = 1.1;
/// The fraction of the height above the ground kept per scrolled line.
const SCROLL_HEIGHT_FACTOR: f64 = 0.88;
/// The near plane as a fraction of the height above the ground.
const NEAR_PER_HEIGHT: f64 = 0.02;
/// The closest near plane, in metres.
const MIN_NEAR_M: f64 = 0.3;
/// The farthest near plane, in metres.
const MAX_NEAR_M: f64 = 100_000.0;
/// The height in metres of the tallest ground that can stand beyond the
/// horizon and still be seen: a little more than Everest.
const TALLEST_GROUND_M: f64 = 9_000.0;
/// Extra far-plane distance as a fraction, so nothing is cut at the limit.
const FAR_MARGIN: f64 = 1.1;

/// Where a camera is and which way it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraPose {
    /// The position; the height is above the ellipsoid, in metres.
    pub position: Geodetic,
    /// The compass direction looked along, in radians clockwise from north.
    pub heading_rad: f64,
    /// The angle above the horizon, in radians. Negative looks down.
    pub pitch_rad: f64,
}

impl CameraPose {
    /// A pose from degrees and metres.
    pub fn from_degrees(
        latitude_deg: f64,
        longitude_deg: f64,
        height_m: f64,
        heading_deg: f64,
        pitch_deg: f64,
    ) -> Self {
        Self {
            position: Geodetic::from_degrees(latitude_deg, longitude_deg, height_m),
            heading_rad: heading_deg.to_radians(),
            pitch_rad: pitch_deg.to_radians(),
        }
    }
}

/// A camera flown with the keyboard and pointer.
///
/// W and S fly along the view, A and D sideways, E or Space up and Q or
/// Control down. Holding a pointer button and moving it looks around, as do
/// the arrow keys. The wheel changes height. Shift flies faster. Speed
/// grows with height, so the same keys cross a street or a continent.
#[derive(Debug, Clone)]
pub struct FlyCamera {
    pose: CameraPose,
    held: HashSet<Key>,
    looking: bool,
    scroll_lines: f64,
    /// How many times higher over the ground a pinch asks to be.
    pinched: f64,
    /// What sticks and drags ask for in the step to come.
    steering: Steering,
    near_cap_m: Option<f64>,
    /// How much it sees from top to bottom and how far it leans to the
    /// right, in radians.
    lens: (f64, f64),
}

impl FlyCamera {
    /// A camera at `pose`.
    pub fn new(pose: CameraPose) -> Self {
        let mut camera = Self {
            pose,
            held: HashSet::new(),
            looking: false,
            scroll_lines: 0.0,
            pinched: 1.0,
            steering: Steering::default(),
            near_cap_m: None,
            lens: (FOV_Y_RAD, 0.0),
        };
        camera.set_pose(pose);
        camera
    }

    /// Where the camera is and which way it looks.
    pub fn pose(&self) -> CameraPose {
        self.pose
    }

    /// Moves the camera. Values out of range are brought into range.
    pub fn set_pose(&mut self, pose: CameraPose) {
        let finite = |value: f64, fallback: f64| if value.is_finite() { value } else { fallback };
        self.pose = CameraPose {
            position: Geodetic::new(
                finite(pose.position.latitude_rad, 0.0).clamp(-FRAC_PI_2, FRAC_PI_2),
                wrap_angle(finite(pose.position.longitude_rad, 0.0)),
                finite(pose.position.height_m, MAX_HEIGHT_M).min(MAX_HEIGHT_M),
            ),
            heading_rad: wrap_angle(finite(pose.heading_rad, 0.0)),
            pitch_rad: finite(pose.pitch_rad, 0.0).clamp(-MAX_PITCH_RAD, MAX_PITCH_RAD),
        };
    }

    /// Sets another lens than the usual one, as how much is seen from top to
    /// bottom and how far the camera leans to the right, both in radians, or
    /// the usual one again.
    pub fn set_lens(&mut self, lens: Option<(f64, f64)>) {
        self.lens = lens
            .filter(|(seen, lean)| *seen > 0.0 && *seen < 3.0 && lean.is_finite())
            .unwrap_or((FOV_Y_RAD, 0.0));
    }

    /// Keeps the near plane no farther than `cap_m` metres, however high
    /// the camera is, so that something followed closely is not cut away.
    /// `None` lets the near plane grow with height again.
    pub fn set_near_cap(&mut self, cap_m: Option<f64>) {
        self.near_cap_m = cap_m.filter(|cap| cap.is_finite() && *cap > 0.0);
    }

    /// True while a pointer button is held to look around, when the pointer
    /// should be captured.
    pub fn is_looking(&self) -> bool {
        self.looking
    }

    /// The camera position in Earth-centred metres.
    pub fn eye(&self) -> DVec3 {
        self.pose.position.to_ecef()
    }

    /// The local frame at the camera, and the unit view direction in
    /// Earth-centred axes.
    fn frame_and_forward(&self) -> (LocalFrame, DVec3) {
        let frame = LocalFrame::at(self.pose.position);
        let (heading, pitch) = (self.pose.heading_rad, self.pose.pitch_rad);
        // East is +X, up is +Y and north is -Z in the local frame.
        let local = DVec3::new(
            heading.sin() * pitch.cos(),
            pitch.sin(),
            -heading.cos() * pitch.cos(),
        );
        (frame, frame.direction_to_world(local))
    }

    /// Takes in the input since the previous frame.
    pub fn apply_input(&mut self, input: &[InputEvent]) {
        for event in input {
            match *event {
                InputEvent::Key { key, pressed: true } => {
                    self.held.insert(key);
                }
                InputEvent::Key {
                    key,
                    pressed: false,
                } => {
                    self.held.remove(&key);
                }
                InputEvent::PointerButton {
                    button: PointerButton::Primary | PointerButton::Secondary,
                    pressed,
                } => self.looking = pressed,
                InputEvent::PointerMoved { dx, dy } if self.looking => {
                    self.pose.heading_rad += f64::from(dx) * LOOK_RAD_PER_PIXEL;
                    self.pose.pitch_rad -= f64::from(dy) * LOOK_RAD_PER_PIXEL;
                }
                InputEvent::Scroll { dy, .. } => self.scroll_lines += f64::from(dy),
                InputEvent::Pinch { scale } if scale.is_finite() && scale > 0.0 => {
                    self.pinched /= f64::from(scale);
                }
                InputEvent::Focus { focused: false } => {
                    self.held.clear();
                    self.looking = false;
                }
                _ => {}
            }
        }
    }

    /// Tells the camera what sticks and drags ask for in the step that comes
    /// next.
    pub fn steer(&mut self, steering: Steering) {
        self.steering = steering;
    }

    fn axis(&self, positive: &[Key], negative: &[Key]) -> f64 {
        let any = |keys: &[Key]| keys.iter().any(|key| self.held.contains(key));
        f64::from(u8::from(any(positive))) - f64::from(u8::from(any(negative)))
    }

    /// Flies for `elapsed_seconds`. `ground_height_m` is the height of the
    /// ground under the camera above the ellipsoid, when it is known; the
    /// camera never goes below it.
    pub fn advance(&mut self, elapsed_seconds: f64, ground_height_m: Option<f64>) {
        let ground = ground_height_m.filter(|h| h.is_finite()).unwrap_or(0.0);
        let seconds = if elapsed_seconds.is_finite() {
            elapsed_seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let steering = std::mem::take(&mut self.steering);
        self.pose.heading_rad += steering.turn_rad;
        self.pose.pitch_rad += steering.tilt_rad;
        let turn = self.axis(&[Key::ArrowRight], &[Key::ArrowLeft]);
        let tilt = self.axis(&[Key::ArrowUp], &[Key::ArrowDown]);
        self.pose.heading_rad += turn * KEY_TURN_RAD_PER_S * seconds;
        self.pose.pitch_rad += tilt * KEY_TURN_RAD_PER_S * seconds;

        let above = (self.pose.position.height_m - ground).max(MIN_CLEARANCE_M);
        let boost = if self.held.contains(&Key::ShiftLeft) || self.held.contains(&Key::ShiftRight) {
            BOOST
        } else {
            1.0
        };
        let speed = (above * SPEED_PER_HEIGHT_PER_SECOND)
            .clamp(MIN_SPEED_M_PER_S, MAX_SPEED_M_PER_S)
            * boost;
        let along = self.axis(&[Key::W], &[Key::S]) + f64::from(steering.forward);
        let across = self.axis(&[Key::D], &[Key::A]) + f64::from(steering.right);
        let rise = self.axis(&[Key::E, Key::Space], &[Key::Q, Key::ControlLeft])
            + f64::from(steering.rise);
        let (frame, forward) = self.frame_and_forward();
        let right = forward
            .cross(frame.up)
            .try_normalize()
            .unwrap_or(frame.east);
        let step = (forward * along + right * across + frame.up * rise) * (speed * seconds);
        // The ground is pulled along under a finger, as far as it would go
        // looking straight down.
        let (pulled_x, pulled_y) = steering.pulled;
        let seen_m = 2.0 * above * (FOV_Y_RAD * 0.5).tan();
        let ahead = right.cross(frame.up) * -1.0;
        let pull = (ahead * f64::from(pulled_y) - right * f64::from(pulled_x)) * seen_m;
        let mut position = Geodetic::from_ecef(self.eye() + step + pull);
        if steering.pulled != (0.0, 0.0) {
            // Along the ground, not off it where the globe curves away.
            position.height_m = Geodetic::from_ecef(self.eye() + step).height_m;
        }
        if self.pinched != 1.0 {
            let above = (position.height_m - ground).max(MIN_CLEARANCE_M);
            position.height_m = ground + above * self.pinched;
            self.pinched = 1.0;
        }
        if self.scroll_lines != 0.0 {
            let above = (position.height_m - ground).max(MIN_CLEARANCE_M);
            position.height_m = ground + above * SCROLL_HEIGHT_FACTOR.powf(self.scroll_lines);
            self.scroll_lines = 0.0;
        }
        position.height_m = position.height_m.max(ground + MIN_CLEARANCE_M);
        self.set_pose(CameraPose {
            position,
            ..self.pose
        });
    }

    /// Lifts the camera to stay clear of ground at `ground_height_m` above
    /// the ellipsoid.
    pub fn keep_above(&mut self, ground_height_m: f64) {
        if ground_height_m.is_finite() {
            self.pose.position.height_m = self
                .pose
                .position
                .height_m
                .max(ground_height_m + MIN_CLEARANCE_M);
        }
    }

    /// The view for choosing which tiles to draw.
    pub fn view(&self, viewport: Viewport) -> View {
        let (frame, forward) = self.frame_and_forward();
        View {
            position: self.eye(),
            forward,
            up: frame.up,
            fov_y_rad: self.lens.0,
            aspect_ratio: f64::from(viewport.aspect_ratio()),
            viewport_height_px: f64::from(viewport.height_px.max(1)),
        }
    }

    /// How far off things are drawn, in metres: far enough to reach ground
    /// standing just beyond the horizon, or the far side of the globe's edge when
    /// seen from space.
    pub fn far_m(&self) -> f64 {
        let height = self.pose.position.height_m;
        ((horizon_distance_m(height.max(0.0)) + horizon_distance_m(TALLEST_GROUND_M)) * FAR_MARGIN)
            .min((height + 2.0 * MEAN_RADIUS_M) * FAR_MARGIN)
    }

    /// The camera for the renderer. `ground_height_m` is the height of the
    /// ground under the camera, when known; it sets how close the near plane
    /// can safely be. `exposure_ev100` is the exposure for the light.
    pub fn camera_desc(&self, ground_height_m: Option<f64>, exposure_ev100: f32) -> CameraDesc {
        let (frame, forward) = self.frame_and_forward();
        let eye = self.eye();
        let height = self.pose.position.height_m;
        let above = (height - ground_height_m.unwrap_or(0.0)).max(MIN_CLEARANCE_M);
        let near = (above * NEAR_PER_HEIGHT)
            .clamp(MIN_NEAR_M, MAX_NEAR_M)
            .min(self.near_cap_m.unwrap_or(MAX_NEAR_M));
        let far = self.far_m();
        let right = forward
            .cross(frame.up)
            .try_normalize()
            .unwrap_or(frame.east);
        let (sin, cos) = self.lens.1.sin_cos();
        let up = right.cross(forward) * cos + right * sin;
        CameraDesc {
            transform: Transform::from_translation(eye)
                .looking_at(eye + forward * near.max(1.0) * 1_000.0, up.as_vec3()),
            projection: Projection::Perspective {
                fov_y_rad: self.lens.0 as f32,
                near_m: near as f32,
                far_m: far as f32,
            },
            exposure_ev100,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::great_circle_distance_m;

    fn key(key: Key, pressed: bool) -> InputEvent {
        InputEvent::Key { key, pressed }
    }

    fn pier(height_m: f64) -> CameraPose {
        CameraPose::from_degrees(34.0086, -118.4986, height_m, 0.0, 0.0)
    }

    #[test]
    fn a_finger_pulls_the_ground_and_a_pinch_comes_down() {
        let mut camera =
            FlyCamera::new(CameraPose::from_degrees(34.0, -118.5, 1_000.0, 0.0, -80.0));
        // Pulled down the screen, what is farther north comes into view;
        // pulled to the right, what is farther west.
        camera.steer(Steering {
            pulled: (0.1, 0.1),
            ..Steering::default()
        });
        camera.advance(0.016, None);
        let at = camera.pose().position;
        assert!(at.latitude_rad > 34.0_f64.to_radians());
        assert!(at.longitude_rad < -118.5_f64.to_radians());
        assert!((at.height_m - 1_000.0).abs() < 1.0);
        camera.apply_input(&[InputEvent::Pinch { scale: 2.0 }]);
        camera.advance(0.016, None);
        assert!((camera.pose().position.height_m - 500.0).abs() < 1.0);
        // A stick flies it, and what it asked for is used once.
        camera.steer(Steering {
            forward: 1.0,
            turn_rad: 0.2,
            ..Steering::default()
        });
        camera.advance(0.1, None);
        assert!((camera.pose().heading_rad - 0.2).abs() < 1e-9);
        let still = camera.pose();
        camera.advance(0.1, None);
        assert!(camera.eye().distance(still.position.to_ecef()) < 1e-6);
    }

    #[test]
    fn flying_forward_while_facing_north_moves_north() {
        let mut camera = FlyCamera::new(pier(100.0));
        camera.apply_input(&[key(Key::W, true)]);
        for _ in 0..60 {
            camera.advance(1.0 / 60.0, Some(0.0));
        }
        let moved = camera.pose().position;
        assert!(moved.latitude_rad > pier(0.0).position.latitude_rad);
        assert!((moved.longitude_deg() + 118.4986).abs() < 1e-6);
        let travelled = great_circle_distance_m(pier(0.0).position, moved);
        assert!((80.0..100.0).contains(&travelled), "{travelled}");
        // Level flight holds its height to within the curve of the Earth.
        assert!((moved.height_m - 100.0).abs() < 0.01);
    }

    #[test]
    fn speed_grows_with_height() {
        let distance = |height: f64| {
            let mut camera = FlyCamera::new(pier(height));
            camera.apply_input(&[key(Key::D, true)]);
            camera.advance(0.1, Some(0.0));
            great_circle_distance_m(pier(0.0).position, camera.pose().position)
        };
        assert!(distance(100_000.0) > distance(100.0) * 500.0);
    }

    #[test]
    fn the_camera_stays_above_the_ground_and_below_the_ceiling() {
        let mut camera = FlyCamera::new(pier(50.0));
        camera.apply_input(&[key(Key::Q, true)]);
        for _ in 0..600 {
            camera.advance(0.05, Some(30.0));
        }
        assert!((camera.pose().position.height_m - (30.0 + MIN_CLEARANCE_M)).abs() < 1e-6);
        camera.apply_input(&[
            key(Key::Q, false),
            key(Key::E, true),
            key(Key::ShiftLeft, true),
        ]);
        for _ in 0..2_000 {
            camera.advance(0.25, Some(30.0));
        }
        assert!(camera.pose().position.height_m <= MAX_HEIGHT_M);
        assert!(camera.pose().position.height_m > 1_000_000.0);
    }

    #[test]
    fn the_pointer_looks_only_while_a_button_is_held() {
        let mut camera = FlyCamera::new(pier(100.0));
        camera.apply_input(&[InputEvent::PointerMoved { dx: 100.0, dy: 0.0 }]);
        assert_eq!(camera.pose().heading_rad, 0.0);
        camera.apply_input(&[
            InputEvent::PointerButton {
                button: PointerButton::Secondary,
                pressed: true,
            },
            InputEvent::PointerMoved {
                dx: 100.0,
                dy: 50.0,
            },
        ]);
        assert!(camera.is_looking());
        camera.advance(0.0, None);
        assert!((camera.pose().heading_rad - 0.28).abs() < 1e-6);
        assert!((camera.pose().pitch_rad + 0.14).abs() < 1e-6);
        camera.apply_input(&[InputEvent::Focus { focused: false }]);
        assert!(!camera.is_looking());
    }

    #[test]
    fn scrolling_changes_height_in_proportion() {
        let mut camera = FlyCamera::new(pier(1_000.0));
        camera.apply_input(&[InputEvent::Scroll { dx: 0.0, dy: 1.0 }]);
        camera.advance(0.016, Some(0.0));
        assert!((camera.pose().position.height_m - 880.0).abs() < 1e-6);
    }

    #[test]
    fn the_view_looks_where_the_pose_says_and_planes_follow_height() {
        let mut camera = FlyCamera::new(pier(1_000.0));
        camera.set_pose(CameraPose {
            pitch_rad: -FRAC_PI_2,
            ..pier(1_000.0)
        });
        let view = camera.view(Viewport::default());
        let down = view.position.try_normalize().unwrap() * -1.0;
        assert!(view.forward.dot(down) > 0.999);
        let Projection::Perspective { near_m, far_m, .. } =
            camera.camera_desc(Some(0.0), 15.0).projection;
        assert!((near_m - 20.0).abs() < 1e-3);
        assert!(far_m > 400_000.0);
        let orbit = FlyCamera::new(pier(20_000_000.0));
        let Projection::Perspective { near_m, far_m, .. } =
            orbit.camera_desc(None, 15.0).projection;
        assert!(near_m >= 100_000.0 && far_m > 25_000_000.0);
        // Following something close, the near plane stays close at any height.
        camera.set_near_cap(Some(0.5));
        let Projection::Perspective { near_m, .. } = camera.camera_desc(Some(0.0), 15.0).projection;
        assert!((near_m - 0.5).abs() < 1e-6);
    }
}
