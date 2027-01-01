//! Recording a session and playing one back.
//!
//! A server that records keeps a [`Recording`] as a resource of its
//! world: the players present on each tick and their controls, and a
//! digest of the world every so often. A server that plays a recording
//! back takes its players and their controls from it and not from the
//! network, takes the same digests, and keeps a [`ReplayOutcome`] as a
//! resource saying whether they matched. Where the replay strays, as it
//! may on another build, it is held to the recording's marks.

use super::PlayServer;
use crate::play::course::{MARK_EVERY_TICKS, Mark};
use crate::play::replay::{
    Begin, Change, ConsoleLine, DIGEST_EVERY_TICKS, Digest, Maker, PlaceChange, Recording,
    ReplayOutcome, TickInputs,
};
use crate::{PlayerInputs, ServerContext};
use ow_inspect::Subject;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::Wanted;

/// A recording being played back.
#[derive(Debug)]
pub(super) struct Playback {
    ticks: Vec<TickInputs>,
    digests: Vec<(u64, u64)>,
    marks: Vec<Mark>,
    begins: Vec<Begin>,
    changes: Vec<Change>,
    places: Vec<PlaceChange>,
    lines: Vec<ConsoleLine>,
    recorded_with: Maker,
    /// How many ticks have been played.
    at: usize,
}

impl Playback {
    /// The challenges that players began themselves on the tick that is being played, as
    /// scenario files, or that they left the one they were in.
    pub(super) fn begins_now(&self) -> Vec<(PeerId, Option<String>)> {
        let now = self
            .begins
            .iter()
            .filter(|(tick, ..)| *tick == self.at as u64);
        now.map(|(_, peer, text)| (*peer, text.clone())).collect()
    }

    /// The places that were put up on the tick that is being played, by their numbers and as
    /// mods, or that were taken down.
    pub(super) fn places_now(&self) -> Vec<(u32, Option<String>)> {
        let now = (self.places.iter()).filter(|(tick, ..)| *tick == self.at as u64);
        now.map(|(_, number, text)| (*number, text.clone()))
            .collect()
    }

    /// The lines of the console that changed something on the tick that is being played: who
    /// gave each, and what it was about.
    pub(super) fn lines_now(&self) -> Vec<(PeerId, Option<Subject>, String)> {
        let now = (self.lines.iter()).filter(|(tick, ..)| *tick == self.at as u64);
        now.map(|(_, peer, subject, line)| (*peer, *subject, line.clone()))
            .collect()
    }

    /// The other laws of the world that were asked for on the tick that is being played.
    pub(super) fn changes_now(&self) -> Vec<Wanted> {
        let now = self
            .changes
            .iter()
            .filter(|(tick, _)| *tick == self.at as u64);
        now.map(|(_, wanted)| wanted.clone()).collect()
    }
}

impl PlayServer {
    /// A session that plays a recording back: it starts as the recorded
    /// session did and takes its players and their controls from the
    /// recording. A recording does not hold the places of its world, such as
    /// bus lines, hospitals and big wheels: `place_world` puts them into the
    /// settings, and must be what recorded sessions get theirs from, or the
    /// replay drifts. `build` is what [`crate::play::PlayConfig::build`] is
    /// here.
    pub fn replaying(
        recording: &Recording,
        build: &str,
        place_world: impl FnOnce(&mut crate::play::PlayConfig),
    ) -> Result<Self, String> {
        let mut config = recording.config()?;
        place_world(&mut config);
        config.build = build.to_owned();
        let mut server = Self::new(config);
        server.playback = Some(Playback {
            ticks: recording.ticks.clone(),
            digests: recording.digests.clone(),
            marks: recording.marks.clone(),
            begins: recording.begins.clone(),
            changes: recording.changes.clone(),
            places: recording.places.clone(),
            lines: recording.lines.clone(),
            recorded_with: recording.maker.clone(),
            at: 0,
        });
        Ok(server)
    }

    /// The players present this tick and their controls: from the
    /// recording when one is being played back, otherwise from the
    /// network, with those who have left.
    pub(super) fn take_inputs(
        &mut self,
        context: &mut ServerContext<'_>,
    ) -> (PlayerInputs, Vec<PeerId>, Vec<PeerId>) {
        let Some(playback) = &mut self.playback else {
            let inputs = context
                .world
                .resource::<PlayerInputs>()
                .cloned()
                .unwrap_or_default();
            let gone = inputs.gone().to_vec();
            // The members of the session, where a door is kept; on a
            // bare server, whoever is connected.
            let peers = match context.world.resource::<crate::Members>() {
                Some(members) => members.iter().map(|(peer, _)| peer).collect(),
                None => context.ports.net.peers(),
            };
            return (inputs, peers, gone);
        };
        let mut inputs = PlayerInputs::default();
        // After the last recorded tick the players stay as they were.
        let tick = playback
            .ticks
            .get(playback.at)
            .or(playback.ticks.last())
            .cloned()
            .unwrap_or_default();
        let peers: Vec<PeerId> = tick.iter().map(|(peer, _)| *peer).collect();
        for (peer, input) in tick {
            if let Some(input) = input {
                inputs.set(peer, input);
            }
        }
        let gone = self
            .players
            .keys()
            .copied()
            .filter(|peer| !peers.contains(peer))
            .collect();
        (inputs, peers, gone)
    }

    /// A digest of the world as it stands: the clock and the weather,
    /// every player, vehicle, person and car in traffic.
    pub fn digest(&self, simulated_seconds: f64) -> u64 {
        let mut digest = Digest::new();
        digest.f64(self.world_time(simulated_seconds).unix_seconds);
        digest.u64(u64::from(self.weather.kind.number()));
        digest.f64(self.weather.rain_mm_h);
        digest.f64(self.weather.wind_east_m_s);
        for (peer, player) in &self.players {
            digest.u64(peer.0);
            digest.place(player.place);
            digest.u64(self.activity(player) as u64);
            digest.f64(player.character.health);
            digest.f64(player.character.stamina_s);
            digest.u64(player.inventory.money_cents as u64);
            digest.u64(player.inventory.stacks().len() as u64);
            digest.u64(
                player
                    .runner
                    .current_step()
                    .map_or(u64::MAX, |step| step as u64),
            );
        }
        for unit in self.cars.iter().filter(|unit| !unit.gone) {
            digest.place(unit.place);
            digest.f64(f64::from(unit.car.speed_m_s));
        }
        for unit in &self.crafts {
            digest.place(unit.place);
        }
        for place in self.town.people_places() {
            digest.place(place);
        }
        for (place, heading_rad, speed_m_s) in self.traffic.cars() {
            digest.place(place);
            digest.f64(heading_rad);
            digest.f64(speed_m_s);
        }
        for place in self.wildlife_places() {
            digest.place(place);
        }
        digest.value()
    }

    /// Notes this tick in the recording being made, or checks it against
    /// the one being played back. Call at the end of every tick with the
    /// players who were present and their controls.
    pub(super) fn after_tick(
        &mut self,
        inputs: &PlayerInputs,
        peers: &[PeerId],
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        if self.config.record {
            if context.world.resource::<Recording>().is_none() {
                let rate = 1.0 / context.clock.step_seconds().max(1e-9);
                let mut recording = Recording::of(&self.config_at_start, rate);
                if let Some(mission) = &self.given_mission {
                    recording.scenario.clone_from(mission);
                }
                recording.maker.physics = context.ports.physics.capabilities().adapter_name;
                context.world.insert_resource(recording);
                self.note_places_anew();
            }
            self.note_put_up(context);
            let ticks = context
                .world
                .resource::<Recording>()
                .map_or(0, |recording| recording.ticks.len() as u64)
                + 1;
            let digest = ticks
                .is_multiple_of(DIGEST_EVERY_TICKS)
                .then(|| self.digest(seconds));
            let mark = ticks
                .is_multiple_of(MARK_EVERY_TICKS)
                .then(|| self.mark(ticks, context));
            if let Some(recording) = context.world.resource_mut::<Recording>() {
                recording.marks.extend(mark);
                recording.ticks.push(
                    peers
                        .iter()
                        .map(|peer| (*peer, inputs.of(*peer).copied()))
                        .collect(),
                );
                if let Some(digest) = digest {
                    recording.digests.push((ticks, digest));
                }
            }
        }

        let Some(playback) = &mut self.playback else {
            return;
        };
        playback.at += 1;
        let ticks = playback.at as u64;
        let total = playback.ticks.len() as u64;
        let recorded = playback
            .digests
            .iter()
            .find(|(tick, _)| *tick == ticks)
            .map(|(_, digest)| *digest);
        // Marks come in the order of their ticks.
        let mark = playback
            .marks
            .binary_search_by_key(&ticks, |mark| mark.tick)
            .ok()
            .and_then(|index| playback.marks.get(index))
            .cloned();
        let recorded_with = playback.recorded_with.clone();
        let mine = recorded.map(|_| self.digest(seconds));
        // Only once the world has been compared as it came out.
        let held = mark.map(|mark| self.hold_to(&mark, context));
        if context.world.resource::<ReplayOutcome>().is_none() {
            let played_with = Maker {
                build: self.config.build.clone(),
                physics: context.ports.physics.capabilities().adapter_name,
            };
            context.world.insert_resource(ReplayOutcome {
                recorded_with,
                played_with,
                ..ReplayOutcome::default()
            });
        }
        let Some(outcome) = context.world.resource_mut::<ReplayOutcome>() else {
            return;
        };
        if outcome.finished {
            return;
        }
        outcome.ticks = ticks;
        if let Some(held) = held {
            outcome.marks += 1;
            outcome.strayed_m = outcome.strayed_m.max(held.strayed_m);
            outcome.put_back += held.put_back;
            outcome.astray += held.astray;
        }
        let mut line = None;
        if let (Some(recorded), Some(mine)) = (recorded, mine) {
            outcome.compared += 1;
            if recorded != mine && outcome.first_difference.is_none() {
                outcome.first_difference = Some((ticks, recorded, mine));
                line = Some((
                    Severity::Warning,
                    format!(
                        "the replay differs from the recording after {ticks} ticks \
                         ({:.1} s): the recording has {recorded:016x} and this run {mine:016x}",
                        seconds
                    ),
                ));
            }
        }
        if ticks >= total {
            outcome.finished = true;
            if outcome.first_difference.is_none() {
                line = Some((
                    Severity::Info,
                    format!(
                        "the replay matched the recording: {ticks} ticks ({seconds:.1} s) \
                         and {} digests of the world, all the same",
                        outcome.compared
                    ),
                ));
            } else {
                line = Some((
                    Severity::Info,
                    format!(
                        "the replay {} the recorded course: {} marks passed, never more than \
                         {:.2} m off, put back {} times, astray at {}",
                        if outcome.kept_course() {
                            "kept to"
                        } else {
                            "left"
                        },
                        outcome.marks,
                        outcome.strayed_m,
                        outcome.put_back,
                        outcome.astray
                    ),
                ));
            }
        }
        if let Some((severity, line)) = line {
            context.ports.telemetry.log(severity, "play", &line);
        }
    }
}
