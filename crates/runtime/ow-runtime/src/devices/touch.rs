//! A touch screen: a stick under the left thumb, buttons under the right,
//! and everywhere else to look around with.

use super::ring::{HELD_S, Ring, from_middle};
use super::words::letters_in;
use super::{Moment, Steering, Way};
use crate::DoorStands;
use crate::play::{panel_line_at_px, text_width_px};
use crate::settings::TouchProfile;
use ow_port_platform::{Key, TouchPhase, Viewport};
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_session::PlayerActivity;
use std::sync::Arc;

/// How far a thumb goes from where it landed to push the stick right over,
/// in logical pixels.
const STICK_PX: f32 = 56.0;
/// How far past that it goes to run, as a multiple.
const RUN_FROM: f32 = 1.5;
/// How far a thumb goes before the stick answers, in logical pixels.
const STICK_REST_PX: f32 = 6.0;
/// The radius of the knob of the stick, in logical pixels.
const KNOB_PX: f32 = 24.0;
/// The share of the screen's width, from the left, the stick is in.
const STICK_WIDTH: f32 = 0.42;
/// The share of the screen's height, from the top, above the stick.
const STICK_TOP: f32 = 0.4;
/// How far the view turns for a drag of one logical pixel, in radians.
const LOOK_RAD_PER_PX: f64 = 0.006;
/// How little a finger may have moved for it to have tapped what is on the screen, in
/// logical pixels.
const POKE_PX: f32 = 6.0;
/// How far a finger slides from the button that opens the wheel before it points at anything,
/// in logical pixels.
const SLID_PX: f32 = 24.0;
/// How far beyond a button's rim a finger still presses it, in logical
/// pixels.
const NEAR_PX: f32 = 8.0;
/// The size of the words on a button, in logical pixels.
const LABEL_PX: f32 = 14.0;
/// How much of an open list's width can be touched, as a share of the
/// screen's.
const LIST_WIDTH: f32 = 0.6;
/// The narrowest screen that has room for the outer buttons, in logical
/// pixels.
const ROOMY_PX: f32 = 640.0;

/// Where the buttons for the right thumb are: left of and above the bottom
/// right corner, and their radius, in logical pixels, the handiest first.
const THUMB: [(f32, f32, f32); 8] = [
    (68.0, 68.0, 40.0),
    (158.0, 56.0, 34.0),
    (66.0, 160.0, 32.0),
    (146.0, 136.0, 30.0),
    (236.0, 52.0, 28.0),
    (222.0, 126.0, 28.0),
    (306.0, 50.0, 26.0),
    (294.0, 122.0, 26.0),
];
/// Where a number or a letter goes that a prompt asks for and that has no button: the last of
/// them.
const OFFERED: usize = 7;
/// How many of the places for the thumb are there on the narrowest screen.
const ALWAYS_SHOWN: usize = 6;
/// The buttons along the top right: how far down, how far apart and their
/// radius, in logical pixels.
const TOP: (f32, f32, f32) = (104.0, 60.0, 25.0);
/// How far from the right the middle of the first of them is, in logical pixels.
const TOP_FROM_SIDE_PX: f32 = 40.0;
/// How far up from the bottom the buttons for the right thumb reach, in logical pixels.
const THUMB_HIGH_PX: f32 = 192.0;

/// What the right thumb has to press while taking pictures.
const PICTURING: &[(&str, Key)] = &[
    ("Take", Key::Space),
    ("Closer", Key::R),
    ("Wider", Key::X),
    ("Up", Key::E),
    ("Down", Key::Q),
    ("Light", Key::I),
    ("Dark", Key::B),
];

/// The same with a phone in the hand.
const WITH_PHONE: &[(&str, Key)] = &[
    ("Take", Key::Space),
    ("Closer", Key::R),
    ("Wider", Key::X),
    ("Turn", Key::V),
    ("Blur", Key::G),
];

/// What the right thumb has to press while building a place.
const BUILDING: &[(&str, Key)] = &[
    ("Put", Key::Space),
    ("Things", Key::F),
    ("Turn", Key::R),
    ("Undo", Key::Z),
    ("Up", Key::E),
    ("Down", Key::Q),
    ("Raise", Key::I),
    ("Lower", Key::B),
];

/// What the right thumb has to press while watching a run again.
const WATCHING: &[(&str, Key)] = &[("Pause", Key::Space), ("On", Key::G), ("Back", Key::Q)];

/// One button on the screen.
#[derive(Debug, Clone, PartialEq)]
struct Button {
    label: String,
    key: Key,
    /// Its middle, in logical pixels from the top left.
    at: (f32, f32),
    radius_px: f32,
}

/// The size of the screen in logical pixels.
pub(super) fn size(viewport: Viewport) -> (f32, f32) {
    let scale = if viewport.scale_factor > 0.0 {
        viewport.scale_factor
    } else {
        1.0
    };
    (
        viewport.width_px as f32 / scale,
        viewport.height_px as f32 / scale,
    )
}

/// What the right thumb has to press, the handiest first.
fn thumb(activity: PlayerActivity) -> &'static [(&'static str, Key)] {
    match activity {
        PlayerActivity::Swimming | PlayerActivity::Diving => &[
            ("Up", Key::Space),
            ("Use", Key::E),
            ("Down", Key::C),
            ("Hook", Key::G),
        ],
        PlayerActivity::Freefall
        | PlayerActivity::Wingsuit
        | PlayerActivity::Parachute
        | PlayerActivity::Swinging
        | PlayerActivity::Jetpack
        | PlayerActivity::Falling => &[
            ("Up", Key::Space),
            ("Use", Key::E),
            ("Gear", Key::F),
            ("Hook", Key::G),
            ("Down", Key::C),
        ],
        PlayerActivity::OnRings => &[("Let go", Key::E)],
        PlayerActivity::AtGame => &[("Play", Key::Q), ("Leave", Key::E)],
        PlayerActivity::OnSwing => &[
            ("Forward", Key::W),
            ("Slower", Key::S),
            ("Leap", Key::Space),
            ("Off", Key::E),
        ],
        PlayerActivity::OnSlide => &[],
        PlayerActivity::OnSeesaw => &[("Kick off", Key::W), ("Off", Key::E)],
        PlayerActivity::InTree => &[("Down", Key::E), ("Jump", Key::Space)],
        PlayerActivity::InDrain | PlayerActivity::InSewer => &[("Use", Key::E)],
        PlayerActivity::OnBars => &[("Let go", Key::E)],
        PlayerActivity::OnBoard => &[("Bounce", Key::Space), ("Off", Key::E)],
        PlayerActivity::Exercising => &[("Stop", Key::E)],
        PlayerActivity::OnDome => &[("Down", Key::E)],
        PlayerActivity::Sleeping => &[("Get up", Key::E)],
        PlayerActivity::Surfing => &[("Jump", Key::Space), ("Off", Key::C)],
        PlayerActivity::Driving => &[
            ("Go", Key::W),
            ("Brake", Key::S),
            ("Out", Key::E),
            ("Drift", Key::Space),
        ],
        // On two wheels the weight of whoever rides counts: back lifts the front wheel, and
        // forward with the brake the back one.
        PlayerActivity::Riding => &[
            ("Go", Key::W),
            ("Brake", Key::S),
            ("Out", Key::E),
            ("Drift", Key::Space),
            ("Lift", Key::C),
            ("Lean", Key::ShiftLeft),
        ],
        PlayerActivity::Boating => &[
            ("Go", Key::W),
            ("Back", Key::S),
            ("Out", Key::E),
            ("Bow+", Key::Space),
            ("Bow-", Key::C),
        ],
        PlayerActivity::JetSkiing | PlayerActivity::Paddling | PlayerActivity::Kayaking => {
            &[("Go", Key::W), ("Back", Key::S), ("Out", Key::E)]
        }
        PlayerActivity::Sailing | PlayerActivity::Windsurfing => {
            &[("Haul", Key::W), ("Ease", Key::S), ("Out", Key::E)]
        }
        PlayerActivity::Flying => &[
            ("Faster", Key::W),
            ("Slower", Key::S),
            ("Out", Key::E),
            ("Flaps", Key::F),
            ("Wheels", Key::G),
        ],
        PlayerActivity::Helicopter => &[
            ("Up", Key::Space),
            ("Down", Key::C),
            ("Out", Key::E),
            ("Lift", Key::G),
        ],
        // The left thumb drives, or turns and reaches with the arm of a crane.
        PlayerActivity::Operating => &[
            ("Up", Key::Space),
            ("Down", Key::C),
            ("Hook", Key::G),
            ("Dig", Key::F),
            ("Out", Key::E),
        ],
        PlayerActivity::Submerged => &[("Up", Key::Space), ("Down", Key::C), ("Out", Key::E)],
        PlayerActivity::DrivingTrain => &[
            ("Go", Key::W),
            ("Brake", Key::S),
            ("Out", Key::E),
            ("Horn", Key::Space),
            ("Ends", Key::Q),
        ],
        PlayerActivity::OnBus
        | PlayerActivity::Passenger
        | PlayerActivity::OnTrain
        | PlayerActivity::OnCarousel
        | PlayerActivity::OnWheel => &[("Out", Key::E)],
        PlayerActivity::Waiting | PlayerActivity::OnLift | PlayerActivity::Rescued => &[],
        PlayerActivity::OnFoot | PlayerActivity::Down | PlayerActivity::Climbing => &[
            ("Jump", Key::Space),
            ("Use", Key::E),
            ("Hit", Key::R),
            ("Duck", Key::C),
            ("Gear", Key::F),
            ("Hook", Key::G),
            ("Push", Key::Q),
        ],
    }
}

/// Every button on the screen at a moment.
fn buttons(moment: &Moment<'_>) -> Vec<Button> {
    let (width, height) = size(moment.viewport);
    let top = |labels: &[(&str, Key)]| -> Vec<Button> {
        let (down, apart, radius_px) = TOP;
        // A narrow screen has them in more than one row, beside the small map.
        let map_px = if moment.activity.is_some() {
            crate::play::MAP_ENDS_PX
        } else {
            0.0
        };
        let room_px = width - map_px - TOP_FROM_SIDE_PX - radius_px;
        let in_row = (room_px / apart).max(0.0) as usize + 1;
        labels
            .iter()
            .enumerate()
            .map(|(place, (label, key))| Button {
                label: (*label).to_owned(),
                key: *key,
                at: (
                    width - TOP_FROM_SIDE_PX - apart * (place % in_row) as f32,
                    down + apart * (place / in_row) as f32,
                ),
                radius_px,
            })
            .collect()
    };
    let Some(activity) = moment.activity else {
        let mut labels = vec![
            ("Map", Key::M),
            ("Names", Key::L),
            ("Find", Key::T),
            ("Style", Key::B),
            ("Time", Key::Y),
            ("Pins", Key::P),
        ];
        if moment.door == DoorStands::Outside {
            labels.push(("Go in", Key::Enter));
        }
        labels.push(("Menu", Key::Escape));
        return top(&labels);
    };
    if !moment.panel.is_empty() {
        return top(&[("Close", Key::Digit0)]);
    }
    // The map needs the room of what is for walking. Whoever drives needs the pedals still.
    if moment.mapped && activity == PlayerActivity::OnFoot {
        return top(&[("Find", Key::T), ("Map", Key::M), ("Menu", Key::Escape)]);
    }
    let mut labels: Vec<(&str, Key)> = if moment.in_hand {
        vec![("Leave", Key::P)]
    } else if moment.picturing {
        vec![
            ("Leave", Key::P),
            ("Reset", Key::Digit0),
            ("Hour-", Key::Comma),
            ("Hour+", Key::Period),
            ("Blur", Key::G),
        ]
    } else if moment.building {
        vec![
            ("Back", Key::C),
            ("Drop", Key::Backspace),
            ("Copy", Key::V),
            ("Colour", Key::G),
            ("Small", Key::Comma),
            ("Large", Key::Period),
            ("Menu", Key::Escape),
        ]
    } else if moment.watching {
        vec![("Leave", Key::U), ("View", Key::V)]
    } else if activity == PlayerActivity::Driving {
        vec![
            ("Bag", Key::I),
            ("Map", Key::M),
            ("View", Key::V),
            ("Radio", Key::Period),
            ("Find", Key::T),
            ("Menu", Key::Escape),
        ]
    } else {
        vec![
            ("Bag", Key::I),
            ("Map", Key::M),
            ("View", Key::V),
            ("Phone", Key::N),
            ("Talk", Key::B),
            ("Menu", Key::Escape),
        ]
    };
    // At the end, so that no other button moves. All else is in the menu.
    if moment.inspecting {
        // In the place of the last one before the menu, as the words about what is looked at
        // reach up to these.
        if let Some(place) = labels.len().checked_sub(2) {
            labels[place] = ("Hold", Key::Backquote);
        }
    } else if moment.making {
        labels.push(("Make", Key::U));
    } else if moment.races {
        labels.push(("Runs", Key::U));
    }
    let mut buttons = top(&labels);
    // Clear of the credits, as far as the buttons at the top leave room for it.
    let top_px = buttons
        .iter()
        .map(|button| button.at.1 + button.radius_px)
        .fold(0.0, f32::max);
    let below_px = moment
        .below_px
        .min(height - top_px - THUMB_HIGH_PX)
        .max(0.0);
    let mut place = |slot: usize, label: &str, key: Key| {
        if let Some((left, up, radius_px)) = THUMB.get(slot)
            && (slot < ALWAYS_SHOWN || width >= ROOMY_PX || slot == OFFERED)
        {
            buttons.push(Button {
                label: label.to_owned(),
                key,
                at: (width - left, height - below_px - up),
                radius_px: *radius_px,
            });
        }
    };
    let thumb = if moment.in_hand {
        WITH_PHONE
    } else if moment.picturing {
        PICTURING
    } else if moment.building {
        BUILDING
    } else if moment.watching {
        WATCHING
    } else {
        thumb(activity)
    };
    for (slot, (label, key)) in thumb.iter().enumerate() {
        place(slot, label, *key);
    }
    if let Some(key) = moment.offered()
        && let Some(number) = crate::play::digit(key)
    {
        place(OFFERED, &number.to_string(), key);
        return buttons;
    }
    // A letter that is asked for and that nothing on the screen stands for gets a button too.
    let has_button = |key: Key| {
        matches!(key, Key::W | Key::A | Key::S | Key::D)
            || labels.iter().chain(thumb).any(|(_, known)| *known == key)
    };
    let mut asked = letters_in(moment.prompt).filter(|(_, key)| !has_button(*key));
    if let Some((letter, key)) = asked.next() {
        // Where there is no button for the phone, it is called what it is called elsewhere.
        let letter = if key == Key::N { "Phone" } else { letter };
        place(OFFERED, letter, key);
        // The second of two that go together, as far as there is a place for it.
        if let Some((letter, key)) = asked.find(|(_, other)| *other != key)
            && thumb.len() < ALWAYS_SHOWN
        {
            place(thumb.len(), letter, key);
        }
    } else if moment.fights {
        place(OFFERED, "Guard", Key::X);
    }
    buttons
}

/// What the button for a key says just now.
pub(super) fn name_of(key: Key, moment: &Moment<'_>) -> Option<String> {
    let named = if key == Key::Tab { Key::I } else { key };
    let button = buttons(moment)
        .into_iter()
        .find(|button| button.key == named);
    if let Some(button) = button.as_ref().filter(|_| key == Key::Tab) {
        return Some(format!("{}, held", button.label));
    }
    if let Some(button) = button {
        return Some(button.label);
    }
    // What has no button of its own is chosen from the menu.
    if matches!(key, Key::T | Key::P | Key::Y | Key::O | Key::U | Key::Z) {
        return Some("Menu".to_owned());
    }
    matches!(key, Key::W | Key::A | Key::S | Key::D).then(|| "the stick".to_owned())
}

/// What a finger is doing.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Role {
    /// Pushing the stick.
    Stick,
    /// Looking around, or pulling the ground of a camera of its own.
    Look,
    /// Holding down a button. False until a frame has seen it.
    Press(Key, bool),
    /// Holding down the one that shows the belongings when it is tapped and the wheel of what
    /// can be held when it is held: for how long, in seconds.
    Bag(f64),
    /// Nothing: it has done what it came for.
    Done,
}

/// A finger on the screen.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Finger {
    id: u64,
    from: (f32, f32),
    at: (f32, f32),
    /// Where it was when last read.
    was: (f32, f32),
    role: Role,
}

/// A disc drawn once: its radius in pixels, whether it is held down, and
/// its picture.
type Disc = (u32, bool, Arc<[u8]>);

/// Every finger on the screen.
#[derive(Debug, Default)]
pub(super) struct Touches {
    fingers: Vec<Finger>,
    /// Keys pressed and let go since last read.
    taps: Vec<Key>,
    /// Where the world was tapped since last read.
    pokes: Vec<(f32, f32)>,
    /// How far fingers that looked around and are gone went after they were last read.
    left: (f32, f32),
    /// Whether the finger that opened the wheel was let go since last read.
    leaves_wheel: bool,
    /// Whether one thumb does everything.
    one_thumb: bool,
    /// How far forward somebody goes on who let the stick of one thumb go past its rim: the
    /// thumb is free for a button then.
    goes_on: Option<f32>,
    discs: Vec<Disc>,
}

impl Touches {
    pub(super) fn let_go(&mut self) {
        self.fingers.clear();
    }

    /// Whether a thumb is on the stick.
    pub(super) fn has_stick(&self) -> bool {
        self.fingers.iter().any(|finger| finger.role == Role::Stick)
    }

    /// Every finger on the screen has done what it came for.
    pub(super) fn rest(&mut self) {
        for finger in &mut self.fingers {
            finger.role = Role::Done;
        }
    }

    /// Takes in what a finger did, at a place in logical pixels from the
    /// top left. For the left hand everything is on the other side.
    pub(super) fn touch(
        &mut self,
        id: u64,
        phase: TouchPhase,
        at: (f32, f32),
        moment: &Moment<'_>,
        held: &TouchProfile,
    ) {
        self.one_thumb = held.one_thumb;
        match phase {
            TouchPhase::Started => {
                self.fingers.retain(|finger| finger.id != id);
                let on = if held.left_handed {
                    (size(moment.viewport).0 - at.0, at.1)
                } else {
                    at
                };
                // The wheel is the same way round for either hand.
                let role = match Ring::key_at(at, moment) {
                    Some(key) => Role::Press(key, false),
                    None => self.role_at(on, moment),
                };
                self.fingers.push(Finger {
                    id,
                    from: at,
                    at,
                    was: at,
                    role,
                });
            }
            TouchPhase::Moved => {
                if let Some(finger) = self.fingers.iter_mut().find(|finger| finger.id == id) {
                    finger.at = at;
                }
            }
            TouchPhase::Ended => {
                let stick = self.fingers.iter().find(|finger| finger.id == id);
                if let Some(stick) = stick.filter(|it| it.role == Role::Stick && self.one_thumb) {
                    let up_px = stick.from.1 - stick.at.1;
                    self.goes_on = (up_px > STICK_PX * RUN_FROM).then_some(1.0);
                }
                self.fingers.retain(|finger| {
                    if finger.id == id
                        && let Role::Press(key, false) = finger.role
                    {
                        self.taps.push(key);
                    }
                    if finger.id == id
                        && let Role::Bag(held_s) = finger.role
                    {
                        if held_s < HELD_S {
                            self.taps.push(Key::I);
                        } else {
                            self.leaves_wheel = true;
                        }
                    }
                    let moved = (finger.at.0 - finger.from.0).hypot(finger.at.1 - finger.from.1);
                    if finger.id == id
                        && matches!(finger.role, Role::Look | Role::Stick)
                        && moved <= POKE_PX
                    {
                        self.pokes.push(finger.at);
                    } else if finger.id == id && finger.role == Role::Look {
                        // A quick swipe may be over within one frame.
                        self.left.0 += finger.at.0 - finger.was.0;
                        self.left.1 += finger.at.1 - finger.was.1;
                    }
                    finger.id != id
                });
            }
        }
    }

    /// What a finger that lands at a place is for.
    fn role_at(&self, at: (f32, f32), moment: &Moment<'_>) -> Role {
        let (width, height) = size(moment.viewport);
        // The nearest, where two are close together.
        let button = buttons(moment)
            .into_iter()
            .map(|button| {
                let far = (at.0 - button.at.0).hypot(at.1 - button.at.1) - button.radius_px;
                (far, button.key)
            })
            .filter(|(far, _)| *far <= NEAR_PX)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, key)) = button {
            return if key == Key::I && moment.plays() {
                Role::Bag(0.0)
            } else {
                Role::Press(key, false)
            };
        }
        let list_width = if self.one_thumb { 1.0 } else { LIST_WIDTH };
        if !moment.panel.is_empty() && at.0 < width * list_width {
            let line = panel_line_at_px(at.1 / moment.text_scale, true, moment.panel.len());
            if let Some((_, key)) = moment
                .choices()
                .into_iter()
                .find(|(number, _)| line == Some(*number))
            {
                return Role::Press(key, false);
            }
        }
        let steered = moment
            .activity
            .is_some_and(|activity| Way::of(activity) != Way::Aboard);
        let taken = self.has_stick();
        let wide = if self.one_thumb { 1.0 } else { STICK_WIDTH };
        if steered && !taken && at.0 < width * wide && at.1 > height * STICK_TOP {
            Role::Stick
        } else {
            Role::Look
        }
    }

    /// Keys pressed and let go since the last time this was called.
    pub(super) fn take_taps(&mut self) -> Vec<Key> {
        std::mem::take(&mut self.taps)
    }

    /// Where the world, and no button, was tapped since the last time this was called.
    pub(super) fn take_pokes(&mut self) -> Vec<(f32, f32)> {
        std::mem::take(&mut self.pokes)
    }

    /// The keys that are down, what the stick and drags ask for, and how
    /// much farther apart two fingers are than they were.
    pub(super) fn read(
        &mut self,
        moment: &Moment<'_>,
        seconds: f64,
        ring: &mut Ring,
    ) -> (Vec<Key>, Steering, Option<f32>) {
        if std::mem::take(&mut self.leaves_wheel) {
            self.taps.extend(ring.release(moment));
        }
        let mut keys = Vec::new();
        let mut steering = Steering::default();
        let (_, height) = size(moment.viewport);
        let way = moment.activity.map(Way::of);
        let is_steered = matches!(way, Some(Way::OnFoot | Way::Wheels | Way::Hover));
        if self.has_stick() || !is_steered || !moment.panel.is_empty() {
            self.goes_on = None;
        }
        steering.forward = self.goes_on.unwrap_or(0.0);
        for finger in &mut self.fingers {
            match &mut finger.role {
                Role::Press(key, seen) => {
                    *seen = true;
                    keys.push(*key);
                    // A list closes under the finger that chose from it.
                    if crate::play::digit(*key).is_some() {
                        self.taps.push(*key);
                        keys.pop();
                        finger.role = Role::Done;
                    }
                }
                Role::Bag(held_s) => {
                    let was_s = *held_s;
                    *held_s += seconds;
                    if *held_s >= HELD_S {
                        keys.push(Key::Tab);
                    }
                    if was_s < HELD_S && *held_s >= HELD_S {
                        ring.hold();
                    }
                    let moved = (finger.at.0 - finger.from.0).hypot(finger.at.1 - finger.from.1);
                    if moved > SLID_PX {
                        ring.point(from_middle(finger.at, moment), moment);
                    }
                }
                Role::Stick => {
                    let (x, y) = (finger.at.0 - finger.from.0, finger.from.1 - finger.at.1);
                    let far = x.hypot(y);
                    if far <= STICK_REST_PX {
                        continue;
                    }
                    let share = (far / STICK_PX).min(1.0) / far;
                    steering.right = x * share;
                    let ahead = y * share;
                    match way {
                        Some(Way::Wheels) if self.one_thumb => steering.forward = ahead,
                        Some(Way::Wheels) => {}
                        Some(Way::Plane) => {
                            if ahead < -0.4 {
                                keys.push(Key::Space);
                            } else if ahead > 0.4 {
                                keys.push(Key::C);
                            }
                        }
                        _ => {
                            steering.forward = ahead;
                            if far > STICK_PX * RUN_FROM {
                                keys.push(Key::ShiftLeft);
                            }
                        }
                    }
                }
                Role::Look | Role::Done => {}
            }
        }
        let looking: Vec<Finger> = self
            .fingers
            .iter()
            .filter(|finger| finger.role == Role::Look)
            .copied()
            .collect();
        let mut pinch = None;
        let turn = |steering: &mut Steering, dx: f32, dy: f32| {
            steering.turn_rad = f64::from(dx) * LOOK_RAD_PER_PX;
            steering.tilt_rad = -f64::from(dy) * LOOK_RAD_PER_PX;
        };
        match looking.as_slice() {
            [one] => {
                let (dx, dy) = (one.at.0 - one.was.0, one.at.1 - one.was.1);
                if way.is_none() {
                    steering.pulled = (dx / height.max(1.0), dy / height.max(1.0));
                } else {
                    turn(&mut steering, dx, dy);
                }
            }
            [one, two, ..] => {
                let apart = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1).max(1.0);
                let scale = apart(one.at, two.at) / apart(one.was, two.was);
                if (scale - 1.0).abs() > f32::EPSILON {
                    pinch = Some(scale);
                }
                if way.is_none() {
                    // Both together turn the view.
                    turn(
                        &mut steering,
                        (one.at.0 - one.was.0 + two.at.0 - two.was.0) * 0.5,
                        (one.at.1 - one.was.1 + two.at.1 - two.was.1) * 0.5,
                    );
                }
            }
            [] => {
                let (dx, dy) = std::mem::take(&mut self.left);
                if way.is_none() {
                    steering.pulled = (dx / height.max(1.0), dy / height.max(1.0));
                } else {
                    turn(&mut steering, dx, dy);
                }
            }
        }
        self.left = (0.0, 0.0);
        for finger in &mut self.fingers {
            finger.was = finger.at;
        }
        (keys, steering, pinch)
    }

    /// The picture of a disc with a rim, drawn the first time it is asked
    /// for.
    fn disc(&mut self, radius_px: f32, held: bool, middle: (f32, f32)) -> PlacedWidget {
        let radius = radius_px.clamp(4.0, 128.0) as u32;
        let known = self
            .discs
            .iter()
            .position(|(size, down, _)| *size == radius && *down == held);
        let rgba = match known.and_then(|index| self.discs.get(index)) {
            Some((_, _, rgba)) => Arc::clone(rgba),
            None => {
                let rgba = draw_disc(radius, held);
                self.discs.push((radius, held, Arc::clone(&rgba)));
                rgba
            }
        };
        PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [middle.0 - radius as f32, middle.1 - radius as f32],
            widget: Widget::Image {
                width_px: radius * 2,
                height_px: radius * 2,
                revision: DISC_REVISION + u64::from(radius) * 2 + u64::from(held),
                rgba,
            },
        }
    }

    /// The buttons, and the stick while a thumb is on it.
    pub(super) fn widgets(&mut self, moment: &Moment<'_>, left_handed: bool) -> Vec<PlacedWidget> {
        let mut widgets = Vec::new();
        let (width, _) = size(moment.viewport);
        for mut button in buttons(moment) {
            if left_handed {
                button.at.0 = width - button.at.0;
            }
            let held = self.fingers.iter().any(|finger| match finger.role {
                Role::Press(key, _) => key == button.key,
                Role::Bag(_) => button.key == Key::I,
                _ => false,
            });
            widgets.push(self.disc(button.radius_px, held, button.at));
            widgets.push(PlacedWidget {
                anchor: Anchor::TopLeft,
                offset_px: [
                    button.at.0 - text_width_px(&button.label, LABEL_PX) * 0.5,
                    button.at.1 - LABEL_PX * 0.6,
                ],
                widget: Widget::Text {
                    text: button.label,
                    size_px: LABEL_PX,
                    color: [1.0; 4],
                },
            });
        }
        let stick = self
            .fingers
            .iter()
            .find(|finger| finger.role == Role::Stick)
            .copied();
        if let Some(stick) = stick {
            let (x, y) = (stick.at.0 - stick.from.0, stick.at.1 - stick.from.1);
            let share = (STICK_PX / x.hypot(y).max(1.0)).min(1.0);
            let knob = (stick.from.0 + x * share, stick.from.1 + y * share);
            widgets.push(self.disc(STICK_PX, false, stick.from));
            widgets.push(self.disc(KNOB_PX, true, knob));
        }
        widgets
    }
}

/// The first revision of a disc's picture, clear of the small map's.
const DISC_REVISION: u64 = 1 << 40;

/// A disc seen through, with a brighter rim, as red, green, blue and alpha.
fn draw_disc(radius: u32, held: bool) -> Arc<[u8]> {
    let side = radius * 2;
    let rim = radius as f32 - 1.5;
    let (shade, inside) = if held { (255.0, 0.45) } else { (20.0, 0.32) };
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for y in 0..side {
        for x in 0..side {
            let from_middle = |at: u32| at as f32 + 0.5 - radius as f32;
            let far = from_middle(x).hypot(from_middle(y));
            let on_rim = (1.5 - (far - rim).abs()).clamp(0.0, 1.0);
            let within = (rim - far + 0.5).clamp(0.0, 1.0);
            let color = shade + (235.0 - shade) * on_rim;
            let alpha = (within * inside).max(on_rim * 0.75);
            pixels.extend([color as u8, color as u8, color as u8, (alpha * 255.0) as u8]);
        }
    }
    pixels.into()
}
