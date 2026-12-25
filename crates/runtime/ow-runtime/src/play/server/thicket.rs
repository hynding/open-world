//! Wild plants as something to come up against.
//!
//! Clients draw the wild plants they work out from the tiles. The server
//! works out the same ones near each player: the trunks of the trees are
//! solid, and scrub slows whoever pushes through it on foot.

use super::PlayServer;
use crate::ServerContext;
use crate::wild::{Bars, LandSurvey, around};
use ow_built::BuiltTile;
use ow_ecology::{CELL_LEVEL, Creature, Detail, Plant, PlantForm};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Transform};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_wildlife::Species;
use std::collections::BTreeMap;

/// How often the plants around the players are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 20;
/// Trees this near a player are solid, and stay so until they are this
/// far, in metres.
const SOLID_WITHIN_M: f64 = 45.0;
const SOLID_UNTIL_M: f64 = 60.0;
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
/// The most that scrub takes of someone's pace on foot.
const MOST_SLOWED: f64 = 0.55;
/// The metres in a radian of latitude.
const METRES_PER_RAD: f64 = 6_371_009.0;

/// The plants of one cell that matter to someone in it.
struct Cell {
    trees: Vec<Tree>,
    scrub: Vec<Plant>,
}

struct Tree {
    plant: Plant,
    foot: DVec3,
    body: Option<BodyId>,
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

/// A trunk to run into.
fn trunk_body(physics: &mut dyn PhysicsPort, plant: &Plant) -> Option<BodyId> {
    let (radius_m, bare_m) = (trunk_m(plant), plant.height_m * BARE_SHARE);
    let mut middle = foot_of(plant);
    middle.height_m += bare_m * 0.5;
    let frame = LocalFrame::at(middle);
    let transform =
        Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, transform))
        .ok()?;
    let shape = Shape::Capsule {
        half_height_m: (bare_m * 0.5) as f32,
        radius_m: radius_m as f32,
    };
    if physics
        .add_collider(body, ColliderDesc::new(shape))
        .is_err()
    {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

/// How far apart two places are over the ground, in metres.
fn apart_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    ((a.0 - b.0).hypot((a.1 - b.1) * a.0.cos())) * METRES_PER_RAD
}

impl Cell {
    fn drop_bodies(&mut self, physics: &mut dyn PhysicsPort) {
        for tree in &mut self.trees {
            if let Some(body) = tree.body.take() {
                let _ = physics.remove_body(body);
            }
        }
    }
}

impl Thicket {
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
                        < plant.radius_m * 0.8
            })
            .map(|plant| plant.height_m)
            .fold(0.0, f64::max);
        let thick = ((deepest - STEPPED_OVER_M) / (THICKEST_M - STEPPED_OVER_M)).clamp(0.0, 1.0);
        1.0 - MOST_SLOWED * thick.sqrt()
    }

    fn watch(&self) -> ThicketWatch {
        ThicketWatch {
            trees: self
                .cells
                .values()
                .flat_map(|cell| &cell.trees)
                .filter(|tree| tree.body.is_some())
                .map(|tree| (foot_of(&tree.plant), trunk_m(&tree.plant)))
                .collect(),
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
            Species::Coyote => Creature::Coyote,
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
        let physics = context.ports.physics.as_mut();
        let solid = physics.capabilities().collisions;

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
                let reach_rad = SOLID_WITHIN_M / METRES_PER_RAD;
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
        self.thicket.cells.retain(|id, cell| {
            let stays = near.contains(id);
            if !stays {
                cell.drop_bodies(physics);
            }
            stays
        });

        let ground = &self.ground;
        let missing: Vec<TileId> = near
            .iter()
            .filter(|id| !self.thicket.cells.contains_key(id))
            .copied()
            .collect();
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
            }
            let height = |latitude: f64, longitude: f64| ground.height_m(latitude, longitude);
            let Some(survey) = LandSurvey::of(id, &bars, &height) else {
                continue;
            };
            made += 1;
            let mut cell = Cell {
                trees: Vec::new(),
                scrub: Vec::new(),
            };
            for plant in survey.plants(id, Detail::Middle, density) {
                match plant.kind.form() {
                    PlantForm::Tree => cell.trees.push(Tree {
                        foot: foot_of(&plant).to_ecef(),
                        plant,
                        body: None,
                    }),
                    PlantForm::Shrub if plant.height_m > STEPPED_OVER_M => cell.scrub.push(plant),
                    _ => {}
                }
            }
            self.thicket.cells.insert(id, cell);
        }

        let spots: Vec<DVec3> = places.iter().map(Geodetic::to_ecef).collect();
        // Nothing grows up through a car that stands there already.
        let cars: Vec<DVec3> = self.cars.iter().map(|unit| unit.place.to_ecef()).collect();
        for tree in self
            .thicket
            .cells
            .values_mut()
            .flat_map(|cell| &mut cell.trees)
        {
            let away_m = spots
                .iter()
                .map(|spot| spot.distance(tree.foot))
                .fold(f64::INFINITY, f64::min);
            match tree.body {
                None if solid && away_m < SOLID_WITHIN_M => {
                    let is_clear = cars.iter().all(|car| car.distance(tree.foot) > 3.5);
                    if is_clear {
                        tree.body = trunk_body(physics, &tree.plant);
                    }
                }
                Some(body) if away_m > SOLID_UNTIL_M => {
                    let _ = physics.remove_body(body);
                    tree.body = None;
                }
                _ => {}
            }
        }
        let watch = self.thicket.watch();
        context.world.insert_resource(watch);
    }
}
