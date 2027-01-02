//! The space a tile occupies on the globe.

use crate::View;
use crate::view::Frustum;
use ow_geo::{Geodetic, TileId, WGS84_A_M, WGS84_B_M};
use ow_math::DVec3;

/// Tiles this coarse are never hidden: they are so large that tests based on
/// a few sample points are unreliable, and there are only a handful of them.
const ALWAYS_VISIBLE_BELOW_LEVEL: u8 = 2;
/// The ellipsoid is shrunk by this much, in metres, when asking whether the
/// Earth hides something, so that ground below the ellipsoid (land where the
/// datum sits low, and dry land below sea level) is not treated as buried.
const OCCLUDER_SHRINK_M: f64 = 500.0;

/// The volume a tile's terrain lies within: its rectangle of latitude and
/// longitude, between a lowest and a highest height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TileRegion {
    /// The tile.
    pub id: TileId,
    /// The lowest height inside the tile, in metres above the ellipsoid.
    pub min_height_m: f64,
    /// The highest height inside the tile, in metres above the ellipsoid.
    pub max_height_m: f64,
}

impl TileRegion {
    /// The region of a tile whose heights are known.
    pub fn new(id: TileId, min_height_m: f64, max_height_m: f64) -> Self {
        Self {
            id,
            min_height_m: min_height_m.min(max_height_m),
            max_height_m: max_height_m.max(min_height_m),
        }
    }

    /// The points used to stand in for the whole tile: its corners, edge
    /// midpoints and centre, at the given height.
    fn sample_points(&self, height_m: f64) -> [DVec3; 9] {
        let bounds = self.id.bounds();
        let latitudes = [
            bounds.south_rad,
            (bounds.south_rad + bounds.north_rad) / 2.0,
            bounds.north_rad,
        ];
        let longitudes = [
            bounds.west_rad,
            (bounds.west_rad + bounds.east_rad) / 2.0,
            bounds.east_rad,
        ];
        let mut points = [DVec3::ZERO; 9];
        for (row, latitude) in latitudes.iter().enumerate() {
            for (column, longitude) in longitudes.iter().enumerate() {
                if let Some(point) = points.get_mut(row * 3 + column) {
                    *point = Geodetic::new(*latitude, *longitude, height_m).to_ecef();
                }
            }
        }
        points
    }

    /// A sphere that contains the whole region: its centre in Earth-centred
    /// metres and its radius in metres.
    pub fn bounding_sphere(&self) -> (DVec3, f64) {
        let mut center = self.id.bounds().center();
        center.height_m = (self.min_height_m + self.max_height_m) / 2.0;
        let center = center.to_ecef();
        let radius = self
            .sample_points(self.min_height_m)
            .iter()
            .chain(self.sample_points(self.max_height_m).iter())
            .map(|point| point.distance(center))
            .fold(0.0, f64::max);
        (center, radius)
    }

    /// The point of the tile's rectangle nearest to a place, at the place's
    /// own height limited to the given range.
    fn nearest(&self, place: Geodetic, min_height_m: f64, max_height_m: f64) -> DVec3 {
        let bounds = self.id.bounds();
        // Compare longitudes the short way round, so a tile just across the
        // antimeridian is near, not a whole turn away.
        let middle = (bounds.west_rad + bounds.east_rad) / 2.0;
        let longitude = middle + ow_math::wrap_angle(place.longitude_rad - middle);
        let (latitude, longitude) = bounds.clamp(place.latitude_rad, longitude);
        let height = place.height_m.clamp(min_height_m, max_height_m);
        Geodetic::new(latitude, longitude, height).to_ecef()
    }

    /// The distance from a point to the nearest part of the region, in
    /// metres. Zero when the point is inside it.
    pub fn distance_m(&self, eye: DVec3) -> f64 {
        self.distance_from_m(&Eye::new(eye))
    }

    /// The same as [`TileRegion::distance_m`], for an eye that many regions
    /// are measured from.
    pub(crate) fn distance_from_m(&self, eye: &Eye) -> f64 {
        self.nearest(eye.place, self.min_height_m, self.max_height_m)
            .distance(eye.position)
    }

    /// Whether the curve of the Earth hides the whole region from a point.
    pub fn is_below_horizon(&self, eye: DVec3) -> bool {
        TileShape::new(*self).is_below_horizon(&Eye::new(eye))
    }

    /// Whether any of the region could appear in the picture.
    pub fn is_visible(&self, view: &View) -> bool {
        TileShape::new(*self).is_visible(&Eye::new(view.position), &view.frustum())
    }
}

/// How Earth-centred metres are scaled so that the shrunken ellipsoid is a
/// sphere of radius 1.
fn occluder_scale() -> DVec3 {
    DVec3::new(
        1.0 / (WGS84_A_M - OCCLUDER_SHRINK_M),
        1.0 / (WGS84_A_M - OCCLUDER_SHRINK_M),
        1.0 / (WGS84_B_M - OCCLUDER_SHRINK_M),
    )
}

/// The eye that regions are seen from, with what is the same for every
/// region worked out once.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Eye {
    /// Where it is, in Earth-centred metres.
    position: DVec3,
    /// The same place by latitude, longitude and height.
    place: Geodetic,
    /// Where it is in the space where the shrunken ellipsoid is a sphere of
    /// radius 1.
    scaled: DVec3,
    /// The square of its distance to the horizon in that space; not above 0
    /// when it is inside the sphere.
    horizon: f64,
}

impl Eye {
    pub(crate) fn new(position: DVec3) -> Self {
        let scaled = position.mul_elements(occluder_scale());
        Self {
            position,
            place: Geodetic::from_ecef(position),
            scaled,
            horizon: scaled.length_squared() - 1.0,
        }
    }

    /// Its latitude in radians.
    pub(crate) fn latitude_rad(&self) -> f64 {
        self.place.latitude_rad
    }

    /// Its longitude in radians.
    pub(crate) fn longitude_rad(&self) -> f64 {
        self.place.longitude_rad
    }

    /// Whether the curve of the Earth hides a point, given in Earth-centred
    /// metres.
    fn is_hidden(&self, point: DVec3) -> bool {
        let to_point = point.mul_elements(occluder_scale()) - self.scaled;
        let along = -to_point.dot(self.scaled);
        along > self.horizon && along * along / to_point.length_squared() > self.horizon
    }
}

/// A region with what tells whether it can be seen worked out. That takes
/// far longer to work out than to use, and changes only with the region.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TileShape {
    pub(crate) region: TileRegion,
    /// Points that stand in for the top of the region.
    tops: [DVec3; 9],
    /// The middle of a sphere that contains it, in Earth-centred metres.
    center: DVec3,
    /// The radius of that sphere, in metres.
    radius_m: f64,
}

impl TileShape {
    pub(crate) fn new(region: TileRegion) -> Self {
        let (center, radius_m) = region.bounding_sphere();
        Self {
            region,
            tops: region.sample_points(region.max_height_m),
            center,
            radius_m,
        }
    }

    fn is_below_horizon(&self, eye: &Eye) -> bool {
        if self.region.id.level < ALWAYS_VISIBLE_BELOW_LEVEL {
            return false;
        }
        if eye.horizon <= 0.0 {
            // The eye is inside the occluder; nothing can be ruled out.
            return false;
        }
        // The part of the tile nearest the eye is the part most likely to be
        // in view, and for a large tile no corner or midpoint stands in for
        // it. It is asked last, as the only one that is not worked out yet.
        let top_m = self.region.max_height_m;
        self.tops.iter().all(|point| eye.is_hidden(*point))
            && eye.is_hidden(self.region.nearest(eye.place, top_m, top_m))
    }

    /// Whether any of the region could appear in the picture.
    pub(crate) fn is_visible(&self, eye: &Eye, frustum: &Frustum) -> bool {
        self.region.id.level < ALWAYS_VISIBLE_BELOW_LEVEL
            || (frustum.sees_sphere(self.center, self.radius_m) && !self.is_below_horizon(eye))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pier_tile(level: u8) -> TileId {
        TileId::containing(
            level,
            34.0086_f64.to_radians(),
            (-118.4986_f64).to_radians(),
        )
    }

    fn above_pier(height_m: f64) -> DVec3 {
        Geodetic::from_degrees(34.0086, -118.4986, height_m).to_ecef()
    }

    #[test]
    fn the_bounding_sphere_contains_the_region() {
        let region = TileRegion::new(pier_tile(10), -50.0, 900.0);
        let (center, radius) = region.bounding_sphere();
        let bounds = region.id.bounds();
        for step in 0..=10 {
            let t = f64::from(step) / 10.0;
            let latitude = bounds.south_rad + bounds.height_rad() * t;
            let longitude = bounds.west_rad + bounds.width_rad() * (1.0 - t);
            for height in [-50.0, 900.0] {
                let point = Geodetic::new(latitude, longitude, height).to_ecef();
                assert!(point.distance(center) <= radius * 1.001);
            }
        }
        assert!(radius < region.id.side_m());
    }

    #[test]
    fn distance_is_height_above_the_tile_when_overhead() {
        let region = TileRegion::new(pier_tile(12), 0.0, 100.0);
        assert!((region.distance_m(above_pier(5_100.0)) - 5_000.0).abs() < 1.0);
        assert!(
            region.distance_m(above_pier(50.0)) < 1.0e-6,
            "inside the region"
        );
        let far = Geodetic::from_degrees(34.0086, -117.4986, 50.0).to_ecef();
        let distance = region.distance_m(far);
        assert!((85_000.0..95_000.0).contains(&distance), "{distance}");
    }

    #[test]
    fn distance_takes_the_short_way_across_the_antimeridian() {
        let region = TileRegion::new(TileId::containing(8, 0.0, 179.9_f64.to_radians()), 0.0, 0.0);
        let eye = Geodetic::from_degrees(0.0, -179.9, 1000.0).to_ecef();
        assert!(region.distance_m(eye) < 30_000.0);
    }

    #[test]
    fn the_far_side_of_the_earth_is_below_the_horizon() {
        let eye = above_pier(2_000.0);
        let near = TileRegion::new(pier_tile(8), 0.0, 1_000.0);
        let antipode = TileRegion::new(
            TileId::containing(8, (-34.0_f64).to_radians(), 61.5_f64.to_radians()),
            0.0,
            1_000.0,
        );
        let just_over = TileRegion::new(
            TileId::containing(8, 40.0_f64.to_radians(), (-118.5_f64).to_radians()),
            0.0,
            0.0,
        );
        assert!(!near.is_below_horizon(eye));
        assert!(antipode.is_below_horizon(eye));
        assert!(
            just_over.is_below_horizon(eye),
            "650 km away is beyond the horizon from 2 km up"
        );
        // From orbit the same tile is in view.
        assert!(!just_over.is_below_horizon(above_pier(400_000.0)));
        // The hemispheres are never ruled out.
        assert!(!TileRegion::new(TileId::ROOTS[1], 0.0, 0.0).is_below_horizon(eye));
        // Nor is a huge tile the eye is right above, whose corners are all
        // far beyond the horizon.
        assert!(!TileRegion::new(pier_tile(2), 0.0, 0.0).is_below_horizon(eye));
        assert!(TileRegion::new(pier_tile(2), 0.0, 0.0).is_visible(&View {
            position: eye,
            forward: Geodetic::from_ecef(eye).up() * -1.0,
            up: DVec3::Z,
            fov_y_rad: 1.0,
            aspect_ratio: 1.5,
            viewport_height_px: 720.0,
        }));
    }

    #[test]
    fn catalina_is_above_the_horizon_from_the_palisades_hills() {
        // The view the plan promises: from a few hundred metres up, the
        // island 75 km away, whose hills reach 600 m, is not hidden.
        let eye = Geodetic::from_degrees(34.07, -118.55, 400.0).to_ecef();
        let catalina = TileRegion::new(
            TileId::containing(10, 33.38_f64.to_radians(), (-118.42_f64).to_radians()),
            0.0,
            600.0,
        );
        assert!(!catalina.is_below_horizon(eye));
    }

    #[test]
    fn tiles_behind_the_camera_are_not_visible() {
        let eye = above_pier(500.0);
        let frame = ow_geo::LocalFrame::at_ecef(eye);
        let looking_north = View {
            position: eye,
            forward: frame.north,
            up: frame.up,
            fov_y_rad: 1.0,
            aspect_ratio: 1.5,
            viewport_height_px: 720.0,
        };
        let north = TileRegion::new(
            TileId::containing(12, 34.1_f64.to_radians(), (-118.4986_f64).to_radians()),
            0.0,
            300.0,
        );
        let south = TileRegion::new(
            TileId::containing(12, 33.9_f64.to_radians(), (-118.4986_f64).to_radians()),
            0.0,
            300.0,
        );
        assert!(north.is_visible(&looking_north));
        assert!(!south.is_visible(&looking_north));
    }
}
