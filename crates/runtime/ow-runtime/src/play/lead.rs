//! Showing a player their own steps before the server has answered.
//!
//! Across a network a key press reaches the server, moves the player
//! there, and the news comes back: with 150 ms each way that is a third
//! of a second of standing still. So the client leads: it works out how
//! far the controls it has sent, and the server has not yet answered,
//! would carry someone on open ground, and draws its own player that far
//! ahead of where the server last put them. The server stays in charge:
//! when it disagrees (a wall, deep water, a knock) the lead is trusted
//! less, and the drawn place settles back onto the server's.
//!
//! The lead does stop at what the client is shown and can size: boxes,
//! people, and cars, buses and bikes on their wheels ([`Seen`]). Walls and
//! trees it cannot see, and there the server's answer brings it back.

mod craft;
mod drive;

pub(crate) use craft::{
    CraftLead, CraftNews, PADDLED_SHARE, THROTTLE_PER_S, Wheels, bike_controls, boat_controls,
    canopy_controls, dinghy_controls, flies, freefall_controls, freefall_pitch_rad,
    helicopter_controls, jetpack_controls, motor_boat_controls, pace_of, plane_controls, reins,
    run_dry, stand_on_jets, sub_controls, weight_of, wingsuit_controls,
};
pub(crate) use drive::{CarLead, car_controls};

use ow_character::{Blocked, Character, CharacterRules, Ground, Intent, Mode, Surroundings};
use ow_geo::LocalFrame;
use ow_math::{DVec3, Vec3};
use ow_nature::NatureRules;
use ow_ocean::SurfRules;
use ow_rules::{RuleError, RuleSet};
use ow_session::{PlayerActivity, PlayerInput};
use std::collections::VecDeque;

/// The longest run of unanswered controls that is led with, in seconds.
/// Past this the link is too poor to guess across.
const LEAD_KEPT_S: f64 = 1.0;
/// The time over which what the server did is weighed against what the
/// controls asked for, in seconds.
const TRUST_WINDOW_S: f64 = 0.5;
/// The distance asked for within the window below which there is too
/// little to judge by, in metres.
const TRUST_NEEDS_M: f64 = 0.3;
/// How quickly the drawn place closes on where it should be, per second.
const CATCH_UP_PER_S: f64 = 20.0;
/// The gap past which the drawn place jumps rather than slides, in metres.
const SNAP_M: f64 = 4.0;
/// How fast the drawn place may slide over the ground, in metres a second, and
/// how much of the player's own speed is added to that: after messages were
/// held up it can be a metre off, and is not to get there in one jolt.
const SLIDES_M_S: f64 = 3.0;
const SLIDES_OF_SPEED: f64 = 2.0;

/// Open, level ground with nothing on it: what the lead assumes.
/// How far above the top of a step something must reach to stop a
/// walker, in metres. A walker's body is round underneath, so a thing
/// only just taller than a step is stepped over.
const FOOT_CLEAR_M: f64 = 0.1;

/// Something solid the client is shown, as its own player's lead sees it.
/// Places are in metres east, up and south of the player's own drawn feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Seen {
    /// Something upright and round, such as a person.
    Disc {
        /// The middle, in metres east and south.
        centre_m: (f64, f64),
        /// The radius, in metres.
        radius_m: f64,
        /// The lowest and highest it reaches, in metres up.
        reach_m: (f64, f64),
    },
    /// A box standing on one of its faces.
    Box {
        /// The middle, in metres east and south.
        centre_m: (f64, f64),
        /// The unit direction of the box's own first side, east and south.
        axis: (f64, f64),
        /// Half the box's size along that side and across it, in metres.
        half_m: (f64, f64),
        /// The lowest and highest it reaches, in metres up.
        reach_m: (f64, f64),
    },
}

impl Seen {
    /// Whether this stands in the way of a body of `radius_m` moving by
    /// `motion` from `from`, both in metres east and south.
    fn blocks(&self, from: (f64, f64), motion: (f64, f64), radius_m: f64) -> Option<Blocked> {
        match *self {
            Self::Disc {
                centre_m,
                radius_m: its_m,
                ..
            } => Blocked::by_disc(from, motion, centre_m, radius_m + its_m),
            Self::Box {
                centre_m,
                axis,
                half_m,
                ..
            } => by_box(from, motion, centre_m, axis, half_m, radius_m),
        }
    }

    /// The lowest and highest this reaches, in metres up.
    fn reach_m(&self) -> (f64, f64) {
        match *self {
            Self::Disc { reach_m, .. } | Self::Box { reach_m, .. } => reach_m,
        }
    }
}

/// Where a box stops a round body moving over the ground, if it does.
/// The box is widened by the body's radius, which squares its corners
/// off: the lead may stop a few centimetres early at a corner.
fn by_box(
    from: (f64, f64),
    motion: (f64, f64),
    centre_m: (f64, f64),
    axis: (f64, f64),
    half_m: (f64, f64),
    radius_m: f64,
) -> Option<Blocked> {
    let length = motion.0.hypot(motion.1);
    if length.is_nan() || length <= f64::EPSILON {
        return None;
    }
    // Into the box's own frame: along its first side, and across it.
    let into = |v: (f64, f64)| (v.0 * axis.0 + v.1 * axis.1, v.1 * axis.0 - v.0 * axis.1);
    let out_of = |v: (f64, f64)| (v.0 * axis.0 - v.1 * axis.1, v.0 * axis.1 + v.1 * axis.0);
    let at = into((from.0 - centre_m.0, from.1 - centre_m.1));
    let go = into(motion);
    let half = (half_m.0 + radius_m, half_m.1 + radius_m);
    let blocked = |distance_m: f64, face: (f64, f64)| {
        let normal = out_of(face);
        Blocked {
            distance_m,
            normal: Vec3::new(normal.0 as f32, 0.0, normal.1 as f32),
        }
    };
    let inside = (half.0 - at.0.abs(), half.1 - at.1.abs());
    if inside.0 > 0.0 && inside.1 > 0.0 {
        // Already touching: stopped from going further in, free to back out.
        let face = if inside.0 < inside.1 {
            (at.0.signum(), 0.0)
        } else {
            (0.0, at.1.signum())
        };
        let inward = go.0 * face.0 + go.1 * face.1 < 0.0;
        return inward.then(|| blocked(0.0, face));
    }
    // The share of the move at which each pair of faces is entered and left.
    let span = |at: f64, go: f64, half: f64| {
        if go.abs() <= f64::EPSILON {
            return (at.abs() < half).then_some((f64::NEG_INFINITY, f64::INFINITY));
        }
        let (a, b) = ((-half - at) / go, (half - at) / go);
        Some((a.min(b), a.max(b)))
    };
    let (first, second) = (span(at.0, go.0, half.0)?, span(at.1, go.1, half.1)?);
    let (enter, face) = if first.0 > second.0 {
        (first.0, (-go.0.signum(), 0.0))
    } else {
        (second.0, (0.0, -go.1.signum()))
    };
    let leave = first.1.min(second.1);
    ((0.0..=1.0).contains(&enter) && enter <= leave).then(|| blocked(enter * length, face))
}

/// How far under a led swimmer the bottom is taken to be, in metres: out
/// of reach, since the server says when they can stand.
const SWUM_OVER_M: f64 = 100.0;

/// How a client's own player moves, as far as their body carries them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Going {
    /// On their feet.
    OnFoot,
    /// In the air, off the ground for a jump or over an edge.
    Aloft,
    /// Swimming at the surface.
    Afloat,
    /// Swimming under water.
    Under,
    /// Carried by a breaking wave on a board.
    Surfing,
}

impl Going {
    /// How someone doing `activity` moves, if their body carries them.
    pub(crate) fn of(activity: PlayerActivity) -> Option<Self> {
        match activity {
            PlayerActivity::OnFoot => Some(Self::OnFoot),
            PlayerActivity::Falling => Some(Self::Aloft),
            PlayerActivity::Swimming => Some(Self::Afloat),
            PlayerActivity::Diving => Some(Self::Under),
            PlayerActivity::Surfing => Some(Self::Surfing),
            _ => None,
        }
    }
}

/// Level ground, or water too deep to stand in, with only what the client
/// is shown standing on it.
struct ShownGround<'a> {
    seen: &'a [Seen],
    rules: &'a CharacterRules,
    going: Going,
}

impl Surroundings for ShownGround<'_> {
    fn ground(&self, _east_m: f64, _south_m: f64, _below_m: f64) -> Option<Ground> {
        Some(Ground {
            height_m: match self.going {
                Going::OnFoot => 0.0,
                _ => -SWUM_OVER_M,
            },
            normal: Vec3::Y,
        })
    }

    fn water_m(&self, _east_m: f64, _south_m: f64) -> Option<f64> {
        match self.going {
            Going::OnFoot | Going::Aloft => None,
            Going::Afloat | Going::Surfing => Some(self.rules.height_m),
            Going::Under => Some(SWUM_OVER_M),
        }
    }

    fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
        self.sweep_low(feet, motion, self.rules.height_m)
    }

    fn sweep_low(&self, feet: DVec3, motion: DVec3, height_m: f64) -> Option<Blocked> {
        // As on the server, the body from above a step up to its height.
        let low = feet.y + self.rules.step_height_m + FOOT_CLEAR_M;
        let high = feet.y + height_m;
        self.seen
            .iter()
            .filter(|seen| {
                let (bottom, top) = seen.reach_m();
                top > low && bottom < high
            })
            .filter_map(|seen| {
                seen.blocks((feet.x, feet.z), (motion.x, motion.z), self.rules.radius_m)
            })
            .min_by(|a, b| a.distance_m.total_cmp(&b.distance_m))
    }
}

/// Controls sent and not yet answered.
struct Unanswered {
    /// The controls' sequence number.
    sequence: u32,
    /// How far they would carry someone, in metres east, up and south.
    step_m: DVec3,
    /// How long they were held, in seconds.
    seconds: f64,
    /// What they asked for.
    intent: Intent,
}

/// Whether sequence `a` is at or before `b`, allowing for wrap-around.
fn at_or_before(a: u32, b: u32) -> bool {
    b.wrapping_sub(a) < u32::MAX / 2
}

/// The lead of a client's own player on foot, in the water or on a wave.
pub(crate) struct OwnLead {
    rules: CharacterRules,
    /// The share of their usual speed the server last had the player at,
    /// 0 to 1.
    pace: f64,
    surf: SurfRules,
    going: Going,
    /// How fast the server last had the player rising, in metres per
    /// second.
    climb_m_s: f64,
    /// How high the server last had them over the ground, in metres.
    above_m: f64,
    /// Whether the newest answered controls held the one that jumps.
    jump_held: bool,
    /// How far along the wave the newest answered controls trimmed, -1 to
    /// 1.
    trimmed: f64,
    /// How far a surfer is drawn from where the server's word has them, in
    /// metres east, up and south.
    aside: DVec3,
    /// Someone walking on open ground, or swimming in open water, under
    /// the same controls.
    shadow: Character,
    unanswered: VecDeque<Unanswered>,
    /// The newest sequence the server has answered, and where it had
    /// the player then.
    answered: Option<(u32, DVec3)>,
    /// How far the controls asked to go within the window, in metres.
    asked_m: f64,
    /// How far the server moved the player within the window, in metres.
    moved_m: f64,
    /// Where the player is drawn.
    shown: Option<DVec3>,
}

impl OwnLead {
    /// A lead with nothing sent yet.
    pub(crate) fn new() -> Self {
        let rules = CharacterRules::realistic();
        Self {
            shadow: Character::new(DVec3::ZERO, 0.0, &rules),
            rules,
            pace: 1.0,
            surf: SurfRules::default(),
            going: Going::OnFoot,
            climb_m_s: 0.0,
            above_m: 0.0,
            jump_held: false,
            trimmed: 0.0,
            aside: DVec3::ZERO,
            unanswered: VecDeque::new(),
            answered: None,
            asked_m: 0.0,
            moved_m: 0.0,
            shown: None,
        }
    }

    /// Leads by the rules a server says are in force, over the realistic
    /// ones where it names none. Rules that do not read are an error and
    /// leave the lead as it was.
    pub(crate) fn play_by(&mut self, rules: &RuleSet) -> Result<(), RuleError> {
        let mut in_force = CharacterRules::realistic();
        in_force.apply(rules)?;
        let mut nature = NatureRules::default();
        nature.apply(rules)?;
        let in_force = in_force.in_world(&nature);
        let mut surf = SurfRules::default();
        surf.apply(rules)?;
        self.surf = surf;
        self.shadow = Character::new(DVec3::ZERO, 0.0, &in_force);
        self.rules = in_force;
        Ok(())
    }

    /// Forgets everything: the player is neither on foot nor swimming, or not led.
    pub(crate) fn rest(&mut self) {
        self.unanswered.clear();
        self.answered = None;
        self.asked_m = 0.0;
        self.moved_m = 0.0;
        self.shown = None;
        self.climb_m_s = 0.0;
        self.above_m = 0.0;
        self.trimmed = 0.0;
        self.aside = DVec3::ZERO;
        self.shadow.velocity = DVec3::ZERO;
    }

    /// Takes in how much of their usual speed the player has lost, 0 to 1,
    /// to sore legs or a raised guard.
    pub(crate) fn slowed_by(&mut self, share: f64) {
        self.pace = 1.0 - share.clamp(0.0, 1.0);
    }

    /// Takes in how the player is going now. Someone who catches a wave or
    /// comes off one is led afresh.
    pub(crate) fn goes(&mut self, going: Going) {
        if (self.going == Going::Surfing) != (going == Going::Surfing) {
            self.rest();
        }
        self.going = going;
    }

    /// Notes controls as they are sent. `seconds` is how long they
    /// stand for and `stamina` the share of stamina the server last
    /// said the player has, 0 to 1.
    pub(crate) fn sent(
        &mut self,
        input: &PlayerInput,
        seconds: f64,
        stamina: f64,
        going: Going,
        seen: &[Seen],
    ) {
        self.goes(going);
        let seconds = if seconds.is_finite() {
            seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let intent = Intent {
            forward: input.forward,
            right: input.right,
            heading_rad: input.heading_rad,
            sprint: input.sprint,
            jump: input.jump,
            dive: input.crouch,
        };
        let step_m = if going == Going::Surfing {
            self.trim(f64::from(input.right)) * seconds
        } else {
            self.shadow.position = DVec3::ZERO;
            self.shadow.velocity.y = 0.0;
            // Off the ground they keep the way they had, from the first step that
            // the server has not heard of.
            let going = match going {
                Going::OnFoot | Going::Aloft if self.jumped().1 => Going::Aloft,
                Going::OnFoot | Going::Aloft => Going::OnFoot,
                other => other,
            };
            self.shadow.mode = match going {
                Going::OnFoot => Mode::OnFoot,
                Going::Aloft => Mode::Falling,
                _ => Mode::Swimming,
            };
            self.shadow.stamina_s = stamina.clamp(0.0, 1.0) * self.rules.stamina_s;
            let around = ShownGround {
                seen,
                rules: &self.rules,
                going,
            };
            // Only the way over the ground or the water is taken from here:
            // rising and sinking, in the air as under water, is worked out from
            // where the server has them. On foot the same control crouches.
            let level = Intent {
                jump: false,
                dive: intent.dive && going == Going::OnFoot,
                ..intent
            };
            let rules = self.rules.at_pace(self.pace);
            self.shadow.step(seconds, &level, &rules, &around);
            DVec3::new(self.shadow.position.x, 0.0, self.shadow.position.z)
        };
        self.unanswered.push_back(Unanswered {
            sequence: input.sequence,
            step_m,
            seconds,
            intent,
        });
        let mut held: f64 = self.unanswered.iter().map(|one| one.seconds).sum();
        while held > LEAD_KEPT_S {
            match self.unanswered.pop_front() {
                Some(dropped) => held -= dropped.seconds,
                None => break,
            }
        }
    }

    /// How fast a surfer trimming by `steer`, -1 to 1, goes along the wave,
    /// in metres per second east, up and south.
    fn trim(&self, steer: f64) -> DVec3 {
        let (east, north) = self.surf.place_m(0.0, 1.0);
        DVec3::new(east, 0.0, -north) * (steer.clamp(-1.0, 1.0) * self.surf.trim_m_s.max(0.0))
    }

    /// How far someone on their feet or in the air will have risen, in metres,
    /// once the server has answered everything sent: up in a jump it has not
    /// heard of, and down to the ground they left. Says too whether they are off
    /// the ground then.
    fn jumped(&self) -> (f64, bool) {
        let aloft = self.going == Going::Aloft;
        let floor_m = if aloft { -self.above_m.max(0.0) } else { 0.0 };
        let (mut up_m, mut up_m_s) = (0.0, if aloft { self.climb_m_s } else { 0.0 });
        let mut held = self.jump_held;
        for one in &self.unanswered {
            let jumps = one.intent.jump && !held;
            held = one.intent.jump;
            if up_m <= floor_m && up_m_s <= 0.0 {
                if !jumps {
                    continue;
                }
                up_m_s = self.rules.jump_speed_m_s();
            }
            up_m_s -= self.rules.gravity_m_s2 * one.seconds;
            up_m += up_m_s * one.seconds;
            if up_m <= floor_m {
                (up_m, up_m_s) = (floor_m, 0.0);
            }
        }
        (up_m, up_m > floor_m || up_m_s > 0.0)
    }

    /// How far someone will have risen, in metres, once the server has
    /// answered everything sent.
    fn risen_m(&self) -> f64 {
        if matches!(self.going, Going::OnFoot | Going::Aloft) {
            return self.jumped().0;
        }
        let under = self.going == Going::Under;
        let afloat = self.going == Going::Afloat;
        let around = ShownGround {
            seen: &[],
            rules: &self.rules,
            going: self.going,
        };
        let mut diver = Character::new(DVec3::ZERO, 0.0, &self.rules);
        diver.mode = Mode::Swimming;
        diver.velocity.y = self.climb_m_s;
        for one in &self.unanswered {
            // At the surface a swimmer bobs with the water, which only the
            // server knows; there only going under is led.
            if under || (afloat && one.intent.dive) {
                let straight = Intent {
                    forward: 0.0,
                    right: 0.0,
                    ..one.intent
                };
                diver.step(one.seconds, &straight, &self.rules, &around);
            }
        }
        diver.position.y
    }

    /// How far from where the server's word alone would have a surfer to
    /// draw them, in Earth-centred metres, given where that is and the
    /// seconds since the last frame. The wave's own way is left to the
    /// server, so that the surfer stays on the wave everyone is shown.
    pub(crate) fn aside_m(&mut self, drawn_m: DVec3, seconds: f64) -> DVec3 {
        let due = self
            .unanswered
            .iter()
            .fold(DVec3::ZERO, |sum, one| sum + one.step_m);
        let share = 1.0 - (-seconds.max(0.0) * CATCH_UP_PER_S).exp();
        self.aside = self.aside + (due - self.aside) * share;
        LocalFrame::at_ecef(drawn_m).to_world(self.aside) - drawn_m
    }

    /// How far to turn a surfer from the way the server has them, in
    /// radians to the right, for controls it has not answered.
    pub(crate) fn turn_rad(&self) -> f64 {
        let Some(newest) = self
            .unanswered
            .back()
            .filter(|_| self.going == Going::Surfing)
        else {
            return 0.0;
        };
        let turned = |steer: f64| {
            (steer.clamp(-1.0, 1.0) * self.surf.trim_m_s.max(0.0))
                .atan2(self.surf.speed_m_s.max(0.1))
        };
        turned(f64::from(newest.intent.right)) - turned(self.trimmed)
    }

    /// Takes in how high over the ground the server last had the player, in
    /// metres.
    pub(crate) fn is_over_ground(&mut self, above_m: f64) {
        self.above_m = above_m;
    }

    /// Takes in what the server last said: the newest controls it had
    /// acted on, where it had the player, in Earth-centred metres, and how
    /// fast it had them rising, in metres per second.
    pub(crate) fn heard(&mut self, sequence: u32, place_m: DVec3, climb_m_s: f64) {
        self.climb_m_s = climb_m_s;
        let answers = |one: &&Unanswered| at_or_before(one.sequence, sequence);
        if let Some(newest) = self.unanswered.iter().rfind(answers) {
            self.jump_held = newest.intent.jump;
        }
        let Some((before, from_m)) = self.answered else {
            self.answered = Some((sequence, place_m));
            self.unanswered
                .retain(|one| !at_or_before(one.sequence, sequence));
            return;
        };
        if before == sequence {
            // Nothing new was acted on, but the player may have been moved.
            self.answered = Some((sequence, place_m));
            return;
        }
        if at_or_before(sequence, before) {
            return;
        }
        let mut asked = DVec3::ZERO;
        let mut seconds = 0.0;
        while let Some(first) = self.unanswered.front() {
            if !at_or_before(first.sequence, sequence) {
                break;
            }
            asked += first.step_m;
            seconds += first.seconds;
            self.trimmed = f64::from(first.intent.right);
            self.unanswered.pop_front();
        }
        if self.going == Going::Surfing {
            // The wave carries the surfer whatever they press.
            self.answered = Some((sequence, place_m));
            return;
        }
        let frame = LocalFrame::at_ecef(place_m);
        let moved = frame.direction_to_local(place_m - from_m);
        let fade = (-seconds / TRUST_WINDOW_S).exp();
        self.asked_m = self.asked_m * fade + asked.length();
        self.moved_m = self.moved_m * fade + moved.x.hypot(moved.z);
        self.answered = Some((sequence, place_m));
    }

    /// How far the unanswered controls are believed, 0 to 1: the share
    /// of what was lately asked for that the server went along with.
    pub(crate) fn trust(&self) -> f64 {
        if self.asked_m < TRUST_NEEDS_M {
            1.0
        } else {
            (self.moved_m / self.asked_m).clamp(0.0, 1.0)
        }
    }

    /// Where to draw the player now, in Earth-centred metres, given the
    /// seconds since the last frame. `None` until the server has been
    /// heard.
    pub(crate) fn place(&mut self, seconds: f64) -> Option<DVec3> {
        let (_, server_m) = self.answered?;
        let ahead = self
            .unanswered
            .iter()
            .fold(DVec3::ZERO, |sum, one| sum + one.step_m)
            * self.trust()
            + DVec3::new(0.0, self.risen_m(), 0.0);
        let target = LocalFrame::at_ecef(server_m).to_world(ahead);
        let shown = match self.shown {
            Some(shown) if (target - shown).length() <= SNAP_M => {
                let share = 1.0 - (-seconds.max(0.0) * CATCH_UP_PER_S).exp();
                let frame = LocalFrame::at_ecef(shown);
                let mut slides = frame.direction_to_local(target - shown) * share;
                let speed_m_s = self.moved_m.max(self.asked_m) / TRUST_WINDOW_S;
                let most_m = (SLIDES_M_S + speed_m_s * SLIDES_OF_SPEED) * seconds.max(0.0);
                let over = slides.x.hypot(slides.z);
                if over > most_m {
                    slides.x *= most_m / over;
                    slides.z *= most_m / over;
                }
                shown + frame.direction_to_world(slides)
            }
            _ => target,
        };
        self.shown = Some(shown);
        Some(shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    const DT: f64 = 1.0 / 60.0;

    fn forward(sequence: u32) -> PlayerInput {
        PlayerInput {
            sequence,
            forward: 1.0,
            ..PlayerInput::default()
        }
    }

    fn start() -> (LocalFrame, DVec3) {
        let frame = LocalFrame::at(Geodetic::new(0.6, -2.07, 30.0));
        (frame, frame.origin)
    }

    /// A crate 0.6 m on a side, `ahead_m` north of the player's feet.
    fn crate_ahead(ahead_m: f64) -> Seen {
        Seen::Box {
            centre_m: (0.0, -ahead_m),
            axis: (1.0, 0.0),
            half_m: (0.3, 0.3),
            reach_m: (0.0, 0.6),
        }
    }

    #[test]
    fn a_box_stops_a_body_at_its_face_and_lets_it_back_out() {
        let stopped = by_box(
            (0.0, 0.0),
            (0.0, -2.0),
            (0.0, -1.5),
            (1.0, 0.0),
            (0.3, 0.3),
            0.3,
        )
        .unwrap();
        assert!((stopped.distance_m - 0.9).abs() < 1e-9, "{stopped:?}");
        assert!(stopped.normal.z > 0.99, "{stopped:?}");
        // Past it on one side, and walking away from it.
        assert!(
            by_box(
                (1.0, 0.0),
                (0.0, -2.0),
                (0.0, -1.5),
                (1.0, 0.0),
                (0.3, 0.3),
                0.3
            )
            .is_none()
        );
        assert!(
            by_box(
                (0.0, 0.0),
                (0.0, 2.0),
                (0.0, -1.5),
                (1.0, 0.0),
                (0.3, 0.3),
                0.3
            )
            .is_none()
        );
        // Touching: no further in, but free to leave.
        let touching = (0.0, -1.0);
        assert!(
            by_box(
                touching,
                (0.0, -0.1),
                (0.0, -1.5),
                (1.0, 0.0),
                (0.3, 0.3),
                0.3
            )
            .is_some_and(|blocked| blocked.distance_m == 0.0)
        );
        assert!(
            by_box(
                touching,
                (0.0, 0.1),
                (0.0, -1.5),
                (1.0, 0.0),
                (0.3, 0.3),
                0.3
            )
            .is_none()
        );
        // A box turned an eighth of a turn is met at its corner, further on.
        let turned = (0.5_f64.sqrt(), 0.5_f64.sqrt());
        let corner = by_box(
            (0.0, 0.0),
            (0.0, -2.0),
            (0.0, -1.5),
            turned,
            (0.3, 0.3),
            0.3,
        )
        .unwrap();
        assert!(
            corner.distance_m < 0.9 && corner.distance_m > 0.6,
            "{corner:?}"
        );
    }

    #[test]
    fn the_lead_stops_at_a_crate_it_is_shown_and_steps_over_a_kerb() {
        let walked = |seen: &[Seen]| {
            let mut lead = OwnLead::new();
            (1..=120).fold(0.0, |gone_m: f64, sequence| {
                // What is shown is told from where the lead has got to.
                let now: Vec<Seen> = seen
                    .iter()
                    .map(|one| match *one {
                        Seen::Box {
                            centre_m,
                            axis,
                            half_m,
                            reach_m,
                        } => Seen::Box {
                            centre_m: (centre_m.0, centre_m.1 + gone_m),
                            axis,
                            half_m,
                            reach_m,
                        },
                        other => other,
                    })
                    .collect();
                lead.sent(&forward(sequence), DT, 1.0, Going::OnFoot, &now);
                gone_m + lead.unanswered.back().map_or(0.0, |last| -last.step_m.z)
            })
        };
        let open_m = walked(&[]);
        assert!(open_m > 2.0, "{open_m}");
        // The crate's near face is 1.2 m off and the walker is 0.3 m wide.
        let stopped_m = walked(&[crate_ahead(1.5)]);
        assert!((stopped_m - 0.9).abs() < 0.05, "{stopped_m}");
        let kerb = Seen::Box {
            centre_m: (0.0, -1.5),
            axis: (1.0, 0.0),
            half_m: (0.3, 0.3),
            reach_m: (0.0, 0.2),
        };
        assert!((walked(&[kerb]) - open_m).abs() < 1e-9);
    }

    #[test]
    fn unanswered_steps_are_drawn_at_once() {
        let (frame, origin) = start();
        let mut lead = OwnLead::new();
        lead.heard(0, origin, 0.0);
        for sequence in 1..=18 {
            lead.sent(&forward(sequence), DT, 1.0, Going::OnFoot, &[]);
        }
        // A third of a second of walking north, none of it answered.
        let mut shown = origin;
        for _ in 0..30 {
            shown = lead.place(DT).unwrap();
        }
        let local = frame.to_local(shown);
        assert!(local.z < -0.3, "{local:?}");
        assert!(local.x.abs() < 1e-6 && local.y.abs() < 1e-3, "{local:?}");
    }

    #[test]
    fn a_swimmer_is_led_at_a_swimmers_pace() {
        let start = Geodetic::from_degrees(34.0, -118.5, 0.0).to_ecef();
        let ahead_m = |going: Going| {
            let mut lead = OwnLead::new();
            lead.heard(0, start, 0.0);
            for sequence in 1..=48 {
                lead.sent(&forward(sequence), DT, 1.0, going, &[]);
            }
            (lead.place(10.0).unwrap() - start).length()
        };
        let (swum, walked) = (ahead_m(Going::Afloat), ahead_m(Going::OnFoot));
        assert!(swum > 0.2 && swum < walked * 0.8, "{swum} {walked}");
    }

    #[test]
    fn a_server_with_quicker_rules_is_led_by_them() {
        let arcade = CharacterRules::arcade();
        let gone_m = |rules: Option<&RuleSet>| {
            let mut lead = OwnLead::new();
            if let Some(rules) = rules {
                lead.play_by(rules).unwrap();
            }
            for sequence in 1..=60 {
                lead.sent(&forward(sequence), DT, 1.0, Going::OnFoot, &[]);
            }
            let last = lead.unanswered.back().map_or(DVec3::ZERO, |one| one.step_m);
            last.length() / DT
        };
        let plain = gone_m(None);
        let quick = gone_m(Some(&arcade.rule_set()));
        assert!((quick - arcade.run_speed_m_s).abs() < 0.1, "{quick}");
        assert!(quick > plain * 1.1, "{quick} and {plain}");
    }

    #[test]
    fn rules_that_do_not_read_leave_the_lead_as_it_was() {
        let mut lead = OwnLead::new();
        let misspelt = RuleSet::parse("character.run_sped_m_s 9").unwrap();
        assert!(lead.play_by(&misspelt).is_err());
        assert_eq!(lead.rules, CharacterRules::realistic());
    }

    #[test]
    fn answered_steps_are_not_counted_twice() {
        let (frame, origin) = start();
        let mut lead = OwnLead::new();
        lead.heard(0, origin, 0.0);
        let mut walked = DVec3::ZERO;
        for sequence in 1..=120 {
            lead.sent(&forward(sequence), DT, 1.0, Going::OnFoot, &[]);
            walked += lead.unanswered.back().map_or(DVec3::ZERO, |one| one.step_m);
        }
        // The server agrees with every step.
        lead.heard(120, frame.to_world(walked), 0.0);
        assert!(lead.unanswered.is_empty());
        let shown = lead.place(DT).unwrap();
        assert!((shown - frame.to_world(walked)).length() < 1e-6);
        assert!(lead.trust() > 0.9, "{}", lead.trust());
    }

    #[test]
    fn a_wall_the_client_cannot_see_ends_the_lead() {
        let (_, origin) = start();
        let mut lead = OwnLead::new();
        lead.heard(0, origin, 0.0);
        // Two seconds of pushing forward while the server holds the
        // player still, answering 18 frames late.
        for sequence in 1..=120u32 {
            lead.sent(&forward(sequence), DT, 1.0, Going::OnFoot, &[]);
            if sequence > 18 {
                lead.heard(sequence - 18, origin, 0.0);
            }
            lead.place(DT);
        }
        assert!(lead.trust() < 0.05, "{}", lead.trust());
        let shown = lead.place(DT).unwrap();
        assert!((shown - origin).length() < 0.1);
    }

    #[test]
    fn a_dead_link_is_not_led_across_for_long() {
        let (_, origin) = start();
        let mut lead = OwnLead::new();
        assert!(lead.place(DT).is_none());
        lead.heard(0, origin, 0.0);
        for sequence in 1..=600 {
            lead.sent(&forward(sequence), DT, 1.0, Going::OnFoot, &[]);
        }
        let held: f64 = lead.unanswered.iter().map(|one| one.seconds).sum();
        assert!(held <= LEAD_KEPT_S + 1e-9, "{held}");
        lead.rest();
        assert!(lead.unanswered.is_empty() && lead.shown.is_none());
    }

    #[test]
    fn sequences_compare_across_the_wrap() {
        assert!(at_or_before(5, 5) && at_or_before(5, 9) && !at_or_before(9, 5));
        assert!(at_or_before(u32::MAX, 2) && !at_or_before(2, u32::MAX));
    }

    #[test]
    fn a_jump_is_drawn_before_the_server_answers_and_goes_on_smoothly_after() {
        let start = Geodetic::from_degrees(34.0, -118.5, 0.0).to_ecef();
        let frame = LocalFrame::at_ecef(start);
        let rules = CharacterRules::realistic();
        let mut lead = OwnLead::new();
        lead.heard(0, start, 0.0);
        let input = |sequence: u32| PlayerInput {
            jump: true,
            ..forward(sequence)
        };
        // What the server has, 12 steps behind the controls.
        let mut server = Character::new(DVec3::ZERO, 0.0, &rules);
        let open = ShownGround {
            seen: &[],
            rules: &rules,
            going: Going::OnFoot,
        };
        let (mut most_m, mut last, mut jolt_m) = (0.0_f64, DVec3::ZERO, 0.0_f64);
        let late = 12;
        for sequence in 1..=70 {
            let aloft = server.mode == Mode::Falling;
            let going = if aloft { Going::Aloft } else { Going::OnFoot };
            lead.sent(&input(sequence), DT, 1.0, going, &[]);
            if sequence > late {
                let intent = Intent {
                    forward: 1.0,
                    jump: true,
                    ..Intent::default()
                };
                server.step(DT, &intent, &rules, &open);
                lead.goes(if server.mode == Mode::Falling {
                    Going::Aloft
                } else {
                    Going::OnFoot
                });
                lead.is_over_ground(server.position.y);
                let at = frame.to_world(server.position);
                lead.heard(sequence - late, at, server.velocity.y);
            }
            let shown = frame.to_local(lead.place(DT).unwrap());
            if sequence == late {
                assert!(shown.y > 0.2, "{shown:?}");
            }
            most_m = most_m.max(shown.y);
            jolt_m = jolt_m.max((shown - last).length());
            last = shown;
        }
        assert!((most_m - rules.jump_height_m).abs() < 0.08, "{most_m}");
        assert!(last.y.abs() < 0.01, "{last:?}");
        // No frame moves them farther than running and rising do.
        assert!(jolt_m < 0.1, "{jolt_m}");
    }

    #[test]
    fn a_crouch_is_led_at_its_own_pace() {
        let rules = CharacterRules::realistic();
        let mut lead = OwnLead::new();
        for sequence in 1..=90 {
            let input = PlayerInput {
                crouch: true,
                ..forward(sequence)
            };
            lead.sent(&input, DT, 1.0, Going::OnFoot, &[]);
        }
        let last = lead.unanswered.back().map_or(DVec3::ZERO, |one| one.step_m);
        assert!((last.length() / DT - rules.crouch_speed_m_s).abs() < 0.01);
    }

    #[test]
    fn a_diver_goes_down_before_the_server_answers() {
        let start = Geodetic::from_degrees(34.0, -118.5, 0.0).to_ecef();
        let frame = LocalFrame::at_ecef(start);
        let risen_m = |going: Going, dive: bool| {
            let mut lead = OwnLead::new();
            lead.goes(going);
            lead.heard(0, start, 0.0);
            for sequence in 1..=30 {
                let input = PlayerInput {
                    sequence,
                    crouch: dive,
                    ..PlayerInput::default()
                };
                lead.sent(&input, DT, 1.0, going, &[]);
            }
            frame.to_local(lead.place(10.0).unwrap()).y
        };
        assert!(risen_m(Going::Under, true) < -0.1);
        assert!(risen_m(Going::Afloat, true) < -0.1);
        // Left alone, a body under water floats up, and one at the
        // surface is left to the server.
        assert!(risen_m(Going::Under, false) > 0.0);
        assert_eq!(risen_m(Going::Afloat, false), 0.0);
        assert_eq!(risen_m(Going::OnFoot, true), 0.0);
    }

    #[test]
    fn a_surfer_trims_and_turns_before_the_server_answers() {
        let start = Geodetic::from_degrees(34.0, -118.5, 0.0).to_ecef();
        let rules = SurfRules::default();
        let mut lead = OwnLead::new();
        lead.goes(Going::Surfing);
        lead.heard(0, start, 0.0);
        for sequence in 1..=30 {
            let input = PlayerInput {
                sequence,
                right: 1.0,
                ..PlayerInput::default()
            };
            lead.sent(&input, DT, 1.0, Going::Surfing, &[]);
        }
        let aside = LocalFrame::at_ecef(start).direction_to_local(lead.aside_m(start, 10.0));
        assert!(
            (aside.length() - 0.5 * rules.trim_m_s).abs() < 0.01,
            "{aside:?}"
        );
        // To the right of the way the wave runs.
        let (east, north) = rules.toward();
        assert!(aside.x * north + aside.z * east > 0.0, "{aside:?}");
        assert!(lead.turn_rad() > 0.0);
        // Once the server has answered it all, nothing is left over.
        lead.heard(30, start, 0.0);
        assert!(lead.aside_m(start, 10.0).length() < 1e-6);
        assert_eq!(lead.turn_rad(), 0.0);
    }
}
