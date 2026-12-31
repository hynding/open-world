//! What there is at a counter besides buying and selling: work for the shop, and the shop
//! itself, which players can buy, keep stocked and earn from.

use super::rounds::Round;
use super::{AtCounter, Panel, ShopUnit, given};
use crate::ServerContext;
use crate::play::server::town::apart;
use crate::play::server::{PlayServer, Player};
use ow_economy::{Customer, hours_open};
use ow_geo::Geodetic;
use ow_inventory::money_text;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{KeptShop, KeptWork};
use ow_sky::WorldTime;

/// Two shops of one name with doors nearer each other than this are the same one, in metres:
/// a door may have moved a little when the map was made anew.
const SAME_SHOP_M: f64 = 30.0;
const HOUR_S: f64 = 3_600.0;

/// A player's work for shops.
#[derive(Debug, Clone, Default, PartialEq)]
pub(in crate::play::server) struct Work {
    /// The orders they take round.
    pub(super) round: Option<Round>,
    /// The shops they own.
    pub(super) shops: Vec<KeptShop>,
}

impl Work {
    /// The work as it is kept, `now` being the second of play.
    pub(in crate::play::server) fn kept(&self, now: f64) -> KeptWork {
        KeptWork {
            round: self.round.as_ref().map(|round| round.kept(now)),
            shops: self.shops.clone(),
        }
    }

    /// The work that was kept, gone on with at the second `now` of play.
    pub(in crate::play::server) fn taken_up(kept: KeptWork, now: f64) -> Self {
        Self {
            round: kept.round.map(|round| Round::taken_up(round, now)),
            shops: kept.shops,
        }
    }
}

fn is_of(kept: &KeptShop, unit: &ShopUnit) -> bool {
    let door = Geodetic::new(kept.latitude_rad, kept.longitude_rad, kept.height_m);
    kept.name == unit.shop.name && apart(door, unit.door).0 <= SAME_SHOP_M
}

impl PlayServer {
    /// Who a player is to a shop.
    pub(super) fn customer_of(&self, player: &Player, shop: usize) -> Customer {
        let Some(unit) = self.town.shops.get(shop) else {
            return Customer::Anybody;
        };
        if player.work.shops.iter().any(|kept| is_of(kept, unit)) {
            Customer::Owner(self.town.trade.own_price_share)
        } else if self.is_a_regular(player, shop) {
            Customer::Regular
        } else {
            Customer::Anybody
        }
    }

    /// What lies in the till of a shop a player owns, in cents, and for how many hours of
    /// being open it still has goods.
    fn till_of(&self, kept: &KeptShop, unit: &ShopUnit, seconds: f64) -> (i64, f64) {
        let now = self.world_time(seconds);
        let since = WorldTime::from_unix_seconds(kept.since_s);
        let passed_h = ((now.unix_seconds - kept.since_s) / HOUR_S).max(0.0);
        let hours = if self.town.economy.keep_hours < 0.5 {
            passed_h
        } else {
            let from = self.weather_model.local_hour(since);
            hours_open(unit.shop.kind.opening_hours(), from, passed_h)
        };
        let sold_h = hours.min(kept.stocked_h);
        let takes = self.town.trade.takes_cents(unit.shop.kind, sold_h);
        (takes, kept.stocked_h - sold_h)
    }

    /// Whether anyone but this player owns a shop.
    fn is_another_owners(&self, peer: PeerId, unit: &ShopUnit) -> bool {
        let others = self.players.iter().filter(|(other, _)| **other != peer);
        others
            .flat_map(|(_, player)| &player.work.shops)
            .chain(self.parked.values().flat_map(|parked| &parked.work.shops))
            .any(|kept| is_of(kept, unit))
    }

    /// The lines of what there is to ask about at a counter.
    pub(super) fn asking_lines(
        &self,
        player: &Player,
        shop: usize,
        said: &str,
        seconds: f64,
    ) -> Vec<String> {
        let Some(unit) = self.town.shops.get(shop) else {
            return Vec::new();
        };
        let rules = &self.town.trade;
        let money = money_text(player.inventory.money_cents);
        let own = player.work.shops.iter().find(|kept| is_of(kept, unit));
        let mut lines = Vec::new();
        if let Some(kept) = own {
            let (_, left_h) = self.till_of(kept, unit, seconds);
            lines.push(format!("{}, your shop. You have {money}.", unit.shop.name));
            lines.push(if !said.is_empty() {
                format!("{}: {said}", given(&unit.keeper))
            } else if left_h < 1.0 {
                format!("{}: The shelves are empty.", given(&unit.keeper))
            } else {
                let name = given(&unit.keeper);
                format!("{name}: We have goods for {left_h:.0} hours.")
            });
        } else {
            let title = unit.shop.kind.title();
            lines.push(format!("{}, a {title}. You have {money}.", unit.shop.name));
            let said = if said.is_empty() {
                "What can I do for you?"
            } else {
                said
            };
            lines.push(format!("{}: {said}", given(&unit.keeper)));
        }
        if self.town.rounds.enabled >= 0.5 {
            let has_some = player.work.round.is_some();
            let line = if has_some {
                "1 Give the orders back"
            } else {
                "1 Take orders to people's houses"
            };
            lines.push(line.to_owned());
        }
        if self.town.till.enabled >= 0.5 {
            lines.push("2 Serve customers for a while".to_owned());
        }
        if let Some(kept) = own {
            let (takes, left_h) = self.till_of(kept, unit, seconds);
            let goods = rules.stock_cents(unit.shop.kind, left_h);
            let back = rules.sells_for_cents(kept.paid_cents);
            lines.push(format!("3 Empty the till: {}", money_text(takes)));
            lines.push(format!("4 Order goods: {}", money_text(goods)));
            lines.push(format!("5 Sell the shop: {}", money_text(back)));
        } else if rules.enabled >= 0.5 {
            let price = rules.price_cents(unit.shop.kind);
            let cannot = if player.inventory.money_cents < price {
                " (you cannot pay)"
            } else {
                ""
            };
            lines.push(format!("3 Buy the shop: {}{cannot}", money_text(price)));
        }
        lines.push(format!("6 {}", super::asking::MORE));
        lines.push("9 Buy something".to_owned());
        lines.push("0 Leave".to_owned());
        lines
    }

    /// Acts on a line chosen from what there is to ask about at a counter.
    pub(super) fn choose_asking(
        &mut self,
        peer: PeerId,
        shop: usize,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let (Some(unit), Some(player)) = (self.town.shops.get(shop), self.players.get(&peer))
        else {
            return;
        };
        let is_own = player.work.shops.iter().any(|kept| is_of(kept, unit));
        let has_round = player.work.round.is_some();
        if line == 5 {
            self.begin_asking(peer, super::asking::Whom::Keeper(shop), None);
            return;
        }
        let said = match line {
            0 if self.town.rounds.enabled < 0.5 => return,
            0 if has_round => {
                self.end_round(peer);
                "As you like. Somebody else will take them.".to_owned()
            }
            0 => self.send_round(peer, shop, context),
            1 if self.town.till.enabled >= 0.5 => match self.begin_stint(peer, shop, context) {
                Some(said) => said,
                None => return,
            },
            2 if is_own => self.empty_till(peer, shop, context),
            2 if self.town.trade.enabled >= 0.5 => self.buy_shop(peer, shop, context),
            3 if is_own => self.order_goods(peer, shop, context),
            4 if is_own => self.sell_shop(peer, shop, context),
            _ => return,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Shop {
                shop,
                said,
                page: 0,
                doing: AtCounter::Asking,
            };
        }
    }

    fn buy_shop(&mut self, peer: PeerId, shop: usize, context: &mut ServerContext<'_>) -> String {
        let rules = self.town.trade;
        let since_s = self
            .world_time(context.clock.simulated_seconds())
            .unix_seconds;
        let Some(unit) = self.town.shops.get(shop) else {
            return String::new();
        };
        if self.is_another_owners(peer, unit) {
            return "It belongs to somebody who plays here already.".to_owned();
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.work.shops.len() as f64 >= rules.most {
            return "You own as many shops as anyone may.".to_owned();
        }
        let price = rules.price_cents(unit.shop.kind);
        if player.inventory.pay(price).is_err() {
            return "You cannot pay for it yet.".to_owned();
        }
        player.work.shops.push(KeptShop {
            latitude_rad: unit.door.latitude_rad,
            longitude_rad: unit.door.longitude_rad,
            height_m: unit.door.height_m,
            name: unit.shop.name.clone(),
            kind: unit.shop.kind.index(),
            paid_cents: price,
            since_s,
            stocked_h: rules.stock_lasts_h.max(0.0),
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player bought a shop for {}", money_text(price)),
        );
        "It is yours. I will keep the counter, and the till is for you.".to_owned()
    }

    /// Brings what is known of a player's shop up to now. Returns what was in its till, in
    /// cents, and whether it was sold out.
    fn settle_shop(&mut self, peer: PeerId, shop: usize, seconds: f64) -> Option<(i64, f64)> {
        let since_s = self.world_time(seconds).unix_seconds;
        let unit = self.town.shops.get(shop)?;
        let player = self.players.get(&peer)?;
        let at = player
            .work
            .shops
            .iter()
            .position(|kept| is_of(kept, unit))?;
        let (takes, left_h) = self.till_of(player.work.shops.get(at)?, unit, seconds);
        let player = self.players.get_mut(&peer)?;
        let kept = player.work.shops.get_mut(at)?;
        kept.since_s = since_s;
        kept.stocked_h = left_h;
        let money = &mut player.inventory.money_cents;
        *money = money.saturating_add(takes);
        Some((takes, left_h))
    }

    fn empty_till(&mut self, peer: PeerId, shop: usize, context: &mut ServerContext<'_>) -> String {
        let seconds = context.clock.simulated_seconds();
        let Some((takes, _)) = self.settle_shop(peer, shop, seconds) else {
            return String::new();
        };
        if takes == 0 {
            return "There is nothing in it yet.".to_owned();
        }
        let takes = money_text(takes);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player took {takes} from the till of their shop"),
        );
        format!("Here is {takes}.")
    }

    fn order_goods(
        &mut self,
        peer: PeerId,
        shop: usize,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.town.trade;
        let seconds = context.clock.simulated_seconds();
        // What is in the till goes to the owner first, and helps to pay.
        let Some((_, left_h)) = self.settle_shop(peer, shop, seconds) else {
            return String::new();
        };
        let Some(kind) = self.town.shops.get(shop).map(|unit| unit.shop.kind) else {
            return String::new();
        };
        let costs = rules.stock_cents(kind, left_h);
        if costs == 0 {
            return "The shelves are full.".to_owned();
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.inventory.pay(costs).is_err() {
            return "You cannot pay for that much yet.".to_owned();
        }
        if let Some(unit) = self.town.shops.get(shop)
            && let Some(kept) = player.work.shops.iter_mut().find(|kept| is_of(kept, unit))
        {
            kept.stocked_h = rules.stock_lasts_h.max(0.0);
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player ordered goods for their shop for {}",
                money_text(costs)
            ),
        );
        "The goods are in, and the shelves are full.".to_owned()
    }

    fn sell_shop(&mut self, peer: PeerId, shop: usize, context: &mut ServerContext<'_>) -> String {
        let seconds = context.clock.simulated_seconds();
        if self.settle_shop(peer, shop, seconds).is_none() {
            return String::new();
        }
        let (Some(unit), Some(player)) = (self.town.shops.get(shop), self.players.get_mut(&peer))
        else {
            return String::new();
        };
        let shops = &mut player.work.shops;
        let Some(at) = shops.iter().position(|kept| is_of(kept, unit)) else {
            return String::new();
        };
        let back = self.town.trade.sells_for_cents(shops.remove(at).paid_cents);
        let money = &mut player.inventory.money_cents;
        *money = money.saturating_add(back);
        let back = money_text(back);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player sold a shop for {back}"),
        );
        format!("Sold for {back}.")
    }

    /// How many shops a player owns.
    pub fn player_owns_shops(&self, peer: PeerId) -> usize {
        self.players
            .get(&peer)
            .map_or(0, |player| player.work.shops.len())
    }
}
