//! The signs with the names of two streets where they cross.
//!
//! The map says where streets with different names meet. On which corner the post stands
//! is ours, the same for everybody who reads the tile.

use crate::lettering::letters;
use crate::lights::Clear;
use crate::mesh::{BuiltMesh, Site, linear};
use crate::paint::PAINT_FROM_LEVEL;
use crate::tile::{BuiltTile, Crossroads, GeoPoint};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// How far from the middle of a crossing a post is looked for, nearest and farthest, and in
/// what steps, in metres.
const OUT_M: (f64, f64) = (4.0, 20.0);
const OUT_STEP_M: f64 = 0.5;
/// How far a post stands from the edge of every road and from every tree, in metres.
const FROM_ROAD_M: f64 = 0.7;
const FROM_TREE_M: f64 = 0.9;
/// The height and the thickness of the post, and how far it goes into the ground, in metres.
const POST_M: (f64, f64, f64) = (3.25, 0.06, 0.5);
/// The heights of the middles of the two blades, in metres.
const BLADES_UP_M: [f64; 2] = [2.82, 3.1];
/// The height and the thickness of a blade, the height of its letters, how much longer it is
/// than its name, and the longest a name may be, in metres.
const BLADE_M: (f64, f64) = (0.23, 0.02);
const LETTER_M: f64 = 0.125;
const LONGER_M: f64 = 0.16;
const NAME_M: f64 = 1.5;
/// How far before a blade its letters lie, in metres.
const PAINT_OUT_M: f64 = 0.006;
/// The post, the blade and the letters, as sRGB.
const POST_COLOR: [u8; 3] = [140, 146, 150];
const BLADE_COLOR: [u8; 3] = [28, 62, 128];
const LETTER_COLOR: [u8; 3] = [244, 246, 248];

/// A post with the names of the two streets that cross by it.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetSign {
    /// Where it stands.
    pub point: GeoPoint,
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The name of each street and the way it runs there, in radians clockwise from north.
    pub names: [(String, f64); 2],
}

/// How the last word of a street's name is written on a sign.
const SHORT: [(&str, &str); 14] = [
    ("Avenue", "Ave"),
    ("Boulevard", "Blvd"),
    ("Circle", "Cir"),
    ("Court", "Ct"),
    ("Drive", "Dr"),
    ("Highway", "Hwy"),
    ("Lane", "Ln"),
    ("Parkway", "Pkwy"),
    ("Place", "Pl"),
    ("Road", "Rd"),
    ("Square", "Sq"),
    ("Street", "St"),
    ("Terrace", "Ter"),
    ("Trail", "Trl"),
];

/// A street's name as a sign has it, such as Main St.
fn short_of(name: &str) -> String {
    let Some((first, last)) = name.rsplit_once(' ') else {
        return name.to_owned();
    };
    match SHORT.iter().find(|(long, _)| *long == last) {
        Some((_, short)) => format!("{first} {short}"),
        None => name.to_owned(),
    }
}

/// The unit way of a direction clockwise from north, as metres east and north.
fn way(heading_rad: f64) -> (f64, f64) {
    (heading_rad.sin(), heading_rad.cos())
}

/// The signs of a tile. A tile coarser than level 15 has none.
pub fn street_signs(tile: &BuiltTile) -> Vec<StreetSign> {
    if tile.id.level < PAINT_FROM_LEVEL || tile.crossroads.is_empty() {
        return Vec::new();
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let clear = Clear::new(tile, &local);
    let sign = |crossing: &Crossroads| {
        let middle = local(crossing.point);
        let [a, b] =
            [0, 1].map(|street: usize| way(crossing.names.get(street).map_or(0.0, |name| name.1)));
        // The four corners lie half way between the two streets.
        let corners = [(1.0, 1.0), (-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0)];
        let steps = ((OUT_M.1 - OUT_M.0) / OUT_STEP_M) as u32;
        let at = (0..=steps).find_map(|step| {
            let out_m = OUT_M.0 + f64::from(step) * OUT_STEP_M;
            corners.iter().find_map(|(one, other)| {
                let way = (a.0 * one + b.0 * other, a.1 * one + b.1 * other);
                let long = way.0.hypot(way.1).max(1e-6);
                let at = (
                    middle.0 + way.0 / long * out_m,
                    middle.1 + way.1 / long * out_m,
                );
                clear
                    .with_room(at, None, FROM_ROAD_M, FROM_TREE_M)
                    .then_some(at)
            })
        })?;
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        Some(StreetSign {
            point: GeoPoint::new(
                foot.longitude_rad.to_degrees(),
                foot.latitude_rad.to_degrees(),
            ),
            base_m: crossing.height_m,
            names: crossing.names.clone(),
        })
    };
    tile.crossroads.iter().filter_map(sign).collect()
}

/// Adds the six sides of a box round a place, in metres along a way, to its right and up.
fn add_box(
    mesh: &mut BuiltMesh,
    at: &dyn Fn(f64, f64, f64) -> DVec3,
    (long, wide): (f64, f64),
    (low, high): (f64, f64),
    color: [f32; 4],
) {
    let (l, w) = (long * 0.5, wide * 0.5);
    let ring = [(-l, -w), (-l, w), (l, w), (l, -w)];
    for (index, a) in ring.iter().enumerate() {
        let b = ring[(index + 1) % ring.len()];
        mesh.quad(
            [
                at(b.0, b.1, low),
                at(a.0, a.1, low),
                at(a.0, a.1, high),
                at(b.0, b.1, high),
            ],
            color,
        );
    }
    let [a, b, c, d] = ring;
    mesh.quad(
        [d, c, b, a].map(|(along, right)| at(along, right, high)),
        color,
    );
    mesh.quad(
        [a, b, c, d].map(|(along, right)| at(along, right, low)),
        color,
    );
}

/// Adds the signs of a tile, with their letters, as they look from near by.
pub fn add_street_signs(mesh: &mut BuiltMesh, signs: &[StreetSign]) {
    let letter_color = linear(LETTER_COLOR, 1.0);
    for sign in signs {
        let site = Site::at(sign.point, f64::from(sign.base_m));
        let (high_m, thick_m, sunk_m) = POST_M;
        add_box(
            mesh,
            &|along, right, up| site.world(right, along, up),
            (thick_m, thick_m),
            (-sunk_m, high_m),
            linear(POST_COLOR, 1.0),
        );
        for ((name, heading_rad), up_m) in sign.names.iter().zip(BLADES_UP_M) {
            let (east, north) = way(*heading_rad);
            // Along the street, to the right of that, and up.
            let at = |along: f64, right: f64, up: f64| {
                site.world(
                    east * along + north * right,
                    north * along - east * right,
                    up,
                )
            };
            let (strokes, long_m) = letters(&short_of(name), LETTER_M, NAME_M);
            let (blade_m, sheet_m) = BLADE_M;
            add_box(
                mesh,
                &at,
                (long_m + LONGER_M, sheet_m),
                (up_m - blade_m * 0.5, up_m + blade_m * 0.5),
                linear(BLADE_COLOR, 1.0),
            );
            // On both faces: who looks at the right one sees the way run to the right.
            for side in [1.0, -1.0] {
                let out_m = side * (sheet_m * 0.5 + PAINT_OUT_M);
                for stroke in &strokes {
                    let corners = stroke
                        .map(|(across, up)| at(across * side, out_m, up_m - LETTER_M * 0.5 + up));
                    mesh.quad(corners, letter_color);
                }
            }
        }
    }
    mesh.bare_from_here();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    fn town() -> BuiltTile {
        let mut tile = sample();
        let at = tile.roads[0].points[0];
        tile.crossroads = vec![Crossroads {
            point: at.point,
            height_m: at.height_m,
            names: [
                ("Ocean Avenue".to_owned(), 0.6),
                ("Wilshire Boulevard".to_owned(), 0.6 + 1.5),
            ],
        }];
        tile
    }

    #[test]
    fn a_sign_stands_on_a_corner_clear_of_the_roads() {
        let tile = town();
        let signs = street_signs(&tile);
        assert_eq!(signs.len(), 1);
        let site = Site::at(tile.crossroads[0].point, 0.0);
        let (east, north, _) = site.local(signs[0].point, 0.0);
        let out_m = east.hypot(north);
        assert!((OUT_M.0 - 0.1..=OUT_M.1 + 0.1).contains(&out_m), "{out_m}");
        assert_eq!(street_signs(&tile), signs);
    }

    #[test]
    fn a_sign_has_the_short_word_for_a_street() {
        assert_eq!(short_of("Santa Monica Boulevard"), "Santa Monica Blvd");
        assert_eq!(short_of("Broadway"), "Broadway");
        assert_eq!(short_of("Avenue Mirasol"), "Avenue Mirasol");
    }

    #[test]
    fn both_faces_of_a_blade_are_lettered_and_every_face_looks_outward() {
        let signs = street_signs(&town());
        let mut mesh = BuiltMesh::new(&town());
        add_street_signs(&mut mesh, &signs);
        let white = linear(LETTER_COLOR, 1.0);
        let site = Site::at(signs[0].point, f64::from(signs[0].base_m));
        let axis = site.world(0.0, 0.0, 0.0);
        let up = (site.world(0.0, 0.0, 1.0) - axis).normalize_or(DVec3::ZERO);
        let mut faces = Vec::new();
        for (index, color) in mesh.colors.iter().enumerate() {
            if *color != white {
                continue;
            }
            let normal = Vec3::from_array(mesh.normals[index]).as_dvec3();
            assert!(normal.dot(up).abs() < 1e-3);
            let here = mesh.center + Vec3::from_array(mesh.positions[index]).as_dvec3() - axis;
            // A letter is on the side of the post that it faces.
            assert!(here.dot(normal) > 0.0);
            if !faces.iter().any(|face: &DVec3| face.dot(normal) > 0.99) {
                faces.push(normal);
            }
        }
        assert_eq!(faces.len(), 4);
    }
}
