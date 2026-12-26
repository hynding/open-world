//! Rain, drawn as streaks around the camera.
//!
//! A block of air holds a few hundred streaks. Copies of it fill the air
//! around the camera and fall and drift together with the wind; one that
//! leaves at the bottom comes in again at the top, so there is no end to
//! the rain wherever the camera goes. Heavier rain has more blocks in the
//! same air.

use crate::ClientPorts;
use ow_geo::LocalFrame;
use ow_math::{DQuat, DVec3, SeededRng, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MeshData, RenderError, RenderPort,
};
use ow_port_telemetry::Severity;
use ow_weather::Weather;

/// The size of a block of rain across and from top to bottom, in metres.
const BLOCK_M: (f64, f64) = (14.0, 12.0);
/// How many streaks a block holds.
const STREAKS: u32 = 260;
/// How long a streak is, in metres: what a drop falls while an eye takes
/// one look.
const STREAK_M: f32 = 0.55;
/// How wide a streak is drawn, in metres. A drop is a few millimetres; it
/// is drawn wider so that it is not lost between pixels.
const STREAK_WIDE_M: f32 = 0.012;
/// The colour of a streak, as linear red, green, blue and alpha.
const STREAK_COLOR: [f32; 4] = [0.78, 0.82, 0.88, 0.3];
/// How fast rain falls, in metres per second.
const FALL_M_S: f64 = 8.5;
/// The rain, in millimetres an hour, from which each set of blocks is
/// drawn: any rain, moderate rain and heavy rain.
const SETS_FROM_MM_H: [f64; 3] = [0.1, 2.5, 10.0];
/// How many blocks there are each way from the one the camera is in, over
/// the ground, and how many there are one above another.
const AROUND: (i32, i32) = (1, 2);
/// How far the camera may go from where the blocks are measured from
/// before that is moved, in metres.
const REANCHOR_M: f64 = 2_000.0;

/// The rain around the camera.
#[derive(Debug, Default)]
pub struct RainLayer {
    /// The blocks of each set, once made.
    sets: Vec<Vec<InstanceHandle>>,
    /// How many sets are shown.
    shown: usize,
    frame: Option<LocalFrame>,
    /// How far the rain has fallen and drifted, in metres east, up and
    /// south, kept within one block.
    moved_m: DVec3,
    failed: bool,
}

/// How many sets of blocks a rain in millimetres an hour is drawn with.
fn sets_for(rain_mm_h: f64) -> usize {
    SETS_FROM_MM_H
        .iter()
        .filter(|from| rain_mm_h >= **from)
        .count()
}

/// One block of streaks, its middle at the origin.
fn block(seed: u64) -> MeshData {
    let mut rng = SeededRng::new(seed);
    let mut mesh = MeshData::default();
    let (across, tall) = (BLOCK_M.0 as f32, BLOCK_M.1 as f32);
    for _ in 0..STREAKS {
        let x = (rng.next_f64() as f32 - 0.5) * across;
        let y = (rng.next_f64() as f32 - 0.5) * tall;
        let z = (rng.next_f64() as f32 - 0.5) * across;
        // Two flat strips that cross, to be seen from every side.
        for (wide_x, wide_z) in [(STREAK_WIDE_M, 0.0), (0.0, STREAK_WIDE_M)] {
            let first = mesh.positions.len() as u32;
            for (side, up) in [(-0.5, 0.0), (0.5, 0.0), (0.5, 1.0), (-0.5, 1.0)] {
                mesh.positions
                    .push([x + wide_x * side, y + STREAK_M * up, z + wide_z * side]);
                // Lit as the open sky lights level ground, from any side.
                mesh.normals.push([0.0, 1.0, 0.0]);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
        }
    }
    mesh
}

impl RainLayer {
    /// No rain yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Shows the rain of a weather around an eye at `eye`, in Earth-centred
    /// metres, `elapsed_seconds` after the last time. No weather is no rain.
    pub fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        elapsed_seconds: f64,
        weather: Option<&Weather>,
    ) {
        if self.failed {
            return;
        }
        let wanted = weather.map_or(0, |weather| sets_for(weather.rain_mm_h));
        if wanted == 0 && self.shown == 0 {
            return;
        }
        if let Err(error) = self.draw(ports.render.as_mut(), eye, elapsed_seconds, wanted, weather)
        {
            self.failed = true;
            ports
                .telemetry
                .log(Severity::Error, "sky", &format!("rain not drawn: {error}"));
        }
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        elapsed_seconds: f64,
        wanted: usize,
        weather: Option<&Weather>,
    ) -> Result<(), RenderError> {
        while self.sets.len() < wanted {
            let mesh = render.create_mesh(block(self.sets.len() as u64 + 1))?;
            let material = render.create_material(MaterialDesc {
                base_color: STREAK_COLOR,
                roughness: 1.0,
                double_sided: true,
                alpha_blend: true,
                ..MaterialDesc::default()
            })?;
            let mut blocks = Vec::new();
            for _ in 0..(2 * AROUND.0 + 1).pow(2) * AROUND.1 {
                blocks.push(render.spawn_instance(InstanceDesc {
                    casts_shadows: false,
                    visible: false,
                    ..InstanceDesc::new(mesh, material, Transform::from_translation(eye))
                })?);
            }
            self.sets.push(blocks);
        }
        if wanted != self.shown {
            for (set, blocks) in self.sets.iter().enumerate() {
                if (set < wanted) != (set < self.shown) {
                    for block in blocks {
                        render.set_instance_visible(*block, set < wanted)?;
                    }
                }
            }
            self.shown = wanted;
        }
        let (east_m_s, north_m_s) = weather.map_or((0.0, 0.0), |weather| {
            (weather.wind_east_m_s, weather.wind_north_m_s)
        });
        let frame = match self.frame {
            Some(frame) if frame.to_local(eye).length() < REANCHOR_M => frame,
            _ => LocalFrame::at_ecef(eye),
        };
        self.frame = Some(frame);
        let size = DVec3::new(BLOCK_M.0, BLOCK_M.1, BLOCK_M.0);
        let velocity = DVec3::new(east_m_s, -FALL_M_S, -north_m_s);
        let moved = self.moved_m + velocity * elapsed_seconds.clamp(0.0, 1.0);
        self.moved_m = DVec3::new(
            moved.x.rem_euclid(size.x),
            moved.y.rem_euclid(size.y),
            moved.z.rem_euclid(size.z),
        );
        // Streaks lie along the way the drops go.
        let lean = DQuat::from_rotation_x(-(north_m_s / FALL_M_S).atan())
            * DQuat::from_rotation_z(-(east_m_s / FALL_M_S).atan());
        let turned = (frame.orientation() * lean).as_quat();
        let at = frame.to_local(eye);
        let nearest = |eye: f64, moved: f64, size: f64| ((eye - moved) / size).round();
        let middle = DVec3::new(
            nearest(at.x, self.moved_m.x, size.x),
            nearest(at.y, self.moved_m.y, size.y),
            nearest(at.z, self.moved_m.z, size.z),
        );
        for blocks in self.sets.iter().take(wanted) {
            let mut blocks = blocks.iter();
            for up in 0..AROUND.1 {
                for x in -AROUND.0..=AROUND.0 {
                    for z in -AROUND.0..=AROUND.0 {
                        let Some(block) = blocks.next() else {
                            continue;
                        };
                        let cell = middle + DVec3::new(f64::from(x), f64::from(up), f64::from(z));
                        let place = DVec3::new(cell.x * size.x, cell.y * size.y, cell.z * size.z)
                            + self.moved_m;
                        render.set_instance_transform(
                            *block,
                            Transform::from_translation(frame.to_world(place))
                                .with_rotation(turned),
                        )?;
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_geo::Geodetic;

    fn raining(rain_mm_h: f64) -> Weather {
        Weather {
            rain_mm_h,
            wind_east_m_s: 5.0,
            ..Weather::fair()
        }
    }

    #[test]
    fn heavier_rain_is_drawn_with_more_and_dry_weather_with_none() {
        let mut ports = ClientPorts::null();
        let mut rain = RainLayer::new();
        let eye = Geodetic::from_degrees(34.0, -118.5, 30.0).to_ecef();
        rain.update(&mut ports, eye, 0.1, Some(&Weather::fair()));
        assert_eq!(ports.render.stats().instances, 0);
        let mut seen = Vec::new();
        for rate in [0.5, 5.0, 25.0, 0.0] {
            rain.update(&mut ports, eye, 0.1, Some(&raining(rate)));
            seen.push(rain.shown);
        }
        assert_eq!(seen, [1, 2, 3, 0]);
    }

    #[test]
    fn the_blocks_stay_around_a_camera_that_moves() {
        let mut rain = RainLayer::new();
        let mut ports = ClientPorts::null();
        for step in 0..400 {
            // 30 m a tenth of a second, past the place it is measured from.
            let away = f64::from(step) * 30.0;
            let start = LocalFrame::at(Geodetic::from_degrees(34.0, -118.5, 30.0));
            let eye = start.to_world(DVec3::new(away, 0.0, 0.0));
            rain.update(&mut ports, eye, 0.1, Some(&raining(5.0)));
            let frame = rain.frame.unwrap();
            assert!(frame.to_local(eye).length() < REANCHOR_M);
            assert!((0.0..BLOCK_M.1).contains(&rain.moved_m.y));
        }
        assert!(!rain.failed);
    }

    #[test]
    fn a_block_is_a_sound_mesh() {
        let mesh = block(1);
        assert!(mesh.validate().is_ok());
        assert_eq!(mesh.triangle_count(), STREAKS as usize * 4);
    }
}
