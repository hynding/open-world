//! Lawn sprinklers before houses, early in the morning of a dry day.
//!
//! Nothing of them is sent: which houses have one, and when it runs, follows from where
//! the house stands and the clock, so that players side by side see the same ones.

use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng};

/// The hours of the day, by the sun, between which one begins, and how long it runs, in
/// hours.
const BEGINS_HOUR: (f64, f64) = (5.2, 7.2);
const RUNS_HOURS: f64 = 0.6;
/// The share of houses that have one, and on how many of the days of a week.
const HOUSES: f64 = 0.45;
const DAYS_SHARE: f64 = 3.0 / 7.0;
/// Rain that keeps them off, in millimetres an hour.
const RAIN_MM_H: f64 = 0.1;
/// How far out from the wall one stands, and how far to the side of the door, in
/// metres.
const OUT_M: (f64, f64) = (2.4, 3.4);
const ASIDE_M: (f64, f64) = (2.2, 3.4);
/// How far from the eye they are drawn, in metres, and the most at one time.
const SEEN_WITHIN_M: f64 = 110.0;
const MOST: usize = 16;
/// Mixed into a house's number.
const SALT: u64 = 0x0073_7072_696e_6b6c;

/// The front of a house: where its door is, and which way it faces, in radians clockwise
/// from north.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HouseFront {
    pub(crate) door: Geodetic,
    pub(crate) faces_rad: f64,
}

/// The time and weather it matters for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Morning {
    /// The day, counted from any one.
    pub(crate) day: i64,
    /// The hour of it by the sun, 0 to 24.
    pub(crate) hour: f64,
    /// How hard it rains, in millimetres an hour.
    pub(crate) rain_mm_h: f64,
}

impl HouseFront {
    /// The number of a house, which is the same wherever it is looked at from.
    fn number(&self) -> u64 {
        let part = |rad: f64| (rad * 1e8).round() as i64 as u64;
        SALT ^ part(self.door.latitude_rad).rotate_left(32) ^ part(self.door.longitude_rad)
    }

    /// Where its sprinkler stands, at the height of its door, if it runs.
    fn sprinkler(&self, morning: &Morning) -> Option<Geodetic> {
        let mut rng = SeededRng::new(self.number());
        let has_one = rng.chance(HOUSES);
        let begins = rng.range(BEGINS_HOUR.0, BEGINS_HOUR.1);
        let (out_m, side) = (rng.range(OUT_M.0, OUT_M.1), rng.chance(0.5));
        let aside_m = rng.range(ASIDE_M.0, ASIDE_M.1) * if side { 1.0 } else { -1.0 };
        let is_day = rng.fork(morning.day.unsigned_abs()).chance(DAYS_SHARE);
        let runs = has_one
            && is_day
            && morning.rain_mm_h < RAIN_MM_H
            && (begins..begins + RUNS_HOURS).contains(&morning.hour);
        runs.then(|| {
            let (sin, cos) = self.faces_rad.sin_cos();
            let at = DVec3::new(
                sin * out_m + cos * aside_m,
                0.0,
                -cos * out_m + sin * aside_m,
            );
            Geodetic::from_ecef(LocalFrame::at(self.door).to_world(at))
        })
    }
}

/// Where the sprinklers that run near `eye` stand, in Earth-centred metres, nearest
/// first. `ground_m` gives the height of the ground at a latitude and longitude.
pub(crate) fn running(
    fronts: impl Iterator<Item = HouseFront>,
    eye: DVec3,
    morning: &Morning,
    ground_m: &dyn Fn(f64, f64) -> Option<f64>,
) -> Vec<DVec3> {
    let is_early = (BEGINS_HOUR.0..BEGINS_HOUR.1 + RUNS_HOURS).contains(&morning.hour);
    if !is_early || morning.rain_mm_h >= RAIN_MM_H {
        return Vec::new();
    }
    let mut near: Vec<(f64, DVec3)> = fronts
        .filter(|front| front.door.to_ecef().distance(eye) < SEEN_WITHIN_M)
        .filter_map(|front| front.sprinkler(morning))
        .map(|at| {
            let height_m = ground_m(at.latitude_rad, at.longitude_rad).unwrap_or(at.height_m);
            Geodetic::new(at.latitude_rad, at.longitude_rad, height_m).to_ecef()
        })
        .map(|at| (at.distance(eye), at))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(MOST);
    near.into_iter().map(|(_, at)| at).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn street() -> Vec<HouseFront> {
        (0..600)
            .map(|number| HouseFront {
                door: Geodetic::from_degrees(34.03 + f64::from(number) * 1e-6, -118.5, 30.0),
                faces_rad: 1.0,
            })
            .collect()
    }

    fn at(hour: f64, rain_mm_h: f64) -> Vec<DVec3> {
        let eye = Geodetic::from_degrees(34.0301, -118.5, 32.0).to_ecef();
        let morning = Morning {
            day: 20_078,
            hour,
            rain_mm_h,
        };
        running(street().into_iter(), eye, &morning, &|_, _| Some(29.5))
    }

    #[test]
    fn they_run_early_on_dry_mornings() {
        assert_eq!(at(6.5, 0.0).len(), MOST);
        assert!(at(12.0, 0.0).is_empty() && at(6.5, 2.0).is_empty());
        assert_eq!(at(6.5, 0.0), at(6.5, 0.0));
    }

    #[test]
    fn one_stands_before_the_house_to_the_side_of_its_door_on_the_ground() {
        let front = HouseFront {
            door: Geodetic::from_degrees(34.03, -118.5, 30.0),
            faces_rad: 0.0,
        };
        let frame = LocalFrame::at(front.door);
        let places: Vec<DVec3> = (0..40)
            .filter_map(|day| {
                let mut hour = BEGINS_HOUR.0;
                while hour < 8.0 {
                    let morning = Morning {
                        day,
                        hour,
                        rain_mm_h: 0.0,
                    };
                    if let Some(at) = front.sprinkler(&morning) {
                        return Some(frame.to_local(at.to_ecef()));
                    }
                    hour += 0.25;
                }
                None
            })
            .collect();
        for at in places {
            assert!((OUT_M.0 - 0.01..OUT_M.1 + 0.01).contains(&-at.z), "{at:?}");
            assert!(at.x.abs() > 2.0, "{at:?}");
        }
    }
}
