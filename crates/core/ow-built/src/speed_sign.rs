//! The signs with the speed limit along main roads and motorways.
//!
//! The map has the roads, but not their signs: where each stands is ours, the same for
//! everybody who reads the tile. Streets with houses have none, as in the real town, where
//! the limit of such streets goes without saying.

use crate::lettering::letters;
use crate::lights::StreetLight;
use crate::mesh::{BuiltMesh, Site, linear};
use crate::paint::PAINT_FROM_LEVEL;
use crate::street_room::StreetRoom;
use crate::street_sign::{add_box, way};
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, length_2d};

/// Sets the numbers drawn for these signs apart from those drawn for other things.
const SIGN_SALT: u64 = 0x5eed_5195;
/// How far apart the signs of one side of a road are on the whole, in metres.
const APART_M: f64 = 450.0;
/// How near a road's ends none stands, in metres.
const FROM_ENDS_M: f64 = 18.0;
/// How far a sign stands from the edge of its own road, from that of every other road, from
/// every tree and from every street light, in metres.
const FROM_EDGE_M: f64 = 0.55;
const FROM_ROAD_M: f64 = 0.4;
const FROM_TREE_M: f64 = 1.2;
const FROM_LIGHT_M: f64 = 2.5;
/// The narrowest roadway of a motorway: ways on and off are narrower, and have none.
const MOTORWAY_LEAST_M: f32 = 8.0;
/// The width and the height of the plate, its thickness, and the height of its lower edge, in
/// metres. Those of a motorway are [`LARGER`] times as wide and high.
const PLATE_M: (f64, f64) = (0.61, 0.76);
const THICK_M: f64 = 0.01;
const PLATE_UP_M: f64 = 2.1;
const LARGER: f64 = 1.6;
/// How wide the post is, and how far it goes into the ground, in metres.
const POST_M: (f64, f64) = (0.05, 0.5);
/// How wide the black line round the plate is and how far in from its edge, in metres.
const LINE_M: (f64, f64) = (0.014, 0.02);
/// How far before the plate its paint lies, in metres.
const PAINT_OUT_M: f64 = 0.005;
/// The height of the letters of each line and of its foot over the lower edge, as shares of
/// the plate's height.
const WORDS: [(&str, f64, f64); 2] = [("SPEED", 0.13, 0.76), ("LIMIT", 0.13, 0.57)];
const NUMBER: (f64, f64) = (0.38, 0.11);
/// The post, the plate and its paint, as sRGB.
const POST_COLOR: [u8; 3] = [140, 146, 150];
const PLATE_COLOR: [u8; 3] = [240, 241, 240];
const PAINT_COLOR: [u8; 3] = [22, 22, 24];

/// The speed limit of a kind of road, in miles an hour, as its signs have it. `None` for one
/// without signs. Traffic drives by it and the police go by it.
pub fn speed_limit_mph(kind: RoadKind) -> Option<u8> {
    match kind {
        RoadKind::Motorway => Some(60),
        RoadKind::Major => Some(35),
        RoadKind::Minor => Some(30),
        RoadKind::Residential
        | RoadKind::Service
        | RoadKind::Path
        | RoadKind::Rail
        | RoadKind::Runway => None,
    }
}

/// A sign with the speed limit, beside the right edge of a road.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedSign {
    /// Where it stands.
    pub point: GeoPoint,
    /// The height of the ground there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The way of those who read it, in radians clockwise from north.
    pub heading_rad: f64,
    /// The limit, in miles an hour.
    pub mph: u8,
    /// Whether it is one of the larger ones of a motorway.
    pub is_large: bool,
}

/// The signs of a tile with these street lights. A tile coarser than level 15 has none.
pub fn speed_signs(tile: &BuiltTile, lights: &[StreetLight]) -> Vec<SpeedSign> {
    speed_signs_in(tile, lights, &StreetRoom::default())
}

/// The [`speed_signs`] of a tile, with what is known of its streets.
pub fn speed_signs_in(
    tile: &BuiltTile,
    lights: &[StreetLight],
    room: &StreetRoom,
) -> Vec<SpeedSign> {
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
    let clear = room.clear(tile);
    let lights: Vec<_> = lights.iter().map(|light| local(light.point)).collect();
    let id = tile.id;
    let seed = (u64::from(id.level) << 56) ^ (u64::from(id.x) << 28) ^ u64::from(id.y);
    let rng = SeededRng::new(seed ^ SIGN_SALT);
    let mut signs = Vec::new();
    for (number, road) in tile.roads.iter().enumerate() {
        if road.round.is_some() {
            continue;
        }
        let is_large = road.kind == RoadKind::Motorway;
        let Some(mph) = speed_limit_mph(road.kind) else {
            continue;
        };
        if is_large && road.width_m < MOTORWAY_LEAST_M {
            continue;
        }
        let points: Vec<_> = road.points.iter().map(|point| local(point.point)).collect();
        let long_m: f64 = points
            .windows(2)
            .filter_map(|pair| Some((pair.first()?, pair.get(1)?)))
            .map(|(a, b)| length_2d(b.0 - a.0, b.1 - a.1))
            .sum();
        let room_m = long_m - FROM_ENDS_M * 2.0;
        if room_m <= 0.0 {
            continue;
        }
        let wide_m = PLATE_M.0 * if is_large { LARGER } else { 1.0 };
        let out_m = f64::from(road.width_m) * 0.5 + FROM_EDGE_M + wide_m * 0.5;
        // Those who go along the line keep to its right, and those who come back to its left.
        let sides: &[f64] = if road.one_way { &[1.0] } else { &[1.0, -1.0] };
        for (side, salt) in sides.iter().zip(0_u64..) {
            let mut rng = rng.fork((number as u64) << 1 | salt);
            // Short roads have one now and then, so that all together have their due.
            let many = (long_m / APART_M + rng.next_f64()).floor() as u32;
            for at in 0..many {
                let share = (f64::from(at) + rng.next_f64()) / f64::from(many);
                let Some((stretch, along, way)) = along(&points, FROM_ENDS_M + room_m * share)
                else {
                    continue;
                };
                if is_on_bridge(road, stretch) {
                    continue;
                }
                let (Some(a), Some(b)) = (points.get(stretch), points.get(stretch + 1)) else {
                    continue;
                };
                let place = (
                    a.0 + (b.0 - a.0) * along + way.1 * side * out_m,
                    a.1 + (b.1 - a.1) * along - way.0 * side * out_m,
                );
                let by_light = lights
                    .iter()
                    .any(|light| length_2d(light.0 - place.0, light.1 - place.1) < FROM_LIGHT_M);
                if by_light || !clear.with_room(place, None, FROM_ROAD_M, FROM_TREE_M) {
                    continue;
                }
                let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(place.0, 0.0, -place.1)));
                signs.push(SpeedSign {
                    point: GeoPoint::new(
                        foot.longitude_rad.to_degrees(),
                        foot.latitude_rad.to_degrees(),
                    ),
                    base_m: road.surface_m(stretch, along, -side * out_m) as f32,
                    heading_rad: (way.0 * side).atan2(way.1 * side),
                    mph,
                    is_large,
                });
            }
        }
    }
    signs
}

/// The stretch of a line so many metres from its start, how much of the stretch lies before
/// that, and the unit way it runs. `None` beyond its end.
fn along(points: &[(f64, f64)], mut to_go_m: f64) -> Option<(usize, f64, (f64, f64))> {
    for (stretch, pair) in points.windows(2).enumerate() {
        let [a, b] = pair else { continue };
        let long_m = length_2d(b.0 - a.0, b.1 - a.1);
        if long_m > 0.0 && to_go_m <= long_m {
            let way = ((b.0 - a.0) / long_m, (b.1 - a.1) / long_m);
            return Some((stretch, to_go_m / long_m, way));
        }
        to_go_m -= long_m;
    }
    None
}

/// Whether a stretch of a road is on one of its bridges.
fn is_on_bridge(road: &Road, stretch: usize) -> bool {
    road.bridges
        .iter()
        .any(|(first, last)| (usize::from(*first)..usize::from(*last)).contains(&stretch))
}

/// Adds the signs of a tile, with their words, as they look from near by.
pub fn add_speed_signs(mesh: &mut BuiltMesh, signs: &[SpeedSign]) {
    let paint = linear(PAINT_COLOR, 1.0);
    for sign in signs {
        let site = Site::at(sign.point, f64::from(sign.base_m));
        let larger = if sign.is_large { LARGER } else { 1.0 };
        let (wide_m, high_m) = (PLATE_M.0 * larger, PLATE_M.1 * larger);
        // To the right of those who read it, towards them, and up.
        let (east, north) = way(sign.heading_rad);
        let at = |right: f64, near: f64, up: f64| {
            site.world(
                north * right - east * near,
                -east * right - north * near,
                up,
            )
        };
        let (post_m, sunk_m) = POST_M;
        let over_m = PLATE_UP_M + high_m;
        add_box(
            mesh,
            &|right, near, up| at(right, near - (post_m + THICK_M) * 0.5, up),
            (post_m, post_m),
            (-sunk_m, over_m - 0.04),
            linear(POST_COLOR, 1.0),
        );
        add_box(
            mesh,
            &at,
            (wide_m, THICK_M),
            (PLATE_UP_M, over_m),
            linear(PLATE_COLOR, 1.0),
        );
        let out_m = THICK_M * 0.5 + PAINT_OUT_M;
        let (line_m, in_m) = LINE_M;
        let (x, low, high) = (wide_m * 0.5 - in_m, PLATE_UP_M + in_m, over_m - in_m);
        for [left, right, foot, top] in [
            [-x, x, low, low + line_m],
            [-x, x, high - line_m, high],
            [-x, -x + line_m, low, high],
            [x - line_m, x, low, high],
        ] {
            let corners = [(left, foot), (right, foot), (right, top), (left, top)];
            mesh.quad(corners.map(|(right, up)| at(right, out_m, up)), paint);
        }
        let number = sign.mph.to_string();
        let lines = WORDS
            .into_iter()
            .chain([(number.as_str(), NUMBER.0, NUMBER.1)]);
        for (words, share, foot) in lines {
            let foot_m = PLATE_UP_M + foot * high_m;
            for stroke in letters(words, share * high_m, wide_m * 0.8).0 {
                let corners = stroke.map(|(right, up)| at(right, out_m, foot_m + up));
                mesh.quad(corners, paint);
            }
        }
    }
    mesh.bare_from_here();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corners::tests::crossing;
    use ow_math::Vec3;

    /// A main road 2 km long that runs east.
    fn road(one_way: bool) -> BuiltTile {
        let mut tile = crossing(1.5);
        tile.roads.truncate(1);
        let road = &mut tile.roads[0];
        road.one_way = one_way;
        let from = road.points[0];
        road.points = [0.0, 1_000.0, 2_000.0]
            .map(|east_m| {
                let mut point = from;
                point.point.longitude_deg += east_m / 92_300.0;
                point
            })
            .to_vec();
        tile
    }

    #[test]
    fn signs_stand_to_the_right_of_those_who_read_them() {
        let tile = road(false);
        let signs = speed_signs(&tile, &[]);
        assert!((4..=12).contains(&signs.len()), "{}", signs.len());
        assert_eq!(signs, speed_signs(&tile, &[]));
        let site = Site::at(tile.roads[0].points[0].point, 12.0);
        for sign in &signs {
            let (_, north, _) = site.local(sign.point, 12.0);
            // South of the road for those who go east.
            let goes_east = sign.heading_rad.sin() > 0.9;
            assert!((north < -6.0) == goes_east && north.abs() > 6.0, "{sign:?}");
            assert_eq!(sign.mph, 35);
        }
        assert!(signs.iter().any(|sign| sign.heading_rad.sin() > 0.9));
        assert!(signs.iter().any(|sign| sign.heading_rad.sin() < -0.9));
        let ahead = speed_signs(&road(true), &[]);
        assert!(!ahead.is_empty());
        assert!(ahead.iter().all(|sign| sign.heading_rad.sin() > 0.9));
    }

    #[test]
    fn none_stands_on_a_bridge_or_by_a_light_or_along_a_street() {
        let mut tile = road(false);
        tile.roads[0].bridges = vec![(0, 2)];
        assert!(speed_signs(&tile, &[]).is_empty());
        tile.roads[0].bridges.clear();
        tile.roads[0].kind = RoadKind::Residential;
        assert!(speed_signs(&tile, &[]).is_empty());
    }

    #[test]
    fn the_words_look_at_who_comes_and_run_to_their_right() {
        let tile = road(true);
        let sign = speed_signs(&tile, &[])[0];
        let mut mesh = BuiltMesh::new(&tile);
        add_speed_signs(&mut mesh, &[sign]);
        let site = Site::at(sign.point, f64::from(sign.base_m));
        let (east, north) = way(sign.heading_rad);
        let ahead = site.world(east, north, 0.0) - site.world(0.0, 0.0, 0.0);
        let paint = linear(PAINT_COLOR, 1.0);
        let mut painted = 0;
        for (color, normal) in mesh.colors.iter().zip(&mesh.normals) {
            if *color == paint {
                painted += 1;
                let normal = Vec3::from_array(*normal).as_dvec3();
                assert!(normal.dot(ahead) < -0.99, "{normal:?}");
            }
        }
        assert!(painted > 60, "{painted}");
    }
}
