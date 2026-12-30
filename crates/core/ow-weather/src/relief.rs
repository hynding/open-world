//! How the land bends the wind: up the slope it blows against, faster over a crest, slower in
//! a hollow and behind a building.

use ow_math::smoothstep;

/// How far up and down the wind the ground is looked at, in metres: near, for its slope, and
/// far, for whether the place is a crest or a hollow.
const NEAR_M: f64 = 40.0;
const FAR_M: f64 = 120.0;
/// The steepest slope that the wind follows, as a rise over a run. Over a steeper one, air
/// stands before the foot of the cliff and the wind goes over that.
const STEEPEST: f64 = 0.55;
/// How much of the slope the wind follows down on the far side, where it comes loose from
/// the ground.
const FOLLOWS_DOWN: f64 = 0.35;
/// The height above the ground at which about a third is left of what a slope does, and of
/// what a crest does, in metres.
const SLOPE_FADES_M: f64 = 90.0;
const CREST_FADES_M: f64 = 50.0;
/// How much faster the wind is for how far a place stands out over the land up and down the
/// wind, as a share for each metre in a metre, and the most and the least that comes to.
const CREST_SPEEDS: f64 = 1.6;
const CREST_MOST: f64 = 0.5;
const HOLLOW_MOST: f64 = 0.4;
/// The most of the wind that a building keeps off right behind it, and how far behind it
/// that lasts, in heights of the building.
const LEE_MOST: f64 = 0.75;
const LEE_LASTS: f64 = 7.0;
/// Between which shares of a building's height its shelter ends.
const LEE_TOP: (f64, f64) = (0.7, 1.15);
/// How far up the wind buildings are looked for, in metres, and in what steps.
const LEE_WITHIN_M: f64 = 60.0;
const LEE_STEP_M: f64 = 6.0;
/// Air slower than this is still, in metres per second: it blows from nowhere.
const STILL_M_S: f64 = 0.3;

/// What the land and the buildings at a place do to the wind there.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LandWind {
    /// How many metres the air rises near the ground for each metre it goes along; less than
    /// 0 where it comes down.
    pub rises: f64,
    /// How much faster the wind is near the ground than over open land, as a share: 0.2 is a
    /// fifth more, and less than 0 is slower.
    pub faster: f64,
    /// The share of the wind that a building up the wind keeps off, 0 to 1.
    pub sheltered: f64,
    /// The height of that building above what one stands on, in metres.
    pub shelter_m: f64,
}

impl LandWind {
    /// Open, level land, which leaves the wind as it is.
    pub const NONE: Self = Self {
        rises: 0.0,
        faster: 0.0,
        sheltered: 0.0,
        shelter_m: 0.0,
    };

    /// What the land does to a wind that blows `east_m_s` and `north_m_s`, in metres per
    /// second. `ground_m` gives the height of the ground so many metres east and north of the
    /// place, and `roof_m` how high a building there stands over what one stands on at the
    /// place; either gives nothing where there is none. `scale` multiplies all of it.
    pub fn over(
        (east_m_s, north_m_s): (f64, f64),
        ground_m: impl Fn(f64, f64) -> Option<f64>,
        roof_m: impl Fn(f64, f64) -> Option<f64>,
        scale: f64,
    ) -> Self {
        let speed = east_m_s.hypot(north_m_s);
        if speed < STILL_M_S || scale <= 0.0 {
            return Self::NONE;
        }
        let (east, north) = (east_m_s / speed, north_m_s / speed);
        let ground = |along_m: f64| ground_m(east * along_m, north * along_m);
        let (rises, faster) = match (
            ground(-FAR_M),
            ground(-NEAR_M),
            ground(0.0),
            ground(NEAR_M),
            ground(FAR_M),
        ) {
            (Some(far_up), Some(up), Some(here), Some(down), Some(far_down)) => {
                let slope = ((down - up) / (2.0 * NEAR_M)).clamp(-STEEPEST, STEEPEST);
                let stands_out = (here - (far_up + far_down) / 2.0) / FAR_M;
                (
                    if slope < 0.0 {
                        slope * FOLLOWS_DOWN
                    } else {
                        slope
                    },
                    (CREST_SPEEDS * stands_out).clamp(-HOLLOW_MOST, CREST_MOST),
                )
            }
            _ => (0.0, 0.0),
        };
        let mut lee = (0.0, 0.0);
        for step in 1..=(LEE_WITHIN_M / LEE_STEP_M) as u32 {
            let behind_m = f64::from(step) * LEE_STEP_M;
            let Some(tall_m) = roof_m(-east * behind_m, -north * behind_m) else {
                continue;
            };
            let keeps_off = LEE_MOST * (1.0 - behind_m / (LEE_LASTS * tall_m.max(0.1)));
            if keeps_off > lee.0 {
                lee = (keeps_off, tall_m);
            }
        }
        Self {
            rises: rises * scale,
            faster: (faster * scale).max(-1.0),
            sheltered: (lee.0 * scale).min(1.0),
            shelter_m: lee.1,
        }
    }

    /// This, gone the given share of the way, 0 to 1, to `other`.
    #[must_use]
    pub fn toward(&self, other: &Self, share: f64) -> Self {
        let share = share.clamp(0.0, 1.0);
        let between = |from: f64, to: f64| from + (to - from) * share;
        Self {
            rises: between(self.rises, other.rises),
            faster: between(self.faster, other.faster),
            sheltered: between(self.sheltered, other.sheltered),
            // A shelter that goes keeps its height while it does.
            shelter_m: if other.sheltered > 0.0 {
                between(self.shelter_m, other.shelter_m)
            } else {
                self.shelter_m
            },
        }
    }

    /// What is left of the wind's speed at a height above what one stands on, in metres, as a
    /// share, and how many metres the air there rises for each metre it would go along over
    /// open land.
    pub fn at_height(&self, height_m: f64) -> (f64, f64) {
        let height_m = height_m.max(0.0);
        let covered = if self.shelter_m > 0.0 {
            1.0 - smoothstep(LEE_TOP.0, LEE_TOP.1, height_m / self.shelter_m)
        } else {
            0.0
        };
        let left = 1.0 - self.sheltered * covered;
        (
            (1.0 + self.faster * (-height_m / CREST_FADES_M).exp()) * left,
            self.rises * (-height_m / SLOPE_FADES_M).exp() * left,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEST: (f64, f64) = (8.0, 0.0);

    /// The bluffs: a beach, then 40 m up within 60 m, then level land.
    fn bluff(east: f64) -> f64 {
        40.0 * (east / 60.0).clamp(0.0, 1.0)
    }

    fn at(place: f64, wind: (f64, f64)) -> LandWind {
        LandWind::over(wind, |east, _| Some(bluff(place + east)), |_, _| None, 1.0)
    }

    #[test]
    fn the_wind_off_the_sea_rises_over_a_bluff_and_comes_down_behind_it() {
        let face = at(30.0, WEST);
        assert!(face.rises > 0.4, "{face:?}");
        let (_, low) = face.at_height(10.0);
        let (_, high) = face.at_height(150.0);
        assert!(low > 0.35 && high < 0.15 && high > 0.0, "{low} {high}");
        let off_the_land = at(30.0, (-8.0, 0.0));
        assert!(off_the_land.rises < -0.1 && off_the_land.rises > -0.3);
        // Along the bluff it neither rises nor falls.
        assert_eq!(at(30.0, (0.0, 8.0)).rises, 0.0);
        assert_eq!(at(-500.0, WEST), LandWind::NONE);
    }

    #[test]
    fn it_is_faster_on_a_crest_and_slower_in_a_hollow() {
        let hill = |east: f64, _: f64| Some(60.0 * (-(east / 80.0).powi(2)).exp());
        let crest = LandWind::over(WEST, hill, |_, _| None, 1.0);
        let hollow = LandWind::over(WEST, |e, n| hill(e, n).map(|m| -m), |_, _| None, 1.0);
        assert!(crest.at_height(5.0).0 > 1.3, "{crest:?}");
        assert!(crest.at_height(300.0).0 < 1.01);
        assert!(hollow.at_height(5.0).0 < 0.75, "{hollow:?}");
    }

    #[test]
    fn a_building_keeps_the_wind_off_who_stands_behind_it() {
        let house = |east: f64, _: f64| (-30.0..=-10.0).contains(&east).then_some(12.0);
        let level = |_: f64, _: f64| Some(5.0);
        let behind = LandWind::over(WEST, level, house, 1.0);
        assert!(behind.at_height(2.0).0 < 0.5, "{behind:?}");
        assert_eq!(behind.at_height(20.0).0, 1.0);
        // It stands on the other side when the wind turns.
        assert_eq!(
            LandWind::over((-8.0, 0.0), level, house, 1.0).sheltered,
            0.0
        );
    }

    #[test]
    fn it_leaves_still_air_and_unknown_land_alone_and_the_rule_turns_it_off() {
        let steep = |east: f64, _: f64| Some(east);
        let none = |_: f64, _: f64| None;
        assert_eq!(LandWind::over((0.1, 0.0), steep, none, 1.0), LandWind::NONE);
        assert_eq!(LandWind::over(WEST, none, none, 1.0), LandWind::NONE);
        assert_eq!(LandWind::over(WEST, steep, none, 0.0), LandWind::NONE);
        assert_eq!(LandWind::NONE.at_height(3.0), (1.0, 0.0));
    }

    #[test]
    fn it_changes_little_by_little() {
        let (from, to) = (LandWind::NONE, at(30.0, WEST));
        assert_eq!(from.toward(&to, 1.0), to);
        assert!((from.toward(&to, 0.5).rises - to.rises / 2.0).abs() < 1e-12);
    }
}
