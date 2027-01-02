//! The fronts of shops: a wide window on each side of the door, with an
//! awning over them.

use crate::facade::{Front as FacadeFront, WallWindows, clear_pane_uv};
use crate::glass::Walls;
use crate::letting::Stage;
use crate::mesh::{
    BuiltMesh, DoorInWall, Hole, SHOP_GLASS, Site, door_in_wall, is_knocked_in, linear,
    local_corners, tone_of,
};
use crate::tile::{Building, BuiltTile, Place};
use ow_math::polygon::signed_area_m2;
use ow_math::{DVec3, SeededRng};
use std::collections::BTreeSet;

/// The widest a shop window is, and the narrowest worth having, in metres.
const WIDTH_M: (f64, f64) = (2.6, 0.7);
/// How far a window is from the door and from the end of the wall, in
/// metres.
const FROM_DOOR_M: f64 = 0.25;
const FROM_CORNER_M: f64 = 0.3;
/// How high above the floor a window begins and ends, in metres.
pub(crate) const HEIGHT_M: (f64, f64) = (0.45, 2.35);
/// How wide the frame round a window is, in metres.
pub(crate) const FRAME_M: f64 = 0.08;
/// How far the plain wall around a front stands out from the wall behind
/// it, which has windows, in metres.
const PLAIN_OUT_M: f64 = 0.02;
/// How far the frame and the glass stand out from the wall, in metres.
pub(crate) const OUT_M: (f64, f64) = (0.04, 0.06);
/// How high above the floor an awning hangs from the wall and how high its
/// outer edge is, how far out that is, and how deep the cloth along it
/// hangs, in metres.
pub(crate) const AWNING_M: (f64, f64, f64, f64) = (3.05, 2.6, 1.1, 0.34);
/// A building lower than this above the floor has no room for one, in metres.
const LOWEST_M: f64 = 3.2;
/// The splinters left in the frame of a broken window: the two places each
/// stands on and its point, as shares of the window from its lower left.
pub(crate) const SPLINTERS: [[(f64, f64); 3]; 7] = [
    [(0.0, 0.0), (0.22, 0.0), (0.0, 0.42)],
    [(0.22, 0.0), (0.4, 0.0), (0.3, 0.13)],
    [(0.55, 0.0), (0.78, 0.0), (0.7, 0.2)],
    [(0.8, 0.0), (1.0, 0.0), (1.0, 0.3)],
    [(1.0, 0.72), (1.0, 1.0), (0.8, 1.0)],
    [(0.62, 1.0), (0.42, 1.0), (0.5, 0.8)],
    [(0.0, 1.0), (0.0, 0.68), (0.14, 1.0)],
];
/// The frames, as sRGB.
pub(crate) const FRAME_COLOR: [u8; 3] = [52, 50, 48];
/// The cloths of awnings, as sRGB.
const CLOTHS: [[u8; 3]; 6] = [
    [150, 44, 40],
    [38, 84, 66],
    [36, 62, 110],
    [196, 150, 62],
    [92, 48, 74],
    [208, 200, 184],
];

/// The paints of the boards round the front of a shop in a wall of brick, boards or shingles, as
/// sRGB.
const TIMBERS: [[u8; 3]; 6] = [
    [44, 62, 54],
    [40, 50, 70],
    [64, 60, 56],
    [96, 44, 40],
    [124, 116, 98],
    [58, 46, 40],
];
/// The panels in those boards: how far each stays from the edges of its board, and how far up
/// the two beside a window begin and end, in metres.
const PANEL_IN_M: f64 = 0.1;
const PANELS_UP_M: [(f64, f64); 2] = [(0.1, 0.8), (0.92, 2.35)];
/// How far they stand out from the wall, in metres, how narrow one still is, and how bright one
/// is of the boards round it.
const PANEL_OUT_M: f64 = 0.03;
const PANEL_LEAST_M: f64 = 0.15;
const PANEL_BRIGHT: f32 = 0.72;

/// The cloth over a shop that nobody has, as sRGB.
const FADED: [u8; 3] = [150, 146, 136];

/// A wall seen from outside: places on it are metres to the right of the
/// door's middle, metres above the floor and metres out from the wall.
pub(crate) struct Front<'a> {
    site: &'a Site,
    pub(crate) middle: (f64, f64),
    right: (f64, f64),
    pub(crate) out: (f64, f64),
    pub(crate) floor_m: f64,
}

impl<'a> Front<'a> {
    /// A wall of a room as whoever is in it sees it: the middle of a stretch
    /// of it, one metre to the right along it and one metre into the room, in
    /// metres east and north, with its floor's height.
    pub(crate) fn within(
        site: &'a Site,
        middle: (f64, f64),
        (right, out): ((f64, f64), (f64, f64)),
        floor_m: f64,
    ) -> Self {
        Self {
            site,
            middle,
            right,
            out,
            floor_m,
        }
    }

    pub(crate) fn at(&self, right_m: f64, up_m: f64, out_m: f64) -> DVec3 {
        self.site.world(
            self.middle.0 + self.right.0 * right_m + self.out.0 * out_m,
            self.middle.1 + self.right.1 * right_m + self.out.1 * out_m,
            self.floor_m + up_m,
        )
    }

    /// An upright piece from one place to another to its right and above.
    fn upright(&self, from: (f64, f64), to: (f64, f64), out_m: f64) -> [DVec3; 4] {
        [
            self.at(from.0, from.1, out_m),
            self.at(to.0, from.1, out_m),
            self.at(to.0, to.1, out_m),
            self.at(from.0, to.1, out_m),
        ]
    }
}

/// How a shop's front is laid out on its wall, in metres to the right of the
/// door's middle as seen from outside.
pub(crate) struct Layout {
    door: DoorInWall,
    edge: u16,
    /// One metre to the right, along the wall: 1 as its corners run, -1
    /// against them.
    sign: f64,
    floor_m: f64,
    /// How far the wall goes to the left and to the right of the door, and how
    /// far it is to half way to the next door.
    ends_m: [f64; 2],
    next_m: f64,
    /// Where the windows to the left and to the right begin and end.
    pub(crate) windows: [Option<(f64, f64)>; 2],
}

impl Layout {
    /// How far to the left and to the right of the door's middle the front
    /// goes, in metres.
    pub(crate) fn reach_m(&self) -> [f64; 2] {
        self.windows.map(|window| {
            window.map_or(self.door.width * 0.5, |(from, to)| from.abs().max(to.abs()))
        })
    }
}

/// The fronts of the shops in a building, at `places`, with the number of the
/// place each is of. Whatever knocks a wall in takes the shop windows in it
/// too: `lost_walls` names the sections that are, one bit each.
pub(crate) fn layouts(
    building: &Building,
    places: &[&Place],
    lost_walls: u64,
    lowest_m: f64,
) -> Vec<(usize, Layout)> {
    let Some(first) = building.footprint.first().copied() else {
        return Vec::new();
    };
    if building.footprint.len() < 3 {
        return Vec::new();
    }
    let base = f64::from(building.base_m);
    let corners = local_corners(building, &Site::at(first, base));
    // Outside is to the right of a wall when the corners run
    // counter-clockwise seen from above. Whoever stands there and looks at
    // the wall then sees it run from left to right.
    let sign = if signed_area_m2(&corners) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let doors: Vec<(usize, &Place, DoorInWall)> = places
        .iter()
        .enumerate()
        .filter_map(|(index, place)| Some((index, *place, door_in_wall(&corners, place)?)))
        .collect();
    let wall_height = f64::from(building.height_m);
    let mut found = Vec::new();
    for (index, place, door) in &doors {
        let floor_m = f64::from(place.floor_m) - base;
        if wall_height - floor_m.max(0.0) < lowest_m
            || is_knocked_in(&corners, wall_height, usize::from(place.edge), lost_walls)
        {
            continue;
        }
        // Half way to the next door is the next shop's.
        let next_m = doors
            .iter()
            .filter(|(other, at, _)| other != index && at.edge == place.edge)
            .map(|(_, _, other)| (other.middle - door.middle).abs() * 0.5)
            .fold(f64::INFINITY, f64::min);
        let (before, after) = (door.middle, door.length - door.middle);
        let ends_m = if sign > 0.0 {
            [before, after]
        } else {
            [after, before]
        };
        let inner = door.width * 0.5 + FROM_DOOR_M;
        let outer = ends_m.map(|end_m| {
            let outer = (end_m.min(next_m) - FROM_CORNER_M).min(inner + WIDTH_M.0);
            (outer - inner >= WIDTH_M.1).then_some(outer)
        });
        found.push((
            *index,
            Layout {
                door: *door,
                edge: place.edge,
                sign,
                floor_m,
                ends_m,
                next_m,
                windows: [
                    outer[0].map(|outer| (-outer, -inner)),
                    outer[1].map(|outer| (inner, outer)),
                ],
            },
        ));
    }
    found
}

impl Layout {
    pub(crate) fn front<'a>(&self, site: &'a Site) -> Front<'a> {
        let (door, sign) = (&self.door, self.sign);
        Front {
            site,
            middle: (
                door.from.0 + door.along.0 * door.middle,
                door.from.1 + door.along.1 * door.middle,
            ),
            right: (door.along.0 * sign, door.along.1 * sign),
            out: (door.along.1 * sign, -door.along.0 * sign),
            floor_m: self.floor_m,
        }
    }
}

/// Whether the glass of a window of a building's shop is broken: the first is
/// to the left of the door as seen from outside, the second to the right.
pub(crate) fn is_broken(lost_walls: u64, window: usize) -> bool {
    lost_walls >> (SHOP_GLASS + window as u32) & 1 != 0
}

/// The holes that broken shop windows leave in the walls of a building, each
/// with the number of its wall as its corners are stored, measured along that
/// wall as it runs once they are counter-clockwise.
pub(crate) fn broken_windows(
    building: &Building,
    places: &[&Place],
    lost_walls: u64,
) -> Vec<(u16, Hole)> {
    if lost_walls >> SHOP_GLASS == 0 {
        return Vec::new();
    }
    let fronts = layouts(building, places, lost_walls, LOWEST_M);
    let Some((_, front)) = fronts.iter().find(|(index, _)| *index == 0) else {
        return Vec::new();
    };
    // Along the wall as it runs counter-clockwise, which is from left to right.
    let left_m = front.ends_m[0];
    front
        .windows
        .iter()
        .enumerate()
        .filter(|(window, _)| is_broken(lost_walls, *window))
        .filter_map(|(_, window)| *window)
        .map(|(from, to)| {
            let hole = (
                left_m + from + FRAME_M,
                left_m + to - FRAME_M,
                front.floor_m + HEIGHT_M.0 + FRAME_M,
                front.floor_m + HEIGHT_M.1 - FRAME_M,
            );
            (front.edge, hole)
        })
        .collect()
}

/// A window of a shop that something can break.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShopWindow {
    /// The number of its building in its tile.
    pub building: u32,
    /// The section of the building's record that says it is broken.
    pub section: u32,
    /// The middle of its glass, in Earth-centred metres.
    pub middle: DVec3,
    /// From there to the glass's right end, and to its top, in metres.
    pub right: DVec3,
    /// See `right`.
    pub up: DVec3,
}

/// Gives `take` each building of a tile that has shops, with its site and how
/// the fronts of its shops, by the numbers of their places among the building's,
/// are laid out with what `lost_walls` names knocked in.
pub(crate) fn each_front(
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    take: impl FnMut(u32, &Site, &[&Place], &[(usize, Layout)]),
) {
    each_front_over(LOWEST_M, tile, lost_walls, take);
}

/// The same with the fronts in walls that are at least `lowest_m` metres high over the floor.
pub(crate) fn each_front_over(
    lowest_m: f64,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
    mut take: impl FnMut(u32, &Site, &[&Place], &[(usize, Layout)]),
) {
    let mut seen = BTreeSet::new();
    for place in tile.places.iter().filter(|place| place.is_shop()) {
        let Some(building) = tile.buildings.get(place.building as usize) else {
            continue;
        };
        if !seen.insert(place.building) {
            continue;
        }
        let Some(first) = building.footprint.first().copied() else {
            continue;
        };
        let places: Vec<&Place> = tile
            .places
            .iter()
            .filter(|other| other.building == place.building && other.is_shop())
            .collect();
        let site = Site::at(first, f64::from(building.base_m));
        let lost = lost_walls(place.building);
        take(
            place.building,
            &site,
            &places,
            &layouts(building, &places, lost, lowest_m),
        );
    }
}

/// The shop windows in a tile. Only the first shop of a building has any that
/// break.
pub fn shop_windows(tile: &BuiltTile) -> Vec<ShopWindow> {
    let mut found = Vec::new();
    each_front(tile, &|_| 0, |building, site, _, fronts| {
        for (_, layout) in fronts.iter().filter(|(index, _)| *index == 0) {
            let front = layout.front(site);
            for (section, window) in (SHOP_GLASS..).zip(layout.windows) {
                let Some((from, to)) = window else {
                    continue;
                };
                let at = |right: f64, up: f64| front.at(right, up, OUT_M.1);
                let (across, high) = (
                    f64::midpoint(from, to),
                    f64::midpoint(HEIGHT_M.0, HEIGHT_M.1),
                );
                let middle = at(across, high);
                found.push(ShopWindow {
                    building,
                    section,
                    middle,
                    right: at(to - FRAME_M, high) - middle,
                    up: at(across, HEIGHT_M.1 - FRAME_M) - middle,
                });
            }
        }
    });
    found
}

/// The room an awning takes up over the pavement: a box from the wall to its
/// outer edge and from the foot of its cloth to where it hangs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Awning {
    /// The middle of the box, in Earth-centred metres.
    pub middle: DVec3,
    /// From there to the middle of its right end, of its top and of its outer
    /// side, in metres.
    pub half: [DVec3; 3],
}

impl Awning {
    /// How far along the way from one place to another, 0 to 1, the box is
    /// first met, or `None` when the way misses it. Places are in
    /// Earth-centred metres.
    pub fn met(&self, from: DVec3, to: DVec3) -> Option<f64> {
        let (start, way) = (from - self.middle, to - from);
        let (mut enters, mut leaves) = (0.0_f64, 1.0_f64);
        for half in self.half {
            let reach = half.length_squared();
            let (at, goes) = (start.dot(half), way.dot(half));
            if goes == 0.0 {
                if at.abs() > reach {
                    return None;
                }
                continue;
            }
            let (one, other) = ((-reach - at) / goes, (reach - at) / goes);
            enters = enters.max(one.min(other));
            leaves = leaves.min(one.max(other));
        }
        (enters <= leaves).then_some(enters)
    }
}

/// The awnings over the shops of a tile.
pub fn shop_awnings(tile: &BuiltTile) -> Vec<Awning> {
    let mut found = Vec::new();
    each_front(tile, &|_| 0, |_, site, _, fronts| {
        for (_, layout) in fronts {
            let front = layout.front(site);
            let (high, low, out, hangs) = AWNING_M;
            let [left, right] = layout.reach_m();
            let half = |least: f64, most: f64| f64::midpoint(least, most);
            let (across, up) = (half(-left, right), half(low - hangs, high));
            let middle = front.at(across, up, out * 0.5);
            found.push(Awning {
                middle,
                half: [
                    front.at(right, up, out * 0.5) - middle,
                    front.at(across, high, out * 0.5) - middle,
                    front.at(across, up, out) - middle,
                ],
            });
        }
    });
    found
}

/// The colour of the cloth of a shop's awning, as sRGB.
pub(crate) fn cloth_of(place: &Place) -> [u8; 3] {
    if place.letting.stage == Stage::Vacant {
        return FADED;
    }
    let cloth = SeededRng::new(u64::from(place.seed)).index(CLOTHS.len());
    CLOTHS.get(cloth).copied().unwrap_or(FRAME_COLOR)
}

/// Adds the fronts of the shops in a building, at `places`, less what
/// `lost_walls` names: walls that are knocked in, and glass.
pub(crate) fn add_shopfronts(
    mesh: &mut BuiltMesh,
    building: &Building,
    places: &[&Place],
    lost_walls: u64,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let site = Site::at(first, f64::from(building.base_m));
    let wall_height = f64::from(building.height_m);
    // On bricks or boards a patch of the wall's colour would look like a hole in them, so a
    // front there has boards of its own, as such shops do.
    let corners = local_corners(building, &site);
    let walls = Walls::of(building, &corners, false, true).front();
    let timber = matches!(
        walls,
        FacadeFront::Brick | FacadeFront::Boards | FacadeFront::Shingled
    )
    .then_some(&TIMBERS);
    for (index, layout) in layouts(building, places, lost_walls, LOWEST_M) {
        let (door, floor_m) = (&layout.door, layout.floor_m);
        let front = layout.front(&site);
        // Plain wall over the windows the wall would have there, to the ends
        // of the bays the front reaches into.
        let timber = timber.map(|own| {
            let seed = places.get(index).map_or(0, |place| u64::from(place.seed));
            // Another number than the one that says which cloth hangs over it.
            let paint = SeededRng::new(seed ^ 0x7151).index(own.len());
            own.get(paint).copied().unwrap_or(FRAME_COLOR)
        });
        let plain = timber.map_or_else(
            || linear(building.wall_color, tone_of(first)),
            |paint| linear(paint, 1.0),
        );
        let (bay_m, storey_m) =
            WallWindows::on(FacadeFront::Stucco, door.length, (0.0, wall_height), 0.0, 0)
                .map_or((1.0, 0.0), |w| w.cell_m());
        let plain_top_m = (AWNING_M.0).max(storey_m - floor_m);
        let reach = layout.reach_m();
        for (side, window) in layout.windows.into_iter().enumerate() {
            let Some((from, to)) = window else {
                continue;
            };
            let outer = reach[side];
            // From this side's end of the wall, a whole number of bays.
            let end_m = layout.ends_m[side];
            let bays = ((end_m - outer) / bay_m).max(0.0).floor();
            let plain_m = (end_m - bays * bay_m).min(layout.next_m);
            let edges = if side == 0 {
                (-plain_m, -door.width * 0.5)
            } else {
                (door.width * 0.5, plain_m)
            };
            let whole = ((edges.0, 0.0), (edges.1, plain_top_m));
            let frame = ((from, HEIGHT_M.0), (to, HEIGHT_M.1));
            let glass = (
                (from + FRAME_M, HEIGHT_M.0 + FRAME_M),
                (to - FRAME_M, HEIGHT_M.1 - FRAME_M),
            );
            let dark = linear(FRAME_COLOR, 1.0);
            if let Some(paint) = timber {
                let beside = if side == 0 {
                    (edges.0, from)
                } else {
                    (to, edges.1)
                };
                let low = (PANELS_UP_M[0].0, HEIGHT_M.0 - PANEL_IN_M);
                let panels = PANELS_UP_M.map(|up| (beside, up));
                for (across, up) in panels.into_iter().chain([((from, to), low)]) {
                    let (left, right) = (across.0 + PANEL_IN_M, across.1 - PANEL_IN_M);
                    if right - left > PANEL_LEAST_M {
                        let panel = front.upright((left, up.0), (right, up.1), PANEL_OUT_M);
                        mesh.wall_quad(panel, None, linear(paint, PANEL_BRIGHT));
                    }
                }
            }
            if index == 0 && is_broken(lost_walls, side) {
                for (low, high) in around(whole, glass) {
                    mesh.wall_quad(front.upright(low, high, PLAIN_OUT_M), None, plain);
                }
                for (low, high) in around(frame, glass) {
                    mesh.wall_quad(front.upright(low, high, OUT_M.0), None, dark);
                }
                add_splinters(mesh, &front, glass);
                continue;
            }
            mesh.wall_quad(front.upright(whole.0, whole.1, PLAIN_OUT_M), None, plain);
            mesh.wall_quad(front.upright(frame.0, frame.1, OUT_M.0), None, dark);
            mesh.wall_quad(
                front.upright(glass.0, glass.1, OUT_M.1),
                Some(clear_pane_uv()),
                [1.0; 4],
            );
        }
        let cloth = places
            .get(index)
            .map_or(FRAME_COLOR, |place| cloth_of(place));
        let color = linear(cloth, 1.0);
        add_awning(mesh, &front, (-reach[0], reach[1]), color);
    }
}

/// A rectangle on a wall: its lower left and upper right corners.
type Rect = ((f64, f64), (f64, f64));

/// What is left of a rectangle round a hole in it: below, above and to either
/// side.
fn around(whole: Rect, hole: Rect) -> [Rect; 4] {
    let ((left, low), (right, high)) = whole;
    let ((from, foot), (to, top)) = hole;
    [
        ((left, low), (right, foot)),
        ((left, top), (right, high)),
        ((left, foot), (from, top)),
        ((to, foot), (right, top)),
    ]
}

/// Adds the splinters that broken glass leaves in its frame.
fn add_splinters(mesh: &mut BuiltMesh, front: &Front<'_>, ((left, low), (right, high)): Rect) {
    let uv = clear_pane_uv();
    let (wide, tall) = (right - left, high - low);
    // Each stands on the frame from one place to another and ends in a point,
    // all as shares of the pane, anticlockwise.
    for [a, b, c] in SPLINTERS {
        let at = |(x, y): (f64, f64)| front.at(left + wide * x, low + tall * y, OUT_M.0);
        for corners in [[a, b, c, c], [c, b, a, a]] {
            mesh.wall_quad(corners.map(at), Some(uv), [1.0; 4]);
        }
    }
}

fn add_awning(mesh: &mut BuiltMesh, front: &Front<'_>, (from, to): (f64, f64), color: [f32; 4]) {
    let (high, low, out, hangs) = AWNING_M;
    let top = [
        front.at(from, low, out),
        front.at(to, low, out),
        front.at(to, high, OUT_M.0),
        front.at(from, high, OUT_M.0),
    ];
    let [a, b, c, d] = top;
    mesh.wall_quad([a, b, c, d], None, color);
    mesh.wall_quad([d, c, b, a], None, color);
    let cloth = front.upright((from, low - hangs), (to, low), out);
    let [a, b, c, d] = cloth;
    mesh.wall_quad([a, b, c, d], None, color);
    mesh.wall_quad([b, a, d, c], None, color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{BARE_WALL_UV, buildings_mesh, buildings_mesh_as};
    use ow_geo::Geodetic;
    use ow_math::Vec3;

    #[test]
    fn a_shop_has_windows_beside_its_door_and_an_awning_over_the_pavement() {
        let mut tile = sample();
        let whole = buildings_mesh(&tile).triangle_count();
        let knocked = buildings_mesh_as(&tile, &|_| 1);
        assert!(knocked.uvs.iter().all(|uv| *uv != clear_pane_uv()[0]));
        let mut fronts = BuiltMesh::new(&tile);
        let places: Vec<&Place> = tile.places.iter().collect();
        add_shopfronts(&mut fronts, &tile.buildings[0], &places, 0);
        // Plain wall, frame and glass on each side, and the awning's four pieces.
        assert!(whole > fronts.triangle_count());
        assert_eq!(fronts.triangle_count(), (2 * 3 + 4) * 2);
        assert_eq!(fronts.uvs.len(), fronts.positions.len());
        let panes = fronts.uvs.iter().filter(|uv| **uv != BARE_WALL_UV).count();
        assert_eq!(panes, 2 * 4);
        for position in &fronts.positions {
            let at = Geodetic::from_ecef(fronts.center + Vec3::from_array(*position).as_dvec3());
            let north_m = (at.latitude_rad.to_degrees() - 34.0086) * 110_900.0;
            // The door is in the south wall, so all of it is south of that.
            assert!((-1.2..0.0).contains(&north_m), "{north_m}");
            assert!((12.4..15.8).contains(&at.height_m), "{}", at.height_m);
        }
        // The windows face whoever stands in the street.
        let glass = fronts
            .uvs
            .iter()
            .position(|uv| *uv != BARE_WALL_UV)
            .unwrap();
        let normal = Vec3::from_array(fronts.normals[glass]).as_dvec3();
        let here = fronts.center + Vec3::from_array(fronts.positions[glass]).as_dvec3();
        let ahead = Geodetic::from_ecef(here + normal);
        assert!(ahead.latitude_rad < Geodetic::from_ecef(here).latitude_rad);
        // The other way round, the same.
        tile.buildings[0].footprint.reverse();
        tile.places[0].edge = 2;
        let mut turned = BuiltMesh::new(&tile);
        let places: Vec<&Place> = tile.places.iter().collect();
        add_shopfronts(&mut turned, &tile.buildings[0], &places, 0);
        assert_eq!(turned.triangle_count(), fronts.triangle_count());
        let normal = Vec3::from_array(turned.normals[glass]).as_dvec3();
        let here = turned.center + Vec3::from_array(turned.positions[glass]).as_dvec3();
        let ahead = Geodetic::from_ecef(here + normal);
        assert!(ahead.latitude_rad < Geodetic::from_ecef(here).latitude_rad);
    }

    #[test]
    fn a_shop_in_a_wall_of_shingles_has_boards_round_its_windows() {
        let mut tile = sample();
        let walls_of = |tile: &BuiltTile| {
            let mut mesh = BuiltMesh::new(tile);
            let places: Vec<&Place> = tile.places.iter().collect();
            add_shopfronts(&mut mesh, &tile.buildings[0], &places, 0);
            let first = tile.buildings[0].footprint[0];
            let plain = linear(tile.buildings[0].wall_color, tone_of(first));
            let bare = mesh.colors.iter().filter(|color| **color == plain);
            (bare.count(), mesh.triangle_count())
        };
        let (bare, plain_count) = walls_of(&tile);
        assert!(bare > 0);
        tile.buildings[0].style = crate::style::Style::Craftsman;
        let (bare, count) = walls_of(&tile);
        // At most three panels for each window.
        assert_eq!(bare, 0);
        assert!(count > plain_count && count <= plain_count + 2 * 3 * 2);
    }

    #[test]
    fn an_awning_is_met_from_behind_and_from_below_and_not_from_the_street() {
        let tile = sample();
        let awnings = shop_awnings(&tile);
        assert_eq!(awnings.len(), tile.places.len());
        let awning = awnings[0];
        let [right, up, out] = awning.half;
        assert!((out.length() - AWNING_M.2 * 0.5).abs() < 1e-6);
        assert!(right.dot(out).abs() < 1e-3 && right.length() > 1.0);
        let place = Geodetic::from_ecef(awning.middle + out);
        let north_m = (place.latitude_rad.to_degrees() - 34.0086) * 110_900.0;
        assert!((north_m + AWNING_M.2).abs() < 0.05, "{north_m}");
        // Somebody in the street four times as far out as it reaches.
        let street = awning.middle + out * 7.0 - up * 3.0;
        let met = awning.met(street, awning.middle).unwrap();
        assert!((0.7..0.9).contains(&met), "{met}");
        assert!(awning.met(street, street + out).is_none());
        assert!(awning.met(street, street - out * 6.0).is_none());
        let under = awning.middle - up * 3.0;
        let met = awning.met(under, awning.middle).unwrap();
        assert!((met - 2.0 / 3.0).abs() < 1e-6);
        assert!(
            awning
                .met(street + right * 3.0, awning.middle + right * 3.0)
                .is_none()
        );
    }

    #[test]
    fn a_broken_window_leaves_a_hole_in_its_wall() {
        let mut tile = sample();
        for turned in [false, true] {
            if turned {
                tile.buildings[0].footprint.reverse();
                tile.places[0].edge = 2;
            }
            let windows = shop_windows(&tile);
            assert_eq!(windows.len(), 2);
            for window in &windows {
                // What goes in through the middle of the glass, and what
                // stops it.
                let inward = window.up.cross(window.right).normalize_or(DVec3::ZERO);
                let meets = |lost: u64| {
                    let mesh = crate::buildings_solid(&tile, &|_| lost);
                    let from = (window.middle - inward - mesh.center).as_vec3();
                    let (way, corner) = (inward.as_vec3(), |index: u32| {
                        Vec3::from_array(mesh.positions[index as usize]) - from
                    });
                    mesh.indices.chunks(3).any(|of| {
                        let [a, b, c] = [0, 1, 2].map(|index| corner(of[index]));
                        let normal = (b - a).cross(c - a);
                        let far = a.dot(normal) / way.dot(normal);
                        let at = way * far;
                        let side = |a: Vec3, b: Vec3| (b - a).cross(at - a).dot(normal) >= 0.0;
                        (0.0..1.5).contains(&far) && side(a, b) && side(b, c) && side(c, a)
                    })
                };
                assert!(meets(0));
                assert!(!meets(1 << window.section));
                // The other one is whole.
                let other = SHOP_GLASS + SHOP_GLASS + 1 - window.section;
                assert!(meets(1 << other));
            }
        }
    }

    #[test]
    fn a_low_building_and_a_short_wall_go_without() {
        let mut tile = sample();
        tile.buildings[0].height_m = 3.0;
        let places: Vec<&Place> = tile.places.iter().collect();
        let mut fronts = BuiltMesh::new(&tile);
        add_shopfronts(&mut fronts, &tile.buildings[0], &places, 0);
        assert_eq!(fronts.triangle_count(), 0);
    }
}
