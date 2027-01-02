//! Where the planets that are seen with the bare eye are.
//!
//! Each goes round the sun on an ellipse that changes slowly, by the elements
//! of the Jet Propulsion Laboratory for 1800 to 2050. They are good to a few
//! minutes of arc.

use crate::WorldTime;
use crate::frame::{days_since_epoch, from_ecliptic, moved_on, turned};
use ow_math::DVec3;

/// The ellipse a planet goes round on, at the epoch and how much more a
/// century: half its long axis in units of the Earth's distance, its
/// eccentricity, and in degrees its tilt, the mean longitude, the longitude of
/// the point nearest the sun and that of the ascending node.
struct Orbit {
    at: [f64; 6],
    per_century: [f64; 6],
}

const EARTH: Orbit = Orbit {
    at: [
        1.000_002_61,
        0.016_711_23,
        -0.000_015_31,
        100.464_571_66,
        102.937_681_93,
        0.0,
    ],
    per_century: [
        0.000_005_62,
        -0.000_043_92,
        -0.012_946_68,
        35_999.372_449_81,
        0.323_273_64,
        0.0,
    ],
};

/// A planet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Planet {
    /// The brightest: the morning and the evening star.
    Venus,
    /// The red one.
    Mars,
    /// The largest.
    Jupiter,
    /// The one with rings, which the bare eye does not see.
    Saturn,
}

impl Planet {
    /// Those that are easily seen.
    pub const ALL: [Self; 4] = [Self::Venus, Self::Mars, Self::Jupiter, Self::Saturn];

    fn orbit(self) -> Orbit {
        match self {
            Self::Venus => Orbit {
                at: [
                    0.723_335_66,
                    0.006_776_72,
                    3.394_676_05,
                    181.979_099_50,
                    131.602_467_18,
                    76.679_842_55,
                ],
                per_century: [
                    0.000_003_90,
                    -0.000_041_07,
                    -0.000_788_90,
                    58_517.815_387_29,
                    0.002_683_29,
                    -0.277_694_18,
                ],
            },
            Self::Mars => Orbit {
                at: [
                    1.523_710_34,
                    0.093_394_10,
                    1.849_691_42,
                    -4.553_432_05,
                    -23.943_629_59,
                    49.559_538_91,
                ],
                per_century: [
                    0.000_018_47,
                    0.000_078_82,
                    -0.008_131_31,
                    19_140.302_684_99,
                    0.444_410_88,
                    -0.292_573_43,
                ],
            },
            Self::Jupiter => Orbit {
                at: [
                    5.202_887_00,
                    0.048_386_24,
                    1.304_396_95,
                    34.396_440_51,
                    14.728_479_83,
                    100.473_909_09,
                ],
                per_century: [
                    -0.000_116_07,
                    -0.000_132_53,
                    -0.001_837_14,
                    3_034.746_127_75,
                    0.212_526_68,
                    0.204_691_06,
                ],
            },
            Self::Saturn => Orbit {
                at: [
                    9.536_675_94,
                    0.053_861_79,
                    2.485_991_87,
                    49.954_244_23,
                    92.598_878_31,
                    113.662_424_48,
                ],
                per_century: [
                    -0.001_250_60,
                    -0.000_509_91,
                    0.001_936_09,
                    1_222.493_622_01,
                    -0.418_972_16,
                    -0.288_677_94,
                ],
            },
        }
    }

    /// Its colour, as linear red, green and blue.
    pub fn color(self) -> [f32; 3] {
        match self {
            Self::Venus => [1.0, 0.98, 0.9],
            Self::Mars => [1.0, 0.55, 0.3],
            Self::Jupiter => [1.0, 0.93, 0.8],
            Self::Saturn => [1.0, 0.9, 0.68],
        }
    }

    /// How bright it would be as near to the sun and to the eye as the Earth is
    /// to the sun, as a magnitude.
    fn magnitude_near(self) -> f64 {
        match self {
            Self::Venus => -3.1,
            Self::Mars => -1.5,
            Self::Jupiter => -9.4,
            Self::Saturn => -8.9,
        }
    }

    /// The unit vector from the Earth towards it, in the Earth-centred,
    /// Earth-fixed frame, and how bright it is as a magnitude.
    pub fn seen(self, time: WorldTime) -> (DVec3, f64) {
        let days = days_since_epoch(time);
        let from_sun = self.orbit().place(days / 36_525.0);
        let from_earth = from_sun - EARTH.place(days / 36_525.0);
        let away = from_earth.length().max(1e-6);
        let magnitude = self.magnitude_near() + 5.0 * (away * from_sun.length()).log10();
        let toward = turned(
            from_ecliptic(moved_on(from_earth * (1.0 / away), days), days),
            time,
        );
        (toward, magnitude)
    }
}

impl Orbit {
    /// Where it is, from the sun, along the ecliptic, in units of the Earth's
    /// distance, `t` centuries after the epoch.
    fn place(&self, t: f64) -> DVec3 {
        let mut now = [0.0; 6];
        for (value, (at, per)) in now.iter_mut().zip(self.at.iter().zip(self.per_century)) {
            *value = at + per * t;
        }
        let [half_axis, eccentricity, tilt, longitude, nearest, node] = now;
        let mean = (longitude - nearest).to_radians();
        // Kepler's equation, which a few rounds of Newton's method solve.
        let mut anomaly = mean + eccentricity * mean.sin();
        for _ in 0..6 {
            let off = anomaly - eccentricity * anomaly.sin() - mean;
            anomaly -= off / (1.0 - eccentricity * anomaly.cos());
        }
        let x = half_axis * (anomaly.cos() - eccentricity);
        let y = half_axis * (1.0 - eccentricity * eccentricity).sqrt() * anomaly.sin();
        let (sin_w, cos_w) = (nearest - node).to_radians().sin_cos();
        let (sin_n, cos_n) = node.to_radians().sin_cos();
        let (sin_i, cos_i) = tilt.to_radians().sin_cos();
        let (along, across) = (x * cos_w - y * sin_w, x * sin_w + y * cos_w);
        DVec3::new(
            along * cos_n - across * sin_n * cos_i,
            along * sin_n + across * cos_n * cos_i,
            across * sin_i,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sun_direction;

    fn apart_deg(a: DVec3, b: DVec3) -> f64 {
        a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
    }

    #[test]
    fn jupiter_met_saturn_in_december_2020() {
        let time = WorldTime::from_utc(2020, 12, 21, 18, 0, 0.0);
        let apart = apart_deg(Planet::Jupiter.seen(time).0, Planet::Saturn.seen(time).0);
        assert!(apart < 0.25, "{apart}");
    }

    #[test]
    fn mars_stood_opposite_the_sun_in_january_2025() {
        let time = WorldTime::from_utc(2025, 1, 16, 2, 0, 0.0);
        let (toward, magnitude) = Planet::Mars.seen(time);
        assert!(apart_deg(toward, sun_direction(time)) > 175.0);
        assert!((-2.0..-0.8).contains(&magnitude), "{magnitude}");
    }

    #[test]
    fn venus_was_farthest_from_the_sun_in_january_2025() {
        let time = WorldTime::from_utc(2025, 1, 10, 5, 0, 0.0);
        let (toward, magnitude) = Planet::Venus.seen(time);
        let apart = apart_deg(toward, sun_direction(time));
        assert!((apart - 47.2).abs() < 0.3, "{apart}");
        assert!((-5.0..-3.8).contains(&magnitude), "{magnitude}");
    }
}
