//! Wild plants as something to come up against.
//!
//! Clients draw the wild plants they work out from the tiles. The server
//! works out the same ones near each player: the trees stand among the
//! things that can be run into and brought down, and scrub slows whoever
//! pushes through it on foot.

use super::PlayServer;
use super::damage::{Damage, Post, Top};
use super::flowers::is_picked;
use crate::ServerContext;
use crate::wild::{Bars, LandSurvey, around, young_in};
use ow_built::{BuiltTile, GeoPoint, Grove, TreeKind};
use ow_ecology::{CELL_LEVEL, Creature, Detail, Plant, PlantForm};
use ow_geo::{Geodetic, TileId};
use ow_math::DVec3;
use ow_terrain::TerrainTile;
use ow_wildlife::Species;
use std::collections::{BTreeMap, BTreeSet};

/// How often the plants around the players are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 20;
/// How far round a player plants are worked out, in metres: farther than
/// trunks are put up.
const REACH_M: f64 = 45.0;
/// How many cells are worked out at one look, so that no tick is long.
const CELLS_PER_LOOK: usize = 1;
/// The share of a tree's height that is trunk to walk into.
const BARE_SHARE: f64 = 0.24;
/// The radius of a trunk against the tree's height, and the least, in
/// metres.
const TRUNK_SHARE: f64 = 0.034;
const LEAST_TRUNK_M: f64 = 0.09;
/// Scrub lower than this is stepped over, in metres, and scrub this high
/// slows someone all it can.
const STEPPED_OVER_M: f64 = 0.6;
const THICKEST_M: f64 = 2.4;
/// How far out from its middle a clump of scrub is dense enough to slow anybody, as a share of
/// its radius: its rim is twigs.
const DENSE_SHARE: f64 = 0.45;
/// The most that scrub takes of someone's pace on foot.
const MOST_SLOWED: f64 = 0.55;
/// The metres in a radian of latitude.
const METRES_PER_RAD: f64 = 6_371_009.0;

/// The plants of one cell that matter to someone in it.
struct Cell {
    /// Those that are picked from, whether they flower now or not.
    herbs: Vec<Plant>,
    /// Its trees as large as they get, and as things that stand now.
    grown: Vec<Plant>,
    trees: Vec<Post>,
    scrub: Vec<Plant>,
}

/// The wild plants near the players.
#[derive(Default)]
pub(super) struct Thicket {
    cells: BTreeMap<TileId, Cell>,
    since_looked: u64,
}

/// How the wild plants around the players stand, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ThicketWatch {
    /// The solid trees: each one's foot and its trunk's radius in metres.
    pub trees: Vec<(Geodetic, f64)>,
    /// The scrub near the players that slows whoever is in it: where, how
    /// far it spreads and how high it stands, in metres.
    pub scrub: Vec<(Geodetic, f64, f64)>,
}

/// The radius of a wild tree's trunk, in metres.
fn trunk_m(plant: &Plant) -> f64 {
    (plant.height_m * TRUNK_SHARE).max(LEAST_TRUNK_M)
}

fn foot_of(plant: &Plant) -> Geodetic {
    Geodetic::new(plant.latitude_rad, plant.longitude_rad, plant.base_m)
}

/// A wild tree as something that stands and can be run into, like the trees
/// of the map: its key is its number in its cell.
fn standing(plant: &Plant) -> Post {
    (
        Damage::tree_key(plant.number),
        (
            GeoPoint::new(
                plant.longitude_rad.to_degrees(),
                plant.latitude_rad.to_degrees(),
            ),
            plant.base_m as f32,
        ),
        (trunk_m(plant), plant.height_m * BARE_SHARE, plant.height_m),
        Top::Crown(TreeKind::Broadleaf, plant.radius_m),
    )
}

/// How far apart two places are over the ground, in metres.
fn apart_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).hypot((a.1 - b.1) * a.0.cos())) * METRES_PER_RAD
}

/// The trees of a cell as things that stand, those that a grove has as young as large as they
/// are.
fn as_they_stand(cell: TileId, grown: &[Plant], grove: &Grove) -> Vec<Post> {
    let young = young_in(grove, cell);
    let now = |plant: &Plant| {
        let share = young.get(&plant.number).copied().unwrap_or(1.0);
        standing(&Plant {
            height_m: plant.height_m * share,
            radius_m: plant.radius_m * share,
            ..*plant
        })
    };
    grown.iter().map(now).collect()
}

impl Thicket {
    /// Has the trees of some cells, or of all, be as large as a grove says. Returns those that
    /// are otherwise now.
    pub(super) fn grow(
        &mut self,
        grove: &Grove,
        (cells, all): (&BTreeSet<TileId>, bool),
    ) -> Vec<(TileId, u32)> {
        let mut otherwise = Vec::new();
        for (id, cell) in &mut self.cells {
            if !all && !cells.contains(id) {
                continue;
            }
            let now = as_they_stand(*id, &cell.grown, grove);
            let both = cell.trees.iter().zip(&now).zip(&cell.grown);
            let changed = both.filter(|((before, now), _)| before.2 != now.2);
            otherwise.extend(changed.map(|(_, plant)| (*id, plant.number)));
            cell.trees = now;
        }
        otherwise
    }

    /// Where a tree of a cell stands, how high the ground is there, and how high it is and how
    /// wide its crown when it is grown, in metres.
    pub(super) fn tree(&self, cell: TileId, number: u32) -> Option<(GeoPoint, f32, f32, f32)> {
        let trees = &self.cells.get(&cell)?.grown;
        let plant = trees.iter().find(|plant| plant.number == number)?;
        let (_, (point, base_m), ..) = standing(plant);
        Some((point, base_m, plant.height_m as f32, plant.radius_m as f32))
    }

    /// The cells that are here.
    pub(super) fn cells(&self) -> impl Iterator<Item = TileId> + '_ {
        self.cells.keys().copied()
    }

    /// The share of their pace someone on foot keeps at a place, 0 to 1.
    pub(super) fn pace_at(&self, place: Geodetic) -> f64 {
        let id = TileId::containing(CELL_LEVEL, place.latitude_rad, place.longitude_rad);
        let Some(cell) = self.cells.get(&id) else {
            return 1.0;
        };
        let here = (place.latitude_rad, place.longitude_rad);
        let deepest = cell
            .scrub
            .iter()
            .filter(|plant| {
                // Only while the feet are in it, not flying over.
                (place.height_m - plant.base_m).abs() < plant.height_m
                    && apart_m(here, (plant.latitude_rad, plant.longitude_rad))
                        < plant.radius_m * DENSE_SHARE
            })
            .map(|plant| plant.height_m)
            .fold(0.0, f64::max);
        let thick = ((deepest - STEPPED_OVER_M) / (THICKEST_M - STEPPED_OVER_M)).clamp(0.0, 1.0);
        1.0 - MOST_SLOWED * thick.sqrt()
    }

    /// The plants that are picked from within so many metres of a place, given in Earth-centred
    /// metres, each with its cell.
    pub(super) fn herbs_near(
        &self,
        here: DVec3,
        within_m: f64,
    ) -> impl Iterator<Item = (TileId, &Plant)> {
        let at = Geodetic::from_ecef(here);
        let here = (at.latitude_rad, at.longitude_rad);
        let cell = TileId::containing(CELL_LEVEL, here.0, here.1);
        let found = self
            .cells
            .iter()
            .filter(move |(id, _)| id.x.abs_diff(cell.x) <= 1 && id.y.abs_diff(cell.y) <= 1);
        found.flat_map(move |(id, cell)| {
            (cell.herbs.iter())
                .filter(move |plant| {
                    apart_m(here, (plant.latitude_rad, plant.longitude_rad)) < within_m
                })
                .map(|plant| (*id, plant))
        })
    }

    /// The trees of each cell, as things that stand.
    pub(super) fn standing(&self) -> impl Iterator<Item = (TileId, &[Post])> {
        self.cells
            .iter()
            .map(|(id, cell)| (*id, cell.trees.as_slice()))
    }

    fn watch(&self, trees: Vec<(Geodetic, f64)>) -> ThicketWatch {
        ThicketWatch {
            trees,
            scrub: self
                .cells
                .values()
                .flat_map(|cell| &cell.scrub)
                .map(|plant| (foot_of(plant), plant.radius_m, plant.height_m))
                .collect(),
        }
    }
}

impl PlayServer {
    /// The animals of a species there are, against what is usual.
    pub(super) fn plenty_of(&self, species: Species) -> f64 {
        let creature = match species {
            Species::Deer => Creature::Deer,
            // What hunts rabbits fares as what else does.
            Species::Coyote | Species::Bobcat | Species::MountainLion => Creature::Coyote,
            Species::Hawk => Creature::Hawk,
            Species::Rabbit => Creature::Rabbit,
            // The sea and the town feed their own.
            _ => return 1.0,
        };
        self.year.numbers().of(creature)
    }

    /// Keeps the plants around the players in step with where they are.
    pub(super) fn step_thicket(&mut self, context: &mut ServerContext<'_>) {
        self.thicket.since_looked += 1;
        if self.thicket.since_looked < LOOK_EVERY_TICKS {
            return;
        }
        self.thicket.since_looked = 0;
        let density = self.year.rules().plants.clamp(0.0, 1.0);
        let places: Vec<Geodetic> = self
            .players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place)
            .collect();

        let mut near: Vec<TileId> = Vec::new();
        for place in &places {
            // Where the player is first.
            for (north, east) in [
                (0.0, 0.0),
                (1.0, 0.0),
                (-1.0, 0.0),
                (0.0, 1.0),
                (0.0, -1.0),
                (0.7, 0.7),
                (0.7, -0.7),
                (-0.7, 0.7),
                (-0.7, -0.7),
            ] {
                let reach_rad = REACH_M / METRES_PER_RAD;
                let id = TileId::containing(
                    CELL_LEVEL,
                    place.latitude_rad + north * reach_rad,
                    place.longitude_rad + east * reach_rad / place.latitude_rad.cos().max(0.01),
                );
                if !near.contains(&id) {
                    near.push(id);
                }
            }
        }
        if density <= 0.0 {
            near.clear();
        }
        self.thicket.cells.retain(|id, _| near.contains(id));

        let ground = &self.ground;
        let missing: Vec<TileId> = near
            .iter()
            .filter(|id| !self.thicket.cells.contains_key(id))
            .copied()
            .collect();
        let mut raked = self.courts.raked();
        raked.extend(crate::landmarks::bare_within(&self.config.landmarks));
        let mut made = 0;
        for id in missing {
            if made >= CELLS_PER_LOOK {
                break;
            }
            // The streets and houses must be known, or trees would stand in
            // them.
            let area = around(id);
            let corners = [
                (area.south_rad, area.west_rad),
                (area.south_rad, area.east_rad),
                (area.north_rad, area.west_rad),
                (area.north_rad, area.east_rad),
            ];
            if !corners
                .iter()
                .all(|(latitude, longitude)| ground.is_ready_at(*latitude, *longitude))
            {
                continue;
            }
            let mut bars = Bars::default();
            let touching = |tile: &&BuiltTile| tile.id.bounds().intersects(&area);
            for tile in ground.built_tiles().filter(touching) {
                bars.add(id, &tile.buildings, &tile.roads);
                bars.add_paved(id, &tile.areas);
            }
            let under = |tile: &&TerrainTile| tile.id().bounds().intersects(&area);
            for tile in ground.terrain_tiles().filter(under) {
                bars.add_waters(id, tile);
            }
            bars.add_places(id, &raked);
            let height = |latitude: f64, longitude: f64| ground.undug_m(latitude, longitude);
            let Some(survey) = LandSurvey::of(id, &bars, &height) else {
                continue;
            };
            made += 1;
            let mut cell = Cell {
                herbs: Vec::new(),
                grown: Vec::new(),
                trees: Vec::new(),
                scrub: Vec::new(),
            };
            for plant in survey.plants(id, Detail::Near, density) {
                if is_picked(&plant) {
                    cell.herbs.push(plant);
                }
                match plant.kind.form() {
                    PlantForm::Tree => cell.grown.push(plant),
                    PlantForm::Shrub if plant.height_m > STEPPED_OVER_M => cell.scrub.push(plant),
                    _ => {}
                }
            }
            cell.trees = as_they_stand(id, &cell.grown, &self.growth.grove);
            self.thicket.cells.insert(id, cell);
        }

        let watch = self.thicket.watch(self.damage.wild_trunks());
        context.world.insert_resource(watch);
    }
}
