//! The light of the sun, the moon and the sky for the camera's place and moment.

use crate::ClientPorts;
use crate::earth::deep::under_water;
use crate::earth::shade::CloudShade;
use ow_math::{DVec3, Transform, Vec3, smoothstep};
use ow_port_render::{
    EnvironmentDesc, LightDesc, LightHandle, LightKind, MAX_PLUMES, Plume, Shimmer,
};
use ow_port_telemetry::Severity;
use ow_sky::{SkyLight, WorldTime, sky_light};
use ow_weather::Weather;

/// How far along the sun's rays the light's target is placed, in metres.
/// Only the direction matters for a sun; this just keeps the sum exact.
const AIM_DISTANCE_M: f64 = 1_000.0;

/// The share of direct sunlight a full cover of cloud stops.
pub(super) const CLOUD_STOPS_SUN: f64 = 0.95;
/// The share of direct sunlight stopped by a deck of cloud without a gap, and the cover from
/// which a sky begins to be one: under it nothing throws a shadow.
const DECK_STOPS_SUN: f64 = 0.997;
const DECK_FROM: f64 = 0.85;
/// The share of the sky's own light a full cover of cloud stops.
const CLOUD_STOPS_SKY: f64 = 0.55;
/// How bright a cloud deck looks next to the clear sky it hides.
const CLOUD_BRIGHTNESS: f32 = 0.8;
/// The share of what light comes through a deck of cloud that is lost when it is thick
/// enough to rain, and the rain at which nearly all of that is, in millimetres an hour.
const RAIN_DARKENS: f64 = 0.35;
const DARK_FROM_MM_H: f64 = 2.0;
/// The distance at which haze hides half of a thing, as a share of the
/// distance at which it hides the thing altogether.
const HALF_OF_VISIBILITY: f64 = 0.18;
/// The height above which the weather below no longer colours the view,
/// in metres.
const WEATHER_CEILING_M: f64 = 3_000.0;

/// How much of the sky's light lost to cloud, and of that lost to the rain in it, the exposure
/// makes up for, 0 to 1: an eye opens under cloud, but an overcast day still looks
/// duller than a clear one, and a wet one duller than that.
const EYE_ADAPTS: f64 = 0.7;
const EYE_ADAPTS_TO_RAIN: f64 = 0.35;
/// Between which heights of the sun it gets to be day for an eye under low cloud, in radians.
const DAY_FROM_RAD: (f64, f64) = (0.0, 0.2);
/// The share of what lights a sunny place that comes from the sky and not
/// from the sun, which a cloud before the sun leaves.
const SKY_IN_SHADE: f64 = 0.2;
/// The colour lightning gives the clouds, linear as on screen, how far a whole
/// flash takes them there, and the light it adds from all around, in lux for
/// a camera at an exposure value of 0.
const FLASH: [f32; 3] = [0.80, 0.86, 1.0];
const FLASH_PALES: f32 = 0.75;
const FLASH_LUX_AT_EV0: f32 = 0.55;
/// The colour of dust in the air against the light on it, and the share of the colour of the
/// haze and of the sky that it takes when there is as much of it as there can be.
const DUST: [f32; 3] = [0.86, 0.70, 0.50];
const DUST_IN_HAZE: f32 = 0.8;
const DUST_IN_SKY: f32 = 0.45;
/// Between which heights of the eye over the ground the air above that no longer wavers for it,
/// in metres.
const WAVERS_TO_M: (f64, f64) = (12.0, 90.0);
/// How far from the sea, in metres, distant ground begins to show the sky when it is hot: water
/// stays cool.
const MIRRORS_FROM_SEA_M: (f64, f64) = (250.0, 700.0);
/// The dimmest sunlight that is drawn casting shadows, in lux.
const SHADOWS_FROM_LUX: f32 = 400.0;
/// The dimmest moonlight that is drawn casting shadows, in lux.
const MOON_SHADOWS_FROM_LUX: f32 = 0.4;
/// The height of the eye above which no shadows are drawn, in metres above
/// the ellipsoid. The region's hills reach some 700.
const SHADOWS_BELOW_M: f64 = 1_500.0;

/// How much more of the light from all around comes from above than from the side, outdoors and
/// in a room, and how much more from the side of the sun under a clear sky, as shares.
const FROM_ABOVE: f32 = 0.24;
const FROM_ABOVE_IN_ROOMS: f32 = 0.1;
const FROM_THE_SUN: f32 = 0.24;
/// How much of the light from all around outdoors there is in a room, as a share: walls and a
/// ceiling keep off most of it, and the lights of the room stand for what comes in.
const IN_ROOMS: f32 = 0.5;
/// The colour of the light that sunny ground throws up, beside that which comes down from a
/// blue sky, and the same of ground in the shade: less is thrown back of what is blue.
const THROWN_UP: [f32; 3] = [1.24, 1.02, 0.74];
const THROWN_UP_IN_SHADE: [f32; 3] = [1.06, 1.0, 0.92];
/// How dark corners are where the sun shines, where only the sky does, and in a room, 0 to 1.
/// The renderer cannot tell sunlight from the rest, and only the rest is kept out of a corner.
const CORNERS_IN_SUN: f32 = 0.55;
const CORNERS_IN_SHADE: f32 = 0.85;
const CORNERS_IN_ROOMS: f32 = 1.0;
/// The sunlight in which corners are as light as they get, in lux.
const SUNNY_LUX: f32 = 50_000.0;
/// How long the light from around takes to be that of a room or of the open, in seconds.
const ROOFED_IN_S: f64 = 0.5;

/// What a cover of cloud, 0 to 1, stops of the direct sunlight over what its clouds stop one
/// by one, as a share of all of it: something only where it closes to a deck.
pub(super) fn deck_stops(cover: f64) -> f64 {
    (DECK_STOPS_SUN - CLOUD_STOPS_SUN) * smoothstep(DECK_FROM, 1.0, cover)
}

/// The share of direct sunlight that comes through a cover of cloud, 0 to 1.
fn sun_through(cover: f64) -> f64 {
    let cover = cover.clamp(0.0, 1.0);
    1.0 - CLOUD_STOPS_SUN * cover - deck_stops(cover)
}

/// What a share of the sky under low cloud leaves of the sunlight, as the eye takes it, with
/// the sun so far up in radians. By night there is none to lose, and the lamps of a town would
/// dazzle an eye that opened.
fn left_by_low_by_day(low: f64, sun_elevation_rad: f64) -> f64 {
    let is_day = smoothstep(DAY_FROM_RAD.0, DAY_FROM_RAD.1, sun_elevation_rad);
    1.0 - is_day * (1.0 - sun_through(low))
}

/// The light under a weather: cloud takes most of the direct sun and some
/// of the sky's light, greys the sky and the haze, and fog or rain brings
/// the haze close. The exposure follows the light part of the way down,
/// as an eye does.
pub fn under_weather(light: SkyLight, weather: &Weather) -> SkyLight {
    let cloud = weather.cloud_cover.clamp(0.0, 1.0);
    let rain = 1.0 - (-weather.rain_mm_h.max(0.0) / DARK_FROM_MM_H).exp();
    let through = 1.0 - RAIN_DARKENS * rain * cloud;
    let grey = |color: [f32; 3]| {
        let level = color[0].max(color[1]).max(color[2]) * CLOUD_BRIGHTNESS * through as f32;
        let t = cloud as f32;
        [
            color[0] + (level - color[0]) * t,
            color[1] + (level - color[1]) * t,
            color[2] + (level * 1.03 - color[2]) * t,
        ]
    };
    let dust = weather.dust() as f32;
    let dusty = |color: [f32; 3], takes: f32| {
        let level = color[0].max(color[1]).max(color[2]);
        std::array::from_fn(|channel| {
            color[channel] + (level * DUST[channel] - color[channel]) * dust * takes
        })
    };
    let thrown_back_lux = light.thrown_back_lux();
    let from_sky_lux = light.ambient_lux - thrown_back_lux;
    // What a deck takes out of the beam still comes down, from everywhere alike.
    let spread_lux = f64::from(light.sun_lux)
        * deck_stops(cloud)
        * through
        * light.sun_elevation_rad.sin().max(0.0);
    let weather_half_m = (weather.visibility_m.max(20.0) * HALF_OF_VISIBILITY) as f32;
    SkyLight {
        sun_lux: light.sun_lux * sun_through(cloud) as f32,
        moon_lux: light.moon_lux * sun_through(cloud) as f32,
        ambient_lux: from_sky_lux * ((1.0 - CLOUD_STOPS_SKY * cloud) * through) as f32
            + thrown_back_lux * (1.0 - CLOUD_STOPS_SUN * cloud) as f32
            + spread_lux as f32,
        sky_color: dusty(grey(light.sky_color), DUST_IN_SKY),
        haze_color: dusty(grey(light.haze_color), DUST_IN_HAZE),
        haze_half_distance_m: Some(
            light
                .haze_half_distance_m
                .map_or(weather_half_m, |clear| clear.min(weather_half_m)),
        ),
        exposure_ev100: light.exposure_ev100
            + (EYE_ADAPTS * (1.0 - CLOUD_STOPS_SKY * cloud).log2()
                + EYE_ADAPTS_TO_RAIN * through.log2()) as f32,
        ..light
    }
}

/// How the air wavers over hot ground for an eye so many metres over the ground and so far
/// from the sea, in metres, with the sun so far up in radians.
pub(super) fn shimmer(
    weather: &Weather,
    (over_m, coast_m): (f64, f64),
    sun_rad: f64,
    up: DVec3,
    seconds: f64,
) -> Option<Shimmer> {
    let wavers = weather.wavers(sun_rad)
        * smoothstep(WAVERS_TO_M.1, WAVERS_TO_M.0, over_m)
        * f64::from(u8::from(coast_m > 0.0));
    (wavers > 0.02).then(|| Shimmer {
        wavers: wavers as f32,
        mirrors: (wavers * smoothstep(MIRRORS_FROM_SEA_M.0, MIRRORS_FROM_SEA_M.1, coast_m)) as f32,
        ..still_air(up, seconds)
    })
}

/// Air that wavers nowhere, at a time in seconds.
fn still_air(up: DVec3, seconds: f64) -> Shimmer {
    Shimmer {
        wavers: 0.0,
        mirrors: 0.0,
        up: up.as_vec3(),
        // What is left of an hour is enough for air, and exact in 32 bits.
        seconds: seconds.rem_euclid(3_600.0) as f32,
        plumes: [Plume::NONE; MAX_PLUMES],
    }
}

/// The air over hot ground with that over fires in it, if there is either.
pub(super) fn over_fires(
    air: Option<Shimmer>,
    plumes: [Plume; MAX_PLUMES],
    up: DVec3,
    seconds: f64,
) -> Option<Shimmer> {
    if plumes[0].is_there() {
        Some(Shimmer {
            plumes,
            ..air.unwrap_or_else(|| still_air(up, seconds))
        })
    } else {
        air
    }
}

/// The light while lightning lights up so much of the sky, 0 to 1: the
/// clouds and the haze go pale and everything under them is seen.
fn lit_up(light: SkyLight, flash: f32) -> SkyLight {
    if flash <= 0.0 {
        return light;
    }
    let pale = |color: [f32; 3]| {
        std::array::from_fn(|channel| {
            color[channel] + (FLASH[channel] - color[channel]).max(0.0) * flash * FLASH_PALES
        })
    };
    SkyLight {
        sky_color: pale(light.sky_color),
        haze_color: pale(light.haze_color),
        ambient_lux: light.ambient_lux
            + FLASH_LUX_AT_EV0 * 2.0_f32.powf(light.exposure_ev100) * flash,
        ..light
    }
}

/// The share of the sky's light that is left in a storm drain.
const DEEP_SHARE: f32 = 0.2;

/// Keeps the renderer's sun, ambient light, background and haze in step
/// with a moment in time and the camera's position.
#[derive(Debug)]
pub struct SkyLayer {
    time: WorldTime,
    seconds_per_second: f64,
    weather: Option<Weather>,
    under_sea_m: Option<f64>,
    is_deep: bool,
    /// Whether the eye is in a room, and how far the light has gone over to that, 0 to 1.
    is_roofed: bool,
    roofed: f32,
    shade: Option<CloudShade>,
    toward: Option<DVec3>,
    low_over: f64,
    /// The share of the sunlight that the clouds leave where the eye is, as it was last drawn.
    sun_at_eye: f32,
    flash: f32,
    shimmer: Option<Shimmer>,
    sun: Option<LightHandle>,
    shadows_to_m: f64,
    reported_failure: bool,
}

impl SkyLayer {
    /// A sky starting at `time`. `seconds_per_second` is how fast world time
    /// passes: 1 is real time, 0 holds the moment still, 3600 passes an hour
    /// each second.
    pub fn new(time: WorldTime, seconds_per_second: f64) -> Self {
        Self {
            time,
            seconds_per_second: if seconds_per_second.is_finite() {
                seconds_per_second
            } else {
                0.0
            },
            weather: None,
            under_sea_m: None,
            is_deep: false,
            is_roofed: false,
            roofed: 0.0,
            shade: None,
            toward: None,
            low_over: 0.0,
            sun_at_eye: 1.0,
            flash: 0.0,
            shimmer: None,
            sun: None,
            shadows_to_m: 0.0,
            reported_failure: false,
        }
    }

    /// Sets the weather the sky is seen through near the ground, or none
    /// for a clear sky.
    pub fn set_weather(&mut self, weather: Option<Weather>) {
        self.weather = weather;
    }

    /// Sets how far under the surface of the sea the eye is, in metres, or
    /// none when it is in the air.
    pub fn set_under_sea(&mut self, depth_m: Option<f64>) {
        self.under_sea_m = depth_m;
    }

    /// Sets whether the eye is in a storm drain, where the lamps have to do.
    pub fn set_deep(&mut self, is_deep: bool) {
        self.is_deep = is_deep;
    }

    /// Sets whether the eye is under the ceiling of a room, a tunnel or a cave.
    pub fn set_roofed(&mut self, is_roofed: bool) {
        self.is_roofed = is_roofed;
    }

    /// Where the light from all around comes from for an eye over which is `up`, as
    /// [`EnvironmentDesc::ambient_from`] has it, its colour from below, and how dark corners are.
    fn around(&self, light: &SkyLight, sun_lux: f32, up: DVec3) -> (Vec3, [f32; 3], f32) {
        let mix = |from: f32, to: f32, share: f32| from + (to - from) * share;
        let sunny = (sun_lux / SUNNY_LUX).clamp(0.0, 1.0);
        let (toward, _, _) = light.brightest();
        let level = (toward - up * toward.dot(up)).as_vec3() * (FROM_THE_SUN * sunny);
        let from = up.as_vec3() * mix(FROM_ABOVE, FROM_ABOVE_IN_ROOMS, self.roofed)
            + level * (1.0 - self.roofed);
        let below = std::array::from_fn(|channel| {
            let thrown = mix(THROWN_UP_IN_SHADE[channel], THROWN_UP[channel], sunny);
            mix(thrown, 1.0, self.roofed)
        });
        // Where the sun casts no shadows there is nobody near, or the device has no time for it.
        let corners = if self.shadows_to_m <= 0.0 || self.under_sea_m.is_some() {
            0.0
        } else {
            let open = mix(CORNERS_IN_SHADE, CORNERS_IN_SUN, sunny);
            mix(open, CORNERS_IN_ROOMS, self.roofed)
        };
        (from, below, corners)
    }

    /// Sets what the clouds before the sun do to its light, or nothing for the
    /// even dimming of the weather.
    pub fn set_shade(&mut self, shade: Option<CloudShade>) {
        self.shade = shade;
    }

    /// Sets the share of the sky over the eye that low cloud covers, 0 to 1,
    /// which the shade of the clouds above it leaves out.
    pub(super) fn set_low_cloud_over(&mut self, share: f64) {
        self.low_over = share.clamp(0.0, 1.0);
    }

    /// The share of the sunlight that the clouds leave where the eye is, 0 to 1. The eye has
    /// opened for what they take already.
    pub(super) fn sun_at_eye(&self) -> f32 {
        self.sun_at_eye
    }

    /// Sets how much of the sky a flash of lightning lights up, from 0 for
    /// none to 1.
    pub(super) fn set_flash(&mut self, flash: f32) {
        self.flash = flash.clamp(0.0, 1.0);
    }

    /// Sets how the air wavers over hot ground, if it does.
    pub(super) fn set_shimmer(&mut self, shimmer: Option<Shimmer>) {
        self.shimmer = shimmer;
    }

    /// The unit vector towards the light of the last update, the sun or the
    /// moon.
    pub fn toward(&self) -> Option<DVec3> {
        self.toward
    }

    /// The weather the sky is seen through, if any.
    pub fn weather(&self) -> Option<&Weather> {
        self.weather.as_ref()
    }

    /// The share of the sky over an eye, in Earth-centred metres, that is under
    /// cloud: none for one that is above the weather.
    pub fn cloud_over(&self, eye: DVec3) -> f64 {
        self.weather
            .filter(|_| ow_geo::Geodetic::from_ecef(eye).height_m < WEATHER_CEILING_M)
            .map_or(0.0, |weather| weather.cloud_cover)
    }

    /// Sets how far from the eye the sun's shadows are drawn, in metres.
    /// Zero draws none.
    pub fn set_shadows(&mut self, to_m: f64) {
        self.shadows_to_m = to_m;
    }

    /// How far shadows are worth drawing for an eye at `eye`, in metres:
    /// none in the dark, and none from so high that they are too small.
    fn shadows_to_m(&self, eye: DVec3, light: &SkyLight) -> f32 {
        let height_m = ow_geo::Geodetic::from_ecef(eye).height_m;
        let is_dull = light.sun_lux < SHADOWS_FROM_LUX && light.moon_lux < MOON_SHADOWS_FROM_LUX;
        if is_dull || height_m > SHADOWS_BELOW_M {
            0.0
        } else {
            self.shadows_to_m as f32
        }
    }

    /// The current moment.
    pub fn time(&self) -> WorldTime {
        self.time
    }

    /// Moves to another moment.
    pub fn set_time(&mut self, time: WorldTime) {
        self.time = time;
    }

    /// Advances time by `elapsed_seconds` of real time and updates the sun
    /// and the environment for an eye at `eye`, in Earth-centred metres.
    /// Returns the light, so the camera can take its exposure from it.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        elapsed_seconds: f64,
    ) -> SkyLight {
        if elapsed_seconds.is_finite() && elapsed_seconds > 0.0 {
            self.time = self
                .time
                .plus_seconds(elapsed_seconds * self.seconds_per_second);
        }
        let step = 1.0 - (-elapsed_seconds.max(0.0) / ROOFED_IN_S).exp() as f32;
        self.roofed += (f32::from(u8::from(self.is_roofed)) - self.roofed) * step;
        let mut light = sky_light(self.time, eye);
        if let Some(weather) = &self.weather
            && ow_geo::Geodetic::from_ecef(eye).height_m < WEATHER_CEILING_M
        {
            light = under_weather(light, weather);
        }
        if let Some(depth_m) = self.under_sea_m {
            light = under_water(light, depth_m);
        }
        // One light is the sun by day and the moon by night. It shines along its
        // local -Z, so it looks away from them.
        let (toward, lux, color) = light.brightest();
        self.toward = Some(toward);
        let rays = toward * -1.0;
        let up = rays.any_orthonormal().as_vec3();
        let mut desc = LightDesc {
            kind: LightKind::Directional {
                illuminance_lux: lux,
            },
            color,
            transform: Transform::from_translation(eye).looking_at(
                eye + rays * AIM_DISTANCE_M,
                if up.is_finite() { up } else { Vec3::Y },
            ),
            shadows_to_m: self.shadows_to_m(eye, &light),
            mask: None,
        };
        let mut at_eye = 1.0;
        if let Some(shade) = self.shade
            && self.cloud_over(eye) > 0.0
            && let LightKind::Directional { illuminance_lux } = &mut desc.kind
        {
            // The weather took the clouds' share of the light everywhere alike.
            let left_by_low = sun_through(self.low_over);
            let bare = f64::from(lux) / sun_through(self.cloud_over(eye)) * left_by_low;
            *illuminance_lux = match shade.picture {
                None => (bare * shade.at_eye) as f32,
                Some((mask, at)) => {
                    desc.mask = Some(mask);
                    desc.transform = at;
                    bare as f32
                }
            };
            at_eye = shade.at_eye;
        }
        // The eye opens in the shade of a cloud, and under a deck of low cloud as in any shade.
        at_eye *= left_by_low_by_day(self.low_over, light.sun_elevation_rad);
        self.sun_at_eye = at_eye as f32;
        let seen = SKY_IN_SHADE + (1.0 - SKY_IN_SHADE) * at_eye;
        light.exposure_ev100 += (EYE_ADAPTS * seen.max(0.01).log2()) as f32;
        light = lit_up(light, self.flash);
        if self.is_deep
            && let LightKind::Directional { illuminance_lux } = &mut desc.kind
        {
            *illuminance_lux = 0.0;
        }
        let sun_lux = match desc.kind {
            LightKind::Directional { illuminance_lux } => illuminance_lux,
            _ => 0.0,
        };
        let (ambient_from, ambient_below, corner_shade) =
            self.around(&light, sun_lux, eye.normalize_or(DVec3::Y));
        let result = match self.sun {
            Some(handle) => ports.render.update_light(handle, desc),
            None => ports.render.spawn_light(desc).map(|handle| {
                self.sun = Some(handle);
            }),
        };
        if let Err(error) = result
            && !self.reported_failure
        {
            self.reported_failure = true;
            ports
                .telemetry
                .log(Severity::Error, "sky", &format!("sun not drawn: {error}"));
        }
        // Next to nothing of the sky's light comes down there.
        let share = if self.is_deep { DEEP_SHARE } else { 1.0 };
        let roofed = if self.is_deep { 0.0 } else { self.roofed };
        ports.render.set_environment(EnvironmentDesc {
            clear_color: light.sky_color.map(|part| part * share),
            ambient_color: light.ambient_color,
            ambient_lux: light.ambient_lux * share * (1.0 + (IN_ROOMS - 1.0) * roofed),
            ambient_from,
            ambient_below,
            corner_shade,
            fog_color: light.haze_color.map(|part| part * share),
            fog_half_distance_m: light.haze_half_distance_m,
            shimmer: self.shimmer,
        });
        light
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    #[test]
    fn noon_is_bright_and_midnight_is_dark_with_one_sun_throughout() {
        let mut ports = ClientPorts::null();
        let eye = Geodetic::from_degrees(34.0, -118.5, 100.0).to_ecef();
        // 20:00 UTC is early afternoon in Los Angeles.
        let mut sky = SkyLayer::new(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), 3_600.0);
        let noon = sky.update(&mut ports, eye, 0.0);
        assert!(noon.sun_lux > 50_000.0, "{}", noon.sun_lux);
        // Twelve seconds at an hour a second is midnight.
        let night = sky.update(&mut ports, eye, 12.0);
        assert!(night.sun_lux < 1.0, "{}", night.sun_lux);
        assert!(night.exposure_ev100 < noon.exposure_ev100);
        assert_eq!(ports.render.stats().lights, 1);
    }

    #[test]
    fn light_comes_from_above_and_rooms_are_dimmer_and_darker_in_their_corners() {
        let time = WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0);
        let eye = Geodetic::from_degrees(34.0, -118.5, 100.0).to_ecef();
        let (light, up) = (sky_light(time, eye), eye.normalize_or(DVec3::Z));
        let mut sky = SkyLayer::new(time, 0.0);
        let (_, _, corners) = sky.around(&light, light.sun_lux, up);
        assert_eq!(corners, 0.0, "no time for shadows, none for corners");
        sky.set_shadows(200.0);
        sky.shadows_to_m = 200.0;
        let (out, _, in_sun) = sky.around(&light, 90_000.0, up);
        let (_, _, in_shade) = sky.around(&light, 0.0, up);
        sky.roofed = 1.0;
        let (inside, below, in_rooms) = sky.around(&light, 90_000.0, up);
        assert!(out.dot(up.as_vec3()) > inside.dot(up.as_vec3()));
        assert!(0.0 < in_sun && in_sun < in_shade && in_shade < in_rooms);
        // No lit ground throws its colour up into a room.
        assert_eq!(below, [1.0; 3]);
        assert!(out.length() < 1.0 && inside.length() < 1.0);
    }

    #[test]
    fn the_sun_casts_shadows_by_day_near_the_ground_when_asked_to() {
        let time = WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0);
        let near = Geodetic::from_degrees(34.0, -118.5, 100.0).to_ecef();
        let high = Geodetic::from_degrees(34.0, -118.5, 20_000.0).to_ecef();
        let mut sky = SkyLayer::new(time, 0.0);
        let noon = sky_light(time, near);
        assert_eq!(sky.shadows_to_m(near, &noon), 0.0);
        sky.set_shadows(200.0);
        assert_eq!(sky.shadows_to_m(near, &noon), 200.0);
        assert_eq!(sky.shadows_to_m(high, &noon), 0.0);
        let night = sky_light(time.plus_seconds(43_200.0), near);
        assert_eq!(sky.shadows_to_m(near, &night), 0.0);
    }

    #[test]
    fn nothing_throws_a_shadow_under_a_closed_deck_and_broken_cloud_lets_the_sun_through() {
        let eye = Geodetic::from_degrees(34.0, -118.5, 5.0).to_ecef();
        let mut sky = SkyLayer::new(WorldTime::from_utc(2024, 6, 10, 20, 0, 0.0), 0.0);
        sky.set_shadows(200.0);
        let clear = sky_light(sky.time(), eye);
        let under = |cloud_cover| {
            under_weather(
                clear,
                &Weather {
                    cloud_cover,
                    ..Weather::fair()
                },
            )
        };
        assert_eq!(sky.shadows_to_m(eye, &under(1.0)), 0.0);
        assert_eq!(sky.shadows_to_m(eye, &under(0.8)), 200.0);
        // It gets no brighter as the clouds close.
        for step in 0..20 {
            let (less, more) = (f64::from(step) / 20.0, f64::from(step + 1) / 20.0);
            let whole = |light: SkyLight| light.sun_lux + light.ambient_lux;
            assert!(whole(under(more)) < whole(under(less)), "{less}");
        }
    }

    #[test]
    fn dust_browns_the_haze_and_hot_ground_makes_the_air_waver_near_it() {
        let eye = Geodetic::from_degrees(34.0, -118.4, 100.0).to_ecef();
        let clear = sky_light(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), eye);
        let gale = Weather {
            gust_m_s: 24.0,
            humidity: 0.2,
            temperature_c: 34.0,
            ..Weather::fair()
        };
        let dusty = under_weather(clear, &gale).haze_color;
        let plain = under_weather(clear, &Weather::fair()).haze_color;
        assert!(dusty[0] - dusty[2] > plain[0] - plain[2] + 0.2);
        let up = eye.normalize_or(DVec3::Y);
        let over = |over_m, coast_m| shimmer(&gale, (over_m, coast_m), 1.0, up, 5_000.0);
        let near = over(2.0, 5_000.0).unwrap();
        assert!(near.wavers > 0.7 && near.mirrors > 0.7);
        assert_eq!(near.seconds, 1_400.0);
        assert_eq!(over(2.0, 100.0).unwrap().mirrors, 0.0);
        assert_eq!(over(300.0, 5_000.0), None);
        assert_eq!(over(2.0, -3_000.0), None);
        assert_eq!(
            shimmer(&Weather::fair(), (2.0, 5_000.0), 1.0, up, 0.0),
            None
        );
    }

    #[test]
    fn a_flash_lights_the_night_and_never_darkens() {
        let eye = Geodetic::from_degrees(34.0, -118.5, 100.0).to_ecef();
        let night = sky_light(WorldTime::from_utc(2024, 9, 4, 8, 0, 0.0), eye);
        let flash = lit_up(night, 1.0);
        assert!(flash.ambient_lux > 1.5 * night.ambient_lux);
        assert!(flash.haze_color[1] > 0.5);
        let noon = sky_light(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), eye);
        for (lit, was) in lit_up(noon, 0.5).haze_color.iter().zip(noon.haze_color) {
            assert!(*lit >= was);
        }
        assert_eq!(lit_up(night, 0.0), night);
    }

    #[test]
    fn the_eye_opens_under_low_cloud_by_day_and_not_by_night() {
        assert!(left_by_low_by_day(1.0, 0.8) < 0.01);
        assert!(left_by_low_by_day(0.5, 0.8) > 0.5);
        for (low, sun_rad) in [(0.0, 0.8), (1.0, -0.3)] {
            assert!((left_by_low_by_day(low, sun_rad) - 1.0).abs() < 1e-9);
        }
    }

    #[test]
    fn cloud_dims_the_sun_and_fog_brings_the_haze_close() {
        let eye = Geodetic::from_degrees(34.0, -118.5, 100.0).to_ecef();
        let clear = sky_light(WorldTime::from_utc(2024, 9, 4, 20, 0, 0.0), eye);
        let fog = Weather {
            kind: ow_weather::WeatherKind::Fog,
            cloud_cover: 1.0,
            visibility_m: 300.0,
            ..Weather::fair()
        };
        let dull = under_weather(clear, &fog);
        assert!(dull.sun_lux < 0.1 * clear.sun_lux);
        assert!(dull.ambient_lux < clear.ambient_lux);
        assert!(dull.exposure_ev100 < clear.exposure_ev100);
        // What reaches the picture is the light times the exposure: under
        // cloud the shade is duller than under a clear sky, not brighter.
        let drawn = |light: &SkyLight| light.ambient_lux * 2.0_f32.powf(-light.exposure_ev100);
        assert!(drawn(&dull) < 0.8 * drawn(&clear));
        assert!(drawn(&dull) > 0.4 * drawn(&clear));
        assert!(dull.haze_half_distance_m.is_some_and(|half| half < 60.0));
        // Cloud thick enough to rain is darker than fog as bright as it.
        let wet = under_weather(
            clear,
            &Weather {
                rain_mm_h: 6.0,
                ..fog
            },
        );
        assert!(drawn(&wet) < 0.8 * drawn(&dull));
        assert!(wet.sky_color[1] < 0.8 * dull.sky_color[1]);
        // A grey sky: the blue no longer stands far above the red.
        let blueness = |c: [f32; 3]| c[2] - c[0];
        assert!(blueness(dull.sky_color) < 0.2 * blueness(clear.sky_color));
        assert_eq!(
            under_weather(
                clear,
                &Weather {
                    visibility_m: 1e9,
                    ..Weather::fair()
                }
            )
            .sun_lux,
            clear.sun_lux
        );
    }
}
