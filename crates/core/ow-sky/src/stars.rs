//! The stars of the night sky.
//!
//! The brightest ones, which make up the constellations, stand where they
//! really do. Between them are faint ones that are made up: as many as there
//! are of each brightness, and more of them along the Milky Way.

use crate::frame::toward_star;
use ow_math::{DVec3, SeededRng};

/// A star.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Star {
    /// The unit vector towards it, in the frame that does not turn with the
    /// Earth. [`crate::earth_fixed`] turns it.
    pub toward: DVec3,
    /// How bright it is, as a magnitude: 0 for a bright one, and each step of 5
    /// a hundred times fainter. The eye sees to about 6 where it is dark.
    pub magnitude: f64,
    /// Its colour, as linear red, green and blue with the largest at 1.
    pub color: [f32; 3],
}

/// The magnitude from which on the stars are made up, and the faintest made.
const MADE_UP_FROM: f64 = 3.4;
const FAINTEST: f64 = 5.6;
/// How many made-up stars there are. The whole sky has about this many between
/// those magnitudes.
const MADE_UP: usize = 2_600;
/// How many times more there are for each magnitude fainter.
const MORE_PER_MAGNITUDE: f64 = 3.0;
/// The north pole of the Milky Way: its right ascension and declination, in
/// degrees; and how much more crowded its plane is than its poles.
const GALACTIC_POLE_DEG: (f64, f64) = (192.86, 27.13);
const CROWDED: f64 = 3.0;
/// Seeds the made-up stars.
const SEED: u64 = 0x7374_6172;

/// The bright stars, brightest first: right ascension and declination in degrees
/// for the year 2000, magnitude, and how much fainter each is in blue light than
/// in yellow, in magnitudes. The first ten are Sirius, Canopus, Rigil
/// Kentaurus, Arcturus, Vega, Capella, Rigel, Procyon, Achernar and Betelgeuse.
const BRIGHT: [(f64, f64, f64, f64); 169] = [
    (101.29, -16.72, -1.46, 0.00),
    (95.99, -52.70, -0.74, 0.15),
    (219.90, -60.83, -0.27, 0.71),
    (213.92, 19.18, -0.05, 1.23),
    (279.23, 38.78, 0.03, 0.00),
    (79.17, 46.00, 0.08, 0.80),
    (78.63, -8.20, 0.13, -0.03),
    (114.83, 5.22, 0.34, 0.42),
    (24.43, -57.23, 0.46, -0.16),
    (88.79, 7.40, 0.50, 1.85),
    (210.95, -60.37, 0.61, -0.23),
    (297.70, 8.87, 0.76, 0.22),
    (186.65, -63.10, 0.76, -0.24),
    (68.98, 16.52, 0.86, 1.54),
    (247.35, -26.43, 0.96, 1.83),
    (201.30, -11.17, 0.97, -0.23),
    (116.33, 28.03, 1.14, 1.00),
    (344.41, -29.62, 1.16, 0.09),
    (310.36, 45.28, 1.25, 0.09),
    (191.93, -59.68, 1.25, -0.23),
    (152.09, 11.97, 1.40, -0.11),
    (104.66, -28.97, 1.50, -0.21),
    (113.65, 31.88, 1.58, 0.03),
    (263.40, -37.10, 1.62, -0.22),
    (187.79, -57.12, 1.63, 1.59),
    (81.28, 6.35, 1.64, -0.22),
    (81.58, 28.60, 1.65, -0.13),
    (138.30, -69.72, 1.68, 0.00),
    (84.05, -1.20, 1.69, -0.18),
    (332.06, -46.97, 1.74, -0.13),
    (85.19, -1.95, 1.77, -0.21),
    (193.51, 55.97, 1.77, -0.02),
    (165.93, 61.75, 1.79, 1.07),
    (51.08, 49.87, 1.80, 0.48),
    (107.10, -26.40, 1.84, 0.68),
    (276.04, -34.38, 1.85, -0.03),
    (125.63, -59.52, 1.86, 1.28),
    (206.88, 49.32, 1.86, -0.19),
    (264.33, -43.00, 1.87, 0.40),
    (89.88, 44.95, 1.90, 0.03),
    (252.17, -69.03, 1.92, 1.44),
    (99.43, 16.40, 1.92, 0.00),
    (306.41, -56.73, 1.94, -0.20),
    (95.67, -17.95, 1.98, -0.23),
    (141.90, -8.67, 1.98, 1.44),
    (37.95, 89.27, 1.98, 0.60),
    (31.79, 23.47, 2.00, 1.15),
    (154.99, 19.83, 2.01, 1.13),
    (10.90, -17.98, 2.04, 1.02),
    (200.98, 54.93, 2.04, 0.02),
    (283.82, -26.30, 2.05, -0.22),
    (17.43, 35.62, 2.05, 1.58),
    (2.10, 29.08, 2.06, -0.11),
    (86.94, -9.67, 2.06, -0.17),
    (222.68, 74.15, 2.08, 1.47),
    (263.73, 12.57, 2.08, 0.15),
    (47.04, 40.95, 2.12, -0.05),
    (177.27, 14.57, 2.14, 0.09),
    (14.18, 60.72, 2.15, -0.15),
    (30.97, 42.33, 2.17, 1.37),
    (190.38, -48.97, 2.17, -0.01),
    (120.90, -40.00, 2.21, -0.26),
    (139.27, -59.28, 2.21, 0.18),
    (233.67, 26.72, 2.23, -0.02),
    (137.00, -43.43, 2.23, 1.66),
    (305.56, 40.25, 2.23, 0.67),
    (269.15, 51.48, 2.23, 1.52),
    (83.00, -0.30, 2.23, -0.22),
    (10.12, 56.53, 2.24, 1.17),
    (2.30, 59.15, 2.28, 0.34),
    (240.08, -22.62, 2.29, -0.12),
    (252.54, -34.30, 2.29, 1.15),
    (165.46, 56.38, 2.37, -0.02),
    (221.25, 27.07, 2.37, 0.97),
    (6.57, -42.30, 2.39, 1.09),
    (326.05, 9.88, 2.39, 1.53),
    (265.62, -39.03, 2.41, -0.22),
    (345.94, 28.08, 2.42, 1.67),
    (257.60, -15.72, 2.43, 0.06),
    (178.46, 53.70, 2.44, 0.00),
    (111.03, -29.30, 2.45, -0.08),
    (311.55, 33.97, 2.48, 1.03),
    (346.19, 15.20, 2.48, -0.04),
    (319.65, 62.58, 2.51, 0.22),
    (45.57, 4.08, 2.53, 1.64),
    (168.53, 20.52, 2.56, 0.12),
    (249.29, -10.57, 2.56, 0.02),
    (83.18, -17.82, 2.58, 0.21),
    (183.95, -17.55, 2.59, -0.11),
    (285.65, -29.88, 2.60, 0.08),
    (229.25, -9.38, 2.61, -0.11),
    (89.93, 37.22, 2.62, -0.08),
    (241.36, -19.80, 2.62, -0.07),
    (236.07, 6.43, 2.63, 1.17),
    (28.66, 20.80, 2.64, 0.13),
    (84.91, -34.07, 2.64, -0.12),
    (188.60, -23.40, 2.65, 0.89),
    (21.45, 60.23, 2.68, 0.13),
    (208.67, 18.40, 2.68, 0.58),
    (74.25, 33.17, 2.69, 1.53),
    (262.69, -37.30, 2.69, -0.22),
    (275.25, -29.83, 2.70, 1.38),
    (296.57, 10.62, 2.72, 1.52),
    (190.42, -1.45, 2.74, 0.36),
    (243.59, -3.70, 2.74, 1.58),
    (246.00, 61.52, 2.74, 0.91),
    (222.72, -16.03, 2.75, 0.15),
    (83.86, -5.92, 2.77, -0.24),
    (247.55, 21.48, 2.77, 0.95),
    (265.87, 4.57, 2.77, 1.16),
    (262.61, 52.30, 2.79, 0.98),
    (76.96, -5.08, 2.79, 0.13),
    (250.32, 31.60, 2.81, 0.65),
    (276.99, -25.42, 2.81, 1.04),
    (248.97, -28.22, 2.82, -0.25),
    (195.55, 10.97, 2.83, 0.94),
    (3.31, 15.18, 2.84, -0.23),
    (58.53, 31.88, 2.85, 0.12),
    (56.87, 24.10, 2.87, -0.09),
    (296.24, 45.13, 2.87, -0.03),
    (326.76, -16.13, 2.87, 0.29),
    (245.30, -25.60, 2.88, 0.13),
    (95.74, 22.52, 2.88, 1.64),
    (239.71, -26.12, 2.89, -0.19),
    (59.46, 40.02, 2.89, -0.18),
    (194.01, 38.32, 2.90, -0.12),
    (322.89, -5.57, 2.91, 0.83),
    (46.20, 53.50, 2.93, 0.70),
    (340.75, 30.22, 2.94, 0.86),
    (331.45, -0.32, 2.96, 0.98),
    (100.98, 25.13, 2.98, 1.40),
    (146.46, 23.77, 2.98, 0.80),
    (271.45, -30.42, 2.99, 1.00),
    (84.41, 21.15, 3.00, -0.19),
    (218.02, 38.30, 3.03, 0.19),
    (252.97, -38.05, 3.04, -0.20),
    (230.18, 71.83, 3.05, 0.05),
    (288.14, 67.67, 3.07, 1.00),
    (292.68, 27.97, 3.08, 1.13),
    (305.25, -14.78, 3.08, 0.79),
    (281.41, -26.98, 3.17, -0.11),
    (257.20, 65.72, 3.17, -0.12),
    (72.46, 6.97, 3.19, 0.45),
    (354.84, 77.63, 3.21, 1.03),
    (322.17, 70.57, 3.23, -0.22),
    (284.74, 32.68, 3.24, -0.05),
    (93.72, 22.50, 3.28, 1.60),
    (231.23, 58.97, 3.29, 1.16),
    (183.86, 57.03, 3.31, 0.08),
    (168.56, 15.43, 3.32, -0.01),
    (286.73, -27.67, 3.32, 1.19),
    (83.78, 9.93, 3.33, -0.18),
    (258.04, -43.23, 3.33, 0.41),
    (28.60, 63.67, 3.38, -0.15),
    (340.37, 10.83, 3.40, -0.09),
    (154.17, 23.42, 3.44, 0.31),
    (282.52, 33.37, 3.45, 0.00),
    (225.49, 40.38, 3.50, 0.97),
    (151.83, 16.77, 3.52, -0.03),
    (110.03, 21.98, 3.53, 0.34),
    (217.96, 30.37, 3.58, 1.30),
    (57.29, 24.05, 3.63, -0.08),
    (309.39, 14.60, 3.63, 0.44),
    (211.10, 64.38, 3.65, -0.05),
    (56.22, 24.12, 3.70, -0.11),
    (309.91, 15.92, 3.77, -0.06),
    (56.46, 24.37, 3.87, -0.07),
    (56.58, 23.95, 4.18, -0.06),
    (56.30, 24.47, 4.30, -0.11),
];

/// The colour of a star that is `redder` magnitudes fainter in blue light than
/// in yellow, paler than it is, as the eye sees it.
fn color_of(redder: f64) -> [f32; 3] {
    let red = ((redder + 0.3) / 2.1).clamp(0.0, 1.0) as f32;
    [
        0.72 + 0.28 * (red * 3.0).min(1.0),
        (0.8 + 0.2 * (red * 4.0).min(1.0)) - 0.32 * (red - 0.3).max(0.0),
        1.0 - 0.75 * (red - 0.15).max(0.0),
    ]
}

/// All the stars, the bright ones first.
pub fn stars() -> Vec<Star> {
    let mut all: Vec<Star> = BRIGHT
        .iter()
        .map(|(right_ascension, declination, magnitude, redder)| Star {
            toward: toward_star(right_ascension.to_radians(), declination.to_radians()),
            magnitude: *magnitude,
            color: color_of(*redder),
        })
        .collect();
    let pole = toward_star(
        GALACTIC_POLE_DEG.0.to_radians(),
        GALACTIC_POLE_DEG.1.to_radians(),
    );
    let mut rng = SeededRng::new(SEED);
    while all.len() < BRIGHT.len() + MADE_UP {
        let toward = toward_star(
            rng.range(0.0, std::f64::consts::TAU),
            rng.range(-1.0, 1.0).asin(),
        );
        let from_plane = toward.dot(pole).abs();
        let crowd = (1.0 + (CROWDED - 1.0) * (1.0 - from_plane).powi(4)) / CROWDED;
        if !rng.chance(crowd) {
            continue;
        }
        // Drawn so that each magnitude has its share.
        let most = MORE_PER_MAGNITUDE.powf(FAINTEST - MADE_UP_FROM);
        let share = 1.0 + (most - 1.0) * rng.next_f64();
        all.push(Star {
            toward,
            magnitude: MADE_UP_FROM + share.ln() / MORE_PER_MAGNITUDE.ln(),
            color: color_of(rng.range(-0.2, 1.5)),
        });
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{WorldTime, earth_fixed};
    use ow_geo::Geodetic;

    fn apart_deg(a: usize, b: usize) -> f64 {
        let all = stars();
        all[a]
            .toward
            .dot(all[b].toward)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
    }

    /// The number of the bright star nearest a right ascension and a
    /// declination, in degrees.
    fn near(right_ascension: f64, declination: f64) -> usize {
        let at = toward_star(right_ascension.to_radians(), declination.to_radians());
        let all = stars();
        (0..BRIGHT.len())
            .max_by(|a, b| all[*a].toward.dot(at).total_cmp(&all[*b].toward.dot(at)))
            .unwrap()
    }

    #[test]
    fn known_pairs_are_as_far_apart_as_they_are() {
        // The pointers of the Plough, the twins, and the ends of Orion's belt.
        let pairs = [
            ((165.9, 61.8), (165.5, 56.4), 5.4),
            ((113.6, 31.9), (116.3, 28.0), 4.5),
            ((83.0, -0.3), (85.2, -1.9), 2.7),
            ((88.8, 7.4), (78.6, -8.2), 18.6),
        ];
        for (one, other, apart) in pairs {
            let found = apart_deg(near(one.0, one.1), near(other.0, other.1));
            assert!((found - apart).abs() < 0.15, "{found} against {apart}");
        }
    }

    #[test]
    fn the_pole_star_stands_as_high_as_the_place_is_north() {
        let pole = stars()[near(38.0, 89.3)].toward;
        let place = Geodetic::from_degrees(34.0, -118.5, 0.0);
        for hour in 0..24 {
            let time = WorldTime::from_utc(2024, 9, 4, hour, 0, 0.0);
            let height = earth_fixed(pole, time).dot(place.up()).asin().to_degrees();
            assert!((height - 34.0).abs() < 1.0, "{height}");
        }
    }

    #[test]
    fn there_are_many_more_faint_ones_than_bright_ones() {
        let all = stars();
        let up_to = |magnitude: f64| all.iter().filter(|star| star.magnitude < magnitude).count();
        assert!((15..30).contains(&up_to(1.5)), "{}", up_to(1.5));
        assert!((1_000..2_200).contains(&up_to(5.0)), "{}", up_to(5.0));
        assert!(
            all.iter()
                .all(|star| (star.toward.length() - 1.0).abs() < 1e-9)
        );
    }
}
