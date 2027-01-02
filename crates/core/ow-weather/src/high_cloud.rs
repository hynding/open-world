//! High thin cloud: wisps of ice far above the weather.

use ow_math::SeededRng;
use ow_sky::WorldTime;

/// How long one stretch of high cloud takes to become another, in seconds.
const CHANGES_S: f64 = 11.0 * 3_600.0;
/// How much of what the noise gives counts as clear sky, 0 to 1.
const CLEAR_SHARE: f64 = 0.35;
/// Mixed into the time to deal it out.
const SALT: u64 = 0x6369_7272;

/// How much high thin cloud there is at a moment, from 0, none, to 1. It is
/// the same for everyone and has no part in the weather below: it dims
/// nothing and only takes the colours of the sun.
pub fn high_cloud(time: WorldTime) -> f64 {
    let x = time.unix_seconds / CHANGES_S;
    let (cell, t) = (x.floor(), x - x.floor());
    let knot = |cell: f64| SeededRng::new(SALT).fork(cell as i64 as u64).next_f64();
    let eased = t * t * (3.0 - 2.0 * t);
    let now = knot(cell) + (knot(cell + 1.0) - knot(cell)) * eased;
    ((now - CLEAR_SHARE) / (1.0 - CLEAR_SHARE)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_skies_have_wisps_and_some_have_none_and_none_come_at_once() {
        let start = WorldTime::from_utc(2024, 1, 1, 0, 0, 0.0);
        let at = |minute: u32| high_cloud(start.plus_seconds(f64::from(minute) * 60.0));
        let (mut bare, mut full, minutes) = (0, 0, 200 * 24 * 60);
        for minute in 0..minutes {
            assert!((at(minute + 1) - at(minute)).abs() < 0.01);
            bare += u32::from(at(minute) == 0.0);
            full += u32::from(at(minute) > 0.4);
        }
        assert!((0.15..0.5).contains(&(f64::from(bare) / f64::from(minutes))));
        assert!((0.15..0.5).contains(&(f64::from(full) / f64::from(minutes))));
    }
}
