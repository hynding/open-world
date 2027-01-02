//! Heaped clouds: small ones that stand over warm land of an afternoon, and the towers of
//! thunderstorms, which spread out flat where the air no longer rises.
//!
//! Where they stand, how high they get and how they grow and fall apart follows from the
//! place and the clock, so that everyone who looks sees the same ones.

use crate::Weather;
use ow_math::{SeededRng, smoothstep};

/// The side of the squares of land and sea that have one cloud or none, in metres.
const SQUARE_M: f64 = 8_000.0;
/// How long the turns are in which a square has one or none, in seconds.
const TURN_S: f64 = 3_000.0;
/// The share of its turn in which a cloud grows, and after which it falls apart.
const GROWS: f64 = 0.3;
const FADES: f64 = 0.78;
/// The height of their flat undersides, in metres.
const BASE_M: f64 = 1_150.0;
/// How high clouds reach above that over warm land, in metres, and how high the towers do.
const HEAP_TALL_M: (f64, f64) = (900.0, 3_400.0);
const TOWER_TALL_M: (f64, f64) = (7_000.0, 10_500.0);
/// How wide they are to each side, as a share of how tall.
const WIDE_SHARE: (f64, f64) = (0.42, 0.62);
/// How far inland the land is warm enough, in metres: none nearer, and as many as there can
/// be from there on.
const INLAND_M: (f64, f64) = (5_000.0, 15_000.0);
/// How high the sun has to have got for the land to have warmed, in radians.
const SUN_RAD: (f64, f64) = (0.35, 0.8);
/// The share of the squares inland with a cloud on a clear day, and when half the sky is
/// clouded.
const CLEAR_SHARE: f64 = 0.1;
const CLOUDED_SHARE: f64 = 0.6;
/// How far inland the mountains are over which some clouds grow into towers by themselves, in
/// metres, how warm it has to be by the coast for that, in degrees Celsius, and the share of
/// the squares there with one.
const MOUNTAINS_M: (f64, f64) = (24_000.0, 34_000.0);
const HOT_C: (f64, f64) = (18.0, 23.0);
const MOUNTAIN_SHARE: f64 = 0.16;
/// The share of the squares with a tower where there is a thunderstorm, and so many strokes
/// of lightning in a minute make one.
const STORM_SHARE: f64 = 0.85;
const STORM_PER_MIN: f64 = 0.8;
/// Rain from which clouds over it heap up as well, in millimetres per hour.
const SHOWER_MM_H: (f64, f64) = (1.5, 6.0);
/// How much of a thunderstorm a downpour without lightning is, 0 to 1.
const DOWNPOUR: f64 = 0.7;
/// The radius of the Earth, in metres.
const EARTH_M: f64 = 6_371_000.0;
/// Tells its numbers from those others draw for the same place.
const SEED: u64 = 0x746f_7765_7273;

/// What makes clouds heap up over a place.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Heaping {
    /// The share of the squares round it that have a cloud of any kind, 0 to 1.
    pub share: f64,
    /// How much of a thunderstorm there is, 0 to 1: from half of one on they are towers.
    pub storm: f64,
    /// The share of the squares whose cloud has grown into a tower by itself, 0 to 1.
    pub grows: f64,
}

/// A heaped cloud at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tower {
    /// The middle of its underside: latitude and longitude, in radians.
    pub place_rad: (f64, f64),
    /// How far off that is, in metres east and north.
    pub away_m: (f64, f64),
    /// The height of its underside over the sea, in metres.
    pub base_m: f64,
    /// How high it reaches over that now, in metres.
    pub tall_m: f64,
    /// How far it reaches to each side, in metres, without what spreads out at its top.
    pub half_m: f64,
    /// How much its top has spread out flat, 0 to 1.
    pub anvil: f64,
    /// How much of it there is, 0 to 1: less as it begins and falls apart.
    pub share: f64,
    /// Which of all of them it is.
    pub seed: u64,
}

impl Weather {
    /// What heaps clouds up so many metres east and north of here, `inland_m` metres from the
    /// coast, 0 and less over the sea, with the sun so high, in radians.
    pub fn heaping(&self, (east_m, north_m): (f64, f64), inland_m: f64, sun_rad: f64) -> Heaping {
        let storm = self.horizon.lightning_per_min(east_m, north_m);
        let rain = self.horizon.rain_mm_h(east_m, north_m);
        let shower = smoothstep(SHOWER_MM_H.0, SHOWER_MM_H.1, rain);
        // Where it pours the clouds stand as high as where it thunders.
        let pours = DOWNPOUR * smoothstep(SHOWER_MM_H.1, SHOWER_MM_H.1 * 1.5, rain);
        let storm = (storm / STORM_PER_MIN).clamp(0.0, 1.0).max(pours);
        let warm = smoothstep(INLAND_M.0, INLAND_M.1, inland_m)
            * smoothstep(SUN_RAD.0, SUN_RAD.1, sun_rad);
        // A whole cover lets no sun through to the land.
        let clouded =
            smoothstep(0.1, 0.45, self.cloud_cover) * smoothstep(0.95, 0.7, self.cloud_cover);
        let sunny = smoothstep(0.95, 0.6, self.cloud_cover);
        // Far inland, over the mountains, a few grow into towers of a hot summer's afternoon.
        let grows = MOUNTAIN_SHARE
            * warm
            * sunny
            * smoothstep(MOUNTAINS_M.0, MOUNTAINS_M.1, inland_m)
            * smoothstep(HOT_C.0, HOT_C.1, self.temperature_c);
        let heaps = warm * sunny * (CLEAR_SHARE + (CLOUDED_SHARE - CLEAR_SHARE) * clouded);
        Heaping {
            share: heaps.max(storm.max(shower * 0.5) * STORM_SHARE).max(grows),
            storm,
            grows,
        }
    }
}

/// The heaped clouds within so many metres of a place, `seconds` into the clock, the nearest
/// first. `heaping` says what makes some so many metres east and north of the place, whose
/// latitude and longitude are in radians.
pub fn towers_near(
    (latitude_rad, longitude_rad): (f64, f64),
    within_m: f64,
    seconds: f64,
    heaping: &dyn Fn(f64, f64) -> Heaping,
) -> Vec<Tower> {
    let side_rad = SQUARE_M / EARTH_M;
    let east_scale = latitude_rad.cos().max(0.05);
    let row = (latitude_rad / side_rad).floor() as i64;
    let reach = (within_m / SQUARE_M).ceil() as i64;
    let mut towers = Vec::new();
    for row in row - reach..=row + reach {
        // As wide as they are deep, whatever the latitude.
        let wide_rad = side_rad / ((row as f64 + 0.5) * side_rad).cos().max(0.05);
        let column = (longitude_rad / wide_rad).floor() as i64;
        for column in column - reach..=column + reach {
            let mut rng = SeededRng::new(SEED).fork(row as u64).fork(column as u64);
            let clock = seconds / TURN_S + rng.next_f64();
            let mut rng = rng.fork(clock.floor() as i64 as u64);
            let place_rad = (
                (row as f64 + rng.next_f64()) * side_rad,
                (column as f64 + rng.next_f64()) * wide_rad,
            );
            let away_m = (
                (place_rad.1 - longitude_rad) * EARTH_M * east_scale,
                (place_rad.0 - latitude_rad) * EARTH_M,
            );
            if ow_math::hypot(away_m.0, away_m.1) > within_m {
                continue;
            }
            let heaping = heaping(away_m.0, away_m.1);
            let lot = rng.next_f64();
            if lot >= heaping.share {
                continue;
            }
            let (tall, wide, seed) = (rng.next_f64(), rng.next_f64(), rng.next_u64());
            let between = |(least, most): (f64, f64), at: f64| least + (most - least) * at;
            let is_tower = heaping.storm >= 0.5 || lot < heaping.grows;
            let whole_m = between(if is_tower { TOWER_TALL_M } else { HEAP_TALL_M }, tall);
            let age = clock - clock.floor();
            let grown = smoothstep(0.0, GROWS, age);
            towers.push(Tower {
                place_rad,
                away_m,
                base_m: BASE_M,
                tall_m: whole_m * (0.35 + 0.65 * grown),
                half_m: whole_m * between(WIDE_SHARE, wide) * (0.55 + 0.45 * grown),
                anvil: if is_tower {
                    smoothstep(GROWS * 0.7, GROWS * 1.6, age)
                } else {
                    0.0
                },
                share: smoothstep(0.0, 0.08, age) * smoothstep(1.0, FADES, age),
                seed,
            });
        }
    }
    let far = |tower: &Tower| ow_math::hypot(tower.away_m.0, tower.away_m.1);
    towers.sort_by(|a, b| far(a).total_cmp(&far(b)));
    towers
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Horizon;

    const HERE: (f64, f64) = (0.5935, -2.068);

    #[test]
    fn heaps_stand_inland_of_an_afternoon_and_not_at_night_or_by_the_sea() {
        let weather = Weather {
            cloud_cover: 0.45,
            ..Weather::fair()
        };
        let share = |inland_m, sun_rad| weather.heaping((0.0, 0.0), inland_m, sun_rad).share;
        assert!(share(30_000.0, 1.0) > 0.5);
        assert_eq!(share(0.0, 1.0), 0.0);
        assert_eq!(share(30_000.0, -0.3), 0.0);
        let clear = Weather::fair().heaping((0.0, 0.0), 30_000.0, 1.0).share;
        assert!(clear > 0.0 && clear < 0.2);
    }

    #[test]
    fn a_few_grow_over_the_mountains_of_a_hot_afternoon() {
        let hot = Weather {
            cloud_cover: 0.3,
            temperature_c: 25.0,
            ..Weather::fair()
        };
        let cool = Weather {
            temperature_c: 14.0,
            ..hot
        };
        let grows = |weather: &Weather, inland_m| weather.heaping((0.0, 0.0), inland_m, 1.0).grows;
        assert!(grows(&hot, 40_000.0) > 0.1);
        assert_eq!(grows(&hot, 15_000.0), 0.0);
        assert_eq!(grows(&cool, 40_000.0), 0.0);
        let heaping = |_: f64, _: f64| hot.heaping((0.0, 0.0), 40_000.0, 1.0);
        let towers = towers_near(HERE, 40_000.0, 5.0e8, &heaping);
        let tall = towers.iter().filter(|tower| tower.anvil > 0.0).count();
        assert!(
            tall >= 1 && tall * 2 < towers.len(),
            "{tall} of {}",
            towers.len()
        );
    }

    #[test]
    fn towers_stand_where_there_is_lightning() {
        let weather = Weather {
            horizon: Horizon::along(std::f64::consts::PI * 1.5, |toward_m| {
                let storm = smoothstep(9_000.0, 15_000.0, toward_m);
                (12.0 * storm, 2.0 * storm)
            }),
            ..Weather::fair()
        };
        let heaping = |east_m: f64, north_m: f64| weather.heaping((east_m, north_m), 0.0, 0.5);
        let towers = towers_near(HERE, 40_000.0, 5.0e8, &heaping);
        assert!(towers.len() >= 8, "{}", towers.len());
        assert!(towers.iter().all(|tower| tower.away_m.0 < -5_000.0));
        assert!(towers.iter().any(|tower| tower.tall_m > 6_000.0));
        assert!(towers.iter().any(|tower| tower.anvil > 0.5));
    }

    #[test]
    fn those_side_by_side_see_the_same_ones_and_they_change_slowly() {
        let heaping = |_: f64, _: f64| Heaping {
            share: 0.5,
            storm: 1.0,
            grows: 0.0,
        };
        let one = towers_near(HERE, 30_000.0, 7_000.0, &heaping);
        let other = towers_near((HERE.0 + 1.0e-6, HERE.1), 30_000.0, 7_000.0, &heaping);
        assert_eq!(
            one.first().map(|t| t.place_rad),
            other.first().map(|t| t.place_rad)
        );
        for tower in &one {
            let later = towers_near(HERE, 30_000.0, 7_010.0, &heaping);
            if let Some(later) = later.iter().find(|later| later.seed == tower.seed) {
                assert!((later.tall_m - tower.tall_m).abs() < 250.0);
                assert!((later.share - tower.share).abs() < 0.08);
            } else {
                assert!(tower.share < 0.08);
            }
        }
    }
}
