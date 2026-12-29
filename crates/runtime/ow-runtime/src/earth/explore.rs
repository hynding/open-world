//! Exploring the world with a pointer: the globe is taken hold of and dragged, the
//! wheel comes nearer to what is under the pointer, and flights lead to places.
//!
//! What the pointer does that is not about the ground, such as looking round from
//! the street, is left to the [`FlyCamera`].

use crate::earth::pins::place_at;
use crate::earth::{CameraPose, FlyCamera};
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_platform::{InputEvent, Key, PointerButton, Viewport};
use ow_viewer::{Flight, dragged, orbited, zoomed};

/// Nearer to the ground than this, in metres, a held button looks round, as somebody
/// who stands there would.
const LOOKS_BELOW_M: f64 = 30.0;
/// The part of the height over the ground that is left after one line of the wheel.
const WHEEL_SHARE: f64 = 0.82;
/// How quickly the wheel is followed, in seconds. Less is more abrupt.
const WHEEL_EASES_S: f64 = 0.09;
/// The most lines of the wheel that are still to be followed, so that a wheel that
/// was spun does not go on for long.
const WHEEL_MOST_LINES: f64 = 14.0;
/// How far the view is led round a place for each logical pixel, in radians.
const ROUND_RAD_PER_PX: f64 = 0.005;
/// How quickly a globe that was let go while it moved comes to rest, in seconds.
const RESTS_S: f64 = 0.3;
/// Slower than this, in logical pixels a second, it rests.
const RESTS_BELOW_PX_S: f32 = 12.0;
/// How quickly the speed of the pointer is known, in seconds.
const SPEED_KNOWN_S: f64 = 0.06;
/// Two presses within this many seconds and logical pixels are a double click.
const DOUBLE_WITHIN_S: f64 = 0.4;
const DOUBLE_WITHIN_PX: f32 = 8.0;
/// The part of the way to a place that is left after a double click on it.
const DOUBLE_SHARE: f64 = 0.35;
/// The lowest and highest a wheel or a double click brings the camera, in metres
/// over the ground and over the ellipsoid.
const LOWEST_M: f64 = 2.0;
const HIGHEST_M: f64 = 40_000_000.0;

/// What a pressed button has hold of.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Hold {
    /// The ground under the pointer, which follows it.
    Ground(Geodetic),
    /// The place in the middle of the view, which the camera is led round.
    Round(Geodetic),
}

/// What the world looks like to a pointer in one frame.
pub struct Sight<'a> {
    /// The size of the window.
    pub viewport: Viewport,
    /// The height of the ground at a latitude and longitude in radians, in metres
    /// above the ellipsoid.
    pub ground_m: &'a dyn Fn(f64, f64) -> Option<f64>,
    /// Whether the view is a map seen from straight above, which stays that way.
    pub is_map: bool,
}

/// Follows the pointer over the world, and flies.
#[derive(Debug, Default)]
pub struct Explore {
    /// Where the pointer is, in logical pixels from the top left.
    pointer: Option<[f32; 2]>,
    /// How fast it moves, in logical pixels a second.
    speed: [f32; 2],
    hold: Option<Hold>,
    /// The ground that was let go while it moved, and where the pointer would be.
    glide: Option<(Geodetic, [f32; 2])>,
    /// Whether a key is held that has the first button do what the second does.
    is_second: bool,
    /// Lines of the wheel to be followed yet, and the place they lead to.
    wheel: f64,
    wheel_at: Option<Geodetic>,
    /// How long ago the last press was, in seconds, and where.
    pressed: Option<(f64, [f32; 2])>,
    flight: Option<(Flight, f64)>,
}

impl Explore {
    /// Whether the camera is on its way somewhere by itself.
    pub fn is_flying(&self) -> bool {
        self.flight.is_some()
    }

    /// Flies from where the camera is to another view. `ground_m` gives the height of
    /// the ground, as in [`Sight`].
    pub fn fly(
        &mut self,
        from: CameraPose,
        to: CameraPose,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        let under = |pose: &CameraPose| {
            ground_m(pose.position.latitude_rad, pose.position.longitude_rad).unwrap_or(0.0)
        };
        self.rest();
        self.flight = Some((Flight::between(from, to, (under(&from), under(&to))), 0.0));
    }

    /// Lets go of everything.
    pub fn rest(&mut self) {
        *self = Self {
            pointer: self.pointer,
            is_second: self.is_second,
            pressed: self.pressed,
            ..Self::default()
        };
    }

    /// Takes in the input of a frame and moves the camera by it. Gives back what of
    /// it is left for the camera itself.
    pub fn step(
        &mut self,
        input: &[InputEvent],
        elapsed_s: f64,
        camera: &mut FlyCamera,
        sight: &Sight<'_>,
    ) -> Vec<InputEvent> {
        let mut left = Vec::with_capacity(input.len());
        let mut moved = [0.0_f32; 2];
        if let Some((ago, _)) = &mut self.pressed {
            *ago += elapsed_s;
        }
        for event in input {
            let taken = match *event {
                InputEvent::PointerAt { x, y } => {
                    if let Some([from_x, from_y]) = self.pointer {
                        moved = [moved[0] + x - from_x, moved[1] + y - from_y];
                    }
                    self.pointer = Some([x, y]);
                    false
                }
                InputEvent::PointerButton { button, pressed } => {
                    self.press(button, pressed, camera, sight)
                }
                InputEvent::Scroll { dy, .. } => self.turn_wheel(f64::from(dy), camera, sight),
                InputEvent::Key { key, pressed } => {
                    if matches!(
                        key,
                        Key::ShiftLeft | Key::ShiftRight | Key::ControlLeft | Key::ControlRight
                    ) {
                        self.is_second = pressed;
                    } else if pressed {
                        self.rest();
                    }
                    false
                }
                InputEvent::Focus { focused: false } => {
                    self.rest();
                    self.is_second = false;
                    false
                }
                InputEvent::Pinch { .. } => {
                    self.rest();
                    false
                }
                _ => false,
            };
            if !taken {
                left.push(*event);
            }
        }
        self.follow(moved, elapsed_s, camera, sight);
        left
    }

    /// Takes a press or a release of a button. Returns whether it was for the globe.
    fn press(
        &mut self,
        button: PointerButton,
        pressed: bool,
        camera: &FlyCamera,
        sight: &Sight<'_>,
    ) -> bool {
        if !matches!(button, PointerButton::Primary | PointerButton::Secondary) {
            return false;
        }
        if !pressed {
            let fast = self.speed[0].hypot(self.speed[1]) > RESTS_BELOW_PX_S;
            return match self.hold.take() {
                Some(Hold::Ground(held)) => {
                    self.glide = self.pointer.filter(|_| fast).map(|at| (held, at));
                    true
                }
                Some(Hold::Round(_)) => true,
                None => false,
            };
        }
        let before = self.pressed;
        self.rest();
        let Some(at) = self.pointer else {
            return false;
        };
        self.pressed = Some((0.0, at));
        let pose = camera.pose();
        let is_second = button == PointerButton::Secondary || self.is_second;
        let round = is_second && !sight.is_map;
        let whole = sight.viewport.scale_factor.max(0.1);
        let middle = [sight.viewport.width_px, sight.viewport.height_px]
            .map(|side| side as f32 / whole / 2.0);
        let Some(held) = ground_under(if round { middle } else { at }, camera, sight) else {
            return false;
        };
        let under = (sight.ground_m)(pose.position.latitude_rad, pose.position.longitude_rad);
        if pose.position.height_m - under.unwrap_or(0.0) < LOOKS_BELOW_M {
            return false;
        }
        let is_double = before.is_some_and(|(ago, [x, y])| {
            ago < DOUBLE_WITHIN_S && (at[0] - x).hypot(at[1] - y) < DOUBLE_WITHIN_PX
        });
        if is_double && !is_second {
            self.pressed = None;
            if let Some(way) = way_through(at, camera, sight) {
                let to = zoomed(
                    &pose,
                    held,
                    way,
                    DOUBLE_SHARE,
                    (held.height_m + LOWEST_M, HIGHEST_M),
                );
                self.fly(pose, to, sight.ground_m);
            }
            return true;
        }
        self.hold = Some(if round {
            Hold::Round(held)
        } else {
            Hold::Ground(held)
        });
        true
    }

    /// Takes a turn of the wheel. Returns whether it was for the globe.
    fn turn_wheel(&mut self, lines: f64, camera: &FlyCamera, sight: &Sight<'_>) -> bool {
        let under = self
            .pointer
            .filter(|_| self.hold.is_none())
            .and_then(|at| ground_under(at, camera, sight));
        let Some(under) = under.filter(|_| lines.is_finite()) else {
            return false;
        };
        self.flight = None;
        self.glide = None;
        self.wheel = (self.wheel + lines).clamp(-WHEEL_MOST_LINES, WHEEL_MOST_LINES);
        self.wheel_at = Some(under);
        true
    }

    fn follow(
        &mut self,
        moved: [f32; 2],
        elapsed_s: f64,
        camera: &mut FlyCamera,
        sight: &Sight<'_>,
    ) {
        let elapsed_s = if elapsed_s.is_finite() {
            elapsed_s.clamp(0.0, 0.25)
        } else {
            0.0
        };
        // What was let go moves by itself, whatever the pointer does next.
        if elapsed_s > 0.0 && self.glide.is_none() {
            let known = (1.0 - (-elapsed_s / SPEED_KNOWN_S).exp()) as f32;
            for (speed, moved) in self.speed.iter_mut().zip(moved) {
                *speed += (moved / elapsed_s as f32 - *speed) * known;
            }
        }
        if let Some((flight, seconds)) = &mut self.flight {
            *seconds += elapsed_s;
            let pose = flight.pose_at(*seconds);
            if *seconds >= flight.seconds() {
                self.flight = None;
            }
            camera.set_pose(pose);
            return;
        }
        match self.hold {
            Some(Hold::Ground(held)) => {
                if let Some(at) = self.pointer.filter(|_| moved != [0.0, 0.0]) {
                    drag(held, at, camera, sight);
                }
            }
            Some(Hold::Round(held)) => {
                let [turn, tilt] = moved.map(|px| f64::from(px) * ROUND_RAD_PER_PX);
                if (turn, tilt) != (0.0, 0.0) {
                    camera.set_pose(orbited(&camera.pose(), held, turn, -tilt));
                }
            }
            None => {}
        }
        if let Some((held, at)) = &mut self.glide {
            let slower = (-elapsed_s / RESTS_S).exp() as f32;
            for (at, speed) in at.iter_mut().zip(&mut self.speed) {
                *at += *speed * elapsed_s as f32;
                *speed *= slower;
            }
            let is_held = drag(*held, *at, camera, sight);
            if !is_held || self.speed[0].hypot(self.speed[1]) < RESTS_BELOW_PX_S {
                self.glide = None;
            }
        }
        if let Some(held) = self.wheel_at {
            let now = self.wheel * (1.0 - (-elapsed_s / WHEEL_EASES_S).exp());
            self.wheel -= now;
            let pose = camera.pose();
            if let Some(way) = (held.to_ecef() - pose.position.to_ecef()).try_normalize() {
                let limits = (held.height_m + LOWEST_M, HIGHEST_M);
                camera.set_pose(zoomed(&pose, held, way, WHEEL_SHARE.powf(now), limits));
            }
            if self.wheel.abs() < 0.01 {
                self.wheel = 0.0;
                self.wheel_at = None;
            }
        }
    }
}

/// Moves the camera so that `held` comes to lie under a point of the screen, in logical
/// pixels. Returns whether there is ground there.
fn drag(held: Geodetic, at: [f32; 2], camera: &mut FlyCamera, sight: &Sight<'_>) -> bool {
    let pose = way_through(at, camera, sight).and_then(|way| dragged(&camera.pose(), held, way));
    if let Some(pose) = pose {
        camera.set_pose(pose);
    }
    pose.is_some()
}

fn ground_under(at: [f32; 2], camera: &FlyCamera, sight: &Sight<'_>) -> Option<Geodetic> {
    let view = camera.view(sight.viewport);
    place_at(at, &view, sight.viewport, sight.ground_m)
}

fn way_through(at: [f32; 2], camera: &FlyCamera, sight: &Sight<'_>) -> Option<DVec3> {
    super::pins::way_through(at, &camera.view(sight.viewport), sight.viewport)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::great_circle_distance_m;

    const FRAME_S: f64 = 1.0 / 60.0;
    const LEVEL: Sight<'static> = Sight {
        viewport: Viewport {
            width_px: 1_600,
            height_px: 1_200,
            scale_factor: 2.0,
        },
        ground_m: &|_, _| Some(50.0),
        is_map: false,
    };

    fn over_the_pier(height_m: f64, pitch_deg: f64) -> FlyCamera {
        FlyCamera::new(CameraPose::from_degrees(
            34.0086, -118.4986, height_m, 20.0, pitch_deg,
        ))
    }

    fn button(button: PointerButton, pressed: bool) -> InputEvent {
        InputEvent::PointerButton { button, pressed }
    }

    fn at(x: f32, y: f32) -> InputEvent {
        InputEvent::PointerAt { x, y }
    }

    #[test]
    fn the_ground_that_is_held_stays_under_the_pointer_and_glides_when_let_go() {
        for height_m in [500.0, 80_000.0, 15_000_000.0] {
            let mut camera = over_the_pier(height_m, -80.0);
            let mut explore = Explore::default();
            let left = explore.step(
                &[at(400.0, 300.0), button(PointerButton::Primary, true)],
                FRAME_S,
                &mut camera,
                &LEVEL,
            );
            assert_eq!(left.len(), 1, "the press is not the camera's");
            let held = ground_under([400.0, 300.0], &camera, &LEVEL).unwrap();
            for step in 1..=10 {
                let to = at(400.0 + 6.0 * step as f32, 300.0 - 4.0 * step as f32);
                explore.step(&[to], FRAME_S, &mut camera, &LEVEL);
            }
            let under = ground_under([460.0, 260.0], &camera, &LEVEL).unwrap();
            let off = great_circle_distance_m(held, under);
            assert!(off < height_m * 0.002, "{off} m off from {height_m} m");
            assert!((camera.pose().position.height_m - height_m).abs() < height_m * 1e-6);

            let before = camera.pose().position;
            explore.step(
                &[button(PointerButton::Primary, false)],
                FRAME_S,
                &mut camera,
                &LEVEL,
            );
            for _ in 0..200 {
                explore.step(&[], FRAME_S, &mut camera, &LEVEL);
            }
            let after = camera.pose().position;
            assert!(great_circle_distance_m(before, after) > height_m * 0.05);
            assert!(explore.glide.is_none(), "it comes to rest");
        }
    }

    #[test]
    fn the_wheel_comes_down_on_what_is_under_the_pointer() {
        let mut camera = over_the_pier(20_000.0, -85.0);
        let mut explore = Explore::default();
        explore.step(&[at(620.0, 180.0)], FRAME_S, &mut camera, &LEVEL);
        let wanted = ground_under([620.0, 180.0], &camera, &LEVEL).unwrap();
        for _ in 0..12 {
            let left = explore.step(
                &[InputEvent::Scroll { dx: 0.0, dy: 1.0 }],
                FRAME_S,
                &mut camera,
                &LEVEL,
            );
            assert!(left.is_empty());
        }
        for _ in 0..60 {
            explore.step(&[], FRAME_S, &mut camera, &LEVEL);
        }
        let height = camera.pose().position.height_m;
        assert!((1_500.0..2_500.0).contains(&height), "{height}");
        let under = ground_under([620.0, 180.0], &camera, &LEVEL).unwrap();
        assert!(great_circle_distance_m(wanted, under) < 40.0);
    }

    #[test]
    fn the_second_button_leads_round_the_place_in_the_middle() {
        let mut camera = over_the_pier(3_000.0, -40.0);
        let mut explore = Explore::default();
        let middle = ground_under([400.0, 300.0], &camera, &LEVEL).unwrap();
        let away = middle.to_ecef().distance(camera.eye());
        let heading = camera.pose().heading_rad;
        explore.step(
            &[
                at(100.0, 100.0),
                button(PointerButton::Secondary, true),
                at(200.0, 80.0),
            ],
            FRAME_S,
            &mut camera,
            &LEVEL,
        );
        assert!((camera.pose().heading_rad - heading - 0.5).abs() < 0.01);
        assert!((middle.to_ecef().distance(camera.eye()) - away).abs() < 1.0);
        let under = ground_under([400.0, 300.0], &camera, &LEVEL).unwrap();
        assert!(great_circle_distance_m(middle, under) < 5.0);
    }

    #[test]
    fn from_the_street_a_held_button_looks_round() {
        let mut camera = over_the_pier(52.0, -10.0);
        let mut explore = Explore::default();
        let input = [at(400.0, 500.0), button(PointerButton::Primary, true)];
        assert_eq!(explore.step(&input, FRAME_S, &mut camera, &LEVEL), input);
        // And so does one that points at the sky.
        let mut camera = over_the_pier(5_000.0, 0.0);
        let input = [at(400.0, 20.0), button(PointerButton::Primary, true)];
        assert_eq!(explore.step(&input, FRAME_S, &mut camera, &LEVEL), input);
    }

    #[test]
    fn two_quick_presses_fly_nearer_and_a_key_ends_a_flight() {
        let mut camera = over_the_pier(10_000.0, -85.0);
        let mut explore = Explore::default();
        for _ in 0..2 {
            explore.step(
                &[
                    at(300.0, 200.0),
                    button(PointerButton::Primary, true),
                    button(PointerButton::Primary, false),
                ],
                FRAME_S,
                &mut camera,
                &LEVEL,
            );
        }
        assert!(explore.is_flying());
        for _ in 0..600 {
            explore.step(&[], FRAME_S, &mut camera, &LEVEL);
        }
        assert!(!explore.is_flying());
        let height = camera.pose().position.height_m;
        assert!((3_000.0..4_000.0).contains(&height), "{height}");

        let far = CameraPose::from_degrees(48.86, 2.35, 5_000.0, 0.0, -60.0);
        explore.fly(camera.pose(), far, LEVEL.ground_m);
        explore.step(&[], FRAME_S, &mut camera, &LEVEL);
        assert!(explore.is_flying());
        let key = InputEvent::Key {
            key: Key::W,
            pressed: true,
        };
        explore.step(&[key], FRAME_S, &mut camera, &LEVEL);
        assert!(!explore.is_flying());
    }
}
