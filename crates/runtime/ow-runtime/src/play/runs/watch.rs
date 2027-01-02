//! Watching a run again.

use super::{Race, Run, RunMoment, as_now};
use crate::Steering;
use crate::play::PlayControls;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::Vec3;
use ow_port_platform::{InputEvent, Key};
use ow_session::{NetId, PlayerStatus};
use std::sync::Arc;

/// How far back and on a key goes, in seconds.
const SKIPS_S: f64 = 5.0;
/// The longest one frame moves it on, in seconds.
const LONGEST_FRAME_S: f64 = 0.25;

/// What the player asked for while they watched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Asked {
    /// Nothing, or something the watching saw to itself.
    Nothing,
    /// To go back to the game.
    Leave,
}

/// A run being watched.
#[derive(Debug, Clone)]
pub(crate) struct Watch {
    run: Arc<Run>,
    which: Race,
    /// Who the player is now.
    player: Option<NetId>,
    /// How far into the run it is, in seconds.
    at_s: f64,
    paused: bool,
    /// What turns the camera meanwhile. The player's own controls rest.
    pub(crate) controls: PlayControls,
}

impl Watch {
    /// Watches a run from its start, looking the way it sets out. `None` when it has nothing
    /// to show.
    pub(super) fn new(run: Arc<Run>, which: Race, player: Option<NetId>) -> Option<Self> {
        let start = run.at(0.0)?.followed()?.transform;
        let ahead = start.rotation.rotate(-Vec3::Z).as_dvec3();
        let frame = LocalFrame::at(Geodetic::from_ecef(start.translation));
        let ahead = frame.direction_to_local(ahead);
        Some(Self {
            run,
            which,
            player,
            at_s: 0.0,
            paused: false,
            controls: PlayControls::new(ahead.x.atan2(-ahead.z)),
        })
    }

    /// Takes a frame's input and goes on by its length.
    pub(crate) fn frame(
        &mut self,
        input: &[InputEvent],
        steering: Steering,
        elapsed_s: f64,
    ) -> Asked {
        let end_s = self.run.seconds;
        let mut looks = Vec::new();
        for event in input {
            let InputEvent::Key { key, pressed } = event else {
                looks.push(*event);
                continue;
            };
            match key {
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown | Key::V => {
                    looks.push(*event);
                }
                _ if !pressed => {}
                Key::Escape | Key::C | Key::U | Key::Digit0 => return Asked::Leave,
                Key::Space | Key::E => {
                    if self.at_s >= end_s {
                        self.at_s = 0.0;
                        self.paused = false;
                    } else {
                        self.paused = !self.paused;
                    }
                }
                Key::Q | Key::Comma => self.at_s = (self.at_s - SKIPS_S).max(0.0),
                Key::G | Key::Period => self.at_s = (self.at_s + SKIPS_S).min(end_s),
                _ => {}
            }
        }
        self.controls.steer(Steering {
            turn_rad: steering.turn_rad,
            tilt_rad: steering.tilt_rad,
            ..Steering::default()
        });
        self.controls.handle(&looks, elapsed_s);
        if !self.paused && elapsed_s.is_finite() {
            self.at_s = (self.at_s + elapsed_s.clamp(0.0, LONGEST_FRAME_S)).min(end_s);
        }
        Asked::Nothing
    }

    /// What there is to see now.
    pub(crate) fn moment(&self) -> Option<RunMoment> {
        let moment = self.run.at(self.at_s)?;
        Some(as_now(moment, self.run.player(), self.player))
    }

    /// Whether it stands still: it was stopped, or is over.
    pub(crate) fn is_still(&self) -> bool {
        self.paused || self.at_s >= self.run.seconds
    }

    /// What the interface shows of the player, as it was in the run. `hint` says which
    /// keys do what.
    pub(crate) fn told(
        &self,
        status: &PlayerStatus,
        moment: &RunMoment,
        hint: String,
    ) -> PlayerStatus {
        let done = self
            .run
            .splits_s
            .partition_point(|split| f64::from(*split) <= self.at_s);
        let steps = status.scenario_step.1;
        let step = u16::try_from(done + 1).unwrap_or(u16::MAX).min(steps);
        PlayerStatus {
            activity: moment.activity,
            speed_m_s: if self.is_still() {
                0.0
            } else {
                moment.speed_m_s as f32
            },
            prompt: hint,
            panel: Vec::new(),
            scenario_text: format!(
                "Watching {}: {} of {}",
                self.which.words(),
                minutes(self.at_s),
                minutes(self.run.seconds)
            ),
            scenario_progress: (self.at_s / self.run.seconds.max(f64::EPSILON)) as f32,
            scenario_step: (step, steps),
            throws: None,
            planned: None,
            looks_through: false,
            shaking_m_s: 0.0,
            line: None,
            climb_m_s: 0.0,
            gear: 1,
            fuel: -1.0,
            vehicle_damage: 0.0,
            ..status.clone()
        }
    }
}

/// A time as minutes and seconds, such as "1:05".
fn minutes(seconds: f64) -> String {
    let whole = seconds.max(0.0).floor() as u64;
    format!("{}:{:02}", whole / 60, whole % 60)
}
