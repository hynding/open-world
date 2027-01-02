//! The wings of large buildings, which come down one by one.
//!
//! A building that is too high or too large to fall at once stands on a grid of wings, each on
//! its own share of the wall sections round the outline. Once every section of a wing is lost
//! the wing is down: what stood there is a heap, open to the sky, and the rooms of the wings
//! beside it look out over it.
//!
//! Which wing is down follows from the lost sections alone, so no record says it apart, and
//! everybody who has the building and its record sees the same.

use crate::entrance::add_block;
use crate::mesh::{
    BuiltMesh, FLOOR, INSIDE_WALL, Site, WALL_SECTIONS, breach_of, building_mesh, linear,
    local_corners,
};
use crate::paint::Plan;
use crate::ruin::{
    Over, PAST_WALL_M, SLAB_M, STOREY_M, Side, add_heap, add_strewn, colors_of, cut_out,
    from_outline_m, ground_at_m, heap_top_m, is_fallen, keep_within, ring_of, rises_m, rng_of,
    spills_m,
};
use crate::tile::{Building, BuiltTile, GeoPoint, Roof};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{DVec3, hypot};

/// A building up to this high, in metres, over up to so large a floor, in square metres, has no
/// wings: it stands or falls as one.
const SMALL_UP_TO_M: f64 = 10.0;
const SMALL_UP_TO_M2: f64 = 700.0;
/// The most wings a building has, and the most in a row.
const MOST_WINGS: usize = 8;
const MOST_IN_A_ROW: usize = 6;
/// The least that a wing is long and wide, in metres.
const LEAST_WING_M: f64 = 12.0;
/// The fewest sections of wall that hold a wing up.
const LEAST_SECTIONS: u32 = 3;
/// How far behind its hole a section is taken to stand, in metres.
const BEHIND_HOLE_M: f64 = 0.4;
/// How wide the strips are that a torn side is made of, in metres, how far the ends of floors
/// stick out of it, how far apart its columns are, in strips, and how thick those are.
const STRIP_M: f64 = 1.6;
const SLAB_OUT_M: Plan = (0.1, 1.5);
const COLUMN_EVERY: usize = 4;
/// How far the rooms go in behind a torn side, in metres, how high the lowest are that are
/// shown open, and how far their walls stand in from the outer ones.
const ROOM_DEEP_M: f64 = 3.2;
const LEAST_ROOM_M: f64 = 1.4;
const ROOM_IN_M: f64 = 0.06;
/// How bright the walls of the rooms are at least and at most, and their floors and ceilings.
const ROOM_WALLS: Plan = (0.6, 0.95);
const ROOM_FLOOR: f32 = 0.5;
/// What colours the walls of the rooms are painted in.
const ROOM_COLORS: [[u8; 3]; 5] = [
    INSIDE_WALL,
    [214, 200, 172],
    [186, 200, 204],
    [206, 178, 158],
    [188, 198, 172],
];
const ROOM_CEILING: f32 = 0.7;
const COLUMN_M: Plan = (0.45, 0.2);
/// How far a torn side goes into the ground, in metres.
const IN_GROUND_M: f64 = 0.5;
/// How far a heap goes in under a wing that still stands, in metres: to behind its open rooms.
const HEAP_UNDER_M: f64 = ROOM_DEEP_M + 0.3;
/// Mixed into the seed of what a heap is strewn by.
const HEAP_SALT: u64 = 0x7769_6e67;

/// One wing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wing {
    /// Its place in the grid: along the building's longest wall, and across.
    cell: (usize, usize),
    /// Its least and its most corner, in metres along that wall and across, from the first
    /// corner of the building.
    least: Plan,
    most: Plan,
    /// The wall sections that hold it up, one bit each.
    pub sections: u32,
}

impl Wing {
    /// Whether a place is in it or within so many metres of it.
    fn holds(&self, at: Plan, by_m: f64) -> bool {
        (self.least.0 - by_m..=self.most.0 + by_m).contains(&at.0)
            && (self.least.1 - by_m..=self.most.1 + by_m).contains(&at.1)
    }
}

/// The wings of a building.
pub struct Wings {
    site: Site,
    /// The way of the longest wall, one metre long.
    along: Plan,
    all: Vec<Wing>,
}

/// Whether a building is so high or so large that its wings come down one by one.
pub fn is_large(building: &Building) -> bool {
    building.roof != Roof::Deck
        && (f64::from(building.height_m) > SMALL_UP_TO_M
            || crate::ruin::footprint_m2(building) > SMALL_UP_TO_M2)
}

/// The wings of a building. One that is small, or so narrow that its walls hold it up only
/// together, has none.
pub fn wings_of(building: &Building) -> Option<Wings> {
    if !is_large(building) {
        return None;
    }
    let first = building.footprint.first().copied()?;
    let site = Site::at(first, f64::from(building.base_m));
    let corners = ring_of(building, &site);
    if corners.len() < 3 {
        return None;
    }
    let along = longest_way(&corners)?;
    let turned: Vec<Plan> = corners.iter().map(|at| into(along, *at)).collect();
    let (least, most) = extent(&turned)?;
    // Where each section that can be lost stands.
    let stands: Vec<(u32, Plan)> = (0..WALL_SECTIONS)
        .filter_map(|section| {
            let hole = breach_of(building, section)?;
            let (east, north, _) = site.local(hole.point, f64::from(building.base_m));
            let (sin, cos) = hole.inward_rad.sin_cos();
            let behind = (east + sin * BEHIND_HOLE_M, north + cos * BEHIND_HOLE_M);
            Some((section, into(along, behind)))
        })
        .collect();
    let size = (most.0 - least.0, most.1 - least.1);
    let mut grids: Vec<(usize, usize)> = (1..=MOST_IN_A_ROW)
        .flat_map(|long| (1..=MOST_IN_A_ROW).map(move |wide| (long, wide)))
        .filter(|(long, wide)| (2..=MOST_WINGS).contains(&(long * wide)))
        .filter(|(long, wide)| {
            (*long == 1 || size.0 / *long as f64 >= LEAST_WING_M)
                && (*wide == 1 || size.1 / *wide as f64 >= LEAST_WING_M)
        })
        .collect();
    // As many wings as there can be, and of those the squarest.
    let oblong = |(long, wide): &(usize, usize)| {
        let (long_m, wide_m) = (size.0 / *long as f64, size.1 / *wide as f64);
        (long_m / wide_m).max(wide_m / long_m)
    };
    grids.sort_by(|a, b| {
        let count = (b.0 * b.1).cmp(&(a.0 * a.1));
        count.then(oblong(a).total_cmp(&oblong(b)))
    });
    let all = grids
        .into_iter()
        .find_map(|grid| laid_out(grid, (least, most), &stands, &turned))?;
    Some(Wings { site, along, all })
}

/// The wings of a grid, if each has enough to stand on.
fn laid_out(
    grid: (usize, usize),
    (least, most): (Plan, Plan),
    stands: &[(u32, Plan)],
    outline: &[Plan],
) -> Option<Vec<Wing>> {
    let step = (
        (most.0 - least.0) / grid.0 as f64,
        (most.1 - least.1) / grid.1 as f64,
    );
    let cell_of = |at: Plan| {
        let cell = |at: f64, from: f64, step: f64, count: usize| {
            (((at - from) / step).max(0.0) as usize).min(count - 1)
        };
        (
            cell(at.0, least.0, step.0, grid.0),
            cell(at.1, least.1, step.1, grid.1),
        )
    };
    let mut wings = Vec::with_capacity(grid.0 * grid.1);
    for wide in 0..grid.1 {
        for long in 0..grid.0 {
            let cell = (long, wide);
            let sections = stands
                .iter()
                .filter(|(_, at)| cell_of(*at) == cell)
                .fold(0, |all, (section, _)| all | 1 << section);
            let corner = |long: usize, wide: usize| {
                (
                    least.0 + long as f64 * step.0,
                    least.1 + wide as f64 * step.1,
                )
            };
            let wing = Wing {
                cell,
                least: corner(long, wide),
                most: corner(long + 1, wide + 1),
                sections,
            };
            if sections.count_ones() >= LEAST_SECTIONS {
                wings.push(wing);
                continue;
            }
            // A corner of the grid that the building leaves out needs nothing to stand on.
            let middle = (
                f64::midpoint(wing.least.0, wing.most.0),
                f64::midpoint(wing.least.1, wing.most.1),
            );
            let is_out = sections == 0
                && !holds_point(outline, middle)
                && !outline.iter().any(|corner| wing.holds(*corner, -1.0));
            if !is_out {
                return None;
            }
        }
    }
    (wings.len() >= 2).then_some(wings)
}

/// The way of the longest wall, one metre long.
fn longest_way(corners: &[Plan]) -> Option<Plan> {
    let walls = corners.iter().zip(corners.iter().cycle().skip(1));
    let ways = walls.map(|(from, to)| (to.0 - from.0, to.1 - from.1));
    let (east, north) = ways.max_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)))?;
    let long_m = hypot(east, north);
    (long_m > 1e-6).then(|| (east / long_m, north / long_m))
}

/// A place given east and north as metres along a way and to the left of it.
fn into(along: Plan, at: Plan) -> Plan {
    (
        at.0 * along.0 + at.1 * along.1,
        at.1 * along.0 - at.0 * along.1,
    )
}

/// The other way about.
fn out_of(along: Plan, at: Plan) -> Plan {
    (
        at.0 * along.0 - at.1 * along.1,
        at.0 * along.1 + at.1 * along.0,
    )
}

/// The least and the most of some places each way.
fn extent(places: &[Plan]) -> Option<(Plan, Plan)> {
    places
        .iter()
        .map(|at| (*at, *at))
        .reduce(|(least, most), (at, _)| {
            (
                (least.0.min(at.0), least.1.min(at.1)),
                (most.0.max(at.0), most.1.max(at.1)),
            )
        })
}

impl Wings {
    /// Every wing, in an order that is always the same.
    pub fn all(&self) -> &[Wing] {
        &self.all
    }

    /// Which wings are down, one bit each, when a building's record is `lost_walls`.
    pub fn down(&self, lost_walls: u64) -> u32 {
        self.of_each(|wing| lost_walls as u32 & wing.sections == wing.sections)
    }

    fn of_each(&self, is_it: impl Fn(&Wing) -> bool) -> u32 {
        (0_u32..)
            .zip(&self.all)
            .filter(|(_, wing)| is_it(wing))
            .fold(0, |all, (number, _)| all | 1 << number)
    }

    /// Those of some wings that are down.
    fn those(&self, which: u32) -> impl Iterator<Item = &Wing> + Clone {
        (0_u32..)
            .zip(&self.all)
            .filter(move |(number, _)| which & 1 << number != 0)
            .map(|(_, wing)| wing)
    }

    /// The wings that share a side with one, one bit each.
    pub fn beside(&self, wing: &Wing) -> u32 {
        self.of_each(|other| {
            other.cell.0.abs_diff(wing.cell.0) + other.cell.1.abs_diff(wing.cell.1) == 1
        })
    }

    /// The wall sections of some wings, one bit each.
    pub fn sections(&self, which: u32) -> u32 {
        self.those(which).fold(0, |all, wing| all | wing.sections)
    }

    /// Where a place on the map is, as wings are measured.
    fn place(&self, at: GeoPoint) -> Plan {
        let (east, north, _) = self.site.local(at, 0.0);
        into(self.along, (east, north))
    }

    /// Which wings a place is in or within so many metres of, one bit each.
    pub fn near(&self, at: GeoPoint, by_m: f64) -> u32 {
        let at = self.place(at);
        self.of_each(|wing| wing.holds(at, by_m))
    }

    /// The middle of a wing on the ground.
    pub fn middle(&self, wing: &Wing) -> GeoPoint {
        let middle = (
            f64::midpoint(wing.least.0, wing.most.0),
            f64::midpoint(wing.least.1, wing.most.1),
        );
        let (east, north) = out_of(self.along, middle);
        let at = Geodetic::from_ecef(self.site.world(east, north, 0.0));
        GeoPoint::new(at.longitude_deg(), at.latitude_deg())
    }

    /// The floor that a wing takes up, in square metres.
    pub fn floor_m2(&self, wing: &Wing) -> f64 {
        (wing.most.0 - wing.least.0) * (wing.most.1 - wing.least.1)
    }

    /// The way out of the building from a wing, one metre long, east and north: away from the
    /// middle of all wings, unless it is in the middle.
    fn outward(&self, wing: &Wing) -> Plan {
        let middle = |least: Plan, most: Plan| {
            (
                f64::midpoint(least.0, most.0),
                f64::midpoint(least.1, most.1),
            )
        };
        let corners: Vec<Plan> = self.all.iter().flat_map(|it| [it.least, it.most]).collect();
        let whole = extent(&corners).map_or((0.0, 0.0), |(least, most)| middle(least, most));
        let own = middle(wing.least, wing.most);
        let way = (own.0 - whole.0, own.1 - whole.1);
        let long_m = hypot(way.0, way.1);
        if long_m < 0.5 {
            return (0.0, 0.0);
        }
        out_of(self.along, (way.0 / long_m, way.1 / long_m))
    }

    /// The sides of the room that a wing takes up, for a mesh about `center`. At the edge of the
    /// building it takes in what hangs on the walls.
    fn sides(&self, wing: &Wing, center: DVec3) -> Vec<Side> {
        let at = |place: Plan, up_m: f64| {
            let (east, north) = out_of(self.along, place);
            self.site.world(east, north, up_m)
        };
        let has = |long: isize, wide: isize| {
            self.all.iter().any(|other| {
                other.cell.0.checked_add_signed(long) == Some(wing.cell.0)
                    && other.cell.1.checked_add_signed(wide) == Some(wing.cell.1)
            })
        };
        let past = |is_inside: bool| if is_inside { 0.0 } else { PAST_WALL_M };
        let least = (
            wing.least.0 - past(has(1, 0)),
            wing.least.1 - past(has(0, 1)),
        );
        let most = (
            wing.most.0 + past(has(-1, 0)),
            wing.most.1 + past(has(0, -1)),
        );
        let origin = at((0.0, 0.0), 0.0);
        let way = |to: Plan| (at(to, 0.0) - origin).normalize_or(DVec3::X);
        let (long, wide) = (way((1.0, 0.0)), way((0.0, 1.0)));
        let (low, high) = (at(least, 0.0), at(most, 0.0));
        [(-long, low), (long, high), (-wide, low), (wide, high)]
            .map(|(out, through)| Side::new(out, through - center))
            .into()
    }
}

/// Which wings of a building are down, with the wings, if any are and it stands otherwise.
pub fn wings_down(building: &Building, lost_walls: u64) -> Option<(Wings, u32)> {
    let lost = (lost_walls as u32).count_ones();
    if is_fallen(lost_walls) || lost < LEAST_SECTIONS {
        return None;
    }
    let wings = wings_of(building)?;
    let down = wings.down(lost_walls);
    (down != 0).then_some((wings, down))
}

/// The wall sections of the wings of a building that are down, one bit each.
pub(crate) fn sections_down(building: &Building, lost_walls: u64) -> u64 {
    wings_down(building, lost_walls).map_or(0, |(wings, down)| u64::from(wings.sections(down)))
}

/// Whether a building has wings that are down while others stand.
pub fn has_wings_down(building: &Building, lost_walls: u64) -> bool {
    wings_down(building, lost_walls).is_some()
}

/// Whether what stood at a place in or by a building, up to so many metres off, has come down:
/// with its wing, or with the whole of it.
pub fn is_down_at(building: &Building, lost_walls: u64, at: GeoPoint, by_m: f64) -> bool {
    if is_fallen(lost_walls) {
        return crate::ruin::clear_of(building, at, by_m).is_some();
    }
    wings_down(building, lost_walls).is_some_and(|(wings, down)| wings.near(at, by_m) & down != 0)
}

/// What stands of a building some of whose wings are down: each of the others as a building of
/// its own. The whole of it when none is, and nothing when it has fallen.
pub fn standing_parts(building: &Building, lost_walls: u64) -> Vec<Building> {
    if is_fallen(lost_walls) {
        return Vec::new();
    }
    let Some((wings, down)) = wings_down(building, lost_walls) else {
        return vec![building.clone()];
    };
    let corners = local_corners(building, &wings.site);
    let outline: Vec<Plan> = corners.iter().map(|at| into(wings.along, *at)).collect();
    let mut parts = Vec::new();
    for wing in wings.those(!down) {
        let mut kept = outline.clone();
        for (axis, limit, sign) in [
            (0, wing.least.0, -1.0),
            (0, wing.most.0, 1.0),
            (1, wing.least.1, -1.0),
            (1, wing.most.1, 1.0),
        ] {
            let over = |at: &Plan| (if axis == 0 { at.0 } else { at.1 } - limit) * sign;
            kept = kept
                .iter()
                .zip(kept.iter().cycle().skip(1))
                .flat_map(|(a, b)| {
                    let (over_a, over_b) = (over(a), over(b));
                    let share = over_a / (over_a - over_b);
                    let crosses = over_a * over_b < 0.0;
                    let cut = (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share);
                    [(over_a <= 0.0).then_some(*a), crosses.then_some(cut)]
                })
                .flatten()
                .collect();
        }
        if kept.len() < 3 || signed_area_m2(&kept).abs() < 1.0 {
            continue;
        }
        let footprint = kept.into_iter().map(|at| {
            let (east, north) = out_of(wings.along, at);
            let at = Geodetic::from_ecef(wings.site.world(east, north, 0.0));
            GeoPoint::new(at.longitude_deg(), at.latitude_deg())
        });
        parts.push(Building {
            footprint: footprint.collect(),
            ground_m: Vec::new(),
            courts: Vec::new(),
            stilts: None,
            ..building.clone()
        });
    }
    parts
}

/// The stretches of a line from one place to another that lie within an outline, in metres
/// along it.
fn within(outline: &[Plan], from: Plan, to: Plan) -> Vec<Plan> {
    let way = (to.0 - from.0, to.1 - from.1);
    let long_m = hypot(way.0, way.1);
    if long_m < 1e-6 {
        return Vec::new();
    }
    let mut cuts = vec![0.0, 1.0];
    for (a, b) in outline.iter().zip(outline.iter().cycle().skip(1)) {
        let side = (b.0 - a.0, b.1 - a.1);
        let cross = way.0 * side.1 - way.1 * side.0;
        if cross.abs() < 1e-9 {
            continue;
        }
        let gap = (a.0 - from.0, a.1 - from.1);
        let on = (gap.0 * side.1 - gap.1 * side.0) / cross;
        let on_side = (gap.0 * way.1 - gap.1 * way.0) / cross;
        if (0.0..=1.0).contains(&on) && (0.0..=1.0).contains(&on_side) {
            cuts.push(on);
        }
    }
    cuts.sort_by(f64::total_cmp);
    let is_in = |share: f64| holds_point(outline, (from.0 + way.0 * share, from.1 + way.1 * share));
    cuts.windows(2)
        .filter_map(|pair| match pair {
            [start, end] if end - start > 1e-4 && is_in(f64::midpoint(*start, *end)) => {
                Some((start * long_m, end * long_m))
            }
            _ => None,
        })
        .collect()
}

/// Takes the wings that are down out of a building whose triangles are those of `mesh` from the
/// index `from_index` on, and adds the sides that they tore open and the heap they left. `sees`
/// has what nothing is stopped by drawn too, which only shows from near by.
pub(crate) fn add_wings(
    mesh: &mut BuiltMesh,
    from_index: usize,
    building: &Building,
    lost_walls: u64,
    sees: bool,
) {
    let Some((wings, down)) = wings_down(building, lost_walls) else {
        return;
    };
    let over = Over::of(mesh, from_index, &wings.site);
    for wing in wings.those(down) {
        cut_out(mesh, from_index, &wings.sides(wing, mesh.center));
    }
    let outline: Vec<Plan> = ring_of(building, &wings.site)
        .iter()
        .map(|at| into(wings.along, *at))
        .collect();
    for wing in wings.those(down) {
        for beside in wings.those(wings.beside(wing) & !down) {
            add_open_side(
                mesh,
                building,
                (&wings, wing, beside),
                (&outline, &over),
                sees,
            );
        }
    }
    add_wing_heap(mesh, building, (&wings, down), &outline, sees);
    mesh.bare_from_here();
}

/// Adds the side of a wing that stands where the one beside it has gone: its rooms, the ends of
/// its floors and its columns.
fn add_open_side(
    mesh: &mut BuiltMesh,
    building: &Building,
    (wings, gone, stands): (&Wings, &Wing, &Wing),
    (outline, over): (&[Plan], &Over),
    sees: bool,
) {
    // Seen from where the wing was, left to right, and the way out into there.
    let (from, to, out) = if stands.cell.0 > gone.cell.0 {
        (
            (gone.most.0, gone.most.1),
            (gone.most.0, gone.least.1),
            (-1.0, 0.0),
        )
    } else if stands.cell.0 < gone.cell.0 {
        (
            (gone.least.0, gone.least.1),
            (gone.least.0, gone.most.1),
            (1.0, 0.0),
        )
    } else if stands.cell.1 > gone.cell.1 {
        (
            (gone.least.0, gone.most.1),
            (gone.most.0, gone.most.1),
            (0.0, -1.0),
        )
    } else {
        (
            (gone.most.0, gone.least.1),
            (gone.least.0, gone.least.1),
            (0.0, 1.0),
        )
    };
    let long_m = hypot(to.0 - from.0, to.1 - from.1).max(1e-6);
    let way = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
    let plan = |on_m: f64, out_m: f64| {
        (
            from.0 + way.0 * on_m + out.0 * out_m,
            from.1 + way.1 * on_m + out.1 * out_m,
        )
    };
    let at = |on_m: f64, up_m: f64, out_m: f64| {
        let (east, north) = out_of(wings.along, plan(on_m, out_m));
        wings.site.world(east, north, up_m)
    };
    let height_m = f64::from(building.height_m);
    let (room, floor) = (linear(INSIDE_WALL, 0.8), linear(FLOOR, 0.7));
    let frame = colors_of(building)[3];
    let mut rng =
        rng_of(building).fork(u64::from(gone.sections) << 32 | u64::from(stands.sections));
    for (start, end) in within(outline, from, to) {
        let count = ((end - start) / STRIP_M).ceil().max(1.0) as usize;
        let strip_m = (end - start) / count as f64;
        let top_m = |on_m: f64| {
            let on_m = on_m.clamp(start + 0.05, (end - 0.05).max(start + 0.05));
            // The roof is looked for a little way behind the side.
            let roof_m = over.top_m(out_of(wings.along, plan(on_m, -0.05)));
            let most_m = height_m + f64::from(building.roof_height_m);
            roof_m.map_or(height_m, |roof_m| roof_m.min(most_m))
        };
        let strips: Vec<Plan> = (0..count)
            .map(|strip| start + strip as f64 * strip_m)
            .map(|left| (left, left + strip_m))
            .collect();
        for strips in strips.chunks(COLUMN_EVERY) {
            let (Some((left, _)), Some((_, right))) = (strips.first(), strips.last()) else {
                continue;
            };
            let (left, right) = (*left, *right);
            // The rooms between two columns, one above the other, as far as they are under the
            // roof and none of them comes out behind.
            let behind = |on_m: f64| holds_point(outline, plan(on_m, -ROOM_DEEP_M - ROOM_IN_M));
            let is_deep = behind(left + ROOM_IN_M) && behind(right - ROOM_IN_M);
            let most_m = strips
                .iter()
                .flat_map(|(left, right)| [top_m(*left), top_m(*right)])
                .fold(height_m, f64::min);
            let mut floor_m = 0.0;
            while is_deep && most_m - SLAB_M - floor_m > LEAST_ROOM_M {
                let next_m = floor_m + STOREY_M;
                let ceiling_m = next_m.min(most_m) - SLAB_M;
                let light = rng.range(ROOM_WALLS.0, ROOM_WALLS.1) as f32;
                let paint = ROOM_COLORS.get(rng.index(ROOM_COLORS.len()));
                let paint = (paint.copied().unwrap_or(INSIDE_WALL), light);
                add_room(mesh, &at, (left, right, floor_m, ceiling_m), paint);
                // The end of the floor over it.
                let upper_m = next_m.min(most_m);
                mesh.quad(
                    [
                        at(left, ceiling_m, 0.0),
                        at(right, ceiling_m, 0.0),
                        at(right, upper_m, 0.0),
                        at(left, upper_m, 0.0),
                    ],
                    floor,
                );
                floor_m = upper_m;
            }
            let from_m = if floor_m > 0.0 { floor_m } else { -IN_GROUND_M };
            for (number, (left, right)) in strips.iter().copied().enumerate() {
                let (left_top, right_top) = (top_m(left), top_m(right));
                if left_top.max(right_top) > from_m + 0.01 {
                    mesh.quad(
                        [
                            at(left, from_m, 0.0),
                            at(right, from_m, 0.0),
                            at(right, right_top.max(from_m), 0.0),
                            at(left, left_top.max(from_m), 0.0),
                        ],
                        room,
                    );
                }
                if !sees {
                    continue;
                }
                if number == 0 {
                    let column = (left, left + COLUMN_M.0, 0.0, left_top - SLAB_M);
                    add_block(mesh, &at, column, COLUMN_M.1, false, frame);
                }
                let mut storey_m = STOREY_M;
                while storey_m < height_m.min(left_top) - 1.0 {
                    let out_m = rng.range(SLAB_OUT_M.0, SLAB_OUT_M.1);
                    let slab = (left, right, storey_m - SLAB_M, storey_m);
                    add_block(mesh, &at, slab, out_m, true, floor);
                    storey_m += STOREY_M;
                }
            }
        }
    }
}

/// Adds a room that a torn side has opened, from its left to its right end and from its floor
/// to its ceiling in metres: what is seen of it through the side that is gone. The last is
/// the colour of its walls and how bright they are.
fn add_room(
    mesh: &mut BuiltMesh,
    at: &dyn Fn(f64, f64, f64) -> DVec3,
    (left, right, floor_m, ceiling_m): (f64, f64, f64, f64),
    (color, light): ([u8; 3], f32),
) {
    let (left_in, right_in) = (left + ROOM_IN_M, right - ROOM_IN_M);
    let sides = [
        // The back of it, and the walls to its left and right.
        ([(left_in, ROOM_DEEP_M), (right_in, ROOM_DEEP_M)], 1.0_f32),
        ([(left_in, 0.0), (left_in, ROOM_DEEP_M)], 0.85),
        ([(right_in, ROOM_DEEP_M), (right_in, 0.0)], 0.75),
    ];
    for ([a, b], share) in sides {
        mesh.quad(
            [
                at(a.0, floor_m, -a.1),
                at(b.0, floor_m, -b.1),
                at(b.0, ceiling_m, -b.1),
                at(a.0, ceiling_m, -a.1),
            ],
            linear(color, light * share),
        );
    }
    mesh.quad(
        [
            at(left, floor_m, 0.0),
            at(right, floor_m, 0.0),
            at(right, floor_m, -ROOM_DEEP_M),
            at(left, floor_m, -ROOM_DEEP_M),
        ],
        linear(FLOOR, ROOM_FLOOR),
    );
    mesh.quad(
        [
            at(left, ceiling_m, -ROOM_DEEP_M),
            at(right, ceiling_m, -ROOM_DEEP_M),
            at(right, ceiling_m, 0.0),
            at(left, ceiling_m, 0.0),
        ],
        linear(INSIDE_WALL, ROOM_CEILING),
    );
}

/// Adds the heap that the wings that are down left, one for all of them.
fn add_wing_heap(
    mesh: &mut BuiltMesh,
    building: &Building,
    (wings, down): (&Wings, u32),
    outline: &[Plan],
    sees: bool,
) {
    let height_m = f64::from(building.height_m);
    let (top_m, spills_m) = (heap_top_m(height_m), spills_m(height_m));
    let stored = local_corners(building, &wings.site);
    let is_down = |at: Plan, by_m: f64| wings.those(down).any(|wing| wing.holds(at, by_m));
    let high_m = |at: Plan| {
        let far_m = from_outline_m(outline, at);
        let is_in = holds_point(outline, at);
        let in_m = match is_in {
            true if is_down(at, HEAP_UNDER_M) => far_m + spills_m,
            false if is_down(at, spills_m) => spills_m - far_m,
            _ => return None,
        };
        rises_m(in_m, top_m)
    };
    let at = |along_m: f64, aside_m: f64, up_m: f64| {
        let plan = out_of(wings.along, (along_m, aside_m));
        let ground_m = ground_at_m(building, &stored, plan);
        wings.site.world(plan.0, plan.1, ground_m + up_m)
    };
    let corners: Vec<Plan> = wings
        .those(down)
        .flat_map(|wing| [wing.least, wing.most])
        .collect();
    let Some((least, most)) = extent(&corners) else {
        return;
    };
    let around = (
        (least.0 - spills_m - 1.0, least.1 - spills_m - 1.0),
        (most.0 + spills_m + 1.0, most.1 + spills_m + 1.0),
    );
    let colors = colors_of(building);
    let mut rng = rng_of(building).fork(HEAP_SALT ^ u64::from(down));
    add_heap(mesh, &at, around, &high_m, &colors, &mut rng);
    if sees {
        let area_m2 = wings.those(down).map(|wing| wings.floor_m2(wing)).sum();
        add_strewn(mesh, &at, around, &high_m, (&colors, area_m2), &mut rng);
    }
}

/// Takes what hung on the wings that are down out of `mesh`, from the index `from_index` on.
pub(crate) fn clear_wings(
    mesh: &mut BuiltMesh,
    from_index: usize,
    building: &Building,
    lost_walls: u64,
) {
    if let Some((wings, down)) = wings_down(building, lost_walls) {
        for wing in wings.those(down) {
            cut_out(mesh, from_index, &wings.sides(wing, mesh.center));
        }
    }
}

/// A part of a building on its way down.
#[derive(Debug, Clone, PartialEq)]
pub struct ComingDown {
    /// What it looks like, whole.
    pub mesh: BuiltMesh,
    /// The middle of its foot, in Earth-centred metres.
    pub foot: DVec3,
    /// How high it is, in metres.
    pub height_m: f64,
    /// The way it leans as it falls, one metre long, in the world's axes. None when it goes
    /// straight down.
    pub leans: DVec3,
}

/// What of a building of a tile comes down when its record changes from `was` to `now`: the
/// wings that are down only now, or the whole of what stood.
pub fn coming_down(tile: &BuiltTile, index: u32, was: u64, now: u64) -> Vec<ComingDown> {
    let Some(building) = tile.buildings.get(index as usize) else {
        return Vec::new();
    };
    let has_come = is_fallen(now) && !is_fallen(was);
    if !has_come && (now as u32 & !was as u32) == 0 {
        return Vec::new();
    }
    let wings = wings_of(building);
    let before = wings.as_ref().map_or(0, |wings| wings.down(was));
    let gone = match &wings {
        Some(wings) if has_come => ((1 << wings.all.len()) - 1) & !before,
        Some(wings) if !is_fallen(now) => wings.down(now) & !before,
        _ => 0,
    };
    if gone == 0 && !(has_come && wings.is_none()) {
        return Vec::new();
    }
    let whole = building_mesh(tile, index, was);
    let part = |mesh: BuiltMesh, at: GeoPoint, leans: Plan| {
        let base = Geodetic::from_degrees(
            at.latitude_deg,
            at.longitude_deg,
            f64::from(building.base_m),
        );
        let frame = LocalFrame::at(base);
        ComingDown {
            mesh,
            foot: frame.origin,
            height_m: f64::from(building.height_m + building.roof_height_m),
            leans: frame.direction_to_world(DVec3::new(leans.0, 0.0, -leans.1)),
        }
    };
    match wings {
        Some(wings) => wings
            .those(gone)
            .map(|wing| {
                let mut mesh = whole.clone();
                keep_within(&mut mesh, &wings.sides(wing, whole.center));
                part(mesh, wings.middle(wing), wings.outward(wing))
            })
            .filter(|part| !part.mesh.is_empty())
            .collect(),
        None => {
            let count = building.footprint.len().max(1) as f64;
            let sum = building.footprint.iter().fold((0.0, 0.0), |sum, at| {
                (sum.0 + at.longitude_deg, sum.1 + at.latitude_deg)
            });
            let middle = GeoPoint::new(sum.0 / count, sum.1 / count);
            vec![part(whole, middle, (0.0, 0.0))]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::buildings_solid;
    use crate::ruin::tests::{block, site, top_m};
    use crate::ruin::{FALLEN, clear_ruins, sections_in_bays};

    /// A tile with a block of offices, 60 by 30 metres and 40 high.
    fn offices() -> BuiltTile {
        block(60.0, 30.0, 40.0, Roof::Flat)
    }

    /// The record of a building whose wing at a place, in metres from its first corner, is down,
    /// and which one it is.
    fn without(tile: &BuiltTile, at: Plan) -> (u64, usize) {
        let wings = wings_of(&tile.buildings[0]).unwrap();
        let is_there = |wing: &&Wing| wing.holds(into(wings.along, at), 0.0);
        let number = wings.all().iter().position(|it| is_there(&it)).unwrap();
        (u64::from(wings.all()[number].sections), number)
    }

    #[test]
    fn a_large_building_has_wings_that_share_its_walls_and_a_house_has_none() {
        let tile = offices();
        let wings = wings_of(&tile.buildings[0]).unwrap();
        assert!(
            (4..=8).contains(&wings.all().len()),
            "{}",
            wings.all().len()
        );
        let shared = wings.all().iter().fold(0_u32, |all, wing| {
            assert_eq!(all & wing.sections, 0);
            assert!(wing.sections.count_ones() >= LEAST_SECTIONS);
            all | wing.sections
        });
        assert_eq!(shared, u32::MAX);
        for wing in wings.all() {
            assert!(wings.beside(wing).count_ones() >= 1);
        }
        assert!(wings_of(&block(12.0, 9.0, 6.0, Roof::Hipped).buildings[0]).is_none());
        assert!(wings_of(&block(60.0, 30.0, 40.0, Roof::Deck).buildings[0]).is_none());
        // A slender tower falls as one.
        assert!(wings_of(&block(12.0, 12.0, 40.0, Roof::Flat).buildings[0]).is_none());
    }

    #[test]
    fn a_wing_that_is_down_is_a_heap_and_the_others_stand() {
        let tile = offices();
        let (lost, number) = without(&tile, (4.0, 4.0));
        let torn = buildings_solid(&tile, &|_| lost);
        let heap_m = top_m(&tile, &torn, (6.0, 6.0));
        assert!((0.5..8.0).contains(&heap_m), "{heap_m}");
        for at in [(56.0, 4.0), (56.0, 26.0), (4.0, 26.0)] {
            let there_m = top_m(&tile, &torn, at);
            assert!((there_m - 40.0).abs() < 0.1, "{at:?}: {there_m}");
        }
        // The street before it is clear a little way off.
        assert!(top_m(&tile, &torn, (6.0, -5.0)) < 0.1);
        let building = &tile.buildings[0];
        assert_eq!(sections_in_bays(building, lost), lost);
        assert!(has_wings_down(building, lost));
        // With a section still standing the wing does too.
        let held = lost & (lost - 1);
        assert!(!has_wings_down(building, held));
        let wings = wings_of(building).unwrap();
        assert_eq!(wings.down(lost), 1 << number);
        let middle = wings.middle(&wings.all()[number]);
        assert!(is_down_at(building, lost, middle, 0.0));
        assert!(!is_down_at(building, held, middle, 0.0));
        assert!(!is_down_at(
            building,
            lost,
            wings.middle(&wings.all()[(number + 1) % 4]),
            0.0
        ));
    }

    #[test]
    fn what_stands_is_as_large_as_what_does_not_leaves() {
        let tile = offices();
        let building = &tile.buildings[0];
        let floor_m2 = |parts: &[Building]| parts.iter().map(crate::footprint_m2).sum::<f64>();
        let whole_m2 = floor_m2(&standing_parts(building, 0));
        let (lost, number) = without(&tile, (4.0, 4.0));
        let wings = wings_of(building).unwrap();
        let gone_m2 = wings.floor_m2(&wings.all()[number]);
        let parts = standing_parts(building, lost);
        assert_eq!(parts.len(), wings.all().len() - 1);
        assert!((floor_m2(&parts) + gone_m2 - whole_m2).abs() < 2.0);
        assert!(standing_parts(building, 1 << FALLEN).is_empty());
    }

    #[test]
    fn what_comes_down_is_what_stood_there() {
        let tile = offices();
        let (lost, _) = without(&tile, (4.0, 4.0));
        let parts = coming_down(&tile, 0, lost & (lost - 1), lost);
        assert_eq!(parts.len(), 1);
        assert!(parts[0].height_m >= 40.0 && !parts[0].mesh.is_empty());
        assert!((top_m(&tile, &parts[0].mesh, (6.0, 6.0)) - 40.0).abs() < 0.2);
        assert!(top_m(&tile, &parts[0].mesh, (50.0, 20.0)) < 0.1);
        // It leans out over the corner of the street.
        let up = (parts[0].foot).normalize_or(DVec3::Y);
        assert!(parts[0].leans.length() > 0.99 && parts[0].leans.dot(up).abs() < 0.02);
        // Nothing comes down that is down already, or for a single hole.
        assert!(coming_down(&tile, 0, lost, lost).is_empty());
        assert!(coming_down(&tile, 0, 0, 1).is_empty());
        // The rest falls when all of it does.
        let wings = wings_of(&tile.buildings[0]).unwrap().all().len();
        assert_eq!(coming_down(&tile, 0, lost, 1 << FALLEN).len(), wings - 1);
        let house = block(12.0, 9.0, 6.0, Roof::Hipped);
        assert_eq!(coming_down(&house, 0, 0b111, 1 << FALLEN).len(), 1);
    }

    #[test]
    fn the_open_side_ends_where_the_building_does() {
        // A corner is cut out of the outline, so the line between two wings leaves it.
        let outline = [
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 4.0),
            (6.0, 4.0),
            (6.0, 10.0),
            (0.0, 10.0),
        ];
        let spans = within(&outline, (8.0, -2.0), (8.0, 12.0));
        assert_eq!(spans.len(), 1);
        assert!((spans[0].0 - 2.0).abs() < 1e-6 && (spans[0].1 - 6.0).abs() < 1e-6);
        assert!(within(&outline, (12.0, 0.0), (12.0, 9.0)).is_empty());
    }

    #[test]
    fn signs_go_with_their_wing() {
        let tile = offices();
        let (lost, _) = without(&tile, (4.0, 4.0));
        let at = site(&tile);
        let mut mesh = BuiltMesh::new(&tile);
        for east in [5.0, 50.0] {
            let corner = |right: f64, up: f64| at.world(east + right, -0.2, up);
            mesh.quad(
                [
                    corner(0.0, 3.0),
                    corner(1.0, 3.0),
                    corner(1.0, 4.0),
                    corner(0.0, 4.0),
                ],
                [1.0; 4],
            );
        }
        clear_ruins(&mut mesh, 0, &tile, &|_| lost);
        assert_eq!(mesh.triangle_count(), 2);
    }

    #[test]
    fn higher_buildings_leave_higher_heaps() {
        let mut last_m = 0.0;
        for height_m in [4.0, 10.0, 13.0, 40.0, 90.0, 300.0] {
            let top_m = heap_top_m(height_m);
            assert!(
                top_m >= last_m && top_m < height_m * 0.3,
                "{height_m}: {top_m}"
            );
            last_m = top_m;
        }
        assert!(spills_m(6.0) < spills_m(40.0) && spills_m(300.0) <= 3.0);
    }
}
