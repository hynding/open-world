//! What is left where a building has come down, whole or in part.
//!
//! A building whose record says that it is [`FALLEN`] is a heap of its own walls and roof, with
//! the stumps of walls standing in it. One that still stands but has lost sections of wall beside
//! one another has lost what they bore as well: the wall over them, the roof and the floors
//! behind, in a [`Bay`] that is open to the street with its rubble in it. Large buildings come
//! down a wing at a time, see [`wings`](crate::wings).
//!
//! All of it follows from the building and its record, so everybody sees the same, and what is
//! drawn is what people climb over.

use crate::entrance::add_block;
use crate::mesh::{
    BuiltMesh, FLOOR, INSIDE_WALL, Site, WALL_SECTIONS, breach_of, breaches_of, linear,
    local_corners, tone_of, variation,
};
use crate::paint::Plan;
use crate::tile::{Building, BuiltTile, GeoPoint, Roof};
use crate::wings::{clear_wings, sections_down};
use ow_geo::Geodetic;
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{DVec3, SeededRng, Vec3, hypot};

/// The bit of a building's record, as the meshes take it, that says it lies in a heap.
pub const FALLEN: u32 = 63;

/// The shortest stretch of lost wall that brings down what is over it, in metres.
const BAY_FROM_M: f64 = 5.0;
/// How far into the building what falls reaches at most, in metres, and as a share of how deep
/// the building is there.
const BAY_DEEP_M: f64 = 6.0;
const BAY_DEEP_SHARE: f64 = 0.5;
/// A building less deep than this loses its wall and nothing behind it, in metres.
const TOO_THIN_M: f64 = 3.0;
/// A bay that ends this near to a corner takes the corner with it, in metres, and how far past
/// the walls it reaches there and before them, for eaves and balconies.
const TO_CORNER_M: f64 = 1.2;
pub(crate) const PAST_WALL_M: f64 = 0.9;
/// A hole nearer than this to the wall of a bay is one of that wall, in metres.
const BY_WALL_M: f64 = 0.5;
/// Buildings up to this high lose their roof over a bay; the frame of a higher one holds up
/// what is over so many metres, which are three storeys.
const OPEN_ABOVE_UP_TO_M: f64 = 14.0;
const FRAMED_BAY_M: f64 = 9.0;
/// The highest anything stands on a roof, in metres.
const OVER_ROOF_M: f64 = 12.0;
/// How wide the strips are that the torn edges are made of, in metres.
const STRIP_M: f64 = 0.7;
/// How high a storey is, how thick its floor, and how far that sticks out of a torn edge, in
/// metres.
pub(crate) const STOREY_M: f64 = 3.0;
pub(crate) const SLAB_M: f64 = 0.24;
const SLAB_OUT_M: (f64, f64) = (0.1, 1.1);
/// How high a heap is, as a share of the building, and the least and the most, in metres.
const HEAP_SHARE: f64 = 0.28;
const HEAP_M: (f64, f64) = (0.7, 3.4);
/// How much higher the heap of a building is for each metre over what makes the most of those,
/// and the most, in metres.
const HIGH_HEAP_SHARE: f64 = 0.1;
const HIGHEST_HEAP_M: f64 = 14.0;
/// How steeply it rises from its edge.
const HEAP_SLOPE: f64 = 0.55;
/// How uneven it is, as a share of its height.
const UNEVEN: f64 = 0.45;
/// How far rubble lies beyond the walls, in metres.
const SPILLS_M: f64 = 1.1;
const BAY_SPILLS_M: f64 = 2.0;
/// The same for each metre of a building over so high, and the most.
const HIGH_SPILLS: f64 = 0.05;
const SPILLS_MORE_OVER_M: f64 = 12.0;
const MOST_SPILLS_M: f64 = 3.0;
/// How far apart the corners of a heap are at least, in metres, and how many there are at most
/// each way.
const HEAP_STEP_M: f64 = 1.1;
const HEAP_STEPS: f64 = 38.0;
/// How deep under the ground its edge is, in metres.
const HEAP_EDGE_M: f64 = 0.4;
/// One beam, board or slab lies on so many square metres of a heap, and how many at most.
const PIECE_EACH_M2: f64 = 3.5;
const MOST_PIECES: f64 = 70.0;
/// Over how large a heap there are more, in square metres, one for so many, and the most.
const WIDE_HEAP_M2: f64 = 245.0;
const WIDE_PIECE_EACH_M2: f64 = 9.0;
const MOST_WIDE_PIECES: f64 = 90.0;
/// How long and how high the stumps of walls are, in metres, how thick, and how many of the
/// corners have one.
const STUMP_LONG_M: (f64, f64) = (0.8, 2.6);
const STUMP_HIGH_M: (f64, f64) = (0.5, 2.1);
const STUMP_THICK_M: f64 = 0.18;
const STUMP_SHARE: f64 = 0.6;
/// The dust that lies over everything, as linear light, and how much it covers.
const DUST: [f32; 3] = [0.36, 0.33, 0.28];
const DUST_SHARE: f32 = 0.35;
/// The colours of beams and of broken concrete.
const TIMBER: [u8; 3] = [156, 122, 84];
const CONCRETE: [u8; 3] = [152, 148, 140];

/// Whether a building's record says that it lies in a heap.
pub fn is_fallen(lost_walls: u64) -> bool {
    lost_walls & (1 << FALLEN) != 0
}

/// A part of a building that has come down with the wall under it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bay {
    /// The first corner of its wall, with the corners counter-clockwise, one metre along the
    /// wall, and one metre into the building.
    from: Plan,
    along: Plan,
    inward: Plan,
    /// Where it starts and ends along the wall, in metres, and whether a corner went with it.
    start_m: f64,
    end_m: f64,
    takes_corner: (bool, bool),
    /// How far in it goes, in metres.
    deep_m: f64,
    /// How high it is open, in metres, where the building goes on over it.
    open_m: Option<f64>,
}

impl Bay {
    fn plan(&self, along_m: f64, in_m: f64) -> Plan {
        (
            self.from.0 + self.along.0 * along_m + self.inward.0 * in_m,
            self.from.1 + self.along.1 * along_m + self.inward.1 * in_m,
        )
    }

    fn world(&self, site: &Site, along_m: f64, in_m: f64, up_m: f64) -> DVec3 {
        let (east, north) = self.plan(along_m, in_m);
        site.world(east, north, up_m)
    }
}

/// The corners of a building counter-clockwise, in metres.
pub(crate) fn ring_of(building: &Building, site: &Site) -> Vec<Plan> {
    let mut corners = local_corners(building, site);
    if signed_area_m2(&corners) < 0.0 {
        corners.reverse();
    }
    corners
}

/// How far a line from `from` along `way` goes before it meets a wall other than `own`, in
/// metres.
fn room_ahead_m(corners: &[Plan], own: usize, from: Plan, way: Plan) -> f64 {
    let walls = corners.iter().zip(corners.iter().cycle().skip(1));
    walls
        .enumerate()
        .filter(|(wall, _)| *wall != own)
        .filter_map(|(_, (a, b))| {
            let side = (b.0 - a.0, b.1 - a.1);
            let cross = way.0 * side.1 - way.1 * side.0;
            let to = (a.0 - from.0, a.1 - from.1);
            let ahead = (to.0 * side.1 - to.1 * side.0) / cross;
            let share = (to.0 * way.1 - to.1 * way.0) / cross;
            (cross.abs() > 1e-9 && ahead > 0.0 && (0.0..=1.0).contains(&share)).then_some(ahead)
        })
        .fold(f64::INFINITY, f64::min)
}

/// The bays that have come down of a building that still stands.
fn bays_of(building: &Building, site: &Site, lost_walls: u64) -> Vec<Bay> {
    let sections = lost_walls & ((1 << WALL_SECTIONS) - 1);
    if building.roof == Roof::Deck || is_fallen(lost_walls) || sections.count_ones() < 2 {
        return Vec::new();
    }
    let stored = local_corners(building, site);
    let height_m = f64::from(building.height_m);
    let corners = ring_of(building, site);
    let side = |wall: usize| {
        let from = corners.get(wall).copied()?;
        let to = corners.get((wall + 1) % corners.len()).copied()?;
        let length_m = hypot(to.0 - from.0, to.1 - from.1);
        (length_m > 1e-6).then(|| {
            let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
            (from, along, length_m)
        })
    };
    let around_m: f64 = (0..corners.len()).filter_map(side).map(|it| it.2).sum();
    // The middles of neighbouring sections are this far apart, or less near corners.
    let apart_m = around_m / f64::from(WALL_SECTIONS) * 1.01 + 0.05;
    let mut holes: Vec<(usize, f64, f64)> = breaches_of(&stored, height_m, lost_walls)
        .into_iter()
        .map(|(wall, (start_m, end_m, ..))| (wall, start_m, end_m))
        .collect();
    holes.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut runs: Vec<(usize, f64, f64, f64)> = Vec::new();
    for (wall, start_m, end_m) in holes {
        let middle_m = f64::midpoint(start_m, end_m);
        match runs.last_mut() {
            Some(run) if run.0 == wall && middle_m - run.3 <= apart_m => {
                (run.2, run.3) = (run.2.max(end_m), middle_m);
            }
            _ => runs.push((wall, start_m, end_m, middle_m)),
        }
    }
    let bay = |(wall, start_m, end_m, _): (usize, f64, f64, f64)| {
        let (from, along, length_m) = side(wall)?;
        if end_m - start_m < BAY_FROM_M {
            return None;
        }
        let inward = (-along.1, along.0);
        let at = |along_m: f64| (from.0 + along.0 * along_m, from.1 + along.1 * along_m);
        let room_m = [start_m, f64::midpoint(start_m, end_m), end_m]
            .into_iter()
            .map(|along_m| room_ahead_m(&corners, wall, at(along_m), inward))
            .fold(f64::INFINITY, f64::min);
        if !room_m.is_finite() || room_m < TOO_THIN_M {
            return None;
        }
        let takes_corner = (start_m < TO_CORNER_M, length_m - end_m < TO_CORNER_M);
        Some(Bay {
            from,
            along,
            inward,
            start_m: if takes_corner.0 {
                -PAST_WALL_M
            } else {
                start_m
            },
            end_m: if takes_corner.1 {
                length_m + PAST_WALL_M
            } else {
                end_m
            },
            takes_corner,
            deep_m: (room_m * BAY_DEEP_SHARE).min(BAY_DEEP_M),
            open_m: (height_m > OPEN_ABOVE_UP_TO_M).then_some(FRAMED_BAY_M),
        })
    };
    runs.into_iter().filter_map(bay).collect()
}

/// A corner of a triangle with all that a mesh says of it.
#[derive(Clone, Copy)]
struct Corner {
    at: Vec3,
    normal: Vec3,
    color: [f32; 4],
    uv: [f32; 2],
}

impl Corner {
    fn toward(&self, to: &Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        let mut color = self.color;
        for (mine, other) in color.iter_mut().zip(to.color) {
            *mine = mix(*mine, other);
        }
        Self {
            at: self.at + (to.at - self.at) * share,
            normal: self.normal + (to.normal - self.normal) * share,
            color,
            uv: [mix(self.uv[0], to.uv[0]), mix(self.uv[1], to.uv[1])],
        }
    }
}

/// A flat side of a space: a place is within it when it is not further along `out` than `at`.
#[derive(Clone, Copy)]
pub(crate) struct Side {
    out: Vec3,
    at: f32,
}

impl Side {
    /// The side through a place whose way out is `out`, one metre long.
    pub(crate) fn new(out: DVec3, through: DVec3) -> Self {
        Self {
            out: out.as_vec3(),
            at: out.dot(through) as f32,
        }
    }

    /// How far outside a place is, in metres.
    fn over(&self, place: Vec3) -> f32 {
        self.out.dot(place) - self.at
    }
}

/// The part of a face within a side and the part outside it.
fn split(face: &[Corner], side: &Side) -> (Vec<Corner>, Vec<Corner>) {
    let (mut inside, mut outside) = (Vec::new(), Vec::new());
    for (corner, next) in face.iter().zip(face.iter().cycle().skip(1)) {
        let (over, next_over) = (side.over(corner.at), side.over(next.at));
        if over <= 0.0 {
            inside.push(*corner);
        }
        if over >= 0.0 {
            outside.push(*corner);
        }
        if over * next_over < 0.0 {
            let cut = corner.toward(next, over / (over - next_over));
            inside.push(cut);
            outside.push(cut);
        }
    }
    (inside, outside)
}

/// Takes what is within all of `sides` out of the triangles of `mesh` from the index
/// `from_index` on.
pub(crate) fn cut_out(mesh: &mut BuiltMesh, from_index: usize, sides: &[Side]) {
    mesh.bare_from_here();
    let old = mesh.indices.split_off(from_index.min(mesh.indices.len()));
    for triangle in old.as_chunks::<3>().0 {
        let corner = |index: &u32| {
            let index = *index as usize;
            Some(Corner {
                at: Vec3::from_array(*mesh.positions.get(index)?),
                normal: Vec3::from_array(*mesh.normals.get(index)?),
                color: *mesh.colors.get(index)?,
                uv: *mesh.uvs.get(index)?,
            })
        };
        let face: Vec<Corner> = triangle.iter().filter_map(corner).collect();
        let is_clear = sides
            .iter()
            .any(|side| face.iter().all(|corner| side.over(corner.at) >= 0.0));
        if is_clear || face.len() < 3 {
            mesh.indices.extend_from_slice(triangle);
            continue;
        }
        let mut left = face;
        for side in sides {
            let (inside, outside) = split(&left, side);
            add_face(mesh, &outside);
            left = inside;
            if left.len() < 3 {
                break;
            }
        }
    }
}

/// Leaves only what is within all of `sides` of a mesh, with no corner that nothing uses.
pub(crate) fn keep_within(mesh: &mut BuiltMesh, sides: &[Side]) {
    mesh.bare_from_here();
    let old = std::mem::take(&mut mesh.indices);
    let positions = std::mem::take(&mut mesh.positions);
    let normals = std::mem::take(&mut mesh.normals);
    let colors = std::mem::take(&mut mesh.colors);
    let uvs = std::mem::take(&mut mesh.uvs);
    for triangle in old.as_chunks::<3>().0 {
        let corner = |index: &u32| {
            let index = *index as usize;
            Some(Corner {
                at: Vec3::from_array(*positions.get(index)?),
                normal: Vec3::from_array(*normals.get(index)?),
                color: *colors.get(index)?,
                uv: *uvs.get(index)?,
            })
        };
        let mut left: Vec<Corner> = triangle.iter().filter_map(corner).collect();
        for side in sides {
            left = split(&left, side).0;
        }
        add_face(mesh, &left);
    }
}

/// Adds a flat face with corners of its own.
fn add_face(mesh: &mut BuiltMesh, face: &[Corner]) {
    if face.len() < 3 {
        return;
    }
    let Ok(first) = u32::try_from(mesh.positions.len()) else {
        return;
    };
    for corner in face {
        mesh.positions.push(corner.at.to_array());
        mesh.normals.push(corner.normal.to_array());
        mesh.colors.push(corner.color);
        mesh.uvs.push(corner.uv);
    }
    for next in 1..face.len() as u32 - 1 {
        mesh.indices.extend([first, first + next, first + next + 1]);
    }
}

/// The sides of what a bay takes out of a building.
fn sides_of(bay: &Bay, site: &Site, center: DVec3) -> Vec<Side> {
    let origin = site.world(0.0, 0.0, 0.0);
    let way = |(east, north): Plan| (site.world(east, north, 0.0) - origin).normalize_or(DVec3::X);
    let up = (site.world(0.0, 0.0, 1.0) - origin).normalize_or(DVec3::Y);
    let (along, inward) = (way(bay.along), way(bay.inward));
    let side = |out: DVec3, through: DVec3| Side::new(out, through - center);
    let low = bay.world(site, bay.start_m, -PAST_WALL_M, -OVER_ROOF_M);
    let top_m = bay.open_m.unwrap_or(OPEN_ABOVE_UP_TO_M + OVER_ROOF_M);
    let high = bay.world(site, bay.end_m, bay.deep_m, top_m);
    vec![
        side(-along, low),
        side(along, high),
        side(-inward, low),
        side(inward, high),
        side(-up, low),
        side(up, high),
    ]
}

/// The triangles of a mesh from an index on, as metres east, north and up from a site.
pub(crate) struct Over(Vec<[(f64, f64, f64); 3]>);

impl Over {
    pub(crate) fn of(mesh: &BuiltMesh, from_index: usize, site: &Site) -> Self {
        let origin = site.world(0.0, 0.0, 0.0);
        let [east, north, up] = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)]
            .map(|(x, y, z)| site.world(x, y, z) - origin);
        let place = |index: &u32| {
            let at = mesh.positions.get(*index as usize)?;
            let at = mesh.center + Vec3::from_array(*at).as_dvec3() - origin;
            Some((at.dot(east), at.dot(north), at.dot(up)))
        };
        let triangles = mesh.indices.get(from_index..).unwrap_or_default();
        let corners = triangles
            .as_chunks::<3>()
            .0
            .iter()
            .filter_map(|[a, b, c]| Some([place(a)?, place(b)?, place(c)?]));
        Self(corners.collect())
    }

    /// How high the highest of them is over a place, in metres. None when nothing is.
    pub(crate) fn top_m(&self, (east, north): Plan) -> Option<f64> {
        let over = |[a, b, c]: &[(f64, f64, f64); 3]| {
            let area = (b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1);
            if area.abs() < 1e-6 {
                return None;
            }
            let of_b = ((east - a.0) * (c.1 - a.1) - (c.0 - a.0) * (north - a.1)) / area;
            let of_c = ((b.0 - a.0) * (north - a.1) - (east - a.0) * (b.1 - a.1)) / area;
            let is_in = of_b >= -1e-6 && of_c >= -1e-6 && of_b + of_c <= 1.0 + 1e-6;
            is_in.then_some(a.2 + (b.2 - a.2) * of_b + (c.2 - a.2) * of_c)
        };
        self.0.iter().filter_map(over).max_by(f64::total_cmp)
    }
}

/// How high the heap of a building so high is, in metres.
pub(crate) fn heap_top_m(height_m: f64) -> f64 {
    let low_m = (height_m * HEAP_SHARE).clamp(HEAP_M.0, HEAP_M.1);
    let over_m = (height_m - HEAP_M.1 / HEAP_SHARE).max(0.0);
    (low_m + over_m * HIGH_HEAP_SHARE).min(HIGHEST_HEAP_M)
}

/// How far the heap of a building so high lies beyond its walls, in metres.
pub(crate) fn spills_m(height_m: f64) -> f64 {
    let more_m = (height_m - SPILLS_MORE_OVER_M).max(0.0) * HIGH_SPILLS;
    (SPILLS_M + more_m).min(MOST_SPILLS_M)
}

/// How high a heap is so many metres in from its edge, in metres, when it is `top_m` high at
/// the most. `None` beyond the edge.
pub(crate) fn rises_m(in_m: f64, top_m: f64) -> Option<f64> {
    (in_m > 0.0).then(|| (in_m * HEAP_SLOPE).min(top_m))
}

/// A colour with dust on it.
fn dusty(color: [f32; 4], brightness: f64) -> [f32; 4] {
    let [red, green, blue, alpha] = color;
    let mix = |own: f32, dust: f32| {
        ((own + (dust - own) * DUST_SHARE) * brightness as f32).clamp(0.0, 1.0)
    };
    [
        mix(red, DUST[0]),
        mix(green, DUST[1]),
        mix(blue, DUST[2]),
        alpha,
    ]
}

/// What the rubble of a building looks like: the colours of its walls, its rooms and its roof,
/// and of what held it up.
pub(crate) fn colors_of(building: &Building) -> [[f32; 4]; 4] {
    let tone = building.footprint.first().map_or(1.0, |at| tone_of(*at));
    let is_timber = matches!(building.roof, Roof::Gabled | Roof::Hipped);
    [
        linear(building.wall_color, tone),
        linear(INSIDE_WALL, tone),
        linear(building.roof_color, tone),
        linear(if is_timber { TIMBER } else { CONCRETE }, tone),
    ]
}

/// A place in a heap: metres along two ways that are square to one another, the second to the
/// left of the first, and up.
pub(crate) type InHeap<'a> = &'a dyn Fn(f64, f64, f64) -> DVec3;

/// Adds a heap over the stretch between `least` and `most`, whose height at a place is what
/// `high_m` says, in metres, where it has any.
pub(crate) fn add_heap(
    mesh: &mut BuiltMesh,
    at: InHeap<'_>,
    (least, most): (Plan, Plan),
    high_m: &dyn Fn(Plan) -> Option<f64>,
    colors: &[[f32; 4]; 4],
    rng: &mut SeededRng,
) {
    let step = |from: f64, to: f64| {
        let step_m = ((to - from) / HEAP_STEPS).max(HEAP_STEP_M);
        (((to - from) / step_m).ceil().max(1.0) as usize, step_m)
    };
    let ((across, across_m), (up, up_m)) = (step(least.0, most.0), step(least.1, most.1));
    let mut corners: Vec<Vec<Option<DVec3>>> = Vec::with_capacity(up + 1);
    let mut there: Vec<Vec<bool>> = Vec::with_capacity(up + 1);
    for row in 0..=up {
        let (mut places, mut held) = (Vec::new(), Vec::new());
        for column in 0..=across {
            let place = (
                least.0 + (column as f64 + rng.range(-0.25, 0.25)) * across_m,
                least.1 + (row as f64 + rng.range(-0.25, 0.25)) * up_m,
            );
            let uneven = 1.0 - UNEVEN * rng.next_f64();
            let high = high_m(place);
            let height_m = high.map_or(-HEAP_EDGE_M, |high| high * uneven);
            places.push(Some(at(place.0, place.1, height_m)));
            held.push(high.is_some());
        }
        corners.push(places);
        there.push(held);
    }
    for row in 0..up {
        for column in 0..across {
            let cells = [
                (row, column),
                (row, column + 1),
                (row + 1, column + 1),
                (row + 1, column),
            ];
            let held = |(row, column): (usize, usize)| {
                there.get(row).and_then(|row| row.get(column)) == Some(&true)
            };
            let place = |(row, column): (usize, usize)| {
                corners.get(row).and_then(|row| row.get(column).copied())?
            };
            if !cells.into_iter().any(held) {
                continue;
            }
            let [a, b, c, d] = cells.map(place);
            let (Some(a), Some(b), Some(c), Some(d)) = (a, b, c, d) else {
                continue;
            };
            for face in [[a, b, c], [a, c, d]] {
                let color = colors.get(rng.index(colors.len())).copied();
                let color = color.unwrap_or([0.3, 0.3, 0.3, 1.0]);
                mesh.triangle(face, dusty(color, rng.range(0.6, 1.05)));
            }
        }
    }
}

/// Adds a box that lies in a heap: where its middle is, half its size, how far it is turned,
/// and how far its length is tilted up, in radians.
fn add_piece(
    mesh: &mut BuiltMesh,
    at: InHeap<'_>,
    middle: (f64, f64, f64),
    half: (f64, f64, f64),
    (turned_rad, tilted_rad): (f64, f64),
    color: [f32; 4],
) {
    let ((sin, cos), (rise, run)) = (turned_rad.sin_cos(), tilted_rad.sin_cos());
    let place = |(long, wide, high): (f64, f64, f64)| {
        let (long, wide, high) = (long * half.0, wide * half.1, high * half.2);
        let (ahead, up) = (long * run - high * rise, long * rise + high * run);
        at(
            middle.0 + ahead * cos - wide * sin,
            middle.1 + ahead * sin + wide * cos,
            middle.2 + up,
        )
    };
    let faces = [
        [(-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1)],
        [(-1, 1, -1), (1, 1, -1), (1, -1, -1), (-1, -1, -1)],
        [(-1, -1, -1), (1, -1, -1), (1, -1, 1), (-1, -1, 1)],
        [(1, 1, -1), (-1, 1, -1), (-1, 1, 1), (1, 1, 1)],
        [(1, -1, -1), (1, 1, -1), (1, 1, 1), (1, -1, 1)],
        [(-1, 1, -1), (-1, -1, -1), (-1, -1, 1), (-1, 1, 1)],
    ];
    for face in faces {
        let corners = face
            .map(|(a, b, c): (i32, i32, i32)| place((f64::from(a), f64::from(b), f64::from(c))));
        mesh.quad(corners, color);
    }
}

/// Strews beams, boards and slabs over a heap `area_m2` large.
pub(crate) fn add_strewn(
    mesh: &mut BuiltMesh,
    at: InHeap<'_>,
    (least, most): (Plan, Plan),
    high_m: &dyn Fn(Plan) -> Option<f64>,
    (colors, area_m2): (&[[f32; 4]; 4], f64),
    rng: &mut SeededRng,
) {
    let few = (area_m2 / PIECE_EACH_M2).min(MOST_PIECES);
    let more = ((area_m2 - WIDE_HEAP_M2).max(0.0) / WIDE_PIECE_EACH_M2).min(MOST_WIDE_PIECES);
    let count = (few + more) as usize;
    let [wall, room, roof, frame] = *colors;
    for _ in 0..count {
        let place = (rng.range(least.0, most.0), rng.range(least.1, most.1));
        let Some(high) = high_m(place) else {
            continue;
        };
        let (half, color) = match rng.index(6) {
            0..3 => ((rng.range(0.6, 1.9), 0.06, 0.08), frame),
            3 => ((rng.range(0.4, 1.2), rng.range(0.3, 0.8), 0.06), wall),
            4 => ((rng.range(0.4, 1.0), rng.range(0.3, 0.6), 0.04), room),
            _ => ((rng.range(0.8, 1.9), rng.range(0.6, 1.3), 0.05), roof),
        };
        let turned = (rng.range(0.0, std::f64::consts::TAU), rng.range(-0.5, 0.5));
        let middle = (place.0, place.1, high * rng.range(0.75, 1.0) + 0.1);
        add_piece(
            mesh,
            at,
            middle,
            half,
            turned,
            dusty(color, rng.range(0.7, 1.1)),
        );
    }
}

/// How far a place is from an outline, in metres.
pub(crate) fn from_outline_m(corners: &[Plan], at: Plan) -> f64 {
    let walls = corners.iter().zip(corners.iter().cycle().skip(1));
    walls
        .map(|(a, b)| {
            let side = (b.0 - a.0, b.1 - a.1);
            let long2 = (side.0 * side.0 + side.1 * side.1).max(1e-9);
            let share = ((at.0 - a.0) * side.0 + (at.1 - a.1) * side.1) / long2;
            let share = share.clamp(0.0, 1.0);
            hypot(at.0 - a.0 - side.0 * share, at.1 - a.1 - side.1 * share)
        })
        .fold(f64::INFINITY, f64::min)
}

/// How high the ground is at a place by a building, in metres over its base, from what is
/// known at its corners.
pub(crate) fn ground_at_m(building: &Building, stored: &[Plan], at: Plan) -> f64 {
    let (mut sum, mut weights) = (0.0, 0.0);
    for (index, (corner, ground_m)) in stored.iter().zip(&building.ground_m).enumerate() {
        let far = hypot(corner.0 - at.0, corner.1 - at.1).max(0.1);
        let weight = 1.0 / (far * far);
        let stilts = building.stilts.as_ref();
        let under_m = stilts.and_then(|stilts| stilts.under_m.get(index).copied());
        sum += f64::from(*ground_m - under_m.unwrap_or(0.0)) * weight;
        weights += weight;
    }
    if weights > 0.0 { sum / weights } else { 0.0 }
}

/// Which of the lost sections of a building's walls, one bit each, have brought down what was
/// over them: those of a wide gap, and of the wings that are down. The rubble of a single hole still blocks it.
pub fn sections_in_bays(building: &Building, lost_walls: u64) -> u64 {
    let Some(first) = building.footprint.first().copied() else {
        return 0;
    };
    let site = Site::at(first, f64::from(building.base_m));
    let down = sections_down(building, lost_walls);
    let bays = bays_of(building, &site, lost_walls & !down);
    if bays.is_empty() {
        return down;
    }
    let is_in_one = |section: &u32| {
        let Some(hole) = breach_of(building, *section) else {
            return false;
        };
        let (east, north, _) = site.local(hole.point, 0.0);
        bays.iter().any(|bay| {
            let to = (east - bay.from.0, north - bay.from.1);
            let along_m = to.0 * bay.along.0 + to.1 * bay.along.1;
            let in_m = to.0 * bay.inward.0 + to.1 * bay.inward.1;
            in_m.abs() < BY_WALL_M && (bay.start_m..=bay.end_m).contains(&along_m)
        })
    };
    (0..WALL_SECTIONS)
        .filter(|section| lost_walls & 1 << section != 0)
        .filter(is_in_one)
        .fold(down, |all, section| all | 1 << section)
}

/// Where whoever is at a place by a building or in it is clear of its walls by so many metres:
/// straight out from the nearest of them. `None` when they are already, or it has no walls.
pub fn clear_of(building: &Building, at: GeoPoint, by_m: f64) -> Option<GeoPoint> {
    let site = Site::at(building.footprint.first().copied()?, 0.0);
    let corners = ring_of(building, &site);
    if corners.len() < 3 {
        return None;
    }
    let (east, north, _) = site.local(at, 0.0);
    let place = (east, north);
    if !holds_point(&corners, place) && from_outline_m(&corners, place) >= by_m {
        return None;
    }
    let walls = corners.iter().zip(corners.iter().cycle().skip(1));
    let (_, (east, north)) = walls
        .filter_map(|(a, b)| {
            let side = (b.0 - a.0, b.1 - a.1);
            let long_m = hypot(side.0, side.1);
            if long_m < 1e-6 {
                return None;
            }
            let along = (side.0 / long_m, side.1 / long_m);
            let on_m = (place.0 - a.0) * along.0 + (place.1 - a.1) * along.1;
            let on_m = on_m.clamp(0.0, long_m);
            let foot = (a.0 + along.0 * on_m, a.1 + along.1 * on_m);
            let to = (foot.0 + along.1 * by_m, foot.1 - along.0 * by_m);
            Some((hypot(place.0 - foot.0, place.1 - foot.1), to))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let to = Geodetic::from_ecef(site.world(east, north, 0.0));
    Some(GeoPoint::new(
        to.longitude_rad.to_degrees(),
        to.latitude_rad.to_degrees(),
    ))
}

/// The floor that the walls of a building stand round, in square metres.
pub fn footprint_m2(building: &Building) -> f64 {
    let first = building.footprint.first().copied();
    first.map_or(0.0, |first| {
        signed_area_m2(&local_corners(building, &Site::at(first, 0.0))).abs()
    })
}

/// What the rubble of a building is strewn by: the same for everybody.
pub(crate) fn rng_of(building: &Building) -> SeededRng {
    let first = building.footprint.first().copied();
    SeededRng::new((f64::from(first.map_or(0.5, variation)) * 4e9) as u64)
}

/// Adds the heap that a fallen building leaves. `sees` has what only lies in it drawn too,
/// which nothing is stopped by.
pub(crate) fn add_fallen(mesh: &mut BuiltMesh, building: &Building, sees: bool) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let height_m = f64::from(building.height_m);
    if building.footprint.len() < 3 || !(height_m.is_finite() && height_m > 0.0) {
        return;
    }
    mesh.bare_from_here();
    let site = Site::at(first, f64::from(building.base_m));
    let (stored, corners) = (local_corners(building, &site), ring_of(building, &site));
    let colors = colors_of(building);
    let mut rng = rng_of(building);
    let (top_m, spills_m) = (heap_top_m(height_m), spills_m(height_m));
    let high_m = |at: Plan| {
        let far_m = from_outline_m(&corners, at);
        let in_m = if holds_point(&corners, at) {
            far_m + spills_m
        } else {
            spills_m - far_m
        };
        rises_m(in_m, top_m)
    };
    let at = |east: f64, north: f64, up: f64| {
        let ground_m = ground_at_m(building, &stored, (east, north));
        site.world(east, north, ground_m + up)
    };
    let mut around = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for corner in &corners {
        around.0 = (around.0.0.min(corner.0), around.0.1.min(corner.1));
        around.1 = (around.1.0.max(corner.0), around.1.1.max(corner.1));
    }
    let out_m = spills_m + HEAP_STEP_M;
    around.0 = (around.0.0 - out_m, around.0.1 - out_m);
    around.1 = (around.1.0 + out_m, around.1.1 + out_m);
    add_heap(mesh, &at, around, &high_m, &colors, &mut rng);

    // The stumps of the walls, at some of the corners.
    let walls = corners.iter().zip(corners.iter().cycle().skip(1));
    for (from, to) in walls {
        let side = (to.0 - from.0, to.1 - from.1);
        let length_m = hypot(side.0, side.1);
        let (long, high) = (
            rng.range(STUMP_LONG_M.0, STUMP_LONG_M.1)
                .min(length_m * 0.6),
            rng.range(STUMP_HIGH_M.0, STUMP_HIGH_M.1).min(height_m),
        );
        if !rng.chance(STUMP_SHARE) || long < STUMP_LONG_M.0 * 0.5 {
            continue;
        }
        let share = long * 0.5 / length_m;
        let middle = (from.0 + side.0 * share, from.1 + side.1 * share, high * 0.5);
        let half = (long * 0.5, STUMP_THICK_M * 0.5, high * 0.5);
        let turned = (side.1.atan2(side.0), 0.0);
        add_piece(mesh, &at, middle, half, turned, dusty(colors[0], 1.0));
    }
    if sees {
        let area_m2 = signed_area_m2(&corners).abs();
        add_strewn(mesh, &at, around, &high_m, (&colors, area_m2), &mut rng);
    }
    mesh.bare_from_here();
}

/// Takes the bays that have come down out of a building whose triangles are those of `mesh` from
/// the index `from_index` on, and adds the torn edges and the rubble. `sees` as for
/// [`add_fallen`].
pub(crate) fn add_bays(
    mesh: &mut BuiltMesh,
    from_index: usize,
    building: &Building,
    lost_walls: u64,
    sees: bool,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let site = Site::at(first, f64::from(building.base_m));
    let bays = bays_of(
        building,
        &site,
        lost_walls & !sections_down(building, lost_walls),
    );
    if bays.is_empty() {
        return;
    }
    let over = Over::of(mesh, from_index, &site);
    for bay in &bays {
        let sides = sides_of(bay, &site, mesh.center);
        cut_out(mesh, from_index, &sides);
    }
    let colors = colors_of(building);
    let stored = local_corners(building, &site);
    let mut rng = rng_of(building);
    for bay in &bays {
        add_torn(mesh, bay, building, (&site, &over), &mut rng);
        let height_m = bay.open_m.unwrap_or(f64::from(building.height_m));
        let top_m = (height_m * HEAP_SHARE).clamp(HEAP_M.0, HEAP_M.1);
        let least = (bay.start_m - 0.6, -BAY_SPILLS_M - HEAP_STEP_M);
        let most = (bay.end_m + 0.6, bay.deep_m + 0.3);
        let high_m = |(along_m, in_m): Plan| {
            let from_edge_m = in_m + BAY_SPILLS_M;
            let aside_m = (along_m - bay.start_m).min(bay.end_m - along_m) + 0.6;
            let is_out = in_m < 0.0 && aside_m <= 0.0;
            (from_edge_m > 0.0 && !is_out).then(|| (from_edge_m * HEAP_SLOPE).min(top_m))
        };
        let at = |along_m: f64, in_m: f64, up: f64| {
            // The rubble against the torn edges goes a little way into them.
            let in_m = in_m.min(bay.deep_m + 0.1);
            let along_m = if in_m > 0.0 {
                along_m.clamp(bay.start_m - 0.1, bay.end_m + 0.1)
            } else {
                along_m
            };
            let plan = bay.plan(along_m, in_m);
            site.world(plan.0, plan.1, ground_at_m(building, &stored, plan) + up)
        };
        add_heap(mesh, &at, (least, most), &high_m, &colors, &mut rng);
        if sees {
            let within = (
                (bay.start_m + 0.5, -BAY_SPILLS_M * 0.7),
                (bay.end_m - 0.5, bay.deep_m - 0.6),
            );
            let area_m2 = (bay.end_m - bay.start_m) * bay.deep_m;
            add_strewn(mesh, &at, within, &high_m, (&colors, area_m2), &mut rng);
        }
    }
    mesh.bare_from_here();
}

/// Adds the edges that a bay left: the rooms behind it and beside it, with the ends of their
/// floors.
fn add_torn(
    mesh: &mut BuiltMesh,
    bay: &Bay,
    building: &Building,
    (site, over): (&Site, &Over),
    rng: &mut SeededRng,
) {
    let height_m = f64::from(building.height_m);
    let (room, floor) = (linear(INSIDE_WALL, 0.8), linear(FLOOR, 0.7));
    // Each edge: from where to where, as metres along the wall and in, seen from the bay with
    // its start to the left, and the way out of the edge into the bay.
    let (start, end, deep) = (bay.start_m, bay.end_m, bay.deep_m);
    let mut edges = vec![((start, deep), (end, deep), (0.0, -1.0))];
    if !bay.takes_corner.0 {
        edges.push(((start, 0.0), (start, deep), (1.0, 0.0)));
    }
    if !bay.takes_corner.1 {
        edges.push(((end, deep), (end, 0.0), (-1.0, 0.0)));
    }
    let clamp = |along_m: f64| {
        // Where a corner went, the edge behind ends at the wall that was round it.
        let past_m = PAST_WALL_M + 0.02;
        let least = start + if bay.takes_corner.0 { past_m } else { 0.0 };
        let most = end - if bay.takes_corner.1 { past_m } else { 0.0 };
        along_m.clamp(least, most)
    };
    for (from, to, out) in edges {
        let (from, to) = ((clamp(from.0), from.1), (clamp(to.0), to.1));
        let long_m = hypot(to.0 - from.0, to.1 - from.1);
        if long_m < 0.05 {
            continue;
        }
        let way = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
        let at = |on_m: f64, up_m: f64, out_m: f64| {
            bay.world(
                site,
                from.0 + way.0 * on_m + out.0 * out_m,
                from.1 + way.1 * on_m + out.1 * out_m,
                up_m,
            )
        };
        // The roof is looked for a little way behind the edge, where it still is.
        let top_m = |on_m: f64| {
            let on_m = on_m.clamp(0.05, (long_m - 0.05).max(0.05));
            let place = bay.plan(
                from.0 + way.0 * on_m - out.0 * 0.05,
                from.1 + way.1 * on_m - out.1 * 0.05,
            );
            let roof_m = over.top_m(place).unwrap_or(height_m);
            bay.open_m
                .unwrap_or(roof_m.min(height_m + f64::from(building.roof_height_m)))
        };
        let count = (long_m / STRIP_M).ceil().max(1.0) as usize;
        let strip_m = long_m / count as f64;
        for strip in 0..count {
            let (left, right) = (strip as f64 * strip_m, (strip + 1) as f64 * strip_m);
            let (left_top, right_top) = (top_m(left), top_m(right));
            mesh.quad(
                [
                    at(left, 0.0, 0.0),
                    at(right, 0.0, 0.0),
                    at(right, right_top, 0.0),
                    at(left, left_top, 0.0),
                ],
                room,
            );
            let mut storey_m = STOREY_M;
            while storey_m < height_m.min(left_top) - 1.0 {
                let out_m = rng.range(SLAB_OUT_M.0, SLAB_OUT_M.1);
                let slab = (left, right, storey_m - SLAB_M, storey_m);
                add_block(mesh, &at, slab, out_m, true, floor);
                storey_m += STOREY_M;
            }
        }
    }
    if let Some(open_m) = bay.open_m {
        // What is over it has an underside.
        let corners = [(start, 0.0), (start, deep), (end, deep), (end, 0.0)];
        mesh.quad(
            corners.map(|(along_m, in_m)| bay.world(site, along_m, in_m, open_m)),
            floor,
        );
    }
}

/// Takes what was added to `mesh` from the index `from_index` on out again where it hung on a
/// part of a building that has come down: doors, porches, balconies, signs. `lost_walls` names
/// the records of the buildings of `tile`, as for
/// [`buildings_mesh_as`](crate::buildings_mesh_as).
pub fn clear_ruins(
    mesh: &mut BuiltMesh,
    from_index: usize,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
) {
    if from_index >= mesh.indices.len() {
        return;
    }
    for (index, building) in (0_u32..).zip(&tile.buildings) {
        let lost = lost_walls(index);
        let Some(first) = building.footprint.first().copied().filter(|_| lost != 0) else {
            continue;
        };
        let site = Site::at(first, f64::from(building.base_m));
        if is_fallen(lost) {
            drop_over(mesh, from_index, building, &site);
            continue;
        }
        clear_wings(mesh, from_index, building, lost);
        for bay in bays_of(building, &site, lost & !sections_down(building, lost)) {
            let sides = sides_of(&bay, &site, mesh.center);
            cut_out(mesh, from_index, &sides);
        }
    }
}

/// Drops the triangles whose middles are over a building or hang on its walls.
fn drop_over(mesh: &mut BuiltMesh, from_index: usize, building: &Building, site: &Site) {
    let corners = ring_of(building, site);
    if corners.len() < 3 {
        return;
    }
    let top_m = f64::from(building.height_m + building.roof_height_m) + OVER_ROOF_M;
    let over = Over::of(mesh, from_index, site);
    let kept = over.0.iter().map(|[a, b, c]| {
        let middle = ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0);
        let up_m = (a.2 + b.2 + c.2) / 3.0;
        let is_by = holds_point(&corners, middle) || from_outline_m(&corners, middle) < PAST_WALL_M;
        !(is_by && (-OVER_ROOF_M..top_m).contains(&up_m))
    });
    let kept: Vec<bool> = kept.collect();
    let old = mesh.indices.split_off(from_index);
    for (triangle, _) in old
        .as_chunks::<3>()
        .0
        .iter()
        .zip(kept)
        .filter(|(_, kept)| *kept)
    {
        mesh.indices.extend_from_slice(triangle);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mesh::{buildings_look_as, buildings_solid, wall_section_near};
    use crate::tile::Purpose;
    use ow_geo::TileId;

    const EAST: f64 = 1.0 / 92_300.0;
    const NORTH: f64 = 1.0 / 110_900.0;

    /// A tile with a block so wide, deep and high, in metres.
    pub(crate) fn block(wide_m: f64, deep_m: f64, height_m: f32, roof: Roof) -> BuiltTile {
        let first: (f64, f64) = (-118.49, 34.02);
        let id = TileId::containing(15, first.1.to_radians(), first.0.to_radians());
        let mut tile = BuiltTile::empty(id);
        let at =
            |east: f64, north: f64| GeoPoint::new(first.0 + east * EAST, first.1 + north * NORTH);
        tile.buildings.push(Building {
            footprint: vec![
                at(0.0, 0.0),
                at(wide_m, 0.0),
                at(wide_m, deep_m),
                at(0.0, deep_m),
            ],
            base_m: 20.0,
            height_m,
            roof_height_m: if roof == Roof::Flat { 0.0 } else { 2.0 },
            roof,
            wall_color: [200, 190, 180],
            roof_color: [120, 60, 50],
            purpose: Purpose::Other,
            style: crate::Style::Plain,
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
        });
        tile
    }

    pub(crate) fn site(tile: &BuiltTile) -> Site {
        Site::at(tile.buildings[0].footprint[0], 20.0)
    }

    /// How high a mesh of the first building is over a place, in metres.
    pub(crate) fn top_m(tile: &BuiltTile, mesh: &BuiltMesh, at: Plan) -> f64 {
        Over::of(mesh, 0, &site(tile)).top_m(at).unwrap_or(0.0)
    }

    /// The record of a building whose south wall is gone from one place to another, in metres.
    fn south(tile: &BuiltTile, from_m: f64, to_m: f64) -> u64 {
        let first = tile.buildings[0].footprint[0];
        let mut lost = 0;
        let mut at_m = from_m;
        while at_m <= to_m {
            let at = GeoPoint::new(first.longitude_deg + at_m * EAST, first.latitude_deg);
            lost |= 1 << wall_section_near(&tile.buildings[0], at).unwrap().0;
            at_m += 0.5;
        }
        lost
    }

    #[test]
    fn a_fallen_house_is_a_heap_that_can_be_climbed() {
        let tile = block(12.0, 9.0, 6.0, Roof::Hipped);
        let whole = buildings_solid(&tile, &|_| 0);
        let heap = buildings_solid(&tile, &|_| 1 << FALLEN);
        assert!(top_m(&tile, &whole, (6.0, 4.5)) > 7.0);
        let middle_m = top_m(&tile, &heap, (6.0, 4.5));
        assert!((0.5..2.5).contains(&middle_m), "{middle_m}");
        // It comes down to the ground before the walls stood.
        let beside_m = top_m(&tile, &heap, (6.0, -2.4));
        assert!(beside_m <= 0.3, "{beside_m}");
        // What is seen has beams and boards in it as well, and nothing is left hanging.
        let seen = buildings_look_as(&tile, &|_| 1 << FALLEN);
        assert!(seen.triangle_count() > heap.triangle_count() + 100);
        assert_eq!(seen.uvs.len(), seen.positions.len());
        let highest = Over::of(&seen, 0, &site(&tile));
        let highest = highest.0.iter().flatten().map(|at| at.2);
        assert!(highest.fold(0.0, f64::max) < 3.5);
    }

    #[test]
    fn neighbouring_sections_take_what_is_over_them_with_them() {
        for (roof, height_m) in [(Roof::Flat, 9.0), (Roof::Hipped, 6.0), (Roof::Gabled, 6.0)] {
            let tile = block(24.0, 14.0, height_m, roof);
            let lost = south(&tile, 9.0, 15.0);
            let torn = buildings_solid(&tile, &|_| lost);
            let whole = buildings_solid(&tile, &|_| 0);
            let over_bay_m = top_m(&tile, &torn, (12.0, 3.0));
            assert!(over_bay_m < 3.5, "{roof:?}: {over_bay_m}");
            assert!(over_bay_m > 0.2, "{roof:?}: {over_bay_m}");
            // The rest of it is as it was.
            for at in [(12.0, 10.0), (3.0, 3.0), (21.0, 3.0)] {
                let (now, was) = (top_m(&tile, &torn, at), top_m(&tile, &whole, at));
                assert!((now - was).abs() < 0.05, "{roof:?} {at:?}: {now} {was}");
            }
        }
    }

    #[test]
    fn a_single_hole_brings_nothing_down() {
        let tile = block(24.0, 14.0, 9.0, Roof::Flat);
        let building = &tile.buildings[0];
        assert!(bays_of(building, &site(&tile), 1 << 3).is_empty());
        // Nor do two that are far apart.
        assert!(bays_of(building, &site(&tile), 1 << 1 | 1 << 8).is_empty());
    }

    #[test]
    fn the_frame_of_a_high_building_holds_what_is_over_a_bay() {
        let tile = block(30.0, 20.0, 40.0, Roof::Flat);
        let lost = south(&tile, 10.0, 18.0);
        let bays = bays_of(&tile.buildings[0], &site(&tile), lost);
        assert_eq!(bays.len(), 1);
        assert_eq!(bays[0].open_m, Some(FRAMED_BAY_M));
        let torn = buildings_solid(&tile, &|_| lost);
        assert!((top_m(&tile, &torn, (14.0, 2.0)) - 40.0).abs() < 0.05);
    }

    #[test]
    fn a_bay_at_a_corner_takes_the_corner() {
        let tile = block(24.0, 14.0, 9.0, Roof::Flat);
        let lost = south(&tile, 0.5, 7.0);
        let bays = bays_of(&tile.buildings[0], &site(&tile), lost);
        assert_eq!(bays.len(), 1);
        assert_eq!(bays[0].takes_corner, (true, false));
        let torn = buildings_solid(&tile, &|_| lost);
        assert!(top_m(&tile, &torn, (0.4, 0.4)) < 3.5);
    }

    #[test]
    fn what_hung_on_a_fallen_building_goes_and_the_rest_stays() {
        let tile = block(12.0, 9.0, 6.0, Roof::Hipped);
        let mut mesh = BuiltMesh::new(&tile);
        let site = site(&tile);
        let sign = |mesh: &mut BuiltMesh, north: f64| {
            let at = |east: f64, up: f64| site.world(east, north, up);
            mesh.quad(
                [at(3.0, 2.0), at(4.0, 2.0), at(4.0, 3.0), at(3.0, 3.0)],
                [1.0; 4],
            );
        };
        sign(&mut mesh, -0.1);
        let from_index = mesh.indices.len();
        sign(&mut mesh, -0.1);
        sign(&mut mesh, -5.0);
        clear_ruins(&mut mesh, from_index, &tile, &|_| 0);
        assert_eq!(mesh.triangle_count(), 6);
        clear_ruins(&mut mesh, from_index, &tile, &|_| 1 << FALLEN);
        assert_eq!(mesh.triangle_count(), 4);
    }

    #[test]
    fn whoever_is_in_a_building_or_by_it_is_led_straight_out() {
        let tile = block(20.0, 10.0, 6.0, Roof::Flat);
        let building = &tile.buildings[0];
        let site = site(&tile);
        let first = building.footprint[0];
        let place = |east: f64, north: f64| {
            GeoPoint::new(
                first.longitude_deg + east * EAST,
                first.latitude_deg + north * NORTH,
            )
        };
        let to = |east: f64, north: f64| {
            clear_of(building, place(east, north), 2.0).map(|at| {
                let (east, north, _) = site.local(at, 20.0);
                ((east * 10.0).round() / 10.0, (north * 10.0).round() / 10.0)
            })
        };
        assert_eq!(to(8.0, 1.0), Some((8.0, -2.0)));
        assert_eq!(to(21.0, 5.0), Some((22.0, 5.0)));
        assert_eq!(to(8.0, -3.0), None);
        assert!((footprint_m2(building) - 200.0).abs() < 2.0);
    }

    #[test]
    fn only_the_sections_of_a_wide_gap_have_brought_down_what_was_over_them() {
        let tile = block(30.0, 14.0, 6.0, Roof::Flat);
        let gap = south(&tile, 8.0, 16.0);
        let alone = 1 << 20;
        assert!(gap.count_ones() >= 2 && gap & alone == 0);
        let building = &tile.buildings[0];
        assert_eq!(sections_in_bays(building, gap | alone), gap);
        assert_eq!(sections_in_bays(building, alone), 0);
        assert_eq!(sections_in_bays(building, gap | 1 << FALLEN), 0);
    }
}
