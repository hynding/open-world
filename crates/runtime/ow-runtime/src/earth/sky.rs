//! The sun and sky for the camera's place and moment.

use crate::ClientPorts;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_render::{EnvironmentDesc, LightDesc, LightHandle, LightKind};
use ow_port_telemetry::Severity;
use ow_sky::{SkyLight, WorldTime, sky_light};

/// How far along the sun's rays the light's target is placed, in metres.
/// Only the direction matters for a sun; this just keeps the sum exact.
const AIM_DISTANCE_M: f64 = 1_000.0;

/// Keeps the renderer's sun, ambient light, background and haze in step
/// with a moment in time and the camera's position.
#[derive(Debug)]
pub struct SkyLayer {
    time: WorldTime,
    seconds_per_second: f64,
    sun: Option<LightHandle>,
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
            sun: None,
            reported_failure: false,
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
        let light = sky_light(self.time, eye);
        // A light shines along its local -Z, so it looks away from the sun.
        let rays = light.sun_direction * -1.0;
        let up = rays.any_orthonormal().as_vec3();
        let desc = LightDesc {
            kind: LightKind::Directional {
                illuminance_lux: light.sun_lux,
            },
            color: light.sun_color,
            transform: Transform::from_translation(eye).looking_at(
                eye + rays * AIM_DISTANCE_M,
                if up.is_finite() { up } else { Vec3::Y },
            ),
            casts_shadows: false,
        };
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
        ports.render.set_environment(EnvironmentDesc {
            clear_color: light.sky_color,
            ambient_color: light.ambient_color,
            ambient_lux: light.ambient_lux,
            fog_color: light.haze_color,
            fog_half_distance_m: light.haze_half_distance_m,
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
}
