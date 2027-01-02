//! Reading the land for wild plants.
//!
//! The client that draws plants and the server that makes trunks solid read
//! the same tiles through the same [`LandSurvey`], so both have the same
//! tree in the same place without a word between them.

use ow_built::{Building, GeoPoint, Grove, PavedArea, Road};
use ow_ecology::{CELL_LEVEL, Detail, Ground, Plant, plants_in};
use ow_geo::{GeoRect, Geodetic, LocalFrame, TileId};
use ow_math::polygon::holds_point;
use ow_math::{DVec3, lerp, shorter_2d};
use ow_terrain::{Below, Formations, Lie, TerrainTile};
use std::collections::BTreeMap;

/// The level of the sea's surface, in metres above the ellipsoid.
const SEA_LEVEL_M: f64 = 0.0;
/// The spacing of the heights read, in metres, and how far past the cell
/// they reach, in steps.
const STEP_M: f64 = 6.0;
const MARGIN_STEPS: usize = 8;
/// How many steps to each side the ground is compared with to tell a hollow
/// from a ridge: about 48 m.
const HOLLOW_STEPS: usize = MARGIN_STEPS;
/// How far away the sea is looked for, in metres, and in how many
/// directions.
const SEA_LOOKS_M: [f64; 9] = [
    40.0, 90.0, 160.0, 260.0, 420.0, 700.0, 1_200.0, 2_000.0, 3_000.0,
];
const SEA_DIRECTIONS: u32 = 12;
/// What is given for the distance of a sea that was not found, in metres.
const NO_SEA_M: f64 = 1.0e6;
/// Ground this far below the sea's surface is the sea, in metres.
const SEA_BELOW_M: f64 = 0.3;
/// How far from a building wild growth is cleared, as the fire code of the
/// hills asks, in metres.
const CLEARED_M: f64 = 30.0;
/// How far from a runway or a taxiway the ground is mown, in metres.
const MOWN_M: f64 = 60.0;
/// How far from the edge of a road plants keep, in metres.
const VERGE_M: f64 = 1.5;
/// How far from the bed of a creek and from the edge of a pool or a pond, in metres.
const BANK_M: f64 = 0.5;
const RIM_M: f64 = 1.5;
/// How far before and beside the rock of a cave or a crag nothing grows, in metres.
const BEFORE_ROCK_M: f64 = 2.5;
/// With this many buildings in or beside a cell its gentle ground is lawns,
/// yards and parks, on which nothing wild is left to grow.
const TOWN_BUILDINGS: usize = 3;
/// How steep ground in town must be to be left wild, in radians.
const TENDED_BELOW_RAD: f64 = 0.14;
/// Beaches are not lawns, whatever stands behind them: ground this near the
/// sea and this low, in metres.
const BEACH_WITHIN_M: f64 = 260.0;
const BEACH_BELOW_M: f64 = 7.0;
/// The side of the squares barred ground is noted in, in metres.
const BAR_M: f64 = 2.5;
/// How much of its full size the least of the young wild trees has.
const LEAST_SHARE: f64 = 0.06;
/// The metres in a radian of latitude, near enough to lay a grid by.
const METRES_PER_RAD: f64 = 6_371_009.0;

/// Ground kept clear: all that is within so many metres of a line between
/// two places.
type Bar = (GeoPoint, GeoPoint, f64);

/// What people have built near a cell, as far as it bars plants.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Bars {
    kept_clear: Vec<Bar>,
    /// The outlines of pools and ponds, and of car parks.
    covered: Vec<Vec<GeoPoint>>,
    buildings: usize,
    /// What a geologic map has under the cell, the finest last.
    formations: Vec<Formations>,
}

/// A cell's bounds with room around for what reaches in from outside.
pub(crate) fn around(cell: TileId) -> GeoRect {
    cell.bounds().expanded(2.0 * CLEARED_M / METRES_PER_RAD)
}

/// The trees of a cell that are still growing, by their numbers, each with how much of its full
/// size it has.
pub(crate) fn young_in(grove: &Grove, cell: TileId) -> BTreeMap<u32, f64> {
    let of = grove.of(cell).iter();
    of.filter_map(|young| {
        let share = young.share(grove.day, grove.pace);
        Some((young.in_place_of?, share.max(LEAST_SHARE)))
    })
    .filter(|(_, share)| *share < 1.0)
    .collect()
}

fn touches(area: &GeoRect, a: GeoPoint, b: GeoPoint) -> bool {
    let (west, east) = (
        a.longitude_deg.min(b.longitude_deg).to_radians(),
        a.longitude_deg.max(b.longitude_deg).to_radians(),
    );
    let (south, north) = (
        a.latitude_deg.min(b.latitude_deg).to_radians(),
        a.latitude_deg.max(b.latitude_deg).to_radians(),
    );
    west <= area.east_rad
        && east >= area.west_rad
        && south <= area.north_rad
        && north >= area.south_rad
}

impl Bars {
    /// Takes in the car parks and aprons of a tile that reach near `cell`.
    pub(crate) fn add_paved(&mut self, cell: TileId, areas: &[PavedArea]) {
        let near = around(cell);
        for paved in areas {
            let outline: Vec<GeoPoint> = paved.outline.iter().map(|at| at.point).collect();
            let Some(first) = outline.first() else {
                continue;
            };
            let bounds = outline.iter().fold((*first, *first), |(low, high), at| {
                (
                    GeoPoint::new(
                        low.longitude_deg.min(at.longitude_deg),
                        low.latitude_deg.min(at.latitude_deg),
                    ),
                    GeoPoint::new(
                        high.longitude_deg.max(at.longitude_deg),
                        high.latitude_deg.max(at.latitude_deg),
                    ),
                )
            });
            if paved.kind.is_of_an_airfield() {
                for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                    if touches(&near, *a, *b) {
                        self.kept_clear.push((*a, *b, MOWN_M));
                    }
                }
            }
            if touches(&near, bounds.0, bounds.1) {
                self.covered.push(outline);
            }
        }
    }

    /// Takes in places that people rake, such as a volleyball court on the sand, each with how
    /// far round it in metres.
    pub(crate) fn add_places(&mut self, cell: TileId, places: &[(Geodetic, f64)]) {
        let area = around(cell);
        for (place, within_m) in places {
            let at = GeoPoint::new(place.longitude_deg(), place.latitude_deg());
            if touches(&area, at, at) {
                self.kept_clear.push((at, at, *within_m));
            }
        }
    }

    /// Takes in the buildings and roads of a tile that reach near `cell`.
    pub(crate) fn add(&mut self, cell: TileId, buildings: &[Building], roads: &[Road]) {
        let area = around(cell);
        for building in buildings {
            let corners = &building.footprint;
            let before = self.kept_clear.len();
            for (index, a) in corners.iter().enumerate() {
                let Some(b) = corners.get((index + 1) % corners.len()) else {
                    continue;
                };
                if touches(&area, *a, *b) {
                    self.kept_clear.push((*a, *b, CLEARED_M));
                }
            }
            self.buildings += usize::from(self.kept_clear.len() > before);
        }
        for road in roads {
            for pair in road.points.windows(2) {
                let [a, b] = pair else { continue };
                let (a, b) = (a.point, b.point);
                if touches(&area, a, b) {
                    let half_m = f64::from(road.width_m) / 2.0;
                    self.kept_clear.push((a, b, half_m + VERGE_M));
                }
            }
        }
    }

    /// Takes in the creeks, pools, ponds, cuttings and rocks of a tile of ground that reach near `cell`.
    pub(crate) fn add_waters(&mut self, cell: TileId, tile: &TerrainTile) {
        let area = around(cell);
        let bounds = tile.id().bounds();
        if !tile.formations().is_empty() && bounds.intersects(&cell.bounds()) {
            let finer = |held: &Formations| held.bounds().height_rad() > bounds.height_rad();
            let index = self.formations.partition_point(finer);
            let formations = Formations::new(bounds, tile.formations().to_vec());
            self.formations.insert(index, formations);
        }
        let place = |u: f64, v: f64| {
            GeoPoint::new(
                (bounds.west_rad + bounds.width_rad() * u).to_degrees(),
                (bounds.south_rad + bounds.height_rad() * v).to_degrees(),
            )
        };
        for stream in tile.streams() {
            let line: Vec<GeoPoint> = stream.points.iter().map(|[u, v]| place(*u, *v)).collect();
            for pair in line.windows(2) {
                if let [a, b] = pair
                    && touches(&area, *a, *b)
                {
                    let half_m = stream.wide_m / 2.0;
                    self.kept_clear.push((*a, *b, half_m + BANK_M));
                }
            }
        }
        for basin in tile.basins() {
            let outline: Vec<GeoPoint> = basin
                .corners
                .iter()
                .map(|corner| place(corner.u, corner.v))
                .collect();
            for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                if touches(&area, *a, *b) {
                    self.kept_clear.push((*a, *b, RIM_M));
                }
            }
            self.covered.push(outline);
        }
        // Nothing grows where the rock of a cave or a crag stands, nor in the way of its mouth.
        for (from, to, reach_m) in tile.rock_reaches() {
            let (from, to) = (place(from[0], from[1]), place(to[0], to[1]));
            if touches(&area, from, to) {
                self.kept_clear.push((from, to, reach_m + BEFORE_ROCK_M));
            }
        }
        // Where the end of a tunnel is open above there is no ground.
        for pair in tile
            .bores()
            .iter()
            .flat_map(|bore| bore.sections.windows(2))
        {
            let [near, far] = pair else { continue };
            let ends = [near, far].map(|section| {
                let middle = |axis: usize| (section.left[axis] + section.right[axis]) / 2.0;
                place(middle(0), middle(1))
            });
            if near.is_open && touches(&area, ends[0], ends[1]) {
                let half_m = near.wide_m(tile) / 2.0;
                self.kept_clear.push((ends[0], ends[1], half_m + RIM_M));
            }
        }
    }
}

/// The lie of the land over one cell of plants.
pub(crate) struct LandSurvey {
    cell: TileId,
    frame: LocalFrame,
    /// The cell's half sizes east and north, in metres.
    half_m: (f64, f64),
    columns: usize,
    rows: usize,
    /// Heights above the sea, row by row from the south-west.
    heights_m: Vec<f64>,
    /// How far the sea is from the cell's corners: south-west, south-east,
    /// north-west, north-east.
    coast_m: [f64; 4],
    /// The squares nothing grows in.
    barred: Vec<bool>,
    barred_columns: usize,
    /// True where people live, and mow what is level.
    in_town: bool,
    /// What a geologic map has under it, the finest last.
    formations: Vec<Formations>,
}

impl LandSurvey {
    /// Surveys a cell, a tile of [`CELL_LEVEL`], from the heights
    /// `height_m` gives at a latitude and longitude in radians. `None`
    /// where some of them are not there yet.
    pub(crate) fn of(
        cell: TileId,
        bars: &Bars,
        height_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Option<Self> {
        debug_assert_eq!(cell.level, CELL_LEVEL);
        let bounds = cell.bounds();
        let center = bounds.center();
        let frame = LocalFrame::at(center);
        let half_m = (
            bounds.width_rad() * METRES_PER_RAD * center.latitude_rad.cos() / 2.0,
            bounds.height_rad() * METRES_PER_RAD / 2.0,
        );
        let columns = (2.0 * half_m.0 / STEP_M).ceil() as usize + 2 * MARGIN_STEPS + 1;
        let rows = (2.0 * half_m.1 / STEP_M).ceil() as usize + 2 * MARGIN_STEPS + 1;
        let mut survey = Self {
            cell,
            frame,
            half_m,
            columns,
            rows,
            heights_m: Vec::with_capacity(columns * rows),
            coast_m: [0.0; 4],
            barred: Vec::new(),
            barred_columns: (2.0 * half_m.0 / BAR_M).ceil() as usize + 1,
            in_town: bars.buildings >= TOWN_BUILDINGS,
            formations: bars.formations.clone(),
        };
        let east_m_per_rad = METRES_PER_RAD * center.latitude_rad.cos().max(0.01);
        let at = |east_m: f64, north_m: f64| {
            height_m(
                center.latitude_rad + north_m / METRES_PER_RAD,
                center.longitude_rad + east_m / east_m_per_rad,
            )
        };
        let edge = MARGIN_STEPS as f64 * STEP_M;
        for row in 0..rows {
            for column in 0..columns {
                let height = at(
                    column as f64 * STEP_M - edge - half_m.0,
                    row as f64 * STEP_M - edge - half_m.1,
                )?;
                survey.heights_m.push(height - SEA_LEVEL_M);
            }
        }
        for (corner, coast_m) in survey.coast_m.iter_mut().enumerate() {
            let from = (
                if corner % 2 == 0 { -half_m.0 } else { half_m.0 },
                if corner < 2 { -half_m.1 } else { half_m.1 },
            );
            *coast_m = SEA_LOOKS_M
                .into_iter()
                .find(|away_m| {
                    (0..SEA_DIRECTIONS).any(|direction| {
                        let around = std::f64::consts::TAU * f64::from(direction)
                            / f64::from(SEA_DIRECTIONS);
                        at(
                            from.0 + around.sin() * away_m,
                            from.1 + around.cos() * away_m,
                        )
                        .is_some_and(|height| height < SEA_LEVEL_M - SEA_BELOW_M)
                    })
                })
                .unwrap_or(NO_SEA_M);
        }
        survey.note(bars);
        Some(survey)
    }

    /// Where a point is, in metres east and north of the cell's south-west corner.
    fn local(&self, point: GeoPoint) -> (f64, f64) {
        let at = self.frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x + self.half_m.0, -at.z + self.half_m.1)
    }

    /// Whether a line between two points, which bars so many metres around it, is plainly too
    /// far off to bar any of the cell. Most are, and to place them to the centimetre takes a
    /// while.
    fn far_off(&self) -> impl Fn(&GeoPoint, &GeoPoint, f64) -> bool + use<> {
        let center = self.cell.bounds().center();
        let half_m = self.half_m;
        let north_m = METRES_PER_RAD.to_radians();
        let east_m = north_m * center.latitude_rad.cos();
        let longitude_deg = center.longitude_rad.to_degrees();
        let latitude_deg = center.latitude_rad.to_degrees();
        let beside = |a_m: f64, b_m: f64, within_m: f64| {
            // Places found so are out by a few metres in a kilometre.
            let near_m = a_m.abs().min(b_m.abs());
            (a_m > 0.0) == (b_m > 0.0) && near_m * 0.98 - 1.0 > within_m
        };
        move |a, b, reach_m| {
            let east = |at: &GeoPoint| (at.longitude_deg - longitude_deg) * east_m;
            let north = |at: &GeoPoint| (at.latitude_deg - latitude_deg) * north_m;
            beside(east(a), east(b), half_m.0 + reach_m)
                || beside(north(a), north(b), half_m.1 + reach_m)
        }
    }

    /// Notes the squares of the cell that are barred.
    fn note(&mut self, bars: &Bars) {
        let rows = (2.0 * self.half_m.1 / BAR_M).ceil() as usize + 1;
        self.barred = vec![false; self.barred_columns * rows];
        let is_far = self.far_off();
        for (a, b, reach_m) in &bars.kept_clear {
            if is_far(a, b, *reach_m) {
                continue;
            }
            let (a, b) = (self.local(*a), self.local(*b));
            let square = |value: f64, count: usize| {
                ((value / BAR_M).floor().max(0.0) as usize).min(count.saturating_sub(1))
            };
            if a.0.max(b.0) + reach_m < 0.0
                || a.1.max(b.1) + reach_m < 0.0
                || a.0.min(b.0) - reach_m > 2.0 * self.half_m.0
                || a.1.min(b.1) - reach_m > 2.0 * self.half_m.1
            {
                continue;
            }
            let (x0, x1) = (
                square(a.0.min(b.0) - reach_m, self.barred_columns),
                square(a.0.max(b.0) + reach_m, self.barred_columns),
            );
            let (y0, y1) = (
                square(a.1.min(b.1) - reach_m, rows),
                square(a.1.max(b.1) + reach_m, rows),
            );
            let way = (b.0 - a.0, b.1 - a.1);
            let length2 = (way.0 * way.0 + way.1 * way.1).max(1e-9);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let middle = ((x as f64 + 0.5) * BAR_M, (y as f64 + 0.5) * BAR_M);
                    let from = (middle.0 - a.0, middle.1 - a.1);
                    let t = ((from.0 * way.0 + from.1 * way.1) / length2).clamp(0.0, 1.0);
                    if shorter_2d(from.0 - way.0 * t, from.1 - way.1 * t, *reach_m)
                        && let Some(square) = self.barred.get_mut(y * self.barred_columns + x)
                    {
                        *square = true;
                    }
                }
            }
        }
        for outline in &bars.covered {
            let corners: Vec<(f64, f64)> =
                outline.iter().map(|corner| self.local(*corner)).collect();
            let reach = |of: &dyn Fn(&(f64, f64)) -> f64, count: usize| {
                let (least, most) = corners.iter().map(of).fold(
                    (f64::INFINITY, f64::NEG_INFINITY),
                    |(least, most), value| (least.min(value), most.max(value)),
                );
                let square = |value: f64| ((value / BAR_M).max(0.0) as usize).min(count);
                square(least)..square(most + BAR_M)
            };
            for y in reach(&|at| at.1, rows) {
                for x in reach(&|at| at.0, self.barred_columns) {
                    let middle = ((x as f64 + 0.5) * BAR_M, (y as f64 + 0.5) * BAR_M);
                    if holds_point(&corners, middle)
                        && let Some(square) = self.barred.get_mut(y * self.barred_columns + x)
                    {
                        *square = true;
                    }
                }
            }
        }
    }

    /// The frame the cell's plants are drawn in.
    pub(crate) fn frame(&self) -> &LocalFrame {
        &self.frame
    }

    /// The height at a place in steps from the grid's south-west corner.
    fn height(&self, column: f64, row: f64) -> f64 {
        let column = column.clamp(0.0, (self.columns - 1) as f64);
        let row = row.clamp(0.0, (self.rows - 1) as f64);
        let (c, r) = (
            (column as usize).min(self.columns.saturating_sub(2)),
            (row as usize).min(self.rows.saturating_sub(2)),
        );
        let at = |c: usize, r: usize| {
            self.heights_m
                .get(r * self.columns + c)
                .copied()
                .unwrap_or(0.0)
        };
        let (u, v) = (column - c as f64, row - r as f64);
        lerp(
            lerp(at(c, r), at(c + 1, r), u),
            lerp(at(c, r + 1), at(c + 1, r + 1), u),
            v,
        )
    }

    /// The ground at a latitude and longitude in the cell, in radians, or
    /// `None` where people keep it clear.
    fn ground(&self, latitude_rad: f64, longitude_rad: f64) -> Option<Ground> {
        let bounds = self.cell.bounds();
        let u = (longitude_rad - bounds.west_rad) / bounds.width_rad();
        let v = (latitude_rad - bounds.south_rad) / bounds.height_rad();
        let (east_m, north_m) = (u * 2.0 * self.half_m.0, v * 2.0 * self.half_m.1);
        let square = (north_m / BAR_M) as usize * self.barred_columns + (east_m / BAR_M) as usize;
        if self.barred.get(square).copied().unwrap_or(false) {
            return None;
        }
        let edge = MARGIN_STEPS as f64;
        let (column, row) = (east_m / STEP_M + edge, north_m / STEP_M + edge);
        let height_m = self.height(column, row);
        let slope = DVec3::new(
            self.height(column + 1.0, row) - self.height(column - 1.0, row),
            0.0,
            self.height(column, row + 1.0) - self.height(column, row - 1.0),
        ) / (2.0 * STEP_M);
        let steep = slope.length();
        let far = HOLLOW_STEPS as f64;
        let beside = [(far, 0.0), (-far, 0.0), (0.0, far), (0.0, -far)]
            .into_iter()
            .map(|(east, north)| self.height(column + east, row + north))
            .sum::<f64>()
            / 4.0;
        let [sw, se, nw, ne] = self.coast_m;
        let coast_m = lerp(lerp(sw, se, u), lerp(nw, ne, u), v);
        let slope_rad = steep.atan();
        let is_beach = coast_m < BEACH_WITHIN_M && height_m < BEACH_BELOW_M;
        if self.in_town && slope_rad < TENDED_BELOW_RAD && !is_beach {
            return None;
        }
        let hollow_m = beside - height_m;
        let (soil_m, is_clay) = self.soil((latitude_rad, longitude_rad), steep, hollow_m);
        Some(Ground {
            height_m,
            slope_rad,
            // Downhill is against the slope.
            north: if steep > 1e-6 { -slope.z / steep } else { 0.0 },
            east: if steep > 1e-6 { -slope.x / steep } else { 0.0 },
            hollow_m,
            coast_m,
            soil_m,
            is_clay,
        })
    }

    /// How deep the soil is over the rock at a place in radians that rises by so much for each
    /// metre and lies so far below what is round it, in metres, and whether it is clay.
    fn soil(
        &self,
        (latitude_rad, longitude_rad): (f64, f64),
        rises: f64,
        hollow_m: f64,
    ) -> (f64, bool) {
        let mut finest_first = self.formations.iter().rev();
        let holds = |held: &&Formations| held.bounds().contains(latitude_rad, longitude_rad);
        let mapped = finest_first
            .find(holds)
            .and_then(|held| held.at(latitude_rad, longitude_rad));
        let Some((formation, varies)) = mapped else {
            return (Ground::DEEP_SOIL_M, false);
        };
        let below = Below::new(formation, Lie { rises, hollow_m }, varies);
        (below.soil_m(), below.is_clay())
    }

    /// The plants of `tile`, the cell surveyed or a part of it.
    pub(crate) fn plants(&self, tile: TileId, detail: Detail, density: f64) -> Vec<Plant> {
        plants_in(
            tile,
            detail,
            density,
            SEA_LEVEL_M,
            &|latitude, longitude| self.ground(latitude, longitude),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::Roof;
    use ow_ecology::PlantKind;

    fn cell() -> TileId {
        TileId::containing(
            CELL_LEVEL,
            34.06_f64.to_radians(),
            (-118.53_f64).to_radians(),
        )
    }

    /// Land that rises to the north and falls away to a canyon in the
    /// middle of the cell.
    fn canyon(latitude: f64, longitude: f64) -> Option<f64> {
        let center = cell().bounds().center();
        let east_m = (longitude - center.longitude_rad) * METRES_PER_RAD * 0.83;
        let north_m = (latitude - center.latitude_rad) * METRES_PER_RAD;
        Some(200.0 + 0.1 * north_m + 0.5 * east_m.abs())
    }

    #[test]
    fn only_what_bars_nothing_is_too_far_off_to_be_placed() {
        let survey = LandSurvey::of(cell(), &Bars::default(), &canyon).unwrap();
        let is_far = survey.far_off();
        let center = cell().bounds().center();
        let mut rng = ow_math::SeededRng::new(5);
        let mut far = 0;
        for _ in 0..20_000 {
            let mut near = |by_deg: f64| {
                GeoPoint::new(
                    center.longitude_rad.to_degrees() + rng.range(-by_deg, by_deg),
                    center.latitude_rad.to_degrees() + rng.range(-by_deg, by_deg),
                )
            };
            let (a, b) = (near(0.003), near(0.02));
            let reach_m = 6.0;
            if is_far(&a, &b, reach_m) {
                far += 1;
                let (a, b) = (survey.local(a), survey.local(b));
                assert!(
                    a.0.max(b.0) + reach_m < 0.0
                        || a.1.max(b.1) + reach_m < 0.0
                        || a.0.min(b.0) - reach_m > 2.0 * survey.half_m.0
                        || a.1.min(b.1) - reach_m > 2.0 * survey.half_m.1
                );
            }
        }
        assert!(far > 1_000, "{far}");
    }

    #[test]
    fn trees_stand_in_the_canyon_and_scrub_on_its_sides() {
        let survey = LandSurvey::of(cell(), &Bars::default(), &canyon).unwrap();
        let center = cell().bounds().center().longitude_rad;
        let plants = survey.plants(cell(), Detail::Far, 1.0);
        let away_m = |plant: &Plant| (plant.longitude_rad - center).abs() * METRES_PER_RAD * 0.83;
        let trees: Vec<&Plant> = plants
            .iter()
            .filter(|plant| matches!(plant.kind, PlantKind::LiveOak | PlantKind::Sycamore))
            .collect();
        assert!(trees.len() > 10, "{}", trees.len());
        assert!(trees.iter().all(|tree| away_m(tree) < 45.0));
        assert!(plants.iter().any(|plant| away_m(plant) > 50.0));
        for plant in &plants {
            let height = canyon(plant.latitude_rad, plant.longitude_rad).unwrap();
            assert!((plant.base_m - height).abs() < 1.6);
        }
    }

    #[test]
    fn nothing_wild_grows_through_an_apron() {
        let bounds = cell().bounds();
        let (west, east) = (bounds.west_rad.to_degrees(), bounds.east_rad.to_degrees());
        let (south, north) = (bounds.south_rad.to_degrees(), bounds.north_rad.to_degrees());
        let corners = [(west, south), (east, south), (east, north), (west, north)];
        let outline = corners.map(|(longitude, latitude)| ow_built::RoadPoint {
            point: GeoPoint::new(longitude, latitude),
            height_m: 200.0,
        });
        let apron = PavedArea {
            kind: ow_built::PavedKind::Apron,
            outline: outline.to_vec(),
        };
        let mut bars = Bars::default();
        bars.add_paved(cell(), &[apron]);
        let grown = |bars: &Bars| {
            LandSurvey::of(cell(), bars, &canyon)
                .unwrap()
                .plants(cell(), Detail::Near, 1.0)
        };
        assert!(!grown(&Bars::default()).is_empty());
        assert!(grown(&bars).is_empty());
    }

    #[test]
    fn nothing_wild_grows_on_a_court_on_the_sand() {
        let middle = cell().bounds().center();
        let within_m = 14.0;
        let mut bars = Bars::default();
        bars.add_places(cell(), &[(middle, within_m)]);
        let far_m = |plant: &Plant| {
            let north = (plant.latitude_rad - middle.latitude_rad) * METRES_PER_RAD;
            let east = (plant.longitude_rad - middle.longitude_rad) * METRES_PER_RAD * 0.83;
            north.hypot(east)
        };
        let nearest_m = |bars: &Bars| {
            LandSurvey::of(cell(), bars, &canyon)
                .unwrap()
                .plants(cell(), Detail::Near, 1.0)
                .iter()
                .map(far_m)
                .fold(f64::INFINITY, f64::min)
        };
        assert!(nearest_m(&Bars::default()) < within_m / 2.0);
        assert!(nearest_m(&bars) > within_m - BAR_M);
    }

    #[test]
    fn houses_and_roads_are_kept_clear() {
        let center = cell().bounds().center();
        let (latitude, longitude) = (center.latitude_deg(), center.longitude_deg());
        let point = |east: f64, north: f64| {
            GeoPoint::new(longitude + east / 92_200.0, latitude + north / 111_200.0)
        };
        let block = |footprint: Vec<GeoPoint>| Building {
            footprint,
            base_m: 200.0,
            height_m: 5.0,
            roof: Roof::Flat,
            roof_height_m: 0.0,
            wall_color: [200; 3],
            roof_color: [120; 3],
            purpose: ow_built::Purpose::Other,
            style: ow_built::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        };
        let house = block(vec![
            point(0.0, 0.0),
            point(12.0, 0.0),
            point(12.0, 9.0),
            point(0.0, 9.0),
        ]);
        let mut bars = Bars::default();
        bars.add(cell(), &[house], &[]);
        assert!(!bars.kept_clear.is_empty());
        let open = LandSurvey::of(cell(), &Bars::default(), &canyon).unwrap();
        let kept = LandSurvey::of(cell(), &bars, &canyon).unwrap();
        let near = |survey: &LandSurvey| {
            survey
                .plants(cell(), Detail::Near, 1.0)
                .iter()
                .filter(|plant| {
                    let east = (plant.longitude_rad.to_degrees() - longitude) * 92_200.0 - 6.0;
                    let north = (plant.latitude_rad.to_degrees() - latitude) * 111_200.0 - 4.5;
                    east.hypot(north) < CLEARED_M - 2.0
                })
                .count()
        };
        assert!(near(&open) > 50);
        assert_eq!(near(&kept), 0);
        // A house in another part of town bars nothing.
        let mut far = Bars::default();
        let next = TileId::new(CELL_LEVEL, cell().x + 4, cell().y).unwrap();
        far.add(
            next,
            &[block(vec![
                point(0.0, 0.0),
                point(9.0, 0.0),
                point(0.0, 9.0),
            ])],
            &[],
        );
        assert_eq!(far, Bars::default());
    }

    #[test]
    fn nothing_wild_grows_in_a_creek_or_a_pond() {
        use ow_terrain::{Basin, BasinCorner, BasinKind, Stream, StreamRuns};
        let corner = |u: f64, v: f64| BasinCorner {
            u,
            v,
            ground_m: 200.0,
        };
        let tile = TerrainTile::flat(cell(), 5, 200.0)
            .unwrap()
            .with_streams(vec![Stream {
                runs: StreamRuns::AllYear,
                wide_m: 6.0,
                from_m: 0.0,
                points: vec![[0.5, -0.1], [0.5, 1.1]],
            }])
            .with_basins(vec![Basin {
                kind: BasinKind::Pond,
                corners: vec![
                    corner(0.1, 0.1),
                    corner(0.4, 0.1),
                    corner(0.4, 0.4),
                    corner(0.1, 0.4),
                ],
                level_m: 199.0,
                depth_m: 1.0,
            }]);
        let mut bars = Bars::default();
        bars.add_waters(cell(), &tile);
        let bounds = cell().bounds();
        let count = |bars: &Bars| {
            let survey = LandSurvey::of(cell(), bars, &canyon).unwrap();
            let plants = survey.plants(cell(), Detail::Near, 1.0);
            let at = |plant: &Plant| {
                (
                    (plant.longitude_rad - bounds.west_rad) / bounds.width_rad(),
                    (plant.latitude_rad - bounds.south_rad) / bounds.height_rad(),
                )
            };
            let across_m = bounds.width_rad() * METRES_PER_RAD * 0.83;
            let of = |is_there: &dyn Fn((f64, f64)) -> bool| {
                plants.iter().filter(|plant| is_there(at(plant))).count()
            };
            let pond = 0.1..0.4;
            [
                of(&|(u, _)| (u - 0.5).abs() * across_m < 2.5),
                of(&|(u, v)| pond.contains(&u) && pond.contains(&v)),
                plants.len(),
            ]
        };
        let (open, kept) = (count(&Bars::default()), count(&bars));
        assert!(open[0] > 5 && open[1] > 20, "{open:?}");
        assert_eq!(kept[..2], [0, 0]);
        assert!(kept[2] * 2 > open[2]);
    }

    #[test]
    fn level_ground_in_town_is_mown_and_its_steep_banks_are_wild() {
        let mut bars = Bars {
            buildings: TOWN_BUILDINGS,
            ..Bars::default()
        };
        // Level to the west, a bank to the east.
        let center = cell().bounds().center().longitude_rad;
        let ground = |_: f64, longitude: f64| {
            let east_m = (longitude - center) * METRES_PER_RAD * 0.83;
            Some(60.0 + 0.4 * east_m.max(0.0))
        };
        let count = |bars: &Bars| {
            let survey = LandSurvey::of(cell(), bars, &ground).unwrap();
            let plants = survey.plants(cell(), Detail::Middle, 1.0);
            let level = plants
                .iter()
                .filter(|plant| (plant.longitude_rad - center) * METRES_PER_RAD < -10.0)
                .count();
            (level, plants.len() - level)
        };
        let (level, bank) = count(&bars);
        assert_eq!(level, 0);
        assert!(bank > 50, "{bank}");
        bars.buildings = 0;
        assert!(count(&bars).0 > 20);
    }

    #[test]
    fn a_survey_waits_for_the_ground() {
        let edge = cell().bounds().center().longitude_rad;
        let half = |latitude: f64, longitude: f64| {
            canyon(latitude, longitude).filter(|_| longitude < edge)
        };
        assert!(LandSurvey::of(cell(), &Bars::default(), &half).is_none());
    }

    #[test]
    fn beaches_carry_dune_plants() {
        let center = cell().bounds().center();
        // The sea to the west, and sand rising slowly from it.
        let beach = |_: f64, longitude: f64| {
            let east_m = (longitude - center.longitude_rad) * METRES_PER_RAD * 0.83;
            Some((east_m + 30.0) * 0.04)
        };
        let survey = LandSurvey::of(cell(), &Bars::default(), &beach).unwrap();
        let plants = survey.plants(cell(), Detail::Near, 1.0);
        assert!(!plants.is_empty());
        assert!(plants.iter().all(|plant| {
            matches!(
                plant.kind,
                PlantKind::DuneGrass | PlantKind::SandVerbena | PlantKind::IcePlant
            ) && plant.base_m > 1.0
        }));
    }
}
