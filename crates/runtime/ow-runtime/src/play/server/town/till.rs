//! Serving customers in a shop: people come in one after the other and say what they want,
//! the player puts it on the counter, and is paid for each who goes away with it.

use super::treats::Bought;
use super::{Panel, given};
use crate::ServerContext;
use crate::play::server::PlayServer;
use ow_agents::{Deed, identity};
use ow_economy::{Mood, Order, Put, ShopKind};
use ow_inventory::money_text;
use ow_math::SeededRng;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;

/// The share of the customers of a stint who have to be served for its keeper to remember it.
const WELL_DONE_SHARE: f64 = 0.6;

/// A customer at the counter.
#[derive(Debug, Clone, PartialEq)]
struct Customer {
    id: u64,
    name: String,
    /// What they want.
    order: Order,
}

/// A player's stint behind a counter.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Stint {
    /// What the customers are drawn from.
    seed: u64,
    /// How many have come, how many of them were served, and how many there will be.
    came: u32,
    served: u32,
    of: u32,
    earned_cents: i64,
    customer: Option<Customer>,
    /// How long until the next one comes, in seconds.
    next_s: f64,
    /// What was last said.
    said: String,
}

/// What has come of serving customers, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TillWatch {
    /// What each customer at a counter still wants: the names of things, once for each of them.
    pub wanted: Vec<String>,
    /// How many customers have come in.
    pub inside: usize,
}

/// Several things as people say them: "a, b and c".
fn listed(things: &[String]) -> String {
    match things {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}

impl PlayServer {
    /// Has a player begin to serve the customers of a shop. Returns what the keeper says if
    /// there is nothing to do.
    pub(super) fn begin_stint(
        &mut self,
        peer: PeerId,
        shop: usize,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let rules = self.town.till;
        let Some(unit) = self.town.shops.get(shop) else {
            return Some(String::new());
        };
        let has_room = unit.is_indoors() && super::visits::has_counter(unit);
        if !has_room || unit.shop.stock.is_empty() {
            return Some("There is no room for two behind the counter.".to_owned());
        }
        let now = context.clock.simulated_seconds();
        let seed = unit.keeper_number() ^ ((now * 1_000.0) as u64).rotate_left(17);
        let player = self.players.get_mut(&peer)?;
        player.panel = Panel::Till {
            shop,
            stint: Box::new(Stint {
                seed,
                came: 0,
                served: 0,
                of: rules.customers.clamp(1.0, 99.0) as u32,
                earned_cents: 0,
                customer: None,
                next_s: rules.between_s.max(0.0),
                said: "Somebody will be in soon.".to_owned(),
            }),
        };
        None
    }

    /// One tick of those who serve customers.
    pub(super) fn step_tills(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut watch = TillWatch::default();
        let mut at_counters: Vec<u64> = Vec::new();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let Panel::Till { shop, stint } = &mut player.panel else {
                continue;
            };
            let (shop, mut stint) = (*shop, stint.clone());
            let is_over = self.step_stint(peer, shop, &mut stint, dt, context);
            if let Some(customer) = &stint.customer {
                at_counters.push(customer.id);
                for (thing, count, lie) in &customer.order.wants {
                    let name = self.name_of(thing).to_owned();
                    watch.wanted.extend((*lie..*count).map(|_| name.clone()));
                }
            }
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            player.panel = if is_over {
                Panel::Shop {
                    shop,
                    said: stint.said,
                    page: 0,
                    doing: super::AtCounter::Asking,
                }
            } else {
                Panel::Till { shop, stint }
            };
        }
        // Whoever is served by nobody any more goes.
        let mut customers = std::mem::take(&mut self.town.customers);
        customers.retain(|id| {
            let stays = at_counters.contains(id);
            if !stays {
                self.town.customer_goes(*id, None);
            }
            stays
        });
        watch.inside = customers.len();
        self.town.customers = customers;
        context.world.insert_resource(watch);
    }

    /// One tick of one stint. Returns whether it is over.
    fn step_stint(
        &mut self,
        peer: PeerId,
        shop: usize,
        stint: &mut Stint,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.town.till;
        if let Some(customer) = &mut stint.customer {
            let Some(is_there) = self.town.customer_is_there(customer.id) else {
                // Something frightened them.
                stint.said = format!("{} ran off.", customer.name);
                stint.customer = None;
                stint.next_s = rules.between_s.max(0.0);
                return false;
            };
            if !is_there {
                return false;
            }
            if customer.order.waited_s == 0.0 {
                stint.said = self.asks_for(customer);
            }
            let before = customer.order.mood(&rules);
            customer.order.waited_s += dt;
            let mood = customer.order.mood(&rules);
            if mood != before && mood == Mood::Leaving {
                stint.said = format!("{} Hurry up, please!", self.asks_for(customer));
            }
            if mood == Mood::Gone {
                stint.said = format!("{}: I have no time for this.", customer.name);
                self.town.customer_goes(customer.id, None);
                stint.customer = None;
                stint.next_s = rules.between_s.max(0.0);
            }
            return false;
        }
        stint.next_s -= dt;
        if stint.next_s > 0.0 {
            return false;
        }
        if stint.came >= stint.of {
            self.end_stint(peer, shop, stint, context);
            return true;
        }
        let mut rng = SeededRng::new(stint.seed).fork(u64::from(stint.came));
        let id = rng.next_u64();
        let things: Vec<String> = self
            .town
            .shops
            .get(shop)
            .map(|unit| {
                unit.shop
                    .stock
                    .iter()
                    .map(|stock| stock.item.clone())
                    .collect()
            })
            .unwrap_or_default();
        let Some(order) = Order::of(&things, id, &rules) else {
            return true;
        };
        if self
            .town
            .customer_comes(shop, id, &self.ground, context.world)
        {
            stint.came += 1;
            stint.customer = Some(Customer {
                id,
                name: given(&identity(id)).to_owned(),
                order,
            });
        } else {
            // Others who look round stand where they would.
            stint.next_s = rules.between_s.max(0.5);
        }
        false
    }

    /// What a customer says they want.
    fn asks_for(&self, customer: &Customer) -> String {
        let wants: Vec<String> = customer
            .order
            .wants
            .iter()
            .filter(|(_, count, lie)| lie < count)
            .map(|(thing, count, lie)| {
                let name = self.name_of(thing);
                match count - lie {
                    1 => name.to_owned(),
                    left => format!("{name} x{left}"),
                }
            })
            .collect();
        format!("{}: {}, please.", customer.name, listed(&wants))
    }

    /// The end of a stint: the keeper thanks a player and remembers them.
    fn end_stint(
        &mut self,
        peer: PeerId,
        shop: usize,
        stint: &mut Stint,
        context: &mut ServerContext<'_>,
    ) {
        let earned = money_text(stint.earned_cents);
        let is_well_done = f64::from(stint.served) >= f64::from(stint.of) * WELL_DONE_SHARE;
        stint.said = if is_well_done {
            format!("Well done! You have made {earned}. Come back any time.")
        } else {
            format!("That was a hard one. You have made {earned}.")
        };
        let keeper = self
            .town
            .shops
            .get(shop)
            .map(super::ShopUnit::keeper_number);
        if let (true, Some(keeper), Some(player)) =
            (is_well_done, keeper, self.players.get_mut(&peer))
        {
            player.regard.note(keeper, Deed::Served, &self.town.regard);
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player served {} of {} customers for {earned}",
                stint.served, stint.of
            ),
        );
    }

    /// Acts on a line chosen by a player who serves customers.
    pub(super) fn choose_at_till(&mut self, peer: PeerId, line: usize) {
        let rules = self.town.till;
        let Some(Panel::Till { shop, stint }) = self.players.get(&peer).map(|it| &it.panel) else {
            return;
        };
        let (shop, mut stint) = (*shop, stint.clone());
        let Some(customer) = &mut stint.customer else {
            return;
        };
        if self.town.customer_is_there(customer.id) != Some(true) {
            return;
        }
        let Some(thing) = customer.order.reach.get(line).cloned() else {
            return;
        };
        match customer.order.put(&thing, &rules) {
            Put::Right => stint.said = self.asks_for(customer),
            Put::Wrong => {
                stint.said = format!("That is not it. {}", self.asks_for(customer));
            }
            Put::All => {
                let Some(unit) = self.town.shops.get(shop) else {
                    return;
                };
                let price_of = |thing: &String| {
                    let mut stock = unit.shop.stock.iter();
                    let stock = stock.find(|stock| stock.item == *thing);
                    stock.map_or(0, |stock| stock.price_cents)
                };
                let wants = customer.order.wants.iter();
                let sold: i64 = wants
                    .map(|(thing, count, _)| price_of(thing) * i64::from(*count))
                    .sum();
                let bought = if unit.shop.kind == ShopKind::Cafe {
                    Bought::Cup
                } else {
                    Bought::Bag
                };
                let (cents, tip) = rules.pays_cents(sold, customer.order.mood(&rules));
                stint.said = if tip > 0 {
                    let tip = money_text(tip);
                    format!("{}: Thank you, and {tip} for you.", customer.name)
                } else {
                    format!("{}: Thank you.", customer.name)
                };
                self.town.customer_goes(customer.id, Some(bought));
                stint.customer = None;
                stint.next_s = rules.between_s.max(0.0);
                stint.served += 1;
                stint.earned_cents += cents;
                if let Some(player) = self.players.get_mut(&peer) {
                    let money = &mut player.inventory.money_cents;
                    *money = money.saturating_add(cents);
                }
            }
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Till { shop, stint };
        }
    }

    /// The lines of a player who serves customers.
    pub(super) fn till_lines(&self, shop: usize, stint: &Stint) -> Vec<String> {
        let Some(unit) = self.town.shops.get(shop) else {
            return Vec::new();
        };
        let mut lines = vec![
            format!(
                "Serving at {}: customer {} of {}, {} made",
                unit.shop.name,
                stint.came.max(1),
                stint.of,
                money_text(stint.earned_cents)
            ),
            stint.said.clone(),
        ];
        if let Some(customer) = &stint.customer {
            let reach = customer.order.reach.iter().enumerate();
            lines.extend(reach.map(|(at, thing)| format!("{} {}", at + 1, self.name_of(thing))));
        }
        lines.push("0 Stop serving".to_owned());
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn things_are_listed_as_people_say_them() {
        let things = ["Soup", "Bread", "Tea"].map(str::to_owned);
        assert_eq!(listed(&things), "Soup, Bread and Tea");
        assert_eq!(listed(&things[..2]), "Soup and Bread");
        assert_eq!(listed(&things[..1]), "Soup");
        assert_eq!(listed(&[]), "");
    }
}
