//! Those who watch instead of playing.
//!
//! They have no body here. What is round the player they watch is round them too, and they are
//! told how that player is, without what is theirs alone: their money, what they carry and
//! talk about, what they aim at and who looks for them.

use super::PlayServer;
use crate::{Eyes, Members, ServerContext, Watchers};
use ow_port_net::{Delivery, PeerId};
use ow_session::{PlayerActivity, PlayerStatus};
use std::collections::BTreeMap;

/// What somebody is told who watches nobody yet.
const NOBODY: &str = "There is nobody you can watch now";

/// What `status` tells somebody who watches the player it is of, who goes by `name`.
fn as_watched(status: &PlayerStatus, name: &str) -> PlayerStatus {
    PlayerStatus {
        watches: name.to_owned(),
        prompt: String::new(),
        scenario_title: String::new(),
        scenario_text: String::new(),
        scenario_progress: 0.0,
        scenario_step: (0, 0),
        money_cents: 0,
        panel: Vec::new(),
        input_sequence: 0,
        looks_through: false,
        close_up: None,
        police: ow_session::Police::default(),
        throws: None,
        planned: None,
        attempt: None,
        ..status.clone()
    }
}

impl PlayServer {
    /// Takes those who watch out of the world, with their places kept, and returns the others.
    pub(super) fn let_watch(
        &mut self,
        peers: Vec<PeerId>,
        context: &mut ServerContext<'_>,
    ) -> Vec<PeerId> {
        let watchers = context.world.resource::<Watchers>();
        let Some(watchers) = watchers.filter(|watchers| !watchers.is_empty()).cloned() else {
            return peers;
        };
        let now = context.clock.simulated_seconds();
        let start = self.config.start.to_ecef();
        for (peer, whom) in watchers.iter() {
            if self.players.contains_key(&peer) {
                self.take_out(peer, context, true);
            }
            // Their place waits for them for as long as they watch.
            let members = context.world.resource::<Members>();
            let token = members.and_then(|members| members.of(peer));
            if let Some(kept) = token.and_then(|member| self.parked.get_mut(&member.token)) {
                kept.until_s = kept.until_s.max(now + self.lobby_rules.rejoin_seconds);
            }
            if let Some(eyes) = context.world.resource_mut::<Eyes>() {
                let at = whom.and_then(|whom| eyes.of(whom));
                let at = at.or(eyes.of(peer)).unwrap_or(start);
                eyes.set(peer, at, None);
            }
        }
        let mut peers = peers;
        peers.retain(|peer| !watchers.has(*peer));
        peers
    }

    /// Tells those who watch one of these players how that player is.
    pub(super) fn tell_watchers(
        told: &BTreeMap<PeerId, PlayerStatus>,
        tick: u64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(watchers) = context.world.resource::<Watchers>() else {
            return;
        };
        let members = context.world.resource::<Members>();
        let name = |peer: PeerId| {
            let member = members.and_then(|members| members.of(peer));
            member.map_or("", |member| member.name.as_str())
        };
        let waits = PlayerStatus {
            tick,
            activity: PlayerActivity::Waiting,
            prompt: NOBODY.to_owned(),
            ..PlayerStatus::default()
        };
        let statuses: Vec<(PeerId, PlayerStatus)> = watchers
            .iter()
            .filter_map(|(peer, whom)| match whom {
                Some(whom) => Some((peer, as_watched(told.get(&whom)?, name(whom)))),
                None => Some((peer, waits.clone())),
            })
            .collect();
        for (peer, status) in statuses {
            // One that is lost is replaced by the next.
            let _ = (context.ports.net).send(peer, Delivery::Unreliable, status.encode());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_watches_is_not_told_what_is_private() {
        let status = PlayerStatus {
            activity: PlayerActivity::Driving,
            speed_m_s: 12.0,
            money_cents: 4_200,
            panel: vec!["Bag".to_owned()],
            prompt: "Press E".to_owned(),
            input_sequence: 7,
            ..PlayerStatus::default()
        };
        let told = as_watched(&status, "Ada");
        assert_eq!((told.activity, told.speed_m_s), (status.activity, 12.0));
        assert_eq!(told.watches, "Ada");
        assert_eq!((told.money_cents, told.input_sequence), (0, 0));
        assert!(told.panel.is_empty() && told.prompt.is_empty());
    }
}
