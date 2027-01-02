//! The client side of play: the player's controls and the camera that
//! follows them.

use super::chase::{Chase, Course};
use super::film::Film;
use super::key_wheel::KeyWheel;
use super::level::Level;
use crate::{Alphabet, Spelling, Steering};
use ow_character::{Blocked, CameraKind, CameraRig, Ground, LEANS_OUT_M, Surroundings};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_platform::{InputEvent, Key, PointerButton};
use ow_session::{PlayerActivity, PlayerInput};

/// How far the camera turns for one logical pixel of pointer movement, in radians.
const LOOK_RAD_PER_PX: f64 = 0.0045;
/// How fast the arrow keys turn the camera, in radians per second.
const KEY_TURN_RAD_S: f64 = 1.8;
/// How much one line of scrolling moves the camera in or out.
const ZOOM_PER_LINE: f64 = 0.9;
/// How far above a person's feet the camera aims, in metres.
const PERSON_FOCUS_M: f64 = 1.65;
/// How quickly the camera goes down with someone who crouches, per second.
const LOWERS_PER_S: f64 = 9.0;
/// How far above a vehicle's balance point the camera aims, in metres.
const VEHICLE_FOCUS_M: f64 = 1.0;
/// How far behind a vehicle the camera sits compared with a person.
const VEHICLE_DISTANCE: f64 = 1.7;
/// How much farther back behind a car or a motorbike the camera is at this speed and faster, in
/// metres and metres per second, to see more of what comes.
const FAST_BACK_M: f64 = 1.8;
const FAST_M_S: f64 = 35.0;
/// How far behind an aeroplane the camera sits compared with a person.
const PLANE_DISTANCE: f64 = 4.0;
/// How quickly it goes farther back once something is towed, and back again, in metres a second.
const TOW_M_S: f64 = 4.0;
/// How much further back the camera is behind a bus than behind a person,
/// which has to clear all twelve metres of it.
const BUS_DISTANCE: f64 = 3.6;
/// The same behind the cab of a train, to see over the locomotive and along the track.
const TRAIN_DISTANCE: f64 = 5.4;
/// How far back it is of someone in a lift, as a share of that behind a person.
const LIFT_DISTANCE: f64 = 0.05;
/// Where the eyes of someone who rides a bus are, from its balance point: to
/// the right, up and back, in metres. It is the front seat by the window
/// behind the door.
const BUS_EYE_M: Vec3 = Vec3::new(0.96, 0.98, -3.2);
/// How far behind a person in the air the camera sits compared with one
/// on the ground.
const AIRBORNE_DISTANCE: f64 = 1.8;
/// From where somebody looks at themselves: how far round from behind them and how far down, in
/// radians, and from how far, in metres.
const SELF_FROM_RAD: f64 = std::f64::consts::PI - 0.35;
const SELF_PITCH_RAD: f64 = -0.04;
const SELF_M: f64 = 3.4;
/// How much lower than past them the camera is then, in metres.
const SELF_LOWER_M: f64 = 0.62;
/// How far behind a person under a parachute the camera sits compared
/// with one on the ground, so the canopy overhead is in the picture.
const PARACHUTE_DISTANCE: f64 = 3.5;
/// How much farther to the side than the head of somebody who looks out round an end the
/// camera behind them is, in metres.
const PAST_THE_HEAD_M: f64 = 0.35;
/// How far short of a wall behind the player the camera stops, in metres:
/// enough that the wall is not cut open at the edge of the picture.
const WALL_CLEARANCE_M: f64 = 0.45;
/// The nearest a wall brings the camera to the player, in metres. That near
/// their own head is not drawn, so the view is that from their eyes.
const NEAREST_M: f64 = 0.1;
/// How much of its distance the camera takes back in a second once no wall
/// is in its way. It comes in at once.
const BACK_OUT_PER_S: f64 = 1.5;
/// Nearer than this behind somebody who climbs the camera has no room, in metres, and how fast
/// it goes round to the other side of them then, in radians per second.
const CRAMPED_M: f64 = 1.6;
/// In a storm drain the camera follows from this much lower, in metres, and looks down from
/// behind no more steeply than this, in radians: the vault is a hand over their head.
const DRAIN_LOWER_M: f64 = 0.35;
const DRAIN_STEEPEST_RAD: f64 = 0.04;
const ROUND_RAD_S: f64 = 3.0;
/// Under a floating dock it follows from this much lower, in metres, and looks down no more
/// steeply than this, in radians, or it would be over the planks that hide them.
const DOCK_LOWER_M: f64 = 0.5;
const DOCK_STEEPEST_RAD: f64 = 0.0;
/// How far right of the player the camera looks past them while they talk to somebody or have
/// something to throw in the hand, in metres, how quickly it goes there and back, in metres
/// per second, and which share of its distance it keeps.
const SHOULDER_M: f64 = 0.62;
const SHOULDER_M_S: f64 = 2.5;
const SHOULDER_DISTANCE: f64 = 0.72;
/// A wall that brings the camera this near to a player on foot, in metres, has it look past them
/// too, or their head hides whom they came to see. It goes back behind them from farther off.
const CLOSE_M: f64 = 2.0;
const CLOSE_NO_MORE_M: f64 = 2.8;
/// The longest name that can be typed into the search, in characters.
const MAX_SEARCH_CHARS: usize = 40;

/// How many lines typed for the console can be had again.
const LINES_KEPT: usize = 30;

/// What each key that types something types.
const LETTERS: [(Key, char); 42] = [
    (Key::A, 'a'),
    (Key::B, 'b'),
    (Key::C, 'c'),
    (Key::D, 'd'),
    (Key::E, 'e'),
    (Key::F, 'f'),
    (Key::G, 'g'),
    (Key::H, 'h'),
    (Key::I, 'i'),
    (Key::J, 'j'),
    (Key::K, 'k'),
    (Key::L, 'l'),
    (Key::M, 'm'),
    (Key::N, 'n'),
    (Key::O, 'o'),
    (Key::P, 'p'),
    (Key::Q, 'q'),
    (Key::R, 'r'),
    (Key::S, 's'),
    (Key::T, 't'),
    (Key::U, 'u'),
    (Key::V, 'v'),
    (Key::W, 'w'),
    (Key::X, 'x'),
    (Key::Y, 'y'),
    (Key::Z, 'z'),
    (Key::Digit0, '0'),
    (Key::Digit1, '1'),
    (Key::Digit2, '2'),
    (Key::Digit3, '3'),
    (Key::Digit4, '4'),
    (Key::Digit5, '5'),
    (Key::Digit6, '6'),
    (Key::Digit7, '7'),
    (Key::Digit8, '8'),
    (Key::Digit9, '9'),
    (Key::Space, ' '),
    (Key::Minus, '-'),
    (Key::Comma, ','),
    (Key::Period, '.'),
    (Key::Slash, '/'),
    (Key::Quote, '\''),
];

/// The marks that keys type with Shift held. Every other key types what it does without, a
/// letter as a capital.
const SHIFTED: [(Key, char); 6] = [
    (Key::Digit1, '!'),
    (Key::Digit7, '&'),
    (Key::Digit9, '('),
    (Key::Digit0, ')'),
    (Key::Slash, '?'),
    (Key::Semicolon, ':'),
];

/// What the keys type on an Arabic keyboard, by where they are.
const ARABIC_LETTERS: [(Key, &str); 34] = [
    (Key::Q, "ض"),
    (Key::W, "ص"),
    (Key::E, "ث"),
    (Key::R, "ق"),
    (Key::T, "ف"),
    (Key::Y, "غ"),
    (Key::U, "ع"),
    (Key::I, "ه"),
    (Key::O, "خ"),
    (Key::P, "ح"),
    (Key::BracketLeft, "ج"),
    (Key::BracketRight, "د"),
    (Key::A, "ش"),
    (Key::S, "س"),
    (Key::D, "ي"),
    (Key::F, "ب"),
    (Key::G, "ل"),
    (Key::H, "ا"),
    (Key::J, "ت"),
    (Key::K, "ن"),
    (Key::L, "م"),
    (Key::Semicolon, "ك"),
    (Key::Quote, "ط"),
    (Key::Backquote, "ذ"),
    (Key::Z, "ئ"),
    (Key::X, "ء"),
    (Key::C, "ؤ"),
    (Key::V, "ر"),
    (Key::B, "لا"),
    (Key::N, "ى"),
    (Key::M, "ة"),
    (Key::Comma, "و"),
    (Key::Period, "ز"),
    (Key::Slash, "ظ"),
];

/// What a key types on an Arabic keyboard, if anything. The marks and the digits are where they
/// are on others.
pub(crate) fn typed_in_arabic(key: Key) -> Option<&'static str> {
    let mut keys = ARABIC_LETTERS.iter();
    keys.find(|(candidate, _)| *candidate == key)
        .map(|(_, letters)| *letters)
}

/// The character a key types into the search, if it types one.
pub(crate) fn typed(key: Key) -> Option<char> {
    LETTERS
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, letter)| *letter)
}

/// The character a key types with Shift held, if it types one.
pub(crate) fn typed_with_shift(key: Key) -> Option<char> {
    SHIFTED
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, mark)| *mark)
        .or_else(|| typed(key).map(|letter| letter.to_ascii_uppercase()))
}

/// The key that types a character, if one does.
pub(crate) fn key_of(letter: char) -> Option<Key> {
    LETTERS
        .iter()
        .find(|(_, candidate)| *candidate == letter)
        .map(|(key, _)| *key)
}

/// The number a digit key stands for.
pub(crate) fn digit(key: Key) -> Option<u8> {
    typed(key)
        .and_then(|letter| letter.to_digit(10))
        .map(|number| number as u8)
}

/// Which controls are held down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Held {
    forward: bool,
    back: bool,
    left: bool,
    right: bool,
    sprint: bool,
    jump: bool,
    crouch: bool,
    guard: bool,
    turn_left: bool,
    turn_right: bool,
    look_up: bool,
    look_down: bool,
    talk: bool,
    pointer: bool,
    /// A button of a mouse that looks around by itself guards.
    pointer_guard: bool,
}

/// Turns keys and pointer movement into what the player asks of their
/// character, and turns the camera.
///
/// W, A, S and D move, Shift sprints, Space jumps (or pulls the handbrake),
/// C crouches, E uses what is near, F works the gear (the jetpack on the
/// ground, the wingsuit and then the parachute in the air), G fires the
/// grappling hook where the camera looks and lets it go, Q pushes whoever
/// stands just in front, B is held to speak to those nearby, R strikes
/// whoever is in front (at the legs while crouching), or throws or fires what
/// is in the hand, X held keeps a guard up, X with Q takes hold of whoever is
/// in front, C with E lifts something loose, the comma and the full stop turn
/// the dial of a car's radio, and V switches between the camera behind and the
/// view from the eyes.
/// In water Space
/// and C swim up and down; in an aeroplane they pull the nose up and push
/// it down, while W and S open and close the throttle; in a helicopter they
/// climb and descend, while W and S lean it and A and D turn it. Holding a pointer
/// button and moving it looks around, as do the arrow keys; the wheel
/// moves the camera nearer or farther. Where the mouse is to look around by
/// itself ([`PlayControls::free_pointer`]) it does from a click on, and then
/// the first button strikes and the second guards.
///
/// I opens and closes the list of what is carried. The digits choose a
/// line from whatever list is open, a shop's shelves included, and 0 or
/// Escape closes it. T starts a search for a place by name: letters are
/// typed, Enter looks the name up and Escape gives up; while a name is
/// being typed no other key does anything.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayControls {
    rig: CameraRig,
    /// The camera beside the way of a vehicle.
    film: Film,
    /// Whether the player was in a vehicle when the camera was last placed.
    in_vehicle: bool,
    /// The wheel that the keys for left and right turn.
    key_wheel: KeyWheel,
    eases_keys: bool,
    flies_by_hand: bool,
    /// How much of its distance walls leave the camera, 0 to 1.
    drawn_out: f64,
    /// How much lower than usual the camera follows them, in metres.
    low_m: f64,
    /// How much farther back it is for what is towed, in metres.
    towed_m: f64,
    /// How far right of the player it looks past them now, in metres.
    aside_m: f64,
    /// Whether a wall has brought it close behind them.
    is_close: bool,
    /// Whether the player looks at themselves, from ahead.
    shows_self: bool,
    /// How fast the view turns against how fast it usually does.
    turns: f64,
    /// The heading of what carried the player when last told, in radians.
    carried_rad: Option<f64>,
    /// What keeps the view behind the vehicle they are in.
    chase: Chase,
    /// How fast what carries the player goes, in metres per second, and how much farther back the
    /// camera is for it by now, in metres.
    goes_m_s: f64,
    hurries_m: f64,
    /// The height the view is kept at for somebody who wants it level.
    level: Level,
    is_level: bool,
    held: Held,
    /// Whether the mouse may look around with no button held, in this frame.
    pointer_free: bool,
    /// Whether it does, wherever it may.
    pointer_looks: bool,
    use_presses: u32,
    gear_presses: u32,
    grapple_presses: u32,
    choice: u8,
    choice_presses: u32,
    bag_presses: u32,
    wheel_presses: u32,
    push_presses: u32,
    phone_presses: u32,
    strike_presses: u32,
    /// How many pictures were taken with the phone, and the lens of the last, in radians.
    pictures: (u32, f64),
    /// How far the dial of a radio has been turned and not yet taken.
    dial: i32,
    /// What is being typed, while something is.
    typing: Option<String>,
    /// What it is for.
    spells: Spelling,
    /// The lines typed for the console so far, and how many of them back from the last the one
    /// is that was asked for again.
    lines: Vec<String>,
    lines_back: usize,
    /// Whether the player plays in Arabic, and whether what they say is typed in its letters.
    knows_arabic: bool,
    in_arabic: bool,
    /// Whether Shift is held while something is typed.
    shifted: bool,
    /// A name that has been typed and not yet taken.
    asked: Option<String>,
    /// Something typed to say and not yet taken.
    said: Option<String>,
    /// A name typed for something of the player's own and not yet taken.
    named: Option<String>,
    /// The save key was pressed and that has not yet been taken.
    save_asked: bool,
    /// What sticks and drags ask for in the frame to come.
    steering: Steering,
    sequence: u32,
}

/// What the camera must keep clear of, from whatever the client has loaded.
pub struct CameraRoom<'a> {
    /// The height of the ground at a latitude and longitude in radians, in
    /// metres above the ellipsoid, when it is known.
    pub ground_m: &'a dyn Fn(f64, f64) -> Option<f64>,
    /// How far along the line from one place to another the first wall or
    /// roof is, in metres, when there is one.
    pub wall_m: &'a dyn Fn(Geodetic, Geodetic) -> Option<f64>,
    /// The time since the camera was last placed, in seconds.
    pub elapsed_s: f64,
    /// Whether the camera looks past the player: they have something in the hand to throw or
    /// fire, or a list open before somebody they talk to.
    pub looks_past: bool,
    /// How much lower than usual the player holds their head, in metres: they crouch or slide.
    pub low_m: f64,
    /// How long what the player tows behind their vehicle is, in metres, or 0.
    pub towed_m: f64,
    /// How they lean out from behind something: more than 0 to the right of the view, less to
    /// its left and 0 while they do not.
    pub leans: f64,
    /// Whether a floating dock is right over their head, in the water.
    pub is_beneath: bool,
}

impl PlayControls {
    /// Controls with the camera looking along a compass heading, in radians.
    pub fn new(heading_rad: f64) -> Self {
        Self {
            rig: CameraRig::new(heading_rad),
            film: Film::default(),
            in_vehicle: false,
            key_wheel: KeyWheel::default(),
            eases_keys: true,
            flies_by_hand: false,
            drawn_out: 1.0,
            low_m: 0.0,
            towed_m: 0.0,
            level: Level::default(),
            is_level: false,
            aside_m: 0.0,
            is_close: false,
            shows_self: false,
            turns: 1.0,
            carried_rad: None,
            chase: Chase::default(),
            goes_m_s: 0.0,
            hurries_m: 0.0,
            held: Held::default(),
            pointer_free: false,
            pointer_looks: false,
            use_presses: 0,
            gear_presses: 0,
            grapple_presses: 0,
            choice: 0,
            choice_presses: 0,
            bag_presses: 0,
            wheel_presses: 0,
            push_presses: 0,
            phone_presses: 0,
            strike_presses: 0,
            pictures: (0, 0.0),
            dial: 0,
            typing: None,
            spells: Spelling::Finding,
            lines: Vec::new(),
            lines_back: 0,
            knows_arabic: false,
            in_arabic: false,
            shifted: false,
            asked: None,
            said: None,
            named: None,
            save_asked: false,
            steering: Steering::default(),
            sequence: 0,
        }
    }

    /// The name being typed into the search, while one is.
    pub fn typing(&self) -> Option<&str> {
        self.typed_for(Spelling::Finding)
    }

    /// What is being typed to say to the session, while something is.
    pub fn saying(&self) -> Option<&str> {
        self.typed_for(Spelling::Saying)
    }

    /// The name being typed for something of the player's own, while one is.
    pub fn naming(&self) -> Option<&str> {
        self.typed_for(Spelling::Naming)
    }

    /// What is being typed for somebody of the player's own to say, while it is.
    pub fn telling(&self) -> Option<&str> {
        self.typed_for(Spelling::Telling)
    }

    /// What is being typed to find a thing to put down, while it is.
    pub fn seeking(&self) -> Option<&str> {
        self.typed_for(Spelling::Seeking)
    }

    /// The line being typed for something of the player's own, while one is.
    pub fn writing(&self) -> Option<&str> {
        self.typed_for(Spelling::Writing)
    }

    /// The line being typed for the console, while one is.
    pub fn commanding(&self) -> Option<&str> {
        self.typed_for(Spelling::Commanding)
    }

    fn typed_for(&self, spelling: Spelling) -> Option<&str> {
        self.typing.as_deref().filter(|_| self.spells == spelling)
    }

    /// What the keys are spelling out, while they are.
    pub fn spelling(&self) -> Option<Spelling> {
        self.typing.as_ref().map(|_| self.spells)
    }

    /// Has the keys spell something out from now on.
    pub fn spell(&mut self, spelling: Spelling) {
        // Nothing stays held while a name is typed.
        self.held = Held {
            pointer: self.held.pointer,
            ..Held::default()
        };
        self.typing = Some(String::new());
        self.spells = spelling;
        self.shifted = false;
        self.lines_back = 0;
    }

    /// Has what the player says be typed in Arabic letters, by where the keys are on an Arabic
    /// keyboard, or not. The left Alt key changes between those and Latin ones.
    pub fn know_arabic(&mut self, does: bool) {
        if self.knows_arabic != does {
            (self.knows_arabic, self.in_arabic) = (does, does);
        }
    }

    /// The letters in which the player types what they type now.
    pub fn alphabet(&self) -> Alphabet {
        match (
            self.knows_arabic && self.spells.is_in_own_language(),
            self.in_arabic,
        ) {
            (false, _) => Alphabet::LatinAlone,
            (true, false) => Alphabet::Latin,
            (true, true) => Alphabet::Arabic,
        }
    }

    /// The letters that the left Alt key changes to while the player types what they say, where
    /// it does.
    pub fn other_letters(&self) -> Option<&'static str> {
        self.alphabet().other()
    }

    /// Whether the keys are spelling something out.
    pub fn is_typing(&self) -> bool {
        self.typing.is_some()
    }

    /// True while the player holds the key to speak to those nearby.
    pub fn is_talking(&self) -> bool {
        self.held.talk
    }

    /// What the player has finished typing to say, once.
    pub fn take_said(&mut self) -> Option<String> {
        self.said.take()
    }

    /// The name the player has finished typing for something of their own, once.
    pub fn take_name(&mut self) -> Option<String> {
        self.named.take()
    }

    /// The name the player has finished typing, once. An empty name means
    /// the player wants no more guidance.
    pub fn take_search(&mut self) -> Option<String> {
        self.asked.take()
    }

    /// Whether the player pressed the save key since the last time this
    /// was called.
    pub fn take_save(&mut self) -> bool {
        std::mem::take(&mut self.save_asked)
    }

    /// How many stations the player has turned a car's radio by since the
    /// last time this was called.
    pub fn take_dial(&mut self) -> i32 {
        std::mem::take(&mut self.dial)
    }

    fn choose(&mut self, choice: u8) {
        self.choice = choice;
        self.choice_presses = self.choice_presses.wrapping_add(1);
    }

    /// Takes a key while a name is being typed.
    fn type_key(&mut self, key: Key) {
        let Some(text) = &mut self.typing else {
            return;
        };
        let commands = self.spells == Spelling::Commanding;
        match key {
            Key::ArrowUp | Key::ArrowDown if commands => {
                let back = if key == Key::ArrowUp {
                    (self.lines_back + 1).min(self.lines.len())
                } else {
                    self.lines_back.saturating_sub(1)
                };
                self.lines_back = back;
                let line = self.lines.len().checked_sub(back);
                let line = line.and_then(|at| self.lines.get(at));
                *text = line.cloned().unwrap_or_default();
            }
            Key::Tab if commands => *text = ow_inspect::finished(text),
            // The key that opens it closes it.
            Key::Backquote if commands => {
                self.typing = None;
                self.named = Some(String::new());
            }
            Key::Enter => {
                let text = self.typing.take();
                if let Some(line) = text.as_ref().filter(|line| commands && !line.is_empty())
                    && self.lines.last() != Some(line)
                {
                    if self.lines.len() >= LINES_KEPT {
                        self.lines.remove(0);
                    }
                    self.lines.push(line.clone());
                }
                match self.spells {
                    Spelling::Finding => self.asked = text,
                    Spelling::Saying => self.said = text.filter(|text| !text.trim().is_empty()),
                    Spelling::Naming
                    | Spelling::Telling
                    | Spelling::Seeking
                    | Spelling::Writing
                    | Spelling::Commanding => self.named = text,
                }
            }
            Key::Escape => {
                self.typing = None;
                // Whoever leaves a name as it was goes on where it is asked for.
                if !matches!(self.spells, Spelling::Finding | Spelling::Saying) {
                    self.named = Some(String::new());
                }
            }
            // The same words, for the other thing words are for.
            Key::Tab => match self.spells {
                Spelling::Finding => self.spells = Spelling::Saying,
                Spelling::Saying => {
                    self.spells = Spelling::Finding;
                    *text = text.chars().take(MAX_SEARCH_CHARS).collect();
                }
                Spelling::Naming
                | Spelling::Telling
                | Spelling::Seeking
                | Spelling::Writing
                | Spelling::Commanding => {}
            },
            Key::Backspace => {
                text.pop();
            }
            Key::AltLeft if self.knows_arabic && self.spells.is_in_own_language() => {
                self.in_arabic = !self.in_arabic;
            }
            other => {
                let most = match self.spells {
                    Spelling::Finding | Spelling::Seeking => MAX_SEARCH_CHARS,
                    Spelling::Saying => ow_session::MAX_CHAT_CHARS,
                    Spelling::Naming => ow_scenario::MAX_TITLE_CHARS,
                    Spelling::Telling => ow_mods::LONGEST_LINE,
                    Spelling::Writing => ow_scenario::MAX_TALK_CHARS,
                    Spelling::Commanding => ow_inspect::MOST_LINE_BYTES,
                };
                // The names of the map and of the player's own things are in Latin letters.
                let arabic = (self.in_arabic && self.spells.is_in_own_language())
                    .then(|| match other {
                        Key::Slash if self.shifted => Some("؟"),
                        other => typed_in_arabic(other),
                    })
                    .flatten();
                // What is looked for is found in small letters.
                let is_looked_for = matches!(self.spells, Spelling::Finding | Spelling::Seeking);
                let letter = if self.shifted && !is_looked_for {
                    typed_with_shift(other)
                } else {
                    typed(other)
                };
                let room = most.saturating_sub(text.chars().count());
                if let Some(letters) = arabic {
                    text.extend(letters.chars().take(room));
                } else if let Some(letter) = letter
                    && room > 0
                {
                    text.push(letter);
                }
            }
        }
    }

    /// Turns the player and the camera to a compass heading, in radians.
    pub fn face(&mut self, heading_rad: f64) {
        self.rig = CameraRig::new(heading_rad);
    }

    /// Turns the camera with what carries the player, given the compass
    /// heading that faces, in radians, or `None` when nothing that turns
    /// the view does.
    pub fn turn_with(&mut self, heading_rad: Option<f64>) {
        if let (Some(was), Some(now)) = (self.carried_rad, heading_rad) {
            self.rig.heading_rad += ow_math::wrap_angle(now - was);
        }
        self.carried_rad = heading_rad;
    }

    /// Keeps the view behind what the player drives, rides or sits in, unless they are looking
    /// about. Whoever has the view kept from rising and falling has it tilt with no hill either.
    pub(crate) fn chase(&mut self, activity: PlayerActivity, mut course: Course, elapsed_s: f64) {
        if self.held.pointer {
            self.chase.looked();
        }
        self.key_wheel.speed_m_s = (self.eases_keys && activity == PlayerActivity::Driving)
            .then_some(course.speed_m_s as f32);
        self.goes_m_s = course.speed_m_s.abs();
        if self.is_level {
            course.nose_up_rad = 0.0;
        }
        (self.chase).follow(&mut self.rig, activity, course, elapsed_s);
    }

    /// Whether keys turn the wheel of a car little by little, and whether an aeroplane is held
    /// steady for its pilot.
    pub fn help_with(&mut self, eases_keys: bool, holds_steady: bool) {
        self.eases_keys = eases_keys;
        self.flies_by_hand = !holds_steady;
    }

    /// Has the view turn so fast from now on, as a multiple of how fast it usually does: slower
    /// for whoever looks through a telescope.
    pub fn set_turning(&mut self, turns: f64) {
        self.turns = turns.clamp(0.01, 1.0);
    }

    /// Whether the view is kept from rising and falling with what carries the player.
    pub fn keep_level(&mut self, is_level: bool) {
        self.is_level = is_level;
    }

    /// Has the player look at the horizon.
    pub fn look_level(&mut self) {
        self.rig.pitch_rad = 0.0;
    }

    /// Has the player look at themselves from ahead, or on past themselves again.
    pub(crate) fn show_self(&mut self, shows_self: bool) {
        self.shows_self = shows_self;
    }

    /// Lets go of every key and button that is held.
    pub fn let_go(&mut self) {
        self.held = Held::default();
    }

    /// Turns the camera to a compass heading and a pitch, in radians, and puts it so many
    /// metres away.
    pub(crate) fn aim_at(&mut self, heading_rad: f64, pitch_rad: f64, away_m: f64) {
        (self.rig.heading_rad, self.rig.pitch_rad) = (heading_rad, pitch_rad);
        self.rig.distance_m = away_m;
    }

    /// Notes that a picture is taken with the phone, of what the player looks at. `lens_rad` is
    /// how much it shows from top to bottom, in radians.
    pub(crate) fn takes_picture(&mut self, lens_rad: f64) {
        self.pictures = (self.pictures.0.wrapping_add(1), lens_rad);
    }

    /// Has the camera sit so, whatever the player chose.
    pub(crate) fn sit(&mut self, kind: CameraKind) {
        self.rig.kind = kind;
    }

    /// Where the eyes of whoever is followed are.
    pub(crate) fn eyes(
        &mut self,
        followed: &Transform,
        activity: PlayerActivity,
        room: &CameraRoom<'_>,
    ) -> Geodetic {
        let sits = std::mem::replace(&mut self.rig.kind, CameraKind::FirstPerson);
        let (eyes, ..) = self.view(followed, activity, room);
        self.rig.kind = sits;
        eyes
    }

    /// The camera the controls turn.
    pub fn rig(&self) -> &CameraRig {
        &self.rig
    }

    /// True while the pointer looks around: a button of it is held, or it needs none.
    pub fn is_looking(&self) -> bool {
        self.held.pointer || self.looks_freely()
    }

    /// Says whether the mouse may look around with no button held, from a click on. While
    /// there is something to point at it may not, and afterwards it goes on as before.
    pub fn free_pointer(&mut self, free: bool) {
        self.pointer_free = free;
        if !free {
            self.held.pointer_guard = false;
        }
    }

    /// Whether the mouse looks around with no button held.
    pub fn looks_freely(&self) -> bool {
        self.pointer_free && self.pointer_looks
    }

    /// Tells the controls what sticks and drags ask for in the frame that
    /// is handled next.
    pub fn steer(&mut self, steering: Steering) {
        self.steering = steering;
    }

    /// Takes in a frame's input and returns the message for the server.
    pub fn handle(&mut self, input: &[InputEvent], elapsed_seconds: f64) -> PlayerInput {
        let looked = (self.rig.heading_rad, self.rig.pitch_rad);
        for event in input {
            match *event {
                InputEvent::Key { key, pressed } if self.typing.is_some() => {
                    if matches!(key, Key::ShiftLeft | Key::ShiftRight) {
                        self.shifted = pressed;
                    } else if pressed {
                        self.type_key(key);
                    }
                }
                InputEvent::Key { key, pressed } => {
                    match key {
                        Key::W => self.held.forward = pressed,
                        Key::S => self.held.back = pressed,
                        Key::A => self.held.left = pressed,
                        Key::D => self.held.right = pressed,
                        Key::ShiftLeft | Key::ShiftRight => self.held.sprint = pressed,
                        Key::Space => self.held.jump = pressed,
                        Key::C => self.held.crouch = pressed,
                        Key::F if pressed => {
                            self.gear_presses = self.gear_presses.wrapping_add(1);
                        }
                        Key::G if pressed => {
                            self.grapple_presses = self.grapple_presses.wrapping_add(1);
                        }
                        Key::ArrowLeft => self.held.turn_left = pressed,
                        Key::ArrowRight => self.held.turn_right = pressed,
                        Key::ArrowUp => self.held.look_up = pressed,
                        Key::ArrowDown => self.held.look_down = pressed,
                        Key::B => self.held.talk = pressed,
                        Key::E if pressed => self.use_presses = self.use_presses.wrapping_add(1),
                        Key::F9 if pressed => self.save_asked = true,
                        Key::V if pressed => self.rig.toggle(self.in_vehicle),
                        Key::I if pressed => self.bag_presses = self.bag_presses.wrapping_add(1),
                        Key::Tab if pressed => {
                            self.wheel_presses = self.wheel_presses.wrapping_add(1);
                        }
                        Key::N if pressed => {
                            self.phone_presses = self.phone_presses.wrapping_add(1);
                        }
                        Key::Q if pressed => {
                            self.push_presses = self.push_presses.wrapping_add(1);
                        }
                        Key::R if pressed => {
                            self.strike_presses = self.strike_presses.wrapping_add(1);
                        }
                        Key::X => self.held.guard = pressed,
                        Key::Period if pressed => self.dial += 1,
                        Key::Comma if pressed => self.dial -= 1,
                        Key::Escape if pressed => self.choose(0),
                        Key::T if pressed => self.spell(Spelling::Finding),
                        Key::Enter if pressed => self.spell(Spelling::Saying),
                        other if pressed => {
                            if let Some(number) = digit(other) {
                                self.choose(number);
                            }
                        }
                        _ => {}
                    };
                }
                InputEvent::PointerButton { button, pressed } if self.looks_freely() => {
                    match button {
                        PointerButton::Primary if pressed => {
                            self.strike_presses = self.strike_presses.wrapping_add(1);
                        }
                        PointerButton::Secondary => self.held.pointer_guard = pressed,
                        PointerButton::Primary | PointerButton::Middle => {}
                    }
                }
                // The click that takes the mouse up does no more than that.
                InputEvent::PointerButton { pressed, .. } if self.pointer_free => {
                    self.pointer_looks |= pressed;
                }
                InputEvent::PointerButton { pressed, .. } => self.held.pointer = pressed,
                InputEvent::PointerFreed { .. } | InputEvent::Focus { focused: false } => {
                    self.pointer_looks = false;
                    self.held.pointer = false;
                    self.held.pointer_guard = false;
                }
                InputEvent::PointerMoved { dx, dy } if self.is_looking() => {
                    self.rig.look(
                        f64::from(dx) * LOOK_RAD_PER_PX * self.turns,
                        -f64::from(dy) * LOOK_RAD_PER_PX * self.turns,
                    );
                }
                InputEvent::Pinch { scale } if scale.is_finite() && scale > 0.0 => {
                    self.rig.zoom(1.0 / f64::from(scale));
                }
                InputEvent::Scroll { dy, .. } => self.rig.zoom(ZOOM_PER_LINE.powf(f64::from(dy))),
                _ => {}
            }
        }
        let dt = if elapsed_seconds.is_finite() {
            elapsed_seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let axis =
            |positive: bool, negative: bool| f64::from(i8::from(positive) - i8::from(negative));
        self.rig.look(
            axis(self.held.turn_right, self.held.turn_left) * KEY_TURN_RAD_S * self.turns * dt,
            axis(self.held.look_up, self.held.look_down) * KEY_TURN_RAD_S * 0.6 * self.turns * dt,
        );
        let steering = std::mem::take(&mut self.steering);
        self.rig.look(
            steering.turn_rad * self.turns,
            steering.tilt_rad * self.turns,
        );
        if (self.rig.heading_rad, self.rig.pitch_rad) != looked {
            self.chase.looked();
        }
        self.sequence = self.sequence.wrapping_add(1);
        let sides = axis(self.held.right, self.held.left) as f32;
        let sides = self.key_wheel.turned(sides, dt as f32);
        PlayerInput {
            sequence: self.sequence,
            forward: (axis(self.held.forward, self.held.back) as f32 + steering.forward)
                .clamp(-1.0, 1.0),
            right: (sides + steering.right).clamp(-1.0, 1.0),
            flies_by_hand: self.flies_by_hand,
            heading_rad: self.rig.heading_rad as f32,
            looked_rad: ow_math::wrap_angle(self.rig.heading_rad - looked.0) as f32,
            sprint: self.held.sprint,
            jump: self.held.jump,
            crouch: self.held.crouch,
            pitch_rad: self.rig.pitch_rad as f32,
            use_presses: self.use_presses,
            gear_presses: self.gear_presses,
            grapple_presses: self.grapple_presses,
            choice: self.choice,
            choice_presses: self.choice_presses,
            bag_presses: self.bag_presses,
            wheel_presses: self.wheel_presses,
            push_presses: self.push_presses,
            phone_presses: self.phone_presses,
            strike_presses: self.strike_presses,
            picture_presses: self.pictures.0,
            lens_rad: self.pictures.1 as f32,
            guard: self.held.guard || self.held.pointer_guard,
            // Filled in as it is sent, by what knows it.
            seen_tick: 0,
        }
    }

    /// Where the camera is and where it looks when following an entity.
    ///
    /// `followed` is the entity's transform in world metres, `activity`
    /// what the player is doing, and `room` what the camera must keep clear
    /// of. A wall behind the player brings the camera in front of it.
    /// Returns the eye in world metres with its height above the ellipsoid,
    /// and the heading and pitch of the view in radians.
    pub fn view(
        &mut self,
        followed: &Transform,
        activity: PlayerActivity,
        room: &CameraRoom<'_>,
    ) -> (Geodetic, f64, f64) {
        let in_seat = matches!(
            activity,
            PlayerActivity::OnBus | PlayerActivity::DrivingTrain
        ) && self.rig.kind == CameraKind::FirstPerson;
        let seat = if in_seat {
            (followed.rotation * BUS_EYE_M).as_dvec3()
        } else {
            DVec3::ZERO
        };
        let mut at = Geodetic::from_ecef(followed.translation + seat);
        let driving = activity.in_vehicle();
        at.height_m += if in_seat {
            0.0
        } else if driving {
            VEHICLE_FOCUS_M
        } else if activity.airborne() {
            // The figure's middle, not its head: it may be lying flat.
            PERSON_FOCUS_M * 0.5
        } else {
            PERSON_FOCUS_M
        };
        if self.is_level {
            at.height_m = self.level.follow(at.height_m, activity, room.elapsed_s);
        } else {
            self.level.stop();
        }
        let share = 1.0 - (-LOWERS_PER_S * room.elapsed_s.max(0.0)).exp();
        self.low_m += (room.low_m - self.low_m) * share;
        at.height_m -= self.low_m;
        // There is no way to stand beside in a shaft or in a hall.
        self.in_vehicle = driving
            && !matches!(
                activity,
                PlayerActivity::OnLift | PlayerActivity::OnCarousel
            );
        if self.rig.kind == CameraKind::Film && self.in_vehicle {
            let ahead = (followed.rotation * -Vec3::Z).as_dvec3();
            if let Some(view) = self.film.view(at, ahead, room) {
                return view;
            }
        } else {
            self.film.stop();
        }
        let frame = LocalFrame::at(Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0));
        let world = FollowGround {
            frame,
            ground_m: room.ground_m,
        };
        let mut rig = self.rig;
        rig.distance_m *= match activity {
            PlayerActivity::Flying | PlayerActivity::Helicopter => PLANE_DISTANCE,
            PlayerActivity::Parachute => PARACHUTE_DISTANCE,
            PlayerActivity::OnBus => BUS_DISTANCE,
            PlayerActivity::DrivingTrain => TRAIN_DISTANCE,
            // The view is that from the cabin.
            PlayerActivity::OnLift => LIFT_DISTANCE,
            // Indoors, with other horses close behind.
            PlayerActivity::OnCarousel => 1.0,
            _ if driving => VEHICLE_DISTANCE,
            _ if activity.airborne() => AIRBORNE_DISTANCE,
            _ => 1.0,
        };
        if activity == PlayerActivity::InDrain && rig.kind == CameraKind::ThirdPerson {
            at.height_m -= DRAIN_LOWER_M;
            rig.pitch_rad = rig.pitch_rad.max(-DRAIN_STEEPEST_RAD);
        }
        if room.is_beneath && !driving && rig.kind == CameraKind::ThirdPerson {
            at.height_m -= DOCK_LOWER_M;
            rig.pitch_rad = rig.pitch_rad.max(-DOCK_STEEPEST_RAD);
        }
        // Far enough back to see where it goes, above all when it is backed.
        let step_m = TOW_M_S * room.elapsed_s.max(0.0);
        self.towed_m += (room.towed_m - self.towed_m).clamp(-step_m, step_m);
        if driving {
            rig.distance_m += self.towed_m;
        }
        let is_on_the_road = matches!(activity, PlayerActivity::Driving | PlayerActivity::Riding);
        let hurries_m = if is_on_the_road {
            FAST_BACK_M * (self.goes_m_s / FAST_M_S).min(1.0)
        } else {
            0.0
        };
        self.hurries_m += (hurries_m - self.hurries_m) * (1.0 - (-room.elapsed_s.max(0.0)).exp());
        if is_on_the_road {
            rig.distance_m += self.hurries_m;
        }
        let shows_self = self.shows_self && !driving && !activity.airborne();
        if shows_self {
            let ahead = frame.direction_to_local((followed.rotation * -Vec3::Z).as_dvec3());
            rig.kind = CameraKind::ThirdPerson;
            rig.heading_rad = ahead.x.atan2(-ahead.z) + SELF_FROM_RAD;
            rig.pitch_rad = SELF_PITCH_RAD;
            rig.distance_m = SELF_M;
            // The whole of them is to be seen, not their head in the middle.
            at.height_m -= SELF_LOWER_M;
        }
        let feet = DVec3::new(0.0, at.height_m, 0.0);
        let place = |local: DVec3| {
            let on_map = Geodetic::from_ecef(frame.to_world(local));
            Geodetic::new(on_map.latitude_rad, on_map.longitude_rad, local.y)
        };
        // Over the shoulder, or their own back hides what they aim at.
        let wanted_m = if shows_self {
            // Beside the list, which is at the left.
            0.0
        } else if room.leans != 0.0 {
            // With their head past the end of it, and farther to see beside it.
            let more_m = if rig.kind == CameraKind::ThirdPerson {
                PAST_THE_HEAD_M
            } else {
                0.0
            };
            (LEANS_OUT_M + more_m) * room.leans.signum()
        } else if (room.looks_past || self.is_close) && rig.kind == CameraKind::ThirdPerson {
            SHOULDER_M
        } else {
            0.0
        };
        let step_m = SHOULDER_M_S * room.elapsed_s.max(0.0);
        self.aside_m += (wanted_m - self.aside_m).clamp(-step_m, step_m);
        let (sin, cos) = rig.heading_rad.sin_cos();
        let aside = |far_m: f64| feet + DVec3::new(cos, 0.0, sin) * far_m;
        if self.aside_m != 0.0 {
            let far_m = self.aside_m.abs().max(SHOULDER_M);
            let to = aside((far_m + WALL_CLEARANCE_M) * self.aside_m.signum());
            let wall_m = (room.wall_m)(place(feet), place(to));
            let free_m = wall_m.map_or(far_m, |wall_m| (wall_m - WALL_CLEARANCE_M).max(0.0));
            self.aside_m = self.aside_m.clamp(-free_m, free_m);
        }
        let focus = aside(self.aside_m);
        let past = (self.aside_m.abs() / SHOULDER_M).min(1.0);
        rig.distance_m *= 1.0 - (1.0 - SHOULDER_DISTANCE) * past;
        // A lift and a carousel are inside what would stop the camera.
        let within = matches!(
            activity,
            PlayerActivity::OnLift | PlayerActivity::OnCarousel
        );
        let free = rig.kind == CameraKind::FirstPerson || within;
        let open = if free {
            1.0
        } else {
            // From their feet, and from their head, which is as near as the camera comes: a low
            // ceiling is farther along the way from the feet than it is from there.
            let eye = rig.view(focus, &world).eye;
            let at_head = CameraRig {
                distance_m: NEAREST_M,
                ..rig
            };
            let head = at_head.view(focus, &world).eye;
            let met = [focus, head].map(|from| (room.wall_m)(place(from), place(eye)));
            met.into_iter().flatten().fold(1.0, |open: f64, wall_m| {
                open.min((wall_m - WALL_CLEARANCE_M).max(NEAREST_M) / rig.distance_m)
            })
        };
        if activity == PlayerActivity::Climbing && open * rig.distance_m < CRAMPED_M {
            // They hold on to the very wall that is behind the camera: it goes round to look at
            // them and the wall.
            let ahead = frame.direction_to_local((followed.rotation * -Vec3::Z).as_dvec3());
            let off_rad = ow_math::wrap_angle(ahead.x.atan2(-ahead.z) - self.rig.heading_rad);
            let step_rad = ROUND_RAD_S * room.elapsed_s.max(0.0);
            self.rig.look(off_rad.clamp(-step_rad, step_rad), 0.0);
        }
        let eased = self.drawn_out + BACK_OUT_PER_S * room.elapsed_s.max(0.0);
        self.drawn_out = open.min(eased);
        let near_m = open * rig.distance_m / (1.0 - (1.0 - SHOULDER_DISTANCE) * past);
        let limit_m = if self.is_close {
            CLOSE_NO_MORE_M
        } else {
            CLOSE_M
        };
        let on_foot = matches!(activity, PlayerActivity::OnFoot | PlayerActivity::InDrain);
        self.is_close = !free && on_foot && near_m < limit_m;
        if !free {
            rig.distance_m *= self.drawn_out;
        }
        let view = rig.view(focus, &world);
        let looks = if shows_self { rig } else { self.rig };
        (place(view.eye), looks.heading_rad, looks.pitch_rad)
    }
}

/// The ground under the camera, from whatever the client has loaded.
struct FollowGround<'a> {
    frame: LocalFrame,
    ground_m: &'a dyn Fn(f64, f64) -> Option<f64>,
}

impl Surroundings for FollowGround<'_> {
    fn ground(&self, east_m: f64, south_m: f64, _below_m: f64) -> Option<Ground> {
        let at = Geodetic::from_ecef(self.frame.to_world(DVec3::new(east_m, 0.0, south_m)));
        (self.ground_m)(at.latitude_rad, at.longitude_rad).map(|height_m| Ground {
            height_m,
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

#[cfg(test)]
mod tests {
    use super::*;
    use ow_port_platform::PointerButton;

    fn key(key: Key, pressed: bool) -> InputEvent {
        InputEvent::Key { key, pressed }
    }

    /// Ground with no wall on it.
    fn open(ground_m: &dyn Fn(f64, f64) -> Option<f64>) -> CameraRoom<'_> {
        CameraRoom {
            ground_m,
            wall_m: &|_, _| None,
            elapsed_s: 1.0,
            looks_past: false,
            low_m: 0.0,
            towed_m: 0.0,
            leans: 0.0,
            is_beneath: false,
        }
    }

    #[test]
    fn the_camera_goes_round_to_whoever_hangs_on_the_wall_behind_it() {
        // They face north, to the wall, and the camera looks south from inside it.
        let ground = |_: f64, _: f64| Some(20.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let stands = LocalFrame::at(place).orientation().as_quat();
        let followed = Transform::from_translation(place.to_ecef()).with_rotation(stands);
        let looks_after = |activity: PlayerActivity, seconds: u32| {
            let mut controls = PlayControls::new(std::f64::consts::PI);
            for _ in 0..seconds * 10 {
                let wall = |from: Geodetic, to: Geodetic| {
                    (to.latitude_rad > from.latitude_rad).then_some(0.4)
                };
                let room = CameraRoom {
                    wall_m: &wall,
                    elapsed_s: 0.1,
                    ..open(&ground)
                };
                controls.view(&followed, activity, &room);
            }
            ow_math::wrap_angle(controls.rig().heading_rad).abs()
        };
        let round = looks_after(PlayerActivity::Climbing, 3);
        assert!(round < 1.7, "it still looks away from them: {round}");
        assert!(looks_after(PlayerActivity::OnFoot, 3) > 3.0);
    }

    #[test]
    fn keys_turn_a_car_little_by_little_unless_somebody_wants_them_raw() {
        let asks = |eases: bool, activity| {
            let mut controls = PlayControls::new(0.0);
            controls.help_with(eases, true);
            let course = Course {
                heading_rad: 0.0,
                speed_m_s: 20.0,
                nose_up_rad: 0.0,
            };
            controls.chase(activity, course, 0.016);
            controls.handle(&[key(Key::D, true)], 0.016).right
        };
        assert!((0.05..0.6).contains(&asks(true, PlayerActivity::Driving)));
        assert_eq!(asks(false, PlayerActivity::Driving), 1.0);
        assert_eq!(asks(true, PlayerActivity::Flying), 1.0);
    }

    #[test]
    fn the_camera_is_farther_back_behind_a_fast_car() {
        let ground = |_: f64, _: f64| Some(20.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 21.0);
        let stands = LocalFrame::at(place).orientation().as_quat();
        let followed = Transform::from_translation(place.to_ecef()).with_rotation(stands);
        let away_m = |speed_m_s| {
            let mut controls = PlayControls::new(0.0);
            let course = Course {
                heading_rad: 0.0,
                speed_m_s,
                nose_up_rad: 0.0,
            };
            let mut at = place;
            for _ in 0..10 {
                controls.chase(PlayerActivity::Driving, course, 1.0);
                at = controls
                    .view(&followed, PlayerActivity::Driving, &open(&ground))
                    .0;
            }
            at.to_ecef().distance(place.to_ecef())
        };
        let more_m = away_m(40.0) - away_m(0.0);
        assert!((1.2..2.2).contains(&more_m), "{more_m} m");
    }

    #[test]
    fn a_wall_brings_the_camera_in_at_once_and_it_goes_back_out_slowly() {
        let mut controls = PlayControls::new(0.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let followed = Transform::from_translation(place.to_ecef());
        let ground = |_: f64, _: f64| Some(30.0);
        let mut behind_m = |wall: Option<f64>, activity: PlayerActivity| {
            let room = CameraRoom {
                ground_m: &ground,
                wall_m: &|_, _| wall,
                elapsed_s: 0.1,
                looks_past: false,
                low_m: 0.0,
                towed_m: 0.0,
                leans: 0.0,
                is_beneath: false,
            };
            let (eye, _, _) = controls.view(&followed, activity, &room);
            (place.latitude_rad - eye.latitude_rad) * 6_371_000.0
        };
        let far = behind_m(None, PlayerActivity::OnFoot);
        assert!(far > 4.0, "{far}");
        let near = behind_m(Some(2.0), PlayerActivity::OnFoot);
        assert!((1.2..1.6).contains(&near), "{near} m behind");
        assert!(behind_m(Some(0.2), PlayerActivity::OnFoot) < 0.2);
        let first = behind_m(None, PlayerActivity::OnFoot);
        assert!(first > 0.2 && first < far * 0.5, "{first} m behind");
        for _ in 0..10 {
            behind_m(None, PlayerActivity::OnFoot);
        }
        assert!((behind_m(None, PlayerActivity::OnFoot) - far).abs() < 0.01);
        // Far walls change nothing.
        assert!((behind_m(Some(30.0), PlayerActivity::OnFoot) - far).abs() < 0.01);
    }

    #[test]
    fn the_camera_stays_under_a_low_ceiling() {
        let mut controls = PlayControls::new(0.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let ceiling = |from: Geodetic, to: Geodetic| {
            let share = (32.15 - from.height_m) / (to.height_m - from.height_m);
            let far_m = from.to_ecef().distance(to.to_ecef());
            (0.0..=1.0).contains(&share).then_some(share * far_m)
        };
        let room = CameraRoom {
            ground_m: &|_, _| Some(30.0),
            wall_m: &ceiling,
            elapsed_s: 0.1,
            looks_past: false,
            low_m: 0.0,
            towed_m: 0.0,
            leans: 0.0,
            is_beneath: false,
        };
        let followed = Transform::from_translation(place.to_ecef());
        let (eye, _, _) = controls.view(&followed, PlayerActivity::OnFoot, &room);
        let over_m = eye.height_m - place.height_m;
        assert!((1.5..2.15).contains(&over_m), "{over_m} m over the floor");
    }

    #[test]
    fn whoever_walks_in_a_storm_drain_is_seen_from_behind() {
        let mut controls = PlayControls::new(0.0);
        controls.rig.pitch_rad = -0.5;
        let feet = Geodetic::from_degrees(34.0, -118.5, 20.0);
        let followed = Transform::from_translation(feet.to_ecef());
        // A vault 2.15 m over the floor, which the camera keeps clear of by 0.24 m.
        let vault = |from: Geodetic, to: Geodetic| {
            let room_m = 21.91 - from.height_m;
            let rises_m = to.height_m - from.height_m;
            (rises_m > room_m)
                .then(|| from.to_ecef().distance(to.to_ecef()) * (room_m / rises_m).max(0.0))
        };
        let room = CameraRoom {
            wall_m: &vault,
            ..open(&|_, _| Some(20.0))
        };
        let mut away_m = 0.0;
        for _ in 0..40 {
            let (eye, ..) = controls.view(&followed, PlayerActivity::InDrain, &room);
            away_m = eye.to_ecef().distance(feet.to_ecef());
            assert!(eye.height_m < 21.91);
        }
        assert!(away_m > 3.0, "{away_m}");
    }

    #[test]
    fn the_camera_goes_back_for_what_is_towed_and_not_all_at_once() {
        let mut controls = PlayControls::new(0.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let followed = Transform::from_translation(place.to_ecef());
        let ground = |_: f64, _: f64| Some(30.0);
        let mut behind_m = |towed_m: f64| {
            let room = CameraRoom {
                ground_m: &ground,
                wall_m: &|_, _| None,
                elapsed_s: 0.1,
                looks_past: false,
                low_m: 0.0,
                leans: 0.0,
                is_beneath: false,
                towed_m,
            };
            let (eye, _, _) = controls.view(&followed, PlayerActivity::Driving, &room);
            (place.latitude_rad - eye.latitude_rad) * 6_371_000.0
        };
        let alone = behind_m(0.0);
        let first = behind_m(4.0);
        assert!((0.1..0.5).contains(&(first - alone)), "{alone} {first}");
        for _ in 0..12 {
            behind_m(4.0);
        }
        let towing = behind_m(4.0) - alone;
        assert!((3.5..4.1).contains(&towing), "{towing}");
        for _ in 0..12 {
            behind_m(0.0);
        }
        assert!((behind_m(0.0) - alone).abs() < 0.01);
    }

    #[test]
    fn whoever_aims_is_looked_past_and_not_through_a_wall() {
        let mut controls = PlayControls::new(0.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let followed = Transform::from_translation(place.to_ecef());
        let frame = LocalFrame::at(place);
        let mut beside_m = |aims: bool, wall: Option<f64>| {
            let room = CameraRoom {
                ground_m: &|_, _| Some(30.0),
                wall_m: &|_, _| wall,
                elapsed_s: 0.2,
                looks_past: aims,
                low_m: 0.0,
                towed_m: 0.0,
                leans: 0.0,
                is_beneath: false,
            };
            let (eye, _, _) = controls.view(&followed, PlayerActivity::OnFoot, &room);
            frame.to_local(eye.to_ecef()).x
        };
        assert!(beside_m(false, None).abs() < 0.01);
        assert!((0.4..0.6).contains(&beside_m(true, None)), "it moves over");
        assert!((beside_m(true, None) - SHOULDER_M).abs() < 0.01);
        assert!(beside_m(true, Some(0.1)) < 0.01, "there is a wall");
        beside_m(false, None);
        assert!(beside_m(false, None).abs() < 0.01, "and it goes back");
        // A wall close behind them puts their head before whom they look at.
        for _ in 0..3 {
            beside_m(false, Some(1.9));
        }
        assert!(beside_m(false, Some(1.9)) > 0.5, "it looks past them there");
        for _ in 0..20 {
            beside_m(false, None);
        }
        assert!(beside_m(false, None).abs() < 0.01, "and not in the open");
    }

    #[test]
    fn a_bus_rider_in_the_first_person_looks_out_from_their_seat() {
        let mut controls = PlayControls::new(0.0);
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 20.0));
        let bus =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        let eye = |controls: &mut PlayControls| {
            let (eye, _, _) = controls.view(&bus, PlayerActivity::OnBus, &open(&|_, _| None));
            frame.to_local(eye.to_ecef())
        };
        assert!(eye(&mut controls).length() > 6.0, "from outside at first");
        controls.handle(&[key(Key::V, true)], 0.016);
        let seated = eye(&mut controls);
        assert!(
            (seated - BUS_EYE_M.as_dvec3()).length() < 0.01,
            "{seated:?}"
        );
    }

    #[test]
    fn enter_opens_a_line_to_say_and_enter_sends_it() {
        let mut controls = PlayControls::new(1.0);
        let moving = controls.handle(&[key(Key::W, true)], 0.016);
        assert_eq!(moving.forward, 1.0);
        controls.handle(&[key(Key::B, true)], 0.016);
        assert!(controls.is_talking());
        let typing = controls.handle(
            &[
                key(Key::Enter, true),
                key(Key::H, true),
                key(Key::I, true),
                key(Key::W, true),
            ],
            0.016,
        );
        // Nothing is held while typing, and the keys spell words.
        assert!(typing.forward == 0.0 && !controls.is_talking());
        assert_eq!(controls.saying(), Some("hiw"));
        assert!(controls.typing().is_none() && controls.is_typing());
        controls.handle(&[key(Key::Backspace, true), key(Key::Enter, true)], 0.016);
        assert_eq!(controls.take_said().as_deref(), Some("hi"));
        assert!(controls.take_said().is_none() && !controls.is_typing());
        // The same words can be looked for instead, and only as many as fit.
        controls.spell(Spelling::Saying);
        controls.handle(&vec![key(Key::A, true); 60], 0.016);
        assert_eq!(controls.spelling(), Some(Spelling::Saying));
        controls.handle(&[key(Key::Tab, true)], 0.016);
        assert_eq!(controls.typing().map(str::len), Some(MAX_SEARCH_CHARS));
        controls.handle(&[key(Key::Escape, true)], 0.016);
        // Escape gives up a line, and an empty line says nothing.
        controls.handle(&[key(Key::Enter, true), key(Key::A, true)], 0.016);
        controls.handle(&[key(Key::Escape, true)], 0.016);
        controls.handle(&[key(Key::Enter, true), key(Key::Enter, true)], 0.016);
        assert!(controls.take_said().is_none() && controls.take_search().is_none());
    }

    #[test]
    fn shift_types_capitals_and_marks_but_not_in_a_search() {
        let mut controls = PlayControls::new(0.0);
        controls.spell(Spelling::Writing);
        let shift = |held| key(Key::ShiftLeft, held);
        let words = [
            shift(true),
            key(Key::W, true),
            shift(false),
            key(Key::H, true),
            key(Key::O, true),
            key(Key::Quote, true),
            key(Key::S, true),
            shift(true),
            key(Key::Slash, true),
            key(Key::Digit1, true),
        ];
        controls.handle(&words, 0.016);
        assert_eq!(controls.writing(), Some("Who's?!"));
        // What was held when one line ended is not held in the next.
        controls.handle(&[key(Key::Enter, true)], 0.016);
        controls.spell(Spelling::Seeking);
        controls.handle(&[key(Key::A, true), shift(true), key(Key::B, true)], 0.016);
        assert_eq!(controls.seeking(), Some("ab"));
        // An Arabic question has its own mark.
        controls.know_arabic(true);
        controls.spell(Spelling::Writing);
        controls.handle(&[shift(true), key(Key::Slash, true)], 0.016);
        assert_eq!(controls.writing(), Some("؟"));
    }

    #[test]
    fn whoever_plays_in_arabic_types_its_letters_and_may_change_to_others() {
        let mut controls = PlayControls::new(0.0);
        controls.know_arabic(true);
        let press = |controls: &mut PlayControls, keys: &[Key]| {
            let events: Vec<_> = keys.iter().map(|it| key(*it, true)).collect();
            controls.handle(&events, 0.016);
        };
        press(&mut controls, &[Key::Enter]);
        assert_eq!(controls.other_letters(), Some("abc"));
        press(
            &mut controls,
            &[
                Key::L,
                Key::V,
                Key::P,
                Key::F,
                Key::H,
                Key::Space,
                Key::Digit7,
            ],
        );
        assert_eq!(controls.saying(), Some("مرحبا 7"));
        press(&mut controls, &[Key::AltLeft, Key::H, Key::I]);
        assert_eq!(controls.saying(), Some("مرحبا 7hi"));
        assert_eq!(controls.other_letters(), Some("أبت"));
        // The map has its names in Latin letters.
        press(&mut controls, &[Key::Escape, Key::T, Key::A]);
        assert_eq!(controls.typing(), Some("a"));
        controls.know_arabic(false);
        press(&mut controls, &[Key::Escape, Key::Enter, Key::A]);
        assert_eq!(
            (controls.saying(), controls.other_letters()),
            (Some("a"), None)
        );
    }

    #[test]
    fn keys_become_intent_and_stay_held_between_frames() {
        let mut controls = PlayControls::new(1.0);
        let first = controls.handle(
            &[
                key(Key::W, true),
                key(Key::D, true),
                key(Key::ShiftLeft, true),
                key(Key::E, true),
            ],
            0.016,
        );
        assert_eq!((first.forward, first.right), (1.0, 1.0));
        assert!(first.sprint && !first.jump);
        assert_eq!(first.use_presses, 1);
        assert_eq!(first.heading_rad, 1.0);
        let second = controls.handle(&[key(Key::D, false), key(Key::S, true)], 0.016);
        // Forward and back together cancel.
        assert_eq!((second.forward, second.right), (0.0, 0.0));
        assert_eq!(second.use_presses, 1, "holding E is one press");
        assert_eq!(second.sequence, first.sequence + 1);
    }

    #[test]
    fn digits_choose_and_a_typed_name_is_handed_over_once() {
        let mut controls = PlayControls::new(0.0);
        let sent = controls.handle(&[key(Key::I, true), key(Key::Digit3, true)], 0.016);
        assert_eq!(
            (sent.bag_presses, sent.choice, sent.choice_presses),
            (1, 3, 1)
        );
        let sent = controls.handle(&[key(Key::Escape, true)], 0.016);
        assert_eq!((sent.choice, sent.choice_presses), (0, 2));

        // While a name is typed the keys spell it and do nothing else.
        let typed = [
            Key::T,
            Key::P,
            Key::I,
            Key::E,
            Key::W,
            Key::Backspace,
            Key::R,
        ]
        .map(|letter| key(letter, true));
        let sent = controls.handle(&typed, 0.016);
        assert_eq!(controls.typing(), Some("pier"));
        assert_eq!(
            (sent.forward, sent.use_presses, sent.bag_presses),
            (0.0, 0, 1)
        );
        assert_eq!(controls.take_search(), None);
        controls.handle(&[key(Key::Enter, true)], 0.016);
        assert_eq!(controls.typing(), None);
        assert_eq!(controls.take_search().as_deref(), Some("pier"));
        assert_eq!(controls.take_search(), None);

        // Escape gives up without asking for anything.
        controls.handle(
            &[key(Key::T, true), key(Key::A, true), key(Key::Escape, true)],
            0.016,
        );
        assert_eq!(controls.typing(), None);
        assert_eq!(controls.take_search(), None);
    }

    #[test]
    fn the_save_key_asks_once_and_not_while_typing() {
        let mut controls = PlayControls::new(0.0);
        assert!(!controls.take_save());
        controls.handle(&[key(Key::F9, true), key(Key::F9, false)], 0.016);
        assert!(controls.take_save());
        assert!(!controls.take_save());
        controls.handle(&[key(Key::T, true), key(Key::F9, true)], 0.016);
        assert!(!controls.take_save());
    }

    #[test]
    fn the_camera_turns_with_the_pointer_only_while_a_button_is_held() {
        let mut controls = PlayControls::new(0.0);
        let moved = InputEvent::PointerMoved { dx: 100.0, dy: 0.0 };
        let idle = controls.handle(&[moved], 0.016);
        assert_eq!(idle.heading_rad, 0.0);
        let press = InputEvent::PointerButton {
            button: PointerButton::Primary,
            pressed: true,
        };
        let turned = controls.handle(&[press, moved], 0.016);
        assert!((f64::from(turned.heading_rad) - 0.45).abs() < 1e-6);
        assert!((f64::from(turned.looked_rad) - 0.45).abs() < 1e-6);
        assert!(controls.is_looking());

        // Arrow keys turn it too, by time held.
        let mut keys = PlayControls::new(0.0);
        keys.handle(&[key(Key::ArrowRight, true)], 0.0);
        let after = keys.handle(&[], 0.1);
        assert!((f64::from(after.heading_rad) - 0.18).abs() < 1e-6);
        keys.handle(&[key(Key::V, true)], 0.0);
        assert_eq!(keys.rig().kind, CameraKind::FirstPerson);
    }

    #[test]
    fn the_camera_sits_behind_a_person_and_farther_behind_a_car() {
        let mut controls = PlayControls::new(0.0);
        let place = Geodetic::from_degrees(34.01, -118.49, 30.0);
        let followed = Transform::from_translation(place.to_ecef());
        let ground = |_: f64, _: f64| Some(30.0);
        let (eye, heading, pitch) =
            controls.view(&followed, PlayerActivity::OnFoot, &open(&ground));
        assert_eq!(heading, 0.0);
        assert!(pitch < 0.0);
        // Facing north, the camera is south of the person and above their head.
        assert!(eye.latitude_rad < place.latitude_rad);
        assert!(
            eye.height_m > 31.65 && eye.height_m < 34.0,
            "{}",
            eye.height_m
        );
        let behind = |eye: Geodetic| (place.latitude_rad - eye.latitude_rad) * 6_371_000.0;
        let on_foot = behind(eye);
        assert!((on_foot - 4.4).abs() < 0.3, "{on_foot} m behind");
        // Somebody crouched is looked at lower.
        let low = CameraRoom {
            low_m: 0.6,
            towed_m: 0.0,
            leans: 0.0,
            is_beneath: false,
            ..open(&ground)
        };
        let (crouched, _, _) = controls.view(&followed, PlayerActivity::OnFoot, &low);
        let (upright, _, _) = controls.view(&followed, PlayerActivity::OnFoot, &open(&ground));
        assert!((upright.height_m - crouched.height_m - 0.6).abs() < 0.01);
        // Under a dock the camera stays in the water with them, below their head.
        let beneath = CameraRoom {
            is_beneath: true,
            ..open(&ground)
        };
        let (under, _, _) = controls.view(&followed, PlayerActivity::OnFoot, &beneath);
        assert!(under.height_m < 30.0 + PERSON_FOCUS_M, "{}", under.height_m);
        let (eye, _, _) = controls.view(&followed, PlayerActivity::Driving, &open(&ground));
        assert!(behind(eye) > on_foot * 1.5);

        // A hillside behind lifts the camera over it.
        let hill = |latitude: f64, _: f64| {
            Some(if latitude < place.latitude_rad - 2e-7 {
                40.0
            } else {
                30.0
            })
        };
        let (eye, _, _) = controls.view(&followed, PlayerActivity::OnFoot, &open(&hill));
        assert!(eye.height_m >= 40.3);
    }

    #[test]
    fn a_mouse_looks_around_from_a_click_on_until_it_is_freed() {
        let mut controls = PlayControls::new(0.0);
        let button = |button, pressed| InputEvent::PointerButton { button, pressed };
        let moved = InputEvent::PointerMoved { dx: 40.0, dy: 0.0 };
        controls.free_pointer(true);
        controls.handle(&[moved], 0.016);
        assert_eq!(controls.rig().heading_rad, 0.0, "it was not taken up yet");
        let (first, second) = (PointerButton::Primary, PointerButton::Secondary);
        let asked = controls.handle(&[button(first, true), button(first, false), moved], 0.016);
        assert!(controls.is_looking() && controls.rig().heading_rad > 0.1);
        assert_eq!(
            asked.strike_presses, 0,
            "the click that takes it up is no blow"
        );
        let asked = controls.handle(&[button(first, true), button(second, true)], 0.016);
        assert_eq!((asked.strike_presses, asked.guard), (1, true));
        // Over a list it points, and afterwards it goes on.
        controls.free_pointer(false);
        assert!(!controls.is_looking());
        controls.free_pointer(true);
        assert!(controls.is_looking());
        assert!(!controls.handle(&[], 0.016).guard, "nothing stays held");
        controls.handle(&[InputEvent::PointerFreed { by_player: true }], 0.016);
        assert!(!controls.is_looking());
    }
}
