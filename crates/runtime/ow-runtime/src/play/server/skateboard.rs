//! Skateboards.
//!
//! One is an item: using it from the bag puts it under the feet, and whoever steps off
//! has it in the bag again. The board that is ridden is only there while somebody rides
//! it.

use super::craft::Craft;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_inventory::Effect;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_vehicles::Bike;

impl PlayServer {
    /// Whether a player has a skateboard with them.
    pub(super) fn has_skateboard(&self, peer: PeerId) -> bool {
        self.players.get(&peer).is_some_and(|player| {
            let mut stacks = player.inventory.stacks().iter();
            stacks.any(|stack| {
                let item = self.town.catalogue.get(&stack.item);
                item.is_some_and(|item| item.effect == Effect::Skateboard)
            })
        })
    }

    /// Has a player step onto their skateboard. Says so, or why not where
    /// they cannot.
    pub(super) fn ride_skateboard(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> String {
        let free = |player: &&Player| Self::has_hands_free(player) && player.holds.is_none();
        let Some(player) = self.players.get(&peer).filter(free) else {
            return "There is no room for a skateboard here.".to_owned();
        };
        let (place, heading_rad) = (player.place, player.character.facing_rad);
        let craft = Craft::Skateboard(Bike::new(heading_rad));
        let index = self.add_craft(context, craft, place, heading_rad);
        self.mount(peer, index, context);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player got on a skateboard");
        "You are on your skateboard.".to_owned()
    }

    /// Takes away the boards that nobody is on any more.
    pub(super) fn step_skateboards(&mut self, context: &mut ServerContext<'_>) {
        let left: Vec<usize> = (0..self.crafts.len())
            .rev()
            .filter(|index| {
                self.crafts.get(*index).is_some_and(|unit| {
                    let is_kept = unit.rider.is_some_and(|peer| self.has_skateboard(peer));
                    matches!(unit.craft, Craft::Skateboard(_)) && !is_kept
                })
            })
            .collect();
        // From the last on, so that the numbers of those to come stay.
        for index in left {
            self.leave_skateboard(index);
            self.send_off_craft(index, context);
        }
    }
}
