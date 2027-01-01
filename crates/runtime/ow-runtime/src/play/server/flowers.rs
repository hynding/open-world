//! Flowers players pick: the roses, daisies and lilies of the beds before houses, and the wild
//! ones of the hills and the dunes, while they are out.
//!
//! A plant has so many to pick in a day, and as many again the next day. By day somebody kneels
//! at the bed of some houses and cuts flowers, and has a word for whoever picks theirs. What
//! was picked is forgotten with the session.

use super::offered::{FLOWERS_M, Sight};
use super::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_agents::Deed;
use ow_built::{Blossom, Flower};
use ow_ecology::{Plant, PlantKind, Season};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// How near the foot of a plant somebody stands who picks from it, along the ground, and how
/// much higher or lower it may be, in metres.
const REACH_M: f64 = 1.2;
const UP_OR_DOWN_M: f64 = 1.4;
/// How far round a player the beds are known, and how far they go before they are looked over
/// again, in metres.
const KNOWN_WITHIN_M: f64 = 45.0;
const AGAIN_AFTER_M: f64 = 18.0;
/// Whoever is faster than this picks nothing, in metres per second.
const TOO_FAST_M_S: f32 = 4.0;
/// How often it is looked what is in reach, in ticks.
const LOOKS_EVERY_TICKS: u64 = 10;
/// How likely it is each time that somebody who cuts flowers cuts one.
const SNIPS_CHANCE: f64 = 0.05;
/// How much a wild plant has to be in flower to have any to pick, 0 to 1.
const IS_OUT: f64 = 0.15;
/// How far out from the foot of what they cut those kneel who do, in metres.
const KNEELS_OUT_M: f64 = 0.7;
/// How many of them there are near a player at most.
const MOST_GARDENERS: usize = 3;
/// How near one has to be to see that somebody picks their flowers, in metres.
const MINDS_WITHIN_M: f64 = 7.0;
/// The hours of the day they are out, from and until, and the rain that keeps them in, in
/// millimetres an hour.
const GARDENS_FROM_H: (f64, f64) = (8.0, 18.0);
const RAINED_OFF_MM_H: f64 = 0.3;
/// How long what is said is shown, in seconds.
const TOLD_FOR_S: f64 = 2.5;
const SAID_FOR_S: f64 = 5.0;
/// Mixed into the numbers for who cuts flowers on which day.
const GARDEN_SALT: u64 = 0x0066_6c6f_7765_7273;
/// The colours those who do wear.
const COATS: [[f32; 4]; 4] = [
    [0.16, 0.3, 0.14, 1.0],
    [0.5, 0.42, 0.3, 1.0],
    [0.12, 0.2, 0.36, 1.0],
    [0.6, 0.3, 0.26, 1.0],
];
/// What they say to somebody who picks theirs.
const THEY_SAY: [&str; 4] = [
    "Take one, there are plenty.",
    "Those are for looking at, you know.",
    "Just the one, please.",
    "They smell best in the morning.",
];
/// What people say who are given a flower, and those who had not forgiven somebody.
const THANKS: [&str; 4] = [
    "For me? How lovely. Thank you!",
    "Nobody has given me a flower in years.",
    "You have made my day.",
    "Oh! I shall put it in water at once.",
];
const THAWS: &str = "Well. Thank you. Perhaps I was wrong about you.";
/// The line of the panel for it.
pub(super) const GIVE_LINE: &str = "7 Give them a flower";

/// What is picked: the item, and what is offered.
type Kind = (&'static str, &'static str);

/// Every one there is.
const KINDS: [Kind; 10] = [
    ("rose", "Press E to pick a rose"),
    ("daisy", "Press E to pick a daisy"),
    ("geranium", "Press E to pick a geranium"),
    ("lavender", "Press E to pick a sprig of lavender"),
    ("lily-of-the-nile", "Press E to pick a lily of the Nile"),
    ("bird-of-paradise", "Press E to pick a bird of paradise"),
    ("poppy", "Press E to pick a poppy"),
    ("mustard-flower", "Press E to pick a sprig of mustard"),
    ("sand-verbena", "Press E to pick a sand verbena"),
    ("brittlebush-daisy", "Press E to pick a brittlebush daisy"),
];

fn grown(flower: Flower) -> usize {
    match flower {
        Flower::Rose => 0,
        Flower::Daisy => 1,
        Flower::Geranium => 2,
        Flower::Lavender => 3,
        Flower::LilyOfTheNile => 4,
        Flower::BirdOfParadise => 5,
    }
}

/// What is picked from a wild plant, if anything is.
fn wild(kind: PlantKind) -> Option<usize> {
    Some(match kind {
        PlantKind::Poppy => 6,
        PlantKind::Mustard => 7,
        PlantKind::SandVerbena => 8,
        PlantKind::Brittlebush => 9,
        _ => return None,
    })
}

/// Whether a wild plant is one that is picked from.
pub(super) fn is_picked(plant: &Plant) -> bool {
    wild(plant.kind).is_some()
}

/// One plant: the tile it is in, the building it grows before if it does, and its number.
type PlantKey = (TileId, Option<u32>, u32);

/// The beds round a player.
struct Beds {
    /// Where the player was when they were looked over, on which day, and by how many tiles.
    at: DVec3,
    day: i64,
    tiles: usize,
    found: Vec<(PlantKey, Blossom)>,
}

/// Somebody who cuts flowers before their house.
struct Gardener {
    entity: Entity,
    place: DVec3,
    /// What they say, as a number among [`THEY_SAY`], unless they have.
    says: Option<usize>,
}

/// What has been picked in a session, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlowerWatch {
    /// The plants in flower in the beds near the players: where the foot of each is, and the
    /// level compass direction from the wall behind it to the street, in radians.
    pub in_beds: Vec<(Geodetic, f64)>,
    /// How many flowers players picked.
    pub picked: u32,
    /// How many they gave to people.
    pub given: u32,
    /// How many people cut flowers before their houses.
    pub gardeners: usize,
}

/// The flowers near players.
#[derive(Default)]
pub(super) struct Flowers {
    beds: BTreeMap<PeerId, Beds>,
    /// What each player has in reach: the plant, its kind as a number among [`KINDS`], and
    /// where it is.
    in_reach: BTreeMap<PeerId, (PlantKey, usize, DVec3)>,
    /// By plant: the day of the last one, counted from 1970, and how many that day.
    picked: BTreeMap<PlantKey, (i64, u32)>,
    gardeners: BTreeMap<(TileId, u32), Gardener>,
    watch: FlowerWatch,
}

impl Flowers {
    fn picked_on(&self, plant: PlantKey, day: i64) -> u32 {
        match self.picked.get(&plant) {
            Some((last, count)) if *last == day => *count,
            _ => 0,
        }
    }
}

/// Chances that hang on some numbers alone.
fn drawn(by: &[u64]) -> SeededRng {
    by.iter()
        .fold(SeededRng::new(GARDEN_SALT), |rng, word| rng.fork(*word))
}

/// How far a plant is from somebody along the ground, in metres, if it is at their height.
fn reach_m(foot: DVec3, here: DVec3) -> Option<f64> {
    let up = here.normalize_or(DVec3::Y);
    let apart = here - foot;
    let high_m = apart.dot(up);
    (high_m.abs() < UP_OR_DOWN_M).then(|| (apart - up * high_m).length())
}

impl PlayServer {
    /// Keeps up with what flowers are in reach of the players, and who cuts some.
    pub(super) fn step_flowers(&mut self, context: &mut ServerContext<'_>) {
        let most = self.refresh_rules.flowers.max(0.0) as u32;
        if !context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        let days = self.days(context.clock.simulated_seconds());
        let day = days.floor() as i64;
        let season = Season {
            day_of_year: self.day_of_year(context.clock.simulated_seconds()),
            growth: self.year.growth(),
        };
        self.flowers
            .beds
            .retain(|peer, _| self.players.contains_key(peer));
        self.flowers.in_reach.clear();
        let walkers: Vec<(PeerId, DVec3)> = (self.players.iter())
            .filter(|(_, player)| most > 0 && player.world_known)
            .filter(|(_, player)| Self::has_hands_free(player) && player.speed_m_s < TOO_FAST_M_S)
            .map(|(peer, player)| (*peer, player.place.to_ecef()))
            .collect();
        for (peer, here) in walkers {
            self.look_over_beds(peer, here, day, season.day_of_year);
            let mut nearest: Option<(f64, (PlantKey, usize, DVec3))> = None;
            let mut offer = |plant: PlantKey, kind: usize, foot: DVec3| {
                if let Some(away_m) = reach_m(foot, here)
                    && away_m < REACH_M
                    && nearest.is_none_or(|(least, _)| away_m < least)
                    && self.flowers.picked_on(plant, day) < most
                {
                    nearest = Some((away_m, (plant, kind, foot)));
                }
            };
            let beds = self.flowers.beds.get(&peer);
            for (plant, blossom) in beds.iter().flat_map(|beds| &beds.found) {
                offer(*plant, grown(blossom.flower), blossom.foot);
            }
            for (cell, plant) in self.thicket.herbs_near(here, REACH_M) {
                if let Some(kind) = wild(plant.kind)
                    && plant.kind.look(&season).blooming > IS_OUT
                {
                    let foot = Geodetic::new(plant.latitude_rad, plant.longitude_rad, plant.base_m);
                    offer((cell, None, plant.number), kind, foot.to_ecef());
                }
            }
            if let Some((_, found)) = nearest {
                self.flowers.in_reach.insert(peer, found);
            }
        }
        self.step_gardeners(day, context);
        let beds = self.flowers.beds.values().flat_map(|beds| &beds.found);
        self.flowers.watch.in_beds = beds
            .map(|(_, blossom)| {
                let foot = Geodetic::from_ecef(blossom.foot);
                let out = LocalFrame::at(foot).direction_to_local(blossom.out);
                (foot, out.x.atan2(-out.z))
            })
            .collect();
        self.flowers.watch.gardeners = self.flowers.gardeners.len();
        context.world.insert_resource(self.flowers.watch.clone());
    }

    /// Looks over the beds round a player, if they have come far since or another day is.
    fn look_over_beds(&mut self, peer: PeerId, here: DVec3, day: i64, day_of_year: f64) {
        let tiles = self.ground.built_tiles().count();
        let is_known = self.flowers.beds.get(&peer).is_some_and(|beds| {
            beds.day == day && beds.tiles == tiles && beds.at.distance(here) < AGAIN_AFTER_M
        });
        if is_known {
            return;
        }
        let place = Geodetic::from_ecef(here);
        let reach_rad = KNOWN_WITHIN_M / super::EARTH_RADIUS_M;
        let mut found = Vec::new();
        for tile in self.ground.built_tiles() {
            let bounds = tile.id.bounds();
            let wide = bounds.expanded(reach_rad / place.latitude_rad.cos().max(0.01));
            if !wide.contains(place.latitude_rad, place.longitude_rad) {
                continue;
            }
            let grows = ow_built::blossoms(tile, day_of_year, here, KNOWN_WITHIN_M);
            found.extend(grows.into_iter().map(|blossom| {
                let key = (tile.id, Some(blossom.building), blossom.number);
                (key, blossom)
            }));
        }
        let beds = Beds {
            at: here,
            day,
            tiles,
            found,
        };
        self.flowers.beds.insert(peer, beds);
    }

    /// Has people come out to the beds of some houses near players, and go in again.
    fn step_gardeners(&mut self, day: i64, context: &mut ServerContext<'_>) {
        let hour = self
            .local_hours(context.clock.simulated_seconds())
            .rem_euclid(24.0);
        let is_time = (GARDENS_FROM_H.0..GARDENS_FROM_H.1).contains(&hour);
        let share = self.refresh_rules.gardeners.clamp(0.0, 1.0);
        let mut wanted: BTreeMap<(TileId, u32), &Blossom> = BTreeMap::new();
        for beds in self.flowers.beds.values() {
            if !is_time || self.weather_near(beds.at).rain_mm_h >= RAINED_OFF_MM_H {
                continue;
            }
            for ((tile, building, _), blossom) in &beds.found {
                let Some(building) = building else { continue };
                let words = [
                    tile.x.into(),
                    tile.y.into(),
                    u64::from(*building),
                    day as u64,
                ];
                if drawn(&words).chance(share) {
                    wanted.entry((*tile, *building)).or_insert(blossom);
                }
            }
        }
        let gone: Vec<(TileId, u32)> = (self.flowers.gardeners.keys())
            .filter(|house| !wanted.contains_key(house))
            .copied()
            .collect();
        for house in gone {
            if let Some(gardener) = self.flowers.gardeners.remove(&house) {
                context.world.despawn(gardener.entity);
            }
        }
        let size = self.person_size();
        let now = context.clock.tick().0;
        for (house, gardener) in &self.flowers.gardeners {
            let words = [house.0.x.into(), house.0.y.into(), house.1.into(), now];
            if drawn(&words).chance(SNIPS_CHANCE) {
                self.noise.make(NoiseKind::Snip, gardener.place, 0.0);
            }
        }
        for (house, blossom) in wanted {
            // Those near one player leave room for others near another.
            let near = (self.flowers.gardeners.values())
                .filter(|one| one.place.distance(blossom.foot) < 2.0 * KNOWN_WITHIN_M);
            if near.count() >= MOST_GARDENERS || self.flowers.gardeners.contains_key(&house) {
                continue;
            }
            let foot = Geodetic::from_ecef(blossom.foot + blossom.out * KNEELS_OUT_M);
            let ground_m =
                (self.ground).surface_m(foot.latitude_rad, foot.longitude_rad, foot.height_m);
            let place = Geodetic::new(
                foot.latitude_rad,
                foot.longitude_rad,
                ground_m.unwrap_or(foot.height_m),
            );
            // Towards the wall, where the flowers are.
            let to_bed = LocalFrame::at(place).direction_to_local(blossom.out * -1.0);
            let facing_rad = to_bed.x.atan2(-to_bed.z);
            let words = [house.0.x.into(), house.0.y.into(), u64::from(house.1)];
            let mut rng = drawn(&words);
            let look = Appearance::Figure {
                kind: StandIn::Kneeling,
                size,
                color: COATS[rng.index(COATS.len())],
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            let stands = Self::person_transform(place, facing_rad);
            let entity = spawn_replicated(context.world, stands, look).0;
            let gardener = Gardener {
                entity,
                place: place.to_ecef(),
                says: Some(rng.index(THEY_SAY.len())),
            };
            self.flowers.gardeners.insert(house, gardener);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "somebody cuts flowers before a house at {:.6}, {:.6}",
                    place.latitude_deg(),
                    place.longitude_deg()
                ),
            );
        }
    }

    /// What the use control would do beside a plant in flower.
    pub(super) fn flower_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let (_, kind, foot) = self.flowers.in_reach.get(&peer)?;
        let is_there = Self::has_hands_free(player)
            && reach_m(*foot, player.place.to_ecef()).is_some_and(|away_m| away_m < REACH_M);
        let (_, offer) = KINDS.get(*kind).filter(|_| is_there)?;
        Some((*offer).to_owned())
    }

    /// The flowers those words are about.
    pub(super) fn flower_sight(&self, peer: PeerId) -> Option<Sight> {
        let (_, _, foot) = self.flowers.in_reach.get(&peer)?;
        Some(Sight::spot(Geodetic::from_ecef(*foot), 0.0, FLOWERS_M))
    }

    /// Whether a player stands at a plant they could pick a flower of.
    pub(super) fn stands_at_a_flower(&self, player: &Player) -> bool {
        let here = player.place.to_ecef();
        let mut plants = self.flowers.in_reach.values();
        Self::has_hands_free(player)
            && plants
                .any(|(_, _, foot)| reach_m(*foot, here).is_some_and(|away_m| away_m < REACH_M))
    }

    /// The use control beside a plant in flower. Returns whether the press was used up.
    pub(super) fn pick_flower(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let seconds = context.clock.simulated_seconds();
        let is_there = (self.players.get(&peer))
            .is_some_and(|player| self.flower_prompt(peer, player).is_some());
        let found = self.flowers.in_reach.get(&peer).filter(|_| is_there);
        let Some((plant, kind, foot)) = found.copied() else {
            return false;
        };
        let day = self.days(seconds).floor() as i64;
        let (Some((item, _)), Some(player)) = (KINDS.get(kind), self.players.get_mut(&peer)) else {
            return false;
        };
        let added = player.inventory.add(item, 1, &self.town.catalogue);
        let words = match added {
            Ok(()) => "You pick it and put it in your bag.",
            Err(_) => "You have no room for a flower.",
        };
        player.said = Some((words.to_owned(), seconds + TOLD_FOR_S));
        if added.is_err() {
            return true;
        }
        let count = self.flowers.picked_on(plant, day) + 1;
        self.flowers.picked.insert(plant, (day, count));
        self.flowers.in_reach.remove(&peer);
        self.flowers.watch.picked += 1;
        self.noise.make(NoiseKind::Snip, foot, 0.0);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", &format!("a player picked a {item}"));
        // Whoever kneels there has a word for them.
        let near = (self.flowers.gardeners.values_mut())
            .find(|one| one.says.is_some() && one.place.distance(foot) < MINDS_WITHIN_M);
        if let Some(gardener) = near
            && let Some(line) = gardener.says.take().and_then(|says| THEY_SAY.get(says))
        {
            player.said = Some(((*line).to_owned(), seconds + SAID_FOR_S));
            self.noise.make(NoiseKind::Says, gardener.place, 0.0);
        }
        true
    }

    /// The flower a player would give away: the first in their bag.
    pub(super) fn flower_to_give(player: &Player) -> Option<&'static str> {
        KINDS
            .iter()
            .map(|(item, _)| *item)
            .find(|item| player.inventory.count(item) > 0)
    }

    /// Has a player give a flower to somebody they talk to, and tells what they say to it.
    pub(super) fn gives_flower(
        &mut self,
        peer: PeerId,
        person: u64,
        was_wary: bool,
        context: &mut ServerContext<'_>,
    ) -> Option<String> {
        let player = self.players.get_mut(&peer)?;
        let item = Self::flower_to_give(player)?;
        player.inventory.remove(item, 1).ok()?;
        self.note_deed(peer, person, Deed::Served);
        self.flowers.watch.given += 1;
        let given = u64::from(self.flowers.watch.given);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player gave somebody a flower");
        let line = if was_wary {
            THAWS
        } else {
            THANKS[(person.wrapping_add(given) % THANKS.len() as u64) as usize]
        };
        Some(line.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Language;
    use ow_inventory::Catalogue;

    #[test]
    fn every_flower_is_an_item_with_a_look_and_in_every_book() {
        let catalogue = Catalogue::built_in();
        let mut lines: Vec<&str> = THEY_SAY.into_iter().chain(THANKS).collect();
        lines.extend([THAWS, GIVE_LINE]);
        lines.extend(KINDS.iter().map(|(_, offer)| *offer));
        for (item, _) in KINDS {
            let item = catalogue.get(item).unwrap();
            assert!(item.look.is_some() && item.sold_by.is_empty());
            lines.push(&item.name);
        }
        for line in lines {
            for language in [Language::Spanish, Language::Arabic] {
                assert_ne!(language.line(line), line, "{language:?}");
            }
        }
    }
}
