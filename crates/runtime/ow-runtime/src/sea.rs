//! The one sea: the waves the server floats things on and the viewer
//! draws are these.

use ow_geo::{Geodetic, TileId};
use ow_ocean::{SwellTrain, Wave};

/// The level whose tiles hold the pattern of waves once: the finest of
/// terrain, about 600 m from south to north.
pub(crate) const PATCH_LEVEL: u8 = 15;
/// The latitude the waves are the right length at, in radians: that of
/// Los Angeles. Tiles narrow toward the poles, and the waves with them.
const PATCH_LATITUDE_RAD: f64 = 0.594;
/// How many trains the swell has.
const SWELL_TRAINS: usize = ow_port_render::MAX_SWELL;
/// The way the swell travels, in radians clockwise from north: in from
/// the open ocean, toward the east-north-east.
const SWELL_TOWARD_RAD: f64 = 1.1;
/// The seed of the swell.
const SWELL_SEED: u64 = 0x5E1;

/// The size of the patch the waves repeat over, in metres east and north.
pub(crate) fn patch_m() -> (f64, f64) {
    let north_m = TileId::size_rad(PATCH_LEVEL) * ow_geo::MEAN_RADIUS_M;
    (north_m * PATCH_LATITUDE_RAD.cos(), north_m)
}

/// The trains of the swell.
pub(crate) fn swell_trains() -> Vec<SwellTrain> {
    ow_ocean::swell(SWELL_TRAINS, patch_m(), SWELL_TOWARD_RAD, SWELL_SEED)
}

/// The waves of the swell when they are `height_m` metres high, trough to
/// crest.
pub(crate) fn waves(trains: &[SwellTrain], height_m: f64) -> Vec<Wave> {
    trains
        .iter()
        .map(|train| Wave {
            amplitude_m: train.share * height_m,
            ..train.wave
        })
        .collect()
}

/// The sea's own flat map: metres east and north, in which a patch is as
/// large everywhere, so that waves on it fit the tiles they are drawn on.
pub(crate) fn sea_map(at: Geodetic) -> (f64, f64) {
    let (east_m, north_m) = patch_m();
    let patch_rad = TileId::size_rad(PATCH_LEVEL);
    (
        at.longitude_rad / patch_rad * east_m,
        at.latitude_rad / patch_rad * north_m,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    #[test]
    fn a_wave_on_the_map_is_the_wave_on_the_tile() {
        let trains = swell_trains();
        let mut sea = ow_ocean::Ocean::calm(0.0);
        sea.waves = waves(&trains, 2.0);
        let at = Geodetic::from_degrees(34.0071, -118.5063, 0.0);
        let bounds = TileId::containing(PATCH_LEVEL, at.latitude_rad, at.longitude_rad).bounds();
        let u = (at.longitude_rad - bounds.west_rad) / bounds.width_rad();
        let v = (at.latitude_rad - bounds.south_rad) / bounds.height_rad();
        let seconds = 1234.5;
        // What the renderer is told to draw there.
        let drawn: f64 = trains
            .iter()
            .map(|train| {
                let turns = f64::from(train.across_east) * u + f64::from(train.across_north) * v
                    - seconds / train.wave.period_s();
                2.0 * train.share * (train.wave.phase_rad + TAU * turns).sin()
            })
            .sum();
        let (east, north) = sea_map(at);
        let floats = sea.height_m(east, north, seconds);
        assert!((drawn - floats).abs() < 1e-4, "{drawn} {floats}");
    }
}
