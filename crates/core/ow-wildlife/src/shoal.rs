//! Shoals of small fish that are driven to the top of the water.
//!
//! Anchovies and sardines crowd together where something hunts them from below, and the sea
//! boils with them for some minutes. Birds see it from far off. Where and when there is one
//! follows from the place and the clock, so everyone who looks at the same place at the same
//! moment sees the same.

use ow_math::{SeededRng, smoothstep};

/// How long the turns are in which a square of the sea has one or none, in seconds, and the
/// share of them with one.
const TURN_S: f64 = 420.0;
const SHARE: f64 = 0.45;
/// How long one lasts, in seconds, how far it reaches from its middle, in metres, and how fast
/// it goes along, in metres per second.
const LASTS_S: (f64, f64) = (150.0, 320.0);
const RADIUS_M: (f64, f64) = (4.5, 9.0);
const DRIFTS_M_S: f64 = 0.35;
/// The shares of its life in which it gathers and scatters.
const GATHERS: f64 = 0.12;
const SCATTERS: f64 = 0.86;
/// The sides of the squares of the sea, in radians of latitude and of longitude: some 450
/// metres.
const SQUARE_RAD: f64 = 7.0e-5;
/// The mean radius of the Earth, in metres.
const EARTH_M: f64 = 6_371_008.8;
/// Tells its numbers from those others draw for the same place.
const SEED: u64 = 0x5348_4F41_4C53;

/// How deep the sea is at least where there are any, in metres.
pub const SHOAL_DEPTH_M: f64 = 3.5;

/// A shoal of fish at the top of the water, at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shoal {
    /// Where its middle is, as a latitude and a longitude in radians.
    pub at: (f64, f64),
    /// How far it reaches from there, in metres.
    pub radius_m: f64,
    /// How much of it there is, 0 to 1: less as it gathers and scatters.
    pub share: f64,
    /// How long it has been there, in seconds.
    pub been_s: f64,
    /// How much longer it will be there, in seconds.
    pub left_s: f64,
    /// Which of all of them it is.
    pub seed: u64,
}

/// The shoal of a square of the sea `seconds` into the clock, if it has one.
fn shoal_in((row, column): (i64, i64), seconds: f64) -> Option<Shoal> {
    // Each square has turns of its own, or all of them would change at once.
    let own = SeededRng::new(SEED)
        .fork(row as u64)
        .fork(column as u64)
        .next_f64();
    let seconds = seconds + own * TURN_S;
    let turn = (seconds / TURN_S).floor();
    let mut rng = SeededRng::new(SEED ^ 1)
        .fork(row as u64)
        .fork(column as u64)
        .fork(turn as i64 as u64);
    if rng.next_f64() >= SHARE {
        return None;
    }
    let lasts_s = rng.range(LASTS_S.0, LASTS_S.1);
    let been_s = seconds - turn * TURN_S - rng.range(0.0, TURN_S - lasts_s);
    if !(0.0..lasts_s).contains(&been_s) {
        return None;
    }
    let (north, east) = (rng.range(0.2, 0.8), rng.range(0.2, 0.8));
    let (sin, cos) = rng.range(0.0, std::f64::consts::TAU).sin_cos();
    let went_rad = DRIFTS_M_S * been_s / EARTH_M;
    let latitude = (row as f64 + north) * SQUARE_RAD + went_rad * cos;
    let longitude = (column as f64 + east) * SQUARE_RAD + went_rad * sin;
    let through = been_s / lasts_s;
    Some(Shoal {
        at: (latitude, longitude),
        radius_m: rng.range(RADIUS_M.0, RADIUS_M.1),
        share: smoothstep(0.0, GATHERS, through) * (1.0 - smoothstep(SCATTERS, 1.0, through)),
        been_s,
        left_s: lasts_s - been_s,
        seed: rng.next_u64(),
    })
}

/// The shoals whose middles are within some metres of a place, a latitude and a longitude in
/// radians, `seconds` into the clock that everyone goes by. Whether the sea is deep enough
/// there, [`SHOAL_DEPTH_M`], is for whoever asks to find out.
pub fn shoals_near((latitude, longitude): (f64, f64), within_m: f64, seconds: f64) -> Vec<Shoal> {
    let narrows = latitude.cos().max(0.1);
    let rows = (within_m.max(0.0) / (SQUARE_RAD * EARTH_M)).ceil() as i64;
    let columns = (rows as f64 / narrows).ceil() as i64;
    let square = |rad: f64| (rad / SQUARE_RAD).floor() as i64;
    let (row, column) = (square(latitude), square(longitude));
    (row - rows..=row + rows)
        .flat_map(|row| (column - columns..=column + columns).map(move |column| (row, column)))
        .filter_map(|square| shoal_in(square, seconds))
        .filter(|shoal| {
            let north_m = (shoal.at.0 - latitude) * EARTH_M;
            let east_m = (shoal.at.1 - longitude) * EARTH_M * narrows;
            north_m.hypot(east_m) <= within_m
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAY: (f64, f64) = (0.5934, -2.0682);

    #[test]
    fn there_is_often_one_off_a_beach_and_never_many() {
        let mut with_one = 0;
        for minute in 0..600 {
            let near = shoals_near(BAY, 600.0, f64::from(minute) * 60.0).len();
            assert!(near < 9, "{near} at once");
            with_one += u32::from(near > 0);
        }
        // The half of these that lies on the land is left out by whoever asks.
        assert!((240..590).contains(&with_one), "{with_one} of 600 minutes");
    }

    #[test]
    fn two_who_look_from_different_places_see_the_same_one() {
        let seconds = 5_000.0;
        let all = shoals_near(BAY, 1_500.0, seconds);
        assert!(!all.is_empty());
        for shoal in &all {
            let from_there = shoals_near(shoal.at, 40.0, seconds);
            assert!(from_there.contains(shoal));
        }
    }

    #[test]
    fn one_gathers_drifts_and_scatters() {
        let (first, began_s) = (0..4_000)
            .find_map(|step| {
                let seconds = f64::from(step) * 2.0;
                let near = shoals_near(BAY, 900.0, seconds);
                let young = near.into_iter().find(|shoal| shoal.been_s < 2.0)?;
                Some((young, seconds))
            })
            .unwrap();
        assert!(first.share < 0.1);
        let lasts_s = first.been_s + first.left_s;
        let later = |share: f64| {
            let all = shoals_near(BAY, 1_200.0, began_s + lasts_s * share);
            all.into_iter().find(|shoal| shoal.seed == first.seed)
        };
        assert!(later(0.5).unwrap().share > 0.99);
        assert!(later(0.97).unwrap().share < 0.2);
        assert!(later(1.05).is_none());
        let went_m = (later(0.5).unwrap().at.0 - first.at.0).abs() * EARTH_M;
        assert!(went_m < DRIFTS_M_S * lasts_s);
    }
}
