//! Steering wheels with pedals, and flight sticks with a throttle.
//!
//! No two makes number their axes alike, and many pedals rest at one end. So the game does
//! not know any make: the player turns, presses and pulls each thing once when asked, and
//! [`Learner`] finds the axis that moved, where it rests and how far it goes. What it found
//! is a [`Rig`], which is kept with the settings.

use super::{Steering, Way};
use crate::play::lead::THROTTLE_PER_S;
use ow_port_platform::{InputEvent, Key};
use std::fmt::Write as _;

/// How far an axis has to go for the player to have meant it, of the 2 from end to end.
const MEANT_FROM: f32 = 0.5;
/// How long it is held where it went before it is taken, in seconds.
const HELD_S: f64 = 0.6;
/// What moves less than this is held still, of the 2 from end to end.
const STILL_WITHIN: f32 = 0.02;
/// An axis first seen this near its middle or an end was at rest there.
const RESTS_NEAR: f32 = 0.25;
/// How far a wheel or a stick may lie from its middle and still be at rest, of 1.
const CENTRE_REST: f32 = 0.02;
/// The same for a pedal or a lever.
const PEDAL_REST: f32 = 0.04;
/// How far a stick goes before an aeroplane's nose follows it, of 1.
const PULLED_FROM: f32 = 0.3;
/// Above and below which shares of its way a helicopter's lever has it rise and sink.
const RISES_FROM: f32 = 0.65;
const SINKS_FROM: f32 = 0.35;

/// What a part of a rig is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// The wheel, or the stick from side to side.
    Right,
    /// The pedal to go faster, or the throttle.
    Faster,
    /// The brake.
    Slower,
    /// The stick, to and fro.
    NoseUp,
}

impl Part {
    /// Every part, in the order they are kept in.
    const ALL: [Self; 4] = [Self::Right, Self::Faster, Self::Slower, Self::NoseUp];

    /// Its name where settings are kept.
    fn name(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Faster => "faster",
            Self::Slower => "slower",
            Self::NoseUp => "nose_up",
        }
    }

    /// Whether it rests in the middle.
    fn is_centred(self) -> bool {
        matches!(self, Self::Right | Self::NoseUp)
    }
}

/// One axis of a device, and how it lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lever {
    /// The make of the device it is on, as the platform numbers them.
    pub make: u32,
    /// Which axis of it, by the device's own count.
    pub axis: u32,
    /// Where it rests, -1 to 1.
    pub rest: f32,
    /// Where it is when it is pressed, pulled or turned as far as it goes, -1 to 1.
    pub full: f32,
}

impl Lever {
    /// How far it is from its rest to its full, which is 1; the other way it is below 0.
    fn share(&self, value: f32) -> f32 {
        let way = self.full - self.rest;
        if way.abs() < STILL_WITHIN {
            return 0.0;
        }
        ((value - self.rest) / way).clamp(-1.0, 1.0)
    }
}

/// A steering wheel with pedals or a flight stick with a throttle, as it was learned.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rig {
    levers: [Option<Lever>; Part::ALL.len()],
}

impl Rig {
    /// Whether nothing was learned.
    pub fn is_empty(&self) -> bool {
        self.levers.iter().all(Option::is_none)
    }

    /// What was learned for a part.
    pub fn lever(&self, part: Part) -> Option<&Lever> {
        self.levers.get(part as usize)?.as_ref()
    }

    fn put(&mut self, part: Part, lever: Lever) {
        if let Some(place) = self.levers.get_mut(part as usize) {
            *place = Some(lever);
        }
    }

    fn has_make(&self, make: u32) -> bool {
        self.levers.iter().flatten().any(|lever| lever.make == make)
    }

    /// Writes it as a line of settings by a name, if anything was learned.
    pub(crate) fn write(&self, name: &str, text: &mut String) {
        if self.is_empty() {
            return;
        }
        let _ = write!(text, "{name}");
        for part in Part::ALL {
            if let Some(lever) = self.lever(part) {
                let _ = write!(
                    text,
                    " {} {} {} {} {}",
                    part.name(),
                    lever.make,
                    lever.axis,
                    lever.rest,
                    lever.full
                );
            }
        }
        text.push('\n');
    }

    /// Reads what [`Rig::write`] wrote after the name. A part that cannot be read is left out.
    pub(crate) fn read(text: &str) -> Self {
        let mut rig = Self::default();
        let words: Vec<&str> = text.split_whitespace().collect();
        for part in words.as_chunks::<5>().0 {
            let [name, make, axis, rest, full] = part;
            let place = |text: &str| text.parse::<f32>().ok().filter(|at| at.abs() <= 1.0);
            let part = Part::ALL.into_iter().find(|part| part.name() == *name);
            if let (Some(part), Ok(make), Ok(axis), Some(rest), Some(full)) =
                (part, make.parse(), axis.parse(), place(rest), place(full))
            {
                rig.put(
                    part,
                    Lever {
                        make,
                        axis,
                        rest,
                        full,
                    },
                );
            }
        }
        rig
    }
}

/// What has been learned: a wheel for the road and a stick for the air. Either serves for
/// both while there is no other.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rigs {
    /// The steering wheel and its pedals.
    pub wheel: Rig,
    /// The flight stick and its throttle.
    pub stick: Rig,
}

/// Where the axes of wheels and sticks are now.
#[derive(Debug, Default)]
pub(super) struct Levers {
    /// The axes that have moved: the device, its make, the axis and where it is.
    at: Vec<(u8, u32, u32, f32)>,
    /// How far the throttle of the aeroplane is open that a lever has opened, from 0 to 1. The
    /// controls open and close it bit by bit, so this follows what was asked for.
    opened: f64,
}

impl Levers {
    /// Takes the new place of an axis.
    pub(super) fn moved(&mut self, (gamepad, make, axis): (u8, u32, u32), value: f32) {
        let value = if value.is_finite() { value } else { 0.0 };
        let known = self
            .at
            .iter_mut()
            .find(|(device, _, number, _)| *device == gamepad && *number == axis);
        match known {
            Some(known) => (known.1, known.3) = (make, value),
            None => self.at.push((gamepad, make, axis, value)),
        }
    }

    /// Forgets a device that was unplugged.
    pub(super) fn gone(&mut self, gamepad: u8) {
        self.at.retain(|(device, ..)| *device != gamepad);
    }

    /// Lets everything go: what moves next is known again.
    pub(super) fn let_go(&mut self) {
        self.at.clear();
    }

    /// Whether a device is a wheel or a stick that was learned: its sticks and triggers are
    /// then no gamepad's.
    pub(super) fn is_rigged(&self, gamepad: u8, rigs: &Rigs) -> bool {
        self.at
            .iter()
            .find(|(device, ..)| *device == gamepad)
            .is_some_and(|(_, make, ..)| rigs.wheel.has_make(*make) || rigs.stick.has_make(*make))
    }

    /// How far a part of a rig is from its rest, if it is there and has moved.
    fn share(&self, rig: &Rig, part: Part) -> Option<f32> {
        let lever = rig.lever(part)?;
        let (.., value) = self
            .at
            .iter()
            .find(|(_, make, axis, _)| *make == lever.make && *axis == lever.axis)?;
        let share = lever.share(*value);
        let rest = if part.is_centred() {
            CENTRE_REST
        } else {
            PEDAL_REST
        };
        Some(if share.abs() <= rest { 0.0 } else { share })
    }

    /// Adds what the rig for this way of going asks for in a frame of so many `seconds`.
    pub(super) fn steer(
        &mut self,
        rigs: &Rigs,
        (way, seconds): (Way, f64),
        keys: &mut Vec<Key>,
        steering: &mut Steering,
    ) {
        if way != Way::Plane {
            self.opened = 0.0;
        }
        let (first, other) = match way {
            Way::Wheels => (&rigs.wheel, &rigs.stick),
            Way::Plane | Way::Hover => (&rigs.stick, &rigs.wheel),
            Way::OnFoot | Way::Aboard => return,
        };
        let rig = if first.is_empty() { other } else { first };
        let share = |part: Part| self.share(rig, part);
        let pedal = |part: Part| share(part).map_or(0.0, |share| share.max(0.0));
        steering.right += share(Part::Right).unwrap_or(0.0);
        let nose_up = share(Part::NoseUp).unwrap_or(0.0);
        let mut opened = self.opened;
        if way == Way::Hover {
            // The nose goes down to go ahead.
            steering.forward -= nose_up;
            match share(Part::Faster) {
                Some(share) if share > RISES_FROM => keys.push(Key::Space),
                Some(share) if share < SINKS_FROM => keys.push(Key::C),
                _ => {}
            }
        } else if way == Way::Plane && rig.lever(Part::NoseUp).is_some() {
            if let Some(share) = share(Part::Faster).filter(|_| seconds > 0.0) {
                let step = THROTTLE_PER_S * seconds;
                let wants = f64::from(share.max(0.0));
                // At its ends it goes on asking, so that the two agree there again.
                let asks = if wants <= 0.0 {
                    -1.0
                } else if wants >= 1.0 {
                    1.0
                } else {
                    ((wants - self.opened) / step).clamp(-1.0, 1.0)
                };
                opened = (self.opened + asks * step).clamp(0.0, 1.0);
                steering.forward += asks as f32;
            }
        } else {
            steering.forward += pedal(Part::Faster) - pedal(Part::Slower);
        }
        if way == Way::Plane {
            if nose_up > PULLED_FROM {
                keys.push(Key::Space);
            } else if nose_up < -PULLED_FROM {
                keys.push(Key::C);
            }
        }
        self.opened = opened;
    }
}

/// What is learned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Learns {
    /// A steering wheel and its pedals.
    Wheel,
    /// A flight stick and its throttle.
    Stick,
}

impl Learns {
    /// Each thing the player is asked to do, with the part it shows.
    fn steps(self) -> &'static [(Part, &'static str)] {
        match self {
            Self::Wheel => &[
                (Part::Right, "Turn the wheel all the way right, and hold it"),
                (Part::Faster, "Press the pedal to go faster, and hold it"),
                (Part::Slower, "Press the brake, and hold it"),
            ],
            Self::Stick => &[
                (Part::Right, "Push the stick all the way right, and hold it"),
                (Part::NoseUp, "Pull the stick toward you, and hold it"),
                (
                    Part::Faster,
                    "Push the throttle all the way up, and hold it",
                ),
            ],
        }
    }
}

/// An axis while a rig is learned.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Seen {
    make: u32,
    axis: u32,
    /// Where it was first seen, and where it is now.
    first: f32,
    now: f32,
}

/// Learns a rig, one part after the other.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Learner {
    pub(crate) learns: Learns,
    step: usize,
    rig: Rig,
    seen: Vec<Seen>,
    /// The axis that has gone far enough, how far it was, and for how long it has been held
    /// there, in seconds.
    held: Option<(u32, u32, f32, f64)>,
}

impl Learner {
    pub(crate) fn new(learns: Learns) -> Self {
        Self {
            learns,
            step: 0,
            rig: Rig::default(),
            seen: Vec::new(),
            held: None,
        }
    }

    /// What the player is to do now.
    pub(crate) fn asks(&self) -> &'static str {
        self.learns.steps().get(self.step).map_or("", |step| step.1)
    }

    /// Leaves out the part that is asked for. Returns the rig when it was the last.
    pub(crate) fn skip(&mut self) -> Option<Rig> {
        self.step += 1;
        self.held = None;
        (self.step >= self.learns.steps().len()).then_some(self.rig)
    }

    /// How far an axis is from where it rests, on the way that is still free. An axis that has
    /// a part already can have another the other way, as pedals on one axis do.
    fn gone(&self, seen: &Seen) -> f32 {
        let gone = seen.now - rest_of(seen, false);
        let levers = self.rig.levers.iter().flatten();
        let taken = levers
            .filter(|lever| lever.make == seen.make && lever.axis == seen.axis)
            .any(|lever| lever.rest.abs() > RESTS_NEAR || gone * (lever.full - lever.rest) > 0.0);
        // A wheel and a stick swing to both sides by themselves.
        let swings = [Part::Right, Part::NoseUp].into_iter().any(|part| {
            let lever = self.rig.lever(part);
            lever.is_some_and(|lever| lever.make == seen.make && lever.axis == seen.axis)
        });
        if taken || swings { 0.0 } else { gone.abs() }
    }

    /// Takes a frame's input, `elapsed_s` seconds after the last. Returns the rig once every
    /// part is known.
    pub(crate) fn take(&mut self, input: &[InputEvent], elapsed_s: f64) -> Option<Rig> {
        for event in input {
            let InputEvent::DeviceAxis {
                make, axis, value, ..
            } = *event
            else {
                continue;
            };
            let value = value.clamp(-1.0, 1.0);
            let known = |seen: &&mut Seen| seen.make == make && seen.axis == axis;
            match self.seen.iter_mut().find(known) {
                Some(seen) => seen.now = value,
                None => self.seen.push(Seen {
                    make,
                    axis,
                    first: value,
                    now: value,
                }),
            }
        }
        let farthest = self
            .seen
            .iter()
            .max_by(|a, b| self.gone(a).total_cmp(&self.gone(b)))
            .copied()
            .filter(|seen| self.gone(seen) >= MEANT_FROM);
        let Some(seen) = farthest else {
            self.held = None;
            return None;
        };
        let is_still = self.held.is_some_and(|(make, axis, at, _)| {
            (make, axis) == (seen.make, seen.axis) && (at - seen.now).abs() < STILL_WITHIN
        });
        if !is_still {
            self.held = Some((seen.make, seen.axis, seen.now, 0.0));
            return None;
        }
        let held = self.held.as_mut()?;
        held.3 += elapsed_s.clamp(0.0, 0.25);
        if held.3 < HELD_S {
            return None;
        }
        let (part, _) = self.learns.steps().get(self.step)?;
        self.rig.put(
            *part,
            Lever {
                make: seen.make,
                axis: seen.axis,
                rest: rest_of(&seen, part.is_centred()),
                full: seen.now,
            },
        );
        self.skip()
    }
}

/// Where an axis rests: in the middle, or at the middle or the end it was first seen near.
fn rest_of(seen: &Seen, is_centred: bool) -> f32 {
    if is_centred {
        return 0.0;
    }
    [-1.0, 0.0, 1.0]
        .into_iter()
        .find(|rest: &f32| (seen.first - rest).abs() <= RESTS_NEAR)
        .unwrap_or(seen.first)
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHEEL: u32 = 0x046d_c24f;
    const FRAME_S: f64 = 0.1;

    fn moved(axis: u32, value: f32) -> InputEvent {
        InputEvent::DeviceAxis {
            gamepad: 0,
            make: WHEEL,
            axis,
            value,
        }
    }

    /// Moves an axis from one place to another and holds it there.
    fn hold(learner: &mut Learner, axis: u32, from: f32, to: f32) -> Option<Rig> {
        for step in 0..=5 {
            let value = from + (to - from) * step as f32 / 5.0;
            let done = learner.take(&[moved(axis, value)], FRAME_S);
            assert!(done.is_none());
        }
        (0..8).find_map(|_| learner.take(&[], FRAME_S))
    }

    fn wheel() -> Rig {
        let mut learner = Learner::new(Learns::Wheel);
        assert!(learner.asks().contains("wheel"));
        assert!(hold(&mut learner, 0, 0.0, 1.0).is_none());
        assert!(learner.asks().contains("faster"));
        // The wheel comes back and swings past its middle before the pedal goes down.
        assert!(hold(&mut learner, 0, 1.0, -0.8).is_none());
        assert!(learner.asks().contains("faster"));
        assert!(hold(&mut learner, 2, 0.97, -1.0).is_none());
        assert!(learner.asks().contains("brake"));
        assert!(hold(&mut learner, 2, -1.0, 1.0).is_none());
        hold(&mut learner, 5, 1.0, -0.9).expect("every part is known")
    }

    #[test]
    fn a_wheel_and_pedals_that_rest_at_an_end_are_learned() {
        let rig = wheel();
        let lever = |part| rig.lever(part).copied().unwrap();
        assert_eq!((lever(Part::Right).axis, lever(Part::Right).rest), (0, 0.0));
        let gas = lever(Part::Faster);
        assert_eq!((gas.axis, gas.rest, gas.full), (2, 1.0, -1.0));
        let brake = lever(Part::Slower);
        assert_eq!((brake.axis, brake.rest, brake.full), (5, 1.0, -0.9));
    }

    #[test]
    fn pedals_on_one_axis_are_told_apart() {
        let mut learner = Learner::new(Learns::Wheel);
        assert!(hold(&mut learner, 0, 0.0, 1.0).is_none());
        assert!(hold(&mut learner, 1, 0.0, 1.0).is_none());
        // Held on, it is not the brake.
        assert!((0..20).all(|_| learner.take(&[], FRAME_S).is_none()));
        let rig = hold(&mut learner, 1, 0.0, -1.0).unwrap();
        assert_eq!(rig.lever(Part::Slower).unwrap().full, -1.0);
    }

    #[test]
    fn a_rig_comes_back_from_its_text() {
        let rig = wheel();
        let mut text = String::new();
        rig.write("wheel", &mut text);
        let kept = text.trim().strip_prefix("wheel ").unwrap();
        assert_eq!(Rig::read(kept), rig);
        assert!(Rig::read("right x 0 0 1 faster 3").is_empty());
        let mut none = String::new();
        Rig::default().write("wheel", &mut none);
        assert!(none.is_empty());
    }

    #[test]
    fn a_wheel_steers_a_car_and_a_stick_flies() {
        let rigs = Rigs {
            wheel: wheel(),
            stick: Rig::default(),
        };
        let mut levers = Levers::default();
        let read = |levers: &mut Levers, rigs: &Rigs, way: Way| {
            let (mut keys, mut steering) = (Vec::new(), Steering::default());
            levers.steer(rigs, (way, FRAME_S), &mut keys, &mut steering);
            (keys, steering.right, steering.forward)
        };
        // Pedals nobody has touched do nothing, wherever they are.
        assert_eq!(read(&mut levers, &rigs, Way::Wheels), (vec![], 0.0, 0.0));
        levers.moved((0, WHEEL, 0), -0.5);
        levers.moved((0, WHEEL, 2), 0.0);
        levers.moved((0, WHEEL, 5), 1.0);
        assert!(levers.is_rigged(0, &rigs) && !levers.is_rigged(1, &rigs));
        assert_eq!(read(&mut levers, &rigs, Way::Wheels), (vec![], -0.5, 0.5));
        assert_eq!(read(&mut levers, &rigs, Way::OnFoot), (vec![], 0.0, 0.0));
        levers.gone(0);
        assert_eq!(read(&mut levers, &rigs, Way::Wheels), (vec![], 0.0, 0.0));

        let mut learner = Learner::new(Learns::Stick);
        assert!(hold(&mut learner, 0, 0.0, 1.0).is_none());
        assert!(hold(&mut learner, 1, 0.0, -1.0).is_none());
        let stick = hold(&mut learner, 6, -1.0, 1.0).unwrap();
        let rigs = Rigs { stick, ..rigs };
        levers.moved((0, WHEEL, 1), -0.8);
        levers.moved((0, WHEEL, 6), 0.0);
        // The throttle is opened until it is where the lever is, and then left alone.
        assert_eq!(
            read(&mut levers, &rigs, Way::Plane),
            (vec![Key::Space], 0.0, 1.0)
        );
        for _ in 0..20 {
            read(&mut levers, &rigs, Way::Plane);
        }
        assert!(read(&mut levers, &rigs, Way::Plane).2.abs() < 1e-3);
        assert!((levers.opened - 0.5).abs() < 1e-3);
        assert_eq!(read(&mut levers, &rigs, Way::Hover), (vec![], 0.0, -0.8));
        levers.moved((0, WHEEL, 6), 0.9);
        assert_eq!(read(&mut levers, &rigs, Way::Hover).0, vec![Key::Space]);
    }
}
