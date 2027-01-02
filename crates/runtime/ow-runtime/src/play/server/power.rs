//! Power cuts.
//!
//! Asked for by a scenario's script or a tool, the mains
//! (`ow_assembly::Mains`) go off for a while. The traffic lights go dark
//! and every junction they ran becomes one where everyone stops and goes
//! in turn. The big wheels stop where they are, with only a standby
//! engine to bring down whoever asks to get off. The players are told.

use super::PlayServer;
use crate::ServerContext;
use ow_assembly::{Mains, PowerRules};
use ow_port_telemetry::Severity;

/// How long a player is told that the power has gone or come back, in
/// seconds.
const TOLD_FOR_S: f64 = 6.0;

/// A request for a power cut, put in the server's world as a resource by
/// a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blackout {
    /// How long the power is to be off, in seconds.
    pub seconds: f64,
}

/// What power cuts have done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PowerWatch {
    /// How many cuts there have been, of the whole map and of quarters.
    pub cuts: u32,
    /// Whether it is off now for somebody who plays.
    pub off: bool,
}

/// The mains of a session.
pub(super) struct Power {
    pub(super) rules: PowerRules,
    mains: Mains,
    /// The cut a script has asked for, in seconds, taken on the next tick.
    asked_s: Option<f64>,
    watch: PowerWatch,
}

impl Power {
    pub(super) fn new(rules: PowerRules) -> Self {
        Self {
            rules,
            mains: Mains::default(),
            asked_s: None,
            watch: PowerWatch::default(),
        }
    }

    /// One more cut, in one quarter.
    pub(super) fn count_cut(&mut self) {
        self.watch.cuts += 1;
    }

    /// Whether the power is on where nothing of a quarter's own has failed.
    pub(super) fn is_on(&self) -> bool {
        self.mains.is_on()
    }

    /// Asks for the power to be cut on the next tick. Returns false when
    /// it is off or about to be, or the rules allow no cuts.
    pub(super) fn ask(&mut self, seconds: f64) -> bool {
        let mut tried = self.mains;
        if self.asked_s.is_some() || !tried.cut(0.0, seconds, &self.rules) {
            return false;
        }
        self.asked_s = Some(seconds);
        true
    }
}

impl PlayServer {
    /// One tick of the mains.
    pub(super) fn step_power(&mut self, context: &mut ServerContext<'_>) {
        let now_s = context.clock.simulated_seconds();
        let asked = context
            .world
            .remove_resource::<Blackout>()
            .map(|blackout| blackout.seconds)
            .or(self.power.asked_s.take());
        let rules = self.power.rules;
        let news = if asked.is_some_and(|seconds| self.power.mains.cut(now_s, seconds, &rules)) {
            self.power.watch.cuts += 1;
            Some("The power has gone out.")
        } else if self.power.mains.step(now_s) {
            Some("The power is back.")
        } else {
            None
        };
        if let Some(news) = news {
            self.tell_everyone(news, now_s + TOLD_FOR_S);
            context.ports.telemetry.log(Severity::Info, "play", news);
        }
        let dt = context.clock.scaled_step_seconds();
        self.step_supply(dt, context);
        let mut places = self.players.values().map(|player| player.place);
        let is_dark = places.any(|place| !self.has_power_at(place));
        self.power.watch.off = is_dark || !self.power.is_on();
        context.world.insert_resource(self.power.watch);
    }
}
