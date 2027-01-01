//! How far the sea runs up a beach after each breaker, and what it leaves wet.
//!
//! Each breaker of [`SurfRules`] that reaches the edge of the still water goes on up the
//! sand as a thin sheet, quickly at first, stops, and slides back more slowly before the
//! next. How high it gets follows from the height of the waves and the time between them,
//! after the measurements of Stockdon and others of ten beaches ("Empirical
//! parameterization of setup, swash, and runup", Coastal Engineering 53, 2006). No wave
//! gets as far as another, and none as far everywhere.
//!
//! Heights are in metres over the still sea and places in metres east and north on the
//! sea's flat map. Nothing here keeps anything: the clock says how it is.

use crate::{GRAVITY_M_S2, SurfRules};
use ow_math::{SeededRng, sin_of_turns, smoothstep};
use std::f64::consts::TAU;

/// How steep the sand is that the run-up is worked out for, in metres up for each metre
/// along: that of the beaches of Santa Monica Bay.
const BEACH_SLOPE: f64 = 0.055;
/// Waves higher than this break so far out that they run no farther up, in metres.
const MOST_WAVE_M: f64 = 2.6;
/// How far the least of the waves gets, as a share of the farthest.
const LEAST_SHARE: f64 = 0.42;
/// The share of the time between two waves in which one goes up, and by which it is back.
const UP_BY: f64 = 0.3;
const BACK_BY: f64 = 0.9;
/// How many waves on the sand is still wet from one, and over what height at its edge that
/// fades, in metres.
const WET_FOR_WAVES: f64 = 2.6;
const WET_EDGE_M: f64 = 0.07;
/// The lobes of a wave's edge: how long each is along the shore, in metres, and how much
/// farther up it gets, as a share.
const LOBES: [(f64, f64); 4] = [(61.0, 0.12), (27.0, 0.1), (11.0, 0.07), (4.6, 0.035)];
/// Mixed into the number of a wave, so that it draws lots of its own.
const SALT: u64 = 0x0073_7761_7368;

/// The waves that run up a beach.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Swash {
    /// The breakers that bring them.
    pub surf: SurfRules,
    /// When a crest passes the map's zero, in seconds.
    pub from_s: f64,
    /// The height of the waves of the open sea, trough to crest, in metres.
    pub wave_m: f64,
}

/// A place on the shore, with what of the waves there never changes: worked out once, for
/// what is asked about it many times a second.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Strand {
    /// How far along the way the breakers go it is, in metres.
    along_m: f64,
    /// How the shore makes lobes of a wave there, -1 to 1 for each size of them.
    lobes: [f64; 4],
}

impl Strand {
    /// The place so many metres east and north.
    pub fn new(surf: &SurfRules, east_m: f64, north_m: f64) -> Self {
        let lobe = |(long_m, from): (f64, f64)| {
            // Across two ways at once, so that a shore that runs any way has them.
            let east = sin_of_turns(east_m / long_m, from);
            (east + sin_of_turns(north_m / long_m * 1.13, 2.0 * from)) * 0.5
        };
        Self {
            along_m: surf.along_across_m(east_m, north_m).0,
            lobes: [0, 1, 2, 3].map(|size: usize| lobe((LOBES[size].0, size as f64 * 1.7))),
        }
    }
}

/// One wave at one place.
#[derive(Debug, Clone, Copy)]
struct Runner {
    /// How high over the still sea it gets there, in metres.
    peak_m: f64,
    /// How long ago it came to the edge of the still water, in shares of the time between
    /// two waves.
    ago: f64,
}

/// The sea on the sand at one place.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SwashNow {
    /// How high over the still sea its edge is, in metres.
    pub edge_m: f64,
    /// How high the last wave gets or got, in metres.
    pub peak_m: f64,
    /// How far that wave is: 0 when it comes to the edge of the still water, 1 when the
    /// next does.
    pub into: f64,
}

impl SwashNow {
    /// Whether the water is on its way up.
    pub fn is_rising(&self) -> bool {
        self.into < UP_BY
    }

    /// How rough the water still is, 1 as it arrives and less the longer ago that was.
    pub fn roughness(&self) -> f64 {
        1.0 - smoothstep(UP_BY * 0.5, BACK_BY, self.into)
    }
}

impl Swash {
    /// The highest the sea runs up over its still level, in metres.
    pub fn highest_m(&self) -> f64 {
        let height_m = if self.wave_m.is_finite() {
            self.wave_m.clamp(0.0, MOST_WAVE_M)
        } else {
            0.0
        };
        if self.surf.enabled < 0.5 {
            return 0.0;
        }
        let period_s = self.surf.period_s.max(0.1);
        let long_m = GRAVITY_M_S2 * period_s * period_s / TAU;
        let size_m = (height_m * long_m).sqrt();
        let set_up = 0.35 * BEACH_SLOPE;
        let swings = (0.563 * BEACH_SLOPE * BEACH_SLOPE + 0.004).sqrt() * 0.5;
        1.1 * size_m * (set_up + swings)
    }

    /// The wave `before` waves before the last that came to a place.
    fn runner(&self, strand: &Strand, seconds: f64, before: i64) -> Runner {
        let period_s = self.surf.period_s.max(0.1);
        let waves =
            (seconds - self.from_s - strand.along_m / self.surf.speed_m_s.max(0.1)) / period_s;
        let number = waves.floor() as i64 - before;
        let mut rng = SeededRng::new(SALT ^ number as u64);
        let share = LEAST_SHARE + (1.0 - LEAST_SHARE) * rng.next_f64();
        let mut lobes = 1.0;
        for ((_, more), here) in LOBES.iter().zip(strand.lobes) {
            lobes += more * here * rng.range(-1.0, 1.0);
        }
        Runner {
            peak_m: self.highest_m() * share * lobes / LOBES_MOST,
            ago: waves - number as f64,
        }
    }

    /// How the sea is on the sand at a place at `seconds`.
    pub fn at(&self, strand: &Strand, seconds: f64) -> SwashNow {
        let last = self.runner(strand, seconds, 0);
        // As something thrown up a slope goes: fast, slower, and back faster and faster.
        let far = if last.ago < UP_BY {
            1.0 - (1.0 - last.ago / UP_BY).powi(2)
        } else {
            1.0 - ((last.ago - UP_BY) / (BACK_BY - UP_BY)).min(1.0).powi(2)
        };
        SwashNow {
            edge_m: last.peak_m * far,
            peak_m: last.peak_m,
            into: last.ago,
        }
    }

    /// How wet the waves have left sand `over_m` metres over the still sea at a place, 0 to
    /// 1: all of it where one has just been, and none once the last that came so far is
    /// some waves ago.
    pub fn wet(&self, strand: &Strand, seconds: f64, over_m: f64) -> f64 {
        let waves = WET_FOR_WAVES.ceil() as i64;
        (0..=waves)
            .map(|before| {
                let one = self.runner(strand, seconds, before);
                let since = (one.ago - UP_BY) / WET_FOR_WAVES;
                if since < 0.0 {
                    return 0.0;
                }
                let reached = smoothstep(0.0, WET_EDGE_M, one.peak_m - over_m);
                reached * (1.0 - since).max(0.0)
            })
            .fold(0.0, f64::max)
    }

    /// When a crest passes the map's zero, for one that is `along_m` metres along the way
    /// the breakers go at `seconds`, in seconds from 0 to the time between two waves.
    pub fn from_crest_s(surf: &SurfRules, along_m: f64, seconds: f64) -> f64 {
        (seconds - along_m / surf.speed_m_s.max(0.1)).rem_euclid(surf.period_s.max(0.1))
    }

    /// How fast the edge of the water goes over sand that rises `slope` metres a metre, in
    /// metres per second, up the beach above 0.
    pub fn speed_m_s(&self, strand: &Strand, seconds: f64, slope: f64) -> f64 {
        const STEP_S: f64 = 0.05;
        let ahead = self.at(strand, seconds + STEP_S).edge_m;
        let now = self.at(strand, seconds).edge_m;
        (ahead - now) / STEP_S / slope.max(0.01)
    }
}

/// The most the lobes together make of a wave.
const LOBES_MOST: f64 = 1.325;

#[cfg(test)]
mod tests {
    use super::*;

    fn day() -> Swash {
        Swash {
            surf: SurfRules::default(),
            from_s: 0.0,
            wave_m: 0.6,
        }
    }

    fn place(east_m: f64, north_m: f64) -> Strand {
        Strand::new(&SurfRules::default(), east_m, north_m)
    }

    #[test]
    fn higher_waves_run_farther_up_and_a_flat_sea_nowhere() {
        let highest = |wave_m| Swash { wave_m, ..day() }.highest_m();
        assert_eq!(highest(0.0), 0.0);
        assert_eq!(highest(f64::NAN), 0.0);
        // An ordinary day: under a metre, ten metres or more of sand.
        assert!((0.6..0.9).contains(&highest(0.6)), "{}", highest(0.6));
        assert!(highest(2.0) > highest(0.6) * 1.5);
        assert_eq!(highest(2.6), highest(9.0));
        let mut calm = day();
        calm.surf.enabled = 0.0;
        assert_eq!(calm.highest_m(), 0.0);
        let most: f64 = LOBES.iter().map(|(_, more)| more).sum();
        assert!((1.0 + most - LOBES_MOST).abs() < 1e-9);
    }

    #[test]
    fn a_wave_runs_up_fast_and_slides_back_before_the_next() {
        let swash = day();
        let strand = place(120.0, -45.0);
        let mut last = swash.at(&strand, 0.0);
        let (mut ups, mut downs, mut highest) = (0, 0, 0.0_f64);
        for tick in 1..6_000 {
            let now = swash.at(&strand, f64::from(tick) * 0.02);
            // It never jumps, not from one wave to the next either.
            let went_m = now.edge_m - last.edge_m;
            assert!(went_m.abs() < 0.02, "{went_m} m in a moment");
            assert!(now.edge_m >= 0.0 && now.edge_m <= now.peak_m + 1e-12);
            assert!(now.peak_m <= swash.highest_m() + 1e-12);
            ups += i32::from(went_m > 0.0);
            downs += i32::from(went_m < 0.0);
            highest = highest.max(now.edge_m);
            last = now;
        }
        assert!(downs > ups, "{ups} up and {downs} down");
        assert!(highest > swash.highest_m() * 0.5);
    }

    #[test]
    fn waves_differ_from_one_another_and_along_the_shore() {
        let swash = day();
        let peaks: Vec<f64> = (0..20)
            .map(|wave| {
                swash
                    .at(&place(0.0, 0.0), f64::from(wave) * 12.0 + 1.0)
                    .peak_m
            })
            .collect();
        let most = peaks.iter().copied().fold(0.0, f64::max);
        let least = peaks.iter().copied().fold(f64::MAX, f64::min);
        assert!(most > least * 1.4, "{least} to {most}");
        // Neighbours are close, and the next lobe is not the same.
        let beside = |along: f64| swash.at(&place(along, 0.0), 3.0).peak_m;
        assert!((beside(0.0) - beside(0.5)).abs() < 0.03);
        assert!((0..30).any(|at| (beside(0.0) - beside(f64::from(at))).abs() > 0.03));
    }

    #[test]
    fn sand_a_wave_has_left_is_wet_and_dries() {
        let swash = day();
        let far_up = swash.highest_m() + 0.1;
        for tick in 0..500 {
            let seconds = f64::from(tick) * 0.5;
            assert_eq!(swash.wet(&place(5.0, 5.0), seconds, far_up), 0.0);
            assert!((0.0..=1.0).contains(&swash.wet(&place(5.0, 5.0), seconds, 0.3)));
            // Low down there is always one that has just been there.
            assert!(swash.wet(&place(5.0, 5.0), seconds, 0.02) > 0.4);
        }
    }

    #[test]
    fn the_wave_comes_when_the_crest_does() {
        let surf = SurfRules::default();
        // A crest is 40 m before a place and gets there in eight seconds.
        let (east, north) = surf.place_m(100.0, 7.0);
        let strand = place(east, north);
        let from_s = Swash::from_crest_s(&surf, 60.0, 500.0);
        let swash = Swash { from_s, ..day() };
        assert!(swash.at(&strand, 508.01).into < 0.01);
        assert!(swash.at(&strand, 507.99).into > 0.99);
        assert!(swash.speed_m_s(&strand, 508.5, 0.05) > 0.5);
        assert!(swash.speed_m_s(&strand, 516.0, 0.05) < -0.2);
    }
}
