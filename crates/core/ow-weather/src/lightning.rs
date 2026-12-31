//! Where and when lightning strikes.
//!
//! The strikes of a storm are dealt out by the seconds everyone shares and
//! by squares of the map, so whoever asks, for whatever stretch of time,
//! finds the same ones: a player sees the flash another hears.

use std::f64::consts::TAU;

use ow_math::{SeededRng, length_2d};

/// Metres in a radian of latitude.
const METRES_PER_RAD: f64 = 6_371_000.0;
/// The side of the squares strikes are dealt to, in radians: about 10 km.
const SQUARE_RAD: f64 = 0.001_57;
/// The length of the slots of time they are dealt to, in seconds.
const SLOT_S: f64 = 4.0;
/// How far off a strike is still within sight, for the rate a weather
/// states, in metres.
const WITHIN_SIGHT_M: f64 = 9_000.0;
/// Mixed into the slot and the square.
const SALT: u64 = 0x626f_6c74;

/// One stroke of lightning from cloud to ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strike {
    /// When, in the seconds it was asked for in.
    pub at_s: f64,
    /// Where, in radians.
    pub latitude_rad: f64,
    /// Where, in radians.
    pub longitude_rad: f64,
    /// How bright, from about 0.5 to 1.
    pub strength: f64,
    /// A number of its own, which its shape is made from.
    pub seed: u64,
}

/// The strikes from `from_s` up to `to_s` within `within_m` metres of a
/// place given by its latitude and longitude in radians, where `per_min` of
/// them fall within sight in a minute. No more than the last minute is
/// looked through.
pub fn strikes(at: (f64, f64), within_m: f64, per_min: f64, span_s: (f64, f64)) -> Vec<Strike> {
    strikes_where(at, within_m, per_min, |_, _| per_min, span_s)
}

/// The same where the weather is not the same all around: `per_min` gives how many fall within
/// sight in a minute at a place so many metres east and north, and is never over `most`.
pub fn strikes_where(
    (latitude_rad, longitude_rad): (f64, f64),
    within_m: f64,
    most: f64,
    per_min: impl Fn(f64, f64) -> f64,
    (from_s, to_s): (f64, f64),
) -> Vec<Strike> {
    let mut found = Vec::new();
    let is_sound = [latitude_rad, longitude_rad, within_m, most, from_s, to_s]
        .into_iter()
        .all(f64::is_finite);
    if !is_sound || most <= 0.0 || to_s <= from_s {
        return found;
    }
    let from_s = from_s.max(to_s - 60.0);
    let shrinks = latitude_rad.cos().max(0.05);
    let (north, east) = (
        latitude_rad / SQUARE_RAD,
        longitude_rad * shrinks_of(latitude_rad) / SQUARE_RAD,
    );
    let across = (within_m / METRES_PER_RAD / SQUARE_RAD).min(8.0);
    let square_m2 = (SQUARE_RAD * METRES_PER_RAD).powi(2);
    let sight_m2 = WITHIN_SIGHT_M * WITHIN_SIGHT_M * TAU / 2.0;
    let chance = |per_min: f64| (per_min * SLOT_S / 60.0 * square_m2 / sight_m2).clamp(0.0, 1.0);
    for slot in (from_s / SLOT_S).floor() as i64..=(to_s / SLOT_S).floor() as i64 {
        for row in (north - across).floor() as i64..=(north + across).floor() as i64 {
            for column in (east - across).floor() as i64..=(east + across).floor() as i64 {
                let mut rng = SeededRng::new(SALT)
                    .fork(slot as u64)
                    .fork(row as u64)
                    .fork(column as u64);
                let at_s = (slot as f64 + rng.next_f64()) * SLOT_S;
                // Whoever asks deals it out alike, and its own place says whether it falls.
                let dealt = rng.next_f64();
                if dealt >= chance(most) {
                    continue;
                }
                let latitude = (row as f64 + rng.next_f64()) * SQUARE_RAD;
                let longitude =
                    (column as f64 + rng.next_f64()) * SQUARE_RAD / shrinks_of(latitude_rad);
                let east_m = (longitude - longitude_rad) * shrinks * METRES_PER_RAD;
                let north_m = (latitude - latitude_rad) * METRES_PER_RAD;
                let away_m = length_2d(east_m, north_m);
                let is_due = dealt < chance(per_min(east_m, north_m));
                if is_due && away_m <= within_m && (from_s..to_s).contains(&at_s) {
                    found.push(Strike {
                        at_s,
                        latitude_rad: latitude,
                        longitude_rad: longitude,
                        strength: rng.range(0.5, 1.0),
                        seed: rng.next_u64(),
                    });
                }
            }
        }
    }
    found.sort_by(|a, b| a.at_s.total_cmp(&b.at_s));
    found
}

/// How much narrower a degree of longitude is than one of latitude, the same
/// over a band of latitudes a few hundred kilometres wide, so that everyone
/// in a region cuts it into the same squares.
fn shrinks_of(latitude_rad: f64) -> f64 {
    const BAND_RAD: f64 = 0.07;
    ((latitude_rad / BAND_RAD).round() * BAND_RAD)
        .cos()
        .max(0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(latitude: f64, longitude: f64) -> (f64, f64) {
        (latitude.to_radians(), longitude.to_radians())
    }

    #[test]
    fn as_many_fall_within_sight_as_the_weather_says() {
        let mut count = 0;
        for minute in 0..200 {
            let from_s = f64::from(minute) * 60.0;
            count += strikes(
                at(34.02, -118.5),
                WITHIN_SIGHT_M,
                3.0,
                (from_s, from_s + 60.0),
            )
            .len();
        }
        assert!((500..700).contains(&count), "{count} in 200 minutes");
        assert!(strikes(at(34.02, -118.5), 9_000.0, 0.0, (0.0, 60.0)).is_empty());
    }

    #[test]
    fn they_fall_where_the_storm_is_and_who_is_in_it_sees_the_same_ones() {
        let storm = |east_m: f64, _: f64| if east_m < -8_000.0 { 4.0 } else { 0.0 };
        let span_s = (0.0, 60.0);
        let ahead = strikes_where(at(34.02, -118.5), 30_000.0, 4.0, storm, span_s);
        assert!(!ahead.is_empty());
        let all = strikes(at(34.02, -118.5), 30_000.0, 4.0, span_s);
        assert!(ahead.len() < all.len());
        for strike in &ahead {
            assert!(strike.longitude_rad.to_degrees() < -118.58);
            assert!(all.contains(strike));
        }
    }

    #[test]
    fn everyone_finds_the_same_ones_whatever_they_ask_for() {
        let here = strikes(at(34.02, -118.5), 9_000.0, 6.0, (100.0, 160.0));
        let there = strikes(at(34.05, -118.45), 40_000.0, 6.0, (90.0, 150.0));
        let mut frame_by_frame = Vec::new();
        for tick in 0..600 {
            let from_s = 100.0 + f64::from(tick) / 10.0;
            let to_s = 100.0 + f64::from(tick + 1) / 10.0;
            frame_by_frame.extend(strikes(at(34.02, -118.5), 9_000.0, 6.0, (from_s, to_s)));
        }
        assert_eq!(here, frame_by_frame);
        assert!(!here.is_empty());
        for strike in here.iter().filter(|strike| strike.at_s < 150.0) {
            assert!(there.contains(strike));
        }
    }
}
