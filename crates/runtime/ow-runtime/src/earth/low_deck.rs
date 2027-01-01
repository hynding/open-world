//! Low cloud off the sea, drawn as a deck that can be climbed out of.
//!
//! From above it is a white sea with hills standing out of it, from below a flat grey
//! ceiling. It ends where the weather says that its edge is, and it is made of a few thin
//! sheets, so that a hillside goes into it little by little.

use super::clouds::{noise, noise_at};
use crate::ClientPorts;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderError,
    RenderPort,
};
use ow_port_telemetry::Severity;
use ow_sky::SkyLight;
use ow_weather::{Coast, LowCloud, Weather};
use std::f64::consts::TAU;

/// How many corners each ring of a sheet has.
const CORNERS: usize = 112;
/// How far the first and the last ring are from the middle, in metres, and how many there are.
const RINGS_M: (f64, f64) = (60.0, 45_000.0);
const RINGS: usize = 60;
/// From what share of the way out it thins, until it is gone at the last ring.
const THINS_FROM: f64 = 0.55;
/// How high the swells and the billows of the top stand from trough to crest, in metres, and
/// how many times as close together as the clouds of a fair day they are.
const BILLOWS: [(f64, f64); 2] = [(70.0, 0.55), (85.0, 2.7)];
/// The two together.
const BILLOWS_M: f64 = 155.0;
/// How far under the top each sheet lies, in metres, and how much it hides, 0 to 1.
const SHEETS: [(f64, f32); 4] = [(0.0, 0.42), (14.0, 0.55), (30.0, 0.7), (52.0, 0.92)];
/// The same for the underside: one sheet, and nothing where it lies on the ground.
const CEILING: f32 = 0.96;
const CEILING_FROM_M: f64 = 25.0;
/// How far the eye, the wind and the edge go, in metres, and how far
/// the sun turns, in radians, before the sheets are made anew.
const MOVES_M: f64 = 400.0;
const EDGE_STEP_M: f64 = 200.0;
const SUN_TURNS_RAD: f64 = 0.035;
/// How many times as steep as they are the billows are lit: the shade within real ones, which
/// a smooth sheet has not, makes them stand out as much.
const STEEPER: f64 = 3.0;
/// How much of the light of a sheet in sun comes from the sun, and not the sky.
const FROM_SUN: f64 = 0.62;
/// How bright it is in full sun and in the shade of its own billows next to the haze at the
/// horizon.
const BRIGHTER: f32 = 1.45;
/// How dark the underside is next to the same.
const UNDERSIDE: f32 = 0.82;
/// Light does not shine off it.
const ROUGH: f32 = 1.0;
/// How many steps of colour it is drawn in.
const TINT_STEPS: f32 = 48.0;
/// The height of the eye above which it is not drawn, in metres.
const SEEN_BELOW_M: f64 = 25_000.0;
/// The radius of the Earth, near enough to bend the sheets by, in metres.
const EARTH_M: f64 = 6_371_000.0;
/// How much faster the wind is up there than near the ground.
const WIND_ALOFT: f64 = 1.3;

/// What the sheets were made for.
#[derive(Debug, Clone, Copy)]
struct MadeFor {
    /// The middle, in metres east and south in the frame.
    middle_m: (f64, f64),
    moved_m: (f64, f64),
    deck: LowCloud,
    sun: DVec3,
    from_above: bool,
}

/// The deck of low cloud round the eye.
#[derive(Debug)]
pub(super) struct LowDeck {
    noise: Vec<f32>,
    /// Where the land below ends.
    coast: Coast,
    frame: Option<LocalFrame>,
    made: Option<MadeFor>,
    mesh: Option<MeshHandle>,
    /// The colour it is drawn in.
    tint: [i32; 3],
    sheets: Vec<(MaterialHandle, InstanceHandle)>,
    /// How far the wind has moved the billows, in metres east and south.
    moved_m: (f64, f64),
    failed: bool,
}

/// The colour in this light, linear as on screen.
fn tint(light: &SkyLight, from_above: bool) -> [f32; 3] {
    let haze = light.haze_color;
    if !from_above {
        return haze.map(|channel| (channel * UNDERSIDE).clamp(0.0, 1.0));
    }
    let level = haze[0].max(haze[1]).max(haze[2]) * BRIGHTER;
    std::array::from_fn(|channel| {
        let sunlit = level * (0.45 + 0.55 * light.sun_color[channel]);
        (sunlit * 0.8 + haze[channel] * 0.2).clamp(0.0, 1.0)
    })
}

impl LowDeck {
    /// None yet, off a coast.
    pub(super) fn off(coast: Coast) -> Self {
        Self {
            noise: Vec::new(),
            coast,
            frame: None,
            made: None,
            mesh: None,
            tint: [0; 3],
            sheets: Vec::new(),
            moved_m: (0.0, 0.0),
            failed: false,
        }
    }

    /// How far a place is from the sea, in metres; less than 0 is over it.
    pub(super) fn coast_m(&self, eye: DVec3) -> f64 {
        let place = Geodetic::from_ecef(eye);
        self.coast.inland_m(place.latitude_rad, place.longitude_rad)
    }

    /// Whether any of it is drawn.
    pub(super) fn is_drawn(&self) -> bool {
        !self.sheets.is_empty()
    }

    /// Shows the low cloud of a weather round an eye at `eye`, in Earth-centred metres,
    /// `elapsed_seconds` after the last time. No weather has none.
    pub(super) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        elapsed_seconds: f64,
        weather: Option<&Weather>,
        light: &SkyLight,
    ) {
        if self.failed {
            return;
        }
        if let Err(error) = self.draw(ports.render.as_mut(), eye, elapsed_seconds, weather, light) {
            self.failed = true;
            ports.telemetry.log(
                Severity::Error,
                "sky",
                &format!("low cloud not drawn: {error}"),
            );
        }
    }

    fn take_down(&mut self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        for (material, sheet) in self.sheets.drain(..) {
            render.despawn_instance(sheet)?;
            render.destroy_material(material)?;
        }
        Ok(())
    }

    fn clear(&mut self, render: &mut dyn RenderPort) -> Result<(), RenderError> {
        self.take_down(render)?;
        if let Some(mesh) = self.mesh.take() {
            render.destroy_mesh(mesh)?;
        }
        self.made = None;
        Ok(())
    }

    /// How high a billow stands over the mean of the top, in metres, at a place in metres east
    /// and south in the frame.
    fn billow_m(&self, east_m: f64, south_m: f64) -> f64 {
        BILLOWS
            .into_iter()
            .map(|(tall_m, closer)| {
                let value = noise_at(
                    &self.noise,
                    (east_m - self.moved_m.0) * closer,
                    (south_m - self.moved_m.1) * closer,
                );
                (f64::from(value) - 0.5) * tall_m
            })
            .sum()
    }

    /// One sheet, its middle at the origin.
    fn sheet(&self, frame: &LocalFrame, made: &MadeFor) -> MeshData {
        let mut mesh = MeshData::default();
        let (east, south) = made.middle_m;
        let grows = (RINGS_M.1 / RINGS_M.0).powf(1.0 / (RINGS - 1) as f64);
        let sun = made.sun;
        let mut radius_m = 0.0;
        for ring in 0..=RINGS {
            for corner in 0..CORNERS {
                let (sin, cos) = (corner as f64 / CORNERS as f64 * TAU).sin_cos();
                let (x, z) = (radius_m * cos, radius_m * sin);
                let from_frame = (east + x).powi(2) + (south + z).powi(2);
                let drop_m = from_frame / (2.0 * EARTH_M);
                // Far off no more is made out of the billows than the rings can show.
                let step_m = (radius_m * (grows - 1.0)).max(40.0);
                let flat = (-step_m / 900.0).exp();
                let at = |x: f64, z: f64| {
                    if made.from_above {
                        self.billow_m(east + x, south + z) * flat
                    } else {
                        0.0
                    }
                };
                let height = at(x, z);
                let slope = DVec3::new(
                    at(x - step_m, z) - at(x + step_m, z),
                    2.0 * step_m / STEEPER,
                    at(x, z - step_m) - at(x, z + step_m),
                )
                .normalize_or(DVec3::Y);
                let lit = if made.from_above {
                    // Against how level cloud is lit, so that the light on all of it is as bright.
                    let level = sun.y.max(0.15);
                    let sunny = (slope.dot(sun).max(0.0) / level).min(1.35);
                    let crest = height / BILLOWS_M * 0.35;
                    ((1.0 - FROM_SUN) + FROM_SUN * sunny + crest).clamp(0.3, 1.2) * 0.84
                } else {
                    let value = f64::from(noise_at(
                        &self.noise,
                        east + x - self.moved_m.0,
                        south + z - self.moved_m.1,
                    ));
                    0.9 + (value - 0.5) * 0.28
                };
                let world =
                    Geodetic::from_ecef(frame.to_world(DVec3::new(east + x, 0.0, south + z)));
                let coast_m = self.coast.inland_m(world.latitude_rad, world.longitude_rad);
                let share = radius_m / RINGS_M.1;
                let thin = 1.0 - ((share - THINS_FROM) / (1.0 - THINS_FROM)).clamp(0.0, 1.0);
                let covers = made.deck.cover(coast_m) * thin;
                // It breaks up into patches toward its edge.
                let patch = 0.5 + height / BILLOWS_M;
                let covers = if covers >= 1.0 {
                    1.0
                } else {
                    ((covers * 1.6 - 0.6 * (1.0 - patch)).clamp(0.0, 1.0)) * covers.sqrt()
                };
                let shade = lit.clamp(0.0, 1.0) as f32;
                mesh.positions
                    .push([x as f32, (height - drop_m) as f32, z as f32]);
                mesh.normals.push([0.0, 1.0, 0.0]);
                mesh.colors.push([shade, shade, shade, covers as f32]);
            }
            radius_m = if ring == 0 {
                RINGS_M.0
            } else {
                radius_m * grows
            };
        }
        for ring in 0..RINGS as u32 {
            let across = CORNERS as u32;
            for corner in 0..across {
                let next = (corner + 1) % across;
                let (a, b) = (ring * across + corner, ring * across + next);
                let (c, d) = (a + across, b + across);
                mesh.indices.extend([a, d, c, a, b, d]);
            }
        }
        mesh
    }

    fn draw(
        &mut self,
        render: &mut dyn RenderPort,
        eye: DVec3,
        elapsed_seconds: f64,
        weather: Option<&Weather>,
        light: &SkyLight,
    ) -> Result<(), RenderError> {
        let place = Geodetic::from_ecef(eye);
        let Some(weather) =
            weather.filter(|weather| weather.low_cloud.is_there() && place.height_m < SEEN_BELOW_M)
        else {
            return self.clear(render);
        };
        let deck = weather.low_cloud;
        let from_above = place.height_m > (deck.base_m + deck.top_m) / 2.0;
        if !from_above && deck.base_m < CEILING_FROM_M {
            // Whoever is in fog sees nothing of its shape.
            return self.clear(render);
        }
        if self.noise.is_empty() {
            self.noise = noise();
        }
        let frame = match self.frame {
            Some(frame) if frame.to_local(eye).length() < RINGS_M.1 => frame,
            _ => {
                self.made = None;
                LocalFrame::at(Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0))
            }
        };
        self.frame = Some(frame);
        let seconds = elapsed_seconds.clamp(0.0, 1.0) * WIND_ALOFT;
        self.moved_m.0 += weather.wind_east_m_s * seconds;
        self.moved_m.1 -= weather.wind_north_m_s * seconds;
        let at = frame.to_local(eye);
        let sun = frame.direction_to_local(light.sun_direction);
        let far = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs().max((a.1 - b.1).abs()) > MOVES_M;
        let stays = self.made.is_some_and(|made| {
            made.from_above == from_above
                && !far(made.middle_m, (at.x, at.z))
                && !far(made.moved_m, self.moved_m)
                && (made.deck.reach_m - deck.reach_m).abs() < EDGE_STEP_M
                && (!from_above || made.sun.distance(sun) < SUN_TURNS_RAD)
        });
        if !stays {
            self.clear(render)?;
            let made = MadeFor {
                middle_m: (at.x, at.z),
                moved_m: self.moved_m,
                deck,
                sun,
                from_above,
            };
            let sheet = self.sheet(&frame, &made);
            self.mesh = Some(render.create_mesh(sheet)?);
            self.made = Some(made);
        }
        let Some((made, mesh)) = self.made.zip(self.mesh) else {
            return Ok(());
        };
        let color = tint(light, from_above);
        let key = color.map(|channel| (channel * TINT_STEPS).round() as i32);
        let places: Vec<(f64, f32)> = if from_above {
            SHEETS
                .iter()
                .map(|(under_m, hides)| (deck.top_m - under_m, *hides))
                .collect()
        } else {
            vec![(deck.base_m, CEILING)]
        };
        // The billows go with the wind until the sheets are made anew.
        let blown = (
            self.moved_m.0 - made.moved_m.0,
            self.moved_m.1 - made.moved_m.1,
        );
        let transform = |height_m: f64| {
            Transform::from_translation(frame.to_world(DVec3::new(
                made.middle_m.0 + blown.0,
                height_m,
                made.middle_m.1 + blown.1,
            )))
            .with_rotation(frame.orientation().as_quat())
        };
        let look = |hides: f32| [color[0], color[1], color[2], hides];
        if self.sheets.len() == places.len() {
            for ((material, sheet), (height_m, hides)) in self.sheets.iter().zip(&places) {
                render.set_instance_transform(*sheet, transform(*height_m))?;
                if self.tint != key {
                    render.set_material_look(*material, look(*hides), ROUGH)?;
                }
            }
            self.tint = key;
            return Ok(());
        }
        self.take_down(render)?;
        self.tint = key;
        for (height_m, hides) in &places {
            let material = render.create_material(MaterialDesc {
                base_color: look(*hides),
                roughness: ROUGH,
                unlit: true,
                double_sided: true,
                alpha_blend: true,
                ..MaterialDesc::default()
            })?;
            let sheet = render.spawn_instance(InstanceDesc {
                casts_shadows: false,
                ..InstanceDesc::new(mesh, material, transform(*height_m))
            })?;
            self.sheets.push((material, sheet));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_sky::{WorldTime, sky_light};

    fn weather() -> Weather {
        Weather {
            low_cloud: LowCloud {
                reach_m: 6_000.0,
                base_m: 150.0,
                top_m: 330.0,
            },
            ..Weather::fair()
        }
    }

    #[test]
    fn it_is_a_ceiling_from_below_and_a_sea_from_above_and_goes_with_the_weather() {
        let mut ports = ClientPorts::null();
        let mut deck = LowDeck::off(Coast::sample());
        let time = WorldTime::from_utc(2024, 6, 9, 17, 0, 0.0);
        for (height_m, sheets) in [(5.0, 1), (500.0, SHEETS.len()), (5.0, 1), (40_000.0, 0)] {
            let eye = Geodetic::from_degrees(34.03, -118.53, height_m).to_ecef();
            let light = sky_light(time, eye);
            for _ in 0..3 {
                deck.update(&mut ports, eye, 0.1, Some(&weather()), &light);
            }
            assert_eq!(ports.render.stats().instances, sheets, "{height_m}");
            assert_eq!(deck.is_drawn(), sheets > 0);
        }
        let eye = Geodetic::from_degrees(34.03, -118.53, 5.0).to_ecef();
        let light = sky_light(time, eye);
        deck.update(&mut ports, eye, 0.1, Some(&weather()), &light);
        deck.update(&mut ports, eye, 0.1, Some(&Weather::fair()), &light);
        assert_eq!(ports.render.stats().instances, 0);
        assert!(!deck.failed);
    }

    #[test]
    fn a_sheet_is_sound_and_ends_inland() {
        let deck = LowDeck {
            noise: noise(),
            ..LowDeck::off(Coast::sample())
        };
        let frame = LocalFrame::at(Geodetic::from_degrees(34.03, -118.53, 0.0));
        let made = MadeFor {
            middle_m: (0.0, 0.0),
            moved_m: (0.0, 0.0),
            deck: weather().low_cloud,
            sun: DVec3::new(0.5, 0.7, 0.5).normalize_or(DVec3::Y),
            from_above: true,
        };
        let sheet = deck.sheet(&frame, &made);
        assert!(sheet.validate().is_ok());
        let covers = |wanted: &dyn Fn(&[f32; 3]) -> bool| {
            let there: Vec<f32> = sheet
                .positions
                .iter()
                .zip(&sheet.colors)
                .filter(|(position, _)| wanted(position))
                .map(|(_, color)| color[3])
                .collect();
            there.iter().sum::<f32>() / there.len().max(1) as f32
        };
        // North is toward -Z: the hills and the valley behind them.
        assert!(covers(&|at| at[2] > 1_000.0 && at[2] < 8_000.0) > 0.9);
        assert!(covers(&|at| at[2] < -12_000.0 && at[0].abs() < 8_000.0) < 0.1);
    }
}
