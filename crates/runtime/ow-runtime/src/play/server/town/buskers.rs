//! People who play the guitar outside shops, and those who stop to listen, to
//! them, to a band or at a market.
//!
//! Whether somebody plays outside a shop follows from the shop and the hour
//! alone. They are people like any other: they talk, they run from trouble,
//! and when their turn is over they walk on. Some of those who walk by come
//! and stand before them for a while, and some of these leave a coin.

use super::super::traffic::PATH_WITHIN_M;
use super::chats::Chat;
use super::gates::{WAITS_AT, looks_to};
use super::moving::Moves;
use super::parties::{Beside, Halt};
use super::residents::Stay;
use super::riders::nearest_path;
use super::street_turns::StreetTurns;
use super::streets::StreetMap;
use super::visits::Visit;
use super::{
    APPEAR_WITHIN_M, INDOORS_BEYOND_M, Person, Premises, REACH_HEIGHT_M, ShopUnit, Town, apart,
    apart_within, inside, is_by_a_car, offset,
};
use super::{mail, nights, onlook};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_agents::{Composure, Deed, Seen, share_outdoors};
use ow_built::{Building, GeoPoint};
use ow_economy::ShopKind;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::money_text;
use ow_math::{DVec3, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, ServerArea, StandIn};

/// How far to either side of a shop's door they stand, in metres, the first
/// choice first, and how far before its wall.
const ASIDE_M: [f64; 4] = [2.4, -2.4, 3.4, -3.4];
const BEFORE_WALL_M: f64 = 0.8;
/// How far they stay from the door of another shop, in metres.
const CLEAR_OF_DOORS_M: f64 = 1.8;
/// The most the ground there may be above or below the shop's floor, in
/// metres.
const LEVEL_WITHIN_M: f64 = 1.2;
/// Where those who listen stand: how far to the side of straight ahead, in
/// radians, and how far off, in metres.
const LISTENS_AT: [(f64, f64); 8] = [
    (0.55, 2.7),
    (-0.6, 2.6),
    (1.0, 2.5),
    (-1.05, 2.7),
    (0.2, 3.4),
    (-0.25, 3.5),
    (1.35, 3.0),
    (-1.35, 3.0),
];
/// How far off a building's first corner may be for its walls to be looked at,
/// in degrees: a few hundred metres.
const LOOKED_AT_DEG: f64 = 0.003;
/// How far to one side of a place every corner of a building has to be for it
/// to be ruled out, in degrees: more than a map in degrees and one in metres
/// differ over a few hundred metres, which is less than a centimetre.
const ASIDE_DEG: f64 = 0.000_001;
/// Less than a degree of latitude is anywhere, in metres.
const LEAST_M_PER_DEG: f64 = 110_000.0;
/// More than a degree of latitude, or of longitude, is anywhere, in metres.
const MOST_M_PER_DEG: f64 = 112_000.0;
/// Where those who look a stall over stand, likewise from its keeper.
const STANDS_AT: [(f64, f64); 3] = [(-0.3, 2.0), (0.32, 2.05), (0.0, 1.95)];
/// How near a stall those who walk by see what it has, in metres.
const SEES_WITHIN_M: f64 = 6.5;
/// Where those who buy from an ice cream truck stand in line, along its side from the window
/// towards its back and out from it, in metres. Before the window itself there is room for a
/// player.
const IN_LINE_M: [(f64, f64); 5] = [
    (0.75, 0.8),
    (1.55, 1.0),
    (2.4, 0.85),
    (3.2, 1.05),
    (4.05, 0.9),
];
/// How near their place someone is in it, in metres.
const THERE_M: f64 = 0.4;
/// How near a stage those who walk by decide whether to stay, in metres.
const HEARS_WITHIN_M: f64 = 24.0;
/// How many rows the crowd before a stage has at most, how many stand in one,
/// how far from the middle of the stage the first is, and how far apart rows
/// and people are, in metres.
const CROWD_ROWS: usize = 5;
const CROWD_ACROSS: usize = 9;
const CROWD_FROM_M: f64 = 4.9;
const CROWD_APART_M: f64 = 1.25;
/// How far behind the middle of a stage, how far beyond the first row of its crowd and how far to
/// either side no stall stands, in metres.
const STAGE_NEEDS_M: (f64, f64, f64) = (4.0, 6.0, 7.0);
/// The case for coins: where its middle is before their feet, in metres, and the colour of its
/// leather.
const CASE_AHEAD_M: f64 = 1.05;
const LEATHER: [f32; 4] = [0.03, 0.025, 0.022, 1.0];

/// What someone has to do with music on the street.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Music {
    /// They play, in the turn of this number, with these things before them.
    Plays { turn: u64, things: Vec<Entity> },
    /// They listen to someone, or look a stall over.
    Stops {
        /// The number of whoever plays, or of the stall.
        to: u64,
        /// Which of the places before them is theirs.
        place: usize,
        at: Geodetic,
        /// Which way to look, as a compass direction in radians.
        faces_rad: f64,
        /// How much longer they stay, in seconds.
        left_s: f64,
        /// What they leave as they go, in cents.
        leaves_cents: i64,
        kind: StageKind,
        /// Whether they film it with their phone.
        films: bool,
    },
    /// They bring the mail along a road.
    Rounds(mail::Round),
    /// They go into a shop.
    Visits(Visit),
    /// They talk with somebody they know.
    Chats(Chat),
    /// They walk with somebody.
    Beside(Beside),
    /// They stand with those who walk with them: to take a picture, or to tell them something.
    Halts(Halt),
    /// They carry things into a house or out of it.
    Moves(Moves),
    /// They come out of their house.
    SetsOut,
    /// They are in their home, where somebody visits them.
    AtHome(Box<Stay>),
    /// Going back to the path they walk along.
    Leaves,
}

/// What people stop for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum StageKind {
    /// Someone who plays the guitar.
    Guitar,
    /// A stall of a market.
    Stall,
    /// A band.
    Concert,
    /// A film crew at work.
    Film,
    /// The window of an ice cream truck that sells.
    IceCream,
    /// The gate of a school, where grown-ups wait.
    Gate,
    /// A bar that is open late, where people stand and talk.
    Bar,
    /// Something that has happened, and how far off people stay, in metres.
    Sight(u8),
}

/// Someone who plays, a stall or a band: what people stop for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Stage {
    pub(super) id: u64,
    pub(super) at: Geodetic,
    /// The compass direction it faces, in radians.
    pub(super) faces_rad: f64,
    pub(super) kind: StageKind,
}

impl Stage {
    /// How many places there are before it.
    pub(super) fn places(&self) -> usize {
        match self.kind {
            StageKind::Guitar => LISTENS_AT.len(),
            StageKind::Stall => STANDS_AT.len(),
            StageKind::Concert | StageKind::Film => CROWD_ROWS * CROWD_ACROSS,
            StageKind::IceCream => IN_LINE_M.len(),
            StageKind::Gate => WAITS_AT.len(),
            StageKind::Bar => nights::PLACES,
            StageKind::Sight(_) => onlook::ROUND * onlook::ROWS,
        }
    }

    /// A place before it, by how far to the side of straight ahead it is, in
    /// radians, and how far off, in metres.
    fn place_at(&self, place: usize) -> (f64, f64) {
        let known: &[(f64, f64)] = match self.kind {
            StageKind::Guitar => &LISTENS_AT,
            StageKind::Stall => &STANDS_AT,
            StageKind::Gate => &WAITS_AT,
            StageKind::Concert | StageKind::Film => return in_the_crowd(place),
            StageKind::IceCream => {
                let at = IN_LINE_M.get(place).copied().unwrap_or(IN_LINE_M[0]);
                return (at.0.atan2(at.1), hypot(at.0, at.1));
            }
            StageKind::Bar => {
                let (aside_rad, away_m, _) = nights::stands_at(place);
                return (aside_rad, away_m);
            }
            StageKind::Sight(off_m) => return onlook::round_it(place, off_m),
        };
        known.get(place).copied().unwrap_or((0.0, 2.0))
    }

    /// Whether a band's stage or those who listen to it take up the place of a stall.
    pub(super) fn needs(&self, stall: Geodetic) -> bool {
        let to = LocalFrame::at(self.at).to_local(stall.to_ecef());
        let (sin, cos) = self.faces_rad.sin_cos();
        let (ahead_m, aside_m) = (to.x * sin - to.z * cos, to.x * cos + to.z * sin);
        (-STAGE_NEEDS_M.0..CROWD_FROM_M + STAGE_NEEDS_M.1).contains(&ahead_m)
            && aside_m.abs() < STAGE_NEEDS_M.2
    }

    /// Whether a place is on the side it faces.
    pub(super) fn is_before(&self, place: Geodetic) -> bool {
        let to = LocalFrame::at(self.at).to_local(place.to_ecef());
        to.x * self.faces_rad.sin() - to.z * self.faces_rad.cos() > 0.0
    }

    /// Where the place of a number before it is, and which way to look there.
    pub(super) fn spot(&self, place: usize) -> (Geodetic, f64) {
        let (aside_rad, away_m) = self.place_at(place);
        let way = self.faces_rad + aside_rad;
        let frame = LocalFrame::at(self.at);
        let (east, north) = (way.sin() * away_m, way.cos() * away_m);
        let at = offset(&frame, east, north, self.at.height_m);
        if self.kind == StageKind::Gate {
            return (at, self.faces_rad + looks_to(place));
        }
        if self.kind == StageKind::Bar {
            return (at, self.faces_rad + nights::stands_at(place).2);
        }
        (at, way + std::f64::consts::PI)
    }
}

/// Where a place in the crowd before a stage is, from the middle of the first
/// row outwards and back: how far to the side of straight ahead, in radians,
/// and how far from the middle of the stage, in metres.
fn in_the_crowd(place: usize) -> (f64, f64) {
    let (row, number) = (place / CROWD_ACROSS, place % CROWD_ACROSS);
    // 0, 1, -1, 2, -2 and so on, and no two rows alike.
    let side = if number.is_multiple_of(2) { -0.5 } else { 0.5 };
    let step = (number as f64 / 2.0).ceil() * side * 2.0;
    let uneven = ((place * 7 + row * 3) % 5) as f64 / 5.0 - 0.4;
    let aside_m = (step + uneven * 0.5) * CROWD_APART_M;
    let ahead_m = CROWD_FROM_M + (row as f64 + uneven * 0.4) * CROWD_APART_M;
    (aside_m.atan2(ahead_m), hypot(aside_m, ahead_m))
}

impl Music {
    /// Someone stops before a stage, at the place of a number, for so many
    /// seconds, and leaves so many cents.
    pub(super) fn stops(
        stage: &Stage,
        place: usize,
        (at, faces_rad): (Geodetic, f64),
        left_s: f64,
        leaves_cents: i64,
    ) -> Self {
        Self::Stops {
            to: stage.id,
            place,
            at,
            faces_rad,
            left_s,
            leaves_cents,
            kind: stage.kind,
            films: false,
        }
    }
}

/// What there has been of music and markets on the streets of a session, for checks and
/// tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StreetWatch {
    /// How many people play now.
    pub playing: usize,
    /// How many stand and listen now.
    pub listening: usize,
    /// How many times somebody has begun to play.
    pub begun: u32,
    /// How many times somebody has stopped.
    pub ended: u32,
    /// What people from the streets have left, in cents.
    pub left_cents: i64,
    /// What players have given, in cents.
    pub given_cents: i64,
    /// How many times a market was set up.
    pub markets: u32,
    /// How many stalls are out now.
    pub stalls: usize,
    /// How many food trucks are there now.
    pub trucks: usize,
    /// How many yard sales are held now.
    pub yard_sales: usize,
    /// How many stand before a stall or a truck now.
    pub browsing: usize,
    /// How many times someone from the street has stopped at a stall.
    pub browsed: u32,
    /// How many times a band has begun to play.
    pub concerts: u32,
    /// How many stand before a stage now.
    pub crowd: usize,
    /// How many times someone from the street has joined them.
    pub joined: u32,
    /// How many times a film crew has set up.
    pub shoots: u32,
    /// How many stand and watch one now.
    pub watching: usize,
    /// How many times a player was in the scene to its end.
    pub extras: u32,
    /// How many people look on now where something has happened, or are on their way.
    pub onlookers: usize,
    /// How many of them hold a phone up to film it.
    pub filming: usize,
    /// How many times someone has stopped to look on.
    pub looked_on: u32,
    /// How many from the street are at the window of an ice cream truck or in line, or on
    /// their way there.
    pub buying: usize,
    /// How many people bring the mail to houses now.
    pub carriers: usize,
    /// How many times somebody has come out with it.
    pub carriers_out: u32,
    /// How many houses have had theirs.
    pub mail_brought: u32,
    /// The festival that is held now.
    pub festival: Option<ow_agents::Festival>,
    /// How many garlands hang over the streets now.
    pub garlands: usize,
    /// How many times a street was hung with them.
    pub decked: u32,
    /// How many have come out of their houses for one.
    pub came_out: u32,
    /// How many of them have bought one.
    pub ice_creams: u32,
}

/// A moment on the streets of one place, as it matters to whoever plays there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Turn {
    /// Which turn at playing it is, and whether anyone plays in it.
    pub(super) number: u64,
    pub(super) plays: bool,
    /// Whether markets are held.
    pub(super) has_market: bool,
    /// Whether food trucks are where they stop.
    pub(super) has_trucks: bool,
    /// The day it is, if there are yard sales.
    pub(super) yard_sales: Option<u64>,
    /// How many houses of the day have had their mail, if any is brought.
    pub(super) mail: Option<u64>,
    /// Whether concerts are.
    pub(super) has_concert: bool,
    /// Whether films are shot.
    pub(super) has_film: bool,
    /// Whether there is a race.
    pub(super) race: Option<ow_agents::RaceMorning>,
    /// Whether guides show people round.
    pub(super) has_tours: bool,
    /// The share of those who live there who are out and about.
    pub(super) out_share: f64,
    /// The festival that is held.
    pub(super) festival: Option<ow_agents::Held>,
    /// How many of those who would go out the weather lets out, from 0 to 1.
    pub(super) outdoors: f64,
}

impl Turn {
    /// What stands in the streets that have markets, if anything does.
    pub(super) fn on_stage(&self) -> Option<StageKind> {
        if self.has_concert {
            Some(StageKind::Concert)
        } else {
            // The stalls are where the crew would be.
            (self.has_film && !self.has_market).then_some(StageKind::Film)
        }
    }
}

/// The number of a shop that buskers are chosen by.
pub(super) fn number_of(unit: &ShopUnit) -> u64 {
    u64::from(unit.seed) ^ (u64::from(unit.tile.x) << 32) ^ (u64::from(unit.tile.y) << 48)
}

/// Whether a place is on the part of a road that cars use.
pub(super) fn is_on_road(stretches: &StreetMap, at: Geodetic) -> bool {
    let place = at.to_ecef();
    stretches
        .by(at)
        .any(|(_, _, stretch)| stretch.is_driven_at(place))
}

impl Person {
    /// Whether they stand in their place before a band, or have it for their
    /// part in a mission.
    pub(super) fn dances(&self) -> bool {
        self.poses == ow_scenario::Pose::Dances
            || matches!(
                self.music,
                Some(Music::Stops { kind: StageKind::Concert, at, .. })
                    if apart(self.place, at).0 < THERE_M
            )
    }

    /// Whether they are at a place, near enough to be in it.
    pub(super) fn is_at(&self, at: Geodetic) -> bool {
        apart(self.place, at).0 < THERE_M
    }

    /// Where they stand or are to stand to buy an ice cream, if they do.
    pub(super) fn buys_at(&self) -> Option<Geodetic> {
        match self.music {
            Some(Music::Stops {
                kind: StageKind::IceCream,
                at,
                ..
            }) => Some(at),
            _ => None,
        }
    }

    /// Whether they stand where they look at what has happened.
    pub(super) fn looks_on(&self) -> bool {
        matches!(
            self.music,
            Some(Music::Stops { kind: StageKind::Sight(_), at, .. })
                if apart(self.place, at).0 < THERE_M
        )
    }

    /// Whether they stand there and film something with their phone.
    pub(super) fn films(&self) -> bool {
        matches!(
            self.music,
            Some(Music::Stops { films: true, at, .. }) if apart(self.place, at).0 < THERE_M
        ) || matches!(self.music, Some(Music::Beside(Beside { films: true, .. })))
            || self.takes_picture()
    }

    /// Whether they play on the street now.
    pub(super) fn plays(&self) -> bool {
        matches!(self.music, Some(Music::Plays { .. }))
    }

    /// Stops playing, or bringing the mail: the guitar goes, and what they had out.
    pub(super) fn packs_up(&mut self, world: &mut World) {
        let music = self.music.take();
        if let Some(Music::Plays { things, .. } | Music::Rounds(mail::Round { things, .. })) = music
        {
            for thing in things {
                world.despawn(thing);
            }
            self.pose(StandIn::Person, world);
        }
    }

    /// What they have before them as they play, and what they hold.
    pub(super) fn things(&self) -> impl Iterator<Item = Entity> + '_ {
        let things: &[Entity] = match &self.music {
            Some(Music::Plays { things, .. } | Music::Rounds(mail::Round { things, .. })) => things,
            _ => &[],
        };
        let held = self.treat.iter().map(|treat| treat.entity);
        things.iter().copied().chain(held)
    }
}

impl Town {
    /// Has somebody begin to play outside each shop near `players` whose
    /// turn it is, unless someone is near enough to see them appear.
    pub(super) fn set_buskers_out(
        &mut self,
        turns: &StreetTurns,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        for index in 0..self.shops.len() {
            let Some(unit) = self.shops.get_mut(index) else {
                continue;
            };
            let door = unit.door.to_ecef();
            let near_m = players
                .iter()
                .map(|player| player.distance(door))
                .fold(f64::MAX, f64::min);
            // People stand and talk where somebody would play outside a bar.
            let has_none = !unit.is_indoors() || unit.shop.kind == ShopKind::Bar;
            if has_none || !unit.is_set_up() || near_m > APPEAR_WITHIN_M {
                // Whoever comes here later finds them playing.
                unit.busked = None;
                continue;
            }
            let turn = turns.at(door);
            if unit.busked == Some(turn.number) || !turn.plays {
                continue;
            }
            // Players who were here before the turn began would see it.
            if unit.busked.is_some() && near_m < INDOORS_BEYOND_M {
                continue;
            }
            unit.busked = Some(turn.number);
            let shop = number_of(unit);
            let Some(who) = self.street.plays_outside(shop, turn.number) else {
                continue;
            };
            let Some(unit) = self.shops.get(index) else {
                continue;
            };
            let place = self.pitch_by(unit, ground);
            if let Some((at, faces_rad)) = place
                && !PlayServer::is_ceded(ceded, at.to_ecef())
                && !self.people.iter().any(|person| person.id == who)
            {
                self.begin_to_play(who, turn.number, (at, faces_rad), world);
            }
        }
    }

    /// Where someone can play outside a shop, and which way they face: by its
    /// wall, off the road, and clear of every door.
    pub(super) fn pitch_by(
        &self,
        unit: &ShopUnit,
        ground: &GroundTiles,
    ) -> Option<(Geodetic, f64)> {
        let frame = LocalFrame::at(unit.door);
        let inside_it = frame.to_local(unit.counter.to_ecef());
        let deep_m = hypot(inside_it.x, inside_it.z);
        if deep_m < 0.1 {
            return None;
        }
        let out = (-inside_it.x / deep_m, inside_it.z / deep_m);
        ASIDE_M.into_iter().find_map(|aside_m| {
            let east = out.0 * BEFORE_WALL_M - out.1 * aside_m;
            let north = out.1 * BEFORE_WALL_M + out.0 * aside_m;
            let mut at = offset(&frame, east, north, unit.door.height_m);
            at.height_m = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m)?;
            let is_level = (at.height_m - unit.door.height_m).abs() < LEVEL_WITHIN_M;
            let is_clear = self
                .shops
                .iter()
                .all(|other| apart(at, other.door).0 > CLEAR_OF_DOORS_M);
            (is_level
                && is_clear
                && !is_on_road(&self.stretches, at)
                && !is_in_building(ground, at)
                && nearest_path(&self.stretches, at.to_ecef(), PATH_WITHIN_M).is_some())
            .then(|| (at, out.0.atan2(out.1)))
        })
    }

    fn begin_to_play(
        &mut self,
        id: u64,
        turn: u64,
        (at, faces_rad): (Geodetic, f64),
        world: &mut World,
    ) {
        let mut person = self.someone_at(id, at, faces_rad, world);
        let frame = LocalFrame::at(at);
        let case_m = Prop::GuitarCase.size_m();
        let middle = offset(
            &frame,
            faces_rad.sin() * CASE_AHEAD_M,
            faces_rad.cos() * CASE_AHEAD_M,
            at.height_m + f64::from(case_m.y) * 0.5,
        );
        let case = Appearance::Primitive {
            shape: PrimitiveShape::Prop(Prop::GuitarCase),
            size: case_m,
            color: LEATHER,
        };
        let place = PlayServer::person_transform(middle, faces_rad);
        let things = vec![spawn_replicated(world, place, case).0];
        person.pose(StandIn::Strumming, world);
        person.music = Some(Music::Plays { turn, things });
        self.people.push(person);
        self.street_watch.begun += 1;
    }

    /// Has those who play go on or pack up, and those who walk by stop and
    /// listen, for `dt` seconds. Nobody moves who is `talking`.
    pub(super) fn step_music(
        &mut self,
        dt: f64,
        turns: &StreetTurns,
        talking: &[u64],
        ground: &GroundTiles,
        world: &mut World,
    ) -> Vec<(u64, u64)> {
        let rules = self.street;
        let daily = self.daily;
        let nights = self.nights.rules;
        let mut talks = Vec::new();
        for person in &mut self.people {
            let calm = person.composure == Composure::Calm && person.hired.is_none();
            if !calm && person.brings_any_mail() {
                person.packs_up(world);
                person.music = Some(Music::Leaves);
            }
            let Some(Music::Plays { turn: theirs, .. }) = person.music else {
                continue;
            };
            let turn = turns.at(person.place.to_ecef());
            if calm && turn.plays && theirs == turn.number {
                continue;
            }
            person.packs_up(world);
            person.music = Some(Music::Leaves);
            self.street_watch.ended += 1;
        }
        self.street_watch.carriers = self.carriers();
        let mut stages: Vec<Stage> = self.stalls_out().collect();
        let out = |premises| {
            let there = |unit: &&ShopUnit| unit.premises == premises && unit.is_set_up();
            self.shops.iter().filter(there).count()
        };
        self.street_watch.stalls = out(Premises::Stall);
        self.street_watch.trucks = out(Premises::Truck);
        self.street_watch.yard_sales = out(Premises::Lawn);
        stages.extend(self.concerts_on());
        stages.extend(self.sights.iter().copied());
        stages.extend(self.nights.on.iter().copied());
        let playing = self.people.iter().filter(|person| person.plays());
        stages.extend(playing.map(|person| Stage {
            id: person.id,
            at: person.place,
            faces_rad: person.heading_rad,
            kind: StageKind::Guitar,
        }));
        let mut taken: Vec<(u64, usize)> = self
            .people
            .iter()
            .filter_map(|person| match person.music {
                Some(Music::Stops { to, place, .. }) => Some((to, place)),
                _ => None,
            })
            .collect();
        let stretches = &self.stretches;
        let walked_with = self.walked_with();
        let chatting: Vec<(u64, u64)> = self
            .people
            .iter()
            .filter_map(|person| Some((person.id, person.chats_with()?)))
            .collect();
        for person in &mut self.people {
            if let Some(news) = &mut person.news {
                news.left_s -= dt;
                if news.left_s <= 0.0 {
                    person.news = None;
                }
            }
            let fleeing = person.composure.is_fleeing();
            let calm = person.composure == Composure::Calm && person.hired.is_none();
            // Whoever is in a shop when something frightens them stays in it.
            let shelters = person.hired.is_none()
                && person.visit().is_some_and(|v| v.is_inside() || v.hides)
                || person.stay().is_some();
            if !calm && !shelters && !matches!(person.music, None | Some(Music::Leaves)) {
                if person.beside().is_some() {
                    person.finds_path(stretches);
                }
                person.music = Some(Music::Leaves);
            }
            person.eats(dt, calm, world);
            match &mut person.music {
                Some(Music::Plays { .. } | Music::AtHome(_)) => {}
                Some(Music::Rounds(_)) if talking.contains(&person.id) => {}
                Some(Music::Rounds(_)) => {
                    let (brought, is_done) =
                        person.brings_mail(dt, rules.mail_stands_s, ground, world);
                    self.street_watch.mail_brought += brought;
                    if is_done {
                        person.packs_up(world);
                        person.music = Some(Music::Leaves);
                    }
                }
                Some(Music::Visits(_)) if calm && talking.contains(&person.id) => {}
                Some(Music::Visits(_)) => {
                    if !calm && !fleeing {
                        continue;
                    }
                    let pace = if fleeing {
                        self.conflict.flee_speed_times.max(1.0)
                    } else {
                        1.0
                    };
                    let had = person.has_bought();
                    if person.goes_shopping(dt, pace, daily.bought_lasts_s, ground, world) {
                        person.music = Some(Music::Leaves);
                    }
                    self.daily_watch.bought += u32::from(!had && person.has_bought());
                }
                Some(Music::Chats(_)) if talking.contains(&person.id) => {}
                Some(Music::Chats(chat)) => {
                    let with = chat.with;
                    let is_heard = chatting.contains(&(with, person.id));
                    if person.chats(dt, ground, world) {
                        // Each of the two ends it in the same step: once is enough.
                        if is_heard && person.id < with {
                            talks.push((person.id, with));
                        }
                        person.music = Some(Music::Leaves);
                    } else if !is_heard {
                        person.music = Some(Music::Leaves);
                    }
                }
                Some(Music::Beside(_)) if talking.contains(&person.id) => {}
                Some(Music::Beside(with)) => {
                    let ahead = walked_with.get(&person.id);
                    let is_there = ahead.is_some_and(|it| apart(person.place, it.to).0 < THERE_M);
                    with.films = is_there && with.is_to_film(person.id, ahead);
                    if !person.keeps_beside(ahead, dt, ground, world) {
                        person.finds_path(stretches);
                        person.music = Some(Music::Leaves);
                    }
                }
                Some(Music::Halts(_)) if talking.contains(&person.id) => {}
                Some(Music::Halts(halt)) => {
                    let faces_rad = halt.faces_rad;
                    halt.left_s -= dt;
                    let is_over = halt.left_s <= 0.0;
                    if person.heading_rad != faces_rad {
                        person.heading_rad = faces_rad;
                        person.show(world);
                    }
                    if is_over {
                        person.music = Some(Music::Leaves);
                    }
                }
                Some(Music::Moves(_)) if talking.contains(&person.id) => {}
                Some(Music::Moves(_)) => {
                    if person.moves_things(dt, ground, world) {
                        self.boxes_down.push(person.place.to_ecef());
                        self.deliveries.brought.extend(person.brings_to());
                    }
                }
                Some(Music::SetsOut) if talking.contains(&person.id) => {}
                Some(Music::SetsOut) => {
                    if person.comes_out(dt, ground, world) {
                        person.home = None;
                        person.music = Some(Music::Leaves);
                    }
                }
                // Whoever came out of a house goes back in, unless something else is the
                // matter.
                Some(Music::Leaves) if calm && person.home.is_some() => {
                    if person.goes_home(dt, ground, world) {
                        person.music = None;
                    }
                }
                Some(Music::Leaves) => {
                    person.home = None;
                    let pace = if fleeing {
                        self.conflict.flee_speed_times.max(1.0)
                    } else {
                        1.0
                    };
                    let path = person.on_path().filter(|_| calm || fleeing);
                    if path.is_none_or(|path| person.go_toward(path, dt * pace, ground, world)) {
                        person.music = None;
                    }
                }
                Some(Music::Stops {
                    to,
                    at,
                    faces_rad,
                    left_s,
                    leaves_cents,
                    kind,
                    ..
                }) => {
                    let there = stages.iter().any(|stage| stage.id == *to);
                    if there && talking.contains(&person.id) {
                        continue;
                    }
                    // Whoever buys takes their time once they are at the window.
                    let buys = *kind == StageKind::IceCream;
                    if !buys || apart(person.place, *at).0 < THERE_M {
                        *left_s -= dt;
                    }
                    if !there || *left_s <= 0.0 {
                        if there {
                            self.street_watch.left_cents += *leaves_cents;
                            self.street_watch.ice_creams += u32::from(buys);
                            if buys {
                                person.takes_ice_cream(rules.ice_cream_lasts_s, world);
                            }
                        }
                        person.music = Some(Music::Leaves);
                        continue;
                    }
                    let (at, faces_rad) = (*at, *faces_rad);
                    if !person.comes_out(dt, ground, world) {
                        continue;
                    }
                    if person.go_toward(at, dt, ground, world) && person.heading_rad != faces_rad {
                        person.heading_rad = faces_rad;
                        person.show(world);
                    }
                }
                None => {
                    let free = calm
                        && !person.runs
                        && !person.leads_tour()
                        && person.crossing.is_none()
                        && person.at_stop.is_none()
                        && person.rest.is_none();
                    if !free || stages.is_empty() {
                        continue;
                    }
                    let here = person.place;
                    let near = stages.iter().find(|stage| {
                        let within_m = match stage.kind {
                            StageKind::Guitar => rules.gathers_within_m,
                            StageKind::Stall => SEES_WITHIN_M,
                            StageKind::Concert | StageKind::Film => HEARS_WITHIN_M,
                            StageKind::IceCream => rules.ice_cream_within_m,
                            StageKind::Sight(_) => rules.onlooks_within_m,
                            StageKind::Bar => nights::SEES_WITHIN_M,
                            // Those who wait come for it.
                            StageKind::Gate => 0.0,
                        };
                        let Some((away_m, up_m)) = apart_within(here, stage.at, within_m) else {
                            return false;
                        };
                        person.heard != Some(stage.id)
                            && away_m < within_m
                            && up_m.abs() < REACH_HEIGHT_M
                            && (stage.kind != StageKind::IceCream || stage.is_before(here))
                    });
                    let Some(stage) = near else {
                        continue;
                    };
                    person.heard = Some(stage.id);
                    let mut films = false;
                    let stops = match stage.kind {
                        StageKind::Sight(_) => {
                            let looks_on = rules.looks_on(person.id, stage.id);
                            films = looks_on.is_some_and(|(_, films)| films);
                            looks_on.map(|(for_s, _)| (for_s, 0))
                        }
                        StageKind::Guitar => rules.listens(person.id, stage.id),
                        StageKind::IceCream => rules
                            .buys_ice_cream(person.id, stage.id)
                            .map(|for_s| (for_s, 0)),
                        StageKind::Stall => {
                            rules.browses(person.id, stage.id).map(|for_s| (for_s, 0))
                        }
                        StageKind::Gate => None,
                        StageKind::Bar => nights.joins(person.id, stage.id).map(|for_s| (for_s, 0)),
                        StageKind::Concert | StageKind::Film => {
                            rules.stays(person.id, stage.id).map(|for_s| (for_s, 0))
                        }
                    };
                    let Some((for_s, leaves_cents)) = stops else {
                        continue;
                    };
                    let there = taken.iter().filter(|(to, _)| *to == stage.id).count();
                    let most = match stage.kind {
                        StageKind::Guitar => rules.listeners_most,
                        StageKind::Sight(_) => rules.onlookers_most,
                        StageKind::IceCream => rules.ice_cream_most,
                        _ => f64::INFINITY,
                    };
                    if there as f64 >= most {
                        continue;
                    }
                    let mut spots: Vec<(usize, (Geodetic, f64))> = (0..stage.places())
                        .filter(|place| !taken.contains(&(stage.id, *place)))
                        .map(|place| (place, stage.spot(place)))
                        .collect();
                    if matches!(stage.kind, StageKind::Sight(_)) {
                        // They stay on the side they come from.
                        spots.sort_by(|(_, (a, _)), (_, (b, _))| {
                            apart(here, *a).0.total_cmp(&apart(here, *b).0)
                        });
                    }
                    let spot = spots.into_iter().find(|(_, (at, _))| {
                        // Nobody crosses a road for it. The truck stands in one, and they
                        // are on the side it sells to.
                        let halfway = midway(here, *at);
                        let steps_off_kerb = stage.kind == StageKind::IceCream;
                        [halfway, *at]
                            .iter()
                            .all(|at| steps_off_kerb || !is_on_road(stretches, *at))
                            && !is_in_building(ground, *at)
                            && !is_by_a_car(&self.parked, *at)
                    });
                    if let Some((place, spot)) = spot {
                        taken.push((stage.id, place));
                        self.street_watch.browsed += u32::from(stage.kind == StageKind::Stall);
                        self.street_watch.joined += u32::from(stage.kind == StageKind::Concert);
                        self.nights.watch.joined += u32::from(stage.kind == StageKind::Bar);
                        self.street_watch.looked_on +=
                            u32::from(matches!(stage.kind, StageKind::Sight(_)));
                        let news = match stage.kind {
                            StageKind::Guitar | StageKind::Concert => Some(Seen::Music),
                            StageKind::Film => Some(Seen::Film),
                            StageKind::Sight(off_m) => Some(onlook::seen_from(off_m)),
                            StageKind::Stall
                            | StageKind::IceCream
                            | StageKind::Gate
                            | StageKind::Bar => None,
                        };
                        if let Some(news) = news {
                            person.hears_of(news, false, daily.speaks_of_it_s);
                        }
                        person.music = Some(Music::stops(stage, place, spot, for_s, leaves_cents));
                        if let Some(Music::Stops { films: held_up, .. }) = &mut person.music {
                            *held_up = films;
                        }
                    }
                }
            }
        }
        let stops_at = |wanted: StageKind| {
            let stops = self.people.iter().filter(
                |person| matches!(person.music, Some(Music::Stops { kind, .. }) if kind == wanted),
            );
            stops.count()
        };
        self.street_watch.listening = stops_at(StageKind::Guitar);
        self.street_watch.browsing = stops_at(StageKind::Stall);
        self.street_watch.crowd = stops_at(StageKind::Concert);
        self.street_watch.watching = stops_at(StageKind::Film);
        self.street_watch.buying = stops_at(StageKind::IceCream);
        let looks_on = |person: &&Person| {
            matches!(
                person.music,
                Some(Music::Stops {
                    kind: StageKind::Sight(_),
                    ..
                })
            )
        };
        self.street_watch.onlookers = self.people.iter().filter(looks_on).count();
        let films = self.people.iter().filter(|person| person.films()).count();
        self.street_watch.filming = films;
        let plays = self.people.iter().filter(|person| person.plays()).count();
        self.street_watch.playing = plays;
        talks
    }

    /// Whether the person of a number plays on the street now.
    pub(super) fn is_playing(&self, id: u64) -> bool {
        self.people
            .iter()
            .any(|person| person.id == id && person.plays())
    }
}

/// The place half way between two near each other.
fn midway(from: Geodetic, to: Geodetic) -> Geodetic {
    Geodetic::new(
        (from.latitude_rad + to.latitude_rad) * 0.5,
        (from.longitude_rad + to.longitude_rad) * 0.5,
        (from.height_m + to.height_m) * 0.5,
    )
}

/// Whether a place is within the walls of a building.
pub(super) fn is_in_building(ground: &GroundTiles, at: Geodetic) -> bool {
    let tiles = ground.built_tiles_near(at, 1.0);
    is_in_one(tiles.flat_map(|tile| &tile.buildings), at)
}

/// No building has its walls looked at from this near a place whose corners are all farther from
/// it than what this gives, in metres.
pub(super) fn looked_at_m(reach_m: f64) -> f64 {
    LOOKED_AT_DEG * MOST_M_PER_DEG + reach_m * MOST_M_PER_DEG / LEAST_M_PER_DEG
}

/// Whether a building is near enough to a place for its walls to be looked
/// at from anywhere this near the place, in metres.
pub(super) fn is_looked_at(building: &Building, at: Geodetic, reach_m: f64) -> bool {
    let north_deg = LOOKED_AT_DEG + reach_m / LEAST_M_PER_DEG;
    let east_deg = LOOKED_AT_DEG + reach_m / (LEAST_M_PER_DEG * at.latitude_rad.cos().max(0.01));
    building.footprint.first().is_some_and(|corner| {
        (corner.longitude_deg - at.longitude_deg()).abs() < east_deg
            && (corner.latitude_deg - at.latitude_deg()).abs() < north_deg
    })
}

/// Whether a place is within the walls of one of these buildings.
pub(super) fn is_in_one<'a>(
    buildings: impl IntoIterator<Item = &'a Building>,
    at: Geodetic,
) -> bool {
    let frame = LocalFrame::at(Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0));
    let (east_deg, north_deg) = (at.longitude_deg(), at.latitude_deg());
    buildings.into_iter().any(|building| {
        let is_looked_at = building.footprint.first().is_some_and(|corner| {
            (corner.longitude_deg - east_deg).abs() < LOOKED_AT_DEG
                && (corner.latitude_deg - north_deg).abs() < LOOKED_AT_DEG
        });
        // Nobody is within walls that are all on one side of them, which is
        // much quicker to find out than where every corner is in metres.
        let all = |is_there: &dyn Fn(&GeoPoint) -> bool| building.footprint.iter().all(is_there);
        if !is_looked_at
            || all(&|corner| corner.longitude_deg > east_deg + ASIDE_DEG)
            || all(&|corner| corner.longitude_deg < east_deg - ASIDE_DEG)
            || all(&|corner| corner.latitude_deg > north_deg + ASIDE_DEG)
            || all(&|corner| corner.latitude_deg < north_deg - ASIDE_DEG)
        {
            return false;
        }
        let corners: Vec<(f64, f64)> = building
            .footprint
            .iter()
            .map(|corner| {
                let place = Geodetic::from_degrees(corner.latitude_deg, corner.longitude_deg, 0.0);
                let local = frame.to_local(place.to_ecef());
                (local.x, -local.z)
            })
            .collect();
        inside(&corners, (0.0, 0.0))
    })
}

impl PlayServer {
    /// How many hours of local time have gone by since 1 January 1970 after so many seconds
    /// of play.
    pub(in crate::play::server) fn local_hours(&self, simulated_seconds: f64) -> f64 {
        let time = self.world_time(simulated_seconds);
        let day_hours = self.weather_model.local_day(time) as f64 * 24.0;
        day_hours + self.weather_model.local_hour(time)
    }

    /// Which turn at playing on the street it is after so many seconds of
    /// play, where the weather lets this share of people out of doors.
    pub(super) fn street_turn(&self, simulated_seconds: f64, outdoors: f64) -> Turn {
        let local_hours = self.local_hours(simulated_seconds);
        let (number, plays) = self.town.street.turn(local_hours, outdoors);
        // The streets without cars are where a parade goes, and people who march.
        let parade = self.procession(simulated_seconds, outdoors).is_some();
        let festival = self.festival_held(simulated_seconds, outdoors);
        let festival = festival.filter(|_| !parade);
        let hour = local_hours.rem_euclid(24.0);
        // More are out at the hours when more people are, and in weather that keeps fewer of
        // them in.
        let crowds = festival.map_or(1.0, |_| self.town.festival.crowds.max(0.0));
        let out_share = (share_outdoors(hour) * crowds).min(1.0)
            * outdoors.clamp(0.0, 1.0)
            * self.town.groups.alone_share(&self.town.daily);
        Turn {
            number,
            plays,
            has_market: festival.is_some()
                || !parade && self.town.street.market_is_held(local_hours, outdoors),
            has_trucks: self.town.street.trucks_are_out(local_hours, outdoors),
            yard_sales: self.town.street.yard_sales_on(local_hours, outdoors),
            mail: self.town.street.mail_has_come_to(local_hours, outdoors),
            has_concert: festival.is_some_and(|held| held.has_music)
                || !parade && self.town.street.concert_is_held(local_hours, outdoors),
            has_film: !parade
                && festival.is_none()
                && self.town.street.film_is_shot(local_hours, outdoors),
            race: self.town.running.race_morning(local_hours, outdoors),
            has_tours: self.town.groups.has_tours(hour, outdoors),
            out_share,
            festival,
            outdoors: outdoors.clamp(0.0, 1.0),
        }
    }

    /// The line of a talk that gives whoever plays a coin.
    pub(super) fn coin_line(&self) -> String {
        let coin = money_text(self.town.street.tip_cents());
        format!("5 Here is {coin} for the music")
    }

    /// Gives whoever plays a coin. Returns what they say.
    pub(super) fn give_coin(&mut self, peer: PeerId, person: u64) -> String {
        let cents = self.town.street.tip_cents();
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.inventory.money_cents < cents {
            return "Keep it, you need it more than I do.".to_owned();
        }
        player.inventory.money_cents -= cents;
        self.town.street_watch.given_cents += cents;
        self.note_deed(peer, person, Deed::Served);
        "Thank you! This next one is for you.".to_owned()
    }

    /// Notes for checks and tools what there is of music on the streets.
    pub(super) fn note_music(&self, context: &mut ServerContext<'_>) {
        let before = context.world.resource::<StreetWatch>();
        if before.is_some_and(|before| before.mail_brought == 0)
            && self.town.street_watch.mail_brought > 0
        {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a mail carrier left the mail at a house",
            );
        }
        context.world.insert_resource(self.town.street_watch);
    }
}
