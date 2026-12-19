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

use ow_character::{Blocked, Character, CharacterRules, Ground, Intent, Mode, Surroundings};
use ow_geo::LocalFrame;
use ow_math::{DVec3, Vec3};
use ow_session::PlayerInput;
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

/// Open, level ground with nothing on it: what the lead assumes.
struct OpenGround;

impl Surroundings for OpenGround {
    fn ground(&self, _east_m: f64, _south_m: f64, _below_m: f64) -> Option<Ground> {
        Some(Ground {
            height_m: 0.0,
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

/// Controls sent and not yet answered.
struct Unanswered {
    /// The controls' sequence number.
    sequence: u32,
    /// How far they would carry someone, in metres east, up and south.
    step_m: DVec3,
    /// How long they were held, in seconds.
    seconds: f64,
}

/// Whether sequence `a` is at or before `b`, allowing for wrap-around.
fn at_or_before(a: u32, b: u32) -> bool {
    b.wrapping_sub(a) < u32::MAX / 2
}

/// The lead of a client's own player on foot.
pub(crate) struct OwnLead {
    rules: CharacterRules,
    /// Someone walking on open ground under the same controls.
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
            unanswered: VecDeque::new(),
            answered: None,
            asked_m: 0.0,
            moved_m: 0.0,
            shown: None,
        }
    }

    /// Forgets everything: the player is not on foot, or not led.
    pub(crate) fn rest(&mut self) {
        self.unanswered.clear();
        self.answered = None;
        self.asked_m = 0.0;
        self.moved_m = 0.0;
        self.shown = None;
        self.shadow.velocity = DVec3::ZERO;
    }

    /// Notes controls as they are sent. `seconds` is how long they
    /// stand for and `stamina` the share of stamina the server last
    /// said the player has, 0 to 1.
    pub(crate) fn sent(&mut self, input: &PlayerInput, seconds: f64, stamina: f64) {
        let seconds = if seconds.is_finite() {
            seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.shadow.position = DVec3::ZERO;
        self.shadow.mode = Mode::OnFoot;
        self.shadow.stamina_s = stamina.clamp(0.0, 1.0) * self.rules.stamina_s;
        let intent = Intent {
            forward: input.forward,
            right: input.right,
            heading_rad: input.heading_rad,
            sprint: input.sprint,
            jump: false,
            dive: false,
        };
        self.shadow.step(seconds, &intent, &self.rules, &OpenGround);
        let step_m = DVec3::new(self.shadow.position.x, 0.0, self.shadow.position.z);
        self.unanswered.push_back(Unanswered {
            sequence: input.sequence,
            step_m,
            seconds,
        });
        let mut held: f64 = self.unanswered.iter().map(|one| one.seconds).sum();
        while held > LEAD_KEPT_S {
            match self.unanswered.pop_front() {
                Some(dropped) => held -= dropped.seconds,
                None => break,
            }
        }
    }

    /// Takes in what the server last said: the newest controls it had
    /// acted on and where it had the player, in Earth-centred metres.
    pub(crate) fn heard(&mut self, sequence: u32, place_m: DVec3) {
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
            self.unanswered.pop_front();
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
            * self.trust();
        let target = LocalFrame::at_ecef(server_m).to_world(ahead);
        let shown = match self.shown {
            Some(shown) if (target - shown).length() <= SNAP_M => {
                let share = 1.0 - (-seconds.max(0.0) * CATCH_UP_PER_S).exp();
                shown + (target - shown) * share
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

    #[test]
    fn unanswered_steps_are_drawn_at_once() {
        let (frame, origin) = start();
        let mut lead = OwnLead::new();
        lead.heard(0, origin);
        for sequence in 1..=18 {
            lead.sent(&forward(sequence), DT, 1.0);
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
    fn answered_steps_are_not_counted_twice() {
        let (frame, origin) = start();
        let mut lead = OwnLead::new();
        lead.heard(0, origin);
        let mut walked = DVec3::ZERO;
        for sequence in 1..=120 {
            lead.sent(&forward(sequence), DT, 1.0);
            walked += lead.unanswered.back().map_or(DVec3::ZERO, |one| one.step_m);
        }
        // The server agrees with every step.
        lead.heard(120, frame.to_world(walked));
        assert!(lead.unanswered.is_empty());
        let shown = lead.place(DT).unwrap();
        assert!((shown - frame.to_world(walked)).length() < 1e-6);
        assert!(lead.trust() > 0.9, "{}", lead.trust());
    }

    #[test]
    fn a_wall_the_client_cannot_see_ends_the_lead() {
        let (_, origin) = start();
        let mut lead = OwnLead::new();
        lead.heard(0, origin);
        // Two seconds of pushing forward while the server holds the
        // player still, answering 18 frames late.
        for sequence in 1..=120u32 {
            lead.sent(&forward(sequence), DT, 1.0);
            if sequence > 18 {
                lead.heard(sequence - 18, origin);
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
        lead.heard(0, origin);
        for sequence in 1..=600 {
            lead.sent(&forward(sequence), DT, 1.0);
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
}
