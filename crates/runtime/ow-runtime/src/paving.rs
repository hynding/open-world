//! Where the ground of a map is paved.

use crate::play::inside_footprint;
use ow_built::{Building, GeoPoint, Road, RoadKind, laid_over_m};
use ow_geo::Geodetic;
use ow_math::hypot;
use std::f64::consts::PI;

/// How far a pavement reaches from the side of a street, in metres, and how
/// far from a building the ground is still paved.
const PAVED_BESIDE_M: f64 = 3.2;
const PAVED_ABOUT_M: f64 = 4.0;

/// How far a point is from the line between two others, all in metres east
/// and north.
pub(crate) fn from_line_m(point: (f64, f64), from: (f64, f64), to: (f64, f64)) -> f64 {
    beside_line(point, from, to).0
}

/// The same, with how far along the line it is there, as a share of it.
pub(crate) fn beside_line(point: (f64, f64), from: (f64, f64), to: (f64, f64)) -> (f64, f64) {
    let way = (to.0 - from.0, to.1 - from.1);
    let length2 = way.0 * way.0 + way.1 * way.1;
    let off = (point.0 - from.0, point.1 - from.1);
    let along = if length2 > 0.0 {
        ((off.0 * way.0 + off.1 * way.1) / length2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (hypot(off.0 - way.0 * along, off.1 - way.1 * along), along)
}

/// Turns places on the map into metres east and north of one of them, near
/// enough for what is within a few hundred metres.
#[derive(Clone, Copy)]
pub(crate) struct Flat {
    longitude_deg: f64,
    latitude_deg: f64,
    metres_east: f64,
    metres_north: f64,
}

impl Flat {
    pub(crate) fn around(place: Geodetic) -> Self {
        let metres_north = ow_geo::WGS84_A_M * PI / 180.0;
        Self {
            longitude_deg: place.longitude_rad.to_degrees(),
            latitude_deg: place.latitude_rad.to_degrees(),
            metres_east: metres_north * place.latitude_rad.cos(),
            metres_north,
        }
    }

    pub(crate) fn of(&self, point: GeoPoint) -> (f64, f64) {
        (
            (point.longitude_deg - self.longitude_deg) * self.metres_east,
            (point.latitude_deg - self.latitude_deg) * self.metres_north,
        )
    }

    pub(crate) fn back(&self, east_m: f64, north_m: f64) -> (f64, f64) {
        (
            (self.latitude_deg + north_m / self.metres_north).to_radians(),
            (self.longitude_deg + east_m / self.metres_east).to_radians(),
        )
    }
}

/// Whether the middle of `flat` is on one of these roads or on a pavement beside
/// it. The bed of a railway is no road.
pub(crate) fn is_road_at<'a>(roads: impl IntoIterator<Item = &'a Road>, flat: &Flat) -> bool {
    roads.into_iter().any(|road| {
        !matches!(road.kind, RoadKind::Rail)
            && road.points.windows(2).any(|pair| {
                let [from, to] = pair else { return false };
                let beside = if road.kind == RoadKind::Path {
                    0.0
                } else {
                    PAVED_BESIDE_M
                };
                from_line_m((0.0, 0.0), flat.of(from.point), flat.of(to.point))
                    < f64::from(road.width_m) * 0.5 + beside
            })
    })
}

/// How high over the ground the highest thing is drawn, in metres, that is laid along these
/// roads in the middle of `flat`. 0 where nothing is.
pub(crate) fn laid_at_m<'a>(roads: impl IntoIterator<Item = &'a Road>, flat: &Flat) -> f64 {
    let mut highest_m = 0.0_f64;
    for road in roads {
        let mut nearest = (f64::INFINITY, 0.0, 0);
        // Nothing is laid farther from its line than this, and most of a road is farther.
        let reach_m = road.reaches_m() + 0.01;
        for (stretch, pair) in road.points.windows(2).enumerate() {
            let [from, to] = pair else { continue };
            let (from, to) = (flat.of(from.point), flat.of(to.point));
            let is_aside = |a: f64, b: f64| a.min(b) > reach_m || a.max(b) < -reach_m;
            if is_aside(from.0, to.0) || is_aside(from.1, to.1) {
                continue;
            }
            let (away_m, share) = beside_line((0.0, 0.0), from, to);
            if away_m < nearest.0 {
                nearest = (away_m, share, stretch);
            }
        }
        let (away_m, share, stretch) = nearest;
        if let Some(over_m) = laid_over_m(road, away_m) {
            highest_m = highest_m.max(over_m + road.crown_m(stretch, share, away_m));
        }
    }
    highest_m
}

/// Whether the middle of `flat` is in one of these buildings, or so near its walls
/// that the ground is still paved.
pub(crate) fn is_by_a_wall<'a>(
    buildings: impl IntoIterator<Item = &'a Building>,
    flat: &Flat,
) -> bool {
    buildings.into_iter().any(|building| {
        let corners: Vec<(f64, f64)> = building
            .footprint
            .iter()
            .map(|corner| flat.of(*corner))
            .collect();
        inside_footprint(&corners, (0.0, 0.0))
            || corners
                .iter()
                .zip(corners.iter().cycle().skip(1))
                .any(|(from, to)| from_line_m((0.0, 0.0), *from, *to) < PAVED_ABOUT_M)
    })
}
