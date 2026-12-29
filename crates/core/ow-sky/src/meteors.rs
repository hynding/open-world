//! Shooting stars: grains that burn up as the Earth runs into them.
//!
//! A few come every night from anywhere. On the nights when the Earth goes through the dust a
//! comet left behind there are many, and all of them seem to come from one place among the
//! stars. The showers here are the great ones of the real calendar.

use crate::frame::{days_since_epoch, toward_star};
use crate::{WorldTime, earth_fixed};
use ow_math::{DVec3, SeededRng};
use std::f64::consts::TAU;

/// One that is seen at a moment, as a line over the sky.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Meteor {
    /// The unit vector towards its head, in the Earth-fixed frame.
    pub head: DVec3,
    /// The unit vector towards the end of its tail, in the same frame.
    pub tail: DVec3,
    /// How bright its head is now, as a magnitude: smaller is brighter.
    pub magnitude: f64,
}

/// A shower that comes every year.
struct Shower {
    /// The place among the stars its meteors come from: right ascension and declination, in
    /// degrees.
    from_deg: (f64, f64),
    /// Where the sun is along its yearly way at the height of the shower, in degrees.
    at_deg: f64,
    /// How fast it falls off before and after, in powers of ten for each degree of that way,
    /// which is about a day.
    falls: f64,
    /// How many there are an hour at its height, with the place they come from overhead, under
    /// a dark sky.
    an_hour: f64,
    /// How fast they come in, in kilometres per second.
    km_s: f64,
}

const fn shower(from_deg: (f64, f64), at_deg: f64, falls: f64, an_hour: f64, km_s: f64) -> Shower {
    Shower {
        from_deg,
        at_deg,
        falls,
        an_hour,
        km_s,
    }
}

/// The Quadrantids of January, the Lyrids of April, the Eta Aquariids of May, the Perseids of
/// August, the Orionids of October, the Leonids of November and the Geminids of December.
const SHOWERS: [Shower; 7] = [
    shower((230.0, 49.0), 283.15, 1.8, 110.0, 41.0),
    shower((271.0, 34.0), 32.32, 0.22, 18.0, 49.0),
    shower((338.0, -1.0), 45.5, 0.08, 50.0, 66.0),
    shower((48.0, 58.0), 140.0, 0.2, 100.0, 59.0),
    shower((95.0, 16.0), 208.0, 0.12, 20.0, 66.0),
    shower((152.0, 22.0), 235.27, 0.39, 15.0, 71.0),
    shower((112.0, 33.0), 262.2, 0.39, 150.0, 35.0),
];
/// How many come an hour from nowhere in particular under a dark sky, and how fast, in
/// kilometres per second.
const ANY_AN_HOUR: f64 = 10.0;
const ANY_KM_S: f64 = 45.0;
/// How many times as many there are as in nature, so that who looks up for a minute or two on
/// one of those nights sees some.
const MORE: f64 = 4.0;
/// The faintest, as a magnitude, which is brighter than in nature for a screen shows less than
/// the eye sees, and how many times as many there are for each magnitude
/// fainter.
const FAINTEST: f64 = 5.0;
const MORE_PER_MAGNITUDE: f64 = 2.4;
/// The brightest there are.
const BRIGHTEST: f64 = -5.0;
/// How often one may come, in seconds, and how long one lasts at most.
const EVERY_S: f64 = 1.0;
const LASTS_S: f64 = 1.6;
/// How high up they burn, in kilometres.
const BURN_KM: f64 = 100.0;
/// How far one goes over the sky, in radians, the least and the most, and how long its tail is
/// at most.
const GOES_RAD: (f64, f64) = (0.08, 0.42);
const TAIL_RAD: f64 = 0.2;
/// How low over the horizon one may begin, as the sine of its height.
const LOWEST: f64 = 0.12;
/// Mixed into the time to deal them out.
const SALT: u64 = 0x6d65_7465_6f72;

/// How far the sun has gone along its yearly way, in degrees from the spring equinox of the
/// year 2000.
fn sun_along_deg(time: WorldTime) -> f64 {
    let days = days_since_epoch(time);
    let round = (357.528 + 0.985_600_3 * days).to_radians();
    let along = 280.460 + 0.985_609_1 * days + 1.915 * round.sin() + 0.020 * (2.0 * round).sin();
    along.rem_euclid(360.0)
}

/// How many of a shower there are an hour on a date, with the place they come from overhead.
fn an_hour(shower: &Shower, along_deg: f64) -> f64 {
    let off_deg = (along_deg - shower.at_deg + 180.0).rem_euclid(360.0) - 180.0;
    shower.an_hour * 10.0_f64.powf(-shower.falls * off_deg.abs())
}

/// The meteors over a place at a moment of the calendar, `up` the unit vector away from the
/// Earth there and `seconds` a time that goes on evenly and is the same for everybody. The same
/// place and time always have the same ones.
pub fn meteors(time: WorldTime, up: DVec3, seconds: f64) -> Vec<Meteor> {
    let along_deg = sun_along_deg(time);
    let sources = SHOWERS.map(|shower| {
        let (ascension, declination) = shower.from_deg;
        let from = toward_star(ascension.to_radians(), declination.to_radians());
        let from = earth_fixed(from, time);
        (
            from,
            an_hour(&shower, along_deg) * from.dot(up).max(0.0),
            shower.km_s,
        )
    });
    let day = (time.unix_seconds / 86_400.0).floor() as i64 as u64;
    let now = (seconds / EVERY_S).floor() as i64;
    let before = (LASTS_S / EVERY_S).ceil() as i64;
    (now - before..=now)
        .filter_map(|turn| {
            let mut rng = SeededRng::new(SALT).fork(day).fork(turn as u64);
            let mut left = rng.next_f64() * 3_600.0 / (EVERY_S * MORE);
            let mut from = None;
            for (toward, an_hour, km_s) in sources {
                if from.is_none() && left < an_hour {
                    from = Some((toward, km_s));
                }
                left -= an_hour;
            }
            let from = from.or_else(|| {
                let toward = DVec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                );
                (left < ANY_AN_HOUR).then_some((toward.normalize_or(up), ANY_KM_S))
            })?;
            let began_s = (turn as f64 + rng.next_f64()) * EVERY_S;
            one(&mut rng, up, from, seconds - began_s)
        })
        .collect()
}

/// One that comes from a place among the stars, so many seconds after it began, if it is seen
/// then.
fn one(rng: &mut SeededRng, up: DVec3, (from, km_s): (DVec3, f64), gone_s: f64) -> Option<Meteor> {
    // Anywhere over the horizon, as much of it low as high.
    let east = up.cross(DVec3::Z).normalize_or(DVec3::X);
    let height = rng.range(LOWEST, 1.0);
    let (sin, cos) = rng.range(0.0, TAU).sin_cos();
    let level = (1.0 - height * height).max(0.0).sqrt();
    let begins = up * height + (east * cos + up.cross(east) * sin) * level;
    let peak = FAINTEST + rng.next_f64().max(1e-9).ln() / MORE_PER_MAGNITUDE.ln();
    let peak = peak.max(BRIGHTEST);
    // It goes straight away from where it comes from: hardly at all when seen near there.
    let away = (begins * from.dot(begins) - from).try_normalize()?;
    let slant = from.cross(begins).length();
    let far_rad = rng.range(GOES_RAD.0, GOES_RAD.1) * slant.max(0.1);
    let turns_rad_s = km_s / BURN_KM * height.max(0.35) * slant.max(0.1);
    let lasts_s = (far_rad / turns_rad_s).min(LASTS_S);
    if !(0.0..lasts_s).contains(&gone_s) {
        return None;
    }
    let at = |rad: f64| begins * rad.cos() + away * rad.sin();
    let head_rad = turns_rad_s * gone_s;
    // It flares up towards the end and goes out.
    let share = gone_s / lasts_s;
    let dims = if share < 0.7 {
        2.5 * (1.0 - share / 0.7)
    } else {
        3.5 * ((share - 0.7) / 0.3).powi(2)
    };
    Some(Meteor {
        head: at(head_rad),
        tail: at((head_rad - TAIL_RAD).max(0.0)),
        magnitude: peak + dims,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: DVec3 = DVec3::new(-0.395_5, -0.728_6, 0.559_2);

    /// How many come in an hour that the eye sees over a city, and all heads and tails.
    fn hour(time: WorldTime) -> (usize, Vec<Meteor>) {
        let up = UP.normalize_or(DVec3::Z);
        let mut all = Vec::new();
        let (mut count, mut was) = (0, 0);
        for step in 0..72_000 {
            let now: Vec<Meteor> = meteors(time, up, f64::from(step) * 0.05)
                .into_iter()
                .filter(|meteor| meteor.magnitude < 4.5)
                .collect();
            count += now.len().saturating_sub(was);
            was = now.len();
            all.extend(now);
        }
        (count, all)
    }

    #[test]
    fn many_come_on_the_nights_of_the_great_showers_and_few_on_others() {
        // Four in the morning in Los Angeles, when the Perseids stand high.
        let (many, seen) = hour(WorldTime::from_utc(2024, 8, 12, 11, 0, 0.0));
        let (few, _) = hour(WorldTime::from_utc(2024, 3, 5, 11, 0, 0.0));
        assert!((100..320).contains(&many), "{many} Perseids an hour");
        assert!((3..40).contains(&few), "{few} an hour in March");
        let up = UP.normalize_or(DVec3::Z);
        for meteor in seen {
            assert!((meteor.head.length() - 1.0).abs() < 1e-9);
            assert!(meteor.head.dot(up) > -0.4, "{meteor:?}");
            assert!(meteor.head.dot(meteor.tail) > TAIL_RAD.cos() - 1e-6);
        }
    }

    #[test]
    fn the_sun_is_where_the_showers_have_it() {
        for (month, day, along_deg) in [(3, 20, 359.8), (8, 12, 140.0), (12, 14, 262.2)] {
            let along = sun_along_deg(WorldTime::from_utc(2024, month, day, 12, 0, 0.0));
            let off = (along - along_deg + 180.0).rem_euclid(360.0) - 180.0;
            assert!(off.abs() < 1.0, "{month}-{day}: {along}");
        }
    }
}
