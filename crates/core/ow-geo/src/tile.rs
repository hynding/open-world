//! The quadtree of tiles the world is cut into.

use crate::Geodetic;
use std::f64::consts::{FRAC_PI_2, PI};

/// A rectangle of latitude and longitude, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeoRect {
    /// The western edge, longitude in radians.
    pub west_rad: f64,
    /// The southern edge, latitude in radians.
    pub south_rad: f64,
    /// The eastern edge, longitude in radians.
    pub east_rad: f64,
    /// The northern edge, latitude in radians.
    pub north_rad: f64,
}

impl GeoRect {
    /// A rectangle from its edges in degrees: west, south, east, north.
    pub fn from_degrees(west_deg: f64, south_deg: f64, east_deg: f64, north_deg: f64) -> Self {
        Self {
            west_rad: west_deg.to_radians(),
            south_rad: south_deg.to_radians(),
            east_rad: east_deg.to_radians(),
            north_rad: north_deg.to_radians(),
        }
    }

    /// The rectangle that reaches so many metres from a place to each side.
    pub fn around(center: Geodetic, reach_m: f64) -> Self {
        let north_rad = reach_m.max(0.0) / crate::MEAN_RADIUS_M;
        let east_rad = north_rad / center.latitude_rad.cos().max(0.01);
        Self {
            west_rad: center.longitude_rad - east_rad,
            south_rad: center.latitude_rad - north_rad,
            east_rad: center.longitude_rad + east_rad,
            north_rad: center.latitude_rad + north_rad,
        }
    }

    /// The width in radians of longitude.
    pub fn width_rad(&self) -> f64 {
        self.east_rad - self.west_rad
    }

    /// The height in radians of latitude.
    pub fn height_rad(&self) -> f64 {
        self.north_rad - self.south_rad
    }

    /// The middle of the rectangle, on the ellipsoid.
    pub fn center(&self) -> Geodetic {
        Geodetic::new(
            (self.south_rad + self.north_rad) / 2.0,
            (self.west_rad + self.east_rad) / 2.0,
            0.0,
        )
    }

    /// Whether a latitude and longitude lie inside or on the edge.
    pub fn contains(&self, latitude_rad: f64, longitude_rad: f64) -> bool {
        (self.south_rad..=self.north_rad).contains(&latitude_rad)
            && (self.west_rad..=self.east_rad).contains(&longitude_rad)
    }

    /// Whether two rectangles share any area or edge.
    pub fn intersects(&self, other: &Self) -> bool {
        self.west_rad <= other.east_rad
            && other.west_rad <= self.east_rad
            && self.south_rad <= other.north_rad
            && other.south_rad <= self.north_rad
    }

    /// The rectangle grown by a margin on every side, in radians, kept within
    /// the globe.
    pub fn expanded(&self, margin_rad: f64) -> Self {
        Self {
            west_rad: (self.west_rad - margin_rad).max(-PI),
            south_rad: (self.south_rad - margin_rad).max(-FRAC_PI_2),
            east_rad: (self.east_rad + margin_rad).min(PI),
            north_rad: (self.north_rad + margin_rad).min(FRAC_PI_2),
        }
    }

    /// The point of the rectangle nearest to a latitude and longitude.
    pub fn clamp(&self, latitude_rad: f64, longitude_rad: f64) -> (f64, f64) {
        (
            latitude_rad.clamp(self.south_rad, self.north_rad),
            longitude_rad.clamp(self.west_rad, self.east_rad),
        )
    }
}

/// The address of one tile.
///
/// Level 0 is two tiles side by side, each a hemisphere 180 degrees wide and
/// tall. Each level below splits every tile in four, so a tile at level `n`
/// is 180 / 2^n degrees on a side. Columns count east from the antimeridian
/// and rows count north from the south pole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileId {
    /// The quadtree level, where 0 is the coarsest.
    pub level: u8,
    /// The column, counting east from longitude -180 degrees.
    pub x: u32,
    /// The row, counting north from latitude -90 degrees.
    pub y: u32,
}

impl TileId {
    /// The finest level an address can name. A tile there is about 2.4 m wide.
    pub const MAX_LEVEL: u8 = 23;

    /// The two tiles of level 0: the western and eastern hemispheres.
    pub const ROOTS: [Self; 2] = [
        Self {
            level: 0,
            x: 0,
            y: 0,
        },
        Self {
            level: 0,
            x: 1,
            y: 0,
        },
    ];

    /// The number of columns at a level.
    pub const fn columns(level: u8) -> u32 {
        2 << level
    }

    /// The number of rows at a level.
    pub const fn rows(level: u8) -> u32 {
        1 << level
    }

    /// The side of a tile at a level, in radians.
    pub fn size_rad(level: u8) -> f64 {
        PI / f64::from(Self::rows(level))
    }

    /// An address, or `None` when the level is too fine or the column or row
    /// is outside the level.
    pub const fn new(level: u8, x: u32, y: u32) -> Option<Self> {
        if level > Self::MAX_LEVEL || x >= Self::columns(level) || y >= Self::rows(level) {
            return None;
        }
        Some(Self { level, x, y })
    }

    /// The tile at a level that contains a latitude and longitude. Positions
    /// outside the globe are clamped onto it, and levels beyond the finest
    /// are treated as the finest.
    pub fn containing(level: u8, latitude_rad: f64, longitude_rad: f64) -> Self {
        let level = level.min(Self::MAX_LEVEL);
        let size = Self::size_rad(level);
        let column = ((longitude_rad + PI) / size).floor();
        let row = ((latitude_rad + FRAC_PI_2) / size).floor();
        // Float to integer casts saturate, so wild input cannot wrap.
        let x = (column.max(0.0) as u32).min(Self::columns(level) - 1);
        let y = (row.max(0.0) as u32).min(Self::rows(level) - 1);
        Self { level, x, y }
    }

    /// The area this tile covers.
    pub fn bounds(&self) -> GeoRect {
        let size = Self::size_rad(self.level);
        let west_rad = -PI + f64::from(self.x) * size;
        let south_rad = -FRAC_PI_2 + f64::from(self.y) * size;
        GeoRect {
            west_rad,
            south_rad,
            east_rad: west_rad + size,
            north_rad: south_rad + size,
        }
    }

    /// The four tiles this one splits into (south-west, south-east,
    /// north-west, north-east), or `None` at the finest level.
    pub fn children(&self) -> Option<[Self; 4]> {
        if self.level >= Self::MAX_LEVEL {
            return None;
        }
        let (level, x, y) = (self.level + 1, self.x * 2, self.y * 2);
        Some([
            Self { level, x, y },
            Self { level, x: x + 1, y },
            Self { level, x, y: y + 1 },
            Self {
                level,
                x: x + 1,
                y: y + 1,
            },
        ])
    }

    /// The tile this one is a quarter of, or `None` at level 0.
    pub fn parent(&self) -> Option<Self> {
        if self.level == 0 {
            return None;
        }
        Some(Self {
            level: self.level - 1,
            x: self.x / 2,
            y: self.y / 2,
        })
    }

    /// The tile at a coarser or equal level that contains this one, or `None`
    /// when `level` is finer than this tile.
    pub fn ancestor_at(&self, level: u8) -> Option<Self> {
        if level > self.level {
            return None;
        }
        let shift = u32::from(self.level - level);
        Some(Self {
            level,
            x: self.x >> shift,
            y: self.y >> shift,
        })
    }

    /// The range of columns and rows at a level that touch a rectangle, as
    /// (first column, first row, last column, last row), all inclusive.
    pub fn range_covering(level: u8, area: &GeoRect) -> (u32, u32, u32, u32) {
        // Step just inside the edges so that an area ending exactly on a tile
        // boundary does not pull in the neighbouring tile.
        let nudge = Self::size_rad(level.min(Self::MAX_LEVEL)) * 1.0e-9;
        let low = Self::containing(level, area.south_rad + nudge, area.west_rad + nudge);
        let high = Self::containing(level, area.north_rad - nudge, area.east_rad - nudge);
        (low.x, low.y, high.x.max(low.x), high.y.max(low.y))
    }

    /// The length of the tile's north to south side on the ground, in metres.
    pub fn side_m(&self) -> f64 {
        Self::size_rad(self.level) * crate::MEAN_RADIUS_M
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_zero_is_two_hemispheres() {
        let west = TileId::ROOTS[0].bounds();
        let east = TileId::ROOTS[1].bounds();
        assert!((west.west_rad + PI).abs() < 1.0e-12 && west.east_rad.abs() < 1.0e-12);
        assert!(east.west_rad.abs() < 1.0e-12 && (east.east_rad - PI).abs() < 1.0e-12);
        assert!(
            (west.south_rad + FRAC_PI_2).abs() < 1.0e-12
                && (west.north_rad - FRAC_PI_2).abs() < 1.0e-12
        );
    }

    #[test]
    fn children_tile_their_parent_exactly() {
        let parent = TileId::new(5, 11, 20).unwrap();
        let children = parent.children().unwrap();
        let bounds = parent.bounds();
        let area: f64 = children
            .iter()
            .map(|child| child.bounds().width_rad() * child.bounds().height_rad())
            .sum();
        assert!((area - bounds.width_rad() * bounds.height_rad()).abs() < 1.0e-15);
        for child in children {
            assert_eq!(child.parent(), Some(parent));
            let inner = child.bounds();
            assert!(
                inner.west_rad >= bounds.west_rad - 1.0e-15
                    && inner.east_rad <= bounds.east_rad + 1.0e-15
            );
        }
        assert!((children[0].bounds().west_rad - bounds.west_rad).abs() < 1.0e-15);
        assert!((children[3].bounds().north_rad - bounds.north_rad).abs() < 1.0e-15);
    }

    #[test]
    fn the_containing_tile_contains_the_point() {
        let pier = Geodetic::from_degrees(34.0086, -118.4986, 0.0);
        for level in 0..=TileId::MAX_LEVEL {
            let tile = TileId::containing(level, pier.latitude_rad, pier.longitude_rad);
            assert!(
                tile.bounds()
                    .contains(pier.latitude_rad, pier.longitude_rad),
                "level {level}"
            );
            assert_eq!(TileId::new(tile.level, tile.x, tile.y), Some(tile));
            if level > 0 {
                assert_eq!(tile.ancestor_at(level - 1), tile.parent());
            }
        }
    }

    #[test]
    fn positions_off_the_globe_are_clamped() {
        let tile = TileId::containing(3, 10.0, -50.0);
        assert_eq!((tile.x, tile.y), (0, TileId::rows(3) - 1));
        let tile = TileId::containing(3, f64::NAN, f64::INFINITY);
        assert!(TileId::new(3, tile.x, tile.y).is_some());
        assert_eq!(TileId::containing(200, 0.0, 0.0).level, TileId::MAX_LEVEL);
    }

    #[test]
    fn addresses_outside_a_level_are_refused() {
        assert!(TileId::new(0, 2, 0).is_none());
        assert!(TileId::new(0, 0, 1).is_none());
        assert!(TileId::new(TileId::MAX_LEVEL + 1, 0, 0).is_none());
        assert!(
            TileId::new(TileId::MAX_LEVEL, TileId::columns(TileId::MAX_LEVEL) - 1, 0).is_some()
        );
        assert!(
            TileId::new(TileId::MAX_LEVEL, 0, 0)
                .unwrap()
                .children()
                .is_none()
        );
    }

    #[test]
    fn a_range_covers_an_area_without_spilling_over() {
        let tile = TileId::new(8, 87, 176).unwrap();
        assert_eq!(
            TileId::range_covering(8, &tile.bounds()),
            (87, 176, 87, 176)
        );
        let area = GeoRect::from_degrees(-118.6, 33.95, -118.4, 34.1);
        let (x0, y0, x1, y1) = TileId::range_covering(12, &area);
        assert!(x1 >= x0 && y1 >= y0);
        for x in x0..=x1 {
            for y in y0..=y1 {
                assert!(TileId::new(12, x, y).unwrap().bounds().intersects(&area));
            }
        }
    }

    #[test]
    fn tile_sides_halve_with_each_level() {
        let side = TileId::new(15, 0, 0).unwrap().side_m();
        assert!((600.0..620.0).contains(&side), "{side}");
        assert!(
            (TileId::ROOTS[0].side_m() / TileId::new(1, 0, 0).unwrap().side_m() - 2.0).abs()
                < 1.0e-12
        );
    }
}
