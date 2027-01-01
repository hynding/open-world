//! The floating docks of a harbour and the boats that are moored at them.
//!
//! The map has where each dock is, and the data has the water beside it that a boat is kept
//! on. Which boat that is comes from the place, so everybody who holds the tile sees the same
//! boats.
//!
//! All of it goes up and down with the tide, so it is a mesh of its own that is made for a
//! level of the sea. A gangway from the shore turns with it.

use crate::car_park::{Laid, each_area, point_at};
use crate::dock_things::dock_things;
use crate::grounds::{Kit, KitAt, seed_of};
use crate::mesh::{BuiltMesh, Site};
use crate::paint::Plan;
use crate::tile::{BuiltTile, GeoPoint, PavedArea, PavedKind, RoadPoint};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use std::ops::Range;

/// How thick a floating dock is, in metres.
const DOCK_THICK_M: f64 = 0.55;
/// How high the piles that hold a dock in its place stand over it, how deep they go under it,
/// and how thick they are, in metres.
const PILE_M: (f64, f64, f64) = (1.7, 5.0, 0.3);
/// How thick the cap of a pile is, in metres.
const CAP_M: f64 = 0.12;
/// How high over its water a dock floats at most, in metres, for it to have a pile: a gangway
/// has none.
pub(crate) const AFLOAT_M: f32 = 0.7;
/// A dock narrower than this, in metres, is one that boats lie at.
pub(crate) const NARROW_M: f64 = 2.0;
/// How high the deck of a dock is over the sea at least, in metres.
const DECK_M: f64 = 0.5;
/// The box for power and water at the end of a dock: how wide and how high, in metres.
const POWER_BOX_M: (f64, f64) = (0.22, 0.9);

/// The dark wood under a foredeck, where it has come off, linear.
const UNDER_DECK: [f32; 4] = [0.09, 0.07, 0.05, 1.0];

/// The share of the boats that sail.
const SAILING_SHARE: f64 = 0.55;
/// The shortest boat with a cabin, in metres.
const CABIN_FROM_M: f64 = 6.5;
/// Where a motorboat of its own would be shorter than this, in metres, an open boat is kept.
const OPEN_BELOW_M: f64 = 10.0;
/// The number of the boat on the first of a tile's areas, more than any other thing in a tile
/// has.
pub(crate) const FIRST_BOAT: u32 = 1 << 23;
pub(crate) const PAST_BOATS: u32 = 1 << 24;
/// How far an open boat's bow is from the end of its berth, in metres.
const OFF_THE_END_M: f64 = 0.3;
/// How wide what is left of the deck at each side of an open boat is, in metres, and how far
/// back its foredeck reaches, as a share of its length from its middle.
const SIDE_DECK_M: f64 = 0.16;
/// How far inside its hull what is under its foredeck is drawn, in metres.
const LINING_M: f64 = 0.03;
const FOREDECK_FROM: f64 = 0.22;
/// How high the side of an open boat is over its floor, in metres.
const COAMING_M: f64 = 0.42;
/// A seat in an open boat: how wide, how long and how high, in metres, and how thick its back
/// is and how high over the floor that reaches.
const SEAT_M: (f64, f64, f64) = (0.5, 0.46, 0.42);
const SEAT_BACK_M: (f64, f64) = (0.1, 0.86);
/// The shortest motorboat that is steered from its roof, in metres.
const BRIDGE_FROM_M: f64 = 11.0;
/// How high a mast is for each metre of the boat.
const MAST_SHARE: f64 = 1.25;
/// How far before its middle the mast stands, as a share of its length.
const MAST_AHEAD: f64 = 0.1;
/// How far a hull goes under the water, in metres.
const DRAUGHT_M: f64 = 0.45;

const PLANKS: [[f32; 4]; 3] = [
    [0.4, 0.37, 0.32, 1.0],
    [0.45, 0.44, 0.42, 1.0],
    [0.33, 0.28, 0.22, 1.0],
];
const FLOAT: [f32; 4] = [0.2, 0.2, 0.19, 1.0];
const PILE: [f32; 4] = [0.3, 0.29, 0.27, 1.0];
const CAP: [f32; 4] = [0.75, 0.75, 0.72, 1.0];
const HULLS: [[f32; 4]; 6] = [
    [0.78, 0.78, 0.76, 1.0],
    [0.78, 0.78, 0.76, 1.0],
    [0.74, 0.72, 0.65, 1.0],
    [0.7, 0.71, 0.72, 1.0],
    [0.03, 0.06, 0.16, 1.0],
    [0.3, 0.03, 0.03, 1.0],
];
const DECK: [f32; 4] = [0.68, 0.66, 0.6, 1.0];
const TEAK: [f32; 4] = [0.33, 0.2, 0.1, 1.0];
const CABIN: [f32; 4] = [0.8, 0.8, 0.78, 1.0];
const GLASS: [f32; 4] = [0.02, 0.03, 0.04, 1.0];
const SAIL: [f32; 4] = [0.93, 0.93, 0.9, 1.0];
const SPAR: [f32; 4] = [0.55, 0.56, 0.57, 1.0];
/// The covers of sails and the stripes of hulls.
const CLOTHS: [[f32; 4]; 5] = [
    [0.02, 0.07, 0.24, 1.0],
    [0.02, 0.15, 0.3, 1.0],
    [0.03, 0.16, 0.1, 1.0],
    [0.35, 0.03, 0.03, 1.0],
    [0.5, 0.42, 0.3, 1.0],
];

/// A hull from its stern to its bow: how far along it as a share of its length from its
/// middle, how wide it is there as a share of its half, and how much higher its side is there
/// as a share of its height at the stern.
const STATIONS: [(f64, f64, f64); 6] = [
    (-0.5, 0.82, 1.0),
    (-0.25, 0.97, 0.98),
    (0.0, 1.0, 1.0),
    (0.22, 0.84, 1.08),
    (0.4, 0.42, 1.2),
    (0.5, 0.03, 1.3),
];
/// How many parts a sail is drawn in, up it and across it.
const CLOTH_PARTS: (u32, u32) = (5, 4);
/// How wide the bottom of a hull is as a share of what it is at its side, and how far back its
/// bow is there, as a share of the boat's length.
const BOTTOM: (f64, f64) = (0.62, 0.06);

/// A corner of a dock with its height over the sea, and whether it floats there.
type Edge = ((Plan, f32), bool);

/// An open motorboat, as everybody who takes one off its berth has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OpenBoat {
    /// How long it is, in metres.
    pub length_m: f64,
    /// How wide it is, in metres.
    pub width_m: f64,
    /// How high its floor is over the water, in metres.
    pub floor_m: f64,
    /// How far it goes under the water, in metres.
    pub draught_m: f64,
}

impl OpenBoat {
    /// Its seats: how far to its right as a share of its width, and how far behind its middle
    /// as a share of its length. Its wheel is at the first.
    pub const SEATS: [(f32, f32); 4] = [(0.2, 0.03), (-0.2, 0.03), (0.2, 0.22), (-0.2, 0.22)];
}

impl Default for OpenBoat {
    fn default() -> Self {
        Self {
            length_m: 6.0,
            width_m: 2.2,
            floor_m: 0.3625,
            draught_m: DRAUGHT_M,
        }
    }
}

/// An open motorboat on its berth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BerthedBoat {
    /// Its number among what stands in its tile.
    pub number: u32,
    /// Where its middle is, at height 0.
    pub at: Geodetic,
    /// Where its bow points, in radians clockwise from north.
    pub heading_rad: f64,
}

/// Whether a number among what stands in a tile is that of a boat on its berth.
pub fn is_a_boat(number: u32) -> bool {
    (FIRST_BOAT..PAST_BOATS).contains(&number)
}

/// The open motorboats on the berths of a tile, whether or not they have been taken.
pub fn berthed_boats(tile: &BuiltTile) -> Vec<BerthedBoat> {
    let mut boats = Vec::new();
    if !has_docks(tile) {
        return boats;
    }
    each_area(tile, &mut |index, laid, frame| {
        if laid.area.kind != PavedKind::Berth {
            return;
        }
        let Some(berth) = Berth::of(laid).filter(Berth::is_open) else {
            return;
        };
        let at = point_at(frame, berth.open_middle());
        boats.push(BerthedBoat {
            number: FIRST_BOAT + index,
            at: Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0),
            heading_rad: berth.along.0.atan2(berth.along.1),
        });
    });
    boats
}

/// The sailing boats on the berths of a tile: where the foot of the mast of each is, at height 0,
/// and how high its top is over the water, in metres.
pub fn moored_masts(tile: &BuiltTile) -> Vec<(Geodetic, f64)> {
    let mut masts = Vec::new();
    if !has_docks(tile) {
        return masts;
    }
    each_area(tile, &mut |_, laid, frame| {
        if laid.area.kind != PavedKind::Berth {
            return;
        }
        let Some(berth) = Berth::of(laid).filter(|berth| berth.is_sailing) else {
            return;
        };
        let long_m = berth.boat.long_m;
        let ahead_m = long_m * MAST_AHEAD;
        let foot = (
            berth.middle.0 + berth.along.0 * ahead_m,
            berth.middle.1 + berth.along.1 * ahead_m,
        );
        let at = point_at(frame, foot);
        let at = Geodetic::from_degrees(at.latitude_deg, at.longitude_deg, 0.0);
        masts.push((at, long_m * MAST_SHARE));
    });
    masts
}

/// An open motorboat about its middle at the level of the water: X to its right, Y up and its
/// bow towards -Z. `hull` is its colour.
pub fn open_boat(shape: &OpenBoat, hull: [f32; 4]) -> BuiltMesh {
    about_its_middle(&mut |kit| Boat::open(shape, hull).opens(kit, shape, None))
}

/// A piece of an open boat that can come off it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoatPiece {
    /// The motor on its stern.
    Motor,
    /// The windscreen.
    Windscreen,
    /// The deck before the windscreen.
    Foredeck,
    /// A seat, by its place in [`OpenBoat::SEATS`].
    Seat(usize),
}

/// The same boat, with what is under its foredeck drawn too, and which vertices each piece
/// that can come off it has.
pub fn open_boat_in_pieces(
    shape: &OpenBoat,
    hull: [f32; 4],
) -> (BuiltMesh, Vec<(BoatPiece, Range<usize>)>) {
    let mut pieces = Vec::new();
    let mesh = about_its_middle(&mut |kit| {
        Boat::open(shape, hull).opens(kit, shape, Some(&mut pieces));
    });
    (mesh, pieces)
}

/// Whether a tile has docks or boats.
pub fn has_docks(tile: &BuiltTile) -> bool {
    tile.areas.iter().any(|area| area.kind.is_afloat())
}

/// Whether one of a tile's floating docks is over the water at a latitude and longitude, in
/// radians. What leads from a dock up to the shore does not count.
pub fn is_under_dock(areas: &[PavedArea], latitude_rad: f64, longitude_rad: f64) -> bool {
    let (east, north) = (longitude_rad.to_degrees(), latitude_rad.to_degrees());
    let floats = |area: &&PavedArea| {
        let is_low = |corner: &RoadPoint| corner.height_m <= AFLOAT_M;
        area.kind == PavedKind::Dock && area.outline.iter().any(is_low)
    };
    areas.iter().filter(floats).any(|area| {
        let corners = &area.outline;
        let before = corners.iter().cycle().skip(corners.len().saturating_sub(1));
        let crossed = corners.iter().zip(before).filter(|(a, b)| {
            let (a, b) = (a.point, b.point);
            (a.latitude_deg > north) != (b.latitude_deg > north)
                && east
                    < (b.longitude_deg - a.longitude_deg) * (north - a.latitude_deg)
                        / (b.latitude_deg - a.latitude_deg)
                        + a.longitude_deg
        });
        crossed.count() % 2 == 1
    })
}

/// The docks and the boats of a tile with the sea so high, in metres above the ellipsoid.
/// `gone` has the numbers of the boats that have been taken.
pub fn docks_mesh(tile: &BuiltTile, sea_m: f64, gone: &[u32]) -> BuiltMesh {
    afloat(tile, sea_m, gone, true)
}

/// What there is to stand on and to run into of them: simpler than what is drawn.
pub fn docks_solid(tile: &BuiltTile, sea_m: f64, gone: &[u32]) -> BuiltMesh {
    afloat(tile, sea_m, gone, false)
}

fn afloat(tile: &BuiltTile, sea_m: f64, gone: &[u32], is_seen: bool) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    if !has_docks(tile) {
        return mesh;
    }
    each_area(tile, &mut |index, laid, frame| {
        // What is put up stands on the surface of the sea.
        let mut kit_at = |at: Plan, along: Plan, put: &mut dyn FnMut(&mut Kit<'_>)| {
            put(&mut Kit {
                mesh: &mut mesh,
                site: Site::at(point_at(frame, at), sea_m),
                along,
            });
        };
        match laid.area.kind {
            PavedKind::Dock => dock(laid, sea_m, is_seen, &mut kit_at),
            PavedKind::Berth if gone.contains(&(FIRST_BOAT + index)) => {}
            PavedKind::Berth => moored(laid, is_seen, &mut kit_at),
            _ => {}
        }
    });
    if !is_seen {
        for thing in dock_things(tile).iter().filter(|thing| thing.is_solid) {
            let (sin, cos) = thing.heading_rad.sin_cos();
            let size = thing.model.size_m().as_dvec3();
            let deck_m = f64::from(thing.deck_m);
            let mut kit = Kit {
                mesh: &mut mesh,
                site: Site::at(thing.point, sea_m),
                along: (sin, cos),
            };
            let half = (size.z * 0.5, size.x * 0.5);
            let (low, high) = (
                (-half.0, -half.1, deck_m),
                (half.0, half.1, deck_m + size.y),
            );
            kit.block(low, high, FLOAT);
        }
    }
    mesh
}

/// Whether one end of a dock has a pile at its left corner.
fn has_pile(left: Edge, right: Edge, is_last: bool) -> bool {
    let (a, b) = (left.0.0, right.0.0);
    let is_narrow = hypot(b.0 - a.0, b.1 - a.1) < NARROW_M;
    // A narrow one begins on the deck of the one it leads off.
    left.1 && right.1 && (is_last || !is_narrow)
}

/// The piles of the docks of a tile: where each stands, and how high over the sea its top is,
/// in metres.
pub fn dock_piles(tile: &BuiltTile) -> Vec<(GeoPoint, f64)> {
    let mut piles = Vec::new();
    if !has_docks(tile) {
        return piles;
    }
    each_area(tile, &mut |_, laid, frame| {
        let half = laid.corners.len() / 2;
        if laid.area.kind != PavedKind::Dock || half < 2 {
            return;
        }
        let edge = |number: usize| -> Option<Edge> {
            let height_m = laid.area.outline.get(number)?.height_m;
            Some(((*laid.corners.get(number)?, height_m), height_m <= AFLOAT_M))
        };
        for (number, is_last) in [(0, false), (half - 1, true)] {
            let ends = edge(number).zip(edge(laid.corners.len() - 1 - number));
            if let Some((left, _)) = ends.filter(|(left, right)| has_pile(*left, *right, is_last)) {
                let top_m = f64::from(left.0.1) + PILE_M.0 + CAP_M;
                piles.push((point_at(frame, left.0.0), top_m));
            }
        }
    });
    piles
}

/// Puts up a dock. The first half of its corners is one side of it and the second half the
/// other, back again.
fn dock(laid: &Laid<'_>, sea_m: f64, is_seen: bool, kit_at: &mut KitAt<'_>) {
    let half = laid.corners.len() / 2;
    // How high each corner is over the sea now: a dock floats, and what leads to the shore
    // ends there, unless the sea is as high as that.
    let heights = laid.area.outline.iter().map(|corner| {
        if corner.height_m <= AFLOAT_M {
            corner.height_m
        } else {
            (f64::from(corner.height_m) - sea_m).max(DECK_M) as f32
        }
    });
    let floats = laid
        .area
        .outline
        .iter()
        .map(|corner| corner.height_m <= AFLOAT_M);
    let corners: Vec<Edge> = laid
        .corners
        .iter()
        .copied()
        .zip(heights)
        .zip(floats)
        .collect();
    let (Some(first), true) = (corners.first().copied(), half >= 2) else {
        return;
    };
    let planks = PLANKS[(seed_of(laid) % 3) as usize];
    let first = first.0.0;
    kit_at(first, (1.0, 0.0), &mut |kit| {
        let at = |((at, height_m), _): Edge, down_m: f64| {
            (at.0 - first.0, at.1 - first.1, f64::from(height_m) - down_m)
        };
        let sides = corners.iter().zip(corners.iter().rev()).take(half);
        let sides: Vec<_> = sides.map(|(left, right)| (*left, *right)).collect();
        for pair in sides.windows(2) {
            let &[(a, d), (b, c)] = pair else {
                continue;
            };
            let low = DOCK_THICK_M;
            kit.face([at(d, 0.0), at(c, 0.0), at(b, 0.0), at(a, 0.0)], planks);
            kit.face([at(a, low), at(b, low), at(c, low), at(d, low)], FLOAT);
            kit.face([at(a, 0.0), at(b, 0.0), at(b, low), at(a, low)], FLOAT);
            kit.face([at(c, 0.0), at(d, 0.0), at(d, low), at(c, low)], FLOAT);
        }
        for (end, is_last) in [(sides.first(), false), (sides.last(), true)] {
            let Some(&(left, right)) = end else {
                continue;
            };
            let low = DOCK_THICK_M;
            let (a, b) = if is_last {
                (left, right)
            } else {
                (right, left)
            };
            kit.face([at(a, 0.0), at(b, 0.0), at(b, low), at(a, low)], FLOAT);
            if !is_seen || !has_pile(left, right, is_last) {
                continue;
            }
            let (post, other) = (at(left, 0.0), at(right, 0.0));
            let (over_m, under_m, thick_m) = PILE_M;
            let wide = thick_m * 0.5;
            kit.block(
                (post.0 - wide, post.1 - wide, post.2 - under_m),
                (post.0 + wide, post.1 + wide, post.2 + over_m),
                PILE,
            );
            kit.block(
                (post.0 - wide, post.1 - wide, post.2 + over_m),
                (post.0 + wide, post.1 + wide, post.2 + over_m + CAP_M),
                CAP,
            );
            let (box_m, high_m) = (POWER_BOX_M.0 * 0.5, POWER_BOX_M.1);
            let on = |share: f64, a: f64, b: f64| a + (b - a) * share;
            let place = (on(0.75, post.0, other.0), on(0.75, post.1, other.1));
            kit.block(
                (place.0 - box_m, place.1 - box_m, other.2),
                (place.0 + box_m, place.1 + box_m, other.2 + high_m),
                CAP,
            );
        }
    });
}

/// A place on a boat: along it, to its left and up from the water, in metres.
type Spot = (f64, f64, f64);

/// Adds a sail by where each part of it is: so far up it and so far back, as shares.
fn cloth(kit: &mut Kit<'_>, at: &dyn Fn(f64, f64) -> Spot, color: [f32; 4]) {
    let (rows, columns) = CLOTH_PARTS;
    let share = |part: u32, of: u32| f64::from(part) / f64::from(of);
    for row in 0..rows {
        let (low, high) = (share(row, rows), share(row + 1, rows));
        for column in 0..columns {
            let (near, far) = (share(column, columns), share(column + 1, columns));
            kit.sheet(
                [at(low, near), at(low, far), at(high, far), at(high, near)],
                color,
            );
        }
    }
}

/// A boat that is under way, about its middle at the level of the water: X to its right, Y up
/// and its bow towards -Z. `seed` chooses its colours, and `shape` is how long and wide it is
/// and how high its deck is over the water, in metres. `boom_rad` is how far to the left the
/// wind has swung the boom of one that sails, less than 0 to the right, or `None` for one with
/// a motor.
pub fn boat_under_way(seed: u64, shape: (f64, f64, f64), boom_rad: Option<f64>) -> BuiltMesh {
    let (long_m, wide_m, deck_m) = shape;
    let mut rng = SeededRng::new(seed);
    let mut boat = Boat::drawn(&mut rng, (long_m, wide_m), boom_rad.is_some());
    boat.side_m = deck_m;
    about_its_middle(&mut |kit| {
        if boom_rad.is_some() {
            boat.sails(kit, boom_rad);
        } else {
            boat.motors(kit);
        }
    })
}

/// A boat by itself: X to its right, Y up from the water and its bow towards -Z.
fn about_its_middle(put: &mut dyn FnMut(&mut Kit<'_>)) -> BuiltMesh {
    let origin = GeoPoint::new(0.0, 0.0);
    let mut mesh = BuiltMesh::new(&BuiltTile::empty(TileId::containing(15, 0.0, 0.0)));
    put(&mut Kit {
        mesh: &mut mesh,
        site: Site::at(origin, 0.0),
        along: (0.0, 1.0),
    });
    // From the middle of the Earth's map to the boat's own axes.
    let frame = LocalFrame::at(Geodetic::new(0.0, 0.0, 0.0));
    let center = mesh.center;
    for position in &mut mesh.positions {
        let world = center + Vec3::from_array(*position).as_dvec3();
        *position = frame.to_local(world).as_vec3().to_array();
    }
    for normal in &mut mesh.normals {
        let turned = frame.direction_to_local(Vec3::from_array(*normal).as_dvec3());
        *normal = turned.as_vec3().to_array();
    }
    mesh.center = DVec3::ZERO;
    mesh
}

/// What sort of boat is kept on a berth, drawn from its place.
struct Boat {
    long_m: f64,
    half_m: f64,
    /// How high its side is over the water at its stern, in metres.
    side_m: f64,
    hull: [f32; 4],
    cloth: [f32; 4],
}

impl Boat {
    /// One of a length and a width in metres.
    fn drawn(rng: &mut SeededRng, (long_m, wide_m): Plan, is_sailing: bool) -> Self {
        Self {
            long_m,
            half_m: wide_m * 0.5 * if is_sailing { 0.86 } else { 1.0 },
            side_m: 0.45 + long_m * if is_sailing { 0.05 } else { 0.065 },
            hull: HULLS[rng.index(HULLS.len())],
            cloth: CLOTHS[rng.index(CLOTHS.len())],
        }
    }

    /// An open one with a motor.
    fn open(shape: &OpenBoat, hull: [f32; 4]) -> Self {
        Self {
            long_m: shape.length_m,
            half_m: shape.width_m * 0.5,
            side_m: shape.floor_m + COAMING_M,
            hull,
            cloth: CLOTHS[0],
        }
    }

    /// The place on its deck at a station: along it, out to its side, and up.
    fn sheer(&self, (along, wide, high): (f64, f64, f64)) -> (f64, f64, f64) {
        (along * self.long_m, wide * self.half_m, high * self.side_m)
    }

    /// The place at a station so far down its side, as a share.
    fn down(&self, station: (f64, f64, f64), share: f64) -> (f64, f64, f64) {
        let top = self.sheer(station);
        let forward = (station.0 / 0.5).max(0.0).powi(3);
        let low = (
            top.0 - forward * BOTTOM.1 * self.long_m,
            top.1 * BOTTOM.0,
            -DRAUGHT_M,
        );
        (
            top.0 + (low.0 - top.0) * share,
            top.1 + (low.1 - top.1) * share,
            top.2 + (low.2 - top.2) * share,
        )
    }

    /// Its hull, and its deck if it has one all over.
    fn float(&self, kit: &mut Kit<'_>, deck: Option<[f32; 4]>) {
        let left = |(x, y, z): (f64, f64, f64)| (x, y, z);
        let right = |(x, y, z): (f64, f64, f64)| (x, -y, z);
        // The stripe is the piece of its side just under its deck.
        let bands = [
            (0.0, 0.12, self.hull),
            (0.12, 0.24, self.cloth),
            (0.24, 1.0, self.hull),
        ];
        for pair in STATIONS.windows(2) {
            let &[a, b] = pair else {
                continue;
            };
            for (from, to, color) in bands {
                let [p, q] = [self.down(a, from), self.down(b, from)];
                let [r, s] = [self.down(b, to), self.down(a, to)];
                kit.face([left(p), left(q), left(r), left(s)], color);
                kit.face([right(q), right(p), right(s), right(r)], color);
            }
            let Some(deck) = deck else {
                continue;
            };
            let [p, q] = [self.sheer(a), self.sheer(b)];
            kit.face([right(p), right(q), left(q), left(p)], deck);
        }
        let stern = STATIONS[0];
        let [high, low] = [self.sheer(stern), self.down(stern, 1.0)];
        kit.face([right(high), left(high), left(low), right(low)], self.hull);
    }

    /// A house on its deck that is narrower at its top: from and to so far along it, so wide at
    /// its foot, and so high from its deck up.
    fn house(
        &self,
        kit: &mut Kit<'_>,
        (from, to): Plan,
        half_m: f64,
        (foot_m, top_m): Plan,
        color: [f32; 4],
    ) {
        let high_m = top_m - foot_m;
        let at = |high: f64, front: bool, side: f64| {
            let lean_m = high * high_m * if front { 0.6 } else { 0.12 };
            let along = if front { to - lean_m } else { from + lean_m };
            (
                along,
                side * (half_m - high * high_m * 0.16),
                foot_m + high * high_m,
            )
        };
        // Its wall, its windows and its wall over them.
        for (low, high, color) in [(0.0, 0.4, color), (0.4, 0.8, GLASS), (0.8, 1.0, color)] {
            let ring = |at_high: f64| {
                [
                    at(at_high, false, -1.0),
                    at(at_high, true, -1.0),
                    at(at_high, true, 1.0),
                    at(at_high, false, 1.0),
                ]
            };
            let (foot, top) = (ring(low), ring(high));
            for index in 0..4 {
                let next = (index + 1) % 4;
                kit.face([foot[index], foot[next], top[next], top[index]], color);
            }
        }
        kit.face(
            [
                at(1.0, false, -1.0),
                at(1.0, true, -1.0),
                at(1.0, true, 1.0),
                at(1.0, false, 1.0),
            ],
            color,
        );
    }

    /// An open one: a well with seats between a foredeck and its motor. `pieces` is told
    /// which vertices each piece that can come off has.
    fn opens(
        &self,
        kit: &mut Kit<'_>,
        shape: &OpenBoat,
        mut pieces: Option<&mut Vec<(BoatPiece, Range<usize>)>>,
    ) {
        let is_in_pieces = pieces.is_some();
        let mut mark = |piece: BoatPiece, from: usize, kit: &Kit<'_>| {
            if let Some(pieces) = &mut pieces {
                pieces.push((piece, from..kit.mesh.positions.len()));
            }
        };
        self.float(kit, None);
        let floor_m = shape.floor_m;
        let edge = |station: (f64, f64, f64), side: f64| {
            let (along, out_m, up_m) = self.sheer(station);
            (along, side * out_m, up_m)
        };
        let inner = |station: (f64, f64, f64), side: f64, up_m: f64| {
            let (along, out_m, _) = self.sheer(station);
            (along, side * (out_m - SIDE_DECK_M).max(0.0), up_m)
        };
        for pair in STATIONS.windows(2) {
            let &[a, b] = pair else {
                continue;
            };
            if a.0 >= FOREDECK_FROM {
                let [p, q] = [self.sheer(a), self.sheer(b)];
                let over = |(x, y, z): (f64, f64, f64)| (x, -y, z);
                let from = kit.mesh.positions.len();
                kit.face([over(p), over(q), q, p], DECK);
                mark(BoatPiece::Foredeck, from, kit);
                if is_in_pieces {
                    // The bottom under it, and the insides of the two sides, which lean in as
                    // the hull does.
                    let lining = |station: (f64, f64, f64), side: f64, up_m: f64| {
                        let top_m = self.sheer(station).2;
                        let share = (top_m - up_m) / (top_m + DRAUGHT_M);
                        let (along, out_m, _) = self.down(station, share);
                        let out_m = (out_m - LINING_M).max(0.0);
                        (along - LINING_M, side * out_m, up_m)
                    };
                    let low = |station, side: f64| lining(station, side, floor_m);
                    kit.sheet(
                        [low(a, -1.0), low(b, -1.0), low(b, 1.0), low(a, 1.0)],
                        UNDER_DECK,
                    );
                    for side in [-1.0, 1.0] {
                        let wall = [
                            lining(a, side, p.2),
                            lining(b, side, q.2),
                            low(b, side),
                            low(a, side),
                        ];
                        kit.sheet(wall, UNDER_DECK);
                    }
                }
                continue;
            }
            for side in [-1.0, 1.0] {
                let rim = [
                    edge(a, side),
                    edge(b, side),
                    inner(b, side, edge(b, side).2),
                    inner(a, side, edge(a, side).2),
                ];
                let wall = [
                    rim[3],
                    rim[2],
                    inner(b, side, floor_m),
                    inner(a, side, floor_m),
                ];
                for (mut piece, color) in [(rim, DECK), (wall, CABIN)] {
                    if side > 0.0 {
                        piece.reverse();
                    }
                    kit.face(piece, color);
                }
            }
            let at = |station, side| inner(station, side, floor_m);
            kit.face([at(a, -1.0), at(b, -1.0), at(b, 1.0), at(a, 1.0)], TEAK);
        }
        // The inside of its stern, and the end of the well under the foredeck.
        let stern = STATIONS[0];
        let end_m = edge(stern, 1.0).2;
        kit.face(
            [
                inner(stern, -1.0, floor_m),
                inner(stern, 1.0, floor_m),
                inner(stern, 1.0, end_m),
                inner(stern, -1.0, end_m),
            ]
            .map(|(along, left, up)| (along + 0.02, left, up)),
            CABIN,
        );
        let fore = STATIONS[3];
        let front_m = edge(fore, 1.0).2;
        kit.face(
            [
                edge(fore, -1.0),
                edge(fore, 1.0),
                (edge(fore, 1.0).0, edge(fore, 1.0).1, floor_m),
                (edge(fore, -1.0).0, edge(fore, -1.0).1, floor_m),
            ],
            CABIN,
        );
        let screen = |along_m: f64, left: f64, up_m: f64| {
            let (along, out_m, _) = self.sheer(fore);
            (along + along_m, left * out_m * 0.9, front_m + up_m)
        };
        let from = kit.mesh.positions.len();
        kit.sheet(
            [
                screen(0.05, -1.0, 0.0),
                screen(0.05, 1.0, 0.0),
                screen(-0.25, 0.9, 0.42),
                screen(-0.25, -0.9, 0.42),
            ],
            GLASS,
        );
        mark(BoatPiece::Windscreen, from, kit);
        for (number, (right, back)) in OpenBoat::SEATS.into_iter().enumerate() {
            let (along, left) = (
                -f64::from(back) * shape.length_m,
                -f64::from(right) * shape.width_m,
            );
            let (wide_m, long_m, high_m) = SEAT_M;
            let (half_m, back_at) = (wide_m * 0.5, along - long_m * 0.5);
            let from = kit.mesh.positions.len();
            kit.block(
                (back_at, left - half_m, floor_m),
                (back_at + long_m, left + half_m, floor_m + high_m),
                self.cloth,
            );
            kit.block(
                (back_at - SEAT_BACK_M.0, left - half_m, floor_m),
                (back_at, left + half_m, floor_m + SEAT_BACK_M.1),
                self.cloth,
            );
            mark(BoatPiece::Seat(number), from, kit);
            if number == 0 {
                // The desk before the helm with its wheel.
                let desk = along + 0.75;
                kit.block(
                    (desk, left - 0.3, floor_m),
                    (desk + 0.3, left + 0.3, floor_m + 0.8),
                    CABIN,
                );
                kit.block(
                    (desk - 0.12, left - 0.19, floor_m + 0.62),
                    (desk - 0.08, left + 0.19, floor_m + 0.98),
                    GLASS,
                );
            }
        }
        let stern_m = -0.5 * self.long_m;
        let from = kit.mesh.positions.len();
        kit.block(
            (stern_m - 0.4, -0.2, end_m - 0.1),
            (stern_m + 0.05, 0.2, end_m + 0.5),
            GLASS,
        );
        kit.block(
            (stern_m - 0.28, -0.08, -shape.draught_m),
            (stern_m - 0.06, 0.08, end_m - 0.1),
            GLASS,
        );
        mark(BoatPiece::Motor, from, kit);
    }

    /// The boxes it is to whoever runs into it: its hull and its cabin.
    fn stands(&self, kit: &mut Kit<'_>, is_sailing: bool) {
        let (long, half, side) = (self.long_m, self.half_m, self.side_m);
        for (to, wide) in [(0.2, 0.95), (0.4, 0.5)] {
            kit.block(
                (-0.5 * long, -half * wide, -DRAUGHT_M),
                (to * long, half * wide, side),
                DECK,
            );
        }
        if long < CABIN_FROM_M {
            return;
        }
        let (reach, wide, roof_m) = if is_sailing {
            ((-0.14, 0.2), 0.55, side + 0.35 + long * 0.02)
        } else {
            ((-0.4, 0.23), 0.75, side + 1.1 + long * 0.05)
        };
        kit.block(
            (reach.0 * long, -half * wide, side),
            (reach.1 * long, half * wide, roof_m),
            CABIN,
        );
    }

    /// One that sails: at its berth, or with the boom swung out so far to the left, in radians.
    fn sails(&self, kit: &mut Kit<'_>, boom_rad: Option<f64>) {
        let (long, side) = (self.long_m, self.side_m);
        self.float(kit, Some(DECK));
        let roof_m = side + 0.35 + long * 0.02;
        self.house(
            kit,
            (-0.14 * long, 0.22 * long),
            self.half_m * 0.58,
            (side * 0.98, roof_m),
            CABIN,
        );
        // The seats round its cockpit.
        for left in [-1.0, 1.0] {
            kit.block(
                (-0.42 * long, left * self.half_m * 0.5, side * 0.98),
                (-0.16 * long, left * self.half_m * 0.66, side + 0.22),
                TEAK,
            );
        }
        let (mast, top_m) = (MAST_AHEAD * long, side + long * MAST_SHARE);
        let thick_m = 0.05 + long * 0.008;
        kit.bar((mast, 0.0, side), (mast, 0.0, top_m), thick_m, SPAR);
        let spreader_m = side + long * MAST_SHARE * 0.6;
        let out_m = self.half_m * 0.55;
        kit.bar(
            (mast, -out_m, spreader_m),
            (mast, out_m, spreader_m),
            0.05,
            SPAR,
        );
        let boom_m = roof_m + 0.55;
        let bow = (0.48 * long, 0.0, side * 1.28);
        let stay_top = (mast, 0.0, top_m - 0.1 * long);
        for left in [-1.0, 1.0] {
            let foot = (mast, left * self.half_m * 0.92, side);
            kit.bar(foot, (mast, left * out_m, spreader_m), 0.02, SPAR);
        }
        kit.bar((-0.49 * long, 0.0, side), (mast, 0.0, top_m), 0.02, SPAR);
        if let Some(boom_rad) = boom_rad {
            kit.bar(bow, stay_top, 0.02, SPAR);
            self.sets_sail(kit, boom_rad, (mast, boom_m, top_m), (bow, stay_top));
            return;
        }
        // Its boom, with the sail rolled up on it under a cover.
        let end = mast - 0.4 * long;
        kit.bar((mast, 0.0, boom_m), (end, 0.0, boom_m), 0.1, SPAR);
        kit.bar(
            (mast - 0.1, 0.0, boom_m + 0.16),
            (end + 0.25, 0.0, boom_m + 0.1),
            0.26,
            self.cloth,
        );
        // The front sail, rolled up on its stay.
        kit.bar(bow, stay_top, 0.09, self.cloth);
    }

    /// Both its sails, full of a wind that has swung the boom so far to the left, in radians,
    /// or to the right where that is less than 0. The mast is given by how far ahead it is, how
    /// high its boom is and how high its top, and the front stay by its two ends.
    fn sets_sail(
        &self,
        kit: &mut Kit<'_>,
        boom_rad: f64,
        (mast, boom_m, top_m): (f64, f64, f64),
        (bow, stay_top): (Spot, Spot),
    ) {
        let long_m = 0.42 * self.long_m;
        let lee = boom_rad.signum();
        let clew =
            |turned_rad: f64, long_m: f64| (-long_m * turned_rad.cos(), long_m * turned_rad.sin());
        let end = clew(boom_rad, long_m);
        kit.bar(
            (mast, 0.0, boom_m),
            (mast + end.0, end.1, boom_m),
            0.1,
            SPAR,
        );
        let main = |up: f64, back: f64| {
            // The leech bows out a little, and the wind twists the top of it open.
            let chord_m = long_m * (1.0 - up).powf(0.85);
            let turned_rad = boom_rad + lee * 0.22 * up;
            let (x, y) = clew(turned_rad, chord_m * back);
            let full_m = lee * chord_m * 0.45 * back * (1.0 - back);
            (
                mast - 0.06 + x + full_m * turned_rad.sin().abs(),
                y + full_m * turned_rad.cos(),
                boom_m + 0.1 + (top_m - boom_m - 0.2) * up,
            )
        };
        cloth(kit, &main, SAIL);
        let sheet = (
            mast - 0.04 * self.long_m,
            lee * self.half_m * 0.75,
            self.side_m + 0.7,
        );
        let front = |up: f64, back: f64| {
            let on = |a: f64, b: f64, share: f64| a + (b - a) * share;
            let luff = (
                on(bow.0, stay_top.0, up),
                0.0,
                on(bow.2 + 0.4, stay_top.2, up),
            );
            let leech = (
                on(sheet.0, stay_top.0, up),
                on(sheet.1, 0.0, up),
                on(sheet.2, stay_top.2, up),
            );
            let full_m = lee * (luff.0 - leech.0) * 0.5 * back * (1.0 - back);
            (
                on(luff.0, leech.0, back),
                on(luff.1, leech.1, back) + full_m,
                on(luff.2, leech.2, back),
            )
        };
        cloth(kit, &front, SAIL);
    }

    fn motors(&self, kit: &mut Kit<'_>) {
        let (long, side) = (self.long_m, self.side_m);
        self.float(kit, Some(DECK));
        let high_m = 1.1 + long * 0.05;
        let roof_m = side + high_m;
        let reach = (-0.24 * long, 0.27 * long);
        self.house(kit, reach, self.half_m * 0.78, (side * 0.98, roof_m), CABIN);
        // A roof over the open deck behind it.
        kit.block(
            (-0.4 * long, -self.half_m * 0.7, roof_m - 0.08),
            (-0.2 * long, self.half_m * 0.7, roof_m),
            CABIN,
        );
        for left in [-1.0, 1.0] {
            let at = (-0.39 * long, left * self.half_m * 0.66);
            kit.bar((at.0, at.1, side), (at.0, at.1, roof_m), 0.06, SPAR);
        }
        if long > BRIDGE_FROM_M {
            let bridge = (-0.2 * long, 0.08 * long);
            let half_m = self.half_m * 0.55;
            self.house(kit, bridge, half_m, (roof_m, roof_m + 0.8), CABIN);
            let top_m = roof_m + 2.0;
            kit.block(
                (bridge.0, -half_m, top_m),
                (bridge.1 - 0.6, half_m, top_m + 0.08),
                self.cloth,
            );
            for (along, left) in [(0.1, -1.0), (0.1, 1.0), (0.6, -1.0), (0.6, 1.0)] {
                let at = bridge.0 + (bridge.1 - bridge.0) * along;
                let left_m = left * half_m * 0.8;
                kit.bar((at, left_m, roof_m), (at, left_m, top_m), 0.05, SPAR);
            }
        }
        // The rail round its bow.
        let rail_m = 0.6;
        for left in [-1.0, 1.0] {
            let mut last: Option<(f64, f64, f64)> = None;
            for station in &STATIONS[3..] {
                let (along, out_m, up_m) = self.sheer(*station);
                let foot = (along * 0.98, left * out_m * 0.92, up_m);
                let top = (foot.0, foot.1, up_m + rail_m);
                kit.bar(foot, top, 0.03, SPAR);
                if let Some(last) = last {
                    kit.bar(last, top, 0.03, SPAR);
                }
                last = Some(top);
            }
        }
    }
}

/// Puts a boat on a berth, whose first corner is beside its stern and whose second is beside
/// its bow.
fn moored(laid: &Laid<'_>, is_seen: bool, kit_at: &mut KitAt<'_>) {
    let Some(berth) = Berth::of(laid) else {
        return;
    };
    if berth.is_open() {
        let shape = OpenBoat::default();
        kit_at(berth.open_middle(), berth.along, &mut |kit| {
            if is_seen {
                Boat::open(&shape, HULLS[0]).opens(kit, &shape, None);
                return;
            }
            let (long, half) = (shape.length_m, shape.width_m * 0.5);
            for (from, to, wide) in [(-0.5, 0.35, 1.0), (0.35, 0.5, 0.6)] {
                kit.block(
                    (from * long, -half * wide, -shape.draught_m),
                    (to * long, half * wide, shape.floor_m),
                    DECK,
                );
            }
        });
        return;
    }
    let is_sailing = berth.is_sailing;
    kit_at(berth.middle, berth.along, &mut |kit| {
        if !is_seen {
            berth.boat.stands(kit, is_sailing);
        } else if is_sailing {
            berth.boat.sails(kit, None);
        } else {
            berth.boat.motors(kit);
        }
    });
}

/// A place for a boat, and which boat it is.
struct Berth {
    /// Its middle, and the way from the stern to the bow of what lies there, one metre long.
    middle: Plan,
    along: Plan,
    is_sailing: bool,
    boat: Boat,
}

impl Berth {
    fn of(laid: &Laid<'_>) -> Option<Self> {
        let &[stern, bow, over, _] = laid.corners.as_slice() else {
            return None;
        };
        let (ahead, aside) = (
            (bow.0 - stern.0, bow.1 - stern.1),
            (over.0 - bow.0, over.1 - bow.1),
        );
        let (long_m, wide_m) = (hypot(ahead.0, ahead.1), hypot(aside.0, aside.1));
        if long_m < 1.0 || wide_m < 0.5 {
            return None;
        }
        let mut rng = SeededRng::new(seed_of(laid));
        let is_sailing = rng.next_f64() < SAILING_SHARE && long_m >= CABIN_FROM_M;
        Some(Self {
            middle: ((stern.0 + over.0) * 0.5, (stern.1 + over.1) * 0.5),
            along: (ahead.0 / long_m, ahead.1 / long_m),
            is_sailing,
            boat: Boat::drawn(&mut rng, (long_m, wide_m), is_sailing),
        })
    }

    /// Whether an open motorboat is kept there.
    fn is_open(&self) -> bool {
        let open = OpenBoat::default();
        !self.is_sailing
            && (open.length_m..OPEN_BELOW_M).contains(&self.boat.long_m)
            && self.boat.half_m * 2.0 >= open.width_m
    }

    /// Where the middle of an open boat is, which lies at the inner end.
    fn open_middle(&self) -> Plan {
        let spare_m = self.boat.long_m - OpenBoat::default().length_m;
        let ahead_m = (spare_m * 0.5 - OFF_THE_END_M).max(0.0);
        (
            self.middle.0 + self.along.0 * ahead_m,
            self.middle.1 + self.along.1 * ahead_m,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BoatPiece, OpenBoat, berthed_boats, boat_under_way, docks_mesh, docks_solid, moored_masts,
        open_boat, open_boat_in_pieces,
    };
    use crate::mesh::BuiltMesh;
    use crate::tile::{BuiltTile, GeoPoint, PavedArea, PavedKind, RoadPoint};
    use ow_geo::{Geodetic, LocalFrame, TileId};
    use ow_math::DVec3;

    /// A tile of water with an area whose corners are metres east and north of its middle.
    fn with_area(kind: PavedKind, corners: &[(f64, f64, f32)]) -> (BuiltTile, LocalFrame) {
        let id = TileId::containing(15, 33.977_f64.to_radians(), -118.449_f64.to_radians());
        let mut tile = BuiltTile::empty(id);
        let frame = LocalFrame::at(id.bounds().center());
        let outline = corners.iter().map(|&(east, north, height_m)| {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            RoadPoint {
                point: GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees()),
                height_m,
            }
        });
        let outline = outline.collect();
        tile.areas.push(PavedArea { kind, outline });
        (tile, frame)
    }

    /// The least and the most of a mesh in the frame: east, up and south.
    fn reach(mesh: &BuiltMesh, frame: &LocalFrame) -> (DVec3, DVec3) {
        let at = mesh.positions.iter().map(|p| {
            frame.to_local(mesh.center + DVec3::new(p[0].into(), p[1].into(), p[2].into()))
        });
        at.fold(
            (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)),
            |(low, high), p| (low.min(p), high.max(p)),
        )
    }

    #[test]
    fn a_dock_floats_and_its_gangway_climbs_to_the_shore() {
        let (tile, frame) = with_area(
            PavedKind::Dock,
            &[
                (0.0, 0.0, 0.5),
                (0.0, 20.0, 0.5),
                (0.0, 26.0, 2.5),
                (2.0, 26.0, 2.5),
                (2.0, 20.0, 0.5),
                (2.0, 0.0, 0.5),
            ],
        );
        let piles = super::dock_piles(&tile);
        assert_eq!(piles.len(), 1, "{piles:?}");
        for (east, north, is_under) in [(1.0, 10.0, true), (3.0, 10.0, false), (1.0, -2.0, false)] {
            let at = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            let found = super::is_under_dock(&tile.areas, at.latitude_rad, at.longitude_rad);
            assert_eq!(found, is_under, "{east} m east and {north} m north");
        }
        let mut decks = Vec::new();
        for sea_m in [0.0, 1.5] {
            let (low, high) = reach(&docks_mesh(&tile, sea_m, &[]), &frame);
            assert!((2.3..2.6 + sea_m).contains(&high.y), "{high:?}");
            assert!(low.y < -3.0, "a pile holds it: {low:?}");
            // At high water nothing stands higher than the pile.
            let over_m = high.y - sea_m - piles[0].1;
            assert!(sea_m < 1.0 || over_m.abs() < 0.02, "{high:?} {piles:?}");
            let solid = docks_solid(&tile, sea_m, &[]);
            decks.push(reach(&solid, &frame).0.y);
        }
        let risen_m = decks[1] - decks[0];
        assert!((risen_m - 1.5).abs() < 0.02, "it floats: {risen_m}");
        let (low, high) = reach(&docks_mesh(&tile, 0.0, &[]), &frame);
        assert!(
            (low.z + 26.0).abs() < 0.2 && high.x < 2.3,
            "{low:?} {high:?}"
        );
    }

    #[test]
    fn a_boat_under_way_points_ahead_with_its_sails_to_the_lee() {
        for (boom_rad, lee) in [(0.8, -1.0), (-0.8, 1.0)] {
            let mesh = boat_under_way(3, (10.0, 3.5, 0.95), Some(boom_rad));
            let reach = |axis: usize| {
                let along = mesh.positions.iter().map(|p| p[axis]);
                along.fold((f32::MAX, f32::MIN), |(low, high), v| {
                    (low.min(v), high.max(v))
                })
            };
            let (left, right) = reach(0);
            assert!((right + left) * lee > 0.5, "{left} {right}");
            assert!((10.0..15.0).contains(&reach(1).1), "{:?}", reach(1));
            assert!((-5.6..-4.6).contains(&reach(2).0), "{:?}", reach(2));
            let shape = mesh.normals.iter().all(|n| {
                let long = n.iter().map(|part| part * part).sum::<f32>();
                (long - 1.0).abs() < 1e-3
            });
            assert!(shape);
        }
        assert!(!boat_under_way(3, (12.0, 4.0, 1.2), None).is_empty());
    }

    #[test]
    fn a_boat_lies_on_its_berth_and_some_have_masts() {
        let mut masts = 0;
        for number in 0..24 {
            let east = f64::from(number) * 7.0;
            let (tile, frame) = with_area(
                PavedKind::Berth,
                &[
                    (east, 0.0, 0.0),
                    (east, 11.0, 0.0),
                    (east - 3.5, 11.0, 0.0),
                    (east - 3.5, 0.0, 0.0),
                ],
            );
            let mesh = docks_mesh(&tile, 0.0, &[]);
            let (low, high) = reach(&mesh, &frame);
            assert!(
                low.x > east - 3.7 && high.x < east + 0.2,
                "{low:?} {high:?}"
            );
            assert!(low.z > -11.3 && high.z < 0.3, "{low:?} {high:?}");
            assert!((-0.7..-0.2).contains(&low.y), "{low:?}");
            assert!((1.5..16.0).contains(&high.y), "{high:?}");
            let found = moored_masts(&tile);
            assert_eq!(found.len(), usize::from(high.y > 10.0), "{number}");
            for (foot, top_m) in found {
                let foot = frame.to_local(foot.to_ecef());
                assert!((foot.x - (east - 1.75)).abs() < 0.2, "{foot:?}");
                assert!((top_m..top_m + 2.0).contains(&high.y), "{top_m}");
            }
            masts += u32::from(high.y > 10.0);
        }
        assert!((6..19).contains(&masts), "{masts}");
    }

    #[test]
    fn an_open_boat_can_be_taken_off_its_berth() {
        let mut open = 0;
        for number in 0..24 {
            let east = f64::from(number) * 7.0;
            let berth = [
                (east, 0.0, 0.0),
                (east, 8.5, 0.0),
                (east - 2.8, 8.5, 0.0),
                (east - 2.8, 0.0, 0.0),
            ];
            let (tile, frame) = with_area(PavedKind::Berth, &berth);
            let boats = berthed_boats(&tile);
            let Some(boat) = boats.first() else {
                assert!(reach(&docks_mesh(&tile, 0.0, &[]), &frame).1.y > 2.0);
                continue;
            };
            open += 1;
            let at = frame.to_local(boat.at.to_ecef());
            assert!((at.x - east + 1.4).abs() < 0.1 && boat.heading_rad.abs() < 0.02);
            let (low, high) = reach(&docks_mesh(&tile, 0.0, &[]), &frame);
            assert!(low.z > -8.6 && high.z < 0.2, "{low:?} {high:?}");
            let bow = at.z - OpenBoat::default().length_m * 0.5;
            assert!((low.z - bow).abs() < 0.1, "{low:?} {bow}");
            assert!(docks_mesh(&tile, 0.0, &[boat.number]).is_empty());
            assert!(docks_solid(&tile, 0.0, &[boat.number]).is_empty());
        }
        assert!((5..20).contains(&open), "{open}");
        let shape = OpenBoat::default();
        let mesh = open_boat(&shape, [1.0; 4]);
        let (in_pieces, pieces) = open_boat_in_pieces(&shape, [1.0; 4]);
        assert!(in_pieces.positions.len() > mesh.positions.len());
        for piece in [
            BoatPiece::Motor,
            BoatPiece::Windscreen,
            BoatPiece::Foredeck,
            BoatPiece::Seat(3),
        ] {
            let mut vertices = pieces.iter().filter(|(it, _)| *it == piece);
            assert!(
                vertices
                    .all(|(_, range)| !range.is_empty() && range.end <= in_pieces.positions.len())
            );
            assert!(pieces.iter().any(|(it, _)| *it == piece), "{piece:?}");
        }
        let ahead = mesh.positions.iter().map(|p| p[2]).fold(0.0, f32::min);
        assert!((ahead + 3.0).abs() < 0.05, "its bow is ahead: {ahead}");
        // Its hull is seen from outside.
        let ends = mesh.positions.iter().zip(&mesh.normals);
        let sides = ends.filter(|(at, normal)| at[1] < 0.0 && normal[0].abs() > 0.8);
        let out = sides.map(|(at, normal)| at[0].abs() < 0.3 || at[0] * normal[0] > 0.0);
        let out: Vec<bool> = out.collect();
        assert!(out.len() > 8 && out.iter().all(|is_out| *is_out), "{out:?}");
    }
}
