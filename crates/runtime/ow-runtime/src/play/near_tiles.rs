//! Which tiles can hold what is near a place.
//!
//! Much of what the server keeps is sorted by the tile it came with. Where players are far apart
//! there are hundreds of tiles, and whoever asks what is near one place passes over all but a few
//! of them with two comparisons.

use ow_geo::{GeoRect, Geodetic, TileId};
use std::cell::Cell;

/// How far over the edge of its tile a thing may be that came with it, in metres: the front door
/// of a long building may be in the next tile.
const OVER_THE_EDGE_M: f64 = 400.0;

/// The tiles round a place.
pub(crate) struct NearTiles {
    square: GeoRect,
    /// The level that was last asked about, and the first and the last tile there.
    last: Cell<Option<(TileId, TileId)>>,
}

impl NearTiles {
    /// Those with things that may be within so many metres of a place.
    pub(crate) fn new(at: Geodetic, within_m: f64) -> Self {
        Self {
            square: GeoRect::around(at, within_m.max(0.0) + OVER_THE_EDGE_M),
            last: Cell::new(None),
        }
    }

    /// Whether a tile is one of them.
    pub(crate) fn has(&self, tile: TileId) -> bool {
        let known = self
            .last
            .get()
            .filter(|(first, _)| first.level == tile.level);
        let (first, last) = known.unwrap_or_else(|| {
            let square = &self.square;
            let of = |latitude_rad, longitude_rad| {
                TileId::containing(tile.level, latitude_rad, longitude_rad)
            };
            let found = (
                of(square.south_rad, square.west_rad),
                of(square.north_rad, square.east_rad),
            );
            self.last.set(Some(found));
            found
        });
        (first.x..=last.x).contains(&tile.x) && (first.y..=last.y).contains(&tile.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiles_round_a_place_are_near_and_others_are_not() {
        let at = Geodetic::from_degrees(34.01, -118.49, 20.0);
        for level in [12, 15, 17] {
            let near = NearTiles::new(at, 50.0);
            let own = TileId::containing(level, at.latitude_rad, at.longitude_rad);
            assert!(near.has(own));
            let wide = own.bounds().east_rad - own.bounds().west_rad;
            let away_m = |tiles: f64| tiles * wide * 6_371_000.0 * at.latitude_rad.cos();
            for east in 1..40_u32 {
                let other = TileId {
                    x: own.x + east,
                    ..own
                };
                let least_m = away_m(f64::from(east) - 1.0);
                let most_m = away_m(f64::from(east) + 1.0);
                assert!(near.has(other) || most_m > 450.0);
                assert!(!near.has(other) || least_m < 500.0);
            }
        }
    }
}
