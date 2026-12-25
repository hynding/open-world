//! Recording a session and playing one back.
//!
//! A server that records keeps a [`Recording`] as a resource of its
//! world: the players present on each tick and their controls, and a
//! digest of the world every so often. A server that plays a recording
//! back takes its players and their controls from it and not from the
//! network, takes the same digests, and keeps a [`ReplayOutcome`] as a
//! resource saying whether they matched.

use super::PlayServer;
use crate::play::replay::{DIGEST_EVERY_TICKS, Digest, Recording, ReplayOutcome, TickInputs};
use crate::{PlayerInputs, ServerContext};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// A recording being played back.
#[derive(Debug)]
pub(super) struct Playback {
    ticks: Vec<TickInputs>,
    digests: Vec<(u64, u64)>,
    /// How many ticks have been played.
    at: usize,
}

impl PlayServer {
    /// A session that plays a recording back: it starts as the recorded
    /// session did and takes its players and their controls from the
    /// recording. `wheels` are the big wheels of the world, `courts` its
    /// volleyball courts and `landmarks` its landmarks, none of which a
    /// recording holds.
    pub fn replaying(
        recording: &Recording,
        wheels: Vec<crate::PlacedWheel>,
        courts: Vec<super::PlacedCourt>,
        landmarks: Vec<crate::PlacedLandmark>,
    ) -> Result<Self, String> {
        let mut config = recording.config()?;
        config.wheels = wheels;
        config.courts = courts;
        config.landmarks = landmarks;
        let mut server = Self::new(config);
        server.playback = Some(Playback {
            ticks: recording.ticks.clone(),
            digests: recording.digests.clone(),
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
                context
                    .world
                    .insert_resource(Recording::of(&self.config_at_start, rate));
            }
            let ticks = context
                .world
                .resource::<Recording>()
                .map_or(0, |recording| recording.ticks.len() as u64)
                + 1;
            let digest = ticks
                .is_multiple_of(DIGEST_EVERY_TICKS)
                .then(|| self.digest(seconds));
            if let Some(recording) = context.world.resource_mut::<Recording>() {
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
        let mine = recorded.map(|_| self.digest(seconds));
        if context.world.resource::<ReplayOutcome>().is_none() {
            context.world.insert_resource(ReplayOutcome::default());
        }
        let Some(outcome) = context.world.resource_mut::<ReplayOutcome>() else {
            return;
        };
        if outcome.finished {
            return;
        }
        outcome.ticks = ticks;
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
            }
        }
        if let Some((severity, line)) = line {
            context.ports.telemetry.log(severity, "play", &line);
        }
    }
}
