//! Animals around the players.
//!
//! The world is cut into cells a few hundred metres across. Each cell
//! has one spot, drawn from the cell's own number, where a flock or a pod
//! may gather; what lives there follows from what the spot is (sea,
//! shore, town or open land), and whether it is out follows from the
//! hour and the weather. Groups appear near the players and are taken
//! away far from them, so there is wildlife wherever the players go
//! without the whole coast being simulated.

use super::PlayServer;
use super::weather::wind_of;
use crate::play::GroundTiles;
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_wildlife::{Group, Habitat, Species, WildlifeRules};
use std::collections::BTreeMap;

/// The number of cells to a degree of latitude: cells about 280 m across.
const CELLS_PER_DEGREE: f64 = 400.0;
/// How many cells around a player are looked at, each way.
const CELLS_AROUND: i64 = 2;
/// How near a player a group's spot must be for the group to be put
/// out, in metres.
const APPEAR_WITHIN_M: f64 = 420.0;
/// How far from every player a group's spot must be for the group to be
/// taken away, in metres.
const VANISH_BEYOND_M: f64 = 650.0;
/// How far from a spot the sea is looked for to call the spot a shore,
/// in metres.
const SHORE_REACH_M: f64 = 140.0;
/// How many buildings a tile must hold for a spot in it to be town.
const TOWN_BUILDINGS: usize = 12;
/// How far below the sea's level the ground must be to be sea, in metres.
const SEA_DEPTH_M: f64 = 0.5;
/// How often the cells are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// Mixed into a cell's number to seed what lives there.
const WILDLIFE_SALT: u64 = 0x0077_696c_646c_6966;

/// A group that is out.
struct GroupUnit {
    cell: (i64, i64),
    group: Group,
    /// The frame at the group's spot, at the height of the ground or
    /// the sea there.
    frame: LocalFrame,
    /// The height of the ground or the sea at the spot, in metres.
    surface_m: f64,
    entities: Vec<Entity>,
}

/// The animals.
pub(super) struct Wildlife {
    pub(super) rules: WildlifeRules,
    groups: Vec<GroupUnit>,
    since_looked: u64,
    /// What was last written to the log.
    told: String,
}

fn animal_transform(place: Geodetic, heading_rad: f64, pitch_rad: f64) -> Transform {
    let frame = LocalFrame::at(place);
    let rotation = frame.orientation()
        * DQuat::from_rotation_y(-heading_rad)
        * DQuat::from_rotation_x(pitch_rad);
    Transform::from_translation(frame.origin).with_rotation(rotation.as_quat())
}

impl Wildlife {
    pub(super) fn new(rules: WildlifeRules) -> Self {
        Self {
            rules,
            groups: Vec::new(),
            since_looked: LOOK_EVERY_TICKS,
            told: String::new(),
        }
    }

    /// Where every animal is, with its species.
    pub(super) fn animals(&self) -> Vec<(Species, Geodetic)> {
        self.groups
            .iter()
            .flat_map(|unit| {
                unit.group.animals.iter().map(|animal| {
                    let mut place = Geodetic::from_ecef(unit.frame.to_world(DVec3::new(
                        animal.position.x,
                        0.0,
                        animal.position.z,
                    )));
                    place.height_m = unit.surface_m + animal.position.y;
                    (unit.group.species, place)
                })
            })
            .collect()
    }

    /// How many animals of each species are out, as words for the log.
    fn words(&self) -> String {
        let mut counts: BTreeMap<Species, usize> = BTreeMap::new();
        for unit in &self.groups {
            *counts.entry(unit.group.species).or_default() += unit.group.animals.len();
        }
        if counts.is_empty() {
            return "no animals are about".to_owned();
        }
        counts
            .iter()
            .map(|(species, count)| {
                let s = if *count == 1 { "" } else { "s" };
                format!("{count} {}{s}", species.name())
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// The cell a place is in.
fn cell_of(place: Geodetic) -> (i64, i64) {
    let latitude = place.latitude_rad.to_degrees();
    let longitude = place.longitude_rad.to_degrees();
    (
        (latitude * CELLS_PER_DEGREE).floor() as i64,
        (longitude * CELLS_PER_DEGREE * place.latitude_rad.cos().max(0.01)).floor() as i64,
    )
}

/// A cell's own generator.
fn cell_rng(cell: (i64, i64)) -> SeededRng {
    SeededRng::new(WILDLIFE_SALT ^ (cell.0 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .fork(cell.1 as u64)
}

/// The spot in a cell where its group gathers, at height 0.
fn spot_of(cell: (i64, i64), rng: &mut SeededRng) -> Geodetic {
    let latitude = (cell.0 as f64 + rng.range(0.15, 0.85)) / CELLS_PER_DEGREE;
    let across = (cell.1 as f64 + rng.range(0.15, 0.85)) / CELLS_PER_DEGREE;
    let longitude = across / latitude.to_radians().cos().max(0.01);
    Geodetic::from_degrees(latitude, longitude, 0.0)
}

/// What a spot is, and the height of the ground or the sea there, once
/// the ground around it has arrived.
fn habitat_at(ground: &GroundTiles, spot: Geodetic, sea_m: f64) -> Option<(Habitat, f64)> {
    let height = ground.height_m(spot.latitude_rad, spot.longitude_rad)?;
    let is_sea = |height: f64| height < sea_m - SEA_DEPTH_M;
    if is_sea(height) {
        return Some((Habitat::Sea, sea_m));
    }
    let frame = LocalFrame::at(spot);
    let near_sea = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)]
        .into_iter()
        .any(|(east, north): (f64, f64)| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(
                east * SHORE_REACH_M,
                0.0,
                -north * SHORE_REACH_M,
            )));
            ground
                .height_m(at.latitude_rad, at.longitude_rad)
                .is_some_and(is_sea)
        });
    if near_sea {
        return Some((Habitat::Shore, height));
    }
    let in_town = ground.built_tiles().any(|tile| {
        let bounds = tile.id.bounds();
        tile.buildings.len() >= TOWN_BUILDINGS
            && (bounds.south_rad..bounds.south_rad + bounds.height_rad())
                .contains(&spot.latitude_rad)
            && (bounds.west_rad..bounds.west_rad + bounds.width_rad()).contains(&spot.longitude_rad)
    });
    Some((
        if in_town {
            Habitat::Town
        } else {
            Habitat::Hills
        },
        height,
    ))
}

impl PlayServer {
    /// Where every animal is, with its species' name.
    pub fn wildlife(&self) -> Vec<(&'static str, Geodetic)> {
        self.wildlife
            .animals()
            .into_iter()
            .map(|(species, place)| (species.name(), place))
            .collect()
    }

    /// Where every animal is, for the digest of the world.
    pub(super) fn wildlife_places(&self) -> Vec<Geodetic> {
        self.wildlife
            .animals()
            .into_iter()
            .map(|(_, place)| place)
            .collect()
    }

    /// Puts out the groups whose spots are near the players and whose
    /// hour and weather it is, and takes away the rest.
    fn look_for_wildlife(&mut self, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let hour = self.hour(seconds);
        let sea_m = self.config.ocean.level_m(seconds);
        let weather = self.weather;
        let density = self.wildlife.rules.density.max(0.0);
        let most = self.wildlife.rules.most_animals.max(0.0) as usize;
        let players: Vec<Geodetic> = self
            .players
            .values()
            .filter(|player| player.world_known)
            .map(|player| player.place)
            .collect();
        let nearest = |at: DVec3| {
            players
                .iter()
                .map(|player| player.to_ecef().distance(at))
                .fold(f64::MAX, f64::min)
        };
        let out = |species: Species, share: f64| {
            share < species.presence(hour, weather.rain_mm_h, weather.wind_speed_m_s()) * density
        };

        // Take away the groups that are far off or whose time is over.
        let world = &mut *context.world;
        self.wildlife.groups.retain(|unit| {
            let mut rng = cell_rng(unit.cell);
            let _spot = spot_of(unit.cell, &mut rng);
            let share = rng.next_f64();
            let stays =
                nearest(unit.frame.origin) <= VANISH_BEYOND_M && out(unit.group.species, share);
            if !stays {
                for entity in &unit.entities {
                    world.despawn(*entity);
                }
            }
            stays
        });

        let mut cells: Vec<(i64, i64)> = Vec::new();
        for player in &players {
            let (row, column) = cell_of(*player);
            for d_row in -CELLS_AROUND..=CELLS_AROUND {
                for d_column in -CELLS_AROUND..=CELLS_AROUND {
                    let cell = (row + d_row, column + d_column);
                    if !cells.contains(&cell) {
                        cells.push(cell);
                    }
                }
            }
        }
        cells.sort_unstable();
        for cell in cells {
            if self.wildlife.groups.iter().any(|unit| unit.cell == cell) {
                continue;
            }
            let mut rng = cell_rng(cell);
            let spot = spot_of(cell, &mut rng);
            let share = rng.next_f64();
            if nearest(spot.to_ecef()) > APPEAR_WITHIN_M {
                continue;
            }
            let Some((habitat, surface_m)) = habitat_at(&self.ground, spot, sea_m) else {
                continue;
            };
            let living: Vec<Species> = Species::living_in(habitat).collect();
            let Some(&species) = living.get(rng.index(living.len().max(1))) else {
                continue;
            };
            if !out(species, share) {
                continue;
            }
            let group = Group::new(species, rng.next_u64());
            let animals: usize = self
                .wildlife
                .groups
                .iter()
                .map(|unit| unit.group.animals.len())
                .sum();
            if animals + group.animals.len() > most {
                continue;
            }
            let home = Geodetic::new(spot.latitude_rad, spot.longitude_rad, surface_m);
            let frame = LocalFrame::at(home);
            let (span, height, length) = species.size_m();
            let entities = group
                .animals
                .iter()
                .map(|_| {
                    spawn_replicated(
                        world,
                        animal_transform(home, 0.0, 0.0),
                        Appearance::Figure {
                            kind: if species.swims() {
                                StandIn::Dolphin
                            } else {
                                StandIn::Bird
                            },
                            size: Vec3::new(span as f32, height as f32, length as f32),
                            color: species.color(),
                            ground_drop: 0.0,
                        },
                    )
                    .0
                })
                .collect();
            self.wildlife.groups.push(GroupUnit {
                cell,
                group,
                frame,
                surface_m,
                entities,
            });
        }

        let words = self.wildlife.words();
        if words != self.wildlife.told {
            self.wildlife.told.clone_from(&words);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("wildlife around the players: {words}"),
            );
        }
    }

    /// Keeps the animals in step with the players, the hour and the
    /// weather, and moves them for `dt` seconds.
    pub(super) fn step_wildlife(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.wildlife.since_looked += 1;
        if self.wildlife.since_looked >= LOOK_EVERY_TICKS {
            self.wildlife.since_looked = 0;
            self.look_for_wildlife(context);
        }
        let sea_m = self.config.ocean.level_m(context.clock.simulated_seconds());
        let weather = self.weather;
        for unit in &mut self.wildlife.groups {
            let (low, high) = unit.group.species.height_band_m();
            let wind = wind_of(&weather, ((low + high) * 0.5).max(1.0));
            unit.group.step(dt, wind);
            for (animal, entity) in unit.group.animals.iter().zip(&unit.entities) {
                let mut place = Geodetic::from_ecef(unit.frame.to_world(DVec3::new(
                    animal.position.x,
                    0.0,
                    animal.position.z,
                )));
                // Over whatever is under the animal now: a flock that
                // crosses a hill climbs it, and one over the sea keeps to
                // the sea's level.
                let surface = self
                    .ground
                    .height_m(place.latitude_rad, place.longitude_rad)
                    .map_or(unit.surface_m, |ground| ground.max(sea_m));
                place.height_m = if unit.group.species.swims() {
                    sea_m + animal.position.y
                } else {
                    surface + animal.position.y
                };
                if let Some(shown) = context.world.get_mut::<Transform>(*entity) {
                    *shown = animal_transform(place, animal.heading_rad(), animal.pitch_rad());
                }
            }
        }
    }
}
