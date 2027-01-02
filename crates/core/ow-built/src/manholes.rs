//! The iron covers in the streets, which somebody can lift and climb down under.
//!
//! They are the ones that are drawn on the asphalt, so whoever draws a street and whoever goes
//! down know of the same ones.

use crate::holes::is_on_bridge;
use crate::mesh::ROAD_LIFT_M;
use crate::paint::{covers_on, streets_of};
use crate::tile::{BuiltTile, GeoPoint, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// How far a cover reaches from its middle, in metres.
pub const MANHOLE_M: f64 = crate::worn::COVER_M;

/// What lies under an iron cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Pipe {
    /// A storm drain, which the rain runs off through.
    #[default]
    Drain,
    /// A sewer main, which takes what comes out of the houses.
    Sewer,
}

impl Pipe {
    /// What lies under the covers of a road: the mains that are large enough for somebody to
    /// walk through run under the larger streets, and under the others are storm drains.
    pub fn under(kind: RoadKind) -> Self {
        match kind {
            RoadKind::Major | RoadKind::Minor => Self::Sewer,
            _ => Self::Drain,
        }
    }

    /// How deep the floor of a chamber of this kind lies under its cover, and at the most where
    /// the ground dips between two, in metres. Sewers go under the storm drains.
    pub fn deep_m(self) -> (f64, f64) {
        match self {
            Self::Drain => (4.2, 9.0),
            Self::Sewer => (6.6, 11.4),
        }
    }
}

/// An iron cover in a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Manhole {
    /// Its middle.
    pub point: GeoPoint,
    /// The height of the road there, in metres above the ellipsoid.
    pub height_m: f64,
    /// The road's number in its tile.
    pub road: usize,
    /// How far along the road's centre line it is, in metres.
    pub along_m: f64,
    /// The compass direction the road runs in there, in radians.
    pub heading_rad: f64,
    /// What lies under it.
    pub pipe: Pipe,
}

/// How long the drain between two covers is at the most, in metres, and how far apart in the
/// compass the drains that meet under one have to go off, in radians.
const LINK_M: f64 = 130.0;
const LINKS_APART_RAD: f64 = 1.25;
/// The most drains that meet under one cover.
pub const MOST_LINKS: usize = 3;
/// How near the ends of two roads are that meet, in metres.
const MEET_M: f64 = 2.0;

/// Which covers have a drain or a sewer from one to the other that somebody can walk through, by their
/// places in `covers`, as [`manholes`] found them: each and the next along its road, and where
/// roads meet, the last of the one and the first of the other. No drain leads into a sewer.
pub fn drains_between(tile: &BuiltTile, covers: &[Manhole]) -> Vec<(usize, usize)> {
    let frame = LocalFrame::at(tile.id.bounds().center());
    let plan = |point: GeoPoint| {
        let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
        let at = frame.to_local(at.to_ecef());
        (at.x, -at.z)
    };
    let places: Vec<(f64, f64)> = covers.iter().map(|cover| plan(cover.point)).collect();
    let mut wanted: Vec<(f64, usize, usize)> = Vec::new();
    let mut want = |from: usize, to: usize, aside_m: f64| {
        let (Some(a), Some(b)) = (places.get(from), places.get(to)) else {
            return;
        };
        let far_m = (a.0 - b.0).hypot(a.1 - b.1);
        let pipe = |cover: usize| covers.get(cover).map(|cover| cover.pipe);
        if far_m <= LINK_M && from != to && pipe(from) == pipe(to) {
            wanted.push((far_m + aside_m, from.min(to), from.max(to)));
        }
    };
    // The outermost covers of each road, with the end of the road that each is nearest to.
    let mut ends: Vec<((f64, f64), usize)> = Vec::new();
    let mut first = 0;
    for road in covers.chunk_by(|a, b| a.road == b.road) {
        let last = first + road.len() - 1;
        for from in first..last {
            want(from, from + 1, 0.0);
        }
        let points = road.first().and_then(|cover| tile.roads.get(cover.road));
        if let Some(points) = points.map(|road| &road.points)
            && let (Some(begins), Some(finishes)) = (points.first(), points.last())
        {
            ends.push((plan(begins.point), first));
            ends.push((plan(finishes.point), last));
        }
        first = last + 1;
    }
    for (index, (at, cover)) in ends.iter().enumerate() {
        for (other_at, other) in ends.iter().skip(index + 1) {
            if (at.0 - other_at.0).hypot(at.1 - other_at.1) < MEET_M {
                // Those along one road come first.
                want(*cover, *other, LINK_M);
            }
        }
    }
    wanted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    wanted.dedup();
    let mut goes_off: Vec<Vec<f64>> = vec![Vec::new(); covers.len()];
    let mut links = Vec::new();
    for (_, from, to) in wanted {
        let (Some(a), Some(b)) = (places.get(from), places.get(to)) else {
            continue;
        };
        let way_rad = (b.0 - a.0).atan2(b.1 - a.1);
        let back_rad = way_rad + std::f64::consts::PI;
        let has_room = |cover: usize, rad: f64| {
            goes_off.get(cover).is_some_and(|others| {
                let apart = |other: &f64| ow_math::wrap_angle(rad - other).abs() > LINKS_APART_RAD;
                others.len() < MOST_LINKS && others.iter().all(apart)
            })
        };
        if has_room(from, way_rad) && has_room(to, back_rad) {
            for (cover, rad) in [(from, way_rad), (to, back_rad)] {
                if let Some(others) = goes_off.get_mut(cover) {
                    others.push(rad);
                }
            }
            links.push((from, to));
        }
    }
    links
}

/// The covers in the streets of a tile, road by road and one after another along each. Bridges
/// have none.
pub fn manholes(tile: &BuiltTile) -> Vec<Manhole> {
    let frame = LocalFrame::at(tile.id.bounds().center());
    let (way, roads, _) = streets_of(tile, &frame);
    let mut found = Vec::new();
    for (number, (road, laid)) in tile.roads.iter().zip(&roads).enumerate() {
        let Some(laid) = laid else { continue };
        for (along_m, left_m) in covers_on((number, road, laid), &way) {
            let Some(here) = laid.at(along_m) else {
                continue;
            };
            if is_on_bridge(road, laid, along_m) {
                continue;
            }
            let (at, height_m) = here.beside(left_m);
            let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
            found.push(Manhole {
                point: GeoPoint::new(
                    foot.longitude_rad.to_degrees(),
                    foot.latitude_rad.to_degrees(),
                ),
                height_m: height_m + ROAD_LIFT_M,
                road: number,
                along_m,
                // Left of a road that runs north is west.
                heading_rad: here.left.1.atan2(-here.left.0),
                pipe: Pipe::under(road.kind),
            });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::mesh::linear;
    use crate::tile::RoadKind;
    use crate::worn::IRON_COLOR;

    #[test]
    fn a_street_has_covers_where_they_are_drawn_and_a_motorway_none() {
        let mut tile = street();
        let points = &mut tile.roads[0].points;
        points[2].point.longitude_deg = points[0].point.longitude_deg + 900.0 / 92_300.0;
        let covers = manholes(&tile);
        assert!((7..30).contains(&covers.len()), "{}", covers.len());
        assert!(covers.is_sorted_by(|a, b| a.along_m + 30.0 < b.along_m));
        let mesh = crate::streets_mesh(&tile, &[]);
        let iron = linear(IRON_COLOR, 1.0);
        let drawn: Vec<DVec3> = (mesh.positions.iter().zip(&mesh.colors))
            .filter(|(_, color)| **color == iron)
            .map(|(at, _)| mesh.center + ow_math::Vec3::from_array(*at).as_dvec3())
            .collect();
        assert!(!drawn.is_empty());
        for cover in &covers {
            let point = cover.point;
            let at =
                Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, cover.height_m);
            let at = at.to_ecef();
            let near = drawn.iter().filter(|it| it.distance(at) < MANHOLE_M + 0.1);
            assert!(near.count() >= 9, "nothing drawn at {cover:?}");
        }
        tile.roads[0].kind = RoadKind::Motorway;
        assert!(manholes(&tile).is_empty());
    }
    #[test]
    fn drains_go_from_cover_to_cover_and_round_the_corner_where_roads_meet() {
        let mut tile = street();
        let points = &mut tile.roads[0].points;
        points[2].point.longitude_deg = points[0].point.longitude_deg + 900.0 / 92_300.0;
        let corner = points[2];
        let mut north = tile.roads[0].clone();
        north.points = vec![corner, corner];
        north.points[1].point.latitude_deg += 700.0 / 110_900.0;
        tile.roads.push(north);
        let covers = manholes(&tile);
        let on_first = covers.iter().filter(|cover| cover.road == 0).count();
        assert!(on_first > 5 && covers.len() > on_first + 4, "{covers:?}");
        let links = drains_between(&tile, &covers);
        for from in (0..covers.len() - 1).filter(|from| from + 1 != on_first) {
            assert!(links.contains(&(from, from + 1)), "{from} in {links:?}");
        }
        let joins = |(a, b): &&(usize, usize)| (*a < on_first) != (*b < on_first);
        assert!(links.iter().filter(joins).count() <= 1);
        for cover in 0..covers.len() {
            let met = links.iter().filter(|(a, b)| *a == cover || *b == cover);
            assert!(met.count() <= MOST_LINKS);
        }
        // Under a larger street there is a sewer, and no storm drain leads into it.
        tile.roads[1].kind = RoadKind::Major;
        let covers = manholes(&tile);
        let links = drains_between(&tile, &covers);
        assert!(links.iter().any(|(a, _)| covers[*a].pipe == Pipe::Sewer));
        assert!(links.iter().any(|(a, _)| covers[*a].pipe == Pipe::Drain));
        for (a, b) in links {
            assert_eq!(covers[a].pipe, covers[b].pipe);
        }
    }
}
