//! The people in the buildings that players walk into, and what those are for.
//!
//! In each hall near a player somebody works at the desk while it is open, and some of its seats
//! are taken. Whoever asks at the desk has their wounds seen to, a room for the night, an hour
//! on the machines, a question about the town. Players sit down on the seats that are free.

use super::super::bench::{Bench, BenchWay};
use super::super::damage::StandingKey;
use super::sleep::Bed;
use super::tables::Dining;
use super::{
    KEEPER_COLOR, NOWHERE, PANEL_REACH_M, Panel, REACH_HEIGHT_M, Town, apart, given, guises,
    identity, on_the_street,
};
use crate::play::server::offered::{PERSON_M, Sight};
use crate::play::server::quake::on_map;
use crate::play::server::{BellKind, PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_agents::Identity;
use ow_built::{Hall, HallDoor, HallInside, hall_inside};
use ow_destruction::{ObjectKey, ObjectKind};
use ow_economy::HallRules;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use std::collections::BTreeMap;

/// How many ticks go by between looks for halls near the players.
const LOOKS_EVERY_TICKS: u64 = 10;
/// How many times farther than people come into a hall they stay in it.
const STAYS_TIMES: f64 = 1.4;
/// The seats of halls are numbered from here on among the things of their tile, which are never
/// so many, with this many to each building.
const SEATS_FROM: u32 = 0x4000_0000;
const SEATS_PER_HALL: u32 = 512;
/// How near somebody who sits a player has to stand to talk to them, in metres.
const SITTER_REACH_M: f64 = 1.9;
/// Tells who works in a hall from who keeps a shop with the same number.
const WORKS_SALT: u64 = 0x4A11_3E25;

/// What is said in a school or a library of a world that nobody has told anything of.
const NOTHING_NEW: &str = "It is very quiet here.";

/// What people have done in halls in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HallWatch {
    /// The halls near the players: which each is, where its door is, and where whoever asks
    /// something at its desk stands, if it has room for one.
    pub near: Vec<(Hall, Geodetic, Option<Geodetic>)>,
    /// Where one stands to sit down on each of their seats that nobody from the town has taken.
    pub free: Vec<Geodetic>,
    /// The same for the seats with somebody from the town on them.
    pub taken: Vec<Geodetic>,
    /// How many people work in those.
    pub working: usize,
    /// How many people sit in them.
    pub sitting: usize,
    /// How many times players have paid for something there.
    pub paid: u32,
    /// How many questions players have answered rightly.
    pub right: u32,
}

/// The hours of the day at which a hall is open, from one to the other.
fn hours(hall: Hall) -> (f64, f64) {
    match hall {
        Hall::Office | Hall::Bank => (9.0, 18.0),
        Hall::Clinic | Hall::Hotel | Hall::FireStation => (0.0, 24.0),
        Hall::Church => (7.0, 21.0),
        Hall::Library => (9.0, 20.0),
        Hall::Gallery => (10.0, 19.0),
        Hall::Gym => (6.0, 22.0),
        Hall::School => (8.0, 17.0),
        Hall::Salon => (9.0, 19.0),
    }
}

fn is_open(hall: Hall, hour: f64) -> bool {
    let (from, until) = hours(hall);
    (from..until).contains(&hour)
}

/// What whoever works in a hall says first.
fn welcome(hall: Hall) -> &'static str {
    match hall {
        Hall::Office => "Hello. Do you have an appointment?",
        Hall::Bank => "Good day. What can we do for you?",
        Hall::Clinic => "Take a seat. Does anything hurt?",
        Hall::Church => "Come in. You are welcome to sit a while.",
        Hall::Library => "Hello. Quietly, please: people are reading.",
        Hall::Gallery => "Welcome. Please do not touch the pictures.",
        Hall::Gym => "Hi! Ready to sweat?",
        Hall::Hotel => "Welcome. Would you like a room?",
        Hall::School => "Good to see you. Shall we see what you know?",
        Hall::Salon => "Hello! Take a chair if one is free.",
        Hall::FireStation => "Hi there! Come in and have a look at the engine.",
    }
}

/// A hall whose door is this near to a wing of its building that has come down is shut, in
/// metres: about how far in its rooms go.
const DEEP_M: f64 = 12.0;

/// How far the door of a hall may be from where it was for it to be the same, in metres.
const SAME_DOOR_M: f64 = 0.1;

/// Which hall: its tile and its building there.
pub(super) type HallKey = (TileId, u32);

/// A hall near a player, with whoever is in it.
struct Open {
    inside: HallInside,
    name: String,
    /// Who works there.
    who: Identity,
    /// Where they stand, and where whoever asks them something does.
    desk: Option<(Geodetic, f64, Geodetic)>,
    seated: Seated,
    /// Whether it is open, and the figure of whoever works there.
    works: bool,
    entities: Vec<Entity>,
}

/// The seats of a room and those from the town who sit there.
#[derive(Default)]
pub(super) struct Seated {
    pub(super) seats: Vec<Bench>,
    /// Those that somebody from the town sits on, by their place in the list, and who does.
    taken: Vec<(usize, u64)>,
    entities: Vec<Entity>,
}

impl Seated {
    /// The key of a seat in a building.
    pub(super) fn key((tile, building): HallKey, number: u32) -> StandingKey {
        let first = SEATS_FROM + building * SEATS_PER_HALL;
        (tile, ObjectKey::new(ObjectKind::Prop, first + number))
    }

    /// Has some of the seats taken, but none that a player sits on.
    pub(super) fn fill(
        &mut self,
        seed: u64,
        rules: &HallRules,
        players: &[StandingKey],
        world: &mut World,
        size: Vec3,
    ) {
        let mut rng = SeededRng::new(seed ^ WORKS_SALT);
        let most = rules.most_sitting.max(0.0) as usize;
        for (index, seat) in self.seats.iter().enumerate() {
            let id = rng.next_u64();
            let sits = rng.next_f64() < rules.seats_taken;
            let is_gone = seat.foot == NOWHERE;
            if !sits || is_gone || self.taken.len() >= most || players.contains(&seat.key) {
                continue;
            }
            let mut figure = on_the_street(id, size);
            if let Appearance::Figure { kind, .. } = &mut figure {
                *kind = StandIn::Sitting;
            }
            let transform = PlayServer::person_transform(seat.foot, seat.heading_rad);
            let (entity, _) = spawn_replicated(world, transform, figure);
            guises::put_on(world, entity, guises::guise_of(&identity(id)));
            self.entities.push(entity);
            self.taken.push((index, id));
        }
    }

    pub(super) fn empty(&mut self, world: &mut World) {
        for entity in self.entities.drain(..) {
            world.despawn(entity);
        }
        self.taken.clear();
    }

    /// Has nobody sit any more on what stood at a place, this near to it in metres.
    fn lose(&mut self, foot: Geodetic, within_m: f64) {
        for seat in &mut self.seats {
            let (away_m, up_m) = apart(foot, seat.foot);
            if away_m < within_m && up_m.abs() < REACH_HEIGHT_M {
                seat.foot = NOWHERE;
                seat.way = BenchWay::Chair { beside: NOWHERE };
            }
        }
    }

    fn has(&self, key: StandingKey) -> bool {
        let mut taken = self.taken.iter();
        taken.any(|(seat, _)| self.seats.get(*seat).is_some_and(|seat| seat.key == key))
    }

    /// Where one stands to sit down on each of the seats that are free.
    fn free(&self) -> impl Iterator<Item = Geodetic> + '_ {
        let seats = self.seats.iter().enumerate();
        let free = seats.filter(|(index, _)| !self.taken.iter().any(|(taken, _)| taken == index));
        free.filter_map(|(_, seat)| match seat.way {
            BenchWay::Chair { beside } => Some(beside),
            BenchWay::Bench | BenchWay::Table => None,
        })
    }

    /// Where those are who sit on the others.
    fn occupied(&self) -> impl Iterator<Item = Geodetic> + '_ {
        let taken = self.taken.iter();
        taken.filter_map(|(seat, _)| Some(self.seats.get(*seat)?.foot))
    }
}

impl Halls {
    /// Shuts the halls of a tile that are not in it any more, or elsewhere.
    pub(super) fn renew(&mut self, tile: TileId, doors: &[HallDoor], world: &mut World) {
        self.open.retain(|key, open| {
            let is_same = |door: &HallDoor| {
                door.building == key.1 && door.at.distance(open.inside.door) < SAME_DOOR_M
            };
            let stays = key.0 != tile || doors.iter().any(is_same);
            if !stays {
                open.empty(world);
            }
            stays
        });
    }
}

/// The halls near the players.
pub(super) struct Halls {
    rules: HallRules,
    open: BTreeMap<HallKey, Open>,
    /// The restaurants and cafés near the players.
    pub(super) dining: BTreeMap<HallKey, Dining>,
    ticks: u64,
    watch: HallWatch,
}

impl Halls {
    pub(super) fn new(rules: HallRules) -> Self {
        Self {
            rules,
            open: BTreeMap::new(),
            dining: BTreeMap::new(),
            ticks: LOOKS_EVERY_TICKS,
            watch: HallWatch::default(),
        }
    }

    pub(super) fn rules(&self) -> &HallRules {
        &self.rules
    }

    /// Notes that a player has paid for something in one.
    pub(super) fn note_paid(&mut self) {
        self.watch.paid += 1;
    }

    /// The hall whose desk a place is before, if somebody could work there.
    fn near(&self, place: Geodetic) -> Option<(HallKey, &Open)> {
        self.open
            .iter()
            .filter_map(|(key, open)| {
                let (stands, _, before) = open.desk?;
                let (to_desk, up) = apart(place, before);
                let (to_them, _) = apart(place, stands);
                let away_m = to_desk.min(to_them);
                (away_m <= self.rules.reach_m && up.abs() <= REACH_HEIGHT_M)
                    .then_some((away_m, *key, open))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, key, open)| (key, open))
    }

    /// Whoever works at the desk nearest a place.
    pub(in crate::play::server) fn desk_sight(&self, place: Geodetic) -> Option<Sight> {
        let (stands, faces_rad, _) = self.near(place)?.1.desk?;
        Some(Sight::spot(stands, faces_rad, PERSON_M))
    }

    /// The seats of the halls near the players.
    pub(super) fn seats(&self) -> impl Iterator<Item = Bench> + '_ {
        self.rooms().flat_map(|room| room.seats.iter().copied())
    }

    /// Whether somebody from the town sits there.
    pub(super) fn has_seat(&self, key: StandingKey) -> bool {
        self.rooms().any(|room| room.has(key))
    }

    /// The room of a hall, or of a place to eat.
    fn room(&self, key: HallKey) -> Option<&Seated> {
        let hall = self.open.get(&key).map(|open| &open.seated);
        hall.or_else(|| self.dining.get(&key).map(|dining| &dining.seated))
    }

    /// Who from the town sits on a seat, by its place in the list of its room, and where.
    pub(super) fn sitter(&self, key: HallKey, seat: usize) -> Option<(u64, Geodetic)> {
        let room = self.room(key)?;
        let (_, id) = room.taken.iter().find(|(taken, _)| *taken == seat)?;
        Some((*id, room.seats.get(seat)?.foot))
    }

    /// The nearest seat to a place, within reach, with somebody from the town on it: its room,
    /// its place in the list there and who sits on it.
    pub(super) fn sitter_near(&self, place: Geodetic) -> Option<(HallKey, usize, u64)> {
        let halls = self.open.iter().map(|(key, open)| (key, &open.seated));
        let dining = self.dining.iter();
        let rooms = halls.chain(dining.map(|(key, dining)| (key, &dining.seated)));
        rooms
            .flat_map(|(key, room)| room.taken.iter().map(move |taken| (key, room, taken)))
            .filter_map(|(key, room, (seat, id))| {
                let (away_m, up_m) = apart(place, room.seats.get(*seat)?.foot);
                let is_in_reach = away_m <= SITTER_REACH_M && up_m.abs() <= REACH_HEIGHT_M;
                is_in_reach.then_some((away_m, (*key, *seat, *id)))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, found)| found)
    }

    /// Who works at the desk of a hall, what it is called, which it is and where they stand.
    pub(super) fn desk_of(&self, key: HallKey) -> Option<(&Identity, &str, Hall, Geodetic)> {
        let open = self.open.get(&key).filter(|open| open.works)?;
        let (stands, ..) = open.desk?;
        Some((&open.who, &open.name, open.inside.hall, stands))
    }

    /// The halls that are open to look at, and where the door of each is.
    pub(super) fn doors(&self) -> impl Iterator<Item = (HallKey, DVec3)> + '_ {
        self.open.iter().map(|(key, open)| (*key, open.inside.door))
    }

    /// Whether somebody from the town sits this near to a place in a hall, in metres.
    pub(super) fn is_sat_on(&self, key: HallKey, foot: Geodetic, within_m: f64) -> bool {
        self.room(key).is_some_and(|room| {
            let mut sit = room.occupied();
            sit.any(|at| apart(foot, at).0 < within_m && apart(foot, at).1.abs() < REACH_HEIGHT_M)
        })
    }

    /// Has nobody sit any more on what stood at a place in a hall.
    pub(super) fn lose_seats(&mut self, key: HallKey, foot: Geodetic, within_m: f64) {
        if let Some(open) = self.open.get_mut(&key) {
            open.seated.lose(foot, within_m);
        }
    }

    /// Which hall it is, if it is one and not a place to eat.
    pub(super) fn kind_of(&self, key: HallKey) -> Option<Hall> {
        self.open.get(&key).map(|open| open.inside.hall)
    }

    /// What whoever works in a hall says of it.
    pub(super) fn about(&self, key: HallKey) -> String {
        let Some(open) = self.open.get(&key) else {
            return String::new();
        };
        let name = &open.name;
        match hours(open.inside.hall) {
            (from, until) if until - from >= 24.0 => format!("This is {name}. We never close."),
            (from, until) => {
                format!("This is {name}. We are open from {from:.0} to {until:.0}.")
            }
        }
    }

    fn rooms(&self) -> impl Iterator<Item = &Seated> {
        let halls = self.open.values().map(|open| &open.seated);
        halls.chain(self.dining.values().map(|dining| &dining.seated))
    }
}

impl Open {
    fn of(hall: HallKey, inside: HallInside) -> Self {
        let place = Geodetic::from_ecef;
        let seats = (0..SEATS_PER_HALL)
            .zip(&inside.seats)
            .map(|(number, seat)| Bench {
                key: Seated::key(hall, number),
                foot: place(seat.floor),
                heading_rad: seat.heading_rad,
                way: BenchWay::Chair {
                    beside: place(seat.beside),
                },
            });
        Self {
            name: inside.hall.name(inside.seed),
            who: identity(u64::from(inside.seed) ^ WORKS_SALT),
            desk: inside
                .desk
                .map(|desk| (place(desk.floor), desk.heading_rad, place(desk.before))),
            seated: Seated {
                seats: seats.collect(),
                ..Seated::default()
            },
            works: false,
            entities: Vec::new(),
            inside,
        }
    }

    /// Those who are in it, who from now on are nobody's here.
    fn leave(&mut self) -> Vec<Entity> {
        let mut all = std::mem::take(&mut self.entities);
        all.append(&mut self.seated.entities);
        self.seated.taken.clear();
        self.works = false;
        all
    }

    fn empty(&mut self, world: &mut World) {
        for entity in self.entities.drain(..) {
            world.despawn(entity);
        }
        self.seated.empty(world);
        self.works = false;
    }

    /// Puts whoever works there and those who sit there in, but not on a seat of a player.
    fn fill(&mut self, rules: &HallRules, players: &[StandingKey], world: &mut World, size: Vec3) {
        self.works = true;
        if let Some((place, heading_rad, _)) = self.desk {
            let guise = guises::guise_of(&self.who);
            let figure = Appearance::Figure {
                kind: StandIn::Person,
                size: guises::sized(size, &guise),
                color: KEEPER_COLOR,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            let transform = PlayServer::person_transform(place, heading_rad);
            let (entity, _) = spawn_replicated(world, transform, figure);
            guises::put_on(world, entity, guise);
            self.entities.push(entity);
        }
        self.seated
            .fill(u64::from(self.inside.seed), rules, players, world, size);
    }

    /// What it costs to have done there what the place is for, in cents, or nothing.
    fn price_cents(&self, rules: &HallRules) -> Option<i64> {
        let dollars = match self.inside.hall {
            Hall::Clinic => rules.clinic_price,
            Hall::Hotel => rules.hotel_price,
            Hall::Gym => rules.gym_price,
            Hall::Church => rules.candle_price,
            Hall::Salon => rules.salon_price,
            _ => return None,
        };
        Some((dollars.max(0.0) * 100.0).round() as i64)
    }

    /// The first line of what can be asked there.
    fn offer(&self) -> &'static str {
        match self.inside.hall {
            Hall::Office => "Is there any work going?",
            Hall::Bank => "How much money do I have?",
            Hall::Clinic => "Have your wounds seen to",
            Hall::Church => "Light a candle",
            Hall::Library => "Read about this place",
            Hall::Gallery => "Ask about the pictures",
            Hall::Gym => "Train for an hour",
            Hall::Hotel => "Take a room and sleep",
            Hall::School => "Answer a question",
            Hall::Salon => "Have your hair cut",
            Hall::FireStation => "Is the crew in?",
        }
    }
}

impl Town {
    /// Whether anyone of the town sits on this seat of a hall.
    pub(in crate::play::server) fn has_hall_seat(&self, key: StandingKey) -> bool {
        self.halls.has_seat(key)
    }

    /// The seats in the halls near the players.
    pub(in crate::play::server) fn hall_seats(&self) -> impl Iterator<Item = Bench> + '_ {
        self.halls.seats()
    }
}

impl PlayServer {
    /// Has people come into the halls that players come near, and leave those that close or
    /// that nobody is near any more.
    pub(super) fn step_halls(&mut self, context: &mut ServerContext<'_>) {
        self.town.halls.ticks += 1;
        if self.town.halls.ticks < LOOKS_EVERY_TICKS {
            return;
        }
        self.town.halls.ticks = 0;
        let hour = self.hour(context.clock.simulated_seconds());
        let rules = self.town.halls.rules;
        let places: Vec<_> = self
            .players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place.to_ecef())
            .collect();
        let near_m = if rules.enabled < 0.5 {
            0.0
        } else {
            rules.near_m
        };
        // One is set up at a look: its rooms have to be laid out for that.
        let mut found = None;
        let mut left: Vec<HallKey> = Vec::new();
        for (key, open) in &self.town.halls.open {
            let stays = places
                .iter()
                .any(|at| at.distance(open.inside.door) < near_m * STAYS_TIMES);
            let is_there = self.ground.built_tiles().any(|tile| tile.id == key.0);
            if !stays
                || !is_there
                || self
                    .ground
                    .is_down_at(*key, on_map(open.inside.door), DEEP_M)
            {
                left.push(*key);
            }
        }
        for (tile, worked) in self.ground.built_worked() {
            for door in &worked.halls {
                let key = (tile.id, door.building);
                let is_near = places.iter().any(|at| at.distance(door.at) < near_m);
                if is_near
                    && found.is_none()
                    && !self.town.halls.open.contains_key(&key)
                    && !self.ground.is_down_at(key, on_map(door.at), DEEP_M)
                {
                    let lost = |number| self.damage.room_record(key.0, number);
                    found = hall_inside(tile, door.building, &lost).map(|inside| (key, inside));
                }
            }
        }
        for key in left {
            if let Some(mut open) = self.town.halls.open.remove(&key) {
                open.empty(context.world);
            }
        }
        if let Some((key, inside)) = found {
            self.town.halls.open.insert(key, Open::of(key, inside));
        }
        let players: Vec<_> = self.seats_taken().into_iter().map(|(key, _)| key).collect();
        let size = self.person_size();
        let mut watch = HallWatch {
            near: Vec::new(),
            free: Vec::new(),
            taken: Vec::new(),
            working: 0,
            sitting: 0,
            ..self.town.halls.watch.clone()
        };
        for (key, open) in &mut self.town.halls.open {
            let is_alarmed = self.bells.rings(BellKind::Fire, *key);
            let should = is_open(open.inside.hall, hour) && !is_alarmed;
            if should && !open.works {
                open.fill(&rules, &players, context.world, size);
            } else if !should && open.works {
                open.empty(context.world);
            }
            let before = open.desk.map(|(_, _, before)| before);
            let door = Geodetic::from_ecef(open.inside.door);
            watch.near.push((open.inside.hall, door, before));
            watch.free.extend(open.seated.free());
            watch.working += usize::from(open.works && open.desk.is_some());
            watch.taken.extend(open.seated.occupied());
            watch.sitting += open.seated.taken.len();
        }
        self.step_tables(hour, &places, &players, context);
        for dining in self.town.halls.dining.values() {
            watch.free.extend(dining.seated.free());
            watch.taken.extend(dining.seated.occupied());
            watch.sitting += dining.seated.taken.len();
        }
        context.world.insert_resource(watch.clone());
        self.town.halls.watch = watch;
    }

    /// The halls near the players: the building of each, its door and the way out of it, as a
    /// compass direction in radians.
    pub(in crate::play::server) fn halls_near(&self) -> Vec<(HallKey, Geodetic, f64)> {
        let halls = self.town.halls.open.iter();
        halls
            .map(|(key, open)| {
                let door = Geodetic::from_ecef(open.inside.door);
                (*key, door, open.inside.inward_rad + std::f64::consts::PI)
            })
            .collect()
    }

    /// The door of a hall, the way out of it in the same way, and whether it is open at an hour.
    pub(in crate::play::server) fn hall_door(
        &self,
        key: HallKey,
        hour: f64,
    ) -> Option<(Geodetic, f64, bool)> {
        let open = self.town.halls.open.get(&key)?;
        let door = Geodetic::from_ecef(open.inside.door);
        let outward = open.inside.inward_rad + std::f64::consts::PI;
        Some((door, outward, is_open(open.inside.hall, hour)))
    }

    /// Has everybody in a hall be somebody else's to look after: returns them.
    pub(in crate::play::server) fn leave_hall(&mut self, key: HallKey) -> Vec<Entity> {
        let open = self.town.halls.open.get_mut(&key);
        open.map(Open::leave).unwrap_or_default()
    }

    /// Whether the shop with this number in a tile trades at an hour. One that is not known
    /// does not.
    pub(in crate::play::server) fn trades_at(&self, tile: TileId, seed: u32, hour: f64) -> bool {
        let mut shops = self.town.shops.iter();
        shops
            .find(|unit| unit.tile == tile && unit.seed == seed)
            .is_some_and(|unit| unit.shop.is_open(hour, &self.town.economy))
    }

    /// What the use control would do at the desk of a hall.
    pub(super) fn hall_prompt(&self, player: &Player) -> Option<String> {
        let (_, open) = self.town.halls.near(player.place)?;
        if self.is_at_a_seat(player) {
            return None;
        }
        let hall = self.town.halls.near(player.place).map(|(key, _)| key);
        Some(
            if hall.is_some_and(|key| self.bells.rings(BellKind::Fire, key)) {
                "The fire alarm rings, and everyone has gone out".to_owned()
            } else if open.works {
                format!("Press E to ask at the {}", open.inside.hall.title())
            } else {
                let (from, until) = hours(open.inside.hall);
                let name = &open.name;
                format!("{name} is closed. It is open from {from:.0} to {until:.0}.")
            },
        )
    }

    /// The use control at the desk of a hall. Returns whether the press was used up.
    pub(super) fn use_hall(&mut self, peer: PeerId) -> bool {
        let at = self.players.get(&peer);
        let Some(place) = at
            .filter(|player| !self.is_at_a_seat(player))
            .map(|player| player.place)
        else {
            return false;
        };
        let (Some((hall, open)), Some(player)) =
            (self.town.halls.near(place), self.players.get_mut(&peer))
        else {
            return false;
        };
        if open.works {
            player.panel = Panel::Hall {
                hall,
                asks: None,
                said: welcome(open.inside.hall).to_owned(),
            };
        }
        true
    }

    /// Whether a player still stands where they can ask something in a hall that is open.
    pub(super) fn is_at_hall(player: &Player, halls: &Halls, hall: HallKey) -> bool {
        let open = halls.open.get(&hall).filter(|open| open.works);
        open.and_then(|open| open.desk)
            .is_some_and(|(_, _, before)| apart(player.place, before).0 <= PANEL_REACH_M)
    }

    /// The lines a player sees at the desk of a hall.
    pub(super) fn hall_lines(
        &self,
        player: &Player,
        hall: HallKey,
        asks: Option<usize>,
        said: &str,
    ) -> Vec<String> {
        let Some(open) = self.town.halls.open.get(&hall) else {
            return Vec::new();
        };
        let mut lines = vec![
            format!("{}, {}", given(&open.who), open.name),
            said.to_owned(),
        ];
        if let Some(question) = asks.and_then(|number| self.config.lore.questions.get(number)) {
            let answers = (1..).zip(&question.answers);
            lines.extend(answers.map(|(number, answer)| format!("{number} {answer}")));
        } else {
            let offer = open.offer();
            lines.push(match open.price_cents(&self.town.halls.rules) {
                Some(cents) => {
                    let cannot = if player.inventory.money_cents < cents {
                        " (you cannot pay)"
                    } else {
                        ""
                    };
                    format!("1 {offer}: {}{cannot}", money_text(cents))
                }
                None => format!("1 {offer}"),
            });
            lines.push("2 Where is the nearest shop?".to_owned());
            lines.push(format!("3 {}", super::asking::MORE));
        }
        lines.push("0 Leave".to_owned());
        lines
    }

    /// Acts on a line chosen at the desk of a hall.
    pub(super) fn choose_at_hall(
        &mut self,
        peer: PeerId,
        (hall, asks): (HallKey, Option<usize>),
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some(open) = self.town.halls.open.get(&hall) else {
            return;
        };
        let who = open.who.clone();
        let desk = open.inside.door;
        let (kind, seed) = (open.inside.hall, open.inside.seed);
        let price_cents = open.price_cents(&self.town.halls.rules);
        if (asks, line) == (None, 2) {
            self.begin_asking(peer, super::asking::Whom::Desk(hall), None);
            return;
        }
        if kind == Hall::Salon && (asks, line) == (None, 0) {
            self.begin_fitting(peer, super::fitting::FittedAt::Salon(hall));
            return;
        }
        let mut next = None;
        let said = match (asks, line) {
            (Some(number), 0..=2) => {
                let questions = &self.config.lore.questions;
                let right = questions.get(number).is_some_and(|it| it.right == line);
                if right {
                    self.town.halls.watch.right += 1;
                    "That is right! Well done.".to_owned()
                } else {
                    "Not quite. Look it up in the library.".to_owned()
                }
            }
            (None, 0) if kind == Hall::Office => {
                let from = Geodetic::from_ecef(desk);
                self.give_errand(peer, u64::from(seed) ^ WORKS_SALT, from, context)
            }
            (None, 0) if kind == Hall::School => {
                let questions = &self.config.lore.questions;
                let number = self.pick_of(seed, questions.len(), context);
                let question = questions.get(number);
                next = question.map(|_| number);
                question.map_or(NOTHING_NEW, |it| &it.asks).to_owned()
            }
            (None, 0) if kind == Hall::Library => {
                let questions = &self.config.lore.questions;
                let number = self.pick_of(seed, questions.len(), context);
                let fact = questions.get(number).map(|it| it.fact.as_str());
                fact.unwrap_or(NOTHING_NEW).to_owned()
            }
            (None, 0) => match price_cents {
                Some(cents) => self.pay_at_hall(peer, kind, cents, context),
                None => self.told_at_hall(peer, hall, kind),
            },
            (None, 1) => self.way_to_a_shop(&who, Geodetic::from_ecef(desk)),
            _ => return,
        };
        // Whoever has gone to bed is done at the desk.
        if let Some(player) = self.players.get_mut(&peer)
            && player.asleep.is_none()
        {
            player.panel = Panel::Hall {
                hall,
                asks: next,
                said,
            };
        }
    }

    /// One of so many things, another each few seconds.
    fn pick_of(&self, seed: u32, count: usize, context: &ServerContext<'_>) -> usize {
        const EVERY_S: f64 = 3.0;
        let turn = (context.clock.simulated_seconds() / EVERY_S) as usize;
        (turn + seed as usize) % count.max(1)
    }

    /// What is said for nothing.
    fn told_at_hall(&self, peer: PeerId, hall: HallKey, kind: Hall) -> String {
        match kind {
            Hall::Bank => {
                let money = self
                    .players
                    .get(&peer)
                    .map_or(0, |it| it.inventory.money_cents);
                format!("You have {}.", money_text(money))
            }
            Hall::FireStation => self.told_of_crews(hall).to_owned(),
            _ => "They are all of this coast: the light changes every hour.".to_owned(),
        }
    }

    /// What whoever keeps the watch at a fire station says of who is in.
    fn told_of_crews(&self, hall: HallKey) -> &'static str {
        let [engine, ambulance] = self.traffic.are_out(hall);
        match (engine, ambulance) {
            (true, true) => "They are all out on calls. It is very quiet here.",
            (true, false) => "The engine is out on a call. It will be back soon.",
            (false, true) => "The ambulance is out on a call. It will be back soon.",
            (false, false) => "Everybody is in, and we can be out of the door in a minute.",
        }
    }

    /// Pays for what a hall is for, and does it.
    fn pay_at_hall(
        &mut self,
        peer: PeerId,
        kind: Hall,
        cents: i64,
        context: &mut ServerContext<'_>,
    ) -> String {
        let full = self.character_rules;
        let hour = self.hour(context.clock.simulated_seconds());
        let until = (kind == Hall::Hotel && self.has_nights()).then(|| self.sleeps_until(hour));
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let character = &mut player.character;
        let is_well = character.health >= full.health && !player.fighter.injuries.any();
        if kind == Hall::Clinic && is_well {
            return "There is nothing wrong with you. Keep your money.".to_owned();
        }
        if player.inventory.money_cents < cents {
            return "You do not have the money for that.".to_owned();
        }
        if let Some(until) = until
            && let Some(cannot) = self.falls_asleep(peer, until, Bed::OutOfSight)
        {
            return cannot;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        let character = &mut player.character;
        player.inventory.money_cents -= cents;
        if matches!(kind, Hall::Clinic | Hall::Hotel) {
            character.health = full.health;
            player.fighter.injuries = ow_bodies::Injuries::default();
        }
        if matches!(kind, Hall::Hotel | Hall::Gym) {
            character.stamina_s = full.stamina_s;
            player.warmth = ow_character::Warmth::default();
        }
        self.town.halls.watch.paid += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player paid {} at a {}", money_text(cents), kind.title()),
        );
        match kind {
            Hall::Clinic => "There, all bandaged up. Take care of yourself.",
            Hall::Hotel => "You sleep like a stone, and feel as good as new.",
            Hall::Gym => "Good work! You are warmed up and have your breath back.",
            Hall::Church => "You light a candle. It is quiet here.",
            _ => "Thank you.",
        }
        .to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halls_open_by_day_and_somebody_is_always_at_a_clinic() {
        for hall in Hall::ALL {
            let (from, until) = hours(hall);
            assert!(from < until && is_open(hall, 12.0), "{hall:?}");
            assert!(!welcome(hall).is_empty());
        }
        assert!(is_open(Hall::Clinic, 3.0) && !is_open(Hall::Office, 3.0));
    }
}
