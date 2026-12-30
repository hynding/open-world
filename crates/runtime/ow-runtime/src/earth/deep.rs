//! What the eye sees under the sea: the water takes the red out of the light
//! first, dims it with depth, and hides what is more than a few strokes away.

use crate::sea::{sea_map, waves};
use ow_geo::Geodetic;
use ow_math::smoothstep;
use ow_ocean::{Ocean, SwellTrain};
use ow_sky::SkyLight;

/// The share of its red, green and blue light that a metre of the bay's water
/// takes, as the rate of an exponential, per metre. Coastal water is green
/// because it takes the least of that.
const TAKEN_PER_M: [f64; 3] = [0.30, 0.055, 0.075];
/// The share of the light on the sea that goes into it and not back up.
const LET_IN: f64 = 0.94;
/// The distance at which the water hides half of a thing, in metres. On a good
/// day a diver in the bay sees some 20 m.
const HALF_SEEN_M: f32 = 8.0;
/// The colour of open water just under the surface, linear, next to the
/// brightest colour of the sky above.
const WATER_COLOR: [f32; 3] = [0.06, 0.34, 0.40];
/// How much of the light lost to depth the eye makes up for, 0 to 1.
const EYE_ADAPTS: f64 = 0.6;
/// The sine of the height of the sun from which on all its light goes into the sea, and in how
/// many steps the net of light on the floor goes from none to all.
const LOW_SUN: f64 = 0.35;
const DAPPLES_STEPS: f64 = 16.0;

/// How far under the surface of the sea an eye at `eye` is, in metres, or
/// `None` when it is above it or over land. `ground_m` is how high the ground
/// below stands, and the swell is `swell_m` high from trough to crest at
/// `seconds` of the world's clock, over a sea that stands at `level_m`.
pub(super) fn depth_m(
    eye: Geodetic,
    ground_m: Option<f64>,
    trains: &[SwellTrain],
    level_m: f64,
    (swell_m, seconds): (f64, f64),
) -> Option<f64> {
    // Ground at the level of the sea or above it has no sea over it.
    if ground_m? >= level_m {
        return None;
    }
    let mut sea = Ocean::calm(level_m);
    sea.waves = waves(trains, swell_m);
    let (east_m, north_m) = sea_map(eye);
    let depth_m = sea.height_m(east_m, north_m, seconds) - eye.height_m;
    (depth_m > 0.0).then_some(depth_m)
}

/// The light `depth_m` metres under the sea, when `light` is what falls on it.
pub(super) fn under_water(light: SkyLight, depth_m: f64) -> SkyLight {
    let left = TAKEN_PER_M.map(|taken| (LET_IN * (-taken * depth_m.max(0.0)).exp()) as f32);
    let through = |color: [f32; 3]| [0, 1, 2].map(|at| color[at] * left[at]);
    let sky = light.sky_color.into_iter().fold(0.0, f32::max);
    let water = through(WATER_COLOR.map(|share| share * sky));
    let kept = f64::from(left.iter().sum::<f32>() / 3.0);
    SkyLight {
        sun_color: through(light.sun_color),
        moon_lux: light.moon_lux * kept as f32,
        ambient_color: through(light.ambient_color),
        sky_color: water,
        haze_color: water,
        haze_half_distance_m: Some(HALF_SEEN_M),
        exposure_ev100: light.exposure_ev100 + (EYE_ADAPTS * kept.max(1e-3).log2()) as f32,
        ..light
    }
}

/// How much the waves make of the light on the floor of the sea under `light`, 0 to 1: as
/// much as comes straight from the sun and goes into the water. It goes by steps, for all the
/// ground under the sea is told of each.
pub(super) fn dapples(light: &SkyLight) -> f32 {
    let height = light.sun_elevation_rad.sin().max(0.0);
    // A low sun glances off, and what goes in goes a long way aslant.
    let straight = f64::from(light.sun_lux) * height * smoothstep(0.0, LOW_SUN, height);
    let around = f64::from(light.ambient_lux.max(0.0));
    let share = straight / (straight + around).max(1.0);
    ((share * DAPPLES_STEPS).round() / DAPPLES_STEPS) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sea::swell_trains;
    use ow_sky::{WorldTime, sky_light};

    #[test]
    fn an_eye_is_under_the_sea_only_below_the_waves() {
        let trains = swell_trains();
        let at = |height_m| Geodetic::from_degrees(33.99, -118.53, height_m);
        let calm = (0.0, 0.0);
        assert_eq!(depth_m(at(1.0), Some(-20.0), &trains, 0.0, calm), None);
        assert_eq!(
            depth_m(at(-3.0), Some(-20.0), &trains, 0.0, calm),
            Some(3.0)
        );
        // A cellar is not the sea, nor is a place nothing is known of.
        assert_eq!(depth_m(at(-3.0), Some(4.0), &trains, 0.0, calm), None);
        assert_eq!(depth_m(at(-3.0), None, &trains, 0.0, calm), None);
        // At high water the eye is deeper, and at low water out of it.
        assert_eq!(depth_m(at(1.0), Some(-20.0), &trains, 1.5, calm), Some(0.5));
        assert_eq!(depth_m(at(-0.2), Some(-20.0), &trains, -0.5, calm), None);
        // The same place just under the level of the sea is now in a crest and
        // now in the air over a trough.
        let states: Vec<bool> = (0..60)
            .map(|second| (2.0, f64::from(second)))
            .map(|swell| depth_m(at(-0.1), Some(-20.0), &trains, 0.0, swell).is_some())
            .collect();
        assert!(states.contains(&true) && states.contains(&false));
    }

    #[test]
    fn water_takes_the_red_first_and_hides_the_shore() {
        let eye = Geodetic::from_degrees(33.99, -118.53, 0.0).to_ecef();
        let noon = sky_light(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), eye);
        let shallow = under_water(noon, 2.0);
        let deep = under_water(noon, 15.0);
        assert!(shallow.sun_color[0] < shallow.sun_color[1]);
        for at in 0..3 {
            assert!(deep.sun_color[at] < shallow.sun_color[at]);
            assert!(deep.haze_color[at] < shallow.haze_color[at]);
        }
        assert!(deep.haze_color[0] < 0.1 * deep.haze_color[1]);
        assert!(shallow.haze_half_distance_m.is_some_and(|half| half < 20.0));
        assert!(deep.exposure_ev100 < shallow.exposure_ev100);
    }

    #[test]
    fn the_sun_draws_a_net_of_light_on_the_sea_floor_by_day_only() {
        let eye = Geodetic::from_degrees(33.99, -118.53, 0.0).to_ecef();
        let at = |hour| {
            dapples(&sky_light(
                WorldTime::from_utc(2024, 9, 4, hour, 0, 0.0),
                eye,
            ))
        };
        let (noon, evening, night) = (at(20), at(2), at(8));
        assert!(noon > 0.6, "{noon}");
        assert!(evening < noon * 0.5, "{evening}");
        assert_eq!(night, 0.0);
    }
}
