//! Passing players to and from the neighbouring servers of one map.
//!
//! A server with an area hands a player on foot to the neighbour whose
//! area they have walked into, once they are a few metres past the
//! edge: the neighbour is told who they are, where they stand and what
//! they carry, and their client is told where to connect. A player
//! handed to this server is kept like one who left a short while ago,
//! so that their hello puts them where they were.

use super::{Parked, PlayServer};
use crate::{Handovers, OutgoingHandover, ServerContext, ServerKey};
use ow_geo::Geodetic;
use ow_inventory::Inventory;
use ow_port_net::{Delivery, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{Handover, MoveTo};

/// How far past the edge of this server's area a player is before they
/// are handed over, in metres. Coming back takes as far again on the
/// other side, so nobody standing on the edge goes to and fro.
const HANDOVER_PAST_M: f64 = 5.0;
/// The least time a handed player's place is kept for their hello, in
/// seconds.
const HANDOVER_KEPT_S: f64 = 30.0;
/// How long a client that says it was sent here waits for word of it
/// from the server that sent it, before it starts as a new player, in
/// seconds.
const HANDOVER_WAIT_S: f64 = 5.0;
/// How long after being told to move a client is cut off if it is
/// still connected, in seconds.
const MOVED_LINGER_S: f64 = 5.0;

impl PlayServer {
    /// Gives a place to every player the neighbours have handed over
    /// since the last tick, to be taken up when their client says
    /// hello.
    pub(super) fn take_handovers(&mut self, context: &mut ServerContext<'_>) {
        let arrived = context
            .world
            .resource_mut::<Handovers>()
            .map(|handovers| std::mem::take(&mut handovers.incoming))
            .unwrap_or_default();
        let seconds = context.clock.simulated_seconds();
        for handover in arrived {
            if handover.token == 0 {
                continue;
            }
            let mut inventory =
                Inventory::new(handover.money_cents, self.starting_inventory().capacity_kg);
            for (item, count) in &handover.belongings {
                // A thing this server's catalogue does not list is left
                // behind.
                let _ = inventory.add(item, *count, &self.town.catalogue);
            }
            self.parked.insert(
                handover.token,
                Parked {
                    place: Geodetic::new(handover.latitude_rad, handover.longitude_rad, 0.0),
                    facing_rad: handover.facing_rad,
                    health: f64::from(handover.health) * self.character_rules.health,
                    inventory,
                    car: None,
                    until_s: seconds + self.lobby_rules.rejoin_seconds.max(HANDOVER_KEPT_S),
                    handed: true,
                },
            );
        }
    }

    /// Whether a member with no player yet may be given one this tick.
    /// One who was told to move is not; one who says it was sent here
    /// waits a little for the word of the server that sent it.
    pub(super) fn may_join(&mut self, peer: PeerId, context: &ServerContext<'_>) -> bool {
        if self.moved.contains_key(&peer) {
            return false;
        }
        let Some(member) = context
            .world
            .resource::<crate::Members>()
            .and_then(|members| members.of(peer))
        else {
            return true;
        };
        if !member.handed || self.parked.contains_key(&member.token) {
            self.waiting.remove(&peer);
            return true;
        }
        let seconds = context.clock.simulated_seconds();
        let since = *self.waiting.entry(peer).or_insert(seconds);
        if seconds - since < HANDOVER_WAIT_S {
            return false;
        }
        self.waiting.remove(&peer);
        true
    }

    /// Forgets what was kept about a connection that has ended.
    pub(super) fn forget_moved(&mut self, peer: PeerId) {
        self.moved.remove(&peer);
        self.waiting.remove(&peer);
    }

    /// Hands every player on foot who has walked into a neighbour's
    /// area to that neighbour, and cuts off clients that were told to
    /// move a while ago and are still here.
    pub(super) fn hand_over(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let lingering: Vec<PeerId> = self
            .moved
            .iter()
            .filter(|(_, since)| seconds - **since > MOVED_LINGER_S)
            .map(|(peer, _)| *peer)
            .collect();
        for peer in lingering {
            context.ports.net.disconnect(peer);
            self.moved.remove(&peer);
        }
        let Some(area) = self.config.area else {
            return;
        };
        let key = context.world.resource::<ServerKey>().map_or(0, |key| key.0);
        if key == 0 || self.config.neighbours.is_empty() {
            return;
        }
        let mut going = Vec::new();
        for (peer, player) in &self.players {
            let (latitude_rad, longitude_rad) =
                (player.place.latitude_rad, player.place.longitude_rad);
            if player.driving.is_some()
                || player.riding.is_some()
                || player.air.is_some()
                || player.surf.is_some()
                || area.outside_m(latitude_rad, longitude_rad) < HANDOVER_PAST_M
            {
                continue;
            }
            let Some(neighbour) = self
                .config
                .neighbours
                .iter()
                .find(|neighbour| neighbour.area.contains(latitude_rad, longitude_rad))
            else {
                continue;
            };
            let Some(member) = context
                .world
                .resource::<crate::Members>()
                .and_then(|members| members.of(*peer))
                .filter(|member| member.token != 0)
            else {
                continue;
            };
            let handover = Handover {
                token: member.token,
                name: member.name.clone(),
                latitude_rad,
                longitude_rad,
                facing_rad: player.character.facing_rad,
                health: (player.character.health / self.character_rules.health.max(f64::EPSILON))
                    .clamp(0.0, 1.0) as f32,
                money_cents: player.inventory.money_cents,
                belongings: player
                    .inventory
                    .stacks()
                    .iter()
                    .map(|stack| (stack.item.clone(), stack.count))
                    .collect(),
            };
            going.push((*peer, neighbour.clone(), handover));
        }
        for (peer, neighbour, handover) in going {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("{} is handed over to {}", handover.name, neighbour.name),
            );
            if context.world.resource::<Handovers>().is_none() {
                context.world.insert_resource(Handovers::default());
            }
            if let Some(handovers) = context.world.resource_mut::<Handovers>() {
                handovers.outgoing.push(OutgoingHandover {
                    to: neighbour.name.clone(),
                    address: neighbour.address.clone(),
                    bytes: handover.encode(key),
                });
            }
            let told = MoveTo {
                server_name: neighbour.name,
                address: neighbour.address,
            };
            if let Err(error) =
                context
                    .ports
                    .net
                    .send(peer, Delivery::ReliableOrdered, told.encode())
            {
                context.ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!("peer {} was not told to move: {error}", peer.0),
                );
            }
            self.take_out(peer, context, false);
            self.moved.insert(peer, seconds);
        }
    }
}
