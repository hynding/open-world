//! Goods brought to shops: in the morning a truck stands at the kerb, its boxes on the footpath
//! beside it, and the driver takes them in one by one. What is in them goes on the shelves.
//!
//! A player who takes a box in is paid for it at the counter.

use super::buskers::{Music, is_in_building, is_on_road, number_of};
use super::moving::{Moves, Truck};
use super::treats::{BOX_COLOR, BOX_M};
use super::visits::is_clear_way;
use super::work::{roughly, way};
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, KEEPER_REACH_M, Player, REACH_HEIGHT_M, ShopUnit, Stage,
    Town, VANISH_BEYOND_M, apart, offset,
};
use crate::play::server::PlayServer;
use crate::play::server::damage::solid::{LARGEST_REACH_M, is_by_large};
use crate::play::server::offered::Sight;
use crate::{ServerContext, spawn_replicated};
use ow_agents::Deed;
use ow_destruction::Material;
use ow_economy::DeliveryRules;
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape};
use ow_sound::NoiseKind;
use ow_vehicles::BOX_TRUCK_PAINTS;
use std::collections::BTreeSet;

/// The item a player carries who takes a box in.
pub(in crate::play::server) const GOODS: &str = "goods-box";
/// How far from the middle of the truck towards its back the boxes stand, in metres, the first
/// that has room, how far out from it, and how far beyond them the driver does.
const AT_THE_BACK_M: [f64; 5] = [2.6, 1.2, -0.2, -1.6, -3.0];
const BESIDE_M: f64 = 1.75;
const DRIVER_BEYOND_M: f64 = 0.75;
/// How far from anything large they keep, in metres.
const OFF_LARGE_M: f64 = 0.35;
/// How far inside the door they put a box down, and how far to the side of it, in metres.
const INSIDE_M: f64 = 1.0;
const ASIDE_M: f64 = 0.55;
/// How near the boxes a player takes one up, in metres.
const REACH_M: f64 = 1.7;
/// Where the boxes stand beside each other and on each other: along the truck and up, in boxes.
const PILE: [(f64, f64); 6] = [
    (0.0, 0.0),
    (1.1, 0.0),
    (2.2, 0.0),
    (0.5, 1.0),
    (1.6, 1.0),
    (1.05, 2.0),
];
/// How many boxes each of those stands for.
const EACH_IS: u32 = 3;
/// For how long a player is told what they got, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// Mixed into the number of a shop for who brings its goods.
const DRIVER_SALT: u64 = 0x6472_6976;

/// What there is of it, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DeliveryWatch {
    /// Where the boxes stand that are taken into shops now, and how many are left of each.
    pub boxes: Vec<(Geodetic, u32)>,
    /// Where the counters are they go to.
    pub counters: Vec<Geodetic>,
    /// How many trucks have come.
    pub came: u32,
    /// How many boxes drivers have taken in, and how many players have.
    pub brought: u32,
    /// How many boxes players have taken in.
    pub helped: u32,
}

/// Goods for one shop.
struct Delivery {
    shop: u64,
    tile: TileId,
    /// Where the boxes stand, which way the truck goes that they stand beside, as a compass
    /// direction in radians.
    pile: (Geodetic, f64),
    truck: Truck,
    boxes: Vec<Entity>,
    /// How many are still to be taken in.
    left: u32,
    driver: u64,
}

/// The goods that are brought to shops near the players.
#[derive(Default)]
pub(in crate::play::server) struct Deliveries {
    pub(in crate::play::server) rules: DeliveryRules,
    now: Vec<Delivery>,
    /// The shops that were near a player at the last look.
    looked_at: BTreeSet<u64>,
    /// The shops boxes were put down in since.
    pub(super) brought: Vec<u64>,
    pub(super) watch: DeliveryWatch,
}

impl Delivery {
    fn counter<'a>(&self, shops: &'a [ShopUnit]) -> Option<&'a ShopUnit> {
        shops.iter().find(|unit| number_of(unit) == self.shop)
    }

    /// Shows as many boxes as there are left.
    fn pile_up(&mut self, world: &mut ow_entity::World) {
        let wanted = (self.left.div_ceil(EACH_IS) as usize).min(PILE.len());
        while self.boxes.len() > wanted {
            if let Some(entity) = self.boxes.pop() {
                world.despawn(entity);
            }
        }
        let (at, heading_rad) = self.pile;
        for (along, up) in PILE.iter().take(wanted).skip(self.boxes.len()) {
            let along_m = -along * f64::from(BOX_M.x);
            let (east, north) = (heading_rad.sin() * along_m, heading_rad.cos() * along_m);
            let up_m = (up + 0.5) * f64::from(BOX_M.y);
            let place = offset(&LocalFrame::at(at), east, north, at.height_m + up_m);
            let look = Appearance::Primitive {
                shape: PrimitiveShape::Prop(Prop::Carton),
                size: BOX_M,
                color: BOX_COLOR,
            };
            // Its long side along the truck.
            let faces_rad = heading_rad + std::f64::consts::FRAC_PI_2;
            let place = PlayServer::person_transform(place, faces_rad);
            self.boxes.push(spawn_replicated(world, place, look).0);
        }
    }
}

/// Where the boxes stand beside a truck on the side of a shop's door, `back_m` metres behind its
/// middle, and where the driver does.
fn beside(truck: &Truck, door: Geodetic, back_m: f64) -> (Geodetic, Geodetic) {
    let frame = LocalFrame::at(truck.place);
    let (sin, cos) = truck.heading_rad.sin_cos();
    let to = frame.to_local(door.to_ecef());
    // To the right of the truck or to its left.
    let side = 1.0_f64.copysign(to.x * cos + to.z * sin);
    let at = |out_m: f64| {
        let (right_m, ahead_m) = (side * out_m, -back_m);
        let (east, north) = (sin * ahead_m + cos * right_m, cos * ahead_m - sin * right_m);
        offset(&frame, east, north, truck.place.height_m)
    };
    (at(BESIDE_M), at(BESIDE_M + DRIVER_BEYOND_M))
}

/// Where a box is put down inside a shop's door.
fn inside_of(unit: &ShopUnit) -> Geodetic {
    let (sin, cos) = unit.inward_rad.sin_cos();
    let (east, north) = (
        sin * INSIDE_M + cos * ASIDE_M,
        cos * INSIDE_M - sin * ASIDE_M,
    );
    offset(&LocalFrame::at(unit.door), east, north, unit.door.height_m)
}

impl Town {
    /// Whether trucks come to shops at such an hour of local time, counted from 1 January 1970.
    pub(in crate::play::server) fn goods_come(&self, local_hours: f64) -> bool {
        let rules = &self.deliveries.rules;
        let hours = rules.from_hour..rules.until_hour - rules.stands_h();
        rules.enabled >= 0.5 && rules.share > 0.0 && hours.contains(&local_hours.rem_euclid(24.0))
    }

    /// The trucks that stand before shops: where, which way as a compass direction in radians,
    /// and half their width and half their length, in metres.
    pub(in crate::play::server) fn goods_trucks(
        &self,
    ) -> impl Iterator<Item = (Geodetic, f64, (f64, f64))> + '_ {
        let trucks = self.deliveries.now.iter().map(|delivery| &delivery.truck);
        trucks.map(|truck| (truck.place, truck.heading_rad, truck.half_m()))
    }

    /// The shops near `players` that a truck may come to now without being seen to.
    fn next_to_have_goods(&mut self, (day, hour): (u64, f64), players: &[DVec3]) -> Vec<usize> {
        let rules = self.deliveries.rules;
        let mut near = BTreeSet::new();
        let mut found: Vec<usize> = Vec::new();
        for (index, unit) in self.shops.iter().enumerate() {
            let door = unit.door.to_ecef();
            let away_m = (players.iter().map(|eye| eye.distance(door))).fold(f64::MAX, f64::min);
            if away_m > APPEAR_WITHIN_M || !unit.is_indoors() {
                continue;
            }
            let shop = number_of(unit);
            near.insert(shop);
            let is_seen = self.deliveries.looked_at.contains(&shop) && away_m < INDOORS_BEYOND_M;
            let is_apart = (self.deliveries.now.iter())
                .all(|other| other.pile.0.to_ecef().distance(door) > rules.apart_m);
            if !is_seen
                && is_apart
                && unit.is_set_up()
                && unit.stage == Stage::Trading
                && rules.is_there(shop, unit.shop.kind, (day, hour))
            {
                found.push(index);
            }
        }
        self.deliveries.looked_at = near;
        found
    }
}

impl PlayServer {
    /// Has trucks come to shops near `players` at their hour, and go again once nobody sees it.
    pub(super) fn set_deliveries_out(
        &mut self,
        hour: f64,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.town.deliveries.rules;
        let day = self.town.today.max(0) as u64;
        // It may pour on one street and not on another.
        let skies = self.skies();
        let comes_at = |at: DVec3| skies.at(at).outdoor_share() >= rules.weather;
        for mut delivery in std::mem::take(&mut self.town.deliveries.now) {
            let at = delivery.pile.0.to_ecef();
            let away_m = (players.iter().map(|eye| eye.distance(at))).fold(f64::MAX, f64::min);
            let unit = delivery.counter(&self.town.shops);
            let is_on = comes_at(at)
                && unit
                    .is_some_and(|unit| rules.is_there(delivery.shop, unit.shop.kind, (day, hour)));
            let is_gone = unit.is_none()
                || !self.town.settled.contains(&delivery.tile)
                || away_m > VANISH_BEYOND_M;
            if is_gone || (!is_on && away_m > INDOORS_BEYOND_M) {
                let physics = context.ports.physics.as_mut();
                delivery.truck.clear(physics, context.world);
                for entity in delivery.boxes.drain(..) {
                    context.world.despawn(entity);
                }
                let mut people = self.town.people.iter_mut();
                if let Some(driver) = people.find(|person| person.id == delivery.driver) {
                    driver.puts_down(context.world);
                    driver.music = Some(Music::Leaves);
                }
            } else {
                self.town.deliveries.now.push(delivery);
            }
        }
        for index in self.town.next_to_have_goods((day, hour), players) {
            let door = self.town.shops.get(index).map(|unit| unit.door.to_ecef());
            if door.is_some_and(comes_at) && self.begin_a_delivery(index, players, context) {
                break;
            }
        }
        let now = &self.town.deliveries.now;
        let watch = &mut self.town.deliveries.watch;
        watch.boxes = now.iter().map(|it| (it.pile.0, it.left)).collect();
        watch.counters = now
            .iter()
            .filter_map(|it| Some(it.counter(&self.town.shops)?.counter))
            .collect();
        context.world.insert_resource(watch.clone());
    }

    /// Has a truck stand before a shop with its driver at work, if there is room for it. Returns
    /// whether there was.
    fn begin_a_delivery(
        &mut self,
        index: usize,
        players: &[DVec3],
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(unit) = self.town.shops.get(index) else {
            return false;
        };
        let door = unit.door;
        if Self::is_ceded(&self.ceded, door.to_ecef()) {
            return false;
        }
        let (shop, tile, inside) = (number_of(unit), unit.tile, inside_of(unit));
        if self.kerb.room_of(tile).is_none() {
            // It is not known yet where cars can stand: another look will tell.
            self.town.deliveries.looked_at.remove(&shop);
            return false;
        }
        let Some(found) = self.kerb_near(tile, door.to_ecef(), true) else {
            return false;
        };
        let mut truck = Truck::at(found, &self.car_rules);
        // Farther to its front where something large stands at its back.
        let free = AT_THE_BACK_M.iter().find_map(|back_m| {
            let (pile, gate) = beside(&truck, door, *back_m);
            let is_free = [pile, gate].into_iter().all(|at| {
                let mut near = self.ground.worked_near(at, LARGEST_REACH_M);
                !near.any(|worked| is_by_large(&worked.posts, at, OFF_LARGE_M))
            });
            is_free.then_some((pile, gate))
        });
        let Some((mut pile, mut gate)) = free else {
            return false;
        };
        for at in [&mut pile, &mut gate] {
            let height = (self.ground).surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
            let Some(height_m) = height else {
                return false;
            };
            at.height_m = height_m;
        }
        let before = {
            let (sin, cos) = unit.inward_rad.sin_cos();
            offset(&LocalFrame::at(door), -sin * 1.2, -cos * 1.2, door.height_m)
        };
        let id = SeededRng::new(shop ^ DRIVER_SALT).next_u64();
        let stretches = &self.town.stretches;
        let is_fit = self.town.is_clear_of_cars(truck.place, truck.heading_rad)
            && !is_on_road(stretches, pile)
            && !is_in_building(&self.ground, pile)
            && is_in_building(&self.ground, inside)
            && is_clear_way(stretches, &self.ground, gate, before)
            && !self.town.people.iter().any(|person| person.id == id)
            && (players.iter()).all(|eye| eye.distance(pile.to_ecef()) > REACH_M);
        if !is_fit {
            return false;
        }
        let paint = (shop >> 9) as usize % BOX_TRUCK_PAINTS.len();
        truck.stand(BOX_TRUCK_PAINTS[paint], context);
        let heading_rad = truck.heading_rad;
        let to = LocalFrame::at(gate).to_local(door.to_ecef());
        let mut person = (self.town).someone_at(id, gate, to.x.atan2(-to.z), context.world);
        person.at_market = true;
        person.music = Some(Music::Moves(Moves::into_shop(shop, inside, gate)));
        self.town.people.push(person);
        let mut delivery = Delivery {
            shop,
            tile,
            pile: (pile, heading_rad),
            truck,
            boxes: Vec::new(),
            left: self.town.deliveries.rules.boxes.max(1.0) as u32,
            driver: id,
        };
        delivery.pile_up(context.world);
        self.town.deliveries.now.push(delivery);
        self.town.deliveries.watch.came += 1;
        let (latitude_deg, longitude_deg) = (pile.latitude_deg(), pile.longitude_deg());
        let line = format!("goods are brought to a shop at {latitude_deg:.6}, {longitude_deg:.6}");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }

    /// Puts what drivers have taken in since on the shelves.
    pub(super) fn take_goods_in(&mut self, context: &mut ServerContext<'_>) {
        for shop in std::mem::take(&mut self.town.deliveries.brought) {
            self.town.deliveries.watch.brought += 1;
            self.town.shelve(shop);
            let mut now = self.town.deliveries.now.iter_mut();
            if let Some(delivery) = now.find(|delivery| delivery.shop == shop) {
                delivery.left = delivery.left.saturating_sub(1);
                delivery.pile_up(context.world);
                if delivery.left > 0 {
                    // The driver is back for the next.
                    let at = delivery.pile.0.to_ecef();
                    self.noise.make(NoiseKind::BoxUp, at, 0.0);
                }
            }
        }
        for delivery in &self.town.deliveries.now {
            let mut people = self.town.people.iter_mut();
            if delivery.left == 0
                && let Some(driver) = people.find(|person| person.id == delivery.driver)
            {
                driver.is_done_bringing(context.world);
            }
        }
    }

    /// The boxes a player with their hands free stands by.
    pub(super) fn goods_by(&self, player: &Player) -> Option<usize> {
        if player.inventory.count(GOODS) > 0 {
            return None;
        }
        self.town.deliveries.now.iter().position(|delivery| {
            let (away_m, up_m) = apart(player.place, delivery.pile.0);
            delivery.left > 0 && away_m < REACH_M && up_m.abs() < REACH_HEIGHT_M
        })
    }

    /// What a player has with them that is theirs to keep: not a box that is for a shop, nor
    /// what they have off its shelves and have not paid for, which nobody takes along out of the
    /// world.
    pub(in crate::play::server) fn own_belongings(player: &Player) -> Vec<(String, u32)> {
        let mut all = player.own_inventory().everything();
        for (item, count) in &mut all {
            *count -= Self::unpaid_in_bag(player, item).min(*count);
        }
        all.retain(|(item, count)| item != GOODS && *count > 0);
        all
    }

    /// Whoever goes out of the world with a box in their arms leaves it with the others, if
    /// those still stand before the shop.
    pub(in crate::play::server) fn leaves_goods(
        &mut self,
        player: &mut Player,
        world: &mut ow_entity::World,
    ) {
        let count = player.inventory.count(GOODS);
        if count == 0 || player.inventory.remove(GOODS, count).is_err() {
            return;
        }
        let shop = player.brings_goods_to.take();
        let mut now = self.town.deliveries.now.iter_mut();
        if let Some(delivery) = now.find(|delivery| Some(delivery.shop) == shop) {
            delivery.left += count;
            delivery.pile_up(world);
        }
    }

    /// The shop a player with a box stands in that it is for.
    fn goods_due(&self, player: &Player) -> Option<usize> {
        let shop = player.brings_goods_to?;
        if player.inventory.count(GOODS) == 0 {
            return None;
        }
        let keeper = self.town.keeper_near(player.place, KEEPER_REACH_M)?;
        (number_of(self.town.shops.get(keeper)?) == shop).then_some(keeper)
    }

    /// What a player is told who could take up a box or hand one over.
    pub(super) fn goods_prompt(&self, player: &Player) -> Option<String> {
        if let Some(keeper) = self.goods_due(player) {
            let name = &self.town.shops.get(keeper)?.shop.name;
            return Some(format!("Press E to hand over the box at {name}"));
        }
        let delivery = self.town.deliveries.now.get(self.goods_by(player)?)?;
        let name = &delivery.counter(&self.town.shops)?.shop.name;
        Some(format!("Press E to take a box in to {name}"))
    }

    /// Where a player with a box has to take it.
    pub(in crate::play::server) fn goods_way_prompt(&self, player: &Player) -> Option<String> {
        let shop = player.brings_goods_to?;
        if player.inventory.count(GOODS) == 0 {
            return None;
        }
        let mut shops = self.town.shops.iter();
        let unit = shops.find(|unit| number_of(unit) == shop)?;
        let (far_m, direction) = way(player.place, unit.door);
        let name = &unit.shop.name;
        Some(format!("Box for {name}: {} {direction}", roughly(far_m)))
    }

    /// What those words are about.
    pub(super) fn goods_sight(&self, player: &Player) -> Option<Sight> {
        if self.goods_due(player).is_some() {
            return None;
        }
        let delivery = self.town.deliveries.now.get(self.goods_by(player)?)?;
        Some(Sight::Entity(*delivery.boxes.last()?))
    }

    /// Has a player take up a box, or hand it over. Returns whether they did either.
    pub(super) fn use_goods(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let now = context.clock.simulated_seconds();
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(keeper) = self.goods_due(player) {
            let cents = self.town.deliveries.rules.pays_cents();
            let Some(unit) = self.town.shops.get(keeper) else {
                return false;
            };
            let (shop, number) = (number_of(unit), unit.keeper_number());
            let who = super::given(&unit.keeper).to_owned();
            let Some(player) = self.players.get_mut(&peer) else {
                return false;
            };
            if player.inventory.remove(GOODS, 1).is_err() {
                return false;
            }
            player.brings_goods_to = None;
            player.inventory.money_cents = player.inventory.money_cents.saturating_add(cents);
            let paid = money_text(cents);
            let words = format!("{who}: Thank you for bringing that in. Here is {paid}.");
            player.said = Some((words, now + TOLD_FOR_S));
            let at = player.place.to_ecef();
            self.note_deed(peer, number, Deed::Served);
            self.town.shelve(shop);
            self.town.deliveries.watch.helped += 1;
            let kind = NoiseKind::Struck(Material::Wood, Material::Concrete);
            self.noise.make(kind, at, super::moving::BOX_DOWN_J);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player brings a box of goods in and is paid {paid}"),
            );
            return true;
        }
        let Some(index) = self.goods_by(player) else {
            return false;
        };
        let Some(delivery) = self.town.deliveries.now.get_mut(index) else {
            return false;
        };
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if (player.inventory.add(GOODS, 1, &self.town.catalogue)).is_err() {
            player.said = Some(("You carry too much already.".to_owned(), now + TOLD_FOR_S));
            return true;
        }
        player.brings_goods_to = Some(delivery.shop);
        delivery.left -= 1;
        delivery.pile_up(context.world);
        let at = delivery.pile.0.to_ecef();
        self.noise.make(NoiseKind::BoxUp, at, 0.0);
        true
    }
}

impl Town {
    /// Puts what is in a box on the shelves of the shop of a number.
    fn shelve(&mut self, shop: u64) {
        let (economy, packs) = (
            self.economy,
            self.deliveries.rules.packs_in_box.max(0.0) as u32,
        );
        let mut shops = self.shops.iter_mut();
        if let Some(unit) = shops.find(|unit| number_of(unit) == shop) {
            unit.shop.takes_box(packs, &economy);
            self.goods.brought.push(shop);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pile_shows_what_is_left_and_stands_on_itself() {
        for (number, (along, up)) in PILE.iter().enumerate() {
            let carries = |(other, under): &(f64, f64)| {
                (*under - (up - 1.0)).abs() < 0.1 && (other - along).abs() < 0.7
            };
            assert!(*up < 0.5 || PILE[..number].iter().any(carries), "{number}");
        }
        let all = DeliveryRules::default().boxes as u32;
        assert!(all.div_ceil(EACH_IS) as usize <= PILE.len());
    }
}
