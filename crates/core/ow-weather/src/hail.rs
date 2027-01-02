//! Hail: lumps of ice that fall for a minute or so out of a thunderstorm at its height.

use crate::Weather;
use ow_math::{SeededRng, smoothstep};

/// How long the turns are in which there is one fall of hail or none, in seconds, the share
/// of them with one, how long that lasts, in seconds, and the shares of it in which it
/// begins and ends.
const TURN_S: f64 = 240.0;
const SHARE: f64 = 0.55;
const LASTS_S: (f64, f64) = (45.0, 110.0);
const BEGINS: f64 = 0.12;
const ENDS: f64 = 0.75;
/// The rain, in millimetres per hour, and the strokes of lightning in a minute, between which
/// a storm comes to bring hail.
const RAIN_MM_H: (f64, f64) = (5.0, 9.0);
const STROKES_PER_MIN: (f64, f64) = (0.2, 0.9);
/// Tells its numbers from those others draw for the same turn.
const SEED: u64 = 0x6861_696c;

impl Weather {
    /// How hard it hails here `seconds` into the clock that everyone goes by, 0 for not at all
    /// to 1.
    pub fn hail(&self, seconds: f64) -> f64 {
        let storm = smoothstep(RAIN_MM_H.0, RAIN_MM_H.1, self.rain_mm_h)
            * smoothstep(STROKES_PER_MIN.0, STROKES_PER_MIN.1, self.lightning_per_min);
        if storm <= 0.0 {
            return 0.0;
        }
        let turn = (seconds / TURN_S).floor();
        let mut rng = SeededRng::new(SEED).fork(turn as i64 as u64);
        if rng.next_f64() >= SHARE {
            return 0.0;
        }
        let lasts_s = rng.range(LASTS_S.0, LASTS_S.1);
        let through = (seconds - turn * TURN_S - rng.range(0.0, TURN_S - lasts_s)) / lasts_s;
        storm * smoothstep(0.0, BEGINS, through) * (1.0 - smoothstep(ENDS, 1.0, through))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_hails_at_times_in_a_thunderstorm_and_never_in_mere_rain() {
        let storm = Weather {
            rain_mm_h: 14.0,
            lightning_per_min: 2.0,
            ..Weather::fair()
        };
        let share = |weather: &Weather| {
            let hails = (0..40_000).filter(|second| weather.hail(f64::from(*second)) > 0.5);
            hails.count() as f64 / 40_000.0
        };
        assert!((0.05..0.35).contains(&share(&storm)), "{}", share(&storm));
        let rain = Weather {
            lightning_per_min: 0.0,
            ..storm
        };
        assert_eq!(share(&rain), 0.0);
        assert_eq!(share(&Weather::fair()), 0.0);
    }

    #[test]
    fn it_comes_and_goes_by_and_by() {
        let storm = Weather {
            rain_mm_h: 14.0,
            lightning_per_min: 2.0,
            ..Weather::fair()
        };
        for tenth in 0..20_000 {
            let at = f64::from(tenth) * 0.1;
            assert!((storm.hail(at + 0.1) - storm.hail(at)).abs() < 0.05);
        }
    }
}
