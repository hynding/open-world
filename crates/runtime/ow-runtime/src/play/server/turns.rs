//! What is far from everybody takes turns when many play.
//!
//! Players far apart each have their own streets round them, with cars and people on all of
//! them, and nearly all of those are farther off than a client is told of in every update. When
//! more play than one server could do all of that for, those move on in every third tick, by as
//! much as they would have in three: at least as often as anyone is told of them.

use super::PlayServer;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_rules::rule_struct;

rule_struct! {
    /// How a server does with many players at once.
    pub struct CrowdRules under "crowd" {
        /// From this many players on, cars and people on foot that are far from all of them
        /// take turns.
        turns_from_players: 12.0,
        /// How far that is, in metres.
        turns_beyond_m: 60.0,
        /// In one tick out of this many each of them moves on.
        turns_every: 3.0,
        /// With so many players each of them is told how they are
        /// themselves with every so manieth update of the world.
        told_every: 2.0,
    }
}

/// Whose turn it is in a tick.
#[derive(Debug, Clone, Default)]
pub(super) struct Turns {
    /// Nothing waits with less than 2.
    every: u64,
    tick: u64,
    beyond_m: f64,
    /// Where the players are, in Earth-centred metres.
    eyes: Vec<DVec3>,
}

impl Turns {
    /// For how many seconds the one with this number, which is at a place in Earth-centred
    /// metres, is to move on in a tick of `dt` seconds. `None` when it waits. `owed_s` is kept
    /// with it: how long it has waited.
    pub(super) fn take(&self, id: u64, at: DVec3, dt: f64, owed_s: &mut f64) -> Option<f64> {
        let waits = self.every > 1
            && !(self.tick.wrapping_add(id)).is_multiple_of(self.every)
            && self.eyes.iter().all(|eye| eye.distance(at) > self.beyond_m);
        if waits {
            *owed_s += dt;
            return None;
        }
        Some(dt + std::mem::take(owed_s))
    }
}

impl PlayServer {
    /// Whether a player is to be told how they are with this update of the world, counted from
    /// the first.
    pub(super) fn is_told_now(&self, peer: PeerId, update: u64) -> bool {
        let rules = &self.crowd_rules;
        (self.players.len() as f64) < rules.turns_from_players
            || (update.wrapping_add(peer.0)).is_multiple_of(rules.told_every.max(1.0) as u64)
    }

    /// Whose turn it is in this tick.
    pub(super) fn turns(&self, tick: u64) -> Turns {
        let rules = &self.crowd_rules;
        if (self.players.len() as f64) < rules.turns_from_players {
            return Turns::default();
        }
        Turns {
            every: rules.turns_every.max(1.0) as u64,
            tick,
            beyond_m: rules.turns_beyond_m.max(0.0),
            eyes: self.watchers(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn goes_s(turns: &mut Turns, at: DVec3, ticks: u64) -> (f64, u32) {
        let (mut owed_s, mut went_s, mut times) = (0.0, 0.0, 0);
        for tick in 0..ticks {
            turns.tick = tick;
            if let Some(seconds) = turns.take(7, at, DT, &mut owed_s) {
                went_s += seconds;
                times += 1;
            }
        }
        (went_s + owed_s, times)
    }

    #[test]
    fn what_is_far_moves_as_far_in_fewer_steps() {
        let mut turns = Turns {
            every: 3,
            tick: 0,
            beyond_m: 160.0,
            eyes: vec![DVec3::ZERO, DVec3::new(5_000.0, 0.0, 0.0)],
        };
        let (near_s, near) = goes_s(&mut turns, DVec3::new(5_100.0, 0.0, 0.0), 60);
        let (far_s, far) = goes_s(&mut turns, DVec3::new(2_000.0, 0.0, 0.0), 60);
        assert_eq!((near, far), (60, 20));
        assert!((near_s - 1.0).abs() < 1e-9 && (far_s - 1.0).abs() < 1e-9);
    }

    #[test]
    fn nobody_waits_while_few_play() {
        let (went_s, times) = goes_s(&mut Turns::default(), DVec3::ZERO, 60);
        assert_eq!(times, 60);
        assert!((went_s - 1.0).abs() < 1e-9);
    }
}
