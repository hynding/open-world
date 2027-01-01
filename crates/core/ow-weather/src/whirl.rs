//! Dust devils: whirls of dust that stand up over hot dry ground on still days.
//!
//! Where and when there are some follows from the place and the clock, so everyone who looks
//! at the same place at the same moment sees the same.

use ow_math::{SeededRng, smoothstep};

/// How long the turns are in which a square of land has one or none, in seconds.
const TURN_S: f64 = 100.0;
/// The share of the turns with one in a square when the air wavers as much as it can.
const MOST_TURNS: f64 = 0.25;
/// Air that wavers less than this lifts nothing.
const WAVERS_FROM: f64 = 0.15;
/// How long one lasts, in seconds, how tall it gets, in metres, how wide its foot is against
/// that, and how fast its rim goes round, in metres per second.
const LASTS_S: (f64, f64) = (25.0, 70.0);
const TALL_M: (f64, f64) = (5.0, 26.0);
const WIDE_SHARE: (f64, f64) = (0.045, 0.085);
const RIM_M_S: (f64, f64) = (5.0, 11.0);
/// The share of the wind's speed it goes with, and how it wanders besides: how far, in
/// metres, and how long it takes to and fro, in seconds.
const GOES_SHARE: f64 = 0.7;
const WANDERS_M: f64 = 4.0;
const WANDERS_S: (f64, f64) = (11.0, 23.0);
/// The shares of its life in which it stands up and falls apart.
const RISES: f64 = 0.15;
const FALLS: f64 = 0.75;
/// Tells its numbers from those others draw for the same place.
const SEED: u64 = 0xD057_DE71;

/// One dust devil at a moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Whirl {
    /// Where it is from the south-west corner of its square, as shares of the square's
    /// sides, not counting how far it has gone since it began.
    pub begins_at: (f64, f64),
    /// How far it has gone since, in metres east and north.
    pub gone_m: (f64, f64),
    /// How tall it is, in metres.
    pub tall_m: f64,
    /// How far its rim is from its middle at the foot, in metres.
    pub radius_m: f64,
    /// How far it has gone round, in radians: the other way round where this falls.
    pub turned_rad: f64,
    /// How much of it there is, 0 to 1: less as it stands up and falls apart.
    pub share: f64,
    /// Which of all of them it is.
    pub seed: u64,
}

/// The dust devil of a square of land at a moment, `seconds` into the clock, where the air
/// wavers as much as `wavers` says, 0 to 1 ([`crate::Weather::wavers`]), and the wind goes
/// `wind_m_s` metres per second east and north. Most squares have none most of the time.
pub fn whirl_in(
    square: (i64, i64),
    seconds: f64,
    wavers: f64,
    wind_m_s: (f64, f64),
) -> Option<Whirl> {
    let turn = (seconds / TURN_S).floor();
    let seed = [square.0, square.1, turn as i64]
        .into_iter()
        .fold(SEED, |seed, part| {
            (seed ^ part as u64)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .rotate_left(29)
        });
    let mut rng = SeededRng::new(seed);
    let chance = MOST_TURNS * smoothstep(WAVERS_FROM, 1.0, wavers);
    if rng.next_f64() >= chance {
        return None;
    }
    let lasts_s = rng.range(LASTS_S.0, LASTS_S.1);
    let age_s = seconds - turn * TURN_S - rng.range(0.0, TURN_S - lasts_s);
    if !(0.0..lasts_s).contains(&age_s) {
        return None;
    }
    let begins_at = (rng.next_f64(), rng.next_f64());
    // Most are small.
    let tall_m = TALL_M.0 + (TALL_M.1 - TALL_M.0) * rng.next_f64().powi(2);
    let radius_m = tall_m * rng.range(WIDE_SHARE.0, WIDE_SHARE.1);
    let way = if rng.next_f64() < 0.5 { -1.0 } else { 1.0 };
    let turned_rad = way * rng.range(RIM_M_S.0, RIM_M_S.1) / radius_m * age_s;
    let mut wanders = || {
        let every_s = rng.range(WANDERS_S.0, WANDERS_S.1);
        WANDERS_M * (age_s / every_s * std::f64::consts::TAU).sin()
    };
    let gone_m = (
        wind_m_s.0 * GOES_SHARE * age_s + wanders(),
        wind_m_s.1 * GOES_SHARE * age_s + wanders(),
    );
    let through = age_s / lasts_s;
    Some(Whirl {
        begins_at,
        gone_m,
        tall_m,
        radius_m,
        turned_rad,
        share: smoothstep(0.0, RISES, through) * (1.0 - smoothstep(FALLS, 1.0, through)),
        seed,
    })
}

/// The sides of the squares of land each of which has one or none, in radians of latitude and
/// of longitude: some 190 metres.
const SQUARE_RAD: f64 = 3.0e-5;
/// The mean radius of the Earth, in metres.
const EARTH_M: f64 = 6_371_008.8;

/// The dust devils within some metres of a place, which is a latitude and a longitude in
/// radians, with the places of their feet. The rest is as for [`whirl_in`].
pub fn whirls_near(
    (latitude_rad, longitude_rad): (f64, f64),
    within_m: f64,
    (seconds, wavers): (f64, f64),
    wind_m_s: (f64, f64),
) -> Vec<(Whirl, (f64, f64))> {
    if wavers <= WAVERS_FROM {
        return Vec::new();
    }
    let rows = (within_m.max(0.0) / (SQUARE_RAD * EARTH_M)).ceil() as i64;
    let narrows = latitude_rad.cos().max(0.1);
    let columns = (rows as f64 / narrows).ceil() as i64;
    let square = |rad: f64| (rad / SQUARE_RAD).floor() as i64;
    let (row, column) = (square(latitude_rad), square(longitude_rad));
    (row - rows..=row + rows)
        .flat_map(|row| (column - columns..=column + columns).map(move |east| (row, east)))
        .filter_map(|(row, column)| {
            let whirl = whirl_in((row, column), seconds, wavers, wind_m_s)?;
            let (east, north) = whirl.begins_at;
            let at = (
                (row as f64 + north) * SQUARE_RAD + whirl.gone_m.1 / EARTH_M,
                (column as f64 + east) * SQUARE_RAD + whirl.gone_m.0 / (EARTH_M * narrows),
            );
            let north_m = (at.0 - latitude_rad) * EARTH_M;
            let east_m = (at.1 - longitude_rad) * EARTH_M * narrows;
            (north_m.hypot(east_m) <= within_m).then_some((whirl, at))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(wavers: f64) -> usize {
        let squares = (0..40).flat_map(|east| (0..40).map(move |north| (east, north)));
        squares
            .filter(|square| whirl_in(*square, 1_050.0, wavers, (1.0, 0.0)).is_some())
            .count()
    }

    #[test]
    fn they_stand_up_in_hot_air_and_in_no_other() {
        assert_eq!(seen(0.0), 0);
        assert_eq!(seen(0.1), 0);
        let (some, many) = (seen(0.5), seen(1.0));
        assert!(some > 0 && many > some, "{some} {many}");
        // In the hottest hour there are still none in most places.
        assert!(many < 1_600 / 4, "{many}");
    }

    #[test]
    fn one_grows_goes_with_the_wind_and_falls_apart_without_a_jump() {
        let wind = (3.0, -1.0);
        let at = |step: u32| whirl_in((3, 8), f64::from(step) * 0.1, 1.0, wind);
        let mut lives = 0;
        for step in 1..60_000 {
            let (before, now) = (at(step - 1), at(step));
            let share = |one: Option<Whirl>| one.map_or(0.0, |one| one.share);
            assert!((share(now) - share(before)).abs() < 0.06, "at {step}");
            let Some((before, now)) = before.zip(now).filter(|(a, b)| a.seed == b.seed) else {
                lives += usize::from(now.is_some());
                continue;
            };
            let went = |of: fn(&Whirl) -> f64| (of(&now) - of(&before)) / 0.1;
            assert!((went(|one| one.gone_m.0) - 2.1).abs() < 2.4);
            assert!((went(|one| one.gone_m.1) + 0.7).abs() < 2.4);
            assert!((0.2..2.3).contains(&now.radius_m));
        }
        assert!(lives > 5, "{lives}");
    }
}
