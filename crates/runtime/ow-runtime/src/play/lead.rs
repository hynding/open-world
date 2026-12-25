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
//! The lead does stop at what the client is shown and can size: boxes
//! and people ([`Seen`]). Walls, trees and vehicles drawn from models it
//! cannot see, and there the server's answer brings it back.

mod craft;
mod drive;

pub(crate) use craft::{
    CraftLead, CraftNews, bike_controls, boat_controls, canopy_controls, freefall_controls,
    freefall_pitch_rad, jetpack_controls, plane_controls, stand_on_jets, sub_controls,
    wingsuit_controls,
};
pub(crate) use drive::{CarLead, car_controls};

use ow_character::{Blocked, Character, CharacterRules, Ground, Intent, Mode, Surroundings};
use ow_geo::LocalFrame;
use ow_math::{DVec3, Vec3};
use ow_rules::{RuleError, RuleSet};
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

/// Level ground, or water too deep to stand in, with only what the client
/// is shown standing on it.
struct ShownGround<'a> {
    seen: &'a [Seen],
    rules: &'a CharacterRules,
    afloat: bool,
}

impl Surroundings for ShownGround<'_> {
    fn ground(&self, _east_m: f64, _south_m: f64, _below_m: f64) -> Option<Ground> {
        Some(Ground {
            height_m: if self.afloat { -SWUM_OVER_M } else { 0.0 },
            normal: Vec3::Y,
        })
    }

    fn water_m(&self, _east_m: f64, _south_m: f64) -> Option<f64> {
        self.afloat.then_some(self.rules.height_m)
    }

    fn sweep(&self, feet: DVec3, motion: DVec3) -> Option<Blocked> {
        // As on the server, the body from above a step up to its height.
        let low = feet.y + self.rules.step_height_m + FOOT_CLEAR_M;
        let high = feet.y + self.rules.height_m;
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
}

/// Whether sequence `a` is at or before `b`, allowing for wrap-around.
fn at_or_before(a: u32, b: u32) -> bool {
    b.wrapping_sub(a) < u32::MAX / 2
}

/// The lead of a client's own player on foot or swimming.
pub(crate) struct OwnLead {
    rules: CharacterRules,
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
        self.shadow.velocity = DVec3::ZERO;
    }

    /// Notes controls as they are sent. `seconds` is how long they
    /// stand for and `stamina` the share of stamina the server last
    /// said the player has, 0 to 1. `afloat` is whether the server last
    /// had the player swimming. How deep a swimmer goes is left to the
    /// server; only the way over the water is led.
    pub(crate) fn sent(
        &mut self,
        input: &PlayerInput,
        seconds: f64,
        stamina: f64,
        afloat: bool,
        seen: &[Seen],
    ) {
        let seconds = if seconds.is_finite() {
            seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        self.shadow.position = DVec3::ZERO;
        self.shadow.velocity.y = 0.0;
        self.shadow.mode = if afloat { Mode::Swimming } else { Mode::OnFoot };
        self.shadow.stamina_s = stamina.clamp(0.0, 1.0) * self.rules.stamina_s;
        let intent = Intent {
            forward: input.forward,
            right: input.right,
            heading_rad: input.heading_rad,
            sprint: input.sprint,
            jump: false,
            dive: false,
        };
        let around = ShownGround {
            seen,
            rules: &self.rules,
            afloat,
        };
        self.shadow.step(seconds, &intent, &self.rules, &around);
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
                lead.sent(&forward(sequence), DT, 1.0, false, &now);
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
        lead.heard(0, origin);
        for sequence in 1..=18 {
            lead.sent(&forward(sequence), DT, 1.0, false, &[]);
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
        let ahead_m = |afloat: bool| {
            let mut lead = OwnLead::new();
            lead.heard(0, start);
            for sequence in 1..=48 {
                lead.sent(&forward(sequence), DT, 1.0, afloat, &[]);
            }
            (lead.place(10.0).unwrap() - start).length()
        };
        let (swum, walked) = (ahead_m(true), ahead_m(false));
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
                lead.sent(&forward(sequence), DT, 1.0, false, &[]);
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
        lead.heard(0, origin);
        let mut walked = DVec3::ZERO;
        for sequence in 1..=120 {
            lead.sent(&forward(sequence), DT, 1.0, false, &[]);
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
            lead.sent(&forward(sequence), DT, 1.0, false, &[]);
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
            lead.sent(&forward(sequence), DT, 1.0, false, &[]);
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
