//! Other people's homes: ringing the bell and being let in, or breaking the door open.
//!
//! Any house whose front door is drawn has a bell, and so has a block of flats at its ground
//! floor. Whoever is in comes to the door and lets a visitor in or does not, as they are and as
//! the hour is. A door can be broken open as well. Then those at home run or stand up to whoever
//! did it, and call the police, and an alarm rings where there is one. Where nobody is in, no
//! alarm hangs and nobody sees it, nobody knows. A home stands open while somebody is near, and
//! only so many do at once.

use super::flats::HomeKey;
use super::property::House;
use super::residents::{About, Rooms, is_within};
use super::{Panel, Person, REACH_HEIGHT_M, apart, given, homes};
use crate::ServerContext;
use crate::play::server::bells::BellKind;
use crate::play::server::breach::BuildingKey;
use crate::play::server::{PlayServer, Player};
use ow_agents::{Caller, Deed, Offence, Stance, Standing, VisitRules, Welcome, is_asleep};
use ow_built::{FLATS_ON_A_STOREY, GeoPoint, HomeInside, HomeSpotKind, home_inside};
use ow_character::AT_EASE_C;
use ow_destruction::Material;
use ow_geo::Geodetic;
use ow_inventory::{Effect, money_text};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{TakenFrom, TakenPlace};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// Homes farther than this from a door take none of its room to stand open, in metres: whoever
/// visits them is not in sight.
const COUNTS_WITHIN_M: f64 = 250.0;
/// A home is forgotten, and its door shut, once nobody is within this of it, in metres.
const FORGOTTEN_BEYOND_M: f64 = 34.0;
/// How long a player is told what somebody at home says, in seconds.
const SAID_FOR_S: f64 = 6.0;
/// How near a bookcase or a wardrobe somebody looks through it, in metres.
const DRAWER_REACH_M: f64 = 1.0;
/// Somebody with less than this share of their health is hurt so that others see it.
const HURT_BELOW: f64 = 0.45;
/// The share of their health that sitting down with something to drink gives back.
const DRINK_HEALS: f64 = 0.2;
/// It rains on a visitor from this on, in millimetres an hour.
const RAIN_FROM_MM_H: f64 = 0.8;
/// How hard a shove against a door is to hear, in joules.
const SHOVE_J: f64 = 120.0;
/// What a flat's number is multiplied by for the number of the home, so that the homes over one
/// another have nothing in common.
const FLAT_SPREAD: u64 = 0x9E37_79B9_7F4A_7C15;
/// How far over or under a flat somebody is on another floor, in metres, and for how long nobody
/// has to have been on its floor until it is forgotten, in seconds: there may be many of them.
const FLOOR_APART_M: f64 = 2.5;
const FLAT_FORGOTTEN_AFTER_S: f64 = 20.0;
/// The same while somebody there is about to call the police, in seconds.
const FLAT_CALLS_WITHIN_S: f64 = 60.0;
/// What there may be in a drawer besides money.
const THINGS: [&str; 8] = [
    "torch",
    "water",
    "sweets",
    "sun-hat",
    "beach-towel",
    "fruit",
    "first-aid-kit",
    "sandwich",
];
/// What players are told, and what people at home say.
const DOOR_HOLDS: &str = "The door holds. Something heavy stands behind it.";
const NOBODY: &str = "Nobody answers.";
const RINGS: &str = "You ring the bell.";
const NO_BREATH: &str = "You are out of breath. Wait a moment.";
const WHO_IS_THAT: &str = "Who is that? Go away, or I call the police!";
const SHAKES: &str = "The door shakes, but it holds.";
const GIVES: &str = "The door gives way.";
const LATE_NOW: &str = "It is getting late. Good night, and get home safely!";
const GOODBYE: &str = "It was nice to have you here, but I have things to do now. Goodbye!";
const GET_OUT: &str = "I asked you to go. Get out!";
const CALLED: &str = "I have called the police!";
const MY_THINGS: &str = "Hey! Those are my things! Get out!";
const NOTHING: &str = "There is nothing in it worth taking.";
const OUTSIDE: &str = "Come in first.";
const HAD_ONE: &str = "You have just had something.";
const HERE_YOU_ARE: &str = "Of course. Here you are. Sit down for a while.";
const BY_BOOKCASE: &str = "Press E to look through the bookcase";
const BY_WARDROBE: &str = "Press E to look through the wardrobe";

/// What the people of a home do about somebody who should not be there.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Alarm {
    by: PeerId,
    /// What they tell the police of, and when.
    offence: Offence,
    calls_at_s: f64,
    /// Whether the police know.
    is_known: bool,
}

/// Somebody who has come in.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Guest {
    /// When they are asked to go, or have to be gone once they were, in seconds of play.
    until_s: f64,
    was_told: bool,
    had_drink: bool,
}

/// A home that somebody visits, or tries to.
struct Household {
    key: HomeKey,
    /// The step before its front door.
    door: Geodetic,
    /// Its number, which says who lives there.
    number: u64,
    /// Those who are in, and whether they were asleep when somebody came.
    who: Vec<(u64, bool)>,
    /// Who rang, and when somebody comes to the door, in seconds of play.
    rung: Option<(PeerId, f64)>,
    /// How far its door has given way, 1 when it does.
    gives: f64,
    /// Whether its door is to stand open.
    is_open: bool,
    /// Who let the visitor in.
    host: Option<u64>,
    /// Who broke the door open.
    broken_by: Option<PeerId>,
    /// Its rooms, once it stands open.
    inside: Option<HomeInside>,
    alarm: Option<Alarm>,
    guests: BTreeMap<PeerId, Guest>,
    /// Whether it has been sold and its people go.
    is_sold: bool,
    /// For how long nobody has been near, in seconds.
    alone_s: f64,
}

/// A home that stands open, for checks and tools.
#[derive(Debug, Clone, PartialEq)]
pub struct VisitedHome {
    /// The middle of its doorway on its floor.
    pub door: Geodetic,
    /// The compass direction that leads in by it, in radians.
    pub inward_rad: f64,
    /// Whether it is one of the flats of a larger building.
    pub is_flat: bool,
    /// Those at home: the number of each, where they are, and whether they sleep.
    pub people: Vec<(u64, Geodetic, bool)>,
    /// Where somebody stands to look through what there is to look through.
    pub drawers: Vec<Geodetic>,
}

/// What has come of visits to people's homes in a session, kept as a resource of the server's
/// world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VisitWatch {
    /// The doors with bells near the players: the step before each, the compass direction out of
    /// it in radians, how many are at home behind it now, and whether it is that of a flat.
    pub bells: Vec<(Geodetic, f64, usize, bool)>,
    /// The homes that stand open.
    pub homes: Vec<VisitedHome>,
    /// How many times nobody came to a door.
    pub unanswered: u32,
    /// How many times somebody let a visitor in.
    pub let_in: u32,
    /// How many times somebody did not.
    pub turned_away: u32,
    /// How many times a guest was asked to go.
    pub asked_to_go: u32,
    /// How many front doors were broken open.
    pub broken: u32,
    /// How many times those at home called the police.
    pub called: u32,
    /// How many drawers players have been through, and how many times somebody saw it.
    pub searched: u32,
    /// How many times somebody at home saw that.
    pub caught: u32,
}

/// The homes that players visit.
pub(in crate::play::server) struct Households {
    pub(in crate::play::server) rules: VisitRules,
    homes: Vec<Household>,
    watch: VisitWatch,
    ticks: u64,
}

/// A drawer of the home of a number as a place that things are taken from.
fn drawer_of(home: u64, index: usize) -> TakenPlace {
    TakenPlace {
        from: TakenFrom::Drawer,
        within: home,
        number: index as u64,
    }
}

/// How often what there is to know of homes is written down for checks, in ticks.
const WATCH_EVERY_TICKS: u64 = 10;

impl Households {
    pub(in crate::play::server) fn new(rules: VisitRules) -> Self {
        Self {
            rules,
            homes: Vec::new(),
            watch: VisitWatch::default(),
            ticks: 0,
        }
    }

    /// The homes whose front doors are to stand open for visitors.
    pub(super) fn open_homes(&self) -> impl Iterator<Item = HomeKey> + '_ {
        let open = self.homes.iter().filter(|home| home.is_open);
        open.map(|home| home.key)
    }

    /// The step before the street door of the home that a place is in.
    pub(super) fn step_before(&self, at: Geodetic) -> Option<Geodetic> {
        let mut homes = self.homes.iter().filter(|home| !home.is_sold);
        let is_in = |home: &&Household| {
            let inside = home.inside.as_ref();
            home.key.1 == 0 && inside.is_some_and(|inside| is_within(inside, at))
        };
        homes.find(is_in).map(|home| home.door)
    }

    fn at(&self, key: HomeKey) -> Option<&Household> {
        self.homes.iter().find(|home| home.key == key)
    }

    fn at_mut(&mut self, key: HomeKey) -> Option<&mut Household> {
        self.homes.iter_mut().find(|home| home.key == key)
    }
}

impl Household {
    /// Whether a player broke in or is here after they were told to go.
    fn minds(&self, peer: PeerId) -> bool {
        self.alarm.is_some_and(|alarm| alarm.by == peer)
    }
}

/// What the log says of the floor a home is on, where that is not the lowest.
fn floor_of((_, flat): HomeKey) -> String {
    let storey = usize::from(flat.saturating_sub(1)) / FLATS_ON_A_STOREY;
    if storey == 0 {
        return String::new();
    }
    format!(", on floor {}", storey + 1)
}

/// The number of the home behind a front door. The doors of flats lie over one another.
fn number_of(door: Geodetic, flat: u8) -> u64 {
    let place = homes::number_of(GeoPoint::new(door.longitude_deg(), door.latitude_deg()));
    place ^ u64::from(flat).wrapping_mul(FLAT_SPREAD)
}

/// What somebody says, with their name before it.
fn says(who: &Person, words: &str) -> String {
    format!("{}: {words}", given(&who.identity))
}

impl PlayServer {
    /// Whether homes have bells, and whose this is belongs to nobody who plays.
    fn has_people(&self, house: &House) -> bool {
        self.households.rules.enabled >= 0.5 && !self.is_owned(house.door)
    }

    /// Who is in the home behind a door now, and whether they sleep.
    fn who_is_in(&self, (door, flat): (Geodetic, u8), seconds: f64) -> Vec<(u64, bool)> {
        let rules = &self.households.rules;
        let hours = self.local_hours(seconds);
        let (day, hour) = ((hours / 24.0).floor() as i64, hours.rem_euclid(24.0));
        let family = self.town.life.who_now(number_of(door, flat), day);
        let all = rules.lives_in(family).into_iter();
        all.filter(|who| rules.is_in(*who, day, hour))
            // Whoever is still out in the street after running from their home is not in it.
            .filter(|who| !self.town.people.iter().any(|person| person.id == *who))
            .map(|who| (who, is_asleep(who, hour)))
            .collect()
    }

    /// The lines at the door of somebody's home that are about its people.
    pub(super) fn bell_lines(&self, house: &House) -> Vec<String> {
        let is_open = (self.households.at(house.home_key())).is_some_and(|home| home.is_open);
        if !self.has_people(house) || is_open {
            return Vec::new();
        }
        let first = if house.is_flat { 1 } else { 2 };
        vec![
            format!("{first} Ring the bell"),
            format!("{} Break the door open", first + 1),
        ]
    }

    /// Acts on the first or the second of those lines. Returns what came of it, or `None` when
    /// the panel is to close.
    pub(super) fn choose_at_bell(
        &mut self,
        peer: PeerId,
        house: &House,
        line: usize,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        if self.bell_lines(house).is_empty() {
            return Some(String::new());
        }
        let seconds = context.clock.simulated_seconds();
        let key = house.home_key();
        if self.households.at(key).is_none() {
            let who = self.who_is_in((house.door, house.flat), seconds);
            self.households.homes.push(Household {
                key,
                door: house.door,
                number: number_of(house.door, house.flat),
                who,
                rung: None,
                gives: 0.0,
                is_open: false,
                host: None,
                broken_by: None,
                inside: None,
                alarm: None,
                guests: BTreeMap::new(),
                is_sold: false,
                alone_s: 0.0,
            });
        }
        if line == 0 {
            self.ring_bell(peer, key, seconds)
        } else {
            self.shove_door(peer, house, context)
        }
    }

    fn ring_bell(&mut self, peer: PeerId, key: HomeKey, seconds: f64) -> Option<String> {
        let answers_in_s = self.households.rules.answers_in_s.max(0.0);
        let home = self.households.at_mut(key)?;
        if home.rung.is_none() {
            home.rung = Some((peer, seconds + answers_in_s));
        }
        let door = home.door.to_ecef();
        self.noise.make(NoiseKind::Beep, door, 0.0);
        Some(RINGS.to_owned())
    }

    /// Whether one more home may stand open hereabouts, and people could walk into this one.
    fn could_open(&mut self, key: HomeKey) -> bool {
        let Some(door) = self.households.at(key).map(|home| home.door) else {
            return false;
        };
        let is_near = |at: Geodetic| apart(door, at).0 < COUNTS_WITHIN_M;
        let homes = self.households.homes.iter();
        let open = homes.filter(|home| home.is_open && is_near(home.door));
        // Everyone who plays here has one more of their own.
        let players = self.players.values().filter(|player| is_near(player.place));
        let others = players.count().saturating_sub(1) as f64;
        let may = (open.count() as f64) < self.households.rules.most_open + others;
        // A flat that somebody is in stands open though nobody lives there now.
        let has_room = self.block_has_room(key);
        may && has_room && self.can_walk_in(key)
    }

    /// Has somebody come to a door where a player rang.
    fn answer_bell(&mut self, key: HomeKey, peer: PeerId, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let could_open = self.could_open(key);
        let Some(home) = self.households.at(key) else {
            return;
        };
        let door = home.door;
        // Whoever is up goes; else somebody gets up.
        let opener = home.who.iter().find(|(_, sleeps)| !sleeps);
        let opener = opener.or(home.who.first()).map(|(who, _)| *who);
        let is_scared = home.alarm.is_some();
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Some(who) = opener.filter(|_| could_open && !is_scared) else {
            self.households.watch.unanswered += 1;
            self.tell_at_door(peer, key, NOBODY.to_owned(), seconds);
            return;
        };
        let caller = Caller {
            stance: self.stance(player, who),
            is_hurt: player.character.health < self.character_rules.health * HURT_BELOW,
            is_sought: matches!(
                player.attention.standing(&self.town.law),
                Standing::Sought(_)
            ),
            is_in_rain: player.weather.rain_mm_h >= RAIN_FROM_MM_H,
        };
        let person = self.town.life.person(who, self.town.today);
        let welcome = self.households.rules.answers(&person.traits, &caller, hour);
        let said = format!("{}: {}", given(&person), welcome.words());
        self.noise.make(NoiseKind::Says, door.to_ecef(), 0.0);
        if !welcome.lets_in() {
            self.households.watch.turned_away += 1;
            self.tell_at_door(peer, key, said, seconds);
            return;
        }
        self.noise.make(NoiseKind::RoomDoor, door.to_ecef(), 0.0);
        self.households.watch.let_in += 1;
        if let Some(home) = self.households.at_mut(key) {
            home.is_open = true;
            home.host = Some(who);
            for (other, sleeps) in &mut home.who {
                *sleeps &= *other != who;
            }
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
            player.said = Some((said, seconds + SAID_FOR_S));
        }
        let why = match welcome {
            Welcome::Hurt => "somebody took a hurt player into their home",
            Welcome::Friend => "somebody let a friend who plays into their home",
            _ => "somebody let a player into their home",
        };
        let line = format!("{why}{}", floor_of(key));
        context.ports.telemetry.log(Severity::Info, "play", &line);
    }

    /// Tells a player something at a door: in the list they have open there, if they do.
    fn tell_at_door(&mut self, peer: PeerId, key: HomeKey, words: String, seconds: f64) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        match &mut player.panel {
            Panel::House { house, said, .. } if house.home_key() == key => *said = words,
            _ => player.said = Some((words, seconds + SAID_FOR_S)),
        }
    }

    /// Has a player throw themselves against a door, or strike it with what they carry.
    fn shove_door(
        &mut self,
        peer: PeerId,
        house: &House,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let key = house.home_key();
        let rules = self.households.rules;
        let seconds = context.clock.simulated_seconds();
        let catalogue = &self.town.catalogue;
        let player = self.players.get_mut(&peer)?;
        let takes_s = rules.shove_takes_s.max(0.0);
        if player.character.stamina_s < takes_s {
            return Some(NO_BREATH.to_owned());
        }
        player.character.stamina_s -= takes_s;
        let has_tool = player.inventory.stacks().iter().any(|stack| {
            let item = catalogue.get(&stack.item);
            item.is_some_and(|item| matches!(item.effect, Effect::Demolish | Effect::Fell))
        });
        let place = player.place;
        let kind = NoiseKind::Struck(Material::Wood, Material::Fabric);
        self.noise.make(kind, house.door.to_ecef(), SHOVE_J);
        let shoves = f64::from(rules.shoves(has_tool));
        let home = self.households.at_mut(key)?;
        let is_first = home.gives <= 0.0;
        home.gives += 1.0 / shoves;
        let gives = home.gives;
        let hears = home.who.first().map(|(who, _)| *who);
        if is_first && let Some(who) = hears {
            let person = self.town.life.person(who, self.town.today);
            self.raise_alarm(key, peer, Offence::BreakIn, seconds);
            self.noise.make(NoiseKind::Says, house.door.to_ecef(), 0.0);
            return Some(says_as(&person, WHO_IS_THAT));
        }
        if gives < 1.0 - 1e-6 {
            return Some(SHAKES.to_owned());
        }
        if !self.could_open(key) {
            return Some(DOOR_HOLDS.to_owned());
        }
        let home = self.households.at_mut(key)?;
        (home.is_open, home.broken_by) = (true, Some(peer));
        self.households.watch.broken += 1;
        let broke = NoiseKind::Broke(Material::Wood);
        self.noise.make(broke, house.door.to_ecef(), SHOVE_J);
        self.burglar_alarm(key.0, context);
        let is_known = self.bells.rings(BellKind::Burglar, key.0)
            || self.has_witness(place, context.ports.physics.as_ref());
        let follows = if is_known {
            if let Some(alarm) = self
                .households
                .at_mut(key)
                .and_then(|home| home.alarm.as_mut())
            {
                // Nobody tells the police twice.
                alarm.is_known = true;
            }
            self.offend(peer, Offence::BreakIn, context)
        } else {
            self.town.note_unseen();
            ""
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Closed;
            player.said = Some((format!("{GIVES}{follows}"), seconds + SAID_FOR_S));
        }
        let broke = "a player broke the front door of a home open";
        let line = format!("{broke}{}", floor_of(key));
        context.ports.telemetry.log(Severity::Info, "play", &line);
        None
    }

    /// Has the people of a home wake, and stand up to a player or run, and one of them call the
    /// police in a while.
    fn raise_alarm(&mut self, key: HomeKey, peer: PeerId, offence: Offence, seconds: f64) {
        let rules = self.households.rules;
        let regard = self.town.regard;
        let Some(home) = self.households.at_mut(key) else {
            return;
        };
        if home.is_sold || home.who.is_empty() {
            return;
        }
        for (_, sleeps) in &mut home.who {
            *sleeps = false;
        }
        if home.alarm.is_none() {
            home.alarm = Some(Alarm {
                by: peer,
                offence,
                calls_at_s: seconds + rules.calls_in_s.max(0.0),
                is_known: false,
            });
        }
        let who: Vec<u64> = home.who.iter().map(|(who, _)| *who).collect();
        if let Some(player) = self.players.get_mut(&peer) {
            for who in who {
                player.regard.note(who, Deed::Harmed, &regard);
            }
        }
        for person in &mut self.town.people {
            if person.is_at_home_in(key) {
                let about = if rules.stands_up(&person.identity.traits) {
                    About::Faces(peer)
                } else {
                    About::Leaves
                };
                person.is_about(about);
            }
        }
    }

    /// Whether somebody is at home in a building that something of is broken, and hears it: they
    /// tell the police of it.
    pub(in crate::play::server) fn is_heard_at_home(
        &mut self,
        building: BuildingKey,
        peer: PeerId,
        seconds: f64,
    ) -> bool {
        if self.households.rules.enabled < 0.5 {
            return false;
        }
        let Some((door, _)) = self.door_of(building) else {
            return false;
        };
        let key = (building, 0);
        if self.is_owned(door) {
            return false;
        }
        if self.households.at(key).is_none() {
            return !self.who_is_in((door, 0), seconds).is_empty();
        }
        let is_known = self
            .households
            .at(key)
            .is_some_and(|home| !home.who.is_empty());
        self.raise_alarm(key, peer, Offence::Damage, seconds);
        let home = self.households.at_mut(key);
        if let Some(alarm) = home.and_then(|home| home.alarm.as_mut())
            && alarm.offence == Offence::Damage
        {
            alarm.is_known = true;
        }
        is_known
    }

    /// Has the people of a house that a player has bought go.
    pub(super) fn moves_out(&mut self, key: HomeKey) {
        let Some(home) = self.households.at_mut(key) else {
            return;
        };
        home.is_sold = true;
        home.alarm = None;
        for person in &mut self.town.people {
            if person.is_at_home_in(key) {
                person.is_about(About::Leaves);
            }
        }
    }

    /// One tick of `dt` seconds of the homes that players visit.
    pub(in crate::play::server) fn step_households(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        self.households.ticks += 1;
        let ticks = self.households.ticks;
        self.forget_homes(dt, context);
        let keys: Vec<HomeKey> = self.households.homes.iter().map(|home| home.key).collect();
        for key in keys {
            let due = self.households.at_mut(key).and_then(|home| {
                let (peer, _) = home.rung.filter(|(_, at_s)| seconds >= *at_s)?;
                home.rung = None;
                (!home.is_open).then_some(peer)
            });
            if let Some(peer) = due {
                self.answer_bell(key, peer, context);
            }
            self.step_home(key, dt, context);
        }
        if ticks.is_multiple_of(WATCH_EVERY_TICKS) {
            self.watch_homes(seconds);
            context.world.insert_resource(self.households.watch.clone());
        }
    }

    /// Forgets the homes nobody is near any more, and those that are a player's now.
    fn forget_homes(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut gone: Vec<HomeKey> = Vec::new();
        for home in &mut self.households.homes {
            // No officer who looks for somebody inside is shut in.
            let players = self.players.values().map(|player| player.place);
            let mut places = players.chain(self.town.officers_inside());
            let is_flat = home.key.1 != 0;
            let is_by = places.any(|at| {
                let (away_m, up_m) = apart(at, home.door);
                away_m < FORGOTTEN_BEYOND_M && (!is_flat || up_m.abs() < FLOOR_APART_M)
            });
            home.alone_s = if is_by { 0.0 } else { home.alone_s + dt };
            // Whoever is about to call the police does so.
            let calls = home.alarm.is_some_and(|alarm| !alarm.is_known) && !home.who.is_empty();
            let after_s = if calls {
                FLAT_CALLS_WITHIN_S
            } else {
                FLAT_FORGOTTEN_AFTER_S
            };
            let is_near = is_by || is_flat && home.alone_s < after_s;
            let is_left = home.is_sold
                && !self
                    .town
                    .people
                    .iter()
                    .any(|person| person.is_at_home_in(home.key));
            let has_fallen = self.ground.has_fallen(home.key.0.0, home.key.0.1);
            if !is_near || is_left || has_fallen {
                gone.push(home.key);
            }
        }
        if gone.is_empty() {
            return;
        }
        self.households
            .homes
            .retain(|home| !gone.contains(&home.key));
        self.town.people.retain_mut(|person| {
            let is_gone = person.stay().is_some_and(|stay| gone.contains(&stay.key));
            if is_gone {
                person.vanish(context.ports.physics.as_mut(), context.world);
            }
            !is_gone
        });
    }

    fn step_home(&mut self, key: HomeKey, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        self.opens_up(key, context);
        let Some(home) = self.households.at_mut(key) else {
            return;
        };
        let Some(inside) = home.inside.take() else {
            // Whoever is behind a shut door calls the police all the same.
            self.calls_police(key, None, context);
            return;
        };
        let (host, is_sold, broken_by) = (home.host, home.is_sold, home.broken_by);
        let mut rooms = Rooms {
            key,
            inside: &inside,
            has_guest: false,
            players: &[],
        };
        let players: Vec<(PeerId, Geodetic)> = self
            .players
            .iter()
            .filter(|(_, player)| rooms.holds(player.place))
            .map(|(peer, player)| (*peer, player.place))
            .collect();
        rooms.has_guest = !players.is_empty();
        rooms.players = &players;
        let talking = self.talked_to();
        self.town
            .step_residents(dt, &rooms, &talking, &self.ground, context.world);
        if !is_sold {
            for (peer, _) in &players {
                if broken_by.is_some() && self.is_quiet_at(key) {
                    // A friend who comes in after them is no better.
                    self.raise_alarm(key, *peer, Offence::BreakIn, seconds);
                }
                self.is_guest(
                    key,
                    *peer,
                    (host, broken_by.is_some()),
                    (hour, seconds),
                    context,
                );
            }
            self.guests_outside(key, &players, seconds);
            self.is_harmed(key, &players, seconds);
            self.calls_police(key, Some(&players), context);
        }
        if let Some(home) = self.households.at_mut(key) {
            home.inside = Some(inside);
        }
    }

    /// Whether somebody is at home there whom nothing has alarmed yet.
    fn is_quiet_at(&self, key: HomeKey) -> bool {
        self.households
            .at(key)
            .is_some_and(|home| home.alarm.is_none() && !home.who.is_empty())
    }

    /// Puts the people of a home into it once its door stands open.
    fn opens_up(&mut self, key: HomeKey, context: &mut ServerContext<'_>) {
        let ((id, building), flat) = key;
        let record = self.ground.open_record(id, building);
        let Some(home) = self.households.at_mut(key) else {
            return;
        };
        let Some(record) = record.filter(|_| home.is_open && home.inside.is_none()) else {
            return;
        };
        let tile = self.ground.built_tile(id);
        let Some(inside) = tile.and_then(|tile| home_inside(tile, building, record, flat)) else {
            return;
        };
        let rooms = Rooms {
            key,
            inside: &inside,
            has_guest: false,
            players: &[],
        };
        self.town
            .are_at_home(&home.who, home.host, &rooms, context.world);
        home.inside = Some(inside);
        if let Some(alarm) = home.alarm {
            let rules = self.households.rules;
            for person in &mut self.town.people {
                if person.is_at_home_in(key) {
                    let stands = rules.stands_up(&person.identity.traits);
                    person.is_about(if stands {
                        About::Faces(alarm.by)
                    } else {
                        About::Leaves
                    });
                }
            }
        }
    }

    /// Somebody at home who is up and could say something: whoever let the visitor in, if they
    /// are.
    fn speaker(&self, key: HomeKey, host: Option<u64>) -> Option<&Person> {
        let up = |person: &&Person| {
            person.is_at_home_in(key) && !person.composure.is_down() && !person.is_asleep()
        };
        let mut people = self.town.people.iter().filter(up);
        let hosts = people.clone().find(|person| Some(person.id) == host);
        hosts.or_else(|| people.next())
    }

    /// Has somebody say something to a player.
    fn told_by(&mut self, peer: PeerId, words: String, at: Geodetic, seconds: f64) {
        self.noise.make(NoiseKind::Says, at.to_ecef(), 0.0);
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((words, seconds + SAID_FOR_S));
        }
    }

    /// Goes on with somebody's time as a guest.
    fn is_guest(
        &mut self,
        key: HomeKey,
        peer: PeerId,
        (host, is_broken): (Option<u64>, bool),
        (hour, seconds): (f64, f64),
        context: &mut ServerContext<'_>,
    ) {
        if is_broken {
            return;
        }
        let rules = self.households.rules;
        let stance = match (host, self.players.get(&peer)) {
            (Some(host), Some(player)) => self.stance(player, host),
            _ => Stance::Stranger,
        };
        let speaker = self.speaker(key, host).map(|person| {
            let friendly = if rules.is_late(hour) {
                LATE_NOW
            } else {
                GOODBYE
            };
            (says(person, friendly), person.place)
        });
        let Some(home) = self.households.at_mut(key) else {
            return;
        };
        let guest = home.guests.entry(peer).or_insert(Guest {
            until_s: seconds + rules.may_stay_s(stance),
            was_told: false,
            had_drink: false,
        });
        if guest.was_told {
            if seconds >= guest.until_s && home.alarm.is_none() {
                let words = self
                    .speaker(key, host)
                    .map(|person| (says(person, GET_OUT), person.place));
                self.raise_alarm(key, peer, Offence::Trespass, seconds);
                if let Some((words, at)) = words {
                    self.told_by(peer, words, at, seconds);
                }
            }
            return;
        }
        // Whoever came in late, being hurt or a friend, is not sent out again at once.
        let is_over = seconds >= guest.until_s;
        if let Some((words, at)) = speaker.filter(|_| is_over && home.alarm.is_none()) {
            guest.was_told = true;
            guest.until_s = seconds + rules.goes_within_s.max(0.0);
            self.households.watch.asked_to_go += 1;
            self.told_by(peer, words, at, seconds);
            let line = "a guest was asked to go";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
    }

    /// Whoever was told to go and went has as long again when they come back.
    fn guests_outside(&mut self, key: HomeKey, players: &[(PeerId, Geodetic)], seconds: f64) {
        let goes_within_s = self.households.rules.goes_within_s.max(0.0);
        if let Some(home) = self.households.at_mut(key) {
            for (peer, guest) in &mut home.guests {
                if guest.was_told && !players.iter().any(|(other, _)| other == peer) {
                    guest.until_s = seconds + goes_within_s;
                }
            }
        }
    }

    /// Has the others in a home know when somebody in it comes to harm.
    fn is_harmed(&mut self, key: HomeKey, players: &[(PeerId, Geodetic)], seconds: f64) {
        if !self.is_quiet_at(key) {
            return;
        }
        let mut people = self.town.people.iter();
        let harmed = people.find(|person| person.is_at_home_in(key) && person.foe.is_some());
        let mut hurt = self.town.people.iter().filter(|person| {
            person.is_at_home_in(key) && (person.composure.is_down() || person.foe.is_some())
        });
        let by = harmed.and_then(|person| person.foe);
        let by = by.or_else(|| hurt.next().and(players.first()).map(|(peer, _)| *peer));
        if let Some(peer) = by {
            self.raise_alarm(key, peer, Offence::Trespass, seconds);
        }
    }

    /// Has somebody of a home call the police once they have had the time, if any of them is on
    /// their feet.
    fn calls_police(
        &mut self,
        key: HomeKey,
        players: Option<&[(PeerId, Geodetic)]>,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let Some(home) = self.households.at(key) else {
            return;
        };
        let due = home
            .alarm
            .filter(|alarm| !alarm.is_known && seconds >= alarm.calls_at_s);
        let Some(alarm) = due else {
            return;
        };
        let who: Vec<u64> = home.who.iter().map(|(who, _)| *who).collect();
        let caller = self
            .town
            .people
            .iter()
            .find(|person| who.contains(&person.id) && !person.composure.is_down());
        let words = caller.map(|person| (says(person, CALLED), person.place));
        if words.is_none() && players.is_some() {
            // All of them are down.
            return;
        }
        if let Some(alarm) = self
            .households
            .at_mut(key)
            .and_then(|home| home.alarm.as_mut())
        {
            alarm.is_known = true;
        }
        self.households.watch.called += 1;
        let follows = self.offend(alarm.by, alarm.offence, context);
        let door = self.households.at(key).map(|home| home.door);
        let (words, at) = match (words, door) {
            (Some((words, at)), _) => (format!("{words}{follows}"), at),
            (None, Some(door)) => (follows.trim().to_owned(), door),
            _ => return,
        };
        if !words.is_empty() {
            self.told_by(alarm.by, words, at, seconds);
        }
        let line = "somebody at home called the police about a player";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    /// The bookcase or the wardrobe of somebody else's home within reach of a player: which home,
    /// the number of the place, and what it is.
    fn drawer_near(&self, player: &Player, seconds: f64) -> Option<(HomeKey, usize, HomeSpotKind)> {
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let homes = self.households.homes.iter().filter(|home| !home.is_sold);
        let mut near: Option<(f64, HomeKey, usize, HomeSpotKind)> = None;
        for home in homes {
            let spots = home.inside.iter().flat_map(|inside| &inside.spots);
            for (index, spot) in spots.enumerate() {
                let holds_things =
                    matches!(spot.kind, HomeSpotKind::Bookcase | HomeSpotKind::Wardrobe);
                if !holds_things || self.takings.on(drawer_of(home.number, index), day) > 0 {
                    continue;
                }
                let (away_m, up_m) = apart(player.place, Geodetic::from_ecef(spot.at));
                let is_near = away_m <= DRAWER_REACH_M && up_m.abs() < REACH_HEIGHT_M;
                if is_near && near.is_none_or(|(known_m, ..)| away_m < known_m) {
                    near = Some((away_m, home.key, index, spot.kind));
                }
            }
        }
        near.map(|(_, key, index, kind)| (key, index, kind))
    }

    /// What the use control would do with a bookcase or a wardrobe in somebody else's home.
    pub(super) fn drawer_prompt(&self, player: &Player, seconds: f64) -> Option<String> {
        let (.., kind) = self.drawer_near(player, seconds)?;
        let words = if kind == HomeSpotKind::Bookcase {
            BY_BOOKCASE
        } else {
            BY_WARDROBE
        };
        Some(words.to_owned())
    }

    /// The use control by one of them. Returns whether the press was used up.
    pub(super) fn use_drawer(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let place = player.place;
        let Some((key, index, _)) = self.drawer_near(player, seconds) else {
            return false;
        };
        let Some(home) = self.households.at(key) else {
            return false;
        };
        let (number, minds) = (home.number, home.minds(peer));
        self.takings.take(drawer_of(number, index), day);
        self.households.watch.searched += 1;
        let drawer = self.households.rules.drawer(number, index, day);
        let thing = drawer
            .thing
            .and_then(|roll| THINGS.get((roll % THINGS.len() as u64) as usize))
            .copied();
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        player.inventory.money_cents = player.inventory.money_cents.saturating_add(drawer.cents);
        let thing = thing.filter(|item| {
            let added = player.inventory.add(item, 1, &self.town.catalogue);
            if added.is_ok() {
                player.inventory.mark_stolen(item, 1);
            }
            added.is_ok()
        });
        let name = thing.map(|item| self.name_of(item).to_owned());
        let found = match (drawer.cents > 0, &name) {
            (true, Some(name)) => {
                format!("You take {} and this: {name}.", money_text(drawer.cents))
            }
            (true, None) => format!("You take {}.", money_text(drawer.cents)),
            (false, Some(name)) => format!("You take this: {name}."),
            (false, None) => NOTHING.to_owned(),
        };
        let within_m = self.households.rules.sees_theft_m;
        let seen = self.town.people.iter().find(|person| {
            let (away_m, up_m) = apart(person.place, place);
            person.is_at_home_in(key)
                && !person.is_asleep()
                && !person.composure.is_down()
                && away_m <= within_m
                && up_m.abs() < REACH_HEIGHT_M
        });
        let seen = seen.map(|person| {
            let words = says(person, MY_THINGS);
            (words, person.place)
        });
        if let Some((words, at)) = seen.filter(|_| !minds) {
            self.households.watch.caught += 1;
            self.raise_alarm(key, peer, Offence::Theft, seconds);
            self.told_by(peer, format!("{found} {words}"), at, seconds);
        } else if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((found, seconds + SAID_FOR_S));
        }
        let line = "a player went through what somebody keeps at home";
        context.ports.telemetry.log(Severity::Info, "play", line);
        true
    }

    /// Whether somebody is at home, where they may offer something to drink.
    pub(super) fn is_a_host(&self, id: u64) -> bool {
        let mut people = self.town.people.iter();
        people.any(|person| person.id == id && person.stay().is_some())
    }

    /// Asks somebody at home for something to drink. Returns what they say.
    pub(super) fn ask_for_drink(&mut self, peer: PeerId, id: u64) -> String {
        let mut people = self.town.people.iter();
        let person = people.find(|person| person.id == id);
        let Some(key) = person.and_then(|person| person.stay()).map(|stay| stay.key) else {
            return String::new();
        };
        let Some(guest) = self
            .households
            .at_mut(key)
            .and_then(|home| home.guests.get_mut(&peer))
        else {
            return OUTSIDE.to_owned();
        };
        if guest.had_drink {
            return HAD_ONE.to_owned();
        }
        guest.had_drink = true;
        let (full_s, full) = (self.character_rules.stamina_s, self.character_rules.health);
        if let Some(player) = self.players.get_mut(&peer) {
            let character = &mut player.character;
            character.stamina_s = full_s;
            character.health = (character.health + full * DRINK_HEALS).min(full);
            player.warmth.body_c = AT_EASE_C;
        }
        HERE_YOU_ARE.to_owned()
    }

    fn watch_homes(&mut self, seconds: f64) {
        let bells: Vec<(Geodetic, f64, usize, bool)> = if self.households.rules.enabled < 0.5 {
            Vec::new()
        } else {
            let near = self.bells_near();
            near.into_iter()
                .map(|house| {
                    let count = self.who_is_in((house.door, house.flat), seconds).len();
                    (house.door, house.outward_rad, count, house.is_flat)
                })
                .collect()
        };
        let homes = self.households.homes.iter().filter_map(|home| {
            let inside = home.inside.as_ref()?;
            let people = self.town.people.iter();
            Some(VisitedHome {
                door: Geodetic::from_ecef(inside.door),
                inward_rad: inside.inward_rad,
                is_flat: home.key.1 != 0 || self.is_a_flat(home.key.0),
                people: people
                    .filter(|person| person.is_at_home_in(home.key))
                    .map(|person| (person.id, person.place, person.is_asleep()))
                    .collect(),
                drawers: (inside.spots.iter())
                    .filter(|spot| {
                        matches!(spot.kind, HomeSpotKind::Bookcase | HomeSpotKind::Wardrobe)
                    })
                    .map(|spot| Geodetic::from_ecef(spot.at))
                    .collect(),
            })
        });
        let homes = homes.collect();
        let watch = &mut self.households.watch;
        (watch.bells, watch.homes) = (bells, homes);
    }
}

/// The same as [`says`] for somebody who is not to be seen.
fn says_as(who: &ow_agents::Identity, words: &str) -> String {
    format!("{}: {words}", given(who))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;

    #[test]
    fn everything_said_at_a_door_is_in_every_book() {
        let welcomes = [
            Welcome::ComeIn,
            Welcome::OutOfRain,
            Welcome::Hurt,
            Welcome::Friend,
            Welcome::NotToday,
            Welcome::TooLate,
            Welcome::KnowsYou,
            Welcome::Sought,
        ];
        let mut lines: Vec<String> = [
            DOOR_HOLDS,
            NOBODY,
            RINGS,
            NO_BREATH,
            WHO_IS_THAT,
            SHAKES,
            GIVES,
            LATE_NOW,
            GOODBYE,
            GET_OUT,
            CALLED,
            MY_THINGS,
            NOTHING,
            OUTSIDE,
            HAD_ONE,
            HERE_YOU_ARE,
            BY_BOOKCASE,
            BY_WARDROBE,
            "Press E at the door of these flats",
            "The front door of a flat on the ground floor.",
            "Press E at the door of flat 302",
            "The front door of flat 302.",
            "The street door of these flats.",
            "1 Go in",
            "2 Ring the bell",
            "3 Break the door open",
            "5 Could I have something to drink?",
            "You take $12.50.",
            "You take $12.50 and this: Torch.",
            "You take this: Torch.",
            "You take this: Torch. Ana: Hey! Those are my things! Get out!",
            "Ana: I have called the police! An officer is on the way.",
            "The door gives way. A police car is on its way.",
            "An officer stopped you for breaking into a home.",
            "An officer stopped you for staying in a home uninvited.",
            "An officer stopped you for taking what is not yours.",
        ]
        .map(str::to_owned)
        .to_vec();
        lines.extend(welcomes.map(|welcome| format!("Ana: {}", welcome.words())));
        for line in &lines {
            let spanish = Language::Spanish.line(line);
            assert!(spanish != *line, "{line}");
            // Names and keys are the same in every language.
            let arabic = Language::Arabic
                .line(line)
                .replace("Ana", "")
                .replace('E', "");
            let missed = arabic.contains(|letter: char| letter.is_ascii_alphabetic());
            assert!(!missed, "{line}: {arabic}");
        }
    }
}
