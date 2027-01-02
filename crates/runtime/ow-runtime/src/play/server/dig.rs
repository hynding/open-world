//! Holes players dig in sand and earth with a spade, and the heaps beside them.
//!
//! A spadeful widens the hole in front of the player, or begins one, and goes onto the
//! heap to their right. Now and then there is something in it that somebody lost. What is
//! met on the way down is what lies below the place: sand comes out quickly, clay slowly,
//! and a spade stops at rock. The sea fills the holes it reaches, and the others are gone
//! some time after everybody has left.

pub(super) mod below;

use super::PlayServer;
use super::town::is_clear_footway;
use crate::{ServerContext, spawn_replicated};
use below::{bucket_share, color_at, color_of, color_of_rock, effort, mixed};
use ow_destruction::{
    DigRules, Material, heap_size_m, hole_across_m, hole_deep_m, hole_holds_l, hole_share_at,
};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::{Effect, money_text};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
use ow_terrain::{Below, Layer, Rock, Soil};
use ow_vehicles::MachineRules;
use std::f64::consts::{FRAC_PI_2, TAU};

/// How far in front of the player the spade goes in, and how much farther out than its
/// edge a hole is still the one that is dug on, in metres.
const AHEAD_M: f64 = 0.95;
const SAME_HOLE_M: f64 = 0.35;
/// How far from the middle of a hole the middle of its heap is, in metres.
const HEAP_BESIDE_M: f64 = 1.25;
/// How high the rim of a hole stands, in metres.
const RIM_M: f32 = 0.07;
/// How far out the slope of the ground is taken from, in metres.
const SLOPE_WITHIN_M: f64 = 0.4;
/// How far a surface may be from the ground to be the ground, in metres.
const ON_GROUND_M: f64 = 0.15;
/// How far from the sea and how high above it there is sand, in metres, and in how many
/// directions the sea is looked for.
const SAND_WITHIN_M: f64 = 160.0;
const SAND_UP_TO_M: f64 = 5.5;
const SEA_WAYS: u32 = 8;
/// How high over the tide the swell runs up the sand, in metres.
const RUNS_UP_M: f64 = 0.25;
/// Somebody nearer than this keeps a hole from going, in metres.
const NEAR_M: f64 = 60.0;
/// The most holes there are at once; the oldest makes way.
const MOST: usize = 40;
/// How often it is looked which holes are gone, in ticks.
const LOOK_EVERY_TICKS: u64 = 120;
/// How long word of a spadeful is shown, in seconds.
const TOLD_FOR_S: f64 = 3.0;
/// How hard a spade goes into the ground, in joules.
const BLOW_J: f64 = 25.0;
/// How hard the bucket of a digger does, in joules.
const MACHINE_BLOW_J: f64 = 180.0;
/// Less than this does not come out of a hole, in litres: it is as deep as it gets.
const HARDLY_L: f64 = 0.5;
/// A hole is not begun where less than this comes out before the rock, in litres.
const WORTH_IT_L: f64 = 3.0;
/// How far across another soil or rock has to be to be seen in a hole, as a share of how far
/// across the hole is, and how far the rock is at the least once it is reached.
const SEEN_FROM: f64 = 0.2;
const ROCK_ACROSS: f64 = 0.62;
/// What something that lived on the floor of an old sea is worth, in cents, at the least and
/// the most.
const FOSSIL_CENTS: (i64, i64) = (200, 1_200);
/// Mixed into the session's number for what is found.
const DIG_SALT: u64 = 0x6469_6767_696e;

/// Something people lose: what it is, how likely it is against the others, and the least
/// and most it is worth in cents.
pub(super) type Lost = (&'static str, f64, (i64, i64));

/// What people lose in the sand: what it is, how likely each is against the others, and
/// the least and most it is worth in cents.
const LOST: [Lost; 5] = [
    ("a few coins", 60.0, (25, 200)),
    ("a sea shell", 20.0, (0, 0)),
    ("a bottle top", 14.0, (0, 0)),
    ("a toy car", 4.0, (300, 300)),
    ("a silver ring", 2.0, (4_000, 4_000)),
];

/// The same in earth away from the sea.
const LOST_IN_EARTH: [Lost; 5] = [
    ("a few coins", 50.0, (25, 200)),
    ("a bottle top", 22.0, (0, 0)),
    ("a rusty nail", 20.0, (0, 0)),
    ("a toy car", 6.0, (300, 300)),
    ("a silver ring", 2.0, (4_000, 4_000)),
];

/// What digging has done in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DigWatch {
    /// How many spadefuls have been dug.
    pub spadefuls: u32,
    /// How many things have been found.
    pub found: u32,
    /// Where the holes are now, and how far across each is in metres.
    pub holes: Vec<(Geodetic, f64)>,
    /// What lies below each of them, and how deep each is in metres, in the same order.
    pub below: Vec<(Below, f64)>,
    /// How often a spade or a bucket has met rock that stopped it.
    pub rang: u32,
}

/// One hole with its heap.
struct Hole {
    at: Geodetic,
    litres: f64,
    /// When somebody last dug in it or was near it, in seconds.
    minded_s: f64,
    /// What is shown of it. A digger leaves the heap elsewhere, where there is no hole.
    hole: Option<Entity>,
    heap: Option<Entity>,
    /// Another soil and the rock that show lower down in the hole, once it is deep enough.
    lower: Option<Entity>,
    rocky: Option<Entity>,
    /// Where the hole lies and how it is turned.
    lies: Transform,
    below: Below,
    /// What lies on the heap, all together.
    heap_color: [f32; 4],
    /// Whether somebody has looked what the rock at its bottom shows.
    is_searched: bool,
}

impl Hole {
    fn take_away(&self, world: &mut World) {
        let all = [self.hole, self.heap, self.lower, self.rocky];
        for entity in all.into_iter().flatten() {
            world.despawn(entity);
        }
    }

    /// Shows it as large as it is.
    fn show(&mut self, world: &mut World) {
        let top = color_of(self.below.top);
        for (entity, look) in [
            (self.hole, hole_look(self.litres, top)),
            (self.heap, heap_look(self.litres, self.heap_color)),
        ] {
            if let Some(shown) = entity.and_then(|entity| world.get_mut::<Appearance>(entity)) {
                *shown = look;
            }
        }
        if self.hole.is_none() {
            return;
        }
        let deep_m = hole_deep_m(self.litres);
        let lower = (self.below.under != self.below.top)
            .then(|| hole_share_at(deep_m, self.below.top_m))
            .filter(|share| *share > SEEN_FROM)
            .map(|share| (share, color_of(self.below.under)));
        let rock = self.below.rock.filter(|_| self.is_at_rock());
        let rocky = rock.map(|(rock, from_m)| {
            let share = hole_share_at(deep_m, from_m).max(ROCK_ACROSS);
            (share, color_of_rock(rock))
        });
        let across_m = hole_across_m(self.litres);
        let lies = self.lies;
        for (shown, kind, floor) in [
            (&mut self.lower, StandIn::LowerSoil, lower),
            (&mut self.rocky, StandIn::RockFloor, rocky),
        ] {
            let Some((share, color)) = floor else {
                // Filled up again.
                if let Some(entity) = shown.take() {
                    world.despawn(entity);
                }
                continue;
            };
            let look = floor_look(kind, (across_m, share), color);
            match shown.and_then(|entity| world.get_mut::<Appearance>(entity)) {
                Some(appearance) => *appearance = look,
                None => *shown = Some(spawn_replicated(world, lies, look).0),
            }
        }
    }

    /// How deep the rock is under it in litres of a hole, if there is rock that stops a spade
    /// or, where `breaks_soft`, a bucket.
    fn stops_at(&self, breaks_soft: bool) -> Option<(Rock, f64)> {
        let (rock, deep_m) = self.below.rock?;
        (!breaks_soft || !rock.is_soft()).then(|| (rock, hole_holds_l(deep_m)))
    }

    /// Whether it has been dug down to the rock.
    fn is_at_rock(&self) -> bool {
        (self.stops_at(false)).is_some_and(|(_, holds_l)| self.litres + HARDLY_L >= holds_l)
    }

    /// Takes so many litres out of the layer it has come to, and gives their colour.
    fn take_out(&mut self, litres: f64, world: &mut World) -> [f32; 4] {
        let color = color_at(self.layer());
        self.heap_color = mixed((self.heap_color, self.litres), (color, litres));
        self.litres += litres;
        self.show(world);
        color
    }

    /// The layer that the next of it comes out of.
    fn layer(&self) -> Layer {
        self.below.at(hole_deep_m(self.litres))
    }
}

/// What a bucket has brought up.
pub(super) struct Bucketful {
    /// How much, in litres.
    pub(super) litres: f64,
    /// Its colour, as linear red, green, blue and alpha.
    pub(super) color: [f32; 4],
}

/// The holes of a session.
pub(super) struct Holes {
    pub(super) rules: DigRules,
    dug: Vec<Hole>,
    rng: SeededRng,
    watch: DigWatch,
}

impl Holes {
    pub(super) fn new(rules: DigRules, seed: u64) -> Self {
        Self {
            rules,
            dug: Vec::new(),
            rng: SeededRng::new(seed ^ DIG_SALT),
            watch: DigWatch::default(),
        }
    }

    /// Something that somebody lost, and what it is worth in cents.
    fn something_lost(&mut self, is_sand: bool) -> (&'static str, i64) {
        let list = if is_sand { LOST } else { LOST_IN_EARTH };
        let all: f64 = list.iter().map(|(_, share, _)| share).sum();
        let mut left = self.rng.next_f64() * all;
        for (what, share, (least, most)) in list {
            left -= share;
            if left <= 0.0 {
                let worth = least + (self.rng.next_f64() * (most - least) as f64) as i64;
                return (what, worth);
            }
        }
        ("a bottle top", 0)
    }
}

/// How a hole that `litres` came out of looks.
fn hole_look(litres: f64, color: [f32; 4]) -> Appearance {
    let across_m = hole_across_m(litres) as f32;
    figure(StandIn::Hole, (across_m, RIM_M), color)
}

/// How another soil or rock looks that shows in a hole `across_m` metres across, over a share
/// of it.
fn floor_look(kind: StandIn, (across_m, share): (f64, f64), color: [f32; 4]) -> Appearance {
    Appearance::Figure {
        kind,
        size: Vec3::new(across_m as f32, RIM_M, (across_m * share) as f32),
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

/// How the heap of `litres` looks.
fn heap_look(litres: f64, color: [f32; 4]) -> Appearance {
    let (across_m, high_m) = heap_size_m(litres);
    figure(StandIn::Heap, (across_m as f32, high_m as f32), color)
}

fn figure(kind: StandIn, (across_m, high_m): (f32, f32), color: [f32; 4]) -> Appearance {
    Appearance::Figure {
        kind,
        size: Vec3::new(across_m, high_m, across_m),
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

impl PlayServer {
    /// The strike control of somebody with a spade in the hand, who looks along
    /// `heading_rad`: digs in front of them. Returns false when they have none, or stand
    /// where nobody can dig, and the spade is to be swung.
    pub(super) fn dig(
        &mut self,
        peer: PeerId,
        heading_rad: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let rules = self.holes.rules;
        let seconds = context.clock.simulated_seconds();
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let has_spade = player
            .inventory
            .held(&self.town.catalogue)
            .is_some_and(|item| item.effect == Effect::Dig);
        if rules.enabled < 0.5
            || !has_spade
            || !Self::has_hands_free(player)
            || player.holds.is_some()
        {
            return false;
        }
        if seconds < player.digs_from_s {
            return true;
        }
        let stamina_s = player.character.stamina_s;
        let frame = LocalFrame::at(player.place);
        let ahead = ow_character::heading_vector(heading_rad);
        let Some(spot) = self.soft_ground_at(&frame, ahead * AHEAD_M, player.place.height_m) else {
            return false;
        };
        let here = spot.to_ecef();
        let index = match self.hole_near(here) {
            Some(index) => index,
            None => {
                if let Some(rock) = self.hardly_covers(spot) {
                    let words = format!("There is hardly any soil over the {} here.", rock.word());
                    self.ring_on_rock((peer, &words), here, (heading_rad, seconds));
                    return true;
                }
                let right = ow_character::heading_vector(heading_rad + FRAC_PI_2);
                let aside = ahead * AHEAD_M + right * HEAP_BESIDE_M;
                let beside = self
                    .soft_ground_at(&frame, aside, player.place.height_m)
                    .unwrap_or(spot);
                self.begin_hole((spot, Some(beside)), heading_rad, seconds, context)
            }
        };
        let Some(hole) = self.holes.dug.get_mut(index) else {
            return false;
        };
        hole.minded_s = seconds;
        if let Some((rock, _)) = hole.stops_at(false).filter(|_| hole.is_at_rock()) {
            let is_first = !std::mem::replace(&mut hole.is_searched, true);
            hole.show(context.world);
            let words = format!(
                "The spade rings on {}: it goes no deeper here.",
                rock.word()
            );
            self.ring_on_rock((peer, &words), here, (heading_rad, seconds));
            if is_first && rock.has_fossils() && self.holes.rng.chance(rules.fossil_share) {
                self.find_a_fossil(peer, seconds, context);
            }
            return true;
        }
        if hole.litres + HARDLY_L >= rules.most_l {
            self.say_to(
                peer,
                "The sides fall in: it gets no deeper than this.",
                seconds,
            );
            return true;
        }
        let (layer, is_sand) = (hole.layer(), hole.below.top == Soil::Sand);
        let times = match layer {
            Layer::Soil(soil) => effort(&rules, soil),
            Layer::Rock(_) => 1.0,
        };
        let takes_s = rules.stamina_s.max(0.0) * times;
        if stamina_s < takes_s {
            self.say_to(peer, "You have to catch your breath first.", seconds);
            return true;
        }
        let holds_l = hole.stops_at(false).map_or(f64::INFINITY, |(_, l)| l);
        let most_l = rules.most_l.min(holds_l);
        let spadeful_l = rules.spadeful_l.max(0.0).min(most_l - hole.litres);
        hole.take_out(spadeful_l, context.world);
        // What a detector tells of comes to light once the hole is deep enough for it.
        let (dug, litres) = (hole.at, hole.litres);
        self.holes.watch.spadefuls += 1;
        self.noise
            .make(NoiseKind::Broke(Material::Soil), here, BLOW_J);
        let unearthed = self.unearth((dug, hole_across_m(litres)), litres);
        let found = self.holes.rng.chance(rules.find_share);
        let lost = unearthed.or_else(|| found.then(|| self.holes.something_lost(is_sand)));
        if let Some(player) = self.players.get_mut(&peer) {
            player.digs_from_s = seconds + rules.every_s.max(0.0) * times;
            player.character.facing_rad = heading_rad;
            player.character.stamina_s -= takes_s;
        }
        if let Some((what, cents)) = lost {
            self.holes.watch.found += 1;
            let money = money_text(cents);
            let said = match (is_sand, cents > 0) {
                (true, true) => format!("There is {what} in the sand: {money}."),
                (true, false) => format!("There is {what} in the sand."),
                (false, true) => format!("There is {what} in the earth: {money}."),
                (false, false) => format!("There is {what} in the earth."),
            };
            if let Some(player) = self.players.get_mut(&peer) {
                player.inventory.money_cents += cents;
            }
            self.say_to(peer, &said, seconds);
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", &format!("a player dug up {what}"));
        }
        true
    }

    /// The hole that somebody digs on at a place in Earth-centred metres, by its number.
    fn hole_near(&self, here: DVec3) -> Option<usize> {
        self.holes.dug.iter().position(|hole| {
            let reach_m = hole_across_m(hole.litres) * 0.5 + SAME_HOLE_M;
            hole.hole.is_some() && hole.at.to_ecef().distance(here) < reach_m
        })
    }

    /// The rock at a place over which there is too little soil to begin a hole.
    fn hardly_covers(&self, at: Geodetic) -> Option<Rock> {
        let (rock, deep_m) = self.ground_below(at).rock?;
        (hole_holds_l(deep_m) < WORTH_IT_L).then_some(rock)
    }

    /// The spade of somebody meets rock, which they hear and are told of.
    fn ring_on_rock(
        &mut self,
        (peer, words): (PeerId, &str),
        here: DVec3,
        (heading_rad, seconds): (f64, f64),
    ) {
        self.holes.watch.rang += 1;
        let noise = NoiseKind::Struck(Material::Steel, Material::Masonry);
        self.noise.make(noise, here, BLOW_J);
        let every_s = self.holes.rules.every_s.max(0.0);
        if let Some(player) = self.players.get_mut(&peer) {
            player.digs_from_s = seconds + every_s;
            player.character.facing_rad = heading_rad;
        }
        self.say_to(peer, words, seconds);
    }

    /// Somebody finds what lived on the floor of an old sea in the rock that was laid down
    /// there.
    fn find_a_fossil(&mut self, peer: PeerId, seconds: f64, context: &mut ServerContext<'_>) {
        let (least, most) = FOSSIL_CENTS;
        let cents = least + (self.holes.rng.next_f64() * (most - least) as f64) as i64;
        self.holes.watch.found += 1;
        if let Some(player) = self.players.get_mut(&peer) {
            player.inventory.money_cents += cents;
        }
        let said = format!(
            "There is a fossil shell in the rock: {}.",
            money_text(cents)
        );
        self.say_to(peer, &said, seconds);
        let line = "a player dug up a fossil shell";
        context.ports.telemetry.log(Severity::Info, "play", line);
    }

    fn say_to(&mut self, peer: PeerId, what: &str, seconds: f64) {
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((what.to_owned(), seconds + TOLD_FOR_S));
        }
    }

    /// The ground `out` metres from the middle of `frame`, near `height_m`, if it is
    /// ground that a spade goes into: no road, no floor and not under the sea.
    pub(super) fn soft_ground_at(
        &self,
        frame: &LocalFrame,
        out: DVec3,
        height_m: f64,
    ) -> Option<Geodetic> {
        let at = Geodetic::from_ecef(frame.to_world(out));
        let (latitude, longitude) = (at.latitude_rad, at.longitude_rad);
        let ground_m = self.ground.height_m(latitude, longitude)?;
        let surface_m = self.ground.surface_m(latitude, longitude, height_m)?;
        let at = Geodetic::new(latitude, longitude, ground_m);
        let is_soft = (surface_m - ground_m).abs() < ON_GROUND_M
            && (height_m - ground_m).abs() < 1.0
            && ground_m > self.tide_level_m()
            && is_clear_footway(&self.town, &self.ground, at);
        is_soft.then_some(at)
    }

    /// Whether a place is sand by the sea and not earth.
    pub(super) fn is_sand(&self, at: Geodetic) -> bool {
        let sea_m = self.tide_level_m();
        let frame = LocalFrame::at(at);
        at.height_m - sea_m < SAND_UP_TO_M
            && (0..SEA_WAYS).any(|way| {
                let bearing = f64::from(way) / f64::from(SEA_WAYS) * TAU;
                [0.5, 1.0].into_iter().any(|share| {
                    let out = ow_character::heading_vector(bearing) * (SAND_WITHIN_M * share);
                    let there = Geodetic::from_ecef(frame.to_world(out));
                    self.ground
                        .height_m(there.latitude_rad, there.longitude_rad)
                        .is_some_and(|bed_m| bed_m < sea_m)
                })
            })
    }

    /// The oldest hole goes where there are too many.
    fn make_way_for_a_hole(&mut self, world: &mut World) {
        if self.holes.dug.len() >= MOST {
            self.holes.dug.remove(0).take_away(world);
        }
    }

    /// Takes a bucket out of the ground at a place, and leaves no heap. Says why nothing comes
    /// out where the hole there gets no deeper.
    pub(super) fn dig_out(
        &mut self,
        spot: Geodetic,
        heading_rad: f64,
        rules: &MachineRules,
        context: &mut ServerContext<'_>,
    ) -> Result<Bucketful, String> {
        let seconds = context.clock.simulated_seconds();
        let here = spot.to_ecef();
        let scrapes = |rock: Rock| {
            let word = rock.word();
            format!("The bucket scrapes on {word}: it goes no deeper here.")
        };
        let index = match self.hole_near(here) {
            Some(index) => index,
            None => {
                let bare = self.hardly_covers(spot).filter(|rock| !rock.is_soft());
                if let Some(rock) = bare {
                    self.scrape_on_rock(here);
                    return Err(scrapes(rock));
                }
                self.begin_hole((spot, None), heading_rad, seconds, context)
            }
        };
        let Some(hole) = self.holes.dug.get_mut(index) else {
            return Err("This ground is too hard to dig in.".to_owned());
        };
        hole.minded_s = seconds;
        let stops = hole.stops_at(true);
        let share = bucket_share(rules, hole.layer());
        let rock = match (share, stops) {
            (Err(rock), _) => Some(rock),
            (_, Some((rock, holds_l))) if hole.litres + HARDLY_L >= holds_l => Some(rock),
            _ => None,
        };
        if let Some(rock) = rock {
            hole.show(context.world);
            self.scrape_on_rock(here);
            return Err(scrapes(rock));
        }
        let most_l = rules.hole_most_l;
        if hole.litres + HARDLY_L >= most_l {
            return Err("The sides fall in: it gets no deeper than this.".to_owned());
        }
        let most_l = stops.map_or(most_l, |(_, holds_l)| most_l.min(holds_l));
        let full_l = rules.bucket_l.max(0.0) * share.unwrap_or(1.0);
        let litres = full_l.min(most_l - hole.litres);
        let color = hole.take_out(litres, context.world);
        self.noise
            .make(NoiseKind::Broke(Material::Soil), here, MACHINE_BLOW_J);
        Ok(Bucketful { litres, color })
    }

    /// The bucket of a digger meets rock that it does not break.
    fn scrape_on_rock(&mut self, here: DVec3) {
        self.holes.watch.rang += 1;
        let noise = NoiseKind::Struck(Material::Steel, Material::Masonry);
        self.noise.make(noise, here, MACHINE_BLOW_J);
    }

    /// Lets a bucket of earth fall at a place: back into the hole there, onto the heap
    /// there, or as a new one.
    pub(super) fn heap_up(
        &mut self,
        spot: Geodetic,
        heading_rad: f64,
        Bucketful { litres, color }: Bucketful,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let here = spot.to_ecef();
        self.noise
            .make(NoiseKind::Broke(Material::Soil), here, MACHINE_BLOW_J);
        let near = self.holes.dug.iter().position(|one| {
            let across_m = match one.hole {
                Some(_) => hole_across_m(one.litres),
                None => heap_size_m(one.litres).0,
            };
            one.at.to_ecef().distance(here) < across_m * 0.5 + SAME_HOLE_M
        });
        if let Some(index) = near
            && let Some(one) = self.holes.dug.get_mut(index)
        {
            one.minded_s = seconds;
            if one.hole.is_none() {
                one.heap_color = mixed((one.heap_color, one.litres), (color, litres));
                one.litres += litres;
                one.show(context.world);
                return;
            }
            one.litres -= litres;
            one.show(context.world);
            if one.litres <= 0.0 {
                self.holes.dug.remove(index).take_away(context.world);
            }
            return;
        }
        self.make_way_for_a_hole(context.world);
        let lies = self.as_the_ground_lies(spot, heading_rad);
        let (heap, _) = spawn_replicated(context.world, lies, heap_look(litres, color));
        self.holes.dug.push(Hole {
            at: spot,
            litres,
            minded_s: seconds,
            hole: None,
            heap: Some(heap),
            lower: None,
            rocky: None,
            lies,
            below: self.ground_below(spot),
            heap_color: color,
            is_searched: false,
        });
    }

    /// Begins a hole at the first of two places with its heap at the second, and returns
    /// its number.
    fn begin_hole(
        &mut self,
        (at, beside): (Geodetic, Option<Geodetic>),
        heading_rad: f64,
        seconds: f64,
        context: &mut ServerContext<'_>,
    ) -> usize {
        self.make_way_for_a_hole(context.world);
        let below = self.ground_below(at);
        let color = color_of(below.top);
        let lies = self.as_the_ground_lies(at, heading_rad);
        let (hole, _) = spawn_replicated(context.world, lies, hole_look(0.0, color));
        let heap = beside.map(|beside| {
            let lies = self.as_the_ground_lies(beside, heading_rad + FRAC_PI_2);
            spawn_replicated(context.world, lies, heap_look(0.0, color)).0
        });
        self.holes.dug.push(Hole {
            at,
            litres: 0.0,
            minded_s: seconds,
            hole: Some(hole),
            heap,
            lower: None,
            rocky: None,
            lies,
            below,
            heap_color: color,
            is_searched: false,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a {} digs in the {} at {:.5}, {:.5}{}",
                // A digger leaves its heap elsewhere.
                if beside.is_some() {
                    "player"
                } else {
                    "machine"
                },
                below.top.word(),
                at.latitude_deg(),
                at.longitude_deg(),
                below.rock.map_or(String::new(), |(rock, deep_m)| format!(
                    ", with {} {deep_m:.2} m down",
                    rock.word()
                ))
            ),
        );
        self.holes.dug.len() - 1
    }

    /// Something flat on the ground at a place, tilted as that is drawn there and turned to a
    /// heading.
    pub(super) fn as_the_ground_lies(&self, at: Geodetic, heading_rad: f64) -> Transform {
        let frame = LocalFrame::at(at);
        let height_m = |out: DVec3| {
            let there = Geodetic::from_ecef(frame.to_world(out));
            self.ground
                .drawn_m(there.latitude_rad, there.longitude_rad)
                .unwrap_or(at.height_m)
        };
        let rise = |way: DVec3| {
            let out = way * SLOPE_WITHIN_M;
            (height_m(out) - height_m(-out)) / (2.0 * SLOPE_WITHIN_M)
        };
        let up = DVec3::new(-rise(DVec3::X), 1.0, -rise(DVec3::Z)).normalize_or(DVec3::Y);
        let ahead = ow_character::heading_vector(heading_rad);
        let ahead = (ahead - up * ahead.dot(up)).normalize_or(-DVec3::Z);
        let turn = DQuat::look_to(ahead, up);
        let over_m = height_m(DVec3::ZERO) - at.height_m;
        Transform::from_translation(frame.origin + frame.up * over_m)
            .with_rotation((frame.orientation() * turn).as_quat())
    }

    /// One tick of the holes: takes those away that the sea has reached, and those that
    /// have been left for long.
    pub(super) fn step_holes(&mut self, context: &mut ServerContext<'_>) {
        if context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS) {
            let seconds = context.clock.simulated_seconds();
            let reaches_m = self.config.ocean.level_m() + RUNS_UP_M;
            let watchers = self.watchers();
            let lasts_s = self.holes.rules.lasts_s.max(0.0);
            self.holes.dug.retain_mut(|hole| {
                let here = hole.at.to_ecef();
                if watchers.iter().any(|at| at.distance(here) < NEAR_M) {
                    hole.minded_s = seconds;
                }
                let stays = hole.at.height_m > reaches_m && seconds - hole.minded_s <= lasts_s;
                if !stays {
                    hole.take_away(context.world);
                }
                stays
            });
        }
        self.holes.watch.holes = self
            .holes
            .dug
            .iter()
            .filter(|hole| hole.hole.is_some())
            .map(|hole| (hole.at, hole_across_m(hole.litres)))
            .collect();
        let holes = self.holes.dug.iter().filter(|hole| hole.hole.is_some());
        self.holes.watch.below = holes
            .map(|hole| (hole.below, hole_deep_m(hole.litres)))
            .collect();
        context.world.insert_resource(self.holes.watch.clone());
    }
}
