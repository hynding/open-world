//! The windows of a building's walls, one by one.
//!
//! Windows are a picture laid over every wall. Here it is said where in a
//! wall the glass of each is, so that whoever breaks one, whoever draws the
//! hole it leaves and whoever makes that hole let things through all mean the
//! same place. A window is known by its number among those of its building.

use crate::entrance::doors_in;
use crate::facade::{Front, Piece, WallWindows, clear_pane_uv, is_shed, storey_floors_m};
use crate::hall::hall_doorway;
use crate::mesh::{BuiltMesh, Hole, Site, linear, local_corners, variation};
use crate::mural::{Murals, mural_on};
use crate::shopfront::{AWNING_M, SPLINTERS};
use crate::tile::{Building, BuiltTile};
use ow_math::DVec3;
use ow_math::polygon::signed_area_m2;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// How far over a shop's awning its front goes, in metres.
const OVER_AWNING_M: f64 = 0.3;
/// How far behind a hole the dark inside of a building nobody goes into is drawn, in metres.
pub(crate) const HOLLOW_M: f64 = 0.9;
/// The colour of the unlit inside seen through a hole, as sRGB.
const HOLLOW_COLOR: [u8; 3] = [34, 31, 28];
/// How far out from the wall the splinters of a window are, in metres.
const SPLINTERS_OUT_M: f64 = 0.01;
/// How near the door of a hall no window breaks, in metres.
const BESIDE_DOOR_M: f64 = 0.2;

/// What the walls of a building look like: which windows are on each. Its corners run
/// counter-clockwise.
pub(crate) struct Walls<'a> {
    corners: &'a [Plan],
    front: Front,
    /// A number from 0 to 1 that differs between buildings.
    draw: f64,
    height_m: f64,
    /// From where its storeys are counted, in metres above the foot of its walls.
    floor_m: f64,
    is_shed: bool,
    /// How high the ground is at each corner, in metres above the foot of the walls, or nothing
    /// where no window is touched by it.
    ground_m: Vec<f64>,
    /// The walls along the ways into its courts, and how high those go, in metres.
    cuts: Vec<(usize, f64)>,
}

impl<'a> Walls<'a> {
    /// The walls of a building with these corners, which are `reversed` from how it stores them.
    /// `trades` says whether it has a shop.
    pub(crate) fn of(
        building: &Building,
        corners: &'a [Plan],
        reversed: bool,
        trades: bool,
    ) -> Self {
        let height_m = f64::from(building.height_m);
        let area_m2 = signed_area_m2(corners).abs();
        let draw = building
            .footprint
            .first()
            .map_or(0.0, |first| f64::from(variation(*first)));
        let over_m = height_m - building.highest_ground_m();
        let mut ground_m: Vec<f64> = building.ground_m.iter().copied().map(f64::from).collect();
        if reversed {
            ground_m.reverse();
        }
        Self {
            corners,
            front: Front::of((building.purpose, building.style), height_m, area_m2, draw),
            draw,
            height_m,
            floor_m: building.highest_ground_m(),
            is_shed: !trades && is_shed(building.purpose, over_m, area_m2),
            ground_m,
            cuts: building
                .cuts()
                .into_iter()
                .map(|wall| (wall, building.wall_top_m(wall)))
                .collect(),
        }
    }

    /// How high a wall goes, in metres above its foot. That of a seam is none at all.
    pub(crate) fn top_m(&self, index: usize) -> f64 {
        let cut = self.cuts.iter().find(|(wall, _)| *wall == index);
        cut.map_or(self.height_m, |(_, top_m)| *top_m)
    }

    /// The two ends of a wall and how long it is, in metres.
    fn ends(&self, index: usize) -> (Plan, Plan, f64) {
        let count = self.corners.len().max(1);
        let corner = |index: usize| {
            let corner = self.corners.get(index % count).copied();
            corner.unwrap_or((0.0, 0.0))
        };
        let (from, to) = (corner(index), corner(index + 1));
        (from, to, ow_math::hypot(to.0 - from.0, to.1 - from.1))
    }

    /// The windows of a wall, if it has any. From far off (`near` is false) nobody sees which
    /// are half in the ground, and leaving them out takes many more pieces of wall.
    pub(crate) fn windows(&self, index: usize, near: bool) -> Option<WallWindows> {
        let (_, _, length_m) = self.ends(index);
        let height = (self.floor_m, self.height_m);
        let on = WallWindows::on(self.front, length_m, height, self.draw, index)?;
        if self.cuts.iter().any(|(wall, _)| *wall == index) {
            // Nobody looks out on the way into a court.
            return near.then(|| on.shut());
        }
        if self.is_shed {
            return near.then(|| on.shut());
        }
        if !near {
            return Some(on);
        }
        let count = self.corners.len().max(1);
        let ground = |index: usize| self.ground_m.get(index % count).copied().unwrap_or(0.0);
        Some(on.on_ground((ground(index), ground(index + 1)), length_m))
    }

    /// What a wall is drawn with: its windows, or the boards or bricks of one too short to have
    /// any, which from far off nobody misses.
    pub(crate) fn finish(&self, index: usize, near: bool) -> Option<WallWindows> {
        self.windows(index, near).or_else(|| {
            let (_, _, length_m) = self.ends(index);
            let heights_m = (self.floor_m, self.height_m);
            near.then(|| WallWindows::narrow(self.front, length_m, heights_m, self.draw, index))
                .flatten()
        })
    }

    /// The heights at which one storey ends and the next begins, in metres above the foot of the
    /// walls, from below.
    pub(crate) fn storeys_m(&self) -> Vec<f64> {
        storey_floors_m(self.floor_m, self.height_m)
    }

    /// What kind of front they have.
    pub(crate) fn front(&self) -> Front {
        self.front
    }

    /// How high the walls are, in metres.
    pub(crate) fn height_m(&self) -> f64 {
        self.height_m
    }

    /// The glass of all windows, with their numbers.
    pub(crate) fn panes(&self) -> Vec<Pane> {
        if self.is_shed {
            return Vec::new();
        }
        let walls = 0..self.corners.len();
        let of_wall = walls.flat_map(|wall| {
            let on = self.windows(wall, true);
            let holes = on.map_or_else(Vec::new, |on| on.panes(self.ends(wall).2));
            holes.into_iter().map(move |hole| (wall, hole))
        });
        (0_u32..)
            .zip(of_wall)
            .map(|(number, (wall, hole))| Pane { number, wall, hole })
            .collect()
    }
}

/// The glass of a window in the wall of a building.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pane {
    /// Its number among those of its building.
    pub(crate) number: u32,
    /// The number of its wall once the corners run counter-clockwise.
    pub(crate) wall: usize,
    pub(crate) hole: Hole,
}

/// The glass of a window that something can break.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowPane {
    /// Its number among those of its building.
    pub number: u32,
    /// Its middle, in Earth-centred metres.
    pub middle: DVec3,
    /// From there to its right end, seen from outside, and to its top, in metres.
    pub right: DVec3,
    /// See `right`.
    pub up: DVec3,
}

/// Whether two holes in the same wall touch.
pub(crate) fn overlap(a: Hole, b: Hole) -> bool {
    a.0 < b.1 && b.0 < a.1 && a.2 < b.3 && b.2 < a.3
}

/// The windows of a building that can be broken: all of its picture but those behind a door, a
/// garage or the front of a shop. The windows of shops are told by
/// [`shop_windows`](crate::shop_windows).
pub fn window_panes(tile: &BuiltTile, building: u32) -> Vec<WindowPane> {
    let Some(of) = tile.buildings.get(building as usize) else {
        return Vec::new();
    };
    let Some(first) = of.footprint.first().copied() else {
        return Vec::new();
    };
    if of.footprint.len() < 3 {
        return Vec::new();
    }
    let site = Site::at(first, f64::from(of.base_m));
    let mut corners = local_corners(of, &site);
    let reversed = signed_area_m2(&corners) < 0.0;
    if reversed {
        corners.reverse();
    }
    let count = corners.len();
    let shops: Vec<(usize, Hole)> = tile
        .places
        .iter()
        .filter(|place| place.building == building && place.is_shop())
        .map(|place| {
            let stored = usize::from(place.edge) % count;
            let wall = if reversed {
                (2 * count - 2 - stored) % count
            } else {
                stored
            };
            let floor_m = f64::from(place.floor_m - of.base_m);
            let top_m = floor_m + AWNING_M.0 + OVER_AWNING_M;
            (wall, (0.0, f64::INFINITY, 0.0, top_m))
        })
        .collect();
    let trades = !shops.is_empty();
    let hall = tile.places.iter().find(|place| place.building == building);
    let covered = if trades {
        shops
    } else if let Some(hall) = hall {
        let (_, _, door) = match hall_doorway(tile, hall, 0) {
            Some(open) => open,
            None => return Vec::new(),
        };
        let (start, end, foot, top) = door.hole;
        let beside_m = BESIDE_DOOR_M;
        let bays = door.bays.iter().flatten().copied();
        bays.chain([(start, end, foot, top)])
            .map(|(start, end, foot, top)| {
                let hole = (start - beside_m, end + beside_m, foot, top + beside_m);
                (door.wall, hole)
            })
            .collect()
    } else {
        doors_in(tile, of, &corners)
    };
    let walls = Walls::of(of, &corners, reversed, trades);
    // A mural is painted over all there is on its wall.
    let painted = mural_on(&Murals::of(tile), building as usize).map(|mural| mural.wall);
    walls
        .panes()
        .into_iter()
        .filter(|pane| painted != Some(pane.wall))
        .filter(|pane| {
            !covered
                .iter()
                .any(|(wall, hole)| *wall == pane.wall && overlap(*hole, pane.hole))
        })
        .map(|pane| {
            let (from, to, length_m) = walls.ends(pane.wall);
            let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
            let at = |along_m: f64, up_m: f64| {
                site.world(from.0 + along.0 * along_m, from.1 + along.1 * along_m, up_m)
            };
            let (start, end, low, high) = pane.hole;
            let (across, up) = (f64::midpoint(start, end), f64::midpoint(low, high));
            let middle = at(across, up);
            WindowPane {
                number: pane.number,
                middle,
                right: at(end, up) - middle,
                up: at(across, high) - middle,
            }
        })
        .collect()
}

/// Around a building: a place in Earth-centred metres and how far from there any of its walls
/// is at most, in metres.
pub fn reach_of(building: &Building) -> Option<(DVec3, f64)> {
    let first = building.footprint.first().copied()?;
    let high_m = f64::from(building.height_m);
    let site = Site::at(first, f64::from(building.base_m));
    let far_m = local_corners(building, &site)
        .iter()
        .map(|corner| ow_math::hypot(corner.0, corner.1))
        .fold(0.0, f64::max);
    Some((
        site.world(0.0, 0.0, high_m / 2.0),
        far_m.hypot(high_m / 2.0),
    ))
}

/// A place by a wall: metres along it, up, and in from its outside.
pub(crate) type InWall<'a> = &'a dyn Fn(f64, f64, f64) -> DVec3;

/// Adds the dark inside of a building with no room, so deep behind a hole in its wall.
pub(crate) fn add_hollow(
    mesh: &mut BuiltMesh,
    at: InWall<'_>,
    (start, end, low, high): Piece,
    deep_m: f64,
) {
    let dark = linear(HOLLOW_COLOR, 1.0);
    let d = deep_m;
    // The back, the two sides and the top of the hollow, all facing whoever looks in, and what
    // is under a hole that does not go down to the ground.
    let faces = [
        [
            at(start, low, d),
            at(end, low, d),
            at(end, high, d),
            at(start, high, d),
        ],
        [
            at(start, low, 0.0),
            at(start, low, d),
            at(start, high, d),
            at(start, high, 0.0),
        ],
        [
            at(end, low, d),
            at(end, low, 0.0),
            at(end, high, 0.0),
            at(end, high, d),
        ],
        [
            at(start, high, 0.0),
            at(start, high, d),
            at(end, high, d),
            at(end, high, 0.0),
        ],
        [
            at(start, low, 0.0),
            at(end, low, 0.0),
            at(end, low, d),
            at(start, low, d),
        ],
    ];
    let count = if low > 0.0 { 5 } else { 4 };
    for face in faces.into_iter().take(count) {
        mesh.quad(face, dark);
    }
}

/// Adds the splinters that broken glass leaves round its hole.
pub(crate) fn add_splinters_in(
    mesh: &mut BuiltMesh,
    at: InWall<'_>,
    (left, right, low, high): Hole,
) {
    let uv = clear_pane_uv();
    let place = |(x, y): Plan| {
        at(
            left + (right - left) * x,
            low + (high - low) * y,
            -SPLINTERS_OUT_M,
        )
    };
    for [a, b, c] in SPLINTERS {
        for corners in [[a, b, c, c], [c, b, a, a]] {
            mesh.wall_quad(corners.map(place), Some(uv), [1.0; 4]);
        }
    }
}
