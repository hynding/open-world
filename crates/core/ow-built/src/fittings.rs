//! What stands along a street: benches, bins, hydrants, letter boxes,
//! parking meters, bus shelters and stop signs.
//!
//! None of it is on the map. It is put where a street of its kind would
//! have it, the same for everybody who holds the same tile.

use crate::lights::{Clear, street_lights};
use crate::mesh::{BuiltMesh, ROAD_LIFT_M, Site, linear, ring};
use crate::paint::{PAINT_FROM_LEVEL, PAVEMENT_DROP_M, RoadMark, pavement};
use crate::tile::{BuiltTile, GeoPoint, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng};
use std::f64::consts::PI;

/// The number of the first thing in a tile, more than there are street
/// lights in any.
const FIRST_NUMBER: u32 = 1 << 20;
/// How far in from the kerb the middle of a thing stands, as a share of
/// the width of the pavement: in line with the street lights, with people
/// walking between them and the kerb.
const IN_FROM_KERB_SHARE: f64 = 0.72;
/// The nearest a thing stands to a road that crosses, in metres.
const CLEAR_OF_ROADS_M: f64 = 4.0;
/// The nearest a thing stands to a tree or a street light, in metres.
const CLEAR_OF_OTHERS_M: f64 = 1.6;
/// How far below the pavement a thing begins, in metres, so that none
/// floats on a slope.
const SUNK_M: f64 = 0.15;
/// The height of the middle of a stop sign and the radius of its plate,
/// in metres.
const SIGN_M: (f64, f64) = (2.3, 0.4);

/// The kinds of thing that stand along a street.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FittingKind {
    /// A seat with its back to the road's edge.
    Bench,
    /// A litter bin.
    Bin,
    /// A fire hydrant.
    Hydrant,
    /// A box to post letters in.
    LetterBox,
    /// A parking meter.
    Meter,
    /// A roof and a seat to wait for a bus under.
    BusShelter,
    /// The sign at a junction where cars must stop.
    StopSign,
}

impl FittingKind {
    /// What people call it, in a few words of plain English.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bench => "bench",
            Self::Bin => "litter bin",
            Self::Hydrant => "hydrant",
            Self::LetterBox => "letter box",
            Self::Meter => "parking meter",
            Self::BusShelter => "bus shelter",
            Self::StopSign => "stop sign",
        }
    }

    /// The colour most of it is, as sRGB.
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Hydrant => HYDRANT_YELLOW,
            Self::StopSign => SIGN_RED,
            _ => blocks(self).first().map_or(IRON, |(_, _, color)| *color),
        }
    }

    /// Roughly what it weighs, in kilograms.
    pub fn mass_kg(self) -> f64 {
        match self {
            Self::Bench => 60.0,
            Self::Bin => 45.0,
            Self::Hydrant => 90.0,
            Self::LetterBox => 100.0,
            Self::Meter => 20.0,
            Self::BusShelter => 500.0,
            Self::StopSign => 15.0,
        }
    }

    /// The length along the road, the width across it and the height of the
    /// space it takes up, in metres.
    pub fn size_m(self) -> (f64, f64, f64) {
        match self {
            Self::Bench => (1.7, 0.55, 0.85),
            Self::Bin => (0.55, 0.55, 0.95),
            Self::Hydrant => (0.34, 0.34, 0.75),
            Self::LetterBox => (0.55, 0.5, 1.25),
            Self::Meter => (0.18, 0.12, 1.4),
            Self::BusShelter => (3.4, 1.3, 2.5),
            // The plate is above whoever walks past.
            Self::StopSign => (0.08, 0.08, SIGN_M.0 + SIGN_M.1),
        }
    }
}

/// One thing that stands along a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fitting {
    /// Its number among what stands in its tile, whatever else is there: past those of the street
    /// lights, so that one list tells which of either are down.
    pub number: u32,
    /// What it is.
    pub kind: FittingKind,
    /// Where it stands.
    pub point: GeoPoint,
    /// The height of the pavement there as it is drawn, in metres above the
    /// ellipsoid.
    pub base_m: f32,
    /// The compass direction it faces, in radians clockwise from north:
    /// across the road, or for a stop sign toward the cars that come to it.
    pub heading_rad: f64,
}

/// How far apart things may stand along each side of a road, in metres, and
/// how likely each kind is where one may. What is left over is a gap.
fn along(kind: RoadKind) -> Option<(f64, &'static [(FittingKind, f64)])> {
    use FittingKind::{Bench, Bin, BusShelter, Hydrant, LetterBox, Meter};
    match kind {
        RoadKind::Major => Some((
            13.0,
            &[
                (Meter, 0.3),
                (Bin, 0.12),
                (Bench, 0.12),
                (Hydrant, 0.07),
                (LetterBox, 0.05),
                (BusShelter, 0.04),
            ],
        )),
        RoadKind::Minor => Some((
            17.0,
            &[
                (Meter, 0.22),
                (Bin, 0.1),
                (Bench, 0.07),
                (Hydrant, 0.08),
                (LetterBox, 0.05),
            ],
        )),
        RoadKind::Residential => Some((38.0, &[(Hydrant, 0.22), (LetterBox, 0.05)])),
        RoadKind::Motorway
        | RoadKind::Service
        | RoadKind::Path
        | RoadKind::Rail
        | RoadKind::Runway => None,
    }
}

fn pick(kinds: &[(FittingKind, f64)], mut drawn: f64) -> Option<FittingKind> {
    for (kind, share) in kinds {
        if drawn < *share {
            return Some(*kind);
        }
        drawn -= share;
    }
    None
}

/// What stands along the streets of a tile. `marks` are the ends of roads
/// where cars stop; those with no lights have a sign. A tile coarser than
/// level 15 has nothing.
pub fn fittings(tile: &BuiltTile, marks: &[RoadMark]) -> Vec<Fitting> {
    if tile.id.level < PAINT_FROM_LEVEL {
        return Vec::new();
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let point_at = |at: (f64, f64)| {
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        GeoPoint::new(
            foot.longitude_rad.to_degrees(),
            foot.latitude_rad.to_degrees(),
        )
    };
    let clear = Clear::new(tile, &local);
    let mut taken: Vec<(f64, f64)> = street_lights(tile)
        .iter()
        .map(|light| local(light.point))
        .collect();
    let mut found = Vec::new();
    // Counted for every place there might be something, so that a thing's
    // number does not hang on what is in the way of others.
    let mut number_of_next = FIRST_NUMBER;
    let mut next_number = || {
        number_of_next += 1;
        number_of_next - 1
    };
    let seed = (u64::from(tile.id.x) << 32) | u64::from(tile.id.y);
    for (number, road) in tile.roads.iter().enumerate() {
        let (Some((wide_m, begins_m)), Some((every_m, kinds))) =
            (pavement(road.kind), along(road.kind))
        else {
            continue;
        };
        let out_m = f64::from(road.width_m) * 0.5 + begins_m + wide_m * IN_FROM_KERB_SHARE;
        let line: Vec<(f64, f64)> = road.points.iter().map(|p| local(p.point)).collect();
        let lengths: Vec<f64> = line
            .windows(2)
            .map(|pair| match pair {
                [a, b] => (b.0 - a.0).hypot(b.1 - a.1),
                _ => 0.0,
            })
            .collect();
        let length_m: f64 = lengths.iter().sum();
        // The place `along_m` metres along the road and `out_m` to its
        // left, with the way the road runs there and its height.
        let place = |along_m: f64, out_m: f64| {
            let mut left_m = along_m;
            for ((ends, points), length) in
                line.windows(2).zip(road.points.windows(2)).zip(&lengths)
            {
                let ([a, b], [from, to]) = (ends, points) else {
                    continue;
                };
                if left_m <= *length && *length > 0.0 {
                    let share = left_m / length;
                    let way = ((b.0 - a.0) / length, (b.1 - a.1) / length);
                    let at = (
                        a.0 + way.0 * left_m - way.1 * out_m,
                        a.1 + way.1 * left_m + way.0 * out_m,
                    );
                    let height_m = from.height_m + (to.height_m - from.height_m) * share as f32;
                    return Some((at, way, height_m));
                }
                left_m -= length;
            }
            None
        };
        let base = |height_m: f32| height_m + (ROAD_LIFT_M - PAVEMENT_DROP_M) as f32;
        for mark in marks.iter().filter(|m| m.road == number && !m.crossing) {
            let its_number = next_number();
            if mark.back_m * 2.0 > length_m {
                continue;
            }
            // On the right of whoever comes to the junction.
            let (along_m, side) = if mark.at_end {
                (length_m - mark.back_m, -1.0)
            } else {
                (mark.back_m, 1.0)
            };
            if let Some((at, way, height_m)) = place(along_m, out_m * side)
                && clear.with_room(at, Some(number), 0.0, 0.5)
            {
                taken.push(at);
                found.push(Fitting {
                    number: its_number,
                    kind: FittingKind::StopSign,
                    point: point_at(at),
                    base_m: base(height_m),
                    heading_rad: (way.0 * side).atan2(way.1 * side),
                });
            }
        }
        let mut rng = SeededRng::new(seed).fork(number as u64 + 1);
        for side in [-1.0, 1.0] {
            let mut along_m = every_m * rng.range(0.3, 0.7);
            while along_m < length_m {
                let its_number = next_number();
                let kind = pick(kinds, rng.next_f64());
                let here = place(along_m, out_m * side);
                along_m += every_m * rng.range(0.8, 1.2);
                let (Some(kind), Some((at, way, height_m))) = (kind, here) else {
                    continue;
                };
                let room_m = CLEAR_OF_OTHERS_M + kind.size_m().0 * 0.5;
                let alone = taken
                    .iter()
                    .all(|other| (other.0 - at.0).hypot(other.1 - at.1) > room_m);
                if alone && clear.with_room(at, Some(number), CLEAR_OF_ROADS_M, room_m) {
                    taken.push(at);
                    found.push(Fitting {
                        number: its_number,
                        kind,
                        point: point_at(at),
                        base_m: base(height_m),
                        heading_rad: (way.1 * side).atan2(-way.0 * side),
                    });
                }
            }
        }
    }
    found
}

/// A box by its middle: metres out along the way a thing faces, metres to
/// the right of it and metres up, with its length across that way, its
/// depth along it and its height, in metres, and its colour as sRGB.
type Block = ((f64, f64, f64), (f64, f64, f64), [u8; 3]);

const TIMBER: [u8; 3] = [128, 92, 60];
const IRON: [u8; 3] = [54, 58, 60];
const STEEL: [u8; 3] = [140, 146, 150];
const GREEN: [u8; 3] = [44, 74, 58];
const BLUE: [u8; 3] = [36, 66, 128];
const GLASS: [u8; 3] = [132, 156, 164];

/// The boxes a thing is made of.
fn blocks(kind: FittingKind) -> &'static [Block] {
    match kind {
        FittingKind::Bench => &[
            ((0.0, 0.0, 0.44), (1.7, 0.45, 0.06), TIMBER),
            ((-0.22, 0.0, 0.7), (1.7, 0.05, 0.3), TIMBER),
            ((0.0, -0.65, 0.14), (0.07, 0.42, 0.58), IRON),
            ((0.0, 0.65, 0.14), (0.07, 0.42, 0.58), IRON),
        ],
        FittingKind::Bin => &[
            ((0.0, 0.0, 0.36), (0.5, 0.5, 1.02), GREEN),
            ((0.0, 0.0, 0.91), (0.56, 0.56, 0.08), IRON),
        ],
        FittingKind::LetterBox => &[
            ((0.0, 0.0, 0.58), (0.52, 0.48, 1.0), BLUE),
            ((0.0, 0.0, 1.14), (0.44, 0.4, 0.14), BLUE),
            ((0.0, 0.0, 0.0), (0.4, 0.36, 0.3), IRON),
        ],
        FittingKind::Meter => &[
            ((0.0, 0.0, 0.5), (0.05, 0.05, 1.3), STEEL),
            ((0.0, 0.0, 1.27), (0.18, 0.12, 0.28), IRON),
        ],
        FittingKind::BusShelter => &[
            ((0.0, 0.0, 2.45), (3.4, 1.4, 0.1), IRON),
            ((-0.6, 0.0, 1.2), (3.3, 0.05, 2.1), GLASS),
            ((-0.6, -1.65, 1.1), (0.08, 0.08, 2.5), STEEL),
            ((-0.6, 1.65, 1.1), (0.08, 0.08, 2.5), STEEL),
            ((-0.3, 0.0, 0.45), (2.4, 0.4, 0.06), TIMBER),
            ((-0.3, -1.0, 0.15), (0.06, 0.3, 0.6), IRON),
            ((-0.3, 1.0, 0.15), (0.06, 0.3, 0.6), IRON),
        ],
        FittingKind::StopSign => &[((0.0, 0.0, 1.2), (0.06, 0.06, 2.7), STEEL)],
        FittingKind::Hydrant => &[],
    }
}

const SIGN_RED: [u8; 3] = [188, 30, 36];
const SIGN_WHITE: [u8; 3] = [238, 238, 236];
const HYDRANT_YELLOW: [u8; 3] = [212, 172, 44];
/// The number of sides of a hydrant and of a stop sign.
const HYDRANT_SIDES: usize = 6;
const SIGN_SIDES: usize = 8;

/// Adds the shapes of those `fittings` to a tile's mesh that still stand:
/// `stands` says so for each one's number.
pub fn add_fittings(mesh: &mut BuiltMesh, fittings: &[Fitting], stands: &dyn Fn(u32) -> bool) {
    for fitting in fittings.iter().filter(|fitting| stands(fitting.number)) {
        let site = Site::at(fitting.point, f64::from(fitting.base_m));
        let heading = fitting.heading_rad;
        let (sin, cos) = heading.sin_cos();
        for ((out, right, up), (long, deep, high), color) in blocks(fitting.kind) {
            let foot = site.moved(sin * out + cos * right, cos * out - sin * right);
            let size = (*deep, *long, *high);
            add_block(mesh, &foot, (heading, 0.0, *up), size, linear(*color, 1.0));
        }
        match fitting.kind {
            FittingKind::StopSign => {
                add_plate(mesh, &site, heading, (0.04, SIGN_M.1), SIGN_WHITE);
                add_plate(mesh, &site, heading, (0.045, SIGN_M.1 * 0.9), SIGN_RED);
                add_plate(mesh, &site, heading + PI, (-0.035, SIGN_M.1), STEEL);
            }
            FittingKind::Hydrant => add_hydrant(mesh, &site, heading),
            _ => {}
        }
    }
}

/// A box about a place `up_m` metres above a site and `out_m` metres along
/// the way `heading_rad`, with its depth along that way, its length across
/// it and its height, in metres. Its faces are flat to the light.
fn add_block(
    mesh: &mut BuiltMesh,
    site: &Site,
    (heading_rad, out_m, up_m): (f64, f64, f64),
    (deep, long, high): (f64, f64, f64),
    color: [f32; 4],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let at = |(out, right): (f64, f64), up: f64| {
        let out = out_m + out * deep * 0.5;
        let right = right * long * 0.5;
        site.world(
            sin * out + cos * right,
            cos * out - sin * right,
            up_m + up * high * 0.5,
        )
    };
    // Round the sides, each from its left foot as seen from outside.
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    for (a, b) in corners.into_iter().zip(corners.into_iter().cycle().skip(1)) {
        mesh.quad([at(a, -1.0), at(b, -1.0), at(b, 1.0), at(a, 1.0)], color);
    }
    mesh.quad(corners.map(|corner| at(corner, 1.0)), color);
}

/// An eight-sided plate that faces the way `heading_rad`, `out_m` metres
/// that way from its post, and `radius_m` metres across from its middle.
fn add_plate(
    mesh: &mut BuiltMesh,
    site: &Site,
    heading_rad: f64,
    (out_m, radius_m): (f64, f64),
    color: [u8; 3],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let color = linear(color, 1.0);
    let normal = site.world(sin, cos, 0.0) - site.world(0.0, 0.0, 0.0);
    let corners: [Option<u32>; SIGN_SIDES] = std::array::from_fn(|index| {
        let angle = PI * 2.0 * (index as f64 + 0.5) / SIGN_SIDES as f64;
        // To the right of whoever the plate faces away from.
        let across = angle.cos() * radius_m;
        mesh.vertex(
            site.world(
                sin * out_m + cos * across,
                cos * out_m - sin * across,
                SIGN_M.0 + angle.sin() * radius_m,
            ),
            normal,
            color,
        )
    });
    let corner = |index: usize| corners.get(index).copied().flatten();
    for index in 1..SIGN_SIDES - 1 {
        mesh.join([corner(0), corner(index + 1), corner(index)]);
    }
}

fn add_hydrant(mesh: &mut BuiltMesh, site: &Site, turn: f64) {
    let color = linear(HYDRANT_YELLOW, 1.0);
    let rings: [[Option<u32>; HYDRANT_SIDES]; 4] =
        [(-SUNK_M, 0.13), (0.5, 0.13), (0.56, 0.16), (0.74, 0.05)]
            .map(|(up, radius)| ring(mesh, site, (up, radius, turn, 0.3), color));
    let pick = |ring: &[Option<u32>; HYDRANT_SIDES], i: usize| ring.get(i).copied().flatten();
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for index in 0..HYDRANT_SIDES {
            let next = (index + 1) % HYDRANT_SIDES;
            mesh.join([pick(low, index), pick(low, next), pick(high, next)]);
            mesh.join([pick(low, index), pick(high, next), pick(high, index)]);
        }
    }
    let caps = (turn, 0.0, 0.42);
    add_block(mesh, site, caps, (0.12, 0.4, 0.12), color);
    add_block(mesh, site, (turn, 0.15, 0.42), (0.1, 0.14, 0.14), color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tree;
    use crate::TreeKind;
    use crate::lights::tests::street;
    use ow_math::Vec3;

    fn north_m(fitting: &Fitting) -> f64 {
        (fitting.point.latitude_deg - 34.0086) * 110_900.0
    }

    fn east_m(fitting: &Fitting) -> f64 {
        (fitting.point.longitude_deg + 118.4986) * 92_300.0
    }

    fn main_road() -> BuiltTile {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        tile
    }

    #[test]
    fn a_main_road_has_things_on_both_pavements_that_face_it() {
        let tile = main_road();
        let found = fittings(&tile, &[]);
        assert!(found.len() > 12, "{}", found.len());
        assert_eq!(found, fittings(&tile, &[]));
        assert!(found.iter().any(|f| north_m(f) > 0.0));
        assert!(found.iter().any(|f| north_m(f) < 0.0));
        for (index, fitting) in found.iter().enumerate() {
            assert!(fitting.number >= FIRST_NUMBER + index as u32);
            assert!((north_m(fitting).abs() - 6.37).abs() < 0.1, "{fitting:?}");
            let toward_road = fitting.heading_rad.cos() * north_m(fitting).signum();
            assert!(toward_road < -0.99, "{fitting:?}");
        }
        let mut coarse = main_road();
        coarse.id = coarse.id.parent().unwrap();
        assert!(fittings(&coarse, &[]).is_empty());
    }

    #[test]
    fn nothing_stands_at_a_light_or_a_tree_or_in_a_side_street() {
        let mut tile = main_road();
        let whole = fittings(&tile, &[]);
        let taken = whole[0];
        tile.trees.push(Tree {
            point: taken.point,
            base_m: 12.0,
            height_m: 8.0,
            crown_radius_m: 2.0,
            kind: TreeKind::Broadleaf,
        });
        let left = fittings(&tile, &[]);
        assert!(left.iter().all(|f| f.point != taken.point));
        assert!(left.iter().any(|f| Some(f) == whole.last()));
        for light in street_lights(&tile) {
            for fitting in &whole {
                let apart_m = ((light.point.latitude_deg - fitting.point.latitude_deg) * 110_900.0)
                    .hypot((light.point.longitude_deg - fitting.point.longitude_deg) * 92_300.0);
                assert!(apart_m > CLEAR_OF_OTHERS_M, "{fitting:?}");
            }
        }
    }

    #[test]
    fn a_stop_sign_faces_whoever_comes_to_it_on_their_right() {
        let mark = |at_end, crossing| RoadMark {
            road: 0,
            at_end,
            back_m: 8.0,
            crossing,
        };
        let signs = |marks: &[RoadMark]| -> Vec<Fitting> {
            let mut found = fittings(&main_road(), marks);
            found.retain(|f| f.kind == FittingKind::StopSign);
            found
        };
        let east = signs(&[mark(true, false)]);
        assert_eq!(east.len(), 1);
        // Whoever drives east keeps south, and looks at a sign that faces
        // west.
        assert!((east_m(&east[0]) - 292.0).abs() < 1.0 && north_m(&east[0]) < 0.0);
        assert!(east[0].heading_rad.sin() < -0.99, "{east:?}");
        let west = signs(&[mark(false, false)]);
        assert!(north_m(&west[0]) > 0.0 && west[0].heading_rad.sin() > 0.99);
        assert!(signs(&[mark(true, true)]).is_empty(), "lights need no sign");
    }

    #[test]
    fn what_is_drawn_fits_the_room_it_takes_and_what_is_down_is_gone() {
        use FittingKind::{Bench, Bin, BusShelter, Hydrant, LetterBox, Meter, StopSign};
        for kind in [Bench, Bin, Hydrant, LetterBox, Meter, BusShelter, StopSign] {
            let tile = main_road();
            let fitting = Fitting {
                number: 7,
                kind,
                point: GeoPoint::new(-118.4986, 34.0086),
                base_m: 12.0,
                heading_rad: 0.6,
            };
            let mut mesh = BuiltMesh::new(&tile);
            add_fittings(&mut mesh, &[fitting], &|_| true);
            assert!(mesh.triangle_count() > 10, "{kind:?}");
            let (long, _, high) = kind.size_m();
            let top = mesh
                .positions
                .iter()
                .map(|p| Geodetic::from_ecef(mesh.center + Vec3::from_array(*p).as_dvec3()))
                .map(|at| at.height_m - 12.0)
                .fold(f64::MIN, f64::max);
            assert!((top - high).abs() < 0.08, "{kind:?} is {top} m high");
            assert!(long > 0.0 && kind.mass_kg() > 0.0);
            // Every plate and side is seen from outside: what it faces is
            // away from the thing's own middle, or the plate's post.
            for triangle in mesh.indices.chunks(3) {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
                let normal = Vec3::from_array(mesh.normals[triangle[0] as usize])
                    + Vec3::from_array(mesh.normals[triangle[1] as usize])
                    + Vec3::from_array(mesh.normals[triangle[2] as usize]);
                assert!(
                    (b - a).cross(c - a).dot(normal) > 0.0,
                    "{kind:?} is inside out"
                );
            }
            let mut gone = BuiltMesh::new(&tile);
            add_fittings(&mut gone, &[fitting], &|number| number != 7);
            assert_eq!(gone.triangle_count(), 0);
        }
    }
}
