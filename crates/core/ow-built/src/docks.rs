//! The floating docks of a harbour and the boats that are moored at them.
//!
//! The map has where each dock is, and the data has the water beside it that a boat is kept
//! on. Which boat that is comes from the place, so everybody who holds the tile sees the same
//! boats.
//!
//! All of it goes up and down with the tide, so it is a mesh of its own that is made for a
//! level of the sea. A gangway from the shore turns with it.

use crate::car_park::{Laid, each_area, point_at};
use crate::grounds::{Kit, KitAt, seed_of};
use crate::mesh::{BuiltMesh, Site};
use crate::paint::Plan;
use crate::tile::{BuiltTile, GeoPoint, PavedKind};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng, Vec3};

/// How thick a floating dock is, in metres.
const DOCK_THICK_M: f64 = 0.55;
/// How high the piles that hold a dock in its place stand over it, how deep they go under it,
/// and how thick they are, in metres.
const PILE_M: (f64, f64, f64) = (1.7, 5.0, 0.3);
/// How high over its water a dock floats at most, in metres, for it to have a pile: a gangway
/// has none.
const AFLOAT_M: f32 = 0.7;
/// A dock narrower than this, in metres, is one that boats lie at.
const NARROW_M: f64 = 2.0;
/// How high the deck of a dock is over the sea at least, in metres.
const DECK_M: f64 = 0.5;
/// The box for power and water at the end of a dock: how wide and how high, in metres.
const POWER_BOX_M: (f64, f64) = (0.22, 0.9);

/// The share of the boats that sail.
const SAILING_SHARE: f64 = 0.55;
/// The shortest boat with a cabin, in metres.
const CABIN_FROM_M: f64 = 6.5;
/// The shortest motorboat that is steered from its roof, in metres.
const BRIDGE_FROM_M: f64 = 11.0;
/// How high a mast is for each metre of the boat.
const MAST_SHARE: f64 = 1.25;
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

/// Whether a tile has docks or boats.
pub fn has_docks(tile: &BuiltTile) -> bool {
    tile.areas.iter().any(|area| area.kind.is_afloat())
}

/// The docks and the boats of a tile with the sea so high, in metres above the ellipsoid.
pub fn docks_mesh(tile: &BuiltTile, sea_m: f64) -> BuiltMesh {
    afloat(tile, sea_m, true)
}

/// What there is to stand on and to run into of them: simpler than what is drawn.
pub fn docks_solid(tile: &BuiltTile, sea_m: f64) -> BuiltMesh {
    afloat(tile, sea_m, false)
}

fn afloat(tile: &BuiltTile, sea_m: f64, is_seen: bool) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    if !has_docks(tile) {
        return mesh;
    }
    each_area(tile, &mut |_, laid, frame| {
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
            PavedKind::Berth => moored(laid, is_seen, &mut kit_at),
            _ => {}
        }
    });
    mesh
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
            let (a, b) = (left.0.0, right.0.0);
            let is_narrow = (b.0 - a.0).hypot(b.1 - a.1) < NARROW_M;
            // A narrow one begins on the deck of the one it leads off.
            if !is_seen || !left.1 || !right.1 || (is_narrow && !is_last) {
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
                (post.0 + wide, post.1 + wide, post.2 + over_m + 0.12),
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
    let origin = GeoPoint::new(0.0, 0.0);
    let mut mesh = BuiltMesh::new(&BuiltTile::empty(TileId::containing(15, 0.0, 0.0)));
    let (long_m, wide_m, deck_m) = shape;
    let mut rng = SeededRng::new(seed);
    let mut boat = Boat::drawn(&mut rng, (long_m, wide_m), boom_rad.is_some());
    boat.side_m = deck_m;
    let mut kit = Kit {
        mesh: &mut mesh,
        site: Site::at(origin, 0.0),
        along: (0.0, 1.0),
    };
    if boom_rad.is_some() {
        boat.sails(&mut kit, boom_rad);
    } else {
        boat.motors(&mut kit);
    }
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

    /// Its hull and its deck.
    fn float(&self, kit: &mut Kit<'_>, deck: [f32; 4]) {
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
                kit.face([left(q), left(p), left(s), left(r)], color);
                kit.face([right(p), right(q), right(r), right(s)], color);
            }
            let [p, q] = [self.sheer(a), self.sheer(b)];
            kit.face([right(p), right(q), left(q), left(p)], deck);
        }
        let stern = STATIONS[0];
        let [high, low] = [self.sheer(stern), self.down(stern, 1.0)];
        kit.face([left(high), right(high), right(low), left(low)], self.hull);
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
        self.float(kit, DECK);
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
        let (mast, top_m) = (0.1 * long, side + long * MAST_SHARE);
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
        if long < CABIN_FROM_M {
            // Open, with a windscreen and a motor on its stern.
            self.float(kit, DECK);
            let glass = |along: f64, left: f64, up: f64| (along, left * self.half_m * 0.7, up);
            kit.sheet(
                [
                    glass(0.12 * long, -1.0, side),
                    glass(0.12 * long, 1.0, side),
                    glass(0.06 * long, 1.0, side + 0.45),
                    glass(0.06 * long, -1.0, side + 0.45),
                ],
                GLASS,
            );
            for seat in [-0.05, -0.28] {
                kit.block(
                    (seat * long, -self.half_m * 0.6, side),
                    (seat * long - 0.4, self.half_m * 0.6, side + 0.35),
                    self.cloth,
                );
            }
            kit.block(
                (-0.5 * long - 0.45, -0.18, -DRAUGHT_M),
                (-0.5 * long - 0.02, 0.18, side + 0.45),
                GLASS,
            );
            return;
        }
        self.float(kit, DECK);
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
    let &[stern, bow, over, _] = laid.corners.as_slice() else {
        return;
    };
    let (ahead, aside) = (
        (bow.0 - stern.0, bow.1 - stern.1),
        (over.0 - bow.0, over.1 - bow.1),
    );
    let (long_m, wide_m) = (ahead.0.hypot(ahead.1), aside.0.hypot(aside.1));
    if long_m < 1.0 || wide_m < 0.5 {
        return;
    }
    let mut rng = SeededRng::new(seed_of(laid));
    let is_sailing = rng.next_f64() < SAILING_SHARE && long_m >= CABIN_FROM_M;
    let boat = Boat::drawn(&mut rng, (long_m, wide_m), is_sailing);
    let middle = ((stern.0 + over.0) * 0.5, (stern.1 + over.1) * 0.5);
    let along = (ahead.0 / long_m, ahead.1 / long_m);
    kit_at(middle, along, &mut |kit| {
        if !is_seen {
            boat.stands(kit, is_sailing);
        } else if is_sailing {
            boat.sails(kit, None);
        } else {
            boat.motors(kit);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{boat_under_way, docks_mesh, docks_solid};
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
        let mut decks = Vec::new();
        for sea_m in [0.0, 1.5] {
            let (low, high) = reach(&docks_mesh(&tile, sea_m), &frame);
            assert!((2.3..2.6 + sea_m).contains(&high.y), "{high:?}");
            assert!(low.y < -3.0, "a pile holds it: {low:?}");
            let solid = docks_solid(&tile, sea_m);
            decks.push(reach(&solid, &frame).0.y);
        }
        let risen_m = decks[1] - decks[0];
        assert!((risen_m - 1.5).abs() < 0.02, "it floats: {risen_m}");
        let (low, high) = reach(&docks_mesh(&tile, 0.0), &frame);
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
            let mesh = docks_mesh(&tile, 0.0);
            let (low, high) = reach(&mesh, &frame);
            assert!(
                low.x > east - 3.7 && high.x < east + 0.2,
                "{low:?} {high:?}"
            );
            assert!(low.z > -11.3 && high.z < 0.3, "{low:?} {high:?}");
            assert!((-0.7..-0.2).contains(&low.y), "{low:?}");
            assert!((1.5..16.0).contains(&high.y), "{high:?}");
            masts += u32::from(high.y > 10.0);
        }
        assert!((6..19).contains(&masts), "{masts}");
    }
}
