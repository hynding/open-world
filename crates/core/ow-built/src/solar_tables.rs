//! Solar panels on flat roofs: rows of low tables that tilt to the south, clear of the edges,
//! of the machines, of the places where helicopters land and of billboards. Which buildings
//! have them follows from the building.

use crate::billboard::with_billboards;
use crate::entrance::{corners_of, pads_on, roof_machines};
use crate::mesh::{BuiltMesh, OPEN_DOOR, Site, linear, variation};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::trim::has_no_top;
use crate::{Building, BuiltTile, Roof};
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{SeededRng, hypot};

/// The share of the buildings with room for them that have them.
const SHARE: f64 = 0.3;
/// Sets the draw apart from the others made from the same building.
const SALT: u64 = 0x736f_6c61_7200_0002;
/// The least and the most a building is high that has them, and the least its roof covers, in
/// metres and square metres.
const ROOFS_M: (f64, f64) = (3.0, 45.0);
const LEAST_M2: f64 = 180.0;
/// How long a panel is along its row and how far it reaches across, and how far apart the rows
/// are, in metres.
const PANEL_M: Plan = (1.75, 1.05);
const ROWS_APART_M: f64 = 1.75;
/// How high the lower and the upper edge of a table are over the roof, and how thick it is, in
/// metres.
const EDGES_UP_M: Plan = (0.22, 0.46);
const THICK_M: f64 = 0.05;
/// How far within its table the edges of a panel are, and how far over it, in metres.
const FRAME_M: f64 = 0.03;
const OVER_M: f64 = 0.012;
/// How far they stay from the edges of the roof and from what stands on it, in metres.
const KEEPS_M: f64 = 1.3;
const KEEPS_OFF_M: f64 = 0.8;
/// The fewest panels in a table, and the fewest and the most on a roof.
const IN_A_TABLE: usize = 3;
const ON_A_ROOF: (usize, usize) = (9, 60);
/// The colours of a panel, darker and bluer, and of the frame, as sRGB.
const PANELS: [[u8; 3]; 3] = [[17, 22, 38], [20, 26, 52], [14, 15, 20]];
const FRAME: [u8; 3] = [128, 132, 136];

/// A table: the middle of its lower edge at its left end, and how many panels it has.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Table {
    from: Plan,
    panels: usize,
}

/// The tables of a roof.
#[derive(Debug, Clone, PartialEq)]
struct Laid {
    /// The way the rows run, seen from the south from left to right, and the way from the lower
    /// edge of a table to its upper one, as steps of a metre.
    along: Plan,
    up: Plan,
    tables: Vec<Table>,
}

fn moved(from: Plan, (along, up): (Plan, Plan), (along_m, up_m): Plan) -> Plan {
    (
        from.0 + along.0 * along_m + up.0 * up_m,
        from.1 + along.1 * along_m + up.1 * up_m,
    )
}

/// The ways of a roof with these corners: along its longest wall or across it, whichever runs
/// more from west to east, and a quarter turn to the left of that.
fn ways(corners: &[Plan]) -> Option<(Plan, Plan)> {
    let next = corners.iter().cycle().skip(1);
    let (long_m, way) = (corners.iter().zip(next))
        .map(|(a, b)| {
            let way = (b.0 - a.0, b.1 - a.1);
            (hypot(way.0, way.1), way)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    if long_m < 1.0 {
        return None;
    }
    let way = (way.0 / long_m, way.1 / long_m);
    let across = (-way.1, way.0);
    let (east, north) = if way.0.abs() >= across.0.abs() {
        way
    } else {
        across
    };
    let along = if east < 0.0 {
        (-east, -north)
    } else {
        (east, north)
    };
    Some((along, (-along.1, along.0)))
}

/// Lays tables on a roof with these corners, clear of what is `taken`: each with how far it
/// reaches from its middle, in metres.
fn lay(corners: &[Plan], taken: &[(Plan, f64)]) -> Option<Laid> {
    let ways = ways(corners)?;
    let (along, up) = ways;
    let on = |way: Plan, at: &Plan| at.0 * way.0 + at.1 * way.1;
    let span = |way: Plan| {
        corners
            .iter()
            .fold((f64::MAX, f64::MIN), |(low, high), at| {
                (low.min(on(way, at)), high.max(on(way, at)))
            })
    };
    let (sides, ends) = (span(along), span(up));
    let corner = moved((0.0, 0.0), ways, (sides.0 + KEEPS_M, ends.0 + KEEPS_M));
    let columns = ((sides.1 - sides.0 - 2.0 * KEEPS_M) / PANEL_M.0).floor() as usize;
    let rows = ((ends.1 - ends.0 - 2.0 * KEEPS_M - PANEL_M.1) / ROWS_APART_M).floor();
    if rows < 0.0 {
        return None;
    }
    let is_free = |from: Plan| {
        let reach = [-KEEPS_M, PANEL_M.0 + KEEPS_M];
        let deep = [-KEEPS_M, PANEL_M.1 + KEEPS_M];
        let mut edges = (reach.iter()).flat_map(|long| deep.iter().map(move |wide| (*long, *wide)));
        let middle = moved(from, ways, (PANEL_M.0 * 0.5, PANEL_M.1 * 0.5));
        edges.all(|off| holds_point(corners, moved(from, ways, off)))
            && taken.iter().all(|(at, reach_m)| {
                let own_m = hypot(PANEL_M.0, PANEL_M.1) * 0.5;
                hypot(at.0 - middle.0, at.1 - middle.1) > reach_m + own_m + KEEPS_OFF_M
            })
    };
    let mut tables = Vec::new();
    let mut left = ON_A_ROOF.1;
    for row in 0..=(rows as usize) {
        let mut run: Option<Table> = None;
        for column in 0..=columns {
            let off = (column as f64 * PANEL_M.0, row as f64 * ROWS_APART_M);
            let from = moved(corner, ways, off);
            let fits = column < columns && is_free(from);
            match (&mut run, fits) {
                (Some(table), true) if table.panels < left => table.panels += 1,
                (None, true) if left >= IN_A_TABLE => run = Some(Table { from, panels: 1 }),
                _ => {
                    if let Some(table) = run.take().filter(|it| it.panels >= IN_A_TABLE) {
                        left -= table.panels;
                        tables.push(table);
                    }
                }
            }
        }
    }
    (ON_A_ROOF.1 - left >= ON_A_ROOF.0).then_some(Laid { along, up, tables })
}

/// The tables on a building, if it has any.
fn tables_on(tile: &BuiltTile, building: &Building, site: &Site) -> Option<Laid> {
    let high_m = f64::from(building.height_m);
    if building.roof != Roof::Flat || !(ROOFS_M.0..ROOFS_M.1).contains(&high_m) {
        return None;
    }
    let draw = variation(*building.footprint.first()?);
    let mut rng = SeededRng::new(u64::from(draw.to_bits()) ^ SALT);
    if !rng.chance(SHARE) {
        return None;
    }
    let corners = corners_of(building, site);
    let area_m2 = signed_area_m2(&corners);
    if area_m2 < LEAST_M2 || has_no_top(building, high_m, area_m2) {
        return None;
    }
    let pads = pads_on(tile, site, f64::from(building.base_m));
    if pads.iter().any(|pad| holds_point(&corners, *pad)) {
        return None;
    }
    lay(
        &corners,
        &roof_machines(&corners, &pads, (high_m, f64::from(draw))),
    )
}

/// Whether a building has any.
pub(crate) fn has_tables(tile: &BuiltTile, building: &Building, site: &Site) -> bool {
    tables_on(tile, building, site).is_some()
}

/// Adds the tables of the buildings of a tile, with the panels on them when `painted`.
/// `lost_walls` names the wall sections knocked out of a building, one bit each: a broken
/// building has none of them.
pub(crate) fn add_solar_tables(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    painted: bool,
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let boards = with_billboards(tile);
    for (index, building) in tile.buildings.iter().enumerate() {
        let is_broken = lost_walls(index as u32) & ((1 << OPEN_DOOR) - 1) != 0;
        let Some(first) = building.footprint.first().filter(|_| !is_broken) else {
            continue;
        };
        let site = Site::at(*first, f64::from(building.base_m));
        let Some(laid) = tables_on(tile, building, &site).filter(|_| !boards.contains(&index))
        else {
            continue;
        };
        let color = PANELS[(variation(*first) * PANELS.len() as f32) as usize % PANELS.len()];
        for table in &laid.tables {
            table.add(mesh, &site, (&laid, f64::from(building.height_m)), {
                painted.then(|| linear(color, 1.0))
            });
        }
    }
    mesh.bare_from_here();
}

impl Table {
    fn add(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        (laid, roof_m): (&Laid, f64),
        panels: Option<[f32; 4]>,
    ) {
        let at = |along_m: f64, share: f64, over_m: f64| {
            let (east, north) = moved(
                self.from,
                (laid.along, laid.up),
                (along_m, share * PANEL_M.1),
            );
            let up_m = EDGES_UP_M.0 + (EDGES_UP_M.1 - EDGES_UP_M.0) * share;
            site.world(east, north, roof_m + up_m + over_m)
        };
        let down = |along_m: f64, share: f64| {
            let (east, north) = moved(
                self.from,
                (laid.along, laid.up),
                (along_m, share * PANEL_M.1),
            );
            site.world(east, north, roof_m)
        };
        let frame = linear(FRAME, 1.0);
        let long_m = self.panels as f64 * PANEL_M.0;
        let low = -THICK_M;
        // The top, and the sides all the way down, where the wind is kept from under it.
        mesh.quad(
            [
                at(0.0, 0.0, 0.0),
                at(long_m, 0.0, 0.0),
                at(long_m, 1.0, 0.0),
                at(0.0, 1.0, 0.0),
            ],
            frame,
        );
        mesh.quad(
            [
                at(0.0, 0.0, low),
                at(long_m, 0.0, low),
                at(long_m, 0.0, 0.0),
                at(0.0, 0.0, 0.0),
            ],
            frame,
        );
        mesh.quad(
            [
                down(long_m, 1.0),
                down(0.0, 1.0),
                at(0.0, 1.0, 0.0),
                at(long_m, 1.0, 0.0),
            ],
            frame,
        );
        mesh.quad(
            [
                down(long_m, 0.0),
                down(long_m, 1.0),
                at(long_m, 1.0, 0.0),
                at(long_m, 0.0, 0.0),
            ],
            frame,
        );
        mesh.quad(
            [
                down(0.0, 1.0),
                down(0.0, 0.0),
                at(0.0, 0.0, 0.0),
                at(0.0, 1.0, 0.0),
            ],
            frame,
        );
        let Some(color) = panels else {
            return;
        };
        let edge = FRAME_M / PANEL_M.1;
        for number in 0..self.panels {
            let left = number as f64 * PANEL_M.0 + FRAME_M;
            let right = left + PANEL_M.0 - FRAME_M * 2.0;
            mesh.quad(
                [
                    at(left, edge, OVER_M),
                    at(right, edge, OVER_M),
                    at(right, 1.0 - edge, OVER_M),
                    at(left, 1.0 - edge, OVER_M),
                ],
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roof(wide_m: f64, deep_m: f64, turn: f64) -> Vec<Plan> {
        let (sin, cos) = turn.sin_cos();
        [(0.0, 0.0), (wide_m, 0.0), (wide_m, deep_m), (0.0, deep_m)]
            .map(|(x, y): Plan| (x * cos - y * sin, x * sin + y * cos))
            .to_vec()
    }

    fn corners_of_table(laid: &Laid, table: &Table) -> [Plan; 4] {
        let long_m = table.panels as f64 * PANEL_M.0;
        [
            (0.0, 0.0),
            (long_m, 0.0),
            (long_m, PANEL_M.1),
            (0.0, PANEL_M.1),
        ]
        .map(|off| moved(table.from, (laid.along, laid.up), off))
    }

    #[test]
    fn tables_stay_on_the_roof_clear_of_its_machines_and_tilt_to_the_south() {
        for turn in [0.0, 0.5, 1.2, 2.4, -1.9] {
            let corners = roof(24.0, 16.0, turn);
            let middle = (
                (corners[0].0 + corners[2].0) / 2.0,
                (corners[0].1 + corners[2].1) / 2.0,
            );
            let laid = lay(&corners, &[(middle, 2.0)]).unwrap();
            let count: usize = laid.tables.iter().map(|table| table.panels).sum();
            assert!((ON_A_ROOF.0..=ON_A_ROOF.1).contains(&count), "{count}");
            // The upper edge is to the north of the lower one.
            assert!(laid.up.1 > 0.7, "{laid:?}");
            for table in &laid.tables {
                for corner in corners_of_table(&laid, table) {
                    assert!(holds_point(&corners, corner));
                    assert!(hypot(corner.0 - middle.0, corner.1 - middle.1) > 2.0);
                }
            }
        }
    }

    #[test]
    fn a_roof_without_room_has_none() {
        assert_eq!(lay(&roof(6.0, 4.0, 0.3), &[]), None);
        assert_eq!(lay(&roof(24.0, 16.0, 0.0), &[((12.0, 8.0), 30.0)]), None);
    }

    #[test]
    fn what_is_solid_of_them_has_no_panels() {
        let mut tile = crate::tile::tests::sample();
        tile.id.level = PAINT_FROM_LEVEL;
        let site = Site::at(tile.buildings[0].footprint[0], 0.0);
        let laid = lay(&roof(24.0, 16.0, 0.0), &[]).unwrap();
        let quads = |panels: Option<[f32; 4]>| {
            let mut mesh = BuiltMesh::new(&tile);
            for table in &laid.tables {
                table.add(&mut mesh, &site, (&laid, 6.0), panels);
            }
            mesh.indices.len() / 6
        };
        let count: usize = laid.tables.iter().map(|table| table.panels).sum();
        assert_eq!(quads(None), laid.tables.len() * 5);
        assert_eq!(quads(Some([0.0; 4])), laid.tables.len() * 5 + count);
    }
}
