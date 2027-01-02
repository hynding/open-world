//! What stands on the shelves of shops: players take it, carry it to the counter and pay, or walk
//! out with it.
//!
//! Nothing here costs anything while nobody is near. Of the shops and halls players come near it
//! is worked out once what stands where, one stand in a tick; what of that is gone is in the
//! record of damage, one bit for each thing, which is what every client draws by and what saves
//! keep. What is knocked over and broken is in `broken`.

mod broken;

pub(in crate::play::server) use broken::{BLOW_REACH_M, Blow, HAND_J};

use super::buskers::number_of;
use super::halls::HallKey;
use super::{NOWHERE, Player, ShopUnit, apart, given};
use crate::ServerContext;
use crate::play::near_tiles::NearTiles;
use crate::play::server::PlayServer;
use crate::play::server::heard_of;
use crate::play::server::offered::Sight;
use ow_agents::{Deed, Offence};
use ow_built::{
    Furniture, Good, RoomThing, ShopStand, ShopStands, good_number, hall_furniture,
    next_shop_stand, room_thing,
};
use ow_destruction::{Condition, DamageBook, ObjectKey, ObjectKind};
use ow_economy::GoodsRules;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::{Inventory, Item, money_text};
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// How often it is looked which shops and halls are near the players, in ticks.
const LOOK_EVERY_TICKS: u64 = 10;
/// How many times farther than it is looked into a room is kept.
const KEPT_TIMES: f64 = 1.5;
/// How high the chest of somebody is from which they reach, in metres.
const CHEST_M: f64 = 1.25;
/// How far beside where somebody looks a thing may be that they take, in metres.
const BESIDE_LOOK_M: f64 = 0.55;
/// Who stands right at a shelf still looks at what is on it: from this far back, in metres.
const STEPS_BACK_M: f64 = 0.45;
/// Of two things as near to where somebody looks, the nearer: what a metre counts for.
const FARTHER_COUNTS: f64 = 0.15;
/// Who turns to the keeper at least so far means them and not a shelf, in radians.
const TOWARDS_KEEPER_RAD: f64 = 0.6;
/// How far before the door somebody has left the shop, in metres, and how far from it they have
/// whichever way they went.
const OUT_OF_DOOR_M: f64 = 0.4;
const OUT_ANYWAY_M: f64 = 40.0;
/// How near a player nothing large is put up again, in metres.
const ROOM_TO_STAND_M: f64 = 1.6;
/// For how long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 5.0;

/// What has come of the goods in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GoodsWatch {
    /// How many things players have taken off shelves.
    pub taken: u32,
    /// How many of those they have paid for, and how many they have gone off with.
    pub paid: u32,
    /// See `paid`.
    pub stolen: u32,
    /// How many things have fallen off shelves, and how many have broken.
    pub fallen: u32,
    /// See `fallen`.
    pub broken: u32,
    /// How many stands and pieces of furniture have been knocked over.
    pub toppled: u32,
    /// How many things have been put back where they belong, and how many stands a delivery has
    /// filled again.
    pub put_back: u32,
    /// See `back_on_shelf`.
    pub filled: u32,
    /// Where things are that can be taken now: a few of each stand.
    pub near: Vec<Geodetic>,
    /// Where the furniture is that can be knocked over.
    pub furniture: Vec<Geodetic>,
    /// Where the doors are of the shops near the players that have goods, and where their
    /// counters are.
    pub shops: Vec<(Geodetic, Geodetic)>,
}

/// Something off a shelf that nobody has paid for.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Owed {
    pub(in crate::play::server) item: String,
    cents: i64,
    /// The number of the shop.
    shop: u64,
    /// Where it belongs: its stand, and which thing of that it is.
    stand: (TileId, ObjectKey),
    section: u32,
}

/// What a player has from shops and has not paid for.
#[derive(Debug, Clone, Default)]
pub(in crate::play::server) struct Unpaid {
    has: Vec<Owed>,
    /// What they broke.
    broke: Vec<Owed>,
    /// Since when they have been outside with some of it, in seconds of play.
    out_since_s: Option<f64>,
}

impl Unpaid {
    /// Takes up to so many of an item off the list, as they part with them.
    pub(in crate::play::server) fn part_with(&mut self, item: &str, count: u32) -> Vec<Owed> {
        let mut gone = Vec::new();
        while (gone.len() as u32) < count
            && let Some(index) = self.has.iter().position(|owed| owed.item == item)
        {
            gone.push(self.has.remove(index));
        }
        gone
    }

    /// How many of an item there are on the list.
    pub(in crate::play::server) fn count(&self, item: &str) -> u32 {
        self.has.iter().filter(|owed| owed.item == item).count() as u32
    }

    /// What of it is still in a bag: food that was eaten is not, and is owed for all the same.
    fn still_in<'a>(&'a self, bag: &'a Inventory) -> impl Iterator<Item = &'a Owed> {
        let before = |index: usize, item: &str| {
            let earlier = self.has.iter().take(index);
            earlier.filter(|owed| owed.item == item).count() as u32
        };
        (self.has.iter().enumerate())
            .filter(move |(index, owed)| before(*index, &owed.item) < bag.count(&owed.item))
            .map(|(_, owed)| owed)
    }

    pub(in crate::play::server) fn takes(&mut self, owed: Owed) {
        self.has.push(owed);
    }

    pub(in crate::play::server) fn breaks(&mut self, owed: Owed) {
        self.broke.push(owed);
    }

    fn all(&self) -> impl Iterator<Item = &Owed> {
        self.has.iter().chain(&self.broke)
    }

    /// How many things they owe a shop for, and how much, in cents.
    fn due(&self, shop: u64) -> (usize, i64) {
        let of_it = self.all().filter(|owed| owed.shop == shop);
        of_it.fold((0, 0), |(count, cents), owed| {
            (count + 1, cents + owed.cents)
        })
    }

    /// Forgets what they owe a shop, and says how many things they have of it and how many they
    /// broke.
    fn settle(&mut self, shop: u64) -> (usize, usize) {
        let before = (self.has.len(), self.broke.len());
        self.has.retain(|owed| owed.shop != shop);
        self.broke.retain(|owed| owed.shop != shop);
        (before.0 - self.has.len(), before.1 - self.broke.len())
    }
}

/// Puts something back where it belongs in a record of damage, if its stand is still up there.
/// Returns whether it did.
fn give_back(book: &mut DamageBook, owed: &Owed) -> bool {
    let (tile, key) = owed.stand;
    let mut condition = book.condition(tile, key);
    let is_gone = condition.wall_is_lost(owed.section);
    if is_gone {
        condition.give_back(owed.section);
        book.set(tile, key, condition);
    }
    is_gone
}

/// What stands in a shop or a hall near a player.
struct Room {
    /// The number of the shop, if it is one.
    shop: Option<u64>,
    door: DVec3,
    /// What the record of the building said when it was worked out.
    record: u64,
    /// How far its stands have been worked out, until all have.
    so_far: Option<ShopStands>,
    stands: Vec<ShopStand>,
    furniture: Vec<Furniture>,
}

/// What stands in the shops and halls near the players.
#[derive(Default)]
pub(in crate::play::server) struct Goods {
    pub(in crate::play::server) rules: GoodsRules,
    rooms: BTreeMap<HallKey, Room>,
    ticks: u64,
    /// The numbers of the shops into which a box was brought since.
    pub(super) brought: Vec<u64>,
    watch: GoodsWatch,
}

/// A good of a room: the room, the place of its stand in the list there and its own in that.
pub(in crate::play::server) type Which = (HallKey, usize, usize);

impl Goods {
    /// The furniture of the halls near the players that still stands: what it is, where the
    /// middle of its foot is, and the compass direction its front looks, in radians.
    pub(in crate::play::server) fn furniture(&self) -> impl Iterator<Item = (Prop, DVec3, f64)> {
        let rooms = self.rooms.values();
        rooms.flat_map(|room| {
            let all = room.furniture.iter();
            all.map(|it| (it.prop, it.foot, it.heading_rad))
        })
    }

    /// That of the halls that may be within so many metres of a place.
    pub(in crate::play::server) fn furniture_near(
        &self,
        at: Geodetic,
        within_m: f64,
    ) -> impl Iterator<Item = (Prop, DVec3, f64)> {
        let near = NearTiles::new(at, within_m);
        let rooms = (self.rooms.iter()).filter(move |((tile, _), _)| near.has(*tile));
        rooms.flat_map(|(_, room)| {
            let all = room.furniture.iter();
            all.map(|it| (it.prop, it.foot, it.heading_rad))
        })
    }

    fn good(&self, (room, stand, good): Which) -> Option<(&ShopStand, &Good)> {
        let stand = self.rooms.get(&room)?.stands.get(stand)?;
        Some((stand, stand.goods.get(good)?))
    }
}

/// The record a good is in, and its section there.
fn place_of(
    (tile, building): HallKey,
    stand: &ShopStand,
    good: &Good,
) -> Option<(TileId, ObjectKey, u32)> {
    let (number, section) = good_number(building, stand.stand, good.number)?;
    Some((tile, ObjectKey::new(ObjectKind::Prop, number), section))
}

impl PlayServer {
    /// Whether a good is where it belongs.
    fn is_on_stand(&self, room: HallKey, stand: &ShopStand, good: &Good) -> bool {
        let Some((tile, key, section)) = place_of(room, stand, good) else {
            return false;
        };
        let record = self.damage.room_record(tile, key.index);
        record & 1 << section == 0 && !self.is_stand_down(room, stand.stand)
    }

    /// Whether a stand has been knocked over.
    fn is_stand_down(&self, (tile, building): HallKey, stand: u32) -> bool {
        good_number(building, stand, 0)
            .is_none_or(|(number, _)| ow_built::is_fallen(self.damage.room_record(tile, number)))
    }

    /// The shop of a number, and its place in the list.
    fn shop_of(&self, number: u64) -> Option<(usize, &ShopUnit)> {
        let mut shops = self.town.shops.iter().enumerate();
        shops.find(|(_, unit)| number_of(unit) == number)
    }

    /// Takes a good off its stand, in the record everybody goes by.
    fn take_off_stand(&mut self, (tile, key, section): (TileId, ObjectKey, u32)) {
        let mut condition = self.damage.book.condition(tile, key);
        condition.lose_wall(section);
        self.damage.book.set(tile, key, condition);
    }

    /// Puts something back where it belongs, if its stand is still up.
    pub(in crate::play::server) fn back_on_shelf(&mut self, owed: &Owed) {
        if give_back(&mut self.damage.book, owed) {
            self.town.goods.watch.put_back += 1;
        }
    }

    /// What a player has in their bag that is a shop's: how many of an item.
    pub(super) fn unpaid_in_bag(player: &Player, item: &str) -> u32 {
        let bag = player.own_inventory();
        bag.count(item).min(player.unpaid.count(item))
    }

    /// Whoever goes out of the world with things they have not paid for leaves them to the shop.
    pub(in crate::play::server) fn leaves_unpaid(&mut self, player: &mut Player) {
        let unpaid = std::mem::take(&mut player.unpaid);
        for owed in &unpaid.has {
            if player.inventory.remove(&owed.item, 1).is_ok() {
                self.back_on_shelf(owed);
            }
        }
    }

    /// Has a record of damage, as a save keeps it, be as if nobody had taken what is not paid
    /// for: who owes for what is not kept, and neither is what lies about.
    pub(in crate::play::server) fn nobody_owes(&self, book: &mut DamageBook) {
        let players = self.players.values();
        let in_bags = players.flat_map(|it| it.unpaid.still_in(it.own_inventory()));
        for owed in in_bags.chain(self.equipment.owed()) {
            give_back(book, owed);
        }
    }

    /// What somebody owes for a good if they take it or break it.
    fn owed_for(&self, player: Option<&Player>, which: Which, item: &Item) -> Option<Owed> {
        let (stand, good) = self.town.goods.good(which)?;
        let (tile, key, section) = place_of(which.0, stand, good)?;
        let shop = self.town.goods.rooms.get(&which.0)?.shop?;
        let (index, unit) = self.shop_of(shop)?;
        let of = player.map(|player| self.customer_of(player, index));
        let (rules, of) = (&self.town.economy, of.unwrap_or_default());
        Some(Owed {
            item: item.id.clone(),
            cents: unit.shop.asks_off_the_shelf(item.price_cents, of, rules),
            shop,
            stand: (tile, key),
            section,
        })
    }

    /// The good a player would take: the one nearest to where they look, within reach.
    fn good_before(&self, player: &Player) -> Option<Which> {
        let rules = &self.town.goods.rules;
        if rules.enabled < 0.5 || !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let frame = LocalFrame::at(player.place);
        let chest = here + frame.up * CHEST_M;
        let ahead = ow_character::heading_vector(player.looks_rad);
        let (up, level) = player.looks_up_rad.sin_cos();
        let looks = frame.direction_to_world(ahead * level + DVec3::Y * up);
        let eyes = chest - frame.direction_to_world(ahead) * STEPS_BACK_M;
        let mut best: Option<(f64, Which)> = None;
        for (key, room) in &self.town.goods.rooms {
            let is_near = here.distance(room.door) < rules.near_m * KEPT_TIMES;
            if room.stands.is_empty() || !is_near || !self.is_in(*key, player.place) {
                continue;
            }
            for (number, stand) in room.stands.iter().enumerate() {
                for (index, good) in stand.goods.iter().enumerate() {
                    let away_m = good.at.distance(chest);
                    if away_m > rules.reach_m {
                        continue;
                    }
                    let way = good.at - eyes;
                    let along_m = way.dot(looks);
                    let beside_m = (way - looks * along_m).length();
                    let score = beside_m + away_m * FARTHER_COUNTS;
                    if along_m <= 0.0
                        || beside_m > BESIDE_LOOK_M
                        || best.is_some_and(|(least, _)| least <= score)
                        || self.town.catalogue.good(good.prop).is_none()
                        || !self.is_on_stand(*key, stand, good)
                    {
                        continue;
                    }
                    best = Some((score, (*key, number, index)));
                }
            }
        }
        let (_, which) = best?;
        (!self.is_before_keeper(player)).then_some(which)
    }

    /// Whether a place is inside of a building.
    fn is_in(&self, (tile, building): HallKey, at: Geodetic) -> bool {
        let tile = self.ground.built_tile(tile);
        let building = tile.and_then(|tile| tile.buildings.get(building as usize));
        building.is_some_and(|building| crate::play::server::is_within(at, building, 0.0))
    }

    /// Whether a player at a counter has turned to whoever keeps it.
    fn is_before_keeper(&self, player: &Player) -> bool {
        let keeper = self.town.keeper_near(player.place, super::KEEPER_REACH_M);
        let Some(unit) = keeper.and_then(|index| self.town.shops.get(index)) else {
            return false;
        };
        let to = LocalFrame::at(player.place).to_local(unit.counter.to_ecef());
        let off_rad = ow_math::wrap_angle(to.x.atan2(-to.z) - player.looks_rad);
        off_rad.abs() < TOWARDS_KEEPER_RAD
    }

    /// What the use control would take off a shelf.
    pub(super) fn good_prompt(&self, player: &Player) -> Option<String> {
        let which = self.good_before(player)?;
        let (_, good) = self.town.goods.good(which)?;
        let item = self.town.catalogue.good(good.prop)?;
        let name = item.name.to_lowercase();
        Some(match self.owed_for(Some(player), which, item) {
            Some(owed) => format!("Press E to take: {name}, {}", money_text(owed.cents)),
            None => format!("Press E to take: {name}"),
        })
    }

    /// What those words are about.
    pub(super) fn good_sight(&self, player: &Player) -> Option<Sight> {
        let (_, good) = self.town.goods.good(self.good_before(player)?)?;
        let size = good.prop.size_m();
        let mut foot = Geodetic::from_ecef(good.at);
        foot.height_m -= f64::from(size.y) * 0.5;
        let wide_m = f64::from(size.x.max(size.z));
        Some(Sight::spot(foot, 0.0, (wide_m, f64::from(size.y), wide_m)))
    }

    /// Has a player take what is before them off its shelf. Returns whether there was anything.
    pub(super) fn take_good(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(which) = self.good_before(player) else {
            return false;
        };
        let taken = self.town.goods.good(which).and_then(|(stand, good)| {
            let item = self.town.catalogue.good(good.prop)?.clone();
            Some((item, place_of(which.0, stand, good)?, good.at))
        });
        let Some((item, place, at)) = taken else {
            return false;
        };
        let owed = self.owed_for(Some(player), which, &item);
        let heard = heard_of::taken(&item);
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let catalogue = &self.town.catalogue;
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if player.inventory.add(&item.id, 1, catalogue).is_err() {
            player.said = Some((format!("{}: too much to carry.", item.name), until_s));
            return true;
        }
        if player.inventory.in_hand().is_none() {
            player.inventory.hold(&item.id, catalogue);
        }
        let said = match owed {
            Some(owed) => {
                let price = money_text(owed.cents);
                player.unpaid.takes(owed);
                format!("{}: {price}. Pay at the counter.", item.name)
            }
            None => format!("{}: yours. Press I to see what you carry.", item.name),
        };
        player.said = Some((said, until_s));
        self.take_off_stand(place);
        self.town.goods.watch.taken += 1;
        self.noise.make(heard, at, 0.0);
        let line = format!("a player took something off a shelf: {}", item.id);
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }

    /// Something from a shop has broken that somebody let fall, threw or knocked down.
    pub(in crate::play::server) fn has_broken(
        &mut self,
        by: PeerId,
        owed: Option<Owed>,
        now_s: f64,
    ) {
        let watch = &mut self.town.goods.watch;
        watch.broken += 1;
        let (Some(owed), Some(player)) = (owed, self.players.get_mut(&by)) else {
            return;
        };
        let price = money_text(owed.cents);
        player.unpaid.breaks(owed);
        let words = format!("You break it, you pay for it: {price} at the counter.");
        player.said = Some((words, now_s + TOLD_FOR_S));
    }

    /// What the use control would do at the counter for somebody who has goods to pay for.
    pub(super) fn pay_prompt(&self, player: &Player, shop: usize) -> Option<String> {
        let (count, cents) = player.unpaid.due(number_of(self.town.shops.get(shop)?));
        let price = money_text(cents);
        match count {
            0 => None,
            1 => Some(format!("Press E to pay {price}")),
            _ => Some(format!("Press E to pay {price} for {count} things")),
        }
    }

    /// Has a player pay for what they have taken or broken, at the counter of the shop at a place
    /// in the list. Returns whether they owed anything there.
    pub(super) fn pay_for_goods(
        &mut self,
        peer: PeerId,
        shop: usize,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let is_lit = (self.players.get(&peer)).is_some_and(|it| self.grid().is_on_at(it.place));
        let (Some(unit), Some(player)) = (self.town.shops.get(shop), self.players.get_mut(&peer))
        else {
            return false;
        };
        let (number, who) = (number_of(unit), given(&unit.keeper).to_owned());
        let (count, cents) = player.unpaid.due(number);
        if count == 0 {
            return false;
        }
        let price = money_text(cents);
        let words = if !is_lit {
            "The power is out and the till does not work.".to_owned()
        } else if player.inventory.pay(cents).is_err() {
            format!("That is {price}, and you have not got that much. Put something back.")
        } else {
            let (has, broke) = player.unpaid.settle(number);
            self.town.goods.watch.paid += (has + broke) as u32;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a player paid {price} for {has} things off the shelves, and {broke} broken"
                ),
            );
            self.noise
                .make(NoiseKind::TillRings, unit.counter.to_ecef(), 0.0);
            format!("That is {price}. Thank you!")
        };
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        player.said = Some((format!("{who}: {words}"), until_s));
        true
    }

    /// One tick of what stands in the shops and halls near the players.
    pub(super) fn step_goods(&mut self, context: &mut ServerContext<'_>) {
        if self.town.goods.rules.enabled < 0.5 {
            self.town.goods.rooms.clear();
            return;
        }
        self.town.goods.ticks += 1;
        if self.town.goods.ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            self.look_into_rooms();
            self.tell_of_goods(context);
        }
        self.work_out_a_stand();
        for shop in std::mem::take(&mut self.town.goods.brought) {
            self.fill_a_stand(shop);
        }
        self.mind_the_door(context);
        self.run_into_furniture(context);
    }

    /// Keeps the rooms near the players, and lets go of the others.
    fn look_into_rooms(&mut self) {
        let near_m = self.town.goods.rules.near_m;
        let here: Vec<DVec3> = (self.players.values())
            .filter(|player| player.world_known)
            .map(|player| player.place.to_ecef())
            .collect();
        let is_near = |at: DVec3, within_m: f64| here.iter().any(|it| it.distance(at) < within_m);
        let (damage, town) = (&self.damage, &mut self.town);
        town.goods.rooms.retain(|(tile, building), room| {
            is_near(room.door, near_m * KEPT_TIMES)
                && self.ground.built_tile(*tile).is_some()
                && damage.room_record(*tile, *building) == room.record
        });
        for unit in town.shops.iter() {
            let door = unit.door.to_ecef();
            if !unit.is_indoors() || unit.door == NOWHERE || !is_near(door, near_m) {
                continue;
            }
            let Some(tile) = self.ground.built_tile(unit.tile) else {
                continue;
            };
            let Some(place) = tile.places.iter().find(|place| place.seed == unit.seed) else {
                continue;
            };
            let key = (unit.tile, place.building);
            town.goods.rooms.entry(key).or_insert_with(|| Room {
                shop: Some(number_of(unit)),
                door,
                record: damage.room_record(key.0, key.1),
                so_far: Some(ShopStands::default()),
                stands: Vec::new(),
                furniture: Vec::new(),
            });
        }
        let rooms = &mut town.goods.rooms;
        // One hall at a look: all of its furniture has to be found a place for.
        let mut halls = town.halls.doors();
        let hall = halls.find(|(key, door)| !rooms.contains_key(key) && is_near(*door, near_m));
        if let Some((key, door)) = hall
            && let Some(tile) = self.ground.built_tile(key.0)
        {
            let lost = |number| damage.room_record(key.0, number);
            rooms.insert(
                key,
                Room {
                    shop: None,
                    door,
                    record: lost(key.1),
                    so_far: None,
                    stands: Vec::new(),
                    furniture: hall_furniture(tile, key.1, &lost),
                },
            );
        }
    }

    /// Works out what stands on the next stand of a shop of which that is not known.
    fn work_out_a_stand(&mut self) {
        let mut rooms = self.town.goods.rooms.iter_mut();
        let Some((key, room)) = rooms.find(|(_, room)| room.so_far.is_some()) else {
            return;
        };
        let Some(tile) = self.ground.built_tile(key.0) else {
            return;
        };
        let place = tile.places.iter().find(|place| place.building == key.1);
        let lost = |number| self.damage.room_record(key.0, number);
        let next = place.zip(room.so_far.as_mut()).and_then(|(place, so_far)| {
            let wares = crate::earth::wares_of(place.kind);
            next_shop_stand(tile, key.1, &lost, wares, so_far)
        });
        match next {
            Some(stand) => room.stands.push(stand),
            None => room.so_far = None,
        }
    }

    /// Fills a stand of a shop again with what has been brought: one that was knocked over
    /// first.
    fn fill_a_stand(&mut self, shop: u64) {
        let here: Vec<Geodetic> = self.players.values().map(|player| player.place).collect();
        let Some((_, unit)) = self.shop_of(shop) else {
            return;
        };
        let Some(tile) = self.ground.built_tile(unit.tile) else {
            return;
        };
        let Some(place) = tile.places.iter().find(|place| place.seed == unit.seed) else {
            return;
        };
        let key = (tile.id, place.building);
        let stands = self.town.goods.rooms.get(&key).map(|room| &room.stands);
        // Nothing is put up where somebody stands.
        let is_free = |stand: u32| {
            let mut all = stands.into_iter().flatten();
            let island = all
                .find(|one| one.stand == stand)
                .and_then(|one| one.island);
            island.is_none_or(|island| {
                let foot = Geodetic::from_ecef(island.foot);
                here.iter().all(|at| apart(*at, foot).0 > ROOM_TO_STAND_M)
            })
        };
        let of_shop = |(key, condition): (ObjectKey, Condition)| {
            let (building, thing) = (key.kind == ObjectKind::Prop)
                .then(|| room_thing(key.index))
                .flatten()?;
            match thing {
                RoomThing::Stand { stand, .. } if building == place.building && is_free(stand) => {
                    Some((!condition.is_destroyed(), stand))
                }
                _ => None,
            }
        };
        let damage = self.damage.book.tile(tile.id).into_iter();
        let worst = damage
            .flat_map(|damage| damage.iter())
            .filter_map(of_shop)
            .min();
        let Some((_, stand)) = worst else {
            return;
        };
        let numbers = [0, 32].map(|good| good_number(place.building, stand, good));
        for (number, _) in numbers.into_iter().flatten() {
            let thing = ObjectKey::new(ObjectKind::Prop, number);
            self.damage.book.set(key.0, thing, Condition::AS_BUILT);
        }
        self.town.goods.watch.filled += 1;
    }

    /// Whether a player is out of a shop.
    fn is_out_of(&self, player: &Player, unit: &ShopUnit) -> bool {
        if unit.door == NOWHERE {
            return true;
        }
        let way = LocalFrame::at(unit.door).to_local(player.place.to_ecef());
        let inward_m = way.dot(ow_character::heading_vector(unit.inward_rad));
        inward_m < -OUT_OF_DOOR_M || way.length() > OUT_ANYWAY_M
    }

    /// Has whoever keeps a shop call after players who go out without paying, and what they have
    /// be taken for stolen when they do not come back.
    fn mind_the_door(&mut self, context: &mut ServerContext<'_>) {
        let now = context.clock.simulated_seconds();
        let grace_s = self.town.goods.rules.grace_s.max(0.0);
        let mut late = Vec::new();
        let peers: Vec<PeerId> = (self.players.iter())
            .filter(|(_, player)| player.unpaid.all().next().is_some())
            .map(|(peer, _)| *peer)
            .collect();
        for peer in peers {
            let Some(player) = self.players.get(&peer) else {
                continue;
            };
            let left = player
                .unpaid
                .all()
                .find_map(|owed| match self.shop_of(owed.shop) {
                    Some((_, unit)) if self.is_out_of(player, unit) => {
                        Some((owed.shop, Some(unit)))
                    }
                    Some(_) => None,
                    None => Some((owed.shop, None)),
                });
            let since_s = player.unpaid.out_since_s;
            let calls = left
                .and_then(|(_, unit)| unit)
                .filter(|unit| unit.at_work.is_some());
            let words = calls.map(|unit| {
                let who = given(&unit.keeper);
                format!("{who}: Hey! You have not paid for that. Come back!")
            });
            // They call from behind their counter.
            let calls_from = calls.map(|unit| unit.counter.to_ecef());
            let shop = left.map(|(shop, _)| shop);
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            match (shop, since_s) {
                (None, _) => player.unpaid.out_since_s = None,
                (Some(_), None) => {
                    player.unpaid.out_since_s = Some(now);
                    if let Some(words) = words {
                        player.said = Some((words, now + TOLD_FOR_S));
                        if let Some(at) = calls_from {
                            self.noise.make(NoiseKind::HeyThere, at, 0.0);
                        }
                    }
                }
                (Some(shop), Some(since_s)) if now - since_s >= grace_s => late.push((peer, shop)),
                _ => {}
            }
        }
        for (peer, shop) in late {
            self.has_stolen(peer, shop, context);
        }
    }

    /// A player has gone off with what they had of a shop.
    fn has_stolen(&mut self, peer: PeerId, shop: u64, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        // Officers who search their bag know these from what is theirs.
        for owed in player.unpaid.has.iter().filter(|owed| owed.shop == shop) {
            player.inventory.mark_stolen(&owed.item, 1);
        }
        let (has, broke) = player.unpaid.settle(shop);
        player.unpaid.out_since_s = None;
        let keeper = self.shop_of(shop).and_then(|(_, unit)| {
            let number = unit.keeper_number();
            unit.at_work.is_some().then_some(number)
        });
        let offence = if has > 0 {
            Offence::Theft
        } else {
            Offence::Damage
        };
        let law = match keeper {
            Some(number) => {
                self.note_deed(peer, number, Deed::Harmed);
                self.offend(peer, offence, context)
            }
            None => self.offend_if_seen(peer, offence, context),
        };
        self.town.goods.watch.stolen += has as u32;
        let what = match (has, broke) {
            (0, _) => "You left without paying for what you broke.".to_owned(),
            (1, _) => "You took something without paying.".to_owned(),
            _ => format!("You took {has} things without paying."),
        };
        let line =
            format!("a player left a shop with {has} things not paid for and {broke} broken");
        context.ports.telemetry.log(Severity::Info, "play", &line);
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((format!("{what}{law}"), until_s));
        }
    }

    /// Tells checks and tools what there is.
    fn tell_of_goods(&mut self, context: &mut ServerContext<'_>) {
        const OF_EACH: usize = 6;
        let mut near = Vec::new();
        let mut furniture = Vec::new();
        let mut shops = Vec::new();
        for (key, room) in &self.town.goods.rooms {
            for stand in &room.stands {
                let there = stand.goods.iter().filter(|good| {
                    self.town.catalogue.good(good.prop).is_some()
                        && self.is_on_stand(*key, stand, good)
                });
                near.extend(there.take(OF_EACH).map(|good| Geodetic::from_ecef(good.at)));
            }
            furniture.extend(
                room.furniture
                    .iter()
                    .map(|one| Geodetic::from_ecef(one.foot)),
            );
            if let Some((_, unit)) = room.shop.and_then(|shop| self.shop_of(shop)) {
                shops.push((unit.door, unit.counter));
            }
        }
        let watch = &mut self.town.goods.watch;
        (watch.near, watch.furniture, watch.shops) = (near, furniture, shops);
        context.world.insert_resource(watch.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owed(item: &str, shop: u64, cents: i64) -> Owed {
        let tile = TileId {
            level: 0,
            x: 0,
            y: 0,
        };
        Owed {
            item: item.to_owned(),
            cents,
            shop,
            stand: (tile, ObjectKey::new(ObjectKind::Prop, 1)),
            section: 0,
        }
    }

    #[test]
    fn what_is_put_down_is_owed_no_more_and_what_is_broken_is() {
        let mut unpaid = Unpaid::default();
        unpaid.takes(owed("teapot", 1, 300));
        unpaid.takes(owed("teapot", 1, 300));
        unpaid.takes(owed("bread", 2, 100));
        assert_eq!(unpaid.due(1), (2, 600));
        let down = unpaid.part_with("teapot", 1);
        assert_eq!((down.len(), unpaid.due(1)), (1, (1, 300)));
        for one in down {
            unpaid.breaks(one);
        }
        assert_eq!(unpaid.due(1), (2, 600));
        assert_eq!(unpaid.settle(1), (1, 1));
        assert_eq!((unpaid.due(1), unpaid.due(2)), ((0, 0), (1, 100)));
    }
}
