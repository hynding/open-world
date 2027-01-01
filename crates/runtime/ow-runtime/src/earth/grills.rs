//! Hot air and a little smoke over food that is being cooked outdoors: the grills in gardens
//! round midday and in the evening, and the fans on the roofs of food trucks.
//!
//! Nothing burns there, and nothing catches fire from it.

use crate::earth::flames::{Burns, Fire};
use crate::truck_mesh::{FAN_AT_M, TRUCK_M};
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng};
use ow_session::{Appearance, Snapshot, StandIn};

/// How near the eye cooking is looked for, in metres.
pub(crate) const COOKING_WITHIN_M: f64 = 90.0;
/// The hours of the day at which people light their grills, each with the one by which they are
/// out.
const MEALS: [(f64, f64); 2] = [(11.75, 14.0), (17.25, 20.5)];
/// How long after the first the last of them is lit, and how long one is hot, in hours.
const LIT_WITHIN_H: f64 = 0.9;
const HOT_FOR_H: f64 = 1.1;
/// The share of the gardens with a grill where it is lit for a meal: on Saturdays and Sundays,
/// and on other days.
const LIT_SHARE: (f64, f64) = (0.5, 0.14);
/// Nobody cooks outdoors in more rain than this, in millimetres an hour.
const MOST_RAIN_MM_H: f64 = 0.3;
/// How high over the ground the food lies, and how wide the grill is from its middle, in metres.
const FOOD_UP_M: f64 = 0.86;
const GRILL_M: f32 = 0.28;
/// Mixed into the number of a grill for when it is lit.
const LIT_SALT: u64 = 0x6772_696C;

/// Whether the grill at a place is hot. `local_hours` counts the hours of local time since 1
/// January 1970.
pub(crate) fn is_hot(at: Geodetic, local_hours: f64, rain_mm_h: f64) -> bool {
    if rain_mm_h > MOST_RAIN_MM_H {
        return false;
    }
    let (day, hour) = ((local_hours / 24.0).floor(), local_hours.rem_euclid(24.0));
    // The days are counted from a Thursday.
    let is_weekend = matches!(day.rem_euclid(7.0) as u32, 2 | 3);
    let share = if is_weekend { LIT_SHARE.0 } else { LIT_SHARE.1 };
    MEALS.iter().enumerate().any(|(meal, (from, until))| {
        let place = at.latitude_rad.to_bits() ^ at.longitude_rad.to_bits().rotate_left(17);
        let mut rng = SeededRng::new(place ^ LIT_SALT)
            .fork(day as i64 as u64)
            .fork(meal as u64);
        let is_used = rng.next_f64() < share;
        let lit = from + rng.range(0.0, LIT_WITHIN_H);
        is_used && (lit..(lit + HOT_FOR_H).min(*until)).contains(&hour)
    })
}

/// The hot air over the food on a grill that stands at a place.
pub(crate) fn over_grill(foot: Geodetic) -> Fire {
    Fire {
        burns: Burns::Grill,
        crown: Geodetic {
            height_m: foot.height_m + FOOD_UP_M,
            ..foot
        }
        .to_ecef(),
        radius_m: GRILL_M,
    }
}

/// The hot air over the kitchens of the food trucks near an eye.
pub(crate) fn over_trucks(snapshot: &Snapshot, eye: DVec3) -> impl Iterator<Item = Fire> + '_ {
    snapshot.entities.iter().filter_map(move |entity| {
        let Appearance::Figure {
            kind: StandIn::FoodTruck,
            size,
            ..
        } = entity.appearance
        else {
            return None;
        };
        let mut fan = FAN_AT_M;
        // The middle of a truck is as high as half of it.
        fan.y -= TRUCK_M.y * 0.5;
        let grown = size.y / TRUCK_M.y;
        let crown =
            entity.transform.translation + entity.transform.rotation.rotate(fan * grown).as_dvec3();
        (crown.distance(eye) < COOKING_WITHIN_M).then_some(Fire {
            burns: Burns::Grill,
            crown,
            radius_m: 0.34,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_grills_are_hot_at_meals_and_more_at_the_weekend_and_none_in_the_rain() {
        let hot = |day: f64, hour: f64, rain_mm_h: f64| {
            let at =
                |number: u32| Geodetic::from_degrees(34.0 + f64::from(number) * 1e-4, -118.5, 9.0);
            (0..1_000)
                .filter(|number| is_hot(at(*number), day * 24.0 + hour, rain_mm_h))
                .count()
        };
        // 4 January 2025 was a Saturday, 20,092 days after the first.
        let (weekend, working) = (hot(20_092.0, 18.3, 0.0), hot(20_094.0, 18.3, 0.0));
        assert!(weekend > 250, "{weekend}");
        assert!((40..weekend / 2).contains(&working), "{working}");
        assert_eq!(hot(20_092.0, 9.0, 0.0), 0);
        assert_eq!(hot(20_092.0, 23.0, 0.0), 0);
        assert_eq!(hot(20_092.0, 18.3, 2.0), 0);
    }
}
