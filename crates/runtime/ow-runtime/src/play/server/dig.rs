//! Holes players dig in sand and earth with a spade, and the heaps beside them.
//!
//! A spadeful widens the hole in front of the player, or begins one, and goes onto the
//! heap to their right. Now and then there is something in it that somebody lost. The
//! sea fills the holes it reaches, and the others are gone some time after everybody has
//! left.

use super::PlayServer;
use super::town::is_clear_footway;
use crate::{ServerContext, spawn_replicated};
use ow_destruction::{DigRules, Material, heap_size_m, hole_across_m};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::{Effect, money_text};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use ow_sound::NoiseKind;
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
/// Dry sand and earth, as linear red, green, blue and alpha.
const SAND: [f32; 4] = [0.6, 0.52, 0.36, 1.0];
const EARTH: [f32; 4] = [0.17, 0.11, 0.065, 1.0];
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
    color: [f32; 4],
}

impl Hole {
    fn take_away(&self, world: &mut World) {
        for entity in [self.hole, self.heap].into_iter().flatten() {
            world.despawn(entity);
        }
    }

    /// Shows it as large as it is.
    fn show(&self, world: &mut World) {
        for (entity, look) in [
            (self.hole, hole_look(self.litres, self.color)),
            (self.heap, heap_look(self.litres, self.color)),
        ] {
            if let Some(shown) = entity.and_then(|entity| world.get_mut::<Appearance>(entity)) {
                *shown = look;
            }
        }
    }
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
    fn something_lost(&mut self) -> (&'static str, i64) {
        let all: f64 = LOST.iter().map(|(_, share, _)| share).sum();
        let mut left = self.rng.next_f64() * all;
        for (what, share, (least, most)) in LOST {
            left -= share;
            if left <= 0.0 {
                let worth = least + (self.rng.next_f64() * (most - least) as f64) as i64;
                return (what, worth);
            }
        }
        ("a sea shell", 0)
    }
}

/// How a hole that `litres` came out of looks.
fn hole_look(litres: f64, color: [f32; 4]) -> Appearance {
    let across_m = hole_across_m(litres) as f32;
    figure(StandIn::Hole, (across_m, RIM_M), color)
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
        let is_spent = player.character.stamina_s < rules.stamina_s;
        let frame = LocalFrame::at(player.place);
        let ahead = ow_character::heading_vector(heading_rad);
        let Some(spot) = self.soft_ground_at(&frame, ahead * AHEAD_M, player.place.height_m) else {
            return false;
        };
        if is_spent {
            self.say_to(peer, "You have to catch your breath first.", seconds);
            return true;
        }
        let here = spot.to_ecef();
        let near = self.holes.dug.iter().position(|hole| {
            let reach_m = hole_across_m(hole.litres) * 0.5 + SAME_HOLE_M;
            hole.hole.is_some() && hole.at.to_ecef().distance(here) < reach_m
        });
        let index = match near {
            Some(index) => index,
            None => {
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
        if hole.litres >= rules.most_l {
            self.say_to(
                peer,
                "The sides fall in: it gets no deeper than this.",
                seconds,
            );
            return true;
        }
        hole.litres = (hole.litres + rules.spadeful_l.max(0.0)).min(rules.most_l);
        hole.show(context.world);
        self.holes.watch.spadefuls += 1;
        self.noise
            .make(NoiseKind::Broke(Material::Soil), here, BLOW_J);
        // What a detector tells of comes to light once the hole is deep enough for it.
        let (dug, litres) = (hole.at, hole.litres);
        let unearthed = self.unearth((dug, hole_across_m(litres)), litres);
        let found = self.holes.rng.chance(rules.find_share);
        let lost = unearthed.or_else(|| found.then(|| self.holes.something_lost()));
        if let Some(player) = self.players.get_mut(&peer) {
            player.digs_from_s = seconds + rules.every_s.max(0.0);
            player.character.facing_rad = heading_rad;
            player.character.stamina_s -= rules.stamina_s.max(0.0);
        }
        if let Some((what, cents)) = lost {
            self.holes.watch.found += 1;
            let said = if cents > 0 {
                format!("There is {what} in the sand: {}.", money_text(cents))
            } else {
                format!("There is {what} in the sand.")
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

    /// Takes so many litres of earth out of the ground at a place, of at most so many out of
    /// one hole, and leaves no heap. Returns false when the hole there gets no deeper.
    pub(super) fn dig_out(
        &mut self,
        spot: Geodetic,
        heading_rad: f64,
        (litres, most_l): (f64, f64),
        context: &mut ServerContext<'_>,
    ) -> bool {
        let seconds = context.clock.simulated_seconds();
        let here = spot.to_ecef();
        let near = self.holes.dug.iter().position(|hole| {
            let reach_m = hole_across_m(hole.litres) * 0.5 + SAME_HOLE_M;
            hole.hole.is_some() && hole.at.to_ecef().distance(here) < reach_m
        });
        let index =
            near.unwrap_or_else(|| self.begin_hole((spot, None), heading_rad, seconds, context));
        let Some(hole) = self.holes.dug.get_mut(index) else {
            return false;
        };
        hole.minded_s = seconds;
        if hole.litres >= most_l {
            return false;
        }
        hole.litres = (hole.litres + litres).min(most_l);
        hole.show(context.world);
        self.noise
            .make(NoiseKind::Broke(Material::Soil), here, MACHINE_BLOW_J);
        true
    }

    /// Lets so many litres of earth fall at a place: back into the hole there, onto the heap
    /// there, or as a new one.
    pub(super) fn heap_up(
        &mut self,
        spot: Geodetic,
        heading_rad: f64,
        litres: f64,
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
        let color = if self.is_sand(spot) { SAND } else { EARTH };
        let lies = self.as_the_ground_lies(spot, heading_rad);
        let (heap, _) = spawn_replicated(context.world, lies, heap_look(litres, color));
        self.holes.dug.push(Hole {
            at: spot,
            litres,
            minded_s: seconds,
            hole: None,
            heap: Some(heap),
            color,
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
        let color = if self.is_sand(at) { SAND } else { EARTH };
        let [hole, heap] = [
            (Some(at), hole_look(0.0, color), heading_rad),
            (beside, heap_look(0.0, color), heading_rad + FRAC_PI_2),
        ]
        .map(|(place, look, turned_rad)| {
            let lies = self.as_the_ground_lies(place?, turned_rad);
            Some(spawn_replicated(context.world, lies, look).0)
        });
        self.holes.dug.push(Hole {
            at,
            litres: 0.0,
            minded_s: seconds,
            hole,
            heap,
            color,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a {} digs in the {} at {:.5}, {:.5}",
                // A digger leaves its heap elsewhere.
                if beside.is_some() {
                    "player"
                } else {
                    "machine"
                },
                if color == SAND { "sand" } else { "earth" },
                at.latitude_deg(),
                at.longitude_deg()
            ),
        );
        self.holes.dug.len() - 1
    }

    /// Something flat at a place, tilted as the ground is there and turned to a heading.
    pub(super) fn as_the_ground_lies(&self, at: Geodetic, heading_rad: f64) -> Transform {
        let frame = LocalFrame::at(at);
        let height_m = |out: DVec3| {
            let there = Geodetic::from_ecef(frame.to_world(out));
            self.ground
                .height_m(there.latitude_rad, there.longitude_rad)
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
        Transform::from_translation(frame.origin)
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
        context.world.insert_resource(self.holes.watch.clone());
    }
}
