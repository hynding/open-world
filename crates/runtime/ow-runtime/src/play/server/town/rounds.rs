//! Orders a player takes from a shop to people's houses. Somebody comes out of each house when
//! the player is near with what they ordered, takes it at the door and goes in again.

use super::buskers::Music;
use super::homes::Home;
use super::work::{roughly, way};
use super::{Town, apart, given};
use crate::ServerContext;
use crate::play::server::{PlayServer, Player};
use ow_agents::{Deed, Stance, identity};
use ow_economy::Came;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::hypot;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{KeptOrder, KeptRound};

/// What the catalogue calls the bag an order is in.
const ORDER: &str = "order";
/// How near whoever ordered it, or their door, an order is handed over, in metres.
const HANDS_OVER_WITHIN_M: f64 = 3.0;
/// How far above or below its door that may be, in metres: many doors have steps.
const UP_OR_DOWN_M: f64 = 6.0;
/// How much farther off than they come out for them a player is when people go in again, as a
/// multiple.
const GOES_IN_BEYOND_TIMES: f64 = 1.5;
/// How long a player is told what somebody said, in seconds.
const TOLD_FOR_S: f64 = 6.0;

/// An order, and whether whoever it is for has come out for it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Order {
    kept: KeptOrder,
    is_out: bool,
}

/// The orders a player takes round.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Round {
    shop: String,
    keeper: u64,
    orders: Vec<Order>,
    of: u8,
    /// The second of play it began.
    since_s: f64,
}

/// What has come of taking orders round, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoundWatch {
    /// The front doors players still have orders for.
    pub doors: Vec<Geodetic>,
    /// How many people stand at their doors for one.
    pub waiting: usize,
}

fn door_of(order: &KeptOrder) -> Geodetic {
    Geodetic::new(order.latitude_rad, order.longitude_rad, order.height_m)
}

fn gate_of(order: &KeptOrder) -> Geodetic {
    Geodetic::new(
        order.gate_latitude_rad,
        order.gate_longitude_rad,
        order.height_m,
    )
}

/// What whoever lives in a house is called.
fn name_at(house: u64) -> String {
    given(&identity(house)).to_owned()
}

impl Round {
    /// The round as it is kept, `now` being the second of play.
    pub(super) fn kept(&self, now: f64) -> KeptRound {
        KeptRound {
            shop: self.shop.clone(),
            keeper: self.keeper,
            orders: self.orders.iter().map(|order| order.kept).collect(),
            of: self.of,
            took_s: (now - self.since_s).max(0.0),
        }
    }

    /// The round that was kept, gone on with at the second `now` of play.
    pub(super) fn taken_up(kept: KeptRound, now: f64) -> Self {
        let orders = kept.orders.into_iter();
        Self {
            shop: kept.shop,
            keeper: kept.keeper,
            orders: orders
                .map(|kept| Order {
                    kept,
                    is_out: false,
                })
                .collect(),
            of: kept.of,
            since_s: now - kept.took_s,
        }
    }

    /// The nearest door there is an order for: which it is, how far it is in metres, and the
    /// way there in words.
    fn nearest(&self, from: Geodetic) -> Option<(&KeptOrder, f64, &'static str)> {
        self.orders
            .iter()
            .map(|order| {
                let (far_m, direction) = way(from, door_of(&order.kept));
                (&order.kept, far_m, direction)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
}

impl Town {
    /// The houses there are round a shop's door, and where each is, in metres east and north
    /// of it. Always in the same order.
    fn houses_round(&self, shop: Geodetic) -> (Vec<super::homes::House>, Vec<(f64, f64)>) {
        let frame = LocalFrame::at(shop);
        let mut houses: Vec<_> = self.doors.values().flatten().copied().collect();
        houses.sort_unstable_by_key(|house| house.number);
        let places = houses
            .iter()
            .map(|house| {
                let local = frame.to_local(house.home.door().to_ecef());
                (local.x, -local.z)
            })
            .collect();
        (houses, places)
    }

    /// Has whoever stands at the door for an order go in again.
    fn goes_in_from_door(&mut self, house: u64, by: PeerId) {
        let mut people = self.people.iter_mut();
        if let Some(person) = people.find(|person| person.id == house && person.is_with(by)) {
            person.is_done_waiting();
            person.home = person.home.map(|home| home.on_the_way_in());
            person.music = Some(Music::Leaves);
        }
    }
}

impl PlayServer {
    /// Whether a player has the bags of the orders they are to bring.
    fn has_orders(player: &Player) -> bool {
        player.work.round.is_some() && player.inventory.count(ORDER) > 0
    }

    /// Gives a player orders of a shop to take to people's houses. Returns what the keeper
    /// says.
    pub(super) fn send_round(
        &mut self,
        peer: PeerId,
        shop: usize,
        context: &mut ServerContext<'_>,
    ) -> String {
        let now = context.clock.simulated_seconds();
        let rules = self.town.rounds;
        let is_friend = self
            .players
            .get(&peer)
            .is_some_and(|player| self.is_a_regular(player, shop));
        let Some(unit) = self.town.shops.get(shop) else {
            return String::new();
        };
        let (name, keeper, door) = (unit.shop.name.clone(), unit.keeper_number(), unit.door);
        let draw = keeper ^ (now * 1_000.0) as u64;
        let (houses, places) = self.town.houses_round(door);
        let orders = rules.orders_at_once(is_friend);
        let way = rules.way_round(&places, orders, draw);
        if way.is_empty() {
            return "Nobody near here has ordered anything.".to_owned();
        }
        self.end_round(peer);
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let mut round = Vec::new();
        let (mut from, mut far_m) = ((0.0, 0.0), 0.0);
        for index in way {
            // As many as they can carry.
            let bag = player.inventory.add(ORDER, 1, &self.town.catalogue);
            let (Some(house), Some(at)) = (houses.get(index), places.get(index)) else {
                continue;
            };
            if bag.is_err() {
                break;
            }
            let leg_m = hypot(at.0 - from.0, at.1 - from.1);
            far_m += leg_m;
            from = *at;
            let (door, gate) = (house.home.door(), house.home.gate());
            let spare_s = rules.quick_s(0.0) * round.len() as f64;
            round.push(Order {
                kept: KeptOrder {
                    house: house.number,
                    latitude_rad: door.latitude_rad,
                    longitude_rad: door.longitude_rad,
                    height_m: door.height_m,
                    gate_latitude_rad: gate.latitude_rad,
                    gate_longitude_rad: gate.longitude_rad,
                    pays_cents: rules.pays_cents(leg_m),
                    quick_s: rules.quick_s(far_m) + spare_s,
                },
                is_out: false,
            });
        }
        if round.is_empty() {
            return "I have an order to send, but you are carrying too much.".to_owned();
        }
        let of = round.len();
        let said = if of == 1 {
            "One order. Be quick, and there is a tip in it.".to_owned()
        } else {
            format!("{of} orders. Be quick, and there is a tip in each.")
        };
        player.work.round = Some(Round {
            shop: name,
            keeper,
            orders: round,
            of: of as u8,
            since_s: now,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player set out with {of} orders over {far_m:.0} m"),
        );
        said
    }

    /// Takes the orders a player has back. Whoever waits at a door for one goes in.
    pub(super) fn end_round(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let bags = player.inventory.count(ORDER);
        if bags > 0 {
            let _ = player.inventory.remove(ORDER, bags);
        }
        let Some(round) = player.work.round.take() else {
            return;
        };
        for order in round.orders.iter().filter(|order| order.is_out) {
            self.town.goes_in_from_door(order.kept.house, peer);
        }
    }

    /// One tick of those who take orders round: people come out for them and go in again.
    pub(super) fn step_rounds(&mut self, context: &mut ServerContext<'_>) {
        let within_m = self.town.rounds.comes_out_within_m.max(0.0);
        let mut watch = RoundWatch::default();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let (place, has_bags) = (player.place, Self::has_orders(player));
            let Some(mut round) = player.work.round.take() else {
                continue;
            };
            for order in &mut round.orders {
                let house = order.kept.house;
                let far_m = apart(place, door_of(&order.kept)).0;
                watch.doors.push(door_of(&order.kept));
                if order.is_out {
                    let is_there = self
                        .town
                        .people
                        .iter()
                        .any(|person| person.id == house && person.is_with(peer));
                    if !is_there {
                        order.is_out = false;
                    } else if !has_bags || far_m > within_m * GOES_IN_BEYOND_TIMES {
                        self.town.goes_in_from_door(house, peer);
                        order.is_out = false;
                    }
                } else if has_bags && far_m <= within_m {
                    order.is_out = self.comes_to_door(peer, &order.kept, context);
                }
                watch.waiting += usize::from(order.is_out);
            }
            if let Some(player) = self.players.get_mut(&peer) {
                player.work.round = Some(round);
            }
        }
        context.world.insert_resource(watch);
    }

    /// Has whoever ordered something come out of their door for a player who brings it.
    /// Returns whether they did.
    fn comes_to_door(
        &mut self,
        by: PeerId,
        order: &KeptOrder,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let id = order.house;
        let mut door = door_of(order);
        let height = self
            .ground
            .surface_m(door.latitude_rad, door.longitude_rad, door.height_m);
        let is_about = self.town.people.iter().any(|person| person.id == id)
            || self.town.passengers.iter().any(|along| along.is(id));
        let Some(height_m) = height.filter(|_| !is_about) else {
            return false;
        };
        door.height_m = height_m;
        if Self::is_ceded(&self.ceded, door.to_ecef()) {
            return false;
        }
        let gate = gate_of(order);
        let to_street = LocalFrame::at(door).to_local(gate.to_ecef());
        let heading_rad = to_street.x.atan2(-to_street.z);
        let mut person = self.town.someone_at(id, door, heading_rad, context.world);
        person.home = Some(Home::at_door(door, gate));
        person.waits_for_order(by);
        person.show(context.world);
        self.town.people.push(person);
        true
    }

    /// The order a player can hand over where they stand.
    fn order_in_reach(&self, player: &Player) -> Option<usize> {
        if !Self::has_orders(player) {
            return None;
        }
        let orders = &player.work.round.as_ref()?.orders;
        let away_m = |order: &Order| {
            let theirs = self.town.people.iter().find(|person| {
                order.is_out && person.id == order.kept.house && !person.composure.is_down()
            });
            let (at_door_m, up_m) = apart(player.place, door_of(&order.kept));
            let to_them_m = theirs.map_or(f64::MAX, |person| apart(player.place, person.place).0);
            (at_door_m.min(to_them_m), up_m.abs())
        };
        orders
            .iter()
            .enumerate()
            .map(|(index, order)| (index, away_m(order)))
            .filter(|(_, (far_m, up_m))| *far_m <= HANDS_OVER_WITHIN_M && *up_m <= UP_OR_DOWN_M)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(index, _)| index)
    }

    /// What the use control does for a player who stands at a door with an order for it.
    pub(super) fn order_prompt(&self, player: &Player) -> Option<String> {
        let index = self.order_in_reach(player)?;
        let order = player.work.round.as_ref()?.orders.get(index)?;
        let name = name_at(order.kept.house);
        Some(if order.is_out {
            format!("Press E to hand {name} the order")
        } else {
            format!("Press E to leave the order of {name} at the door")
        })
    }

    /// The way to the next door for a player who takes orders round.
    pub(in crate::play::server) fn round_prompt(player: &Player) -> Option<String> {
        if !Self::has_orders(player) {
            return None;
        }
        let round = player.work.round.as_ref()?;
        let (order, far_m, direction) = round.nearest(player.place)?;
        let name = name_at(order.house);
        Some(format!("Order for {name}: {} {direction}", roughly(far_m)))
    }

    /// Hands over the order for the door a player stands at. Returns whether there was one.
    pub(super) fn hand_over_order(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let now = context.clock.simulated_seconds();
        let Some(index) = self
            .players
            .get(&peer)
            .and_then(|player| self.order_in_reach(player))
        else {
            return false;
        };
        let rules = self.town.rounds;
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let Some(round) = &mut player.work.round else {
            return false;
        };
        if player.inventory.remove(ORDER, 1).is_err() {
            return false;
        }
        let order = round.orders.remove(index);
        let came = rules.came(now - round.since_s, order.kept.quick_s);
        let given_cents = rules.gives_cents(order.kept.pays_cents, came);
        player.inventory.money_cents = player.inventory.money_cents.saturating_add(given_cents);
        let (left, keeper) = (round.orders.len(), round.keeper);
        let paid = money_text(given_cents);
        let name = name_at(order.kept.house);
        let mut words = match (order.is_out, came) {
            (true, Came::Quickly) => format!("{name}: That was quick! Here is {paid}."),
            (true, Came::InTime) => format!("{name}: Thank you. Here is {paid}."),
            (true, Came::Late) => format!("{name}: It is cold by now. Here is {paid}."),
            (false, _) => format!("You left it at the door, and {paid} came by phone."),
        };
        if left == 0 {
            words.push_str(" That was the last order.");
            player.work.round = None;
        }
        // Whoever brings the last one in time is remembered at the shop.
        if left == 0 && came != Came::Late {
            player.regard.note(keeper, Deed::Served, &self.town.regard);
        }
        if order.is_out {
            player
                .regard
                .note(order.kept.house, Deed::Talked, &self.town.regard);
            self.town.goes_in_from_door(order.kept.house, peer);
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words, now + TOLD_FOR_S));
        }
        let how = match came {
            Came::Quickly => "quickly",
            Came::InTime => "in time",
            Came::Late => "late",
        };
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player brought an order {how} and was paid {paid}; {left} to go"),
        );
        true
    }

    /// Whether the keeper of a shop knows a player well.
    pub(super) fn is_a_regular(&self, player: &Player, shop: usize) -> bool {
        self.town.shops.get(shop).is_some_and(|unit| {
            player
                .regard
                .stance(unit.keeper_number(), &self.town.regard)
                == Stance::Friend
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_taken_up_again_goes_on_where_it_was() {
        let order = |house, latitude_deg: f64| KeptOrder {
            house,
            latitude_rad: latitude_deg.to_radians(),
            longitude_rad: -2.0,
            quick_s: 90.0,
            ..KeptOrder::default()
        };
        let kept = KeptRound {
            shop: "Palm Kite Cafe".to_owned(),
            keeper: 4,
            orders: vec![order(1, 34.01), order(2, 34.001)],
            of: 3,
            took_s: 60.0,
        };
        let round = Round::taken_up(kept.clone(), 1_000.0);
        assert_eq!(round.kept(1_000.0), kept);
        assert_eq!(round.kept(1_030.0).took_s, 90.0);
        let from = Geodetic::new(34.0_f64.to_radians(), -2.0, 0.0);
        let (nearest, far_m, direction) = round.nearest(from).unwrap();
        assert_eq!((nearest.house, direction), (2, "north"));
        assert!((far_m - 111.0).abs() < 1.0);
    }
}
