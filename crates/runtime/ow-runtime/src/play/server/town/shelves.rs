//! The lists at a counter and in a player's bag: a page at a time, to buy
//! and to sell, to use and to put down.
//!
//! A list has seven things to a page, on the digits 1 to 7. 8 turns the
//! page when there is another, and 9 turns buying into selling, or using
//! into putting down.

use super::{AtCounter, BagUse, Panel, given};
use crate::ServerContext;
use crate::play::server::haul::ROPE;
use crate::play::server::{PlayServer, Player};
use ow_economy::TradeError;
use ow_inventory::{Effect, money_text};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// How many things a page lists.
pub(in crate::play::server) const PER_PAGE: usize = 7;
/// The line, counted from 0, that turns the page.
pub(in crate::play::server) const NEXT_PAGE: usize = 7;
/// The line, counted from 0, that turns the list to its other use.
pub(super) const OTHER_USE: usize = 8;

/// The page after `page` of a list of `count` things, back to the first
/// after the last.
pub(in crate::play::server) fn page_after(page: usize, count: usize) -> usize {
    if (page + 1) * PER_PAGE < count {
        page + 1
    } else {
        0
    }
}

/// The page `page` of a list, each line with the digit that chooses it,
/// and the line that turns the page when there is more than one.
pub(in crate::play::server) fn page_of(names: &[String], page: usize) -> Vec<String> {
    let mut lines: Vec<String> = names
        .iter()
        .skip(page * PER_PAGE)
        .take(PER_PAGE)
        .enumerate()
        .map(|(number, name)| format!("{} {name}", number + 1))
        .collect();
    if names.len() > PER_PAGE {
        let pages = names.len().div_ceil(PER_PAGE);
        lines.push(format!(
            "{} More (page {} of {pages})",
            NEXT_PAGE + 1,
            page + 1
        ));
    }
    lines
}

/// What becomes of what a player with their bag open chooses.
fn how_of(player: &Player) -> BagUse {
    match player.panel {
        Panel::Bag { how, .. } => how,
        _ => BagUse::Using,
    }
}

impl PlayServer {
    /// The name of an item, or its identifier when the catalogue does not
    /// know it.
    pub(in crate::play::server) fn name_of<'a>(&'a self, item: &'a str) -> &'a str {
        self.town
            .catalogue
            .get(item)
            .map_or(item, |item| item.name.as_str())
    }

    /// What a shop would buy of what a player carries: each item and what it
    /// pays for one, in cents.
    fn wanted_of(&self, player: &Player, shop: usize) -> Vec<(String, i64)> {
        let Some(unit) = self.town.shops.get(shop) else {
            return Vec::new();
        };
        player
            .inventory
            .stacks()
            .iter()
            .filter_map(|stack| {
                let offer = unit.shop.offers_for(&stack.item, &self.town.economy)?;
                Some((stack.item.clone(), offer))
            })
            .collect()
    }

    /// Acts on a line chosen at a shop's counter.
    pub(super) fn choose_at_counter(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Panel::Shop {
            shop, page, doing, ..
        } = player.panel
        else {
            return;
        };
        let has_more = self
            .town
            .shops
            .get(shop)
            .is_some_and(|unit| unit.is_indoors());
        if doing == AtCounter::Asking && line != OTHER_USE {
            self.choose_asking(peer, shop, line, context);
            return;
        }
        let selling = doing == AtCounter::Selling;
        let wanted = self.wanted_of(player, shop);
        let listed = if selling {
            wanted.len()
        } else {
            self.town
                .shops
                .get(shop)
                .map_or(0, |unit| unit.shop.stock.len())
        };
        let turned = match line {
            NEXT_PAGE if listed > PER_PAGE => Some((page_after(page, listed), doing)),
            OTHER_USE => Some((0, doing.next(has_more))),
            _ => None,
        };
        if let (Some(turned), Some(player)) = (turned, self.players.get_mut(&peer)) {
            if let Panel::Shop {
                page, doing, said, ..
            } = &mut player.panel
            {
                (*page, *doing) = turned;
                // What was said was said of the other list.
                if line == OTHER_USE {
                    said.clear();
                }
            }
            return;
        }
        if line >= PER_PAGE {
            return;
        }
        let chosen = page * PER_PAGE + line;
        if selling {
            if let Some((item, _)) = wanted.get(chosen) {
                self.sell(peer, shop, page, item, context);
            }
        } else {
            self.buy(peer, (shop, page), chosen, context);
        }
    }

    /// Sells one of an item a player carries to a shop.
    fn sell(
        &mut self,
        peer: PeerId,
        shop: usize,
        page: usize,
        item: &str,
        context: &mut ServerContext<'_>,
    ) {
        let name = self.name_of(item).to_owned();
        let rules = self.town.economy;
        let (Some(unit), Some(player)) =
            (self.town.shops.get_mut(shop), self.players.get_mut(&peer))
        else {
            return;
        };
        let is_lent = player.lent(item) >= player.inventory.count(item);
        let sold = if is_lent {
            Err(TradeError::NotWanted(item.to_owned()))
        } else {
            unit.shop.buy_from(item, &mut player.inventory, &rules)
        };
        let said = match sold {
            Ok(receipt) => {
                let paid = money_text(-receipt.paid_cents);
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a player sold a {} for {paid} at {}",
                        name.to_lowercase(),
                        unit.shop.name
                    ),
                );
                format!("{name}: here is {paid}.")
            }
            Err(TradeError::NotWanted(_)) if is_lent => "That is only lent to you.".to_owned(),
            Err(TradeError::NotWanted(_)) => "That is not something we deal in.".to_owned(),
            Err(_) => return,
        };
        // The last of something leaves a shorter list.
        let left = self
            .players
            .get(&peer)
            .map_or(0, |player| self.wanted_of(player, shop).len());
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Shop {
                shop,
                said,
                page: if page * PER_PAGE < left { page } else { 0 },
                doing: AtCounter::Selling,
            };
        }
    }

    /// The lines at a shop's counter.
    pub(super) fn counter_lines(
        &self,
        player: &Player,
        shop: usize,
        said: &str,
        (page, doing): (usize, AtCounter),
        seconds: f64,
    ) -> Vec<String> {
        let Some(unit) = self.town.shops.get(shop) else {
            return Vec::new();
        };
        if doing == AtCounter::Asking {
            return self.asking_lines(player, shop, said, seconds);
        }
        let selling = doing == AtCounter::Selling;
        let of = self.customer_of(player, shop);
        let names: Vec<String> = if selling {
            self.wanted_of(player, shop)
                .iter()
                .map(|(item, offer)| {
                    let count = player.inventory.count(item);
                    let name = self.name_of(item);
                    let each = money_text(*offer);
                    if count > 1 {
                        format!("{name}, {count} of them: {each} each")
                    } else {
                        format!("{name}: {each}")
                    }
                })
                .collect()
        } else {
            unit.shop
                .stock
                .iter()
                .enumerate()
                .map(|(line, stock)| {
                    let name = self.name_of(&stock.item);
                    let asks = unit.shop.asks_cents(line, of, &self.town.economy);
                    let price = money_text(asks.unwrap_or(stock.price_cents));
                    let offer = if stock.short >= super::tenancy::NOTICED_FROM {
                        ", scarce"
                    } else if unit.shop.offer == Some(line) {
                        ", today's offer"
                    } else {
                        ""
                    };
                    if stock.count == 0 {
                        format!("{name}: sold out")
                    } else if stock.pack > 1 {
                        format!("{name}, a pack of {}: {price}{offer}", stock.pack)
                    } else {
                        format!("{name}: {price}{offer}")
                    }
                })
                .collect()
        };
        let mut lines = vec![
            format!(
                "{}, a {}. You have {}.",
                unit.shop.name,
                unit.shop.kind.title(),
                money_text(player.inventory.money_cents)
            ),
            if selling && names.is_empty() {
                format!("{}: You carry nothing we deal in.", given(&unit.keeper))
            } else if !said.is_empty() {
                format!("{}: {said}", given(&unit.keeper))
            } else if selling {
                format!("{}: What have you got?", given(&unit.keeper))
            } else {
                format!("{}: What will it be?", given(&unit.keeper))
            },
        ];
        lines.extend(page_of(&names, page));
        lines.push(
            match doing.next(unit.is_indoors()) {
                AtCounter::Buying => "9 Buy something",
                AtCounter::Selling => "9 Sell something",
                AtCounter::Asking => "9 Ask about work and the shop",
            }
            .to_owned(),
        );
        lines.push("0 Leave".to_owned());
        lines
    }

    /// Acts on a line chosen from what a player carries.
    pub(super) fn choose_in_bag(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let next = self.next_bag_use(player, how_of(player));
        let &Panel::Bag { page, how, .. } = &player.panel else {
            return;
        };
        let carried = match how {
            BagUse::TakingOut => self.boot_by(player).map_or(0, |boot| boot.stacks().len()),
            _ => player.inventory.stacks().len(),
        };
        match line {
            NEXT_PAGE if carried > PER_PAGE => self.turn_bag(peer, page_after(page, carried), how),
            OTHER_USE => self.turn_bag(peer, 0, next),
            line if line < PER_PAGE => {
                let chosen = page * PER_PAGE + line;
                if matches!(how, BagUse::Stowing | BagUse::TakingOut) {
                    self.stow(peer, (chosen, page, how), context);
                    return;
                }
                if how == BagUse::Using {
                    self.use_carried(peer, page, chosen, context);
                    return;
                }
                let Some(said) = self.put_down(peer, chosen, context) else {
                    return;
                };
                if let Some(player) = self.players.get_mut(&peer) {
                    let left = player.inventory.stacks().len();
                    player.panel = Panel::Bag {
                        said,
                        page: if page * PER_PAGE < left { page } else { 0 },
                        how: BagUse::PuttingDown,
                    };
                }
            }
            _ => {}
        }
    }

    fn turn_bag(&mut self, peer: PeerId, page: usize, how: BagUse) {
        if let Some(player) = self.players.get_mut(&peer) {
            let said = String::new();
            player.panel = Panel::Bag { said, page, how };
        }
    }

    /// Takes the line `line` of what a player carries in the hand, puts it
    /// on, or mends a car with it, if it is something for that. Returns what
    /// to say about it, or `None` when it is used some other way.
    pub(super) fn use_by_hand(
        &mut self,
        peer: PeerId,
        line: usize,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let id = self
            .players
            .get(&peer)?
            .inventory
            .stacks()
            .get(line)?
            .item
            .clone();
        let item = self.town.catalogue.get(&id)?.clone();
        if id == ROPE {
            return Some(self.tie(peer, context));
        }
        if let Effect::Mend { share } = item.effect {
            return Some(match self.put_up_by_hand(peer, &item, context) {
                Some(said) => said,
                None => self.mend_by_hand(peer, &item, share),
            });
        }
        if let Effect::Paint { rgb } = item.effect {
            return Some(self.paint_by_hand(peer, &item, rgb, context));
        }
        if let Effect::Petrol { litres } = item.effect {
            return Some(self.pour_by_hand(peer, &item, litres, context));
        }
        if matches!(item.effect, Effect::Jack | Effect::Wheel) {
            return Some(self.change_wheel_by_hand(peer, &item, context));
        }
        if let Effect::Tune(part) = item.effect {
            return Some(self.tune_by_hand(peer, &item, part, context));
        }
        if let Effect::Pet(animal) = item.effect {
            return Some(self.let_out(peer, &id, animal, context));
        }
        if item.effect == Effect::Treat {
            return Some(self.give_treat(peer, &id, context));
        }
        if item.effect == Effect::Whistle {
            return Some(self.whistle(peer, context));
        }
        if item.effect == Effect::Tent {
            return Some(self.pitch_tent(peer, context));
        }
        if matches!(item.effect, Effect::Skateboard | Effect::Skates) {
            return Some(self.ride_from_bag(peer, item.effect, context));
        }
        if item.effect == Effect::Spikes {
            return self.put_down(peer, line, context);
        }
        if item.effect == Effect::Cut {
            return Some(self.cut_by_hand(peer, &item, context));
        }
        if item.effect == Effect::Unbolt {
            return Some(self.unbolt_by_hand(peer, &item, context));
        }
        if item.effect == Effect::Demolish {
            return Some(self.knock_through_by_hand(peer, &item, context));
        }
        let inventory = &mut self.players.get_mut(&peer)?.inventory;
        let name = &item.name;
        if item.held {
            return Some(if !inventory.hold(&id, &self.town.catalogue) {
                format!("{name}: put away.")
            } else if let Some(launcher) = &item.launcher {
                let left = inventory.count(&launcher.shot);
                format!(
                    "{name}: in your hand, with {left} to fire. Press R to fire where you look."
                )
            } else if item.flight.is_some() {
                format!("{name}: in your hand. Press R to throw it where you look.")
            } else if item.effect == Effect::Dig {
                format!("{name}: in your hand. On sand or earth, R digs with it.")
            } else if matches!(item.effect, Effect::Sow(_)) {
                format!("{name}: in your hand. On open earth, R digs a bed and sows it.")
            } else if matches!(item.effect, Effect::Plant(_)) {
                format!("{name}: in your hand. On open earth, R plants it.")
            } else if item.effect == Effect::Water {
                format!("{name}: in your hand. R waters what you grow.")
            } else if item.effect == Effect::Mould {
                format!("{name}: in your hand. On the beach, R builds a sandcastle with it.")
            } else if item.effect == Effect::Build {
                format!(
                    "{name}: in your hand. R puts up a floor where you look, or takes it down. \
                     Q makes it a wall or a ramp."
                )
            } else if item.effect == Effect::Line {
                format!("{name}: in your hand. R hooks one end of a line where you look.")
            } else if item.effect == Effect::Look {
                format!("{name}: in your hand. R looks through them.")
            } else if item.effect == Effect::Fell {
                format!("{name}: in your hand. R swings it, and by a tree it fells it.")
            } else if matches!(item.effect, Effect::Light { .. }) {
                format!("{name}: in your hand and lit.")
            } else {
                format!("{name}: in your hand. R swings it.")
            });
        }
        if let Some(worn) = item.worn {
            return Some(if !inventory.wear(&id, &self.town.catalogue) {
                format!("{name}: off.")
            } else if worn.guards > 0.0 {
                format!(
                    "{name}: on. It takes {:.0}% of a blow there.",
                    worn.guards * 100.0
                )
            } else {
                format!("{name}: on.")
            });
        }
        if item.flight.is_some() {
            let fires = self
                .town
                .catalogue
                .items()
                .find(|other| other.launcher.as_ref().is_some_and(|by| by.shot == id))
                .map_or("something else", |by| by.name.as_str());
            return Some(format!("{name}: for the {}.", fires.to_lowercase()));
        }
        None
    }

    /// The lines of what a player carries.
    pub(super) fn bag_lines(
        &self,
        player: &Player,
        said: &str,
        page: usize,
        how: BagUse,
    ) -> Vec<String> {
        let boot = (how == BagUse::TakingOut).then(|| self.boot_by(player));
        let inventory = boot.flatten().unwrap_or(&player.inventory);
        let names: Vec<String> = inventory
            .stacks()
            .iter()
            .map(|stack| {
                let mut name = self.name_of(&stack.item).to_owned();
                if stack.count > 1 {
                    name = format!("{name}, {} of them", stack.count);
                }
                if inventory.in_hand() == Some(stack.item.as_str()) {
                    name.push_str(" (in hand)");
                } else if inventory.worn().contains(&stack.item) {
                    name.push_str(" (on)");
                }
                name
            })
            .collect();
        let mut lines = vec![
            if how == BagUse::TakingOut {
                format!(
                    "The boot holds {:.1} of {:.0} kg.",
                    inventory.mass_kg(&self.town.catalogue),
                    inventory.capacity_kg
                )
            } else {
                format!(
                    "You carry {:.1} of {:.0} kg and have {}.",
                    inventory.mass_kg(&self.town.catalogue),
                    inventory.capacity_kg,
                    money_text(inventory.money_cents)
                )
            },
            match how {
                _ if !said.is_empty() => said.to_owned(),
                BagUse::Using => Self::way_home(player).unwrap_or_default(),
                BagUse::PuttingDown => "What will you put down?".to_owned(),
                BagUse::Stowing => "What goes into the boot?".to_owned(),
                BagUse::TakingOut => "What will you take out?".to_owned(),
            },
        ];
        lines.extend(page_of(&names, page));
        lines.push(
            match self.next_bag_use(player, how) {
                BagUse::Using => "9 Use something",
                BagUse::PuttingDown => "9 Put something down",
                BagUse::Stowing => "9 Put something into the boot of this car",
                BagUse::TakingOut => "9 Take something out of the boot",
            }
            .to_owned(),
        );
        lines.push("0 Close".to_owned());
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::MAX_PANEL_LINES;

    #[test]
    fn a_long_list_turns_over_page_by_page_and_fits_the_panel() {
        let names: Vec<String> = (0..17).map(|number| format!("thing {number}")).collect();
        let first = page_of(&names, 0);
        assert_eq!(first[0], "1 thing 0");
        assert_eq!(first[7], "8 More (page 1 of 3)");
        // With a heading, what was said, and the last two lines.
        assert_eq!(first.len() + 4, MAX_PANEL_LINES);
        let last = page_of(&names, 2);
        assert_eq!(last[..3], ["1 thing 14", "2 thing 15", "3 thing 16"]);
        assert_eq!(page_after(0, 17), 1);
        assert_eq!(page_after(2, 17), 0);
        assert_eq!(page_of(&names[..7], 0).len(), 7, "one page has no more");
        assert_eq!(page_after(0, 7), 0);
    }
}
