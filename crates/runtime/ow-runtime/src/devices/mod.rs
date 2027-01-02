//! Gamepads and touch screens, turned into the controls a keyboard has.
//!
//! Everything a player can do is on a key. [`Devices`] stands between the
//! platform port and the rest of the client: buttons and on-screen buttons
//! come out as presses of the keys they stand for, and sticks and drags as
//! [`Steering`], which is finer than a key. Prompts then name what the
//! player really has in their hands.

mod board;
mod brawl;
mod list;
mod one_hand;
mod pad;
mod rig;
mod ring;
mod rumble;
mod tilt;
mod touch;
mod words;

use crate::play::OWN_WORDS;
use crate::settings::PadHand;
use crate::{DoorStands, Settings};
use board::{Board, Stroke};
pub(crate) use brawl::Brawl;
use list::Marker;
use ow_built::Escalator;
use ow_math::DVec3;
use ow_port_platform::{GamepadButton, InputEvent, Key, PointerButton, TouchPhase, Viewport};
use ow_port_ui::PlacedWidget;
use ow_session::{NetId, PlayerActivity, PlayerStatus, ReplicatedEntity, Snapshot};
use pad::Pad;
use rig::Levers;
pub(crate) use rig::{Learner, Learns};
pub use rig::{Lever, Part, Rig, Rigs};
use ring::Ring;
pub(crate) use rumble::Rumbler;
use std::collections::{BTreeMap, BTreeSet};
use tilt::Tilt;
use touch::Touches;

/// How fast a stick held right over to a side turns someone on foot who steers with that
/// alone, in radians per second.
const SIDES_TURN_RAD_S: f64 = 2.0;

/// What the player last used to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Device {
    /// A keyboard, with or without a mouse.
    #[default]
    Keyboard,
    /// A gamepad.
    Gamepad,
    /// A touch screen.
    Touch,
}

/// What the player is spelling out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spelling {
    /// The name of somewhere to be shown the way to.
    Finding,
    /// Something to say to the others in the session.
    Saying,
    /// The name of something the player makes.
    Naming,
    /// Something that somebody of the player's own says.
    Telling,
    /// What a thing to put down is called.
    Seeking,
    /// What somebody says, or a player is told, in something the player makes.
    Writing,
    /// A line for the console.
    Commanding,
}

impl Spelling {
    /// Whether it may be written in the letters of the player's own language: what there is to
    /// do and to read is found by what it is called in that.
    pub fn is_in_own_language(self) -> bool {
        matches!(
            self,
            Self::Finding | Self::Saying | Self::Seeking | Self::Writing
        )
    }
}

/// The letters something is spelt in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Alphabet {
    /// Latin ones, and there are no others.
    #[default]
    LatinAlone,
    /// Latin ones, for somebody who may change to Arabic ones.
    Latin,
    /// Arabic ones, for somebody who may change to Latin ones.
    Arabic,
}

impl Alphabet {
    /// What the letters are called that the left Alt key changes to, where it does.
    pub fn other(self) -> Option<&'static str> {
        match self {
            Self::LatinAlone => None,
            Self::Latin => Some("أبت"),
            Self::Arabic => Some("abc"),
        }
    }
}

/// What sticks and drags ask for in one frame, beside any keys.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Steering {
    /// Forwards (positive) or back, -1 to 1.
    pub forward: f32,
    /// Right (positive) or left, -1 to 1.
    pub right: f32,
    /// Up (positive) or down, -1 to 1. Only a camera of its own uses it.
    pub rise: f32,
    /// How far the view turns to the right in this frame, in radians.
    pub turn_rad: f64,
    /// How far the view tilts up in this frame, in radians.
    pub tilt_rad: f64,
    /// How far a finger pulled the ground, right and down, as shares of the
    /// screen's height. Only a camera of its own uses it.
    pub pulled: (f32, f32),
}

/// What the rest of the client needs to know of play to read a device.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Moment<'a> {
    /// What the player is doing, or `None` when there is only a camera.
    pub(crate) activity: Option<PlayerActivity>,
    /// What the player is offered.
    pub(crate) prompt: &'a str,
    /// The open list, empty when none is.
    pub(crate) panel: &'a [String],
    /// The size of the drawing area.
    pub(crate) viewport: Viewport,
    /// Whether the player is taking pictures.
    pub(crate) picturing: bool,
    /// Whether they do so with their phone in the hand.
    pub(crate) in_hand: bool,
    /// Whether the player is watching a run of theirs again.
    pub(crate) watching: bool,
    /// Whether the player is in a challenge that is timed.
    pub(crate) races: bool,
    /// The map is open over the whole screen.
    pub(crate) mapped: bool,
    /// Whether they are laying a challenge out.
    pub(crate) making: bool,
    /// Whether the player is told of what they look at, and may hold on to it.
    pub(crate) inspecting: bool,
    /// Whether the player is in a fight.
    pub(crate) fights: bool,
    /// Whether they are building a place, at a camera of its own.
    pub(crate) building: bool,
    /// Whether somebody can step into the world or out of it.
    pub(crate) door: DoorStands,
    /// What the player is spelling out, if they are.
    pub(crate) spelling: Option<Spelling>,
    /// The letters they spell it in.
    pub(crate) alphabet: Alphabet,
    /// How much larger than usual lists are drawn.
    pub(crate) text_scale: f32,
    /// How far up the screen words reach that no button may lie over, in logical pixels.
    pub(crate) below_px: f32,
}

/// Another moment that is drawn in place of the world as it is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Shown {
    /// Everybody and everything there.
    pub(crate) snapshot: Snapshot,
    /// How the player stood then.
    pub(crate) status: PlayerStatus,
    /// The time the waves were drawn at, in seconds.
    pub(crate) sea_s: f64,
    /// How long it is after what was drawn before it, in seconds.
    pub(crate) elapsed_s: f64,
}

/// What of the client's own is in front of play.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Aside {
    /// The player is taking pictures.
    pub(crate) picturing: bool,
    /// They do so with a phone in the hand, and the world goes on.
    pub(crate) in_hand: bool,
    /// What is drawn in the next frame in place of the world, if anything.
    pub(crate) film: Option<Shown>,
    /// The player is watching a run of theirs again. The world goes on meanwhile.
    pub(crate) watching: bool,
    /// The player is choosing how they look, and sees themselves move about in it.
    pub(crate) dressing: bool,
    /// The map is open over the whole screen.
    pub(crate) mapped: bool,
    /// The player is laying a challenge out.
    pub(crate) making: bool,
    /// Whether the player is told of what they look at, and may hold on to it.
    pub(crate) inspecting: bool,
    /// Whether the player is in a fight.
    pub(crate) fights: bool,
    /// The player is building a place, at a camera of its own. The world goes on meanwhile.
    pub(crate) building: bool,
    /// Whether somebody can step into the world or out of it.
    pub(crate) door: DoorStands,
    /// Who is not to be drawn.
    pub(crate) unseen: Vec<NetId>,
    /// A list of the client's own, empty when none is open.
    pub(crate) list: Vec<String>,
    /// The world goes on while that list is open.
    pub(crate) goes_on: bool,
    /// A world of the player's own stands still, and how many times as fast as it should it
    /// goes otherwise, if they asked for that.
    pub(crate) stands: bool,
    pub(crate) times: Option<f64>,
    /// Keys are to come as they are, whatever they mean to the player: they
    /// spell something, or one is being chosen.
    pub(crate) raw_keys: bool,
    /// So are the buttons of a gamepad: one is being chosen.
    pub(crate) raw_buttons: bool,
    /// What the player is spelling out, if they are.
    pub(crate) spelling: Option<Spelling>,
    /// The letters they spell it in.
    pub(crate) alphabet: Alphabet,
    /// The escalators drawn, and how each carries whoever stands on it, in metres per
    /// second.
    pub(crate) carrying: Vec<(Escalator, DVec3)>,
    /// Whether people and vehicles are drawn of their colours alone.
    pub(crate) plainly: bool,
    /// Whether the scene was last looked at from within what the player is in.
    pub(crate) within: bool,
    /// How much higher than it is each thing is drawn that stands on a street, in metres.
    pub(crate) raised_m: BTreeMap<NetId, f32>,
    /// Keys to be pressed for the player in the next frame, as what they usually mean.
    pub(crate) presses: Vec<Key>,
    /// What to tell the player in the next frame.
    pub(crate) tells: Vec<String>,
    /// What the client itself asks the player to do, under what that is called.
    pub(crate) task: Option<(String, String)>,
    /// The figures of the client's own that are drawn beside the server's.
    pub(crate) figures: Vec<ReplicatedEntity>,
    /// The characters of mods that somebody near looks like and that are not ready, by number,
    /// and those that are, to be drawn from the next frame on.
    pub(crate) characters_wanted: BTreeSet<u8>,
    pub(crate) characters_made: Vec<(u8, Option<crate::body::Figure>)>,
    /// How far up the screen words reach that no button may lie over, in logical pixels.
    pub(crate) below_px: f32,
}

impl Aside {
    /// Whether the player is at something else than playing.
    pub(crate) fn is_away(&self) -> bool {
        self.picturing || !self.list.is_empty()
    }

    /// Whether a world of the player's own waits for them.
    pub(crate) fn has_it_wait(&self) -> bool {
        let lists = !self.list.is_empty() && !self.goes_on;
        (self.picturing && !self.in_hand) || lists || self.film.is_some()
    }
}

impl<'a> Moment<'a> {
    /// The moment a status and a drawing area describe, with what the client
    /// has in front of play.
    pub(crate) fn of(
        status: Option<&'a PlayerStatus>,
        viewport: Viewport,
        aside: &'a Aside,
    ) -> Self {
        if aside.is_away() || aside.watching || aside.building {
            // A camera goes about like someone on foot, whatever the player is
            // in, and nothing else is offered.
            return Self {
                activity: Some(PlayerActivity::OnFoot),
                prompt: "",
                panel: &aside.list,
                viewport,
                picturing: aside.picturing,
                in_hand: aside.in_hand,
                watching: aside.watching && aside.list.is_empty(),
                races: false,
                mapped: false,
                making: false,
                inspecting: false,
                fights: false,
                building: aside.building && aside.list.is_empty(),
                door: DoorStands::Shut,
                spelling: aside.spelling,
                alphabet: aside.alphabet,
                text_scale: 1.0,
                below_px: aside.below_px,
            };
        }
        Self {
            activity: status.map(|status| status.activity),
            prompt: status.map_or("", |status| status.prompt.as_str()),
            panel: status.map_or(&[], |status| status.panel.as_slice()),
            viewport,
            picturing: false,
            in_hand: false,
            watching: false,
            races: status.is_some_and(|status| status.attempt.is_some()),
            mapped: aside.mapped,
            making: aside.making,
            inspecting: aside.inspecting,
            fights: aside.fights,
            building: false,
            door: aside.door,
            spelling: aside.spelling,
            alphabet: aside.alphabet,
            text_scale: 1.0,
            below_px: aside.below_px,
        }
    }

    /// Whether the player is at nothing but playing, with no list open.
    fn plays(&self) -> bool {
        let is_aside = self.picturing || self.watching || self.building;
        self.activity.is_some() && self.panel.is_empty() && !is_aside
    }

    /// The same moment with lists drawn larger.
    pub(crate) fn scaled(self, text_scale: f32) -> Self {
        Self { text_scale, ..self }
    }

    /// The numbers of the open list that can be chosen, with the line each
    /// is on, counted from 0.
    fn choices(&self) -> Vec<(usize, Key)> {
        self.panel
            .iter()
            .enumerate()
            .skip(1)
            .filter_map(|(line, text)| {
                let (number, _) = text.split_once(' ')?;
                Some((line, digit_key(number)?))
            })
            .collect()
    }

    /// Has whoever chooses to say something in their own words get the line to type it in,
    /// instead of telling the server the number of that choice.
    fn open_own_words(&self, keys: &mut [InputEvent]) {
        let Some(own) = self
            .panel
            .iter()
            .find(|line| *line == OWN_WORDS)
            .and_then(|line| digit_key(line.split(' ').next()?))
        else {
            return;
        };
        for event in keys {
            if let InputEvent::Key { key, .. } = event
                && *key == own
            {
                *key = Key::Enter;
            }
        }
    }

    /// What a prompt offers outside a list that a gamepad has no button of its own for: a
    /// number, as in "Press 3 to", or the phone while it rings.
    fn offered(&self) -> Option<Key> {
        let (_, after) = self.prompt.split_once("Press ")?;
        match after.split_whitespace().next()? {
            "N" => Some(Key::N),
            word => digit_key(word),
        }
    }
}

/// The key of a number from 0 to 9.
fn digit_key(number: &str) -> Option<Key> {
    const DIGITS: [Key; 10] = [
        Key::Digit0,
        Key::Digit1,
        Key::Digit2,
        Key::Digit3,
        Key::Digit4,
        Key::Digit5,
        Key::Digit6,
        Key::Digit7,
        Key::Digit8,
        Key::Digit9,
    ];
    match number.as_bytes() {
        [digit @ b'0'..=b'9'] => DIGITS.get(usize::from(digit - b'0')).copied(),
        _ => None,
    }
}

/// How what is being done is steered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// On their own feet, swimming, or in the air without an engine.
    OnFoot,
    /// Something with a throttle and a brake.
    Wheels,
    /// An aeroplane.
    Plane,
    /// A helicopter or a submersible: it goes up and down as well.
    Hover,
    /// Carried by something, with nothing to steer.
    Aboard,
}

impl Way {
    fn of(activity: PlayerActivity) -> Self {
        match activity {
            PlayerActivity::Driving
            | PlayerActivity::Riding
            | PlayerActivity::Boating
            | PlayerActivity::Sailing
            | PlayerActivity::JetSkiing
            | PlayerActivity::Paddling
            | PlayerActivity::Kayaking
            | PlayerActivity::DrivingTrain
            | PlayerActivity::Windsurfing => Self::Wheels,
            PlayerActivity::Flying => Self::Plane,
            PlayerActivity::Helicopter | PlayerActivity::Submerged | PlayerActivity::Operating => {
                Self::Hover
            }
            PlayerActivity::OnBus
            | PlayerActivity::Passenger
            | PlayerActivity::OnLift
            | PlayerActivity::Rescued
            | PlayerActivity::OnTrain
            | PlayerActivity::OnCarousel
            | PlayerActivity::OnWheel => Self::Aboard,
            _ => Self::OnFoot,
        }
    }
}

/// What is known of what the player holds, for the settings to show.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct InHand {
    /// The make of the gamepad in use, or of the one that was plugged in last.
    pub(crate) make: Option<u32>,
    /// How far the stick that moves is from its middle, and the one that looks around, as
    /// shares of all the way, once a gamepad was used.
    pub(crate) away: Option<(f32, f32)>,
    /// Whether the device can say how it is tilted.
    pub(crate) can_tilt: bool,
    /// How far its right side is below its left, in degrees, while it says so.
    pub(crate) lean_deg: Option<f32>,
}

/// Reads gamepads and touch screens as keys and [`Steering`].
#[derive(Debug, Default)]
pub struct Devices {
    using: Device,
    pad: Pad,
    /// Where the axes of steering wheels and flight sticks are.
    levers: Levers,
    touches: Touches,
    /// How the screen is tilted.
    tilt: Tilt,
    board: Board,
    /// Where a keyboard or a mouse is in an open list.
    marker: Marker,
    /// Where whatever is used is on the wheel of what can be held.
    ring: Ring,
    /// The keys that are down on behalf of a gamepad or a touch screen.
    down: Vec<Key>,
    /// The keys that are down on the keyboard, with what each was pressed as:
    /// it is let go as the same, whatever was changed meanwhile.
    held: Vec<(Key, Key)>,
    /// What goes on until its key is pressed again.
    going: Vec<Key>,
    /// Whether the buttons of a touch screen are under the left thumb.
    left_handed: bool,
}

impl Devices {
    /// Devices for a screen that is touched, or for a keyboard until
    /// something else is used.
    pub fn new(touch_first: bool) -> Self {
        Self {
            using: if touch_first {
                Device::Touch
            } else {
                Device::Keyboard
            },
            ..Self::default()
        }
    }

    /// What the player last used.
    pub fn using(&self) -> Device {
        self.using
    }

    /// What is known of what the player holds. `can_tilt` is whether the platform can say how
    /// it is tilted.
    pub(crate) fn in_hand(&self, can_tilt: bool) -> InHand {
        InHand {
            make: self.pad.make(),
            away: self.pad.away(),
            can_tilt,
            lean_deg: self.tilt.lean_deg(),
        }
    }

    /// Takes a frame's input. Returns it with the presses of gamepads and
    /// touch screens added as keys, and what their sticks ask for.
    pub(crate) fn read(
        &mut self,
        input: &[InputEvent],
        moment: &Moment<'_>,
        elapsed_seconds: f64,
        settings: &Settings,
        (raw_keys, raw_buttons): (bool, bool),
    ) -> (Vec<InputEvent>, Steering) {
        self.pad.hold_as(&settings.pads);
        self.left_handed = settings.touch.left_handed;
        let turn = f64::from(settings.look_percent) / 100.0;
        let tilt = if settings.inverted { -turn } else { turn };
        let mut out = Vec::with_capacity(input.len());
        let mut spelt = Vec::new();
        // The letters are not on the screen yet for someone at a keyboard.
        let using = self.using;
        let screen = touch::size(moment.viewport);
        self.board.have(moment.alphabet);
        if moment.spelling.is_none() {
            self.board.rest();
        }
        let on_foot = !(moment.picturing || moment.watching || moment.building)
            && moment
                .activity
                .is_some_and(|activity| Way::of(activity) == Way::OnFoot);
        for event in input {
            match *event {
                InputEvent::DeviceAxis {
                    gamepad,
                    make,
                    axis,
                    value,
                } => {
                    self.pad.is_of(gamepad, make, &settings.pads);
                    self.levers.moved((gamepad, make, axis), value);
                    out.push(*event);
                }
                InputEvent::DeviceCame { gamepad, make } => {
                    self.pad.is_of(gamepad, make, &settings.pads);
                }
                InputEvent::DeviceGone { gamepad } => self.levers.gone(gamepad),
                InputEvent::Tilted { up } => self.tilt.turned(up),
                InputEvent::TiltRefused => self.tilt.forget(),
                // The pedals of a wheel are no triggers, nor are they sticks.
                InputEvent::GamepadButton {
                    gamepad,
                    button: GamepadButton::LeftTrigger | GamepadButton::RightTrigger,
                    ..
                }
                | InputEvent::GamepadAxis { gamepad, .. }
                    if self.levers.is_rigged(gamepad, &settings.rigs) => {}
                InputEvent::GamepadButton {
                    gamepad,
                    button,
                    pressed,
                } => {
                    if pressed {
                        self.using = Device::Gamepad;
                    }
                    if raw_buttons && pressed {
                        out.push(*event);
                        continue;
                    }
                    self.pad.button(gamepad, button, pressed, &settings.pads);
                    let button = settings.pads.of(self.pad.make()).buttons.meant(button);
                    if let (Some(spelling), Device::Gamepad, true) =
                        (moment.spelling, using, pressed)
                    {
                        spelt.extend(self.board.press(button, spelling));
                    }
                }
                InputEvent::GamepadAxis {
                    gamepad,
                    axis,
                    value,
                } => {
                    if self.pad.axis(gamepad, axis, value, &settings.pads) {
                        self.using = Device::Gamepad;
                    }
                }
                InputEvent::Touch { id, phase, x, y } => {
                    self.using = Device::Touch;
                    if let (Some(spelling), Device::Touch, TouchPhase::Started) =
                        (moment.spelling, using, phase)
                    {
                        spelt.extend(self.board.touch((x, y), screen, spelling));
                    }
                    self.touches
                        .touch(id, phase, (x, y), moment, &settings.touch);
                }
                other => {
                    match other {
                        InputEvent::Key { pressed: true, .. }
                        | InputEvent::PointerButton { pressed: true, .. } => {
                            self.using = Device::Keyboard;
                        }
                        InputEvent::Focus { focused: false } => {
                            self.pad.let_go();
                            self.levers.let_go();
                            self.touches.let_go();
                            self.held.clear();
                            self.going.clear();
                            self.ring.let_go();
                        }
                        _ => {}
                    }
                    // Not while a key is being chosen, or a word is spelt over the list.
                    if !raw_keys && moment.spelling.is_none() {
                        let from_right = settings.language.is_from_the_right();
                        let opens = settings.keys.key_for(Key::Tab);
                        let (taken, chosen) = match self.ring.take(&other, moment, opens) {
                            (false, None) if !Ring::is_open(moment) => {
                                self.marker.take(&other, moment, from_right)
                            }
                            did => did,
                        };
                        if let Some(key) = chosen {
                            for pressed in [true, false] {
                                out.push(InputEvent::Key { key, pressed });
                            }
                        }
                        if taken {
                            continue;
                        }
                    }
                    match other {
                        InputEvent::Key { key, pressed } => {
                            out.extend(self.key(key, pressed, settings, raw_keys, on_foot));
                        }
                        InputEvent::PointerMoved { dx, dy } => out.push(InputEvent::PointerMoved {
                            dx: dx * turn as f32,
                            dy: dy * tilt as f32,
                        }),
                        other => out.push(other),
                    }
                }
            }
        }
        let seconds = if elapsed_seconds.is_finite() {
            elapsed_seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        if let Some(spelling) = moment.spelling {
            self.pad.rest();
            self.touches.rest();
            if self.using == Device::Gamepad {
                self.board.lean(self.pad.moves(), seconds, spelling);
            }
        }
        let (mut wanted, mut steering) = if moment.spelling.is_some() {
            Default::default()
        } else {
            self.pad.read(moment, seconds, &mut self.ring)
        };
        if let Some(activity) = moment.activity.filter(|_| moment.panel.is_empty()) {
            let at = (Way::of(activity), seconds);
            self.levers
                .steer(&settings.rigs, at, &mut wanted, &mut steering);
        }
        let (touched, dragged, pinch) = self.touches.read(moment, seconds, &mut self.ring);
        wanted.extend(touched);
        if let Some(scale) = pinch {
            out.push(InputEvent::Pinch { scale });
        }
        self.tilt.follow(seconds);
        // A thumb on the stick has the last word.
        let steers =
            self.using == Device::Touch && moment.spelling.is_none() && !self.touches.has_stick();
        self.tilt
            .steer(moment, &settings.touch, steers, &mut wanted, &mut steering);
        steering.forward = (steering.forward + dragged.forward).clamp(-1.0, 1.0);
        steering.right = (steering.right + dragged.right).clamp(-1.0, 1.0);
        let touch_turn = f64::from(settings.touch.look_percent) / 100.0;
        let touch_tilt = if settings.touch.inverted {
            -touch_turn
        } else {
            touch_turn
        };
        steering.turn_rad += dragged.turn_rad * touch_turn;
        steering.tilt_rad += dragged.tilt_rad * touch_tilt;
        steering.pulled = dragged.pulled;
        let is_alone = match self.using {
            Device::Keyboard => false,
            Device::Gamepad => settings.pads.of(self.pad.make()).hand != PadHand::Both,
            Device::Touch => settings.touch.one_thumb,
        };
        if (settings.sides_turn || is_alone) && on_foot {
            // As the keys do, a stick held to a side turns whoever has only the one.
            let percent = match self.using {
                Device::Gamepad => settings.pads.of(self.pad.make()).look_percent,
                _ => settings.touch.look_percent,
            };
            let turn = f64::from(percent) / 100.0;
            steering.turn_rad += f64::from(steering.right) * turn * SIDES_TURN_RAD_S * seconds;
            steering.right = 0.0;
        }
        self.press(wanted, &mut out);
        // A tap that began and ended within the frame is still a press.
        let taps = self.pad.take_taps().into_iter();
        // The buttons that lie under the letters are not there while a word is spelt.
        let tapped = self.touches.take_taps();
        let is_spelling = moment.spelling.is_some();
        for key in taps.chain(tapped.into_iter().filter(|_| !is_spelling)) {
            for pressed in [true, false] {
                out.push(InputEvent::Key { key, pressed });
            }
        }
        for Stroke { key, shifted } in spelt {
            let shift = |pressed| InputEvent::Key {
                key: Key::ShiftLeft,
                pressed,
            };
            out.extend(shifted.then(|| shift(true)));
            for pressed in [true, false] {
                out.push(InputEvent::Key { key, pressed });
            }
            out.extend(shifted.then(|| shift(false)));
        }
        // One that touched the world is a click there.
        for (x, y) in self.touches.take_pokes() {
            out.push(InputEvent::PointerAt { x, y });
            for pressed in [true, false] {
                out.push(InputEvent::PointerButton {
                    button: PointerButton::Primary,
                    pressed,
                });
            }
        }
        if !raw_keys && moment.spelling.is_none() {
            moment.open_own_words(&mut out);
        }
        (out, steering)
    }

    /// What a key of the keyboard is to the player who pressed it or let it go.
    fn key(
        &mut self,
        key: Key,
        pressed: bool,
        settings: &Settings,
        raw: bool,
        on_foot: bool,
    ) -> Option<InputEvent> {
        let sides_turn = settings.sides_turn && on_foot;
        let was = self.held.iter().position(|(held, _)| *held == key);
        let meant = match (was, pressed) {
            (Some(at), false) => self.held.swap_remove(at).1,
            (Some(at), true) => self.held.get(at).map_or(key, |(_, meant)| *meant),
            (None, _) if raw => key,
            (None, _) => match (settings.keys.meant(key), sides_turn) {
                (Key::A, true) => Key::ArrowLeft,
                (Key::D, true) => Key::ArrowRight,
                (meant, _) => meant,
            },
        };
        if pressed && was.is_none() {
            self.held.push((key, meant));
        }
        let meant = if meant == Key::ShiftRight {
            Key::ShiftLeft
        } else {
            meant
        };
        let toggles = match meant {
            Key::ShiftLeft => settings.run_toggles,
            Key::C | Key::X | Key::B => settings.holds_toggle && on_foot,
            _ => false,
        };
        // What goes on is stopped by its key, whatever the player does by now.
        if (toggles || self.going.contains(&meant)) && !raw {
            // Pressed to begin and pressed again to stop.
            if !pressed || was.is_some() {
                return None;
            }
            let goes = self.going.iter().position(|going| *going == meant);
            match goes {
                Some(at) => {
                    self.going.swap_remove(at);
                }
                None => self.going.push(meant),
            }
            return Some(InputEvent::Key {
                key: meant,
                pressed: goes.is_none(),
            });
        }
        Some(InputEvent::Key {
            key: meant,
            pressed,
        })
    }

    /// Lets go of the keys no longer wanted and presses the new ones.
    fn press(&mut self, mut wanted: Vec<Key>, out: &mut Vec<InputEvent>) {
        let mut had = Vec::with_capacity(wanted.len());
        wanted.retain(|key| {
            let first = !had.contains(key);
            had.push(*key);
            first
        });
        for key in &self.down {
            if !wanted.contains(key) {
                out.push(InputEvent::Key {
                    key: *key,
                    pressed: false,
                });
            }
        }
        for key in &wanted {
            if !self.down.contains(key) {
                out.push(InputEvent::Key {
                    key: *key,
                    pressed: true,
                });
            }
        }
        self.down = wanted;
    }

    /// The status as the player should read it: prompts that name the
    /// buttons in use, and a mark at the line of a list the player is at.
    /// `None` when it reads well as it is.
    pub(crate) fn reword(
        &self,
        status: &PlayerStatus,
        viewport: Viewport,
        settings: &Settings,
    ) -> Option<PlayerStatus> {
        let aside = Aside::default();
        let moment = Moment::of(Some(status), viewport, &aside);
        let at_line = self.at_line(&moment);
        if self.using == Device::Keyboard && settings.keys.is_usual() && at_line.is_none() {
            return None;
        }
        let name = |key: Key| match self.using {
            Device::Keyboard => {
                let on = settings.keys.key_for(key);
                (on != key).then(|| on.words().to_owned())
            }
            Device::Gamepad => pad::name_of(key, &moment, settings.pads.of(self.pad.make())),
            Device::Touch => touch::name_of(key, &moment),
        };
        let verb = (self.using == Device::Touch).then_some("Tap");
        let mut told = status.clone();
        let asked = if self.using == Device::Keyboard {
            status.prompt.clone()
        } else {
            words::without_rows_of_digits(&status.prompt)
        };
        told.prompt = words::reword(&asked, verb, &name);
        told.scenario_text = words::reword(&status.scenario_text, verb, &name);
        if let Some(line) = at_line
            && let Some(text) = told.panel.get_mut(line)
        {
            text.insert_str(0, "> ");
        }
        Some(told)
    }

    /// What the player calls the control that does what a key usually does, at an activity.
    /// `None` when their device has none for it.
    pub(crate) fn name_of(
        &self,
        key: Key,
        activity: PlayerActivity,
        viewport: Viewport,
        settings: &Settings,
    ) -> Option<String> {
        let aside = Aside::default();
        let moment = Moment {
            activity: Some(activity),
            ..Moment::of(None, viewport, &aside)
        };
        match self.using {
            Device::Keyboard => Some(settings.keys.key_for(key).words().to_owned()),
            Device::Gamepad => pad::name_of(key, &moment, settings.pads.of(self.pad.make())),
            Device::Touch => touch::name_of(key, &moment),
        }
    }

    /// The line of an open list that the mark is at, if there is one.
    pub(crate) fn at_line(&self, moment: &Moment<'_>) -> Option<usize> {
        if Ring::is_open(moment) {
            return self.ring.at_line(moment);
        }
        match self.using {
            Device::Gamepad => self.pad.at_line(moment),
            Device::Keyboard => self.marker.at_line(moment),
            Device::Touch => None,
        }
    }

    /// What to draw over the scene for the device in use: the buttons of a touch
    /// screen, or letters for whoever spells something out without a keyboard.
    pub(crate) fn widgets(&mut self, moment: &Moment<'_>) -> Vec<PlacedWidget> {
        if self.using == Device::Keyboard {
            Vec::new()
        } else if let Some(spelling) = moment.spelling {
            self.board.widgets(touch::size(moment.viewport), spelling)
        } else if self.using == Device::Touch {
            self.touches.widgets(moment, self.left_handed)
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_port_platform::GamepadAxis;

    fn status(activity: PlayerActivity, prompt: &str, panel: &[&str]) -> PlayerStatus {
        PlayerStatus {
            activity,
            prompt: prompt.to_owned(),
            panel: panel.iter().map(|line| (*line).to_owned()).collect(),
            ..PlayerStatus::default()
        }
    }

    fn button(button: GamepadButton, pressed: bool) -> InputEvent {
        InputEvent::GamepadButton {
            gamepad: 0,
            button,
            pressed,
        }
    }

    fn axis(axis: GamepadAxis, value: f32) -> InputEvent {
        InputEvent::GamepadAxis {
            gamepad: 0,
            axis,
            value,
        }
    }

    fn touch(id: u64, phase: TouchPhase, x: f32, y: f32) -> InputEvent {
        InputEvent::Touch { id, phase, x, y }
    }

    fn key(key: Key, pressed: bool) -> InputEvent {
        InputEvent::Key { key, pressed }
    }

    fn read(
        devices: &mut Devices,
        status: &PlayerStatus,
        input: &[InputEvent],
    ) -> (Vec<InputEvent>, Steering) {
        let aside = Aside::default();
        let moment = Moment::of(Some(status), Viewport::default(), &aside);
        devices.read(input, &moment, 0.1, &Settings::default(), (false, false))
    }

    #[test]
    fn a_finger_that_taps_the_world_clicks_there_and_one_that_drags_does_not() {
        let mut devices = Devices::new(true);
        let status = status(PlayerActivity::OnFoot, "", &[]);
        let (down, up) = (TouchPhase::Started, TouchPhase::Ended);
        let (tapped, _) = read(
            &mut devices,
            &status,
            &[touch(1, down, 400.0, 90.0), touch(1, up, 400.0, 90.0)],
        );
        assert_eq!(tapped[0], InputEvent::PointerAt { x: 400.0, y: 90.0 });
        assert_eq!(tapped.len(), 3, "{tapped:?}");
        let (dragged, _) = read(
            &mut devices,
            &status,
            &[
                touch(1, down, 400.0, 90.0),
                touch(1, TouchPhase::Moved, 440.0, 90.0),
                touch(1, up, 440.0, 90.0),
            ],
        );
        assert!(dragged.is_empty(), "{dragged:?}");
    }

    #[test]
    fn a_swipe_that_is_over_within_a_frame_turns_the_view_all_the_same() {
        let mut devices = Devices::new(true);
        let status = status(PlayerActivity::OnFoot, "", &[]);
        let swipe = [
            touch(1, TouchPhase::Started, 600.0, 200.0),
            touch(1, TouchPhase::Moved, 660.0, 200.0),
            touch(1, TouchPhase::Ended, 700.0, 200.0),
        ];
        let (_, steering) = read(&mut devices, &status, &swipe);
        assert!(steering.turn_rad > 0.3, "{steering:?}");
        let (_, steering) = read(&mut devices, &status, &[]);
        assert_eq!(steering, Steering::default());
    }

    #[test]
    fn the_buttons_of_a_phone_leave_the_small_map_and_the_credits_free() {
        let status = status(PlayerActivity::OnFoot, "", &[]);
        for (width_px, height_px) in [(390, 844), (667, 375), (844, 390)] {
            let viewport = Viewport {
                width_px,
                height_px,
                scale_factor: 1.0,
            };
            let below_px = 40.0;
            let aside = Aside {
                below_px,
                ..Aside::default()
            };
            let mut devices = Devices::new(true);
            for placed in devices.widgets(&Moment::of(Some(&status), viewport, &aside)) {
                let ow_port_ui::Widget::Image {
                    height_px: side, ..
                } = placed.widget
                else {
                    continue;
                };
                let [x, y] = placed.offset_px;
                let bottom_px = y + side as f32;
                assert!(bottom_px <= height_px as f32 - below_px, "{placed:?}");
                let on_map = x < crate::play::MAP_ENDS_PX - 8.0 && y < 266.0;
                assert!(!on_map, "{width_px}: {x} {y}");
            }
        }
    }

    #[test]
    fn choosing_to_use_ones_own_words_opens_the_line_to_type_in() {
        let mut devices = Devices::default();
        let asking = status(
            PlayerActivity::OnFoot,
            "",
            &[
                "Ana Brook",
                "Yes?",
                "1 What do you do?",
                OWN_WORDS,
                "9 Back",
            ],
        );
        let (keys, _) = read(&mut devices, &asking, &[key(Key::Digit8, true)]);
        assert_eq!(keys, [key(Key::Enter, true)]);
        let (keys, _) = read(&mut devices, &asking, &[key(Key::Digit1, true)]);
        assert_eq!(keys, [key(Key::Digit1, true)]);
        // In any other list the number is a number.
        let phone = status(PlayerActivity::OnFoot, "", &["Phone", "", "8 Jobs"]);
        let (keys, _) = read(&mut devices, &phone, &[key(Key::Digit8, true)]);
        assert!(keys.contains(&key(Key::Digit8, true)), "{keys:?}");
    }

    #[test]
    fn a_word_is_spelt_without_a_keyboard_and_nobody_walks_meanwhile() {
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let spelling = Aside {
            raw_keys: true,
            spelling: Some(Spelling::Finding),
            ..Aside::default()
        };
        let frame = |devices: &mut Devices, input: &[InputEvent]| {
            let moment = Moment::of(Some(&walking), Viewport::default(), &spelling);
            devices.read(input, &moment, 0.02, &Settings::default(), (true, false))
        };
        let mut devices = Devices::default();
        let _ = read(&mut devices, &walking, &[]);
        // The first press only shows the letters: they were not there to be seen.
        let south = button(GamepadButton::South, true);
        let (keys, _) = frame(&mut devices, &[south]);
        assert!(keys.is_empty(), "{keys:?}");
        let up = button(GamepadButton::South, false);
        let (keys, steering) = frame(
            &mut devices,
            &[up, south, axis(GamepadAxis::RightStickX, 1.0)],
        );
        assert_eq!(keys, [key(Key::G, true), key(Key::G, false)]);
        assert_eq!(steering, Steering::default());
        // What is still held when the word is done is not a jump.
        let (keys, _) = read(&mut devices, &walking, &[]);
        assert!(keys.is_empty(), "{keys:?}");

        let mut devices = Devices::new(true);
        let (keys, steering) = frame(&mut devices, &[touch(1, TouchPhase::Started, 640.0, 652.0)]);
        assert_eq!(
            keys,
            [key(Key::Backspace, true), key(Key::Backspace, false)]
        );
        // A tap that is over within a frame presses no button that lies under the letters.
        let over_jump = [TouchPhase::Started, TouchPhase::Ended]
            .map(|phase| touch(2, phase, 1280.0 - 68.0, 720.0 - 68.0));
        assert_eq!(frame(&mut devices, &over_jump).0, []);
        assert_eq!(steering, Steering::default());
        let moment = Moment::of(Some(&walking), Viewport::default(), &spelling);
        assert!(devices.widgets(&moment).len() > 80);
    }

    #[test]
    fn a_gamepad_does_what_its_owner_put_on_it() {
        let mut devices = Devices::default();
        let mut settings = Settings::default();
        let every = &mut settings.pads.every;
        (every.swapped, every.look_rest_percent) = (true, 50);
        every
            .buttons
            .bind(GamepadButton::RightTrigger, GamepadButton::South);
        let aside = Aside::default();
        let frame = |devices: &mut Devices,
                     settings: &Settings,
                     status: &PlayerStatus,
                     input: &[InputEvent]| {
            let moment = Moment::of(Some(status), Viewport::default(), &aside);
            devices.read(input, &moment, 0.1, settings, (false, false))
        };
        let driving = status(PlayerActivity::Driving, "Press W and S, or E", &[]);
        let (_, steering) = frame(
            &mut devices,
            &settings,
            &driving,
            &[
                button(GamepadButton::South, true),
                axis(GamepadAxis::RightStickX, 1.0),
                axis(GamepadAxis::LeftStickX, 0.4),
            ],
        );
        assert_eq!((steering.forward, steering.right), (1.0, 1.0));
        assert_eq!(steering.turn_rad, 0.0);
        let pedals = pad::name_of(
            Key::W,
            &Moment::of(Some(&driving), Viewport::default(), &aside),
            &settings.pads.every,
        );
        assert_eq!(pedals.as_deref(), Some("A and LT"));
        // Buttons put back while one is held leave nothing held.
        settings.pads.every.buttons.reset();
        let input = [button(GamepadButton::South, false)];
        let (_, steering) = frame(&mut devices, &settings, &driving, &input);
        assert_eq!(steering.forward, 0.0);
        // One stick is enough on foot for whoever turns with it.
        settings.sides_turn = true;
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let (_, steering) = frame(&mut devices, &settings, &walking, &[]);
        assert_eq!(steering.right, 0.0);
        assert!((steering.turn_rad - 0.2).abs() < 1e-6);
    }

    #[test]
    fn a_button_being_chosen_comes_as_it_is() {
        let mut devices = Devices::default();
        let status = status(PlayerActivity::OnFoot, "", &[]);
        let aside = Aside::default();
        let moment = Moment::of(Some(&status), Viewport::default(), &aside);
        let pressed = [button(GamepadButton::West, true)];
        let settings = Settings::default();
        let (out, _) = devices.read(&pressed, &moment, 0.1, &settings, (false, true));
        assert_eq!(out, pressed);
        let let_go = [button(GamepadButton::West, false)];
        let (out, _) = devices.read(&let_go, &moment, 0.1, &settings, (false, false));
        assert_eq!(out, []);
    }

    #[test]
    fn a_gamepad_walks_jumps_and_looks_about() {
        let mut devices = Devices::default();
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let (keys, steering) = read(
            &mut devices,
            &walking,
            &[
                axis(GamepadAxis::LeftStickY, 0.5),
                axis(GamepadAxis::RightStickX, 1.0),
                button(GamepadButton::South, true),
            ],
        );
        assert_eq!(devices.using(), Device::Gamepad);
        assert_eq!(keys, vec![key(Key::Space, true)]);
        assert!(steering.forward > 0.2 && steering.forward < 0.6);
        assert!(steering.turn_rad > 0.0 && steering.right == 0.0);
        // Held, it is not pressed again, and it comes up when let go.
        let (keys, _) = read(&mut devices, &walking, &[]);
        assert_eq!(keys, vec![]);
        let (keys, _) = read(
            &mut devices,
            &walking,
            &[button(GamepadButton::South, false)],
        );
        assert_eq!(keys, vec![key(Key::Space, false)]);
        // A stick that does not quite come back to its middle is at rest.
        let (_, rest) = read(
            &mut devices,
            &walking,
            &[
                axis(GamepadAxis::LeftStickY, 0.06),
                axis(GamepadAxis::RightStickX, -0.05),
            ],
        );
        assert_eq!(rest, Steering::default());
    }

    #[test]
    fn sprinting_lasts_until_the_stick_comes_back() {
        let mut devices = Devices::default();
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let click = |pressed| button(GamepadButton::LeftStick, pressed);
        let ahead = axis(GamepadAxis::LeftStickY, 1.0);
        let (keys, _) = read(&mut devices, &walking, &[ahead, click(true)]);
        assert_eq!(keys, vec![key(Key::ShiftLeft, true)]);
        let (keys, _) = read(&mut devices, &walking, &[click(false)]);
        assert_eq!(keys, vec![]);
        let (keys, _) = read(
            &mut devices,
            &walking,
            &[axis(GamepadAxis::LeftStickY, 0.0)],
        );
        assert_eq!(keys, vec![key(Key::ShiftLeft, false)]);
    }

    #[test]
    fn triggers_drive_a_car_and_lift_a_helicopter() {
        let mut devices = Devices::default();
        let pulled = [
            axis(GamepadAxis::RightTrigger, 0.8),
            axis(GamepadAxis::LeftStickX, -1.0),
        ];
        let driving = status(PlayerActivity::Driving, "Press E to get out", &[]);
        let (keys, steering) = read(&mut devices, &driving, &pulled);
        assert_eq!(keys, vec![]);
        assert!(steering.forward > 0.7 && steering.right < -0.9);
        let flying = status(PlayerActivity::Helicopter, "", &[]);
        read(
            &mut devices,
            &flying,
            &[axis(GamepadAxis::RightTrigger, 0.0)],
        );
        let (keys, steering) = read(&mut devices, &flying, &pulled);
        assert_eq!(keys, vec![key(Key::Space, true)]);
        assert_eq!(steering.forward, 0.0);
        // The stick pulled back brings an aeroplane's nose up.
        let mut devices = Devices::default();
        let plane = status(PlayerActivity::Flying, "", &[]);
        let back = [axis(GamepadAxis::LeftStickY, -0.9)];
        let (keys, steering) = read(&mut devices, &plane, &back);
        assert_eq!(keys, vec![key(Key::Space, true)]);
        assert_eq!(steering.forward, 0.0);
    }

    #[test]
    fn a_gamepad_and_a_screen_work_every_control_of_a_machine() {
        let working = status(PlayerActivity::Operating, "Press F to dig", &[]);
        let mut devices = Devices::default();
        let pushed = [
            axis(GamepadAxis::LeftStickY, 1.0),
            axis(GamepadAxis::LeftStickX, 1.0),
            axis(GamepadAxis::LeftTrigger, 1.0),
            button(GamepadButton::RightShoulder, true),
            button(GamepadButton::North, true),
            button(GamepadButton::West, true),
        ];
        let (keys, steering) = read(&mut devices, &working, &pushed);
        assert!(
            steering.forward > 0.5 && steering.right > 0.5,
            "{steering:?}"
        );
        for wanted in [Key::C, Key::G, Key::F, Key::E] {
            assert!(keys.contains(&key(wanted, true)), "{wanted:?} in {keys:?}");
        }
        let raised = [
            axis(GamepadAxis::LeftTrigger, 0.0),
            axis(GamepadAxis::RightTrigger, 1.0),
        ];
        let (keys, _) = read(&mut devices, &working, &raised);
        assert!(keys.contains(&key(Key::Space, true)), "{keys:?}");

        let mut devices = Devices::new(true);
        let pushed = [
            touch(1, TouchPhase::Started, 120.0, 560.0),
            touch(1, TouchPhase::Moved, 150.0, 480.0),
        ];
        let (_, steering) = read(&mut devices, &working, &pushed);
        assert!(
            steering.forward > 0.5 && steering.right > 0.1,
            "{steering:?}"
        );
        let aside = Aside::default();
        let moment = Moment::of(Some(&working), Viewport::default(), &aside);
        let names = [Key::Space, Key::C, Key::G, Key::F, Key::E].map(|key| {
            touch::name_of(key, &moment).unwrap_or_else(|| panic!("{key:?} has no button"))
        });
        assert_eq!(names, ["Up", "Down", "Hook", "Dig", "Out"]);
    }

    #[test]
    fn a_gamepad_goes_through_a_list() {
        let mut devices = Devices::default();
        let shop = status(
            PlayerActivity::OnFoot,
            "",
            &["Cafe", "Welcome", "1 Coffee", "2 Pie", "0 Leave"],
        );
        let tap = |which| [button(which, true), button(which, false)];
        // The mark starts at the first line and is shown there.
        read(
            &mut devices,
            &shop,
            &[button(GamepadButton::DpadDown, true)],
        );
        read(
            &mut devices,
            &shop,
            &[button(GamepadButton::DpadDown, false)],
        );
        let shown = devices
            .reword(&shop, Viewport::default(), &Settings::default())
            .unwrap();
        assert_eq!(shown.panel[3], "> 2 Pie");
        let (keys, _) = read(&mut devices, &shop, &[button(GamepadButton::South, true)]);
        assert_eq!(keys, vec![key(Key::Digit2, true)]);
        read(&mut devices, &shop, &[button(GamepadButton::South, false)]);
        let (keys, _) = read(&mut devices, &shop, &[button(GamepadButton::East, true)]);
        assert_eq!(keys, vec![key(Key::Digit0, true)]);
        // Pressed and let go within a frame, nothing is left down.
        read(&mut devices, &shop, &tap(GamepadButton::East));
        let (keys, _) = read(&mut devices, &shop, &[]);
        assert!(!keys.contains(&key(Key::Digit0, true)));
    }

    #[test]
    fn choosing_a_line_does_not_jump_as_the_list_closes() {
        let mut devices = Devices::default();
        let shop = status(PlayerActivity::OnFoot, "", &["Cafe", "", "1 Coffee"]);
        let street = status(PlayerActivity::OnFoot, "", &[]);
        let (keys, _) = read(&mut devices, &shop, &[button(GamepadButton::South, true)]);
        assert_eq!(keys, vec![key(Key::Digit1, true)]);
        let (keys, _) = read(&mut devices, &street, &[]);
        assert_eq!(keys, vec![], "held since before the list closed");
        read(
            &mut devices,
            &street,
            &[button(GamepadButton::South, false)],
        );
        let (keys, _) = read(&mut devices, &street, &[button(GamepadButton::South, true)]);
        assert_eq!(keys, vec![key(Key::Space, true)]);
    }

    #[test]
    fn prompts_name_what_is_in_hand() {
        let mut devices = Devices::default();
        let near = status(
            PlayerActivity::OnFoot,
            "Press E to drive, or C with E to untie the rope",
            &[],
        );
        assert_eq!(
            devices.reword(&near, Viewport::default(), &Settings::default()),
            None
        );
        read(&mut devices, &near, &[button(GamepadButton::Select, true)]);
        let told = devices
            .reword(&near, Viewport::default(), &Settings::default())
            .unwrap();
        assert_eq!(
            told.prompt,
            "Press X to drive, or B with X to untie the rope"
        );
        read(
            &mut devices,
            &near,
            &[touch(1, TouchPhase::Started, 640.0, 200.0)],
        );
        let told = devices
            .reword(&near, Viewport::default(), &Settings::default())
            .unwrap();
        assert_eq!(
            told.prompt,
            "Tap Use to drive, or Duck with Use to untie the rope"
        );
        read(&mut devices, &near, &[key(Key::W, true)]);
        assert_eq!(devices.using(), Device::Keyboard);
        assert_eq!(
            devices.widgets(&Moment::of(
                Some(&near),
                Viewport::default(),
                &Aside::default()
            )),
            vec![]
        );
    }

    #[test]
    fn one_thumb_walks_while_the_other_looks_and_jumps() {
        let mut devices = Devices::new(true);
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let (_, still) = read(
            &mut devices,
            &walking,
            &[
                touch(1, TouchPhase::Started, 150.0, 550.0),
                touch(2, TouchPhase::Started, 800.0, 200.0),
            ],
        );
        assert_eq!(still, Steering::default());
        let (keys, moving) = read(
            &mut devices,
            &walking,
            &[
                touch(1, TouchPhase::Moved, 150.0, 510.0),
                touch(2, TouchPhase::Moved, 840.0, 200.0),
            ],
        );
        assert_eq!(keys, vec![]);
        assert!(moving.forward > 0.4 && moving.forward < 0.9);
        assert!(moving.turn_rad > 0.0 && moving.tilt_rad == 0.0);
        // Pushed well past the rim it runs.
        let (keys, _) = read(
            &mut devices,
            &walking,
            &[
                touch(1, TouchPhase::Moved, 150.0, 430.0),
                touch(2, TouchPhase::Ended, 840.0, 200.0),
            ],
        );
        assert_eq!(keys, vec![key(Key::ShiftLeft, true)]);
        // The jump button, down in the right corner, held and let go.
        let jump = touch(3, TouchPhase::Started, 1_210.0, 650.0);
        let (keys, _) = read(&mut devices, &walking, &[jump]);
        assert_eq!(keys, vec![key(Key::Space, true)]);
        let (keys, _) = read(
            &mut devices,
            &walking,
            &[touch(3, TouchPhase::Ended, 1_210.0, 650.0)],
        );
        assert_eq!(keys, vec![key(Key::Space, false)]);
        // A tap within one frame is not lost.
        let (keys, _) = read(
            &mut devices,
            &walking,
            &[jump, touch(3, TouchPhase::Ended, 1_210.0, 650.0)],
        );
        assert_eq!(keys, vec![key(Key::Space, true), key(Key::Space, false)]);
        let shown = devices.widgets(&Moment::of(
            Some(&walking),
            Viewport::default(),
            &Aside::default(),
        ));
        assert!(shown.len() > 10);
    }

    #[test]
    fn a_line_of_a_list_is_chosen_by_touching_it() {
        let mut devices = Devices::new(true);
        let shop = status(
            PlayerActivity::OnFoot,
            "",
            &["Cafe", "Welcome", "1 Coffee", "2 Pie", "0 Leave"],
        );
        let at = crate::play::panel_line_middle_px(3, shop.panel.len());
        let (keys, _) = read(
            &mut devices,
            &shop,
            &[
                touch(4, TouchPhase::Started, 80.0, at),
                touch(4, TouchPhase::Ended, 80.0, at),
            ],
        );
        assert_eq!(keys, vec![key(Key::Digit2, true), key(Key::Digit2, false)]);
    }

    /// The wheel of somebody who carries two things.
    const WHEEL: [&str; 6] = [
        crate::play::WHEEL_HEADING,
        "",
        "1 Wooden bat",
        "2 Binoculars",
        "9 Empty hands",
        "0 Close",
    ];

    fn bag_at(devices: &mut Devices, walking: &PlayerStatus) -> (f32, f32) {
        let aside = Aside::default();
        let moment = Moment::of(Some(walking), Viewport::default(), &aside);
        let shown = devices.widgets(&moment);
        let found = shown.iter().find_map(|placed| match &placed.widget {
            ow_port_ui::Widget::Text { text, .. } if text == "Bag" => Some(placed.offset_px),
            _ => None,
        });
        found.map(|[x, y]| (x + 10.0, y + 6.0)).expect("a button")
    }

    #[test]
    fn a_finger_held_on_the_bag_slides_to_what_is_to_be_held() {
        let mut devices = Devices::new(true);
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let wheel = status(PlayerActivity::OnFoot, "", &WHEEL);
        let (x, y) = bag_at(&mut devices, &walking);
        let mut keys = read(
            &mut devices,
            &walking,
            &[touch(1, TouchPhase::Started, x, y)],
        )
        .0;
        for _ in 0..6 {
            keys.extend(read(&mut devices, &walking, &[]).0);
        }
        assert_eq!(keys, vec![key(Key::Tab, true)]);
        read(&mut devices, &wheel, &[]);
        read(
            &mut devices,
            &wheel,
            &[touch(1, TouchPhase::Moved, 800.0, 420.0)],
        );
        let aside = Aside::default();
        let moment = Moment::of(Some(&wheel), Viewport::default(), &aside);
        assert_eq!(devices.at_line(&moment), Some(3));
        let (keys, _) = read(
            &mut devices,
            &wheel,
            &[touch(1, TouchPhase::Ended, 800.0, 420.0)],
        );
        assert!(keys.contains(&key(Key::Digit2, true)), "{keys:?}");
    }

    #[test]
    fn what_is_on_the_wheel_is_tapped() {
        let mut devices = Devices::new(true);
        let wheel = status(PlayerActivity::OnFoot, "", &WHEEL);
        for (at, wanted) in [
            ((640.0, 210.0), Key::Digit1),
            ((770.0, 435.0), Key::Digit2),
            ((510.0, 435.0), Key::Digit9),
            ((640.0, 360.0), Key::Digit0),
        ] {
            let tap = [
                touch(1, TouchPhase::Started, at.0, at.1),
                touch(1, TouchPhase::Ended, at.0, at.1),
            ];
            let (keys, _) = read(&mut devices, &wheel, &tap);
            assert_eq!(keys, vec![key(wanted, true), key(wanted, false)]);
        }
    }

    #[test]
    fn a_stick_points_round_the_wheel_and_turns_the_view_only_after_it_rested() {
        let mut devices = Devices::new(false);
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let wheel = status(PlayerActivity::OnFoot, "", &WHEEL);
        let points = [
            axis(GamepadAxis::RightStickX, 0.9),
            axis(GamepadAxis::RightStickY, -0.4),
        ];
        let (_, steering) = read(&mut devices, &wheel, &points);
        assert_eq!(steering.turn_rad, 0.0);
        let (keys, _) = read(&mut devices, &wheel, &[button(GamepadButton::South, true)]);
        assert!(keys.contains(&key(Key::Digit2, true)), "{keys:?}");
        let (_, still) = read(&mut devices, &walking, &[]);
        assert_eq!(still.turn_rad, 0.0);
        let rests = [
            axis(GamepadAxis::RightStickX, 0.0),
            axis(GamepadAxis::RightStickY, 0.0),
        ];
        read(&mut devices, &walking, &rests);
        let (_, turns) = read(
            &mut devices,
            &walking,
            &[axis(GamepadAxis::RightStickX, 0.9)],
        );
        assert!(turns.turn_rad > 0.0);
    }

    #[test]
    fn one_hand_on_a_gamepad_walks_looks_and_goes_through_lists() {
        let mut settings = Settings::default();
        settings.pads.every.hand = crate::settings::PadHand::Left;
        let mut devices = Devices::new(false);
        let aside = Aside::default();
        let mut read = |status: &PlayerStatus, input: &[InputEvent]| {
            let moment = Moment::of(Some(status), Viewport::default(), &aside);
            devices.read(input, &moment, 0.1, &settings, (false, false))
        };
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let push = [axis(GamepadAxis::LeftStickY, 0.9)];
        let (_, walks) = read(&walking, &push);
        assert!(walks.forward > 0.5 && walks.tilt_rad == 0.0);
        let (_, looks) = read(&walking, &[button(GamepadButton::LeftTrigger, true)]);
        assert!(looks.forward == 0.0 && looks.tilt_rad != 0.0, "{looks:?}");
        read(
            &walking,
            &[
                button(GamepadButton::LeftTrigger, false),
                axis(GamepadAxis::LeftStickY, 0.0),
            ],
        );
        // The shoulder uses what is near, as the button for it does with two hands.
        let (keys, _) = read(&walking, &[button(GamepadButton::LeftShoulder, true)]);
        assert_eq!(keys, vec![key(Key::E, true)]);
        read(&walking, &[button(GamepadButton::LeftShoulder, false)]);
        let shop = status(
            PlayerActivity::OnFoot,
            "",
            &["Cafe", "", "1 Coffee", "2 Pie", "0 Leave"],
        );
        read(&shop, &[axis(GamepadAxis::LeftStickY, -0.9)]);
        let (keys, _) = read(&shop, &[button(GamepadButton::LeftShoulder, true)]);
        assert!(keys.contains(&key(Key::Digit2, true)), "{keys:?}");
    }

    #[test]
    fn one_thumb_walks_and_turns() {
        let mut settings = Settings::default();
        settings.touch.one_thumb = true;
        let mut devices = Devices::new(true);
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let aside = Aside::default();
        let moment = Moment::of(Some(&walking), Viewport::default(), &aside);
        let mut read = |input: &[InputEvent]| {
            devices
                .read(input, &moment, 0.1, &settings, (false, false))
                .1
        };
        read(&[touch(1, TouchPhase::Started, 500.0, 450.0)]);
        let moving = read(&[touch(1, TouchPhase::Moved, 540.0, 410.0)]);
        assert!(moving.forward > 0.3 && moving.turn_rad > 0.0, "{moving:?}");
    }

    #[test]
    fn a_camera_of_its_own_is_pulled_and_pinched() {
        let mut devices = Devices::new(true);
        let aside = Aside::default();
        let moment = Moment::of(None, Viewport::default(), &aside);
        let start = |id, x| touch(id, TouchPhase::Started, x, 360.0);
        let to = |id, x| touch(id, TouchPhase::Moved, x, 360.0);
        devices.read(
            &[start(1, 600.0)],
            &moment,
            0.1,
            &Settings::default(),
            (false, false),
        );
        let (_, one) = devices.read(
            &[to(1, 672.0)],
            &moment,
            0.1,
            &Settings::default(),
            (false, false),
        );
        assert!((one.pulled.0 - 0.1).abs() < 1e-5 && one.turn_rad == 0.0);
        devices.read(
            &[start(2, 772.0)],
            &moment,
            0.1,
            &Settings::default(),
            (false, false),
        );
        let (events, two) = devices.read(
            &[to(1, 622.0), to(2, 822.0)],
            &moment,
            0.1,
            &Settings::default(),
            (false, false),
        );
        assert_eq!(events, vec![InputEvent::Pinch { scale: 2.0 }]);
        assert_eq!(two.pulled, (0.0, 0.0));
    }

    #[test]
    fn losing_the_window_lets_everything_go() {
        let mut devices = Devices::default();
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let held = [
            button(GamepadButton::South, true),
            axis(GamepadAxis::LeftStickY, 1.0),
        ];
        read(&mut devices, &walking, &held);
        let away = InputEvent::Focus { focused: false };
        let (keys, steering) = read(&mut devices, &walking, &[away]);
        assert_eq!(keys, vec![away, key(Key::Space, false)]);
        assert_eq!(steering, Steering::default());
    }

    #[test]
    fn a_letter_that_is_asked_for_has_a_button_on_a_screen() {
        let labels = |activity, prompt| -> Vec<String> {
            let (status, aside) = (status(activity, prompt, &[]), Aside::default());
            let moment = Moment::of(Some(&status), Viewport::default(), &aside);
            let mut devices = Devices::new(true);
            let texts = devices.widgets(&moment).into_iter();
            texts
                .filter_map(|placed| match placed.widget {
                    ow_port_ui::Widget::Text { text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        };
        let has = |labels: &[String], wanted: &str| labels.iter().any(|label| label == wanted);
        let in_cab = "To the pier: 1.2 km. Press E to get out, Q to be there at once";
        let cab = labels(PlayerActivity::OnBus, in_cab);
        assert!(
            has(&cab, "Out") && has(&cab, "Q") && !has(&cab, "E"),
            "{cab:?}"
        );
        let bucket = "Press F to let the water bucket down, E to jump out";
        let helicopter = labels(PlayerActivity::Helicopter, bucket);
        assert!(has(&helicopter, "F"), "{helicopter:?}");
        let playing = labels(PlayerActivity::AtGame, "Press Q to throw");
        assert!(has(&playing, "Play") && !has(&playing, "Q"), "{playing:?}");
        // Two at once: a finger holds the one while another taps the other.
        let in_car = "Press E to get out, or C with E to sleep in the car";
        let car = labels(PlayerActivity::Driving, in_car);
        assert!(has(&car, "Out") && has(&car, "C"), "{car:?}");
        // Neither of these has a button in a car: both get one.
        let lifted = "Press Q to fill your balloons. C with Q for more";
        let car = labels(PlayerActivity::Driving, lifted);
        assert!(has(&car, "Q") && has(&car, "C"), "{car:?}");
        // What a rider does with their weight has no key that is asked for, and no stick.
        let bike = labels(PlayerActivity::Riding, "");
        assert!(has(&bike, "Lift") && has(&bike, "Lean"), "{bike:?}");
    }

    #[test]
    fn whoever_is_in_a_fight_has_a_button_to_guard_with_on_a_screen() {
        let labels = |fights, prompt| -> Vec<String> {
            let status = status(PlayerActivity::OnFoot, prompt, &[]);
            let aside = Aside {
                fights,
                ..Aside::default()
            };
            let moment = Moment::of(Some(&status), Viewport::default(), &aside);
            let buttons = Devices::new(true).widgets(&moment).into_iter();
            buttons
                .filter_map(|placed| match placed.widget {
                    ow_port_ui::Widget::Text { text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        };
        assert!(labels(true, "").contains(&"Guard".to_owned()));
        assert!(!labels(false, "").contains(&"Guard".to_owned()));
        // What is asked for comes first: there is one place for both.
        let asked = labels(true, "Press 3 to fill it up");
        assert!(asked.contains(&"3".to_owned()) && !asked.contains(&"Guard".to_owned()));
    }

    #[test]
    fn a_player_taking_pictures_has_the_controls_of_a_camera() {
        let driving = status(PlayerActivity::Driving, "Press 3 to fill it up", &[]);
        let pictures = Aside {
            picturing: true,
            watching: false,
            ..Aside::default()
        };
        let moment = Moment::of(Some(&driving), Viewport::default(), &pictures);
        let mut devices = Devices::new(true);
        let labels: Vec<String> = devices
            .widgets(&moment)
            .into_iter()
            .filter_map(|placed| match placed.widget {
                ow_port_ui::Widget::Text { text, .. } => Some(text),
                _ => None,
            })
            .collect();
        for wanted in ["Take", "Closer", "Leave"] {
            assert!(labels.iter().any(|label| label == wanted), "{labels:?}");
        }
        assert!(!labels.iter().any(|label| label == "Brake"), "{labels:?}");
        // The triggers of a gamepad change the lens, not the car's speed.
        let pulled = InputEvent::GamepadAxis {
            gamepad: 0,
            axis: GamepadAxis::RightTrigger,
            value: 1.0,
        };
        let (keys, steering) = devices.read(
            &[pulled],
            &moment,
            0.02,
            &Settings::default(),
            (false, false),
        );
        assert!(keys.contains(&InputEvent::Key {
            key: Key::R,
            pressed: true
        }));
        assert_eq!(steering.forward, 0.0);
    }

    fn typed(
        devices: &mut Devices,
        settings: &Settings,
        raw: bool,
        keys: &[(Key, bool)],
    ) -> Vec<(Key, bool)> {
        let input: Vec<InputEvent> = keys
            .iter()
            .map(|(key, pressed)| InputEvent::Key {
                key: *key,
                pressed: *pressed,
            })
            .collect();
        let aside = Aside::default();
        let moment = Moment::of(None, Viewport::default(), &aside);
        let (out, _) = devices.read(&input, &moment, 0.02, settings, (raw, false));
        out.into_iter()
            .filter_map(|event| match event {
                InputEvent::Key { key, pressed } => Some((key, pressed)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_players_own_keys_do_what_they_chose_and_are_let_go_as_pressed() {
        let mut settings = Settings::default();
        settings.keys.bind(Key::E, Key::J);
        let mut devices = Devices::default();
        let pressed = typed(&mut devices, &settings, false, &[(Key::J, true)]);
        assert_eq!(pressed, [(Key::E, true)]);
        // Typing begins while it is held: it is still let go as it was.
        let let_go = typed(
            &mut devices,
            &settings,
            true,
            &[(Key::J, false), (Key::J, true)],
        );
        assert_eq!(let_go, [(Key::E, false), (Key::J, true)]);
        let told = devices
            .reword(
                &status(PlayerActivity::OnFoot, "Press E to open the door", &[]),
                Viewport::default(),
                &settings,
            )
            .unwrap();
        assert_eq!(told.prompt, "Press J to open the door");
    }

    #[test]
    fn running_can_be_begun_and_stopped_with_a_press() {
        let settings = Settings {
            run_toggles: true,
            ..Settings::default()
        };
        let mut devices = Devices::default();
        let tap = [(Key::ShiftLeft, true), (Key::ShiftLeft, false)];
        for running in [true, false, true] {
            let out = typed(&mut devices, &settings, false, &tap);
            assert_eq!(out, [(Key::ShiftLeft, running)]);
        }
    }

    #[test]
    fn one_hand_turns_with_its_keys_and_holds_nothing_down() {
        let mut settings = Settings::default();
        settings.set_hands(crate::settings::Hands::Right);
        let mut devices = Devices::default();
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let driving = status(PlayerActivity::Driving, "", &[]);
        let aside = Aside::default();
        let mut tap = |status: &PlayerStatus, tapped: Key| {
            let moment = Moment::of(Some(status), Viewport::default(), &aside);
            let input = [key(tapped, true), key(tapped, false)];
            devices
                .read(&input, &moment, 0.02, &settings, (false, false))
                .0
        };
        let turned = [key(Key::ArrowLeft, true), key(Key::ArrowLeft, false)];
        assert_eq!(tap(&walking, Key::J), turned);
        let steered = [key(Key::A, true), key(Key::A, false)];
        assert_eq!(tap(&driving, Key::J), steered);
        // Crouched until it is pressed again, even from a car.
        assert_eq!(tap(&walking, Key::N), [key(Key::C, true)]);
        assert_eq!(tap(&driving, Key::N).first(), Some(&key(Key::C, false)));
        assert_eq!(tap(&walking, Key::ShiftRight), [key(Key::ShiftLeft, true)]);
    }

    #[test]
    fn a_wheel_drives_and_its_pedals_are_no_sticks() {
        let mut settings = Settings::default();
        settings.rigs.wheel = Rig::read("right 7 0 0 1 faster 7 2 1 -1");
        let driving = status(PlayerActivity::Driving, "", &[]);
        let aside = Aside::default();
        let moment = Moment::of(Some(&driving), Viewport::default(), &aside);
        let lever = |axis: u32, value: f32| InputEvent::DeviceAxis {
            gamepad: 0,
            make: 7,
            axis,
            value,
        };
        let input = [
            lever(0, 0.25),
            axis(GamepadAxis::LeftStickX, 0.25),
            lever(2, 0.0),
            axis(GamepadAxis::RightStickX, 1.0),
        ];
        let mut devices = Devices::default();
        let (_, steering) = devices.read(&input, &moment, 0.02, &settings, (false, false));
        assert_eq!((steering.right, steering.forward), (0.25, 0.5));
        assert_eq!(steering.turn_rad, 0.0);
        // Unplugged, it lets the car roll.
        let gone = [InputEvent::DeviceGone { gamepad: 0 }];
        let (_, steering) = devices.read(&gone, &moment, 0.02, &settings, (false, false));
        assert_eq!(steering, Steering::default());
    }

    #[test]
    fn each_gamepad_answers_as_it_was_set_and_from_its_first_press() {
        use crate::settings::Curve;
        let mut settings = Settings::default();
        settings.pads.set_own(7, true);
        let own = settings.pads.of_mut(Some(7));
        own.steer = Curve::Finer;
        (own.move_rest_percent, own.full_percent) = (20, 80);
        own.buttons.bind(GamepadButton::West, GamepadButton::East);
        let aside = Aside::default();
        let driving = status(PlayerActivity::Driving, "", &[]);
        let moment = Moment::of(Some(&driving), Viewport::default(), &aside);
        let from = |gamepad, value| InputEvent::GamepadAxis {
            gamepad,
            axis: GamepadAxis::LeftStickX,
            value,
        };
        let mut devices = Devices::default();
        let came = InputEvent::DeviceCame {
            gamepad: 1,
            make: 7,
        };
        let mut read =
            |input: &[InputEvent]| devices.read(input, &moment, 0.02, &settings, (false, false));
        let (keys, _) = read(&[
            came,
            InputEvent::GamepadButton {
                gamepad: 1,
                button: GamepadButton::East,
                pressed: true,
            },
        ]);
        assert_eq!(keys, [key(Key::E, true)]);
        let mut right = |gamepad, value| read(&[from(gamepad, value)]).1.right;
        assert!((right(1, 0.5) - 0.25).abs() < 1e-6);
        assert_eq!(right(1, 0.8), 1.0);
        assert_eq!(right(1, 0.18), 0.0);
        // Another one is held as every other is.
        let usual = right(0, 0.5);
        assert!((usual - 0.35 / 0.85).abs() < 1e-6, "{usual}");
        assert_eq!(devices.in_hand(false).make, None);
        assert_eq!(devices.in_hand(false).away, Some((0.5, 0.0)));
    }

    #[test]
    fn a_phone_that_is_tilted_steers_until_a_thumb_does() {
        use crate::settings::{Tilting, TouchProfile};
        let settings = Settings {
            touch: TouchProfile {
                tilting: Tilting::Ground,
                ..TouchProfile::default()
            },
            ..Settings::default()
        };
        let aside = Aside::default();
        let driving = status(PlayerActivity::Driving, "", &[]);
        let moment = Moment::of(Some(&driving), Viewport::default(), &aside);
        let mut devices = Devices::new(true);
        let mut right = |input: &[InputEvent]| {
            let read = devices.read(input, &moment, 0.2, &settings, (false, false));
            read.1.right
        };
        // Its right side is well down.
        let leant = InputEvent::Tilted {
            up: [-0.7, 0.5, 0.5],
        };
        assert_eq!(right(&[leant]), 1.0);
        let thumb = [
            touch(1, TouchPhase::Started, 100.0, 600.0),
            touch(1, TouchPhase::Moved, 20.0, 600.0),
        ];
        assert_eq!(right(&thumb), -1.0);
        assert_eq!(right(&[touch(1, TouchPhase::Ended, 20.0, 600.0)]), 1.0);
        assert_eq!(right(&[key(Key::W, true)]), 0.0);
        assert_eq!(right(&[InputEvent::TiltRefused, thumb[0]]), 0.0);
    }

    #[test]
    fn looking_is_as_fast_as_the_player_likes_and_the_other_way_up() {
        let settings = Settings {
            look_percent: 50,
            inverted: true,
            ..Settings::default()
        };
        let aside = Aside::default();
        let moment = Moment::of(None, Viewport::default(), &aside);
        let moved = InputEvent::PointerMoved { dx: 10.0, dy: 4.0 };
        let (out, _) = Devices::default().read(&[moved], &moment, 0.02, &settings, (false, false));
        assert_eq!(out, [InputEvent::PointerMoved { dx: 5.0, dy: -2.0 }]);
        // That was the mouse. A gamepad and a finger have their own.
        let mut settings = Settings::default();
        settings.pads.every.look_percent = 50;
        settings.pads.every.inverted = true;
        settings.touch.look_percent = 200;
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let moment = Moment::of(Some(&walking), Viewport::default(), &aside);
        let looked = |settings: &Settings, input: &[InputEvent]| {
            let mut devices = Devices::default();
            let (_, steering) = devices.read(input, &moment, 0.1, settings, (false, false));
            (steering.turn_rad, steering.tilt_rad)
        };
        let usual = Settings::default();
        for (input, turn, tilt) in [
            (
                [
                    axis(GamepadAxis::RightStickX, 0.7),
                    axis(GamepadAxis::RightStickY, 0.7),
                ],
                0.5,
                -0.5,
            ),
            (
                [
                    touch(1, TouchPhase::Started, 900.0, 200.0),
                    touch(1, TouchPhase::Moved, 930.0, 180.0),
                ],
                2.0,
                2.0,
            ),
        ] {
            let ((x, y), (was_x, was_y)) = (looked(&settings, &input), looked(&usual, &input));
            assert!(was_x > 0.0 && was_y > 0.0);
            assert!((x - was_x * turn).abs() < 1e-9 && (y - was_y * tilt).abs() < 1e-9);
        }
    }

    #[test]
    fn a_screen_offers_runs_in_a_challenge_and_what_a_replay_needs_in_one() {
        let labels = |status: &PlayerStatus, aside: &Aside| -> Vec<String> {
            let moment = Moment::of(Some(status), Viewport::default(), aside);
            let widgets = Devices::new(true).widgets(&moment).into_iter();
            widgets
                .filter_map(|placed| match placed.widget {
                    ow_port_ui::Widget::Text { text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        };
        let has = |labels: &[String], wanted: &str| labels.iter().any(|label| label == wanted);
        let mut running = status(PlayerActivity::Driving, "", &[]);
        assert!(!has(&labels(&running, &Aside::default()), "Runs"));
        running.attempt = Some(ow_session::AttemptStatus {
            chosen: false,
            id: "dash".to_owned(),
            course: 1,
            clock_s: 0.0,
            finish: None,
        });
        assert!(has(&labels(&running, &Aside::default()), "Runs"));
        let watching = Aside {
            watching: true,
            ..Aside::default()
        };
        let shown = labels(&running, &watching);
        for wanted in ["Pause", "On", "Back", "Leave", "View"] {
            assert!(has(&shown, wanted), "{shown:?}");
        }
        assert!(!has(&shown, "Brake"), "{shown:?}");
    }

    #[test]
    fn an_open_map_has_the_screen_to_itself_unless_the_player_drives() {
        let labels = |activity: PlayerActivity| -> Vec<String> {
            let status = status(activity, "", &[]);
            let aside = Aside {
                mapped: true,
                ..Aside::default()
            };
            let moment = Moment::of(Some(&status), Viewport::default(), &aside);
            let keys = [Key::T, Key::M, Key::Escape, Key::Space];
            let names = keys.map(|key| touch::name_of(key, &moment));
            names.into_iter().flatten().collect()
        };
        assert_eq!(labels(PlayerActivity::OnFoot), ["Find", "Map", "Menu"]);
        assert_eq!(labels(PlayerActivity::Driving).len(), 4);
    }

    #[test]
    fn a_screen_offers_the_way_into_the_world_and_out_of_it() {
        let labels = |status: Option<&PlayerStatus>, door: DoorStands| -> Vec<String> {
            let aside = Aside {
                door,
                ..Aside::default()
            };
            let moment = Moment::of(status, Viewport::default(), &aside);
            let widgets = Devices::new(true).widgets(&moment).into_iter();
            widgets
                .filter_map(|placed| match placed.widget {
                    ow_port_ui::Widget::Text { text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        };
        let has = |labels: &[String], wanted: &str| labels.iter().any(|label| label == wanted);
        let outside = labels(None, DoorStands::Outside);
        assert!(
            has(&outside, "Go in") && has(&outside, "Find"),
            "{outside:?}"
        );
        assert!(!has(&labels(None, DoorStands::Shut), "Go in"));
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        // Out of it, and to all else, leads the menu.
        assert!(has(&labels(Some(&walking), DoorStands::Inside), "Menu"));
    }

    #[test]
    fn a_mouse_and_the_arrows_choose_from_a_list_in_play() {
        let shop = status(
            PlayerActivity::OnFoot,
            "",
            &["Shop", "Hats", "1 Red hat", "2 Blue hat", "0 Leave"],
        );
        let mut devices = Devices::default();
        let (keys, _) = read(
            &mut devices,
            &shop,
            &[
                key(Key::ArrowDown, true),
                key(Key::ArrowDown, false),
                key(Key::ArrowDown, true),
            ],
        );
        assert!(
            keys.iter()
                .all(|event| !matches!(event, InputEvent::Key { pressed: true, .. })),
            "the view does not turn: {keys:?}"
        );
        let told = devices
            .reword(&shop, Viewport::default(), &Settings::default())
            .unwrap();
        assert_eq!(told.panel[3], "> 2 Blue hat");
        let (keys, _) = read(&mut devices, &shop, &[key(Key::Enter, true)]);
        assert_eq!(keys, [key(Key::Digit2, true), key(Key::Digit2, false)]);
        // With no list open they are the keys they were.
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let (keys, _) = read(&mut devices, &walking, &[key(Key::ArrowDown, true)]);
        assert_eq!(keys, [key(Key::ArrowDown, true)]);
    }

    #[test]
    fn every_way_to_play_opens_the_menu() {
        let walking = status(PlayerActivity::OnFoot, "", &[]);
        let mut pad = Devices::default();
        let (keys, _) = read(&mut pad, &walking, &[button(GamepadButton::Start, true)]);
        assert_eq!(keys, [key(Key::Escape, true)]);
        let screen = Devices::new(true);
        let name = |of: Key| {
            screen.name_of(
                of,
                PlayerActivity::OnFoot,
                Viewport::default(),
                &Settings::default(),
            )
        };
        assert_eq!(name(Key::Escape).as_deref(), Some("Menu"));
        // What has no button of its own is in there.
        assert_eq!(name(Key::Y).as_deref(), Some("Menu"));
        assert_eq!(name(Key::E).as_deref(), Some("Use"));
    }

    #[test]
    fn a_call_is_answered_on_anything() {
        let ringing = "Ada is calling. Press N to answer.";
        let (told, size) = (Settings::default(), Viewport::default());
        let walking = status(PlayerActivity::OnFoot, ringing, &[]);
        let driving = status(PlayerActivity::Driving, ringing, &[]);
        for status in [&walking, &driving] {
            let mut pad = Devices::default();
            let (keys, _) = read(&mut pad, status, &[button(GamepadButton::DpadRight, true)]);
            assert_eq!(keys, [key(Key::N, true)]);
            let asked = pad.reword(status, size, &told).unwrap().prompt;
            assert_eq!(asked, "Ada is calling. Press D-pad right to answer.");
            let asked = Devices::new(true).reword(status, size, &told);
            assert_eq!(
                asked.unwrap().prompt,
                "Ada is calling. Tap Phone to answer."
            );
        }
        let quiet = status(PlayerActivity::OnFoot, "", &[]);
        let mut pad = Devices::default();
        let (keys, _) = read(&mut pad, &quiet, &[button(GamepadButton::DpadRight, true)]);
        assert_ne!(keys, [key(Key::N, true)]);
    }
}
