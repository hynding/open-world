//! Orders a player takes from a shop to people's houses. Somebody comes out of each house when
//! the player is near with what they ordered, takes it at the door and goes in again.
//!
//! Friends of whoever took the orders help to bring them. The round is that player's: the bags
//! are counted among their things, whichever of them carries one, and what is paid is shared.

use super::buskers::Music;
use super::homes::Home;
use super::missions::WorkTold;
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
use ow_sound::NoiseKind;

/// What the catalogue calls the bag an order is in.
pub(in crate::play::server) const ORDER: &str = "order";
/// How near whoever ordered it, or their door, an order is handed over, in metres.
const HANDS_OVER_WITHIN_M: f64 = 3.0;
/// How far above or below its door that may be, in metres: many doors have steps.
const UP_OR_DOWN_M: f64 = 6.0;
/// How much farther off than they come out for them a player is when people go in again, as a
/// multiple.
const GOES_IN_BEYOND_TIMES: f64 = 1.5;
/// How near whoever takes orders round a friend is to help with them, in metres.
const HELPS_WITHIN_M: f64 = 60.0;
/// How long a player is told what somebody said, in seconds.
const TOLD_FOR_S: f64 = 6.0;

/// An order, and for whom whoever it is for has come out.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Order {
    kept: KeptOrder,
    /// Who they are waiting for at their door.
    out_for: Option<PeerId>,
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
                    out_for: None,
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
    /// Whose orders a player brings, their own or those of a friend they help, and that player.
    fn round_owner<'a>(&'a self, peer: PeerId, player: &'a Player) -> Option<(PeerId, &'a Player)> {
        let owner = player.helps.unwrap_or(peer);
        let player = match player.helps {
            Some(friend) => self.players.get(&friend)?,
            None => player,
        };
        Self::has_orders(player).then_some((owner, player))
    }

    /// Everybody who brings the orders that `owner` took, whoever took them first.
    fn who_brings(&self, owner: PeerId) -> Vec<PeerId> {
        let helpers = self.players.iter();
        let helpers = helpers.filter(|(_, player)| player.helps == Some(owner));
        std::iter::once(owner)
            .chain(helpers.map(|(peer, _)| *peer))
            .collect()
    }

    /// The friends of a player who are near enough to help them take orders round.
    fn helpers_near(&self, peer: PeerId) -> Vec<PeerId> {
        let Some(owner) = self.players.get(&peer) else {
            return Vec::new();
        };
        let friends = self.friends.of(peer).iter().filter(|(friend, _)| {
            self.players.get(friend).is_some_and(|it| {
                let is_free = it.work.round.is_none() && it.helps.is_none();
                is_free
                    && it.world_known
                    && it.character.is_alive()
                    && apart(it.place, owner.place).0 <= HELPS_WITHIN_M
            })
        });
        friends.map(|(friend, _)| *friend).collect()
    }

    /// Has friends who are near whoever takes orders round help with them, and lets go those
    /// for whom there is nothing left to bring.
    fn gather_helpers(&mut self, now: f64) {
        let mut done = Vec::new();
        let mut come = Vec::new();
        for (peer, player) in &self.players {
            if let Some(owner) = player.helps {
                let has_some = (self.players.get(&owner)).is_some_and(Self::has_orders);
                if !has_some || !self.friends.are(*peer, owner) {
                    done.push(*peer);
                }
            } else if Self::has_orders(player) {
                let near = self.helpers_near(*peer);
                come.extend(near.into_iter().map(|helper| (helper, *peer)));
            }
        }
        for peer in done {
            if let Some(player) = self.players.get_mut(&peer) {
                player.helps = None;
            }
        }
        for (helper, owner) in come {
            let name = self.friends.name(helper, owner).to_owned();
            if let Some(player) = self.players.get_mut(&helper) {
                player.helps = Some(owner);
                let words = format!("You help {name} bring orders, and share what is paid.");
                player.said = Some((words, now + TOLD_FOR_S));
            }
        }
    }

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
        // As many for each who helps.
        let orders = rules.orders_at_once(is_friend) * (1 + self.helpers_near(peer).len());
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
                out_for: None,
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
        for order in &round.orders {
            if let Some(by) = order.out_for {
                self.town.goes_in_from_door(order.kept.house, by);
            }
        }
    }

    /// One tick of those who take orders round: people come out for them and go in again.
    pub(super) fn step_rounds(&mut self, context: &mut ServerContext<'_>) {
        let within_m = self.town.rounds.comes_out_within_m.max(0.0);
        self.gather_helpers(context.clock.simulated_seconds());
        let mut watch = RoundWatch::default();
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            let places: Vec<(PeerId, Geodetic)> = (self.who_brings(peer).into_iter())
                .filter_map(|one| Some((one, self.players.get(&one)?.place)))
                .collect();
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let has_bags = Self::has_orders(player);
            let Some(mut round) = player.work.round.take() else {
                continue;
            };
            for order in &mut round.orders {
                let house = order.kept.house;
                let far = |place: Geodetic| apart(place, door_of(&order.kept)).0;
                let nearest = (places.iter())
                    .map(|(one, place)| (*one, far(*place)))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                watch.doors.push(door_of(&order.kept));
                if let Some(by) = order.out_for {
                    let far_m = (places.iter())
                        .find(|(one, _)| *one == by)
                        .map_or(f64::INFINITY, |(_, place)| far(*place));
                    let is_there = self
                        .town
                        .people
                        .iter()
                        .any(|person| person.id == house && person.is_with(by));
                    if !is_there {
                        order.out_for = None;
                    } else if !has_bags || far_m > within_m * GOES_IN_BEYOND_TIMES {
                        self.town.goes_in_from_door(house, by);
                        order.out_for = None;
                    }
                } else if let Some((by, far_m)) = nearest
                    && has_bags
                    && far_m <= within_m
                    && self.comes_to_door(by, &order.kept, context)
                {
                    order.out_for = Some(by);
                }
                watch.waiting += usize::from(order.out_for.is_some());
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
    fn order_in_reach(&self, peer: PeerId, player: &Player) -> Option<(usize, &Order)> {
        let (owner, _) = self.round_owner(peer, player)?;
        let orders = &self.players.get(&owner)?.work.round.as_ref()?.orders;
        let away_m = |order: &Order| {
            let theirs = self.town.people.iter().find(|person| {
                order.out_for.is_some()
                    && person.id == order.kept.house
                    && !person.composure.is_down()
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
            .and_then(|(index, _)| Some((index, orders.get(index)?)))
    }

    /// What the use control does for a player who stands at a door with an order for it.
    pub(super) fn order_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let (_, order) = self.order_in_reach(peer, player)?;
        let name = name_at(order.kept.house);
        Some(if order.out_for.is_some() {
            format!("Press E to hand {name} the order")
        } else {
            format!("Press E to leave the order of {name} at the door")
        })
    }

    /// The way to the next door for a player who takes orders round.
    pub(in crate::play::server) fn round_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        let (_, owner) = self.round_owner(peer, player)?;
        let round = owner.work.round.as_ref()?;
        let (order, far_m, direction) = round.nearest(player.place)?;
        let name = name_at(order.house);
        Some(format!("Order for {name}: {} {direction}", roughly(far_m)))
    }

    /// What a player who takes orders round is told there is to do.
    pub(super) fn round_told(&self, peer: PeerId, player: &Player) -> Option<WorkTold> {
        let (_, owner) = self.round_owner(peer, player)?;
        let round = owner.work.round.as_ref()?;
        let (order, ..) = round.nearest(player.place)?;
        Some(WorkTold {
            title: match round.orders.len() {
                1 => "The last order to bring".to_owned(),
                left => format!("{left} orders to bring"),
            },
            text: self.round_prompt(peer, player)?,
            at: Some(door_of(order)),
        })
    }

    /// Hands over the order for the door a player stands at. Returns whether there was one.
    pub(super) fn hand_over_order(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let now = context.clock.simulated_seconds();
        let found = self.players.get(&peer).and_then(|player| {
            let (owner, _) = self.round_owner(peer, player)?;
            Some((owner, self.order_in_reach(peer, player)?.0))
        });
        let Some((owner, index)) = found else {
            return false;
        };
        let all = self.who_brings(owner);
        let rules = self.town.rounds;
        let Some(player) = self.players.get_mut(&owner) else {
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
        // Whoever brings it has what cannot be shared out evenly.
        let share_cents = given_cents / all.len() as i64;
        let own_cents = given_cents - share_cents * (all.len() as i64 - 1);
        let (left, keeper) = (round.orders.len(), round.keeper);
        let paid = money_text(given_cents);
        let name = name_at(order.kept.house);
        let mut words = match (order.out_for, came) {
            (Some(_), Came::Quickly) => format!("{name}: That was quick! Here is {paid}."),
            (Some(_), Came::InTime) => format!("{name}: Thank you. Here is {paid}."),
            (Some(_), Came::Late) => format!("{name}: It is cold by now. Here is {paid}."),
            (None, _) => format!("You left it at the door, and {paid} came by phone."),
        };
        if left == 0 {
            words.push_str(" That was the last order.");
            player.work.round = None;
        }
        // Whoever brings the last one in time is remembered at the shop.
        if left == 0 && came != Came::Late {
            for one in &all {
                if let Some(player) = self.players.get_mut(one) {
                    player.regard.note(keeper, Deed::Served, &self.town.regard);
                }
            }
        }
        if let Some(by) = order.out_for {
            if let Some(player) = self.players.get_mut(&peer) {
                player
                    .regard
                    .note(order.kept.house, Deed::Talked, &self.town.regard);
            }
            self.town.goes_in_from_door(order.kept.house, by);
        }
        if let Some(player) = self.players.get(&peer) {
            let door = player.place.to_ecef();
            self.noise.make(NoiseKind::DoorBell, door, 0.0);
        }
        for one in &all {
            let cents = if *one == peer { own_cents } else { share_cents };
            let told = if *one == peer {
                words.clone()
            } else {
                let share = money_text(cents);
                let bringer = self.friends.name(*one, peer);
                format!("{bringer} brought an order. Your share is {share}.")
            };
            if let Some(player) = self.players.get_mut(one) {
                player.inventory.money_cents = player.inventory.money_cents.saturating_add(cents);
                player.said = Some((told, now + TOLD_FOR_S));
            }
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
