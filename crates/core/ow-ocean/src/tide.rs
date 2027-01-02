//! The tide.
//!
//! A tide is the sum of a few dozen steady swings, each as long as some turn of
//! the Earth, the moon or the sun makes it. How far each goes and how far behind
//! the moon it runs is measured at a place and does not change. A world
//! gives those of its own coast, as they are published for the nearest gauge, and then high
//! and low water come within some minutes of when they really do.

use ow_rules::rule_struct;

rule_struct! {
    /// How the tide goes.
    pub struct TideRules under "tide" {
        /// 1 has the sea rise and fall with the tide; 0 keeps it at its level.
        enabled: 1.0,
        /// How large the tide is beside the real one, as a multiple.
        scale: 1.0,
        /// The height of the sea between the tides over the zero of the ground's
        /// heights, in metres. Where heights are told over the low water of charts,
        /// as by default, it is about half the tide.
        mean_m: 0.79,
    }
}

/// The moment tides are counted from, noon of 1 January 2000, as a Julian day.
const NOON_2000_JULIAN_DAY: f64 = 2_451_545.0;

/// Which slow swing of the moon's path a part of the tide goes along with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MoonsPath {
    /// None: those the sun makes, which the moon's path does not change.
    None,
    /// That of the moon's twice a day, M2.
    M2,
    /// That of the moon's and the sun's declination once a day, K1.
    K1,
    /// That of the moon's and the sun's declination twice a day, K2.
    K2,
    /// That of the moon's once a day, O1.
    O1,
}

/// One steady swing of the sea at a place, as those who keep a tide gauge publish it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TidePart {
    /// How far the sea goes up and down for it, in metres.
    pub height_m: f64,
    /// How far it runs behind what makes it at Greenwich, in degrees.
    pub behind_deg: f64,
    /// How many times it goes round for each round of the sun's hour angle, the
    /// moon, the sun and the moon's perigee.
    pub rounds: [f64; 4],
    /// What is added to that, in degrees.
    pub plus_deg: f64,
    /// The slow swing it goes along with.
    pub path: MoonsPath,
}

impl TidePart {
    /// The moon's pull twice a day.
    pub const fn m2(height_m: f64, behind_deg: f64) -> Self {
        Self::new(
            height_m,
            behind_deg,
            [2.0, -2.0, 2.0, 0.0],
            0.0,
            MoonsPath::M2,
        )
    }

    /// The sun's pull twice a day.
    pub const fn s2(height_m: f64, behind_deg: f64) -> Self {
        Self::new(
            height_m,
            behind_deg,
            [2.0, 0.0, 0.0, 0.0],
            0.0,
            MoonsPath::None,
        )
    }

    /// The moon's being nearer and farther, twice a day.
    pub const fn n2(height_m: f64, behind_deg: f64) -> Self {
        Self::new(
            height_m,
            behind_deg,
            [2.0, -3.0, 2.0, 1.0],
            0.0,
            MoonsPath::M2,
        )
    }

    /// The moon's and the sun's being north or south of the equator, once a day.
    pub const fn k1(height_m: f64, behind_deg: f64) -> Self {
        Self::new(
            height_m,
            behind_deg,
            [1.0, 0.0, 1.0, 0.0],
            -90.0,
            MoonsPath::K1,
        )
    }

    /// The moon's being north or south of the equator, once a day.
    pub const fn o1(height_m: f64, behind_deg: f64) -> Self {
        Self::new(
            height_m,
            behind_deg,
            [1.0, -2.0, 1.0, 0.0],
            90.0,
            MoonsPath::O1,
        )
    }

    /// The sun's being north or south of the equator, once a day.
    pub const fn p1(height_m: f64, behind_deg: f64) -> Self {
        Self::new(
            height_m,
            behind_deg,
            [1.0, 0.0, -1.0, 0.0],
            90.0,
            MoonsPath::None,
        )
    }

    /// Any part: see the fields.
    pub const fn new(
        height_m: f64,
        behind_deg: f64,
        rounds: [f64; 4],
        plus_deg: f64,
        path: MoonsPath,
    ) -> Self {
        Self {
            height_m,
            behind_deg,
            rounds,
            plus_deg,
            path,
        }
    }
}

/// The tide of a coast that looks out on a wide ocean at middle latitudes, for tests, for
/// checks and for a world that brings none of its own: two high waters a day, one higher than
/// the other.
pub const SAMPLE_TIDE: &[TidePart] = &[
    TidePart::m2(0.5, 145.0),
    TidePart::s2(0.2, 145.0),
    TidePart::n2(0.12, 125.0),
    TidePart::k1(0.35, 210.0),
    TidePart::o1(0.22, 195.0),
    TidePart::p1(0.1, 205.0),
];

/// How high the sea stands over its mean at a moment, in metres, for the tide
/// of these parts alone. `days` counts days of universal time from noon on 1 January 2000.
pub fn tide_m(parts: &[TidePart], days: f64) -> f64 {
    // The mean longitudes of the moon, the sun, the moon's perigee and the node
    // of its path, in degrees.
    let moon = 218.316_5 + 13.176_396_5 * days;
    let sun = 280.466_1 + 0.985_647_36 * days;
    let perigee = 83.353_2 + 0.111_403_53 * days;
    let node = (125.044_5 - 0.052_953_77 * days).to_radians();
    // The hour angle of the sun at Greenwich: 0 at noon there.
    let hour = 360.0 * days.rem_euclid(1.0);
    let (node_sin, node_cos) = (node.sin(), node.cos());
    parts
        .iter()
        .map(|part| {
            let [hours, moons, suns, perigees] = part.rounds;
            // How much more or less it is for the tilt of the moon's path, and
            // how far ahead, in degrees.
            let (times, ahead) = match part.path {
                MoonsPath::None => (1.0, 0.0),
                MoonsPath::M2 => (1.0 - 0.037 * node_cos, -2.1 * node_sin),
                MoonsPath::K1 => (1.006 + 0.115 * node_cos, -8.9 * node_sin),
                MoonsPath::K2 => (1.024 + 0.286 * node_cos, -17.7 * node_sin),
                MoonsPath::O1 => (1.009 + 0.187 * node_cos, 10.8 * node_sin),
            };
            let angle = hours * hour
                + moons * moon
                + suns * sun
                + perigees * perigee
                + part.plus_deg
                + ahead
                - part.behind_deg;
            part.height_m * times * angle.to_radians().cos()
        })
        .sum()
}

/// How the tide is at a moment.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TideNow {
    /// How far it has the sea over the middle between the tides, in metres: less than 0 at
    /// low water.
    pub over_mean_m: f64,
    /// How fast it rises, in metres an hour of the world's time: less than 0 while it falls.
    pub rises_m_h: f64,
}

/// The tide of a place under a world's rules.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tide {
    /// How the tide goes in this world.
    pub rules: TideRules,
    /// What it is made of at the place.
    pub parts: &'static [TidePart],
}

impl Default for Tide {
    /// The sample under the usual rules.
    fn default() -> Self {
        Self::of(SAMPLE_TIDE)
    }
}

impl Tide {
    /// The tide made of these parts, under the usual rules.
    pub fn of(parts: &'static [TidePart]) -> Self {
        Self {
            rules: TideRules::default(),
            parts,
        }
    }

    /// How the tide is at a Julian day.
    pub fn at_julian_day(&self, julian_day: f64) -> TideNow {
        /// Between which moments its rise is measured, in days.
        const STEP_DAYS: f64 = 1.0 / 144.0;
        if self.rules.enabled < 0.5 {
            return TideNow::default();
        }
        let later_m = self.level_at_julian_day_m(julian_day + STEP_DAYS);
        let before_m = self.level_at_julian_day_m(julian_day - STEP_DAYS);
        TideNow {
            over_mean_m: self.level_at_julian_day_m(julian_day) - self.rules.mean_m,
            rises_m_h: (later_m - before_m) / (2.0 * STEP_DAYS * 24.0),
        }
    }

    /// How high the sea stands at a moment over the zero of the ground's heights,
    /// in metres, without waves. `days` counts days of universal time from noon on
    /// 1 January 2000.
    pub fn level_m(&self, days: f64) -> f64 {
        if self.rules.enabled < 0.5 {
            return 0.0;
        }
        self.rules.mean_m + tide_m(self.parts, days) * self.rules.scale.max(0.0)
    }

    /// The same at a Julian day, the count of days astronomers use.
    pub fn level_at_julian_day_m(&self, julian_day: f64) -> f64 {
        self.level_m(julian_day - NOON_2000_JULIAN_DAY)
    }

    /// The highest the sea stood in the day before a Julian day, in metres over the zero of
    /// the ground's heights: within a centimetre or two, as it is looked at every half hour.
    pub fn highest_before_m(&self, julian_day: f64) -> f64 {
        self.range_before_m(julian_day).1
    }

    /// The lowest and the highest it stood in that day.
    fn range_before_m(&self, julian_day: f64) -> (f64, f64) {
        self.levels_before_m(julian_day)
            .fold((f64::MAX, f64::MIN), |(low, high), level| {
                (low.min(level), high.max(level))
            })
    }

    /// How far the sea stands above or below everything the tide did in the day before a
    /// Julian day, in metres: 0 within it, more than 0 when a surge or a tsunami has it higher,
    /// and less than 0 when it has drawn back. `level_m` is where it stands now.
    pub fn beyond_m(&self, level_m: f64, julian_day: f64) -> f64 {
        beyond_m(self.range_before_m(julian_day), level_m)
    }

    /// Where the sea stood every half hour of the day before a Julian day, in metres.
    fn levels_before_m(&self, julian_day: f64) -> impl Iterator<Item = f64> + '_ {
        // From one high tide to the same one a day later is 24 hours and 50 minutes.
        const HALF_HOURS: u32 = 50;
        (0..=HALF_HOURS)
            .map(move |before| self.level_at_julian_day_m(julian_day - f64::from(before) / 48.0))
    }
}

/// How far a level lies above or below a range.
fn beyond_m((low, high): (f64, f64), level_m: f64) -> f64 {
    (level_m - high).max(0.0) + (level_m - low).min(0.0)
}

/// How long what the tide did in a day is kept for, in days: a minute.
const KEPT_DAYS: f64 = 1.0 / 1_440.0;

/// What the tide did in the day before, for whoever asks many times a second. It is worked out
/// anew once a minute of the world's time; in between it is right to a few millimetres.
#[derive(Debug, Clone, Copy, Default)]
pub struct TideBefore(Option<(Tide, f64, (f64, f64))>);

impl TideBefore {
    fn range_m(&mut self, tide: &Tide, julian_day: f64) -> (f64, f64) {
        let range = match self.0 {
            Some((of, day, range)) if of == *tide && (julian_day - day).abs() < KEPT_DAYS => range,
            _ => {
                let range = tide.range_before_m(julian_day);
                self.0 = Some((*tide, julian_day, range));
                range
            }
        };
        // It may be rising or falling beyond all it did before.
        let now = tide.level_at_julian_day_m(julian_day);
        (range.0.min(now), range.1.max(now))
    }

    /// The same as [`Tide::highest_before_m`].
    pub fn highest_m(&mut self, tide: &Tide, julian_day: f64) -> f64 {
        self.range_m(tide, julian_day).1
    }

    /// The same as [`Tide::beyond_m`].
    pub fn beyond_m(&mut self, tide: &Tide, level_m: f64, julian_day: f64) -> f64 {
        beyond_m(self.range_m(tide, julian_day), level_m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coast_has_two_high_waters_a_day_and_keeps_to_its_mean() {
        let (mut total, mut turns) = (0.0, 0);
        let hours = 24 * 366;
        let level = |hour: u32| tide_m(SAMPLE_TIDE, 9_000.0 + f64::from(hour) / 24.0);
        let most_m: f64 = SAMPLE_TIDE.iter().map(|part| part.height_m).sum();
        for hour in 1..=hours {
            let (before, now, after) = (level(hour - 1), level(hour), level(hour + 1));
            assert!(now.abs() < most_m * 1.1, "{now}");
            turns += u32::from(before < now && now >= after);
            total += now;
        }
        assert!((total / f64::from(hours)).abs() < 0.01);
        assert!((600..710).contains(&turns), "{turns} high waters in a year");
    }

    #[test]
    fn a_place_has_the_tide_it_is_given() {
        const TWICE: &[TidePart] = &[TidePart::s2(1.0, 0.0)];
        let sea = Tide::of(TWICE);
        // Only the sun's pull, which is not behind: high at noon and at midnight.
        assert!((sea.level_m(8_000.0) - sea.rules.mean_m - 1.0).abs() < 1e-9);
        assert!((sea.level_m(8_000.25) - sea.rules.mean_m + 1.0).abs() < 1e-9);
        assert_eq!(Tide::of(&[]).level_m(8_000.1), sea.rules.mean_m);
    }

    #[test]
    fn the_rules_still_the_tide() {
        let mut tide = Tide::default();
        tide.rules.scale = 0.0;
        assert_eq!(tide.level_m(8_000.3), tide.rules.mean_m);
        tide.rules.enabled = 0.0;
        assert_eq!(tide.level_m(8_000.3), 0.0);
    }

    #[test]
    fn what_is_kept_of_a_day_is_as_if_it_were_worked_out_anew() {
        let (tide, mut kept) = (Tide::default(), TideBefore::default());
        for second in 0..5_000 {
            let day = 2_460_300.25 + f64::from(second) * 7.0 / 86_400.0;
            let apart = kept.highest_m(&tide, day) - tide.highest_before_m(day);
            assert!(apart.abs() < 3.0e-3, "{apart}");
            let level_m = tide.level_at_julian_day_m(day);
            assert_eq!(kept.beyond_m(&tide, level_m, day), 0.0);
            let surge = kept.beyond_m(&tide, 9.0, day) - tide.beyond_m(9.0, day);
            assert!(surge.abs() < 3.0e-3, "{surge}");
        }
        let mut still = tide;
        still.rules.enabled = 0.0;
        assert_eq!(kept.highest_m(&still, 2_460_300.25), 0.0);
    }

    #[test]
    fn the_last_high_tide_is_over_every_level_of_the_day() {
        let tide = Tide::default();
        let day = 2_460_300.25;
        let highest = tide.highest_before_m(day);
        assert!((0..24).all(|hour| {
            tide.level_at_julian_day_m(day - f64::from(hour) / 24.0) <= highest + 0.03
        }));
        assert!(highest > tide.rules.mean_m + 0.3);
    }

    #[test]
    fn the_tide_alone_is_never_beyond_itself_and_a_surge_is() {
        let tide = Tide::default();
        let day = 2_460_300.25;
        let (now, high) = (tide.level_at_julian_day_m(day), tide.highest_before_m(day));
        assert_eq!(tide.beyond_m(now, day), 0.0);
        assert!((tide.beyond_m(high + 1.5, day) - 1.5).abs() < 1e-9);
        assert!(tide.beyond_m(now - 6.0, day) < -3.0);
    }

    #[test]
    fn the_tide_is_told_with_how_fast_it_rises() {
        let tide = Tide::default();
        let minutes =
            || (0..1_500).map(|at| tide.at_julian_day(2_460_300.0 + f64::from(at) / 1_440.0));
        let high = minutes().max_by(|a, b| a.over_mean_m.total_cmp(&b.over_mean_m));
        let high = high.unwrap();
        assert!(
            high.over_mean_m > 0.3 && high.rises_m_h.abs() < 0.1,
            "{high:?}"
        );
        let fastest = minutes().map(|it| it.rises_m_h.abs()).fold(0.0, f64::max);
        assert!((0.1..0.7).contains(&fastest), "{fastest}");
        let mut still = tide;
        still.rules.enabled = 0.0;
        assert_eq!(still.at_julian_day(2_460_000.0), TideNow::default());
    }
}
