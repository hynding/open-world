//! How far a tile's simplified surface may stray from the real ground.

use ow_geo::{TileId, WGS84_A_M};

/// The fraction of a sample spacing by which a height grid is assumed to
/// miss the true surface. A quarter is the usual figure for height grids.
const GRID_QUALITY: f64 = 0.25;
/// Skirts hang this many times the geometric error below a tile's edge,
/// which is enough to hide the step to a neighbour one level coarser.
const SKIRT_ERROR_MULTIPLE: f64 = 5.0;

/// The geometric error of a terrain tile, in metres: an estimate of the
/// largest distance between the tile's surface and the real ground. It halves
/// with each level and shrinks as the grid gets finer.
pub fn geometric_error_m(level: u8, samples: u16) -> f64 {
    let level = level.min(TileId::MAX_LEVEL);
    let circumference = WGS84_A_M * std::f64::consts::TAU;
    let samples_around = f64::from(samples.max(2)) * f64::from(TileId::columns(level));
    circumference * GRID_QUALITY / samples_around
}

/// How far below its edge a tile's skirt hangs, in metres.
pub fn skirt_height_m(level: u8, samples: u16) -> f64 {
    geometric_error_m(level, samples) * SKIRT_ERROR_MULTIPLE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_halves_with_each_level() {
        let coarse = geometric_error_m(3, 65);
        let fine = geometric_error_m(4, 65);
        assert!((coarse / fine - 2.0).abs() < 1.0e-12);
        assert!((geometric_error_m(0, 65) - 77_067.3).abs() < 1.0);
    }

    #[test]
    fn a_street_level_tile_is_accurate_to_about_a_metre() {
        let error = geometric_error_m(16, 65);
        assert!((0.5..2.0).contains(&error), "{error}");
        assert!(skirt_height_m(16, 65) > error);
    }
}
