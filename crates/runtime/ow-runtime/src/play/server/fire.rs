//! Fire.
//!
//! A thing on fire is a line in the damage record: its condition says it
//! is burning. Twice a second each burning tree in the tiles the session
//! holds burns a little further, by its size and the rain, and may pass
//! the fire to the trees around it, by how near their crowns are, the
//! wind, the damp and the rain. Whether it passes is drawn from the
//! session's seed, the step and the two trees, so the same session burns
//! the same way every time. A tree that burns out is left a black trunk.
//! Fire in a tile nobody is near waits until the tile is read again.

use super::PlayServer;
use super::damage::Damage;
use crate::ServerContext;
use ow_built::{BuiltTile, Tree, trunk_of};
use ow_destruction::{Material, burn, catch_chance};
use ow_geo::{Geodetic, TileId};
use ow_math::SeededRng;
use ow_port_telemetry::Severity;
use std::collections::BTreeMap;

/// How often fire is stepped, in ticks.
pub(super) const FIRE_EVERY_TICKS: u64 = 30;
/// The most burning things fire is passed on from in one step; the rest
/// take their turn in the steps after.
const SPREAD_FROM_MOST: usize = 24;
/// Mixed into the seed of whether a fire passes on.
const FIRE_SALT: u64 = 0x0066_6972_6573;

/// A request to set fire to the standing tree nearest a place. Left as
/// a resource of the server's world, it is taken up at the next step of
/// fire; a scenario's script does the same with `light_fire`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ignite {
    /// Where to look from.
    pub at: Geodetic,
    /// How far to look, in metres.
    pub within_m: f64,
}

/// The mass of a tree that burns, in kilograms: its trunk.
fn tree_mass_kg(tree: &Tree) -> Option<f64> {
    let (radius_m, _) = trunk_of(tree)?;
    Some(
        std::f64::consts::PI
            * radius_m
            * radius_m
            * f64::from(tree.height_m)
            * Material::Plant.density_kg_m3(),
    )
}

/// Metres east and north from one place to another near it.
fn east_north_m(from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    let (from_lat, from_lon) = (from.0.to_radians(), from.1.to_radians());
    let (to_lat, to_lon) = (to.0.to_radians(), to.1.to_radians());
    (
        (to_lon - from_lon) * from_lat.cos() * super::EARTH_RADIUS_M,
        (to_lat - from_lat) * super::EARTH_RADIUS_M,
    )
}

impl PlayServer {
    /// How many things are on fire and how many have burnt out.
    pub fn fires(&self) -> (usize, usize) {
        let mut counts = (0, 0);
        for (_, tile) in self.damage.book.tiles() {
            for (_, condition) in tile.iter() {
                if condition.burning {
                    counts.0 += 1;
                } else if condition.burnt >= 1.0 {
                    counts.1 += 1;
                }
            }
        }
        counts
    }

    /// Where trees burn in the tiles the session holds.
    pub(super) fn burning_trees(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.ground.built_tiles().flat_map(|tile| {
            let damage = self.damage.book.tile(tile.id);
            let keys = damage.into_iter().flat_map(|damage| damage.burning());
            keys.filter(|key| key.kind == ow_destruction::ObjectKind::Tree)
                .filter_map(|key| tile.trees.get(key.index as usize))
                .map(|tree| {
                    Geodetic::from_degrees(tree.point.latitude_deg, tree.point.longitude_deg, 0.0)
                })
        })
    }

    /// Sets fire to the standing tree nearest a place, if one that can
    /// burn is within `within_m` metres and fire is allowed. Returns how
    /// far away it was, in metres.
    pub fn light_nearest_tree(&mut self, at: Geodetic, within_m: f64) -> Option<f64> {
        if self.damage.fire_rules.enabled < 0.5 {
            return None;
        }
        let here = (at.latitude_rad.to_degrees(), at.longitude_rad.to_degrees());
        let mut nearest: Option<(f64, TileId, u32)> = None;
        for tile in self.ground.built_tiles() {
            for (index, tree) in tile.trees.iter().enumerate() {
                let condition = self
                    .damage
                    .book
                    .condition(tile.id, Damage::tree_key(index as u32));
                if condition.burning || condition.is_destroyed() || trunk_of(tree).is_none() {
                    continue;
                }
                let (east, north) =
                    east_north_m(here, (tree.point.latitude_deg, tree.point.longitude_deg));
                let distance = east.hypot(north);
                if distance <= within_m && nearest.is_none_or(|(best, _, _)| distance < best) {
                    nearest = Some((distance, tile.id, index as u32));
                }
            }
        }
        let (distance, tile, index) = nearest?;
        let key = Damage::tree_key(index);
        let mut condition = self.damage.book.condition(tile, key);
        condition.burning = true;
        self.damage.book.set(tile, key, condition);
        Some(distance)
    }

    /// One step of fire over `dt` seconds.
    pub(super) fn step_fire(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.damage.fire_steps += 1;
        if let Some(request) = context.world.remove_resource::<Ignite>() {
            let lit = self.light_nearest_tree(request.at, request.within_m);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &match lit {
                    Some(distance_m) => {
                        format!("fire: a tree {distance_m:.0} m away was set alight")
                    }
                    None => "fire: there was no tree to set alight".to_owned(),
                },
            );
        }
        let rules = self.damage.fire_rules;
        let skies = self.skies();
        let sky_over = |tree: &Tree| {
            let at = Geodetic::from_degrees(tree.point.latitude_deg, tree.point.longitude_deg, 0.0);
            skies.at(at.to_ecef())
        };
        let tiles: BTreeMap<TileId, &BuiltTile> = self
            .ground
            .built_tiles()
            .map(|tile| (tile.id, tile))
            .collect();
        let burning: Vec<(TileId, u32)> = self
            .damage
            .book
            .tiles()
            .filter(|(tile, _)| tiles.contains_key(tile))
            .flat_map(|(tile, damage)| {
                damage
                    .burning()
                    .filter(|key| key.kind == ow_destruction::ObjectKind::Tree)
                    .map(move |key| (tile, key.index))
            })
            .collect();

        // Each burning tree burns a little further.
        let mut burnt_down = Vec::new();
        for (tile, index) in &burning {
            let Some(tree) = tiles
                .get(tile)
                .and_then(|held| held.trees.get(*index as usize))
            else {
                continue;
            };
            let key = Damage::tree_key(*index);
            let mut condition = self.damage.book.condition(*tile, key);
            let mass_kg = tree_mass_kg(tree).unwrap_or(0.0);
            let step = burn(
                &mut condition,
                Material::Plant,
                mass_kg,
                dt,
                sky_over(tree).rain_mm_h,
                &rules,
            );
            self.damage.book.set(*tile, key, condition);
            if step.destroyed {
                burnt_down.push((*tile, *index));
            }
        }

        // And may pass the fire on. The reach is the furthest fire can
        // pass at all, straight downwind.
        let mut caught = Vec::new();
        let from = (self.damage.fire_steps as usize * SPREAD_FROM_MOST) % burning.len().max(1);
        for (tile, index) in burning
            .iter()
            .cycle()
            .skip(from)
            .take(burning.len().min(SPREAD_FROM_MOST))
        {
            let Some(source) = tiles
                .get(tile)
                .and_then(|held| held.trees.get(*index as usize))
            else {
                continue;
            };
            let weather = sky_over(source);
            let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
            let reach_m = rules.reach_m + rules.wind_reach_m_per_m_s * wind_m_s;
            let here = (source.point.latitude_deg, source.point.longitude_deg);
            let far_deg = (reach_m + 40.0) / super::EARTH_RADIUS_M;
            for (other_tile, held) in &tiles {
                let wide = held
                    .id
                    .bounds()
                    .expanded(far_deg / held.id.bounds().center().latitude_rad.cos().max(0.01));
                if !wide.contains(here.0.to_radians(), here.1.to_radians()) {
                    continue;
                }
                for (other_index, other) in held.trees.iter().enumerate() {
                    let other_index = other_index as u32;
                    if (other_tile, other_index) == (tile, *index) || other.is_gone() {
                        continue;
                    }
                    let (east, north) =
                        east_north_m(here, (other.point.latitude_deg, other.point.longitude_deg));
                    let apart = east.hypot(north);
                    // Fire passes from crown to crown.
                    let gap = (apart
                        - f64::from(source.crown_radius_m)
                        - f64::from(other.crown_radius_m))
                    .max(0.0);
                    if gap >= reach_m {
                        continue;
                    }
                    let condition = self
                        .damage
                        .book
                        .condition(*other_tile, Damage::tree_key(other_index));
                    if condition.burning || condition.is_destroyed() || condition.burnt >= 1.0 {
                        continue;
                    }
                    let downwind = if apart > 1e-6 && wind_m_s > 1e-6 {
                        (east * weather.wind_east_m_s + north * weather.wind_north_m_s)
                            / (apart * wind_m_s)
                    } else {
                        0.0
                    };
                    let chance = catch_chance(
                        gap,
                        downwind,
                        wind_m_s,
                        weather.humidity,
                        weather.rain_mm_h,
                        Material::Plant,
                        dt,
                        &rules,
                    );
                    if chance <= 0.0 {
                        continue;
                    }
                    let seed = self.config.weather_seed
                        ^ FIRE_SALT
                        ^ self.damage.fire_steps.wrapping_mul(0x9e37_79b9_7f4a_7c15)
                        ^ (u64::from(tile.x) << 40 ^ u64::from(tile.y) << 20 ^ u64::from(*index))
                            .wrapping_mul(0xbf58_476d_1ce4_e5b9)
                        ^ (u64::from(other_tile.x) << 40
                            ^ u64::from(other_tile.y) << 20
                            ^ u64::from(other_index))
                        .wrapping_mul(0x94d0_49bb_1331_11eb);
                    if SeededRng::new(seed).range(0.0, 1.0) < chance {
                        caught.push((*other_tile, other_index));
                    }
                }
            }
        }
        // The weather told is that over one of them.
        let first = burning.first().and_then(|(tile, index)| {
            let held = tiles.get(tile)?;
            held.trees.get(*index as usize)
        });
        let weather = first.map_or(self.weather, |tree| *sky_over(tree));
        drop(tiles);
        for (tile, index) in caught {
            let key = Damage::tree_key(index);
            let mut condition = self.damage.book.condition(tile, key);
            condition.burning = true;
            self.damage.book.set(tile, key, condition);
        }
        // A tree burnt to a black trunk is no longer something to run into.
        for key in burnt_down {
            self.damage
                .forget_trunk(key, context.ports.physics.as_mut());
        }

        // Anyone standing too near a fire is hurt by it.
        if rules.harm_per_second > 0.0 && !burning.is_empty() {
            let fires: Vec<(f64, f64)> = {
                let tiles: BTreeMap<TileId, &BuiltTile> = self
                    .ground
                    .built_tiles()
                    .map(|tile| (tile.id, tile))
                    .collect();
                burning
                    .iter()
                    .filter_map(|(tile, index)| {
                        let tree = tiles.get(tile)?.trees.get(*index as usize)?;
                        Some((tree.point.latitude_deg, tree.point.longitude_deg))
                    })
                    .collect()
            };
            for player in self.players.values_mut() {
                if player.driving.is_some() || player.riding.is_some() {
                    continue;
                }
                let here = (
                    player.place.latitude_rad.to_degrees(),
                    player.place.longitude_rad.to_degrees(),
                );
                let near = fires.iter().any(|fire| {
                    let (east, north) = east_north_m(here, *fire);
                    east.hypot(north) < rules.harm_within_m
                });
                if near {
                    player.character.health =
                        (player.character.health - rules.harm_per_second * dt).max(0.0);
                }
            }
        }

        let counts = self.fires();
        if counts != self.damage.fire_told {
            // Told when a fire starts, when the last one is out, and as
            // the number burning passes each power of two between.
            let (was, now) = (self.damage.fire_told.0, counts.0);
            let worth_telling =
                (was == 0) != (now == 0) || now.max(1).ilog2() != was.max(1).ilog2();
            self.damage.fire_told = counts;
            if worth_telling {
                let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
                let message = if now == 0 {
                    format!("fire: the fire is out; {} trees burnt down", counts.1)
                } else {
                    format!(
                        "fire: {now} trees are burning and {} have burnt down; wind {wind_m_s:.0} \
                         m/s, humidity {:.0}%, rain {:.1} mm/h",
                        counts.1,
                        weather.humidity * 100.0,
                        weather.rain_mm_h
                    )
                };
                context
                    .ports
                    .telemetry
                    .log(Severity::Info, "play", &message);
            }
        }
    }
}
