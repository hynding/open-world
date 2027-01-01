//! Skateboards and roller skates.
//!
//! Either is an item: using it from the bag puts it under the feet, and whoever steps off
//! has it in the bag again. The board or the skates that are ridden are only there while
//! somebody rides them.

use super::craft::Craft;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_inventory::Effect;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_vehicles::Bike;

impl PlayServer {
    /// Whether a player has something with them that does this.
    pub(super) fn has_one_that(&self, peer: PeerId, effect: Effect) -> bool {
        self.players.get(&peer).is_some_and(|player| {
            let mut stacks = player.inventory.stacks().iter();
            stacks.any(|stack| {
                let item = self.town.catalogue.get(&stack.item);
                item.is_some_and(|item| item.effect == effect)
            })
        })
    }

    /// Has a player step onto their skateboard, or put on their roller skates with
    /// [`Effect::Skates`]. Says so, or why not where they cannot.
    pub(super) fn ride_from_bag(
        &mut self,
        peer: PeerId,
        effect: Effect,
        context: &mut ServerContext<'_>,
    ) -> String {
        let is_skates = effect == Effect::Skates;
        let free = |player: &&Player| Self::has_hands_free(player) && player.holds.is_none();
        let Some(player) = self.players.get(&peer).filter(free) else {
            return if is_skates {
                "You cannot put on roller skates here."
            } else {
                "There is no room for a skateboard here."
            }
            .to_owned();
        };
        let (place, heading_rad) = (player.place, player.character.facing_rad);
        let (craft, told, logged) = if is_skates {
            (
                Craft::Skates(Bike::new(heading_rad)),
                "You have your roller skates on.",
                "a player put on roller skates",
            )
        } else {
            (
                Craft::Skateboard(Bike::new(heading_rad)),
                "You are on your skateboard.",
                "a player got on a skateboard",
            )
        };
        let index = self.add_craft(context, craft, place, heading_rad);
        self.mount(peer, index, context);
        context.ports.telemetry.log(Severity::Info, "play", logged);
        told.to_owned()
    }

    /// Takes away the boards and the skates that nobody is on any more.
    pub(super) fn step_skateboards(&mut self, context: &mut ServerContext<'_>) {
        let left: Vec<usize> = (0..self.crafts.len())
            .rev()
            .filter(|index| {
                self.crafts.get(*index).is_some_and(|unit| {
                    let effect = match unit.craft {
                        Craft::Skateboard(_) => Effect::Skateboard,
                        Craft::Skates(_) => Effect::Skates,
                        _ => return false,
                    };
                    !unit
                        .rider
                        .is_some_and(|peer| self.has_one_that(peer, effect))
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
