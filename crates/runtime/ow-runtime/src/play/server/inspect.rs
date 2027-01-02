//! Looking at any one thing of the world while it runs, changing it, and the console.
//!
//! A player who has the inspector open says where they look. The server finds what is there,
//! tells them what it is, what it does and why, and which changes they may make; each of
//! those is a line of the console, which they can also type. It is the server that decides
//! who may see and change what: in a world of one's own everything, in a shared one only its
//! moderators may change anything or see what is not in plain sight.
//!
//! What is changed is written into the recording of a session by its line, and done again when
//! that is played back. While nobody looks, nothing of this runs.

pub(super) mod aim;
mod change;
mod console;
mod rules;
pub(super) mod tell;

use super::PlayServer;
use super::challenges::device_of;
use super::stage::mixed;
use crate::{InspectAsks, ServerContext};
use ow_geo::TileId;
use ow_inspect::{Command, InspectRules, Needs, Subject, TileAt};
use ow_math::{DVec3, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{Inspection, Shown};
use std::collections::BTreeMap;

/// How often what somebody looks at is told of anew, in ticks.
const TELL_EVERY_TICKS: u64 = 12;
/// How far from their player a client may say that it looks from, in metres: a camera stands
/// behind somebody, and farther behind what they drive.
const EYE_WITHIN_M: f64 = 60.0;
/// The widest and the highest that something is framed, in metres.
pub(super) const LARGEST_FRAME_M: f64 = 12.75;

/// What one player looks at.
#[derive(Debug, Clone, Default)]
struct View {
    /// From where and which way, in Earth-centred metres. Nothing until their client says.
    looks: Option<(DVec3, Vec3)>,
    /// What they hold on to.
    held: Option<Subject>,
    /// What was there when they were told last.
    seen: Option<Subject>,
    /// What was listed last, to pick from.
    listed: Vec<Subject>,
    /// What they were told last.
    told: Option<Shown>,
}

impl View {
    /// What their lines are about.
    fn subject(&self) -> Option<Subject> {
        self.held.or(self.seen)
    }

    /// A thing they look at or hold on to has become another.
    fn becomes(&mut self, before: Subject, now: Subject) {
        for subject in [&mut self.held, &mut self.seen].into_iter().flatten() {
            if *subject == before {
                *subject = now;
            }
        }
    }
}

/// The inspector and the console of a session.
#[derive(Debug, Clone, Default)]
pub(super) struct Inspect {
    pub(super) rules: InspectRules,
    views: BTreeMap<PeerId, View>,
}

impl Inspect {
    pub(super) fn new(rules: InspectRules) -> Self {
        Self {
            rules,
            views: BTreeMap::new(),
        }
    }
}

/// What somebody may do with the inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rights {
    /// Look at what is in plain sight.
    looks: bool,
    /// See what is not, and what is private.
    sees_all: bool,
    /// Change the world.
    changes: bool,
}

fn tile_id(tile: TileAt) -> TileId {
    TileId {
        level: tile.level,
        x: tile.x,
        y: tile.y,
    }
}

fn tile_of(id: TileId) -> TileAt {
    TileAt {
        level: id.level,
        x: id.x,
        y: id.y,
    }
}

fn subject_of_tile(tile: TileId, building: u32) -> Subject {
    Subject::Building(tile_of(tile), building)
}

impl PlayServer {
    /// What a player may do with the inspector.
    fn rights_of(&self, peer: PeerId, context: &ServerContext<'_>) -> Rights {
        let rules = &self.inspect.rules;
        let runs_it = !context.ports.net.capabilities().remote || device_of(peer, context).1;
        Rights {
            looks: runs_it || rules.looks >= 0.5,
            sees_all: runs_it,
            changes: runs_it && rules.changes >= 0.5,
        }
    }

    /// Answers what players typed and tells them of what they look at.
    pub(super) fn step_inspect(&mut self, context: &mut ServerContext<'_>) {
        if let Some(playback) = &self.playback {
            for (peer, subject, line) in playback.lines_now() {
                if let Ok(command) = Command::parse(&line) {
                    let _ = self.change(peer, subject, &command, context);
                }
            }
            return;
        }
        let asks = context.world.resource_mut::<InspectAsks>();
        let asks = asks.map(|asks| std::mem::take(&mut asks.0));
        let asks = asks.unwrap_or_default();
        if asks.is_empty() && self.inspect.views.is_empty() {
            return;
        }
        let players = &self.players;
        self.inspect
            .views
            .retain(|peer, _| players.contains_key(peer));
        let mut due = context.clock.tick().0.is_multiple_of(TELL_EVERY_TICKS);
        let mut looked = std::collections::BTreeSet::new();
        for (peer, ask) in asks {
            if !self.players.contains_key(&peer) {
                continue;
            }
            match ask {
                Inspection::Look { eye, along } => {
                    let view = self.inspect.views.entry(peer).or_default();
                    view.looks = Some((eye, along));
                    looked.insert(peer);
                }
                Inspection::Line(line) => {
                    let said = self.answer_line(peer, &line, context);
                    tell(peer, &Inspection::Said(said), context);
                    due = true;
                }
                Inspection::Close => {
                    self.inspect.views.remove(&peer);
                }
                Inspection::Shown(_) | Inspection::Said(_) => {}
            }
        }
        // Whoever looks elsewhere is told at once, for a world that stands still goes on for a
        // tick alone to answer.
        let views = self.inspect.views.keys().copied();
        let peers: Vec<PeerId> = views.filter(|it| due || looked.contains(it)).collect();
        for peer in peers {
            self.tell_what_is_seen(peer, context);
        }
    }

    /// Tells a player of what they look at, if that is anything new.
    fn tell_what_is_seen(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let rights = self.rights_of(peer, context);
        let reach_m = self.inspect.rules.reach_m;
        let (Some(view), Some(player)) = (self.inspect.views.get(&peer), self.players.get(&peer))
        else {
            return;
        };
        let here = player.place.to_ecef();
        let (looks, mut held) = (view.looks, view.held);
        // Whoever does not run the world loses sight of what is far off.
        if let Some(subject) = held {
            let at = self.place_of_subject(subject, context);
            let is_lost = match at {
                None => true,
                Some(at) => !rights.sees_all && at.to_ecef().distance(here) > reach_m,
            };
            held = held.filter(|_| !is_lost && rights.looks);
        }
        let is_kept = held.is_some();
        let subject = held.or_else(|| {
            let (eye, along) = looks.filter(|_| rights.looks)?;
            let is_by_them = eye.distance(here) <= EYE_WITHIN_M;
            is_by_them
                .then(|| self.aimed_at(peer, (eye, along), reach_m, context))
                .flatten()
        });
        let readout = subject.and_then(|it| self.tells_of_subject(peer, it, rights, context));
        let shown = Shown {
            mark: subject
                .filter(|_| readout.is_some())
                .and_then(|it| self.mark_of(it, context)),
            is_kept: is_kept && readout.is_some(),
            readout,
        };
        let Some(view) = self.inspect.views.get_mut(&peer) else {
            return;
        };
        view.held = held;
        view.seen = subject;
        if view.told.as_ref() != Some(&shown) {
            view.told = Some(shown.clone());
            tell(peer, &Inspection::Shown(shown), context);
        }
    }

    /// Does what a typed line asks, if whoever typed it may. Returns what they are told.
    fn answer_line(
        &mut self,
        peer: PeerId,
        line: &str,
        context: &mut ServerContext<'_>,
    ) -> Vec<String> {
        let command = match Command::parse(line) {
            Ok(command) => command,
            Err(why) => return vec![why],
        };
        let rights = self.rights_of(peer, context);
        let refusal = match command.needs() {
            Needs::Look if !rights.looks => "Only a moderator may look at things here",
            Needs::Everything if !rights.sees_all => "Only a moderator can do that",
            Needs::Change if !rights.sees_all => "Only a moderator can do that",
            Needs::Change if !rights.changes => "The rules of this world let nobody change it",
            Needs::OwnWorld => "Only a world of your own can be held, on the device it runs on",
            _ => "",
        };
        if !refusal.is_empty() {
            return vec![refusal.to_owned()];
        }
        if command.needs() != Needs::Change {
            return self.asked(peer, &command, context);
        }
        let subject = self
            .inspect
            .views
            .get(&peer)
            .and_then(View::subject)
            .filter(|it| self.place_of_subject(*it, context).is_some());
        match self.change(peer, subject, &command, context) {
            Ok(said) => {
                self.note_line(peer, subject, line, context);
                let who = super::challenges::name_of(peer, context);
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("the console, given by \"{who}\": {line}"),
                );
                vec![said]
            }
            Err(why) => {
                // A parked car was made one that can be changed, though nothing came of it.
                if subject.is_some_and(|it| self.place_of_subject(it, context).is_none()) {
                    self.note_line(peer, subject, line, context);
                }
                vec![why]
            }
        }
    }

    /// Notes a line that changed something in the recording that is made, and that what is
    /// timed from here on is timed in a world somebody has had a hand in.
    fn note_line(
        &mut self,
        peer: PeerId,
        subject: Option<Subject>,
        line: &str,
        context: &mut ServerContext<'_>,
    ) {
        if self.config.record
            && let Some(recording) = context
                .world
                .resource_mut::<crate::play::replay::Recording>()
        {
            let tick = recording.ticks.len() as u64;
            recording.lines.push((tick, peer, subject, line.to_owned()));
        }
        self.course = mixed(self.course);
        for player in self.players.values_mut() {
            if let Some(chosen) = &mut player.chosen {
                chosen.course = mixed(chosen.course);
            }
        }
    }
}

fn tell(peer: PeerId, what: &Inspection, context: &mut ServerContext<'_>) {
    let ports = &mut *context.ports;
    let sent = ports
        .net
        .send(peer, Delivery::ReliableOrdered, what.encode());
    if let Err(error) = sent {
        ports.telemetry.log(
            Severity::Warning,
            "play",
            &format!(
                "what the inspector says not sent to peer {}: {error}",
                peer.0
            ),
        );
    }
}
