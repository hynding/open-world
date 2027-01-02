//! Birds that rest on posts by the water: gulls on street lights, and gulls, cormorants,
//! pelicans and herons on the piles of docks.
//!
//! As with the pigeons nothing here needs a server: where each bird is follows from the
//! number of its post, the clock and when it was last frightened.

use crate::insects::Outdoors;
use crate::pigeon::{Pigeon, PigeonWings};
use ow_math::{SeededRng, smoothstep};
use std::f64::consts::{PI, TAU};

/// What sort of bird rests on a post.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Percher {
    /// A western gull.
    Gull,
    /// A double-crested cormorant, which holds its wings out to dry.
    Cormorant,
    /// A brown pelican.
    Pelican,
    /// A great blue heron, which stands still for a long time.
    Heron,
}

/// The shares of the piles with a bird that have a cormorant, a pelican and a heron. The
/// rest have a gull.
const ON_PILES: [(Percher, f64); 3] = [
    (Percher::Cormorant, 0.42),
    (Percher::Pelican, 0.18),
    (Percher::Heron, 0.1),
];
/// How long one stays on its post before it goes for a flight of its own accord, from and
/// to, and how long a flight takes, in seconds.
const STAYS_S: (f64, f64) = (110.0, 260.0);
const FLIES_S: f64 = 16.0;
/// How far out a flight goes and to its sides, in metres, and how much higher than the post
/// from and to.
const OUT_M: f64 = 44.0;
const ASIDE_M: f64 = 20.0;
const HIGHER_M: (f64, f64) = (2.5, 6.0);
/// How long it takes to leave the height of the post and to come back to it, in seconds.
const RISES_S: f64 = 3.0;
/// How long one looks one way before it looks another, in seconds, and how far round, in
/// radians.
const LOOKS_S: f64 = 7.0;
const LOOKS_RAD: f64 = 0.7;
/// How long one preens and how long from one time to the next, in seconds, how often its
/// beak goes in, times a second, and how far down its head is then.
const PREENS_S: f64 = 6.0;
const PREENS_EVERY_S: f64 = 31.0;
const PREENS_HZ: f64 = 1.1;
const PREENS_DEEP: (f64, f64) = (0.25, 0.45);
/// The share of the time a cormorant holds its wings out, how long from one time to the next,
/// in seconds, how high it holds them, in radians, and how long it takes to open them.
const DRIES_SHARE: f64 = 0.65;
const DRIES_EVERY_S: f64 = 80.0;
const DRIES_RAD: f64 = 0.12;
const OPENS_S: f64 = 1.5;
/// The strongest rain and wind they rest in the open in, in millimetres an hour and metres per
/// second, and how low the sun may be, in radians: they are there from first light.
const RAIN_MOST_MM_H: f64 = 4.0;
const WIND_MOST_M_S: f64 = 16.0;
const SUN_LEAST_RAD: f64 = -0.05;

impl Percher {
    /// The sort on the pile of a dock with a seed.
    pub fn on_pile(seed: u64) -> Self {
        let mut lot = SeededRng::new(seed).fork(3).next_f64();
        for (sort, share) in ON_PILES {
            if lot < share {
                return sort;
            }
            lot -= share;
        }
        Self::Gull
    }

    /// How many times a second one beats its wings and how far, in radians: the larger the
    /// bird the slower.
    fn beats(self) -> (f64, f64) {
        match self {
            Self::Gull => (2.8, 0.5),
            Self::Cormorant => (4.2, 0.55),
            Self::Pelican => (1.5, 0.45),
            Self::Heron => (1.9, 0.6),
        }
    }

    /// How near something that goes at `speed_m_s` comes before it flies off, in metres.
    pub fn shy_m(self, speed_m_s: f64) -> f64 {
        let stands_m = match self {
            Self::Gull | Self::Pelican => 2.2,
            Self::Cormorant => 4.0,
            Self::Heron => 7.0,
        };
        stands_m + (speed_m_s * 0.7).clamp(0.0, 6.0)
    }
}

/// Whether birds rest on posts on such a day.
pub fn perchers_are_out(day: &Outdoors) -> bool {
    day.sun_rad > SUN_LEAST_RAD && day.rain_mm_h < RAIN_MOST_MM_H && day.wind_m_s < WIND_MOST_M_S
}

/// How long one that was frightened stays away, in seconds.
pub fn percher_flies_s() -> f64 {
    FLIES_S
}

/// How the bird with a seed is at `seconds` of the world's clock, from the top of its post.
/// `open_rad` is the compass direction in which there is room to fly, in radians, and `ago_s`
/// how long ago it was frightened, if it has not come back since.
pub fn percher(
    sort: Percher,
    seed: u64,
    seconds: f64,
    open_rad: f64,
    ago_s: Option<f64>,
) -> Pigeon {
    let mut own = SeededRng::new(seed).fork(5);
    let stays_s = own.range(STAYS_S.0, STAYS_S.1);
    let from_s = own.range(0.0, stays_s);
    let higher_m = own.range(HIGHER_M.0, HIGHER_M.1);
    let side = if seed.is_multiple_of(2) { 1.0 } else { -1.0 };
    let faces_rad = open_rad + own.range(-0.8, 0.8);
    let own_s = (seconds + from_s).rem_euclid(stays_s);
    let flown_s = ago_s
        .filter(|ago_s| (0.0..FLIES_S).contains(ago_s))
        .or_else(|| (own_s < FLIES_S).then_some(own_s));
    if let Some(flown_s) = flown_s {
        let (sin, cos) = open_rad.sin_cos();
        let place = |flown_s: f64| {
            let turn = (flown_s / FLIES_S).clamp(0.0, 1.0) * TAU;
            let out_m = (1.0 - turn.cos()) * 0.5 * OUT_M;
            let aside_m = side * turn.sin() * ASIDE_M;
            let up_m = higher_m
                * smoothstep(0.0, RISES_S, flown_s)
                * (1.0 - smoothstep(FLIES_S - RISES_S, FLIES_S, flown_s));
            (
                sin * out_m + cos * aside_m,
                up_m,
                cos * out_m - sin * aside_m,
            )
        };
        let (now, soon) = (place(flown_s), place(flown_s + 0.1));
        let before = place(flown_s - 0.1);
        let (hz, far_rad) = sort.beats();
        // It beats its wings to rise and glides in between.
        let beats = 1.0 - 0.75 * smoothstep(0.35, 1.0, ((flown_s * 0.31).sin() + 1.0) * 0.5);
        return Pigeon {
            at_m: now,
            heading_rad: (soon.0 - before.0).atan2(soon.2 - before.2),
            pecks: 0.0,
            nods: 0.0,
            wings: PigeonWings::Spread(0.1 + (seconds * hz * TAU).sin() * far_rad * beats),
        };
    }
    // Now this way and now that, turning at once.
    let looks = |number: f64| {
        let of = SeededRng::new(seed).fork(number as i64 as u64 ^ 0x6c6f_6f6b);
        (of.clone().next_f64() * 2.0 - 1.0) * LOOKS_RAD
    };
    let look = (seconds + from_s) / LOOKS_S;
    let turned = smoothstep(0.0, 0.08, look.fract());
    let still = if sort == Percher::Heron { 0.25 } else { 1.0 };
    let looks_rad = looks(look.floor() - 1.0) * (1.0 - turned) + looks(look.floor()) * turned;
    let dries_s = (seconds + from_s * 1.7).rem_euclid(DRIES_EVERY_S);
    let dries_for_s = DRIES_EVERY_S * DRIES_SHARE;
    let is_dry = sort != Percher::Cormorant || dries_s > dries_for_s;
    let preens_s = (seconds + from_s * 2.3).rem_euclid(PREENS_EVERY_S);
    let pecks = if is_dry && preens_s < PREENS_S && sort != Percher::Heron {
        let way = (preens_s * PREENS_HZ * TAU).sin() * 0.5 + 0.5;
        let into = (preens_s / PREENS_S * PI).sin();
        into * (PREENS_DEEP.0 + (PREENS_DEEP.1 - PREENS_DEEP.0) * way)
    } else {
        0.0
    };
    Pigeon {
        at_m: (0.0, 0.0, 0.0),
        heading_rad: faces_rad + looks_rad * still * if is_dry { 1.0 } else { 0.2 },
        pecks,
        nods: 0.0,
        wings: if is_dry {
            PigeonWings::Folded
        } else {
            let open = smoothstep(0.0, OPENS_S, dries_s)
                * (1.0 - smoothstep(-OPENS_S, 0.0, dries_s - dries_for_s));
            // They come up from its sides, and tremble a little when they are out.
            let trembles = (seconds * 5.0 * TAU).sin() * 0.012;
            PigeonWings::Held(DRIES_RAD + trembles - (1.0 - open) * 1.1)
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Percher; 4] = [
        Percher::Gull,
        Percher::Cormorant,
        Percher::Pelican,
        Percher::Heron,
    ];

    #[test]
    fn a_pile_has_any_of_the_four_and_most_have_a_cormorant() {
        let count = |sort: Percher| {
            (0..1_000)
                .filter(|seed| Percher::on_pile(*seed) == sort)
                .count()
        };
        let counts = ALL.map(count);
        assert!(counts.iter().all(|many| *many > 50), "{counts:?}");
        assert_eq!(counts.iter().max(), Some(&counts[1]), "{counts:?}");
    }

    #[test]
    fn one_rests_most_of_the_time_and_comes_back_to_its_post() {
        for (seed, sort) in ALL.into_iter().enumerate() {
            let seed = seed as u64 * 91 + 7;
            let at = |second: f64| percher(sort, seed, second, 1.0, None);
            let mut resting = 0;
            let mut last = at(0.0).at_m;
            for tenth in 1..20_000 {
                let bird = at(f64::from(tenth) * 0.1);
                let (east, up, north) = bird.at_m;
                let went_m = (east - last.0).hypot(north - last.2).hypot(up - last.1);
                assert!(
                    went_m < 2.2,
                    "{sort:?} went {went_m} m in a tenth of a second"
                );
                last = bird.at_m;
                let is_up = matches!(bird.wings, PigeonWings::Spread(_));
                resting += i32::from(!is_up);
                assert!(is_up || bird.at_m == (0.0, 0.0, 0.0));
                assert!((0.0..=1.0).contains(&bird.pecks));
            }
            assert!((17_000..19_900).contains(&resting), "{sort:?}: {resting}");
        }
    }

    #[test]
    fn one_that_is_frightened_goes_out_over_the_open() {
        for sort in ALL {
            // To the east, where it is open.
            let out = percher(sort, 12, 50.0, PI * 0.5, Some(FLIES_S * 0.5)).at_m;
            assert!(out.0 > OUT_M * 0.9 && out.1 > 2.0, "{out:?}");
            assert!(sort.shy_m(5.0) > sort.shy_m(0.0));
        }
    }

    #[test]
    fn only_a_cormorant_holds_its_wings_out() {
        for sort in ALL {
            let held = (0..400)
                .map(|second| percher(sort, 3, f64::from(second), 0.0, None).wings)
                .filter(|wings| matches!(wings, PigeonWings::Held(_)))
                .count();
            assert_eq!(held > 150, sort == Percher::Cormorant, "{sort:?}: {held}");
        }
    }

    #[test]
    fn they_are_gone_at_night_and_in_a_storm() {
        let day = Outdoors {
            air_c: 18.0,
            wind_m_s: 4.0,
            rain_mm_h: 0.0,
            sun_rad: 0.5,
            day_of_year: 100.0,
        };
        assert!(perchers_are_out(&day));
        for other in [
            Outdoors {
                sun_rad: -0.3,
                ..day
            },
            Outdoors {
                wind_m_s: 22.0,
                ..day
            },
            Outdoors {
                rain_mm_h: 9.0,
                ..day
            },
        ] {
            assert!(!perchers_are_out(&other));
        }
    }
}
