//! Photo mode: a camera the player takes in hand while the world waits.
//!
//! The camera starts where the view is and moves by itself, near whoever is
//! being played. Its lens can be drawn closer or wider, it can lean, let more
//! or less light in, and see the place at another hour. A picture shows the
//! scene without the interface, apart from the credits the map asks for.
//!
//! The camera of the player's phone is the same with the phone in the hand: it goes where they
//! go, looks at what they look at or back at them, and the world goes on.

use super::CameraPose;
use crate::play::films::shot::Blur;
use crate::play::text_width_px;
use crate::{Device, KeyMap, Steering};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, wrap_angle};
use ow_port_platform::{InputEvent, Key};
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use std::collections::HashSet;

/// How far from the player the camera may go, in metres.
const REACH_M: f64 = 60.0;
/// How fast it moves, in metres per second, and how many times faster with
/// Shift held.
const SPEED_M_S: f64 = 3.0;
const FASTER: f64 = 4.0;
/// How near the ground it may come, in metres.
const LEAST_HEIGHT_M: f64 = 0.4;
/// How far the view turns for a pixel the pointer moves with the widest usual
/// lens, in radians. A long lens turns as much slower as it sees less.
const LOOK_RAD_PER_PX: f64 = 0.0028;
/// How fast the arrow keys turn it, in radians per second.
const KEY_TURN_RAD_S: f64 = 0.9;
/// How far up and down it looks, in radians.
const MOST_PITCH_RAD: f64 = 1.55;
/// The lens it starts with, the longest and the widest, as how much is seen
/// from top to bottom, in radians.
const USUAL_LENS_RAD: f64 = 0.96;
const LONGEST_LENS_RAD: f64 = 0.09;
const WIDEST_LENS_RAD: f64 = 1.92;
/// How much of what is seen is left after a second of drawing closer.
const CLOSER_PER_S: f64 = 0.45;
/// The same after one line of a wheel.
const CLOSER_PER_LINE: f64 = 0.92;
/// How fast it leans, in radians per second, and how far.
const LEAN_RAD_S: f64 = 0.5;
const MOST_LEAN_RAD: f64 = 1.6;
/// How fast it lets more or less light in, in stops per second, and the most
/// it does either way.
const STOPS_PER_S: f64 = 1.5;
const MOST_STOPS: f64 = 5.0;
/// How fast it moves the hour, in hours per second.
const HOURS_PER_S: f64 = 1.5;
/// How many frames the interface is away for a picture, and at how many left
/// the picture is taken.
const AWAY_FRAMES: u32 = 5;
const TAKEN_AT: u32 = 3;
/// How long the words after a picture stay, in seconds.
const SAID_S: f64 = 4.0;
/// The size of its words, and their distance from the bottom edge, in logical
/// pixels.
const WORDS_PX: f32 = 16.0;
const WORDS_UP_PX: f32 = 52.0;
const WORDS_IN_PX: f32 = 16.0;
/// How far from their eyes somebody holds the phone who takes a picture of themselves, in
/// metres, and how far round their face it goes, in radians.
const ARM_M: f64 = 1.05;
const ROUND_FACE_RAD: f64 = 1.1;
/// The lens of such a picture.
const SELF_LENS_RAD: f64 = 1.0;

/// The camera of photo mode.
#[derive(Debug, Clone)]
pub(super) struct Photo {
    pub(super) pose: CameraPose,
    /// How much is seen from top to bottom, in radians.
    pub(super) lens_rad: f64,
    /// How far it leans to the right, in radians.
    pub(super) lean_rad: f64,
    /// How many stops more light it lets in than the eye would.
    pub(super) stops: f64,
    /// How many hours later than now the sky is.
    pub(super) hours: f64,
    held: HashSet<Key>,
    looking: bool,
    /// Frames until the interface is back after a picture.
    away: u32,
    /// Whether the words are put away.
    quiet: bool,
    /// What came of the last picture, and for how many more seconds it is
    /// said.
    said: (String, f64),
    /// How much of what is not in the middle is blurred.
    pub(super) blur: Blur,
    /// Whether it is the player's phone, and if so, whether it looks back at them.
    hand: Option<bool>,
}

/// What a frame of photo mode asks of the viewer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    /// Nothing.
    Nothing,
    /// To take the picture that is drawn next.
    Picture,
    /// To go back to playing.
    Leave,
}

impl Photo {
    /// A camera that starts at the view the player has.
    pub(super) fn from_view(pose: CameraPose) -> Self {
        Self {
            pose,
            lens_rad: USUAL_LENS_RAD,
            lean_rad: 0.0,
            stops: 0.0,
            hours: 0.0,
            held: HashSet::new(),
            looking: false,
            away: 0,
            quiet: false,
            said: (String::new(), 0.0),
            blur: Blur::None,
            hand: None,
        }
    }

    /// The player's phone in their hand, which looks where they look, or at them with `front`.
    pub(super) fn in_hand(pose: CameraPose, front: bool) -> Self {
        let mut photo = Self {
            hand: Some(false),
            ..Self::from_view(pose)
        };
        photo.pose.pitch_rad = 0.0;
        if front {
            photo.turn_phone();
        }
        photo
    }

    /// Whether it is the phone in the player's hand.
    pub(super) fn is_in_hand(&self) -> bool {
        self.hand.is_some()
    }

    /// Whether it looks at the player who holds it.
    pub(super) fn is_of_self(&self) -> bool {
        self.hand == Some(true)
    }

    fn turn_phone(&mut self) {
        let front = !self.is_of_self();
        self.hand = Some(front);
        self.pose.heading_rad = wrap_angle(self.pose.heading_rad + std::f64::consts::PI);
        self.pose.pitch_rad = -self.pose.pitch_rad;
        self.lens_rad = if front { SELF_LENS_RAD } else { USUAL_LENS_RAD };
    }

    /// Holds the phone where the player's eyes are, or at arm's length before the face of
    /// somebody who faces `faces_rad`, a compass heading.
    pub(super) fn hold(&mut self, eyes: Geodetic, faces_rad: f64) {
        self.pose.position = eyes;
        if !self.is_of_self() {
            return;
        }
        let back_rad = faces_rad + std::f64::consts::PI;
        let off = wrap_angle(self.pose.heading_rad - back_rad);
        self.pose.heading_rad = wrap_angle(back_rad + off.clamp(-ROUND_FACE_RAD, ROUND_FACE_RAD));
        self.pose.pitch_rad = self.pose.pitch_rad.clamp(-0.7, 0.5);
        let (sin, cos) = self.pose.heading_rad.sin_cos();
        let (rise, level) = self.pose.pitch_rad.sin_cos();
        let looks = DVec3::new(sin * level, rise, -cos * level);
        self.pose.position = Geodetic::from_ecef(LocalFrame::at(eyes).to_world(looks * -ARM_M));
    }

    pub(super) fn is_looking(&self) -> bool {
        self.looking
    }

    /// Says what came of a picture.
    pub(super) fn say(&mut self, words: String) {
        self.said = (words, SAID_S);
    }

    fn axis(&self, more: Key, less: Key) -> f64 {
        f64::from(i8::from(self.held.contains(&more)) - i8::from(self.held.contains(&less)))
    }

    fn turn(&mut self, right_rad: f64, up_rad: f64) {
        self.pose.heading_rad = wrap_angle(self.pose.heading_rad + right_rad);
        self.pose.pitch_rad = (self.pose.pitch_rad + up_rad).clamp(-MOST_PITCH_RAD, MOST_PITCH_RAD);
    }

    fn draw_closer(&mut self, share: f64) {
        if share.is_finite() && share > 0.0 {
            self.lens_rad = (self.lens_rad * share).clamp(LONGEST_LENS_RAD, WIDEST_LENS_RAD);
        }
    }

    /// Takes a frame's input and moves the camera, which stays near
    /// `subject` and above the ground, whose height at a latitude and
    /// longitude in radians `ground_m` gives in metres when it is known.
    pub(super) fn frame(
        &mut self,
        input: &[InputEvent],
        steering: Steering,
        elapsed_seconds: f64,
        subject: DVec3,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Asked {
        let mut asked = Asked::Nothing;
        // What the lens sees less of also turns by less.
        let share = self.lens_rad / USUAL_LENS_RAD;
        for event in input {
            match *event {
                InputEvent::Key { key, pressed: true } => match key {
                    Key::P | Key::Escape | Key::C => asked = Asked::Leave,
                    Key::Space | Key::Enter if self.away == 0 => self.away = AWAY_FRAMES,
                    Key::H => self.quiet = !self.quiet,
                    Key::G => self.blur = self.blur.next(),
                    Key::V if self.is_in_hand() => self.turn_phone(),
                    Key::Digit0 => {
                        self.lens_rad = USUAL_LENS_RAD;
                        (self.lean_rad, self.stops, self.hours) = (0.0, 0.0, 0.0);
                    }
                    other => {
                        self.held.insert(other);
                    }
                },
                InputEvent::Key {
                    key,
                    pressed: false,
                } => {
                    self.held.remove(&key);
                }
                InputEvent::PointerButton { pressed, .. } => self.looking = pressed,
                InputEvent::PointerMoved { dx, dy } if self.looking => self.turn(
                    f64::from(dx) * LOOK_RAD_PER_PX * share,
                    -f64::from(dy) * LOOK_RAD_PER_PX * share,
                ),
                InputEvent::Scroll { dy, .. } => {
                    self.draw_closer(CLOSER_PER_LINE.powf(f64::from(dy)));
                }
                InputEvent::Pinch { scale } => self.draw_closer(1.0 / f64::from(scale)),
                InputEvent::Focus { focused: false } => {
                    self.held.clear();
                    self.looking = false;
                }
                _ => {}
            }
        }
        let seconds = if elapsed_seconds.is_finite() {
            elapsed_seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.turn(
            (steering.turn_rad
                + self.axis(Key::ArrowRight, Key::ArrowLeft) * KEY_TURN_RAD_S * seconds)
                * share,
            (steering.tilt_rad
                + self.axis(Key::ArrowUp, Key::ArrowDown) * KEY_TURN_RAD_S * seconds)
                * share,
        );
        self.draw_closer(CLOSER_PER_S.powf(self.axis(Key::R, Key::X) * seconds));
        // On a phone the key turns it round.
        let leans = if self.is_in_hand() {
            0.0
        } else {
            self.axis(Key::F, Key::V)
        };
        self.lean_rad =
            (self.lean_rad + leans * LEAN_RAD_S * seconds).clamp(-MOST_LEAN_RAD, MOST_LEAN_RAD);
        self.stops = (self.stops + self.axis(Key::I, Key::B) * STOPS_PER_S * seconds)
            .clamp(-MOST_STOPS, MOST_STOPS);
        self.hours =
            (self.hours + self.axis(Key::Period, Key::Comma) * HOURS_PER_S * seconds) % 24.0;
        if self.is_in_hand() {
            // The sky over a world that goes on is the one there is.
            self.hours = 0.0;
        } else {
            self.go(steering, seconds, subject, ground_m);
        }

        self.said.1 = (self.said.1 - seconds).max(0.0);
        if self.away > 0 {
            if self.away == TAKEN_AT && asked == Asked::Nothing {
                asked = Asked::Picture;
            }
            self.away -= 1;
        }
        asked
    }

    /// Moves it along the way it looks, to the side, and up.
    fn go(
        &mut self,
        steering: Steering,
        seconds: f64,
        subject: DVec3,
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) {
        let faster = self.held.contains(&Key::ShiftLeft) || self.held.contains(&Key::ShiftRight);
        let step_m = SPEED_M_S * if faster { FASTER } else { 1.0 } * seconds;
        let ahead = (self.axis(Key::W, Key::S) + f64::from(steering.forward)).clamp(-1.0, 1.0);
        let right = (self.axis(Key::D, Key::A) + f64::from(steering.right)).clamp(-1.0, 1.0);
        let up = (self.axis(Key::E, Key::Q) + f64::from(steering.rise)).clamp(-1.0, 1.0);
        let (sin, cos) = self.pose.heading_rad.sin_cos();
        let (rise, level) = self.pose.pitch_rad.sin_cos();
        let local = DVec3::new(
            (sin * level * ahead + cos * right) * step_m,
            (rise * ahead + up) * step_m,
            (-cos * level * ahead + sin * right) * step_m,
        );
        let mut eye = LocalFrame::at(self.pose.position).to_world(local);
        let off = eye - subject;
        if off.length() > REACH_M {
            eye = subject + off * (REACH_M / off.length());
        }
        let mut position = Geodetic::from_ecef(eye);
        if let Some(ground) = ground_m(position.latitude_rad, position.longitude_rad)
            && ground.is_finite()
        {
            position.height_m = position.height_m.max(ground + LEAST_HEIGHT_M);
        }
        self.pose.position = position;
    }

    /// Whether the interface is away because a picture is being taken.
    pub(super) fn is_taking(&self) -> bool {
        self.away > 0
    }

    /// What a picture taken now is called, given the hour of the day the sky
    /// shows, from 0 to 24.
    pub(super) fn name(&self, hour: f64) -> String {
        let minutes = (hour.rem_euclid(24.0) * 60.0) as u32;
        format!(
            "open-world_{:.5}_{:.5}_{:02}{:02}",
            self.pose.position.latitude_rad.to_degrees(),
            self.pose.position.longitude_rad.to_degrees(),
            minutes / 60,
            minutes % 60
        )
    }

    /// The words over the scene, given that hour, whether the world waits and
    /// what the player holds.
    pub(super) fn widgets(
        &self,
        hour: f64,
        waits: bool,
        device: Device,
        keys: &KeyMap,
    ) -> Vec<PlacedWidget> {
        if self.is_taking() || (self.quiet && self.said.1 <= 0.0) {
            return Vec::new();
        }
        let text = if self.said.1 > 0.0 {
            self.said.0.clone()
        } else if self.is_in_hand() {
            phone_words(device, keys)
        } else {
            let minutes = (hour.rem_euclid(24.0) * 60.0) as u32;
            let world = if waits { "" } else { " The world goes on." };
            let now = format!(
                "Lens {:.0} degrees, light {:+.1}, {:02}:{:02}.",
                self.lens_rad.to_degrees(),
                self.stops,
                minutes / 60,
                minutes % 60
            );
            match device {
                Device::Keyboard => {
                    let on = |key: Key| keys.key_for(key).words().to_lowercase();
                    let all = |list: &[Key]| {
                        list.iter()
                            .map(|key| keys.key_for(*key).words())
                            .collect::<Vec<_>>()
                            .join(", ")
                    };
                    format!(
                        "Photo mode.{world} {} takes the picture, {} goes back.\n\
                         {} move; {} or the wheel change the lens; {} the light;\n\
                         {} and {} the hour; {} lean; {} blurs; 0 sets all back; {} hides this.\n{now}",
                        keys.key_for(Key::Space).words(),
                        keys.key_for(Key::P).words(),
                        all(&[Key::W, Key::A, Key::S, Key::D, Key::Q, Key::E]),
                        all(&[Key::R, Key::X]),
                        all(&[Key::I, Key::B]),
                        on(Key::Comma),
                        on(Key::Period),
                        all(&[Key::F, Key::V]),
                        keys.key_for(Key::G).words(),
                        keys.key_for(Key::H).words(),
                    )
                }
                Device::Gamepad => format!(
                    "Photo mode.{world} A takes the picture, B goes back.\n\
                     The left stick, X and LB move; the triggers change the lens;\n\
                     D-pad up and down the light, left and right the hour; \
                     Y and the right stick lean; RB blurs.\n{now}"
                ),
                Device::Touch => format!("Photo mode.{world} {now}"),
            }
        };
        // Out of the way of the buttons of a touch screen.
        let (anchor, offset_px) = if device == Device::Touch {
            (Anchor::TopLeft, [WORDS_IN_PX, WORDS_IN_PX])
        } else {
            let widest_px = text
                .lines()
                .map(|line| text_width_px(line, WORDS_PX))
                .fold(0.0, f32::max);
            (Anchor::BottomCenter, [-widest_px * 0.5, -WORDS_UP_PX])
        };
        vec![PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text,
                size_px: WORDS_PX,
                color: [1.0; 4],
            },
        }]
    }
}

/// Which keys do what with the phone's camera, for whoever plays with `device`.
fn phone_words(device: Device, keys: &KeyMap) -> String {
    let on = |key: Key| keys.key_for(key).words();
    match device {
        Device::Keyboard => format!(
            "Phone camera. {} takes the picture, {} turns it round, {} puts it away.\n\
             {}, {}, {}, {} walk; {}, {} or the wheel change the lens; {} blurs.",
            on(Key::Space),
            on(Key::V),
            on(Key::P),
            on(Key::W),
            on(Key::A),
            on(Key::S),
            on(Key::D),
            on(Key::R),
            on(Key::X),
            on(Key::G),
        ),
        Device::Gamepad => "Phone camera. A takes the picture, Y turns it round, B puts it away.\n\
             The triggers change the lens; RB blurs."
            .to_owned(),
        Device::Touch => "Phone camera".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLAT: &dyn Fn(f64, f64) -> Option<f64> = &|_, _| Some(10.0);

    fn camera() -> (Photo, DVec3) {
        let pose = CameraPose::from_degrees(34.0, -118.5, 12.0, 0.0, 0.0);
        (Photo::from_view(pose), pose.position.to_ecef())
    }

    fn key(key: Key, pressed: bool) -> InputEvent {
        InputEvent::Key { key, pressed }
    }

    fn run(photo: &mut Photo, input: &[InputEvent], seconds: f64, near: DVec3) -> Vec<Asked> {
        let none = Steering::default();
        let mut asked = vec![photo.frame(input, none, 0.05, near, FLAT)];
        for _ in 1..(seconds / 0.05) as u32 {
            asked.push(photo.frame(&[], none, 0.05, near, FLAT));
        }
        asked
    }

    #[test]
    fn it_goes_the_way_it_looks_and_stays_near_the_player_and_above_ground() {
        let (mut photo, near) = camera();
        run(&mut photo, &[key(Key::W, true)], 2.0, near);
        let went = photo.pose.position.to_ecef().distance(near);
        assert!((went - 6.0).abs() < 0.3, "{went}");
        assert!(photo.pose.position.latitude_rad > 34.0_f64.to_radians());
        run(&mut photo, &[key(Key::ShiftLeft, true)], 20.0, near);
        let went = photo.pose.position.to_ecef().distance(near);
        assert!((went - REACH_M).abs() < 0.5, "{went}");
        run(
            &mut photo,
            &[key(Key::W, false), key(Key::Q, true)],
            20.0,
            near,
        );
        assert!((photo.pose.position.height_m - 10.0 - LEAST_HEIGHT_M).abs() < 1e-3);
    }

    #[test]
    fn a_picture_is_taken_once_with_the_interface_away() {
        let (mut photo, near) = camera();
        assert_eq!(
            photo
                .widgets(12.0, true, Device::Keyboard, &KeyMap::default())
                .len(),
            1
        );
        let asked = run(&mut photo, &[key(Key::Space, true)], 1.0, near);
        let pictures = asked.iter().filter(|asked| **asked == Asked::Picture);
        assert_eq!(pictures.count(), 1);
        assert_eq!(asked.first(), Some(&Asked::Nothing));
        photo.frame(
            &[key(Key::Space, true)],
            Steering::default(),
            0.05,
            near,
            FLAT,
        );
        assert!(
            photo
                .widgets(12.0, true, Device::Keyboard, &KeyMap::default())
                .is_empty()
        );
        assert_eq!(photo.name(13.51), "open-world_34.00000_-118.50000_1330");
    }

    #[test]
    fn what_the_keys_do_is_in_every_book() {
        use crate::settings::Language;
        let (photo, _) = camera();
        for photo in [photo.clone(), Photo::in_hand(photo.pose, false)] {
            for device in [Device::Keyboard, Device::Gamepad, Device::Touch] {
                for placed in photo.widgets(12.0, true, device, &KeyMap::default()) {
                    let Widget::Text { text, .. } = placed.widget else {
                        panic!("a picture among the words");
                    };
                    for language in [Language::Spanish, Language::Arabic] {
                        let said = language.line(&text);
                        for line in text.lines() {
                            assert!(!said.contains(line), "{language:?}: {line}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_phone_stays_in_the_hand_and_looks_ahead_or_back_at_its_holder() {
        let (photo, near) = camera();
        let eyes = photo.pose.position;
        let mut phone = Photo::in_hand(photo.pose, false);
        run(&mut phone, &[key(Key::W, true)], 1.0, near);
        phone.hold(eyes, 0.0);
        assert_eq!(phone.pose.position, eyes);
        assert!(phone.pose.heading_rad.abs() < 1e-9);
        // Turned round it is before the face, however far they turn it.
        run(&mut phone, &[key(Key::V, true)], 0.05, near);
        assert!(phone.is_of_self());
        for heading_rad in [3.0, 0.4, -2.0] {
            phone.pose.heading_rad = heading_rad;
            phone.hold(eyes, 0.0);
            let at = LocalFrame::at(eyes).to_local(phone.pose.position.to_ecef());
            assert!((at.length() - ARM_M).abs() < 1e-3);
            assert!(at.z < -0.3, "{at:?} is not north of whoever looks north");
        }
        run(&mut phone, &[key(Key::V, true)], 0.05, near);
        assert!(!phone.is_of_self());
        assert_eq!(phone.lens_rad, USUAL_LENS_RAD);
    }

    #[test]
    fn the_lens_light_lean_and_hour_stay_in_bounds_and_are_set_back() {
        let (mut photo, near) = camera();
        let held = [Key::R, Key::I, Key::F, Key::Period].map(|which| key(which, true));
        run(&mut photo, &held, 30.0, near);
        assert_eq!(photo.lens_rad, LONGEST_LENS_RAD);
        assert_eq!(photo.stops, MOST_STOPS);
        assert_eq!(photo.lean_rad, MOST_LEAN_RAD);
        assert!(photo.hours > 0.0 && photo.hours < 24.0);
        photo.frame(
            &[key(Key::Digit0, true)],
            Steering::default(),
            0.0,
            near,
            FLAT,
        );
        assert_eq!((photo.lens_rad, photo.stops), (USUAL_LENS_RAD, 0.0));
        assert_eq!((photo.lean_rad, photo.hours), (0.0, 0.0));
        let left = photo.frame(&[key(Key::P, true)], Steering::default(), 0.0, near, FLAT);
        assert_eq!(left, Asked::Leave);
    }
}
