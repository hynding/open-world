//! What a street does to the wheels that run on it: it falls from its middle to its gutters, and
//! there are holes in it.
//!
//! The ground a car stands on knows of neither. A street is drawn over that ground, with its
//! crown and its holes, so what a wheel stands on is put right by as much as the street is higher
//! or lower under it than under the middle of the car.

use super::MIN_WHEEL_DOWN;
use crate::paving::{Flat, beside_line};
use crate::play::ground::BuiltWork;
use ow_built::{BuiltTile, Pothole};
use ow_destruction::Material;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Vec3, hypot};
use ow_sound::NoiseKind;
use ow_vehicles::WheelContact;

/// The most a street lies higher under a wheel than under the middle of the car, in metres.
pub(super) const HIGHEST_M: f32 = 0.2;
/// How far from the middle of a car streets are kept in mind, in metres, and how far the car
/// goes before they are looked for anew.
const REACH_M: f64 = 14.0;
const LOOKS_AGAIN_M: f64 = 8.0;
/// How far a road may be over or under a wheel to be the one it runs on, in metres.
const SAME_LEVEL_M: f64 = 1.5;
/// A car that goes no faster than this stands, in metres per second.
pub(super) const MOVES_FROM_M_S: f32 = 0.3;
/// What a wheel that falls into a hole is heard as.
pub(super) const KNOCKS_AS: NoiseKind = NoiseKind::Struck(Material::Steel, Material::Concrete);
/// Holes stand full of water on ground wetter than this, 0 to 1.
pub(super) const FULL_FROM: f64 = 0.5;
/// How deep a wheel is in a hole to knock, in metres, and how fast the car goes at least, in
/// metres per second.
const KNOCKS_FROM_M: f64 = 0.02;
const KNOCKS_FROM_M_S: f32 = 2.0;
/// The weight that comes down on a wheel, in newtons, and the share of what that sets free that
/// is heard for each metre a second the car goes.
const WHEEL_N: f64 = 4_000.0;
const HEARD_SHARE: f64 = 0.03;

/// A stretch of a street with a crown.
#[derive(Debug, Clone, Copy)]
struct Crowned {
    /// Its ends, in metres east and north.
    ends_m: [(f64, f64); 2],
    heights_m: [f64; 2],
    /// How much it falls to its edges at each end, in metres down for each metre.
    falls: [f64; 2],
    half_m: f64,
}

/// The crowns and the holes of the streets about a car.
#[derive(Default)]
pub(super) struct Underfoot {
    /// Where they were last looked for, in Earth-centred metres.
    at: Option<DVec3>,
    flat: Option<Flat>,
    crowned: Vec<Crowned>,
    /// Each hole with its middle, in metres east and north.
    holes: Vec<((f64, f64), Pothole)>,
    /// How much higher the street is under the middle of the car than without its crown, in
    /// metres.
    middle_m: f64,
    /// Whether the car moved when it was last asked about.
    moved: bool,
    /// Whether a wheel is in a hole.
    is_in: bool,
}

impl Underfoot {
    /// Looks for the streets about a car whose middle is at `center`, in Earth-centred metres,
    /// if it `moves` and has gone far enough since.
    pub(super) fn look<'a, I: Iterator<Item = (&'a BuiltTile, &'a BuiltWork)>>(
        &mut self,
        center: DVec3,
        moves: bool,
        streets: impl FnOnce() -> I,
    ) {
        // One that stood may have been there before the streets were.
        let sets_off = moves && !std::mem::replace(&mut self.moved, moves);
        if self.at.is_some() && !moves {
            return;
        }
        let place = Geodetic::from_ecef(center);
        if sets_off || self.at.is_none_or(|at| at.distance(center) > LOOKS_AGAIN_M) {
            self.gather(place, streets());
            self.at = Some(center);
        }
        self.middle_m = self.crown_at(place, place.height_m).0;
    }

    fn gather<'a>(
        &mut self,
        place: Geodetic,
        streets: impl Iterator<Item = (&'a BuiltTile, &'a BuiltWork)>,
    ) {
        let flat = Flat::around(place);
        self.crowned.clear();
        self.holes.clear();
        let reach_rad = REACH_M * 2.0 / ow_geo::WGS84_A_M;
        for (tile, work) in streets {
            let bounds = tile.id.bounds();
            let is_near = place.latitude_rad > bounds.south_rad - reach_rad
                && place.latitude_rad < bounds.north_rad + reach_rad
                && place.longitude_rad > bounds.west_rad - reach_rad
                && place.longitude_rad < bounds.east_rad + reach_rad;
            if !is_near {
                continue;
            }
            for road in tile.roads.iter().filter(|road| !road.crowns.is_empty()) {
                let half_m = f64::from(road.width_m) * 0.5;
                for (pair, falls) in road.points.windows(2).zip(road.crowns.windows(2)) {
                    let ([from, to], [fall_from, fall_to]) = (pair, falls) else {
                        continue;
                    };
                    let ends_m = [flat.of(from.point), flat.of(to.point)];
                    let (away_m, _) = beside_line((0.0, 0.0), ends_m[0], ends_m[1]);
                    if away_m < half_m + REACH_M {
                        self.crowned.push(Crowned {
                            ends_m,
                            heights_m: [from, to].map(|point| f64::from(point.height_m)),
                            falls: [*fall_from, *fall_to].map(f64::from),
                            half_m,
                        });
                    }
                }
            }
            for hole in &work.potholes {
                let at = flat.of(hole.point);
                if hypot(at.0, at.1) < REACH_M {
                    self.holes.push((at, *hole));
                }
            }
        }
        self.flat = Some(flat);
    }

    /// Where a place is, in metres east and north of where the streets were looked for.
    fn on_map(&self, place: Geodetic) -> Option<(f64, f64)> {
        self.flat.as_ref().map(|flat| {
            flat.of(ow_built::GeoPoint::new(
                place.longitude_rad.to_degrees(),
                place.latitude_rad.to_degrees(),
            ))
        })
    }

    /// How much higher a street is for its crown at a place whose ground is `height_m` metres
    /// high, in metres, and how it falls there: metres down for each metre east and north.
    fn crown_at(&self, place: Geodetic, height_m: f64) -> (f64, (f64, f64)) {
        let mut found = (0.0, (0.0, 0.0));
        let Some(at) = self.on_map(place) else {
            return found;
        };
        for road in &self.crowned {
            let [from, to] = road.ends_m;
            let (away_m, share) = beside_line(at, from, to);
            let mix = |ends: [f64; 2]| ends[0] + (ends[1] - ends[0]) * share;
            let over_m = mix(road.falls) * (road.half_m - away_m);
            if over_m <= found.0 || (mix(road.heights_m) - height_m).abs() > SAME_LEVEL_M {
                continue;
            }
            let middle = (mix([from.0, to.0]), mix([from.1, to.1]));
            let per_m = mix(road.falls) / away_m.max(0.5);
            found = (
                over_m,
                ((at.0 - middle.0) * per_m, (at.1 - middle.1) * per_m),
            );
        }
        found
    }

    /// How deep the holes are at a place, in metres.
    fn hole_at_m(&self, place: Geodetic, height_m: f64) -> f64 {
        let Some(at) = self.on_map(place).filter(|_| !self.holes.is_empty()) else {
            return 0.0;
        };
        let depths = self.holes.iter().map(|(middle, hole)| {
            let (east, north) = (at.0 - middle.0, at.1 - middle.1);
            let (sin, cos) = hole.heading_rad.sin_cos();
            if (f64::from(hole.height_m) - height_m).abs() > SAME_LEVEL_M {
                return 0.0;
            }
            hole.depth_at_m(east * sin + north * cos, east * cos - north * sin)
        });
        depths.fold(0.0, f64::max)
    }

    /// What a wheel that hangs from `mount`, in Earth-centred metres, stands on where the ground
    /// is as `contact` says, and how deep in a hole that is, in metres. Holes are `much` times as
    /// deep as they are drawn.
    pub(super) fn lies(
        &self,
        mut contact: WheelContact,
        mount: DVec3,
        down: Vec3,
        much: f64,
    ) -> (WheelContact, f64) {
        if self.crowned.is_empty() && self.holes.is_empty() {
            return (contact, 0.0);
        }
        let foot = mount + (down * contact.distance_m).as_dvec3();
        let place = Geodetic::from_ecef(foot);
        let (over_m, falls) = self.crown_at(place, place.height_m);
        let hole_m = self.hole_at_m(place, place.height_m) * much;
        let frame = LocalFrame::at(place);
        let straight = down.as_dvec3().dot(frame.up * -1.0).max(MIN_WHEEL_DOWN);
        let lower_m = (self.middle_m - over_m + hole_m) / straight;
        contact.distance_m = (contact.distance_m + lower_m as f32).max(0.0);
        if falls != (0.0, 0.0) {
            let leans = frame.direction_to_world(DVec3::new(falls.0, 0.0, -falls.1));
            contact.normal = (contact.normal + leans.as_vec3()).normalize_or(contact.normal);
        }
        (contact, hole_m)
    }

    /// How loud the knock is of a wheel that has just gone `deep_m` metres down into a hole at a
    /// speed in metres per second, in joules, if one has.
    pub(super) fn knocks_j(&mut self, deep_m: f64, speed_m_s: f32) -> Option<f64> {
        let was_in = std::mem::replace(&mut self.is_in, deep_m > KNOCKS_FROM_M);
        let speed_m_s = speed_m_s.abs();
        (self.is_in && !was_in && speed_m_s > KNOCKS_FROM_M_S)
            .then(|| WHEEL_N * deep_m * HEARD_SHARE * f64::from(speed_m_s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, Road, RoadKind, RoadPoint};
    use ow_geo::TileId;

    /// A street 10 m wide that runs north through a tile, and falls two in a hundred.
    fn street() -> (BuiltTile, Geodetic) {
        let id = TileId::containing(15, 34.01_f64.to_radians(), (-118.49_f64).to_radians());
        let middle = id.bounds().center();
        let mut tile = BuiltTile::empty(id);
        let point = |north: f64| RoadPoint {
            point: GeoPoint::new(
                middle.longitude_rad.to_degrees(),
                middle.latitude_rad.to_degrees() + north / 111_320.0,
            ),
            height_m: 12.0,
        };
        tile.roads.push(Road {
            points: vec![point(-100.0), point(100.0)],
            crowns: vec![0.02, 0.02],
            width_m: 10.0,
            kind: RoadKind::Minor,
            ..Road::default()
        });
        let at = Geodetic::new(middle.latitude_rad, middle.longitude_rad, 12.0);
        (tile, at)
    }

    #[test]
    fn a_wheel_by_the_gutter_stands_lower_than_one_by_the_middle_and_leans_out() {
        let (tile, at) = street();
        let work = BuiltWork::default();
        let frame = LocalFrame::at(at);
        let mut under = Underfoot::default();
        // The car is two metres right of the middle.
        let center = frame.to_world(DVec3::new(2.0, 0.6, 0.0));
        under.look(center, true, || std::iter::once((&tile, &work)));
        let down = (frame.up * -1.0).as_vec3();
        let wheel = |east_m: f64| {
            let contact = WheelContact {
                distance_m: 0.6,
                normal: frame.up.as_vec3(),
            };
            let mount = frame.to_world(DVec3::new(east_m, 0.6, 0.0));
            let (contact, hole_m) = under.lies(contact, mount, down, 1.0);
            assert_eq!(hole_m, 0.0);
            let normal = frame.direction_to_local(contact.normal.as_dvec3());
            (f64::from(contact.distance_m), normal.x)
        };
        let ((inner_m, _), (outer_m, leans)) = (wheel(1.2), wheel(2.8));
        assert!(
            (outer_m - inner_m - 0.032).abs() < 2e-3,
            "{inner_m} {outer_m}"
        );
        assert!((leans - 0.02).abs() < 2e-3, "{leans}");
        assert!((wheel(2.0).0 - 0.6).abs() < 1e-3);
        // On the other side it leans the other way.
        assert!(wheel(-2.0).1 < -0.018);
    }

    #[test]
    fn a_wheel_goes_down_into_a_hole_and_knocks_once() {
        let mut under = Underfoot::default();
        assert_eq!(under.knocks_j(0.0, 10.0), None);
        assert!(under.knocks_j(0.06, 10.0).is_some_and(|heard| heard > 10.0));
        assert_eq!(under.knocks_j(0.07, 10.0), None);
        assert_eq!(under.knocks_j(0.0, 10.0), None);
        assert_eq!(under.knocks_j(0.06, 1.0), None);
    }
}
