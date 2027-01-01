//! The wheel of what a player can hold: everything they carry that goes in the hand, to take
//! up without looking through all of their belongings.

use super::Panel;
use super::shelves::{NEXT_PAGE, PER_PAGE, page_after, page_of};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_port_net::PeerId;

/// The heading of the wheel, by which a client knows to lay it out round.
pub(crate) const WHEEL_HEADING: &str = "What will you hold?";
/// The line, counted from 0, that puts away what is in the hand.
const EMPTY_HANDS: usize = 8;
/// How long it is said what came of a choice, in seconds.
const SAID_FOR_S: f64 = 5.0;

impl PlayServer {
    /// Opens the wheel, or puts it away.
    pub(in crate::play::server) fn wheel_pressed(&mut self, peer: PeerId) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let now = match player.panel {
            Panel::Wheel { .. } => Panel::Closed,
            _ => {
                // It opens where what is in the hand can be seen.
                let held = player.inventory.in_hand();
                let at = self
                    .holdable(player)
                    .position(|(_, item)| Some(item) == held);
                Panel::Wheel {
                    page: at.unwrap_or(0) / PER_PAGE,
                }
            }
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = now;
        }
    }

    /// What a player carries that goes in the hand, each with its line among their belongings.
    fn holdable<'a>(&'a self, player: &'a Player) -> impl Iterator<Item = (usize, &'a str)> {
        let stacks = player.inventory.stacks().iter().enumerate();
        stacks
            .map(|(line, stack)| (line, stack.item.as_str()))
            .filter(|(_, item)| self.town.catalogue.get(item).is_some_and(|it| it.held))
    }

    /// The lines of the wheel.
    pub(super) fn wheel_lines(&self, player: &Player, page: usize) -> Vec<String> {
        let held = player.inventory.in_hand();
        let names: Vec<String> = self
            .holdable(player)
            .map(|(_, item)| {
                let name = self.name_of(item);
                if held == Some(item) {
                    format!("{name} (in hand)")
                } else {
                    name.to_owned()
                }
            })
            .collect();
        let said = if names.is_empty() {
            "You carry nothing to hold"
        } else {
            ""
        };
        let mut lines = vec![WHEEL_HEADING.to_owned(), said.to_owned()];
        lines.extend(page_of(&names, page));
        if held.is_some() {
            lines.push(format!("{} Empty hands", EMPTY_HANDS + 1));
        }
        lines.push("0 Close".to_owned());
        lines
    }

    /// Takes up what was chosen from page `page` of the wheel and puts that away. Choosing what
    /// is in the hand already keeps it there.
    pub(super) fn choose_on_wheel(
        &mut self,
        peer: PeerId,
        page: usize,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let can_hold = self.holdable(player).count();
        let held = player.inventory.in_hand().map(str::to_owned);
        let chosen = match line {
            NEXT_PAGE if can_hold > PER_PAGE => {
                if let Some(player) = self.players.get_mut(&peer) {
                    player.panel = Panel::Wheel {
                        page: page_after(page, can_hold),
                    };
                }
                return;
            }
            EMPTY_HANDS => {
                let stacks = player.inventory.stacks();
                let Some(at) = stacks.iter().position(|it| Some(&it.item) == held.as_ref()) else {
                    return;
                };
                Some(at)
            }
            line if line < PER_PAGE => {
                let Some((at, item)) = self.holdable(player).nth(page * PER_PAGE + line) else {
                    return;
                };
                (held.as_deref() != Some(item)).then_some(at)
            }
            _ => return,
        };
        let said = chosen.and_then(|at| self.use_by_hand(peer, at, context));
        let until_s = context.clock.simulated_seconds() + SAID_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
            if let Some(said) = said {
                player.said = Some((said, until_s));
            }
        }
    }
}
