//! Standing single plants on the ground, the same on every machine.

use crate::{Community, Ground, PlantForm, PlantKind, community_at};
use ow_geo::TileId;
use ow_math::{SeededRng, lerp, smoothstep};

/// The level of the tiles wild plants are made for: about 130 m across at
/// latitude 34.
pub const CELL_LEVEL: u8 = 17;
/// How many plants could stand along a cell's side, for each layer: those
/// over the rest, those between, and what covers the ground.
const ROWS: [usize; 3] = [16, 42, 72];
/// How much broader a shrub is drawn far off for the share of places between it and the next
/// that carry others, which are left out there.
const FAR_BROADER: f64 = 1.4;
/// The steepest that a plant is laid along the ground, in metres up for each metre along.
const LIES_ON_MOST: f64 = 1.2;
/// How much broader than one plant a shrub of the brush is: there several grow into a clump.
const CLUMP_BROADER: f64 = 1.8;
/// The size of the slow variation over the land, in cells: about 100 m.
const VARIES_CELLS: f64 = 0.8;
/// How small a shrub stays where there is hardly any soil, as a share, and how much soil it
/// takes to grow as large as it gets, in metres.
const STUNTED: f64 = 0.5;
const ROOTS_M: f64 = 0.6;
/// Mixed into a cell's address to seed its plants.
const SALT: u64 = 0x0070_6c61_6e74_7321;

/// How much of a cell's growth is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Detail {
    /// Only what stands over the rest, plainly drawn, and grown broad to
    /// stand for the scrub around it.
    Far,
    /// That and what grows between, plainly drawn.
    Middle,
    /// Everything, with leaves, limbs and flowers.
    Near,
}

/// One plant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plant {
    /// The kind.
    pub kind: PlantKind,
    /// Where it stands, in radians north and east.
    pub latitude_rad: f64,
    /// Its longitude, in radians east.
    pub longitude_rad: f64,
    /// The height of the ground there above the ellipsoid, in metres.
    pub base_m: f64,
    /// How tall it is, in metres.
    pub height_m: f64,
    /// How far it spreads from its middle, in metres.
    pub radius_m: f64,
    /// How much the ground under it rises toward the east and toward the north, in metres for
    /// each metre: a shrub lies along a slope.
    pub rises: [f64; 2],
    /// Its own number, 0 to 1, for what differs between two of a kind.
    pub own: f64,
    /// Its number in its cell, the same at every detail and whatever else
    /// grows there.
    pub number: u32,
    /// Whether it has been brought down: a tree is then a stump, and
    /// anything else is gone.
    pub felled: bool,
}

/// The share of places in each layer that carry a plant, by community.
fn cover(community: Community) -> [f64; 3] {
    match community {
        Community::Dune => [0.0, 0.05, 0.05],
        Community::CoastalScrub => [0.4, 0.7, 0.3],
        Community::Chaparral => [0.62, 0.72, 0.12],
        Community::Grassland => [0.025, 0.06, 0.85],
        Community::Woodland => [0.5, 0.3, 0.3],
        Community::Creekside => [0.55, 0.45, 0.35],
    }
}

/// A slow, smooth variation over the land, 0 to 1, from numbers drawn at
/// the corners of a grid `cells` cells wide.
fn varies(latitude_rad: f64, longitude_rad: f64, cells: f64) -> f64 {
    let step = TileId::size_rad(CELL_LEVEL) * cells;
    let (x, y) = (longitude_rad / step, latitude_rad / step);
    let corner = |dx: f64, dy: f64| {
        SeededRng::new(SALT ^ 0xA5A5)
            .fork((x.floor() + dx) as i64 as u64)
            .fork((y.floor() + dy) as i64 as u64)
            .next_f64()
    };
    let (u, v) = (
        smoothstep(0.0, 1.0, x - x.floor()),
        smoothstep(0.0, 1.0, y - y.floor()),
    );
    lerp(
        lerp(corner(0.0, 0.0), corner(1.0, 0.0), u),
        lerp(corner(0.0, 1.0), corner(1.0, 1.0), u),
        v,
    )
}

/// The plants of a cell, a tile of [`CELL_LEVEL`], or of the part of one
/// that a smaller tile covers.
///
/// `ground` tells of the ground at a latitude and a longitude in radians,
/// or `None` where nothing may grow, such as a road; its height is above
/// the sea at `sea_m` metres over the ellipsoid. `density` multiplies how
/// many there are. A plant made at one detail stands in the same place at
/// every finer one.
pub fn plants_in(
    tile: TileId,
    detail: Detail,
    density: f64,
    sea_m: f64,
    ground: &dyn Fn(f64, f64) -> Option<Ground>,
) -> Vec<Plant> {
    let Some(cell) = tile.ancestor_at(CELL_LEVEL) else {
        return Vec::new();
    };
    let (bounds, part) = (cell.bounds(), tile.bounds());
    let seed = SeededRng::new(SALT)
        .fork(u64::from(cell.x))
        .fork(u64::from(cell.y));
    let layers = match detail {
        Detail::Far => 1,
        Detail::Middle => 2,
        Detail::Near => 3,
    };
    let mut plants = Vec::new();
    let mut numbered = 0;
    for (layer, rows) in ROWS.into_iter().enumerate().take(layers) {
        let layer_seed = seed.fork(layer as u64);
        let first = numbered;
        numbered += rows * rows;
        for place in 0..rows * rows {
            let mut rng = layer_seed.fork(place as u64);
            let chance = rng.next_f64();
            // Most places of thin growth end here, before the ground is
            // looked at.
            if chance >= density.max(0.0) {
                continue;
            }
            let along = |index: usize, jitter: f64| (index as f64 + jitter) / rows as f64;
            let longitude_rad =
                bounds.west_rad + bounds.width_rad() * along(place % rows, rng.range(0.05, 0.95));
            let latitude_rad =
                bounds.south_rad + bounds.height_rad() * along(place / rows, rng.range(0.05, 0.95));
            // Edges belong to the tile north and east of them, so that no
            // plant stands in two.
            let is_in = (part.south_rad..part.north_rad).contains(&latitude_rad)
                && (part.west_rad..part.east_rad).contains(&longitude_rad);
            if !is_in {
                continue;
            }
            let Some(ground) = ground(latitude_rad, longitude_rad) else {
                continue;
            };
            let slow = varies(latitude_rad, longitude_rad, VARIES_CELLS);
            let Some(community) = community_at(&ground, slow) else {
                continue;
            };
            // Growth is patchy at the size of a few plants, too.
            let patch = 0.6 + 0.8 * varies(latitude_rad, longitude_rad, VARIES_CELLS / 9.0);
            let share = cover(community).get(layer).copied().unwrap_or(0.0);
            if chance >= share * patch * density {
                continue;
            }
            let Some(kinds) = PlantKind::layers(community).get(layer).copied() else {
                continue;
            };
            let Some(kind) = pick(kinds, rng.next_f64()) else {
                continue;
            };
            let own = rng.next_f64();
            let (low, high) = kind.height_m();
            // Many small ones and a few big, and the smaller the steeper.
            let size = own * own * (3.0 - 2.0 * own);
            let mut height_m = lerp(low, high, size) * (1.0 - 0.3 * ground.slope_rad.sin());
            if kind.form() == PlantForm::Shrub {
                height_m *= lerp(STUNTED, 1.0, smoothstep(0.0, ROOTS_M, ground.soil_m));
            }
            let mut radius_m = height_m * kind.spread();
            if kind.form() == PlantForm::Shrub && community.is_brush() {
                radius_m *= CLUMP_BROADER;
            }
            if detail == Detail::Far && kind.form() == PlantForm::Shrub {
                let [_, between, _] = cover(community);
                radius_m *= 1.0 + FAR_BROADER * between;
            }
            let steep = ground.slope_rad.tan().min(LIES_ON_MOST);
            plants.push(Plant {
                kind,
                latitude_rad,
                longitude_rad,
                base_m: ground.height_m + sea_m,
                height_m,
                radius_m,
                // Up is the other way than down.
                rises: [-ground.east * steep, -ground.north * steep],
                own: rng.next_f64(),
                number: (first + place) as u32,
                felled: false,
            });
        }
    }
    plants
}

/// One of some kinds, by their weights.
fn pick(kinds: &[(PlantKind, f64)], chance: f64) -> Option<PlantKind> {
    let sum: f64 = kinds.iter().map(|(_, weight)| weight).sum();
    let mut left = chance * sum;
    for (kind, weight) in kinds {
        left -= weight;
        if left < 0.0 {
            return Some(*kind);
        }
    }
    kinds.last().map(|(kind, _)| *kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell() -> TileId {
        TileId::containing(
            CELL_LEVEL,
            34.06_f64.to_radians(),
            (-118.53_f64).to_radians(),
        )
    }

    fn slope(_: f64, _: f64) -> Option<Ground> {
        Some(Ground {
            height_m: 350.0,
            slope_rad: 0.4,
            north: 0.2,
            east: 0.0,
            hollow_m: 0.0,
            coast_m: 4_000.0,
            soil_m: Ground::DEEP_SOIL_M,
            is_clay: false,
        })
    }

    #[test]
    fn shrubs_stay_small_where_the_soil_is_thin() {
        let tall = |soil_m: f64| {
            let on = |latitude, longitude| {
                slope(latitude, longitude).map(|ground| Ground { soil_m, ..ground })
            };
            let plants = plants_in(cell(), Detail::Middle, 1.0, 0.0, &on);
            let shrubs = plants
                .iter()
                .filter(|it| it.kind.form() == PlantForm::Shrub);
            let (sum, count) = shrubs.fold((0.0, 0.0), |(sum, count), it| {
                (sum + it.height_m, count + 1.0)
            });
            sum / count
        };
        assert!(tall(0.15) < 0.75 * tall(3.0));
        assert!((tall(0.7) - tall(3.0)).abs() < 1e-9);
    }

    #[test]
    fn plants_stand_in_their_cell_the_same_every_time() {
        let plants = plants_in(cell(), Detail::Near, 1.0, 0.0, &slope);
        assert_eq!(plants, plants_in(cell(), Detail::Near, 1.0, 0.0, &slope));
        assert!(
            plants.len() > 500 && plants.len() < 4_000,
            "{}",
            plants.len()
        );
        for plant in &plants {
            assert!(
                cell()
                    .bounds()
                    .contains(plant.latitude_rad, plant.longitude_rad)
            );
            assert_eq!(plant.base_m, 350.0);
        }
    }

    #[test]
    fn nothing_moves_when_more_is_drawn() {
        let far = plants_in(cell(), Detail::Far, 1.0, 0.0, &slope);
        let near = plants_in(cell(), Detail::Near, 1.0, 0.0, &slope);
        assert!(far.len() * 5 < near.len());
        for (far, near) in far.iter().zip(&near) {
            assert_eq!(
                (far.kind, far.latitude_rad, far.height_m),
                (near.kind, near.latitude_rad, near.height_m)
            );
        }
    }

    #[test]
    fn the_quarters_of_a_cell_hold_its_plants_between_them() {
        let whole = plants_in(cell(), Detail::Near, 1.0, 0.0, &slope);
        let quarters: usize = cell()
            .children()
            .unwrap()
            .iter()
            .map(|quarter| plants_in(*quarter, Detail::Near, 1.0, 0.0, &slope).len())
            .sum();
        assert_eq!(quarters, whole.len());
        assert!(plants_in(cell().parent().unwrap(), Detail::Near, 1.0, 0.0, &slope).is_empty());
    }

    #[test]
    fn density_thins_growth_and_barred_ground_stays_bare() {
        let count = |density| plants_in(cell(), Detail::Middle, density, 0.0, &slope).len() as f64;
        assert!((count(0.5) / count(1.0) - 0.5).abs() < 0.1);
        assert_eq!(count(0.0), 0.0);
        let middle = cell().bounds().center().longitude_rad;
        let half = plants_in(cell(), Detail::Middle, 1.0, 0.0, &|latitude, longitude| {
            slope(latitude, longitude).filter(|_| longitude > middle)
        });
        assert!(!half.is_empty() && half.iter().all(|plant| plant.longitude_rad > middle));
    }

    #[test]
    fn neighbouring_cells_differ_and_the_land_varies_smoothly() {
        let next = TileId::new(CELL_LEVEL, cell().x + 1, cell().y).unwrap();
        let heights = |cell| -> Vec<f64> {
            plants_in(cell, Detail::Far, 1.0, 0.0, &slope)
                .iter()
                .map(|plant| plant.height_m)
                .collect()
        };
        assert_ne!(heights(cell()), heights(next));
        let step = TileId::size_rad(CELL_LEVEL) / 200.0;
        let mut last = varies(0.59, -2.06, VARIES_CELLS);
        for i in 1..1_000 {
            let now = varies(0.59, -2.06 + step * f64::from(i), VARIES_CELLS);
            assert!((now - last).abs() < 0.03 && (0.0..=1.0).contains(&now));
            last = now;
        }
    }
}
