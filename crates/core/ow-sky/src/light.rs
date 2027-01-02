//! The colour and brightness of the sun and sky.

use crate::{WorldTime, earth_shade, moon, sun_covered, sun_direction};
use ow_geo::Geodetic;
use ow_math::{DVec3, smoothstep};

/// The brightness of direct sunlight on a clear day with the sun overhead,
/// in lux.
const NOON_SUN_LUX: f64 = 100_000.0;
/// The brightness of skylight alone on a clear day with the sun so high, in degrees, and in lux.
/// It fades by factors between them: slowly until the sun is down, then ever faster. That at the
/// last is kept however high the sun is, and that at the first however low.
const SKY_LUX_AT: [(f64, f64); 11] = [
    (-12.0, NIGHT_SKY_LUX),
    (-8.0, 4.2),
    (-6.0, 9.0),
    (-4.0, 28.0),
    (-2.0, 110.0),
    (0.0, 400.0),
    (3.0, 1_600.0),
    (6.0, 4_000.0),
    (9.0, 7_200.0),
    (12.0, 11_500.0),
    (20.0, 20_000.0),
];
/// How much of the light of a low sun an eye minds: between houses it is in their shade, and
/// what is lit is only the tops of walls. It minds all of it from the second height of the sun
/// on, in radians, and least below the first.
const MINDS_LOW_SUN: f64 = 0.4;
const LOW_SUN_RAD: (f64, f64) = (0.1, 0.25);
/// The share of the sunlight on level ground that comes back into the shade from sunny ground
/// and walls round it. No light is followed from wall to wall, so it is part of the light
/// from all around.
const THROWN_BACK: f64 = 0.15;
/// The height of the sun below which the houses of a town shade all the ground between them,
/// and above which most of it is sunny, in radians.
const SUNNY_GROUND_RAD: (f64, f64) = (0.25, 0.65);
/// The brightness of a clear night with some moon, in lux. Real moonlight is
/// dimmer; this keeps the ground readable.
const NIGHT_SKY_LUX: f64 = 2.9;
/// The brightness of a full moon overhead on a surface facing it, in lux. Real
/// moonlight is some ten times dimmer, as is the rest of the night.
const FULL_MOON_LUX: f64 = 2.6;
/// How much faster moonlight fades than the lit share of the moon: half a moon
/// gives a tenth of the light of a full one.
const MOON_FADES: f64 = 3.0;
/// The colour of moonlight, as linear red, green and blue: that of the sun, seen
/// by an eye that is used to the dark.
const MOONLIGHT: [f32; 3] = [0.72, 0.82, 1.0];
/// The sun's elevation, in radians, at which twilight ends and night begins.
const NIGHT_ELEVATION_RAD: f64 = -0.21;
/// The sun's elevation, in radians, above which the light is full daylight.
const DAY_ELEVATION_RAD: f64 = 0.26;
/// The height in metres at which the blue of the sky starts to thin.
const SKY_FADE_START_M: f64 = 12_000.0;
/// The height in metres at which the sky is the black of space.
const SKY_FADE_END_M: f64 = 90_000.0;
/// How far haze lets the eye see at sea level on a clear day: the distance in
/// metres at which half of a distant object's contrast is lost.
const SEA_LEVEL_HAZE_HALF_DISTANCE_M: f64 = 45_000.0;
/// The height in metres over which haze thins by a factor of e.
const HAZE_SCALE_HEIGHT_M: f64 = 4_000.0;
/// How fast the air dims direct sunlight: the share of it that is lost is
/// 1 - exp(-this) for each depth of air equal to the one straight overhead.
const AIR_DIMS: f64 = 0.21;
/// Camera exposure for full daylight, as an EV100 value.
const DAY_EXPOSURE_EV100: f64 = 15.0;
/// Camera exposure for night, as an EV100 value.
const NIGHT_EXPOSURE_EV100: f64 = 3.5;
/// The light on level ground that full daylight's exposure is for, in lux.
const DAY_GROUND_LUX: f64 = 90_000.0;

/// The share of its light the sky keeps while the moon covers the whole sun, from
/// the air beyond the shadow. Real totality is ten times darker.
const SKY_IN_TOTALITY: f64 = 1.0e-3;
/// How much of the colour of day is gone from the sky by then, and how late that
/// comes: an eye takes no note until most of the sun is covered.
const DAY_LOST: f64 = 0.9;
const LOST_LATE: f64 = 1.6;
/// From what share of the sun on street lamps and animals take an eclipse for dusk, and
/// how far below the horizon the sun would be, in radians, once all of it is covered.
const DUSK_FROM: f64 = 0.97;
const DUSK_IN_TOTALITY_RAD: f64 = -0.11;

/// The light at one place and moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyLight {
    /// The unit vector towards the sun, in the Earth-centred frame.
    pub sun_direction: DVec3,
    /// The sun's height above the horizon, in radians; negative when it is down.
    pub sun_elevation_rad: f64,
    /// The colour of direct sunlight, linear red, green and blue from 0 to 1.
    pub sun_color: [f32; 3],
    /// The brightness of direct sunlight on a surface facing the sun, in lux.
    pub sun_lux: f32,
    /// The share of the sun's disc that is behind the moon, from 0 to 1.
    pub sun_covered: f32,
    /// The unit vector towards the moon, in the Earth-centred frame.
    pub moon_direction: DVec3,
    /// The brightness of moonlight on a surface facing the moon, in lux; none
    /// while the sun is up.
    pub moon_lux: f32,
    /// The colour of light from the whole sky, linear from 0 to 1.
    pub ambient_color: [f32; 3],
    /// The brightness of light from the whole sky, in lux.
    pub ambient_lux: f32,
    /// The colour of the sky behind everything, linear, as it should appear
    /// on screen.
    pub sky_color: [f32; 3],
    /// The colour distant things fade towards, linear, as on screen.
    pub haze_color: [f32; 3],
    /// The distance in metres at which haze hides half of a distant object,
    /// or `None` where the air is too thin for haze.
    pub haze_half_distance_m: Option<f32>,
    /// The camera exposure that suits this light, as an EV100 value.
    pub exposure_ev100: f32,
}

/// How much air the sun's light passes through at an elevation in radians, as a
/// multiple of what is straight overhead (Kasten and Young, 1989).
fn air_mass(elevation_rad: f64) -> f64 {
    let elevation_rad = elevation_rad.max(0.0);
    let bent = (elevation_rad.to_degrees() + 6.079_95).powf(-1.636_4);
    1.0 / (elevation_rad.sin() + 0.505_72 * bent)
}

/// The value a share of the way from `from` to `to`, both above 0, where equal
/// steps of the share multiply it by equal factors.
fn by_factors(from: f64, to: f64, share: f64) -> f64 {
    from * (to / from).powf(share)
}

/// Blends two colours.
fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn scaled(color: [f64; 3], factor: f64) -> [f32; 3] {
    [
        (color[0] * factor) as f32,
        (color[1] * factor) as f32,
        (color[2] * factor) as f32,
    ]
}

/// How quickly the pale air along the horizon gives way to the colour of the sky
/// overhead: the rate of an exponential over the sine of the height.
const PALES_WITHIN: f64 = 5.0;
/// How much darker the sky is straight overhead than between.
const DEEPENS: f64 = 0.22;
/// The colour of the sky round a sun that is low, as linear red, green and blue
/// added to the rest, and how quickly that fades with the angle from it and with
/// height.
const AFTERGLOW: [f64; 3] = [0.62, 0.24, 0.04];
const GLOW_FADES: (f64, f64) = (1.7, 3.6);
/// How far under the horizon the sun is when its glow has gone, and how far over
/// it when that begins, in radians.
const GLOWS_BETWEEN_RAD: (f64, f64) = (-0.24, 0.24);
/// The same for the light round a sun that stands high: its strength and how
/// quickly it fades with the angle.
const AUREOLE: (f64, f64) = (0.10, 4.5);

/// What sunlit ground and walls send into the shade, in lux, under sunlight of so many lux from
/// so high, in radians.
fn thrown_back_lux(sun_lux: f64, elevation_rad: f64) -> f64 {
    let sunny = smoothstep(SUNNY_GROUND_RAD.0, SUNNY_GROUND_RAD.1, elevation_rad);
    THROWN_BACK * sunny * sun_lux * elevation_rad.max(0.0).sin()
}

impl SkyLight {
    /// The part of the light from all around that is sunlight thrown back by the ground and by
    /// walls, in lux. It goes when a cloud hides the sun.
    pub fn thrown_back_lux(&self) -> f32 {
        thrown_back_lux(f64::from(self.sun_lux), self.sun_elevation_rad) as f32
    }

    /// The colour of the sky towards a direction, linear as on screen, for
    /// someone over whom is `up`. Both are unit vectors. `clear` is the share of
    /// the sky that is free of cloud.
    pub fn sky_toward(&self, toward: DVec3, up: DVec3, clear: f64) -> [f32; 3] {
        let height = toward.dot(up).max(0.0);
        let pale = (-PALES_WITHIN * height).exp();
        let deep = 1.0 - DEEPENS * height;
        let from_sun = toward.dot(self.sun_direction).clamp(-1.0, 1.0).acos();
        let (low, high) = GLOWS_BETWEEN_RAD;
        let sun = self.sun_elevation_rad;
        let glows = if sun < 0.0 {
            smoothstep(low, 0.0, sun)
        } else {
            1.0 - smoothstep(0.0, high, sun)
        };
        let glow = glows * clear * (-GLOW_FADES.0 * from_sun - GLOW_FADES.1 * height).exp();
        let round = AUREOLE.0
            * f64::from(1.0 - self.sun_covered)
            * smoothstep(0.0, high, sun)
            * clear
            * (-AUREOLE.1 * from_sun).exp();
        [0, 1, 2].map(|at| {
            let sky = f64::from(self.sky_color[at]) * deep;
            let haze = f64::from(self.haze_color[at]);
            (sky + (haze - sky) * pale + AFTERGLOW[at] * glow + round) as f32
        })
    }

    /// How much of a clear day's look the sky has kept while the moon stands before
    /// the sun: 1 but in an eclipse, and little when all of it is covered.
    pub fn day_kept(&self) -> f64 {
        let left = (1.0 - f64::from(self.sun_covered)).max(SKY_IN_TOTALITY);
        1.0 - DAY_LOST * (left.log10() / SKY_IN_TOTALITY.log10()).powf(LOST_LATE)
    }

    /// How high the sun would stand on a day without an eclipse, in radians, for it to
    /// be about as dark: what street lamps, birds and crickets go by.
    pub fn sun_by_light_rad(&self) -> f64 {
        let sun = self.sun_elevation_rad;
        let dusk = smoothstep(DUSK_FROM, 1.0, f64::from(self.sun_covered));
        sun + (DUSK_IN_TOTALITY_RAD - sun).min(0.0) * dusk
    }

    /// The brighter of the sun and the moon: the unit vector towards it, its
    /// brightness on a surface facing it in lux, and its colour.
    pub fn brightest(&self) -> (DVec3, f32, [f32; 3]) {
        if self.sun_lux >= self.moon_lux {
            (self.sun_direction, self.sun_lux, self.sun_color)
        } else {
            (self.moon_direction, self.moon_lux, MOONLIGHT)
        }
    }
}

/// The brightness of a clear sky, in lux, with the sun so high, in radians.
fn clear_sky_lux(elevation_rad: f64) -> f64 {
    let high_deg = elevation_rad.to_degrees();
    let mut lux = NIGHT_SKY_LUX;
    for pair in SKY_LUX_AT.windows(2) {
        if let [(from_deg, from_lux), (to_deg, to_lux)] = *pair
            && high_deg > from_deg
        {
            let share = ((high_deg - from_deg) / (to_deg - from_deg)).min(1.0);
            lux = by_factors(from_lux, to_lux, share);
        }
    }
    lux
}

/// The light for an eye at a point in Earth-centred metres at a moment.
pub fn sky_light(time: WorldTime, eye: DVec3) -> SkyLight {
    let moon = moon(time);
    let moon_direction = (moon.position - eye).normalize_or(DVec3::Z);
    let place = Geodetic::from_ecef(eye);
    let sun = sun_direction(time);
    let elevation = sun.dot(place.up()).clamp(-1.0, 1.0).asin();
    // 0 at night, 1 in full daylight, with twilight between.
    let day = smoothstep(NIGHT_ELEVATION_RAD, DAY_ELEVATION_RAD, elevation);
    // 1 when the sun is on the horizon, falling to 0 as it climbs or sinks.
    let low_sun = (1.0 - (elevation / DAY_ELEVATION_RAD).abs()).clamp(0.0, 1.0);
    // How much of the sun's disc is above the horizon.
    let sun_up = smoothstep(-0.01, 0.03, elevation);
    // The sun's light passes through more air when it is low.
    let through_air = (AIR_DIMS * (1.0 - air_mass(elevation))).exp().min(1.0);
    let covered = if elevation > NIGHT_ELEVATION_RAD {
        sun_covered(time, eye)
    } else {
        0.0
    };
    let left = 1.0 - covered;
    let sun_lux = NOON_SUN_LUX * sun_up * through_air * left;
    let moon_height = moon_direction.dot(place.up());
    let moon_lux = FULL_MOON_LUX
        * moon.lit_share.powf(MOON_FADES)
        * (1.0 - earth_shade(moon.position, time))
        * smoothstep(-0.01, 0.12, moon_height)
        * (1.0 - smoothstep(NIGHT_ELEVATION_RAD, 0.0, elevation));
    // Twilight fades by factors, over four powers of ten, and an eye opens as
    // the light on the ground falls, by factors too.
    let sky_lux = (clear_sky_lux(elevation) * left.max(SKY_IN_TOTALITY)).max(NIGHT_SKY_LUX);
    let around_lux = sky_lux + thrown_back_lux(sun_lux, elevation);
    let minds =
        MINDS_LOW_SUN + (1.0 - MINDS_LOW_SUN) * smoothstep(LOW_SUN_RAD.0, LOW_SUN_RAD.1, elevation);
    let ground_lux = sky_lux + sun_lux * elevation.max(0.0).sin() * minds;
    let eye = (ground_lux / NIGHT_SKY_LUX).ln() / (DAY_GROUND_LUX / NIGHT_SKY_LUX).ln();
    let exposure =
        NIGHT_EXPOSURE_EV100 + (DAY_EXPOSURE_EV100 - NIGHT_EXPOSURE_EV100) * eye.clamp(0.0, 1.0);

    let white = [1.0, 0.98, 0.95];
    let sunset = [1.0, 0.55, 0.25];
    let sun_color = mix(white, sunset, low_sun.powf(1.5));

    let day_sky = [0.30, 0.52, 0.90];
    let dusk_sky = [0.55, 0.38, 0.36];
    let night_sky = [0.006, 0.010, 0.024];
    let lit_sky = mix(day_sky, dusk_sky, low_sun * 0.6);
    let ground_sky = mix(night_sky, lit_sky, day);
    // Above the air the sky is black whatever the sun is doing.
    let in_air = 1.0 - smoothstep(SKY_FADE_START_M, SKY_FADE_END_M, place.height_m);
    let sky_color = scaled(ground_sky, in_air);

    let day_haze = [0.72, 0.80, 0.90];
    let dusk_haze = [0.80, 0.58, 0.45];
    let night_haze = [0.012, 0.016, 0.030];
    let haze = mix(night_haze, mix(day_haze, dusk_haze, low_sun * 0.7), day);

    let height = place.height_m.max(0.0);
    let haze_half_distance_m = (in_air > 0.0).then(|| {
        (SEA_LEVEL_HAZE_HALF_DISTANCE_M * (height / HAZE_SCALE_HEIGHT_M).min(8.0).exp()) as f32
    });

    let light = SkyLight {
        sun_direction: sun,
        sun_elevation_rad: elevation,
        sun_color: scaled(sun_color, 1.0),
        sun_lux: sun_lux as f32,
        sun_covered: covered as f32,
        moon_direction,
        moon_lux: moon_lux as f32,
        ambient_color: scaled(mix([0.55, 0.62, 0.85], [0.75, 0.82, 1.0], day), 1.0),
        ambient_lux: around_lux as f32,
        sky_color,
        haze_color: scaled(haze, 1.0),
        haze_half_distance_m,
        exposure_ev100: exposure as f32,
    };
    // An eclipse takes the colour of day from the sky, too.
    let kept = light.day_kept() as f32;
    let dimmed = |color: [f32; 3]| color.map(|channel| channel * kept);
    SkyLight {
        sky_color: dimmed(light.sky_color),
        haze_color: dimmed(light.haze_color),
        ..light
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_pier(height_m: f64) -> DVec3 {
        Geodetic::from_degrees(34.0086, -118.4986, height_m).to_ecef()
    }

    fn noon() -> WorldTime {
        WorldTime::from_utc(2024, 6, 20, 20, 0, 0.0)
    }

    fn midnight() -> WorldTime {
        WorldTime::from_utc(2024, 6, 21, 8, 0, 0.0)
    }

    #[test]
    fn noon_is_bright_and_blue() {
        let light = sky_light(noon(), at_pier(2.0));
        assert!(light.sun_lux > 90_000.0, "{}", light.sun_lux);
        assert!(light.ambient_lux > 19_000.0);
        assert!(light.sky_color[2] > light.sky_color[0] * 2.0);
        assert!((light.exposure_ev100 - 15.0).abs() < 0.01);
    }

    #[test]
    fn night_is_dark_with_no_sun() {
        let light = sky_light(midnight(), at_pier(2.0));
        assert_eq!(light.sun_lux, 0.0);
        assert!(light.ambient_lux < 3.0);
        assert!(light.sky_color.iter().all(|channel| *channel < 0.03));
        assert!(light.exposure_ev100 < 4.0);
    }

    #[test]
    fn a_full_moon_lights_the_night_and_a_new_one_does_not() {
        let full = sky_light(WorldTime::from_utc(2024, 9, 18, 7, 30, 0.0), at_pier(2.0));
        assert!(full.moon_lux > 1.2, "{}", full.moon_lux);
        assert_eq!(full.brightest().1, full.moon_lux);
        let new = sky_light(WorldTime::from_utc(2024, 9, 3, 7, 30, 0.0), at_pier(2.0));
        assert!(new.moon_lux < 0.01, "{}", new.moon_lux);
        let day = sky_light(noon(), at_pier(2.0));
        assert_eq!(day.moon_lux, 0.0);
        assert_eq!(day.brightest().1, day.sun_lux);
    }

    #[test]
    fn the_sky_is_pale_along_the_horizon_and_red_round_a_low_sun() {
        let place = Geodetic::from_degrees(34.0086, -118.4986, 2.0);
        let up = place.up();
        let level = up.cross(DVec3::Z).normalize_or(DVec3::X);
        let day = sky_light(noon(), place.to_ecef());
        let horizon = day.sky_toward(level, up, 1.0);
        let overhead = day.sky_toward(up, up, 1.0);
        assert!(horizon[0] > overhead[0] * 1.8, "{horizon:?} {overhead:?}");
        // The horizon is what distant things fade into.
        assert!((horizon[2] - day.haze_color[2]).abs() < 0.08);
        let dusk = sky_light(WorldTime::from_utc(2024, 7, 2, 3, 10, 0.0), place.to_ecef());
        let west = dusk.sky_toward(dusk.sun_direction, up, 1.0);
        let east = dusk.sky_toward(dusk.sun_direction * -1.0, up, 1.0);
        assert!(
            west[0] - west[2] > east[0] - east[2] + 0.2,
            "{west:?} {east:?}"
        );
        // Under a full cover of cloud nothing of that is seen.
        let dull = dusk.sky_toward(dusk.sun_direction, up, 0.0);
        assert!((dull[0] - east[0]).abs() < 0.05);
    }

    #[test]
    fn sunset_is_warm_and_dimmer_than_noon() {
        let sunset = sky_light(WorldTime::from_utc(2024, 7, 2, 3, 0, 0.0), at_pier(2.0));
        assert!(
            sunset.sun_elevation_rad.abs() < 0.05,
            "{}",
            sunset.sun_elevation_rad
        );
        assert!(sunset.sun_color[0] > sunset.sun_color[2] * 2.0);
        assert!(
            sunset.sun_lux < 40_000.0 && sunset.sun_lux > 0.0,
            "{}",
            sunset.sun_lux
        );
    }

    #[test]
    fn the_sky_is_black_from_space_even_at_noon() {
        let light = sky_light(noon(), at_pier(400_000.0));
        assert_eq!(light.sky_color, [0.0, 0.0, 0.0]);
        assert_eq!(light.haze_half_distance_m, None);
        assert!(light.sun_lux > 90_000.0);
    }

    #[test]
    fn a_total_eclipse_turns_day_to_dusk_and_a_partial_one_hardly_shows() {
        let time = WorldTime::from_utc(2024, 4, 8, 18, 42, 30.0);
        let dallas = Geodetic::from_degrees(32.78, -96.80, 150.0).to_ecef();
        let dark = sky_light(time, dallas);
        assert_eq!((dark.sun_covered, dark.sun_lux), (1.0, 0.0));
        let before = sky_light(time.plus_seconds(-7_200.0), dallas);
        assert_eq!(before.sun_covered, 0.0);
        assert!(dark.sky_color[2] < 0.2 * before.sky_color[2]);
        assert!(dark.exposure_ev100 < before.exposure_ev100 - 5.0);
        // Half of the sun is covered in Santa Monica, and few would know.
        let half = sky_light(WorldTime::from_utc(2024, 4, 8, 18, 12, 0.0), at_pier(2.0));
        assert!((half.sun_covered - 0.49).abs() < 0.03, "{half:?}");
        assert!(half.day_kept() > 0.95, "{}", half.day_kept());
        // Lamps and birds take the one for dusk and do not mind the other.
        assert!(dark.sun_by_light_rad() < -0.1);
        assert_eq!(half.sun_by_light_rad(), half.sun_elevation_rad);
    }

    #[test]
    fn the_moon_gives_no_light_in_the_shadow_of_the_earth() {
        let middle = WorldTime::from_utc(2025, 3, 14, 6, 59, 0.0);
        assert!(sky_light(middle, at_pier(2.0)).moon_lux < 0.01);
        let after = sky_light(middle.plus_seconds(10_000.0), at_pier(2.0));
        assert!(after.moon_lux > 0.8, "{}", after.moon_lux);
    }

    #[test]
    fn haze_thins_with_height() {
        let low = sky_light(noon(), at_pier(2.0))
            .haze_half_distance_m
            .unwrap();
        let high = sky_light(noon(), at_pier(8_000.0))
            .haze_half_distance_m
            .unwrap();
        assert!((low - 45_000.0).abs() < 100.0);
        assert!(high > low * 5.0);
    }

    #[test]
    fn the_picture_is_never_washed_out() {
        for minute in (0..1440).step_by(5) {
            let light = sky_light(noon().plus_seconds(f64::from(minute) * 60.0), at_pier(2.0));
            // What a white wall in the open sends to the picture: 1 is the
            // most that it shows.
            let drawn =
                |lux: f32| lux / std::f32::consts::PI / (1.2 * 2.0_f32.powf(light.exposure_ev100));
            let (shade, sunlit) = (drawn(light.ambient_lux), drawn(light.sun_lux));
            assert!(shade < 0.35 && sunlit < 2.0, "{minute}: {shade} {sunlit}");
        }
    }

    #[test]
    fn a_street_in_the_shade_is_seen_well_until_the_sun_is_down() {
        // What a white wall in the shade sends to the picture, of the 1 it shows at most.
        let shade_at = |high_deg: f64| {
            let evening = (0..720).map(|minute| {
                sky_light(noon().plus_seconds(f64::from(minute) * 60.0), at_pier(2.0))
            });
            let light = evening
                .min_by(|a, b| {
                    let off =
                        |light: &SkyLight| (light.sun_elevation_rad.to_degrees() - high_deg).abs();
                    off(a).total_cmp(&off(b))
                })
                .unwrap();
            light.ambient_lux / std::f32::consts::PI / (1.2 * 2.0_f32.powf(light.exposure_ev100))
        };
        for high_deg in [2.0, 4.0, 6.0, 10.0] {
            let shade = shade_at(high_deg);
            assert!((0.22..0.35).contains(&shade), "{high_deg}: {shade}");
        }
        assert!(shade_at(-4.0) < 0.15 && shade_at(-10.0) < 0.08);
    }

    #[test]
    fn sunny_ground_lights_the_shade_at_noon_and_a_low_sun_does_not() {
        let high = sky_light(noon(), at_pier(2.0));
        let around = high.ambient_lux / high.sun_lux;
        assert!((0.25..0.45).contains(&around), "{around}");
        assert!(high.thrown_back_lux() > 0.3 * high.ambient_lux);
        let low = sky_light(noon().plus_seconds(-5.5 * 3_600.0), at_pier(2.0));
        assert!(low.thrown_back_lux() < 0.05 * low.ambient_lux);
    }

    #[test]
    fn light_changes_smoothly_through_a_day() {
        let mut previous = sky_light(noon(), at_pier(2.0));
        for minute in 1..=1440 {
            let light = sky_light(noon().plus_seconds(f64::from(minute) * 60.0), at_pier(2.0));
            assert!(
                (light.sun_lux - previous.sun_lux).abs() < 6_000.0,
                "minute {minute}"
            );
            assert!(
                (light.exposure_ev100 - previous.exposure_ev100).abs() < 0.2,
                "minute {minute}"
            );
            assert!(light.sun_lux.is_finite() && light.ambient_lux.is_finite());
            previous = light;
        }
    }
}
