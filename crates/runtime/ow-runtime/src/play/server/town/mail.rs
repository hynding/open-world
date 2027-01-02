//! Mail carriers: on most days somebody walks along the streets of houses with a satchel, up
//! to each front door or to the letter box at the kerb.
//!
//! Which house has its mail when follows from the hour alone, so whoever comes to a street
//! meets the carrier where they would be by then.

use super::buskers::Music;
use super::street_turns::StreetTurns;
use super::{APPEAR_WITHIN_M, INDOORS_BEYOND_M, Person, Town, is_by_a_car};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::spawn_replicated;
use ow_built::{BuiltTile, GeoPoint, HouseDoor, KerbBins, MailStop, mail_stops_before};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_props::Prop;
use ow_session::{Appearance, CarriedAt, NetId, PrimitiveShape, Replicated, ServerArea};
use std::collections::BTreeMap;

/// Mixed into the number of a tile and a road for who brings the mail there.
const CARRIER_SALT: u64 = 0x6d61_696c;
/// The fewest houses on a road that somebody walks along it for.
const HOUSES_LEAST: usize = 4;
/// The colours of the shirt, the satchel and the hat.
const SHIRT: [f32; 4] = [0.23, 0.36, 0.55, 1.0];
const LEATHER: [f32; 4] = [0.17, 0.09, 0.04, 1.0];
const HAT: [f32; 4] = [0.05, 0.08, 0.17, 1.0];
/// The sizes of the satchel and of the hat, in metres: width, height and length forwards.
const SATCHEL_M: Vec3 = Vec3::new(0.14, 0.44, 0.4);
const HAT_M: Vec3 = Vec3::new(0.24, 0.13, 0.34);

/// The mail of a tile.
pub(super) struct TileMail {
    /// Its stops, one road after another, without the roads that have few.
    pub(super) stops: Vec<MailStop>,
    /// Whether a player has been near where the mail had come to at the last look.
    seen: bool,
    /// Whether it is known where the mail trucks stop in it.
    pub(super) has_trucks: bool,
}

/// Somebody on their way along a road with the mail.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Round {
    /// What is left of it, the next one last.
    left: Vec<MailStop>,
    leg: Leg,
    /// The satchel and the hat.
    pub(super) things: Vec<Entity>,
}

/// What they are about at a house.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Leg {
    /// Going along the pavement to the front of it.
    Along,
    /// Going up to the door.
    Up,
    /// Standing there for so many more seconds.
    Stands(f64),
    /// Going back to the pavement.
    Back,
}

impl Person {
    /// Whether they are on a round with the mail.
    pub(super) fn brings_any_mail(&self) -> bool {
        matches!(self.music, Some(Music::Rounds(_)))
    }

    /// Has them go on with their round for `dt` seconds, standing `stands_s` seconds at each
    /// house. Returns how many houses had their mail in that time, and whether they are done.
    pub(super) fn brings_mail(
        &mut self,
        dt: f64,
        stands_s: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) -> (u32, bool) {
        let Some(Music::Rounds(round)) = &self.music else {
            return (0, true);
        };
        let Some(stop) = round.left.last().copied() else {
            return (0, true);
        };
        let height_m = self.place.height_m;
        let place =
            |at: GeoPoint| Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, height_m);
        let next = match round.leg {
            Leg::Along => self
                .go_toward(place(stop.gate), dt, ground, world)
                .then_some(Leg::Up),
            Leg::Up => {
                let is_there = self.go_toward(place(stop.at), dt, ground, world);
                if is_there {
                    self.heading_rad = stop.looks_rad;
                    self.show(world);
                }
                is_there.then_some(Leg::Stands(stands_s))
            }
            Leg::Stands(left_s) if left_s > dt => Some(Leg::Stands(left_s - dt)),
            Leg::Stands(_) => Some(Leg::Back),
            Leg::Back => self
                .go_toward(place(stop.gate), dt, ground, world)
                .then_some(Leg::Along),
        };
        let (Some(next), Some(Music::Rounds(round))) = (next, &mut self.music) else {
            return (0, false);
        };
        let was_left = round.leg != Leg::Back && next == Leg::Back;
        if round.leg == Leg::Back {
            round.left.pop();
        }
        round.leg = next;
        (u32::from(was_left), round.left.is_empty())
    }
}

/// The stops of a tile on roads with enough houses, given its front doors and the places of
/// its bins. It takes a while, so it is worked out beside the tick.
pub(in crate::play) fn mail_on_foot(
    tile: &BuiltTile,
    doors: &[HouseDoor],
    bins: &[KerbBins],
) -> Vec<MailStop> {
    let mut stops = mail_stops_before(tile, doors, bins);
    let mut houses: BTreeMap<u32, usize> = BTreeMap::new();
    for stop in &stops {
        *houses.entry(stop.road).or_default() += 1;
    }
    let on = |road: u32| houses.get(&road).copied().unwrap_or_default();
    stops.retain(|stop| on(stop.road) >= HOUSES_LEAST);
    stops
}

impl Town {
    /// Has somebody out with the mail in each tile near `players`, where the mail has come to:
    /// `come_to` counts the houses of the day so far, and is `None` when no mail is brought.
    /// Nobody sees them appear. Returns where somebody came out, if anybody did.
    pub(super) fn set_carriers_out(
        &mut self,
        turns: &StreetTurns,
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) -> Option<Geodetic> {
        self.mail.retain(|tile, _| self.settled.contains(tile));
        // How far the day's mail is goes by the hour alone, and the weather keeps it back.
        let come_to = turns.find(|turn| turn.mail)?;
        // One tile at a time is taken up.
        let new = ground
            .built_worked()
            .find(|(tile, _)| !self.mail.contains_key(&tile.id) && self.settled.contains(&tile.id));
        if let Some((tile, worked)) = new {
            self.mail.insert(
                tile.id,
                TileMail {
                    stops: worked.mail.clone(),
                    seen: false,
                    has_trucks: false,
                },
            );
        }
        let mut due: Vec<(u64, Vec<MailStop>, Geodetic)> = Vec::new();
        for (tile, mail) in &mut self.mail {
            if mail.stops.is_empty() {
                continue;
            }
            // Each tile is somewhere else in its day, and whoever is done begins again.
            let from = SeededRng::new(carrier_of(*tile, u32::MAX)).next_u64() % 1_000;
            let index = ((come_to + from) % mail.stops.len() as u64) as usize;
            let Some(stop) = mail.stops.get(index).copied() else {
                continue;
            };
            let flat = Geodetic::from_degrees(stop.gate.latitude_deg, stop.gate.longitude_deg, 0.0);
            let height = ground.surface_m(flat.latitude_rad, flat.longitude_rad, stop.road_m);
            let Some(height_m) = height else {
                continue;
            };
            let at = Geodetic { height_m, ..flat };
            let away = players.iter().map(|player| player.distance(at.to_ecef()));
            let away_m = away.fold(f64::MAX, f64::min);
            let known = mail.seen;
            mail.seen = away_m < APPEAR_WITHIN_M;
            let id = carrier_of(*tile, stop.road);
            let comes = turns.at(at.to_ecef()).mail.is_some()
                && away_m < APPEAR_WITHIN_M
                && (!known || away_m > INDOORS_BEYOND_M);
            if !comes || self.people.iter().any(|person| person.id == id) {
                continue;
            }
            let on_road = mail.stops.iter().skip(index);
            let left: Vec<MailStop> = on_road
                .take_while(|other| other.road == stop.road)
                .copied()
                .collect();
            due.push((id, left, at));
        }
        let mut came = None;
        for (id, mut left, at) in due {
            if PlayServer::is_ceded(ceded, at.to_ecef()) || is_by_a_car(&self.parked, at) {
                continue;
            }
            left.reverse();
            let mut person = self.someone_at(id, at, 0.0, world);
            person.stand_on(ground);
            person.show(world);
            if let Some(Appearance::Figure { color, .. }) =
                world.get_mut::<Appearance>(person.entity)
            {
                *color = SHIRT;
            }
            let things = world
                .get::<Replicated>(person.entity)
                .map(|shown| shown.id)
                .map_or_else(Vec::new, |by| carried(by, at, world));
            person.music = Some(Music::Rounds(Round {
                left,
                leg: Leg::Along,
                things,
            }));
            self.people.push(person);
            self.street_watch.carriers_out += 1;
            came = Some(at);
        }
        came
    }

    /// How many carriers are on their rounds.
    pub(super) fn carriers(&self) -> usize {
        let people = self.people.iter();
        people.filter(|person| person.brings_any_mail()).count()
    }
}

/// The number of whoever brings the mail along a road of a tile.
pub(super) fn carrier_of(tile: TileId, road: u32) -> u64 {
    let place = (u64::from(tile.x) << 32) ^ u64::from(tile.y);
    SeededRng::new(place ^ CARRIER_SALT)
        .fork(u64::from(road))
        .next_u64()
}

/// The satchel in the hand of a carrier and the hat on their head.
fn carried(by: NetId, at: Geodetic, world: &mut World) -> Vec<Entity> {
    let stands = PlayServer::person_transform(at, 0.0);
    [
        (
            CarriedAt::Hand,
            PrimitiveShape::Prop(Prop::Satchel),
            SATCHEL_M,
            LEATHER,
        ),
        (CarriedAt::Head, PrimitiveShape::Prop(Prop::Cap), HAT_M, HAT),
    ]
    .map(|(at, shape, size, color)| {
        let thing = Appearance::Carried {
            by,
            at,
            shape,
            size,
            color,
            lights_m: 0.0,
        };
        spawn_replicated(world, stands, thing).0
    })
    .to_vec()
}
