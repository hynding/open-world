//! Flags on the poles of landmarks, which fly in the wind.
//!
//! In still air a flag hangs in folds from its pole. As the wind rises it lifts, and
//! waves run along it from the pole to its free end. The flags of the lifeguards are
//! green, yellow or red by how high the surf is.

use crate::{ClientPorts, Flag, FlagKind, PlacedLandmark};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, SeededRng, Transform, Vec3};
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle, RenderPort,
};

/// How far off flags are drawn, in metres.
const SHOWN_WITHIN_M: f64 = 420.0;
/// From how far off a flag is made of fewer pieces, in metres.
const FINE_WITHIN_M: f64 = 90.0;
/// How many pieces a flag has along it, near and further off.
const PIECES: (usize, usize) = (14, 6);
/// The wind that holds a flag halfway up, in metres per second.
const HALF_UP_M_S: f32 = 3.2;
/// How far to the side the cloth swings, as the tangent of the angle: hanging in folds,
/// and flying.
const FOLDS: f32 = 1.1;
const FLUTTERS: f32 = 0.42;
/// How long a wave along the cloth is, as a share of its length, and how fast it runs, as
/// a share of the wind.
const WAVE_SHARE: f32 = 0.62;
const WAVE_PACE: f32 = 0.55;
/// How much the wind comes and goes, as a share, and how long a gust lasts, in seconds.
const GUSTS: f32 = 0.35;
const GUST_S: f32 = 4.3;
/// How high waves are from which lifeguards fly yellow and red, in metres.
const YELLOW_FROM_M: f32 = 0.9;
const RED_FROM_M: f32 = 1.8;
/// Lifeguards take their flags in when the sun is lower than this, in radians.
const TAKEN_IN_BELOW_RAD: f32 = -0.02;
/// How rough cloth is.
const ROUGHNESS: f32 = 0.85;
/// The colours of the cloth, as linear red, green and blue.
const GREEN: [f32; 3] = [0.02, 0.3, 0.07];
const YELLOW: [f32; 3] = [0.8, 0.52, 0.02];
const RED: [f32; 3] = [0.55, 0.02, 0.025];
const WHITE: [f32; 3] = [0.8, 0.8, 0.78];
const OLD_GLORY_RED: [f32; 3] = [0.45, 0.008, 0.035];
const OLD_GLORY_BLUE: [f32; 3] = [0.012, 0.02, 0.12];
/// The stripes of the country's flag.
const STRIPES: usize = 13;
/// How many of them the blue field is high, and how long it is as a share of the flag.
const FIELD: (usize, f32) = (7, 0.4);

/// The wind and the sea that the flags show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Air {
    /// How the wind blows some ten metres up, in metres per second east and north.
    pub wind_m_s: (f64, f64),
    /// How high the waves are, in metres.
    pub waves_m: f32,
    /// How high the sun is over the horizon, in radians.
    pub sun_rad: f32,
    /// The time, in seconds.
    pub seconds: f64,
}

/// The flags near the eye.
#[derive(Debug, Default)]
pub(crate) struct FlagLayer {
    cloth: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    flying: usize,
}

/// How many rows of colour a flag has, from the top.
fn rows(kind: FlagKind) -> usize {
    match kind {
        FlagKind::Surf => 4,
        FlagKind::Country => STRIPES,
    }
}

/// The colour of a flag in a row from the top and `along` it, 0 at the pole to 1.
fn color(kind: FlagKind, row: usize, along: f32, waves_m: f32) -> [f32; 3] {
    match kind {
        FlagKind::Surf if waves_m >= RED_FROM_M => RED,
        FlagKind::Surf if waves_m >= YELLOW_FROM_M => YELLOW,
        FlagKind::Surf => GREEN,
        FlagKind::Country if row < FIELD.0 && along < FIELD.1 => OLD_GLORY_BLUE,
        FlagKind::Country if row.is_multiple_of(2) => OLD_GLORY_RED,
        FlagKind::Country => WHITE,
    }
}

/// How the top edge of a flag runs from its pole: places in metres, with Y up, in a wind
/// that blows along the ground at `wind`, in metres per second. The cloth keeps its length.
fn edge(long_m: f32, wind: Vec3, seconds: f32, seed: f32, pieces: usize) -> Vec<Vec3> {
    let gust = 1.0 + GUSTS * (seconds / GUST_S + seed).sin() * (seconds / GUST_S * 2.7).cos();
    let speed_m_s = wind.length() * gust;
    let toward = wind.normalize_or(Vec3::X);
    let aside = Vec3::new(-toward.z, 0.0, toward.x);
    // Weight against drag, which goes with the square of the wind.
    let lift = (speed_m_s / HALF_UP_M_S).powi(2);
    let step_m = long_m / pieces.max(1) as f32;
    let mut at = Vec3::ZERO;
    let mut places = vec![at];
    for piece in 0..pieces {
        let along = (piece as f32 + 0.5) / pieces.max(1) as f32;
        let runs = along / WAVE_SHARE
            - seconds * speed_m_s * WAVE_PACE / (long_m.max(0.1) * WAVE_SHARE) / 3.0
            + seed;
        let wave = (runs * std::f32::consts::TAU).sin();
        let flying = lift / (1.0 + lift);
        let swings =
            wave * (FOLDS * (1.0 - flying) * 0.5 + FLUTTERS * flying * (0.25 + 0.75 * along));
        // The free end drops the most.
        let falls = (1.0 / lift.max(1e-3)).min(12.0) * (0.55 + 0.6 * along);
        let way = (toward + aside * swings - Vec3::Y * falls).normalize_or(toward);
        at += way * step_m;
        places.push(at);
    }
    places
}

/// Adds one flag that hangs from `top`, in metres, to a mesh.
fn push_flag(mesh: &mut MeshData, top: Vec3, flag: &Flag, air: (Vec3, f32, f32), pieces: usize) {
    let (wind, seconds, waves_m) = air;
    // Flags beside each other do not wave together.
    let seed = SeededRng::new(u64::from((top.x + top.z * 3.0).to_bits())).next_f64() as f32 * 6.3;
    let edge = edge(flag.long_m, wind, seconds, seed, pieces);
    let rows = rows(flag.kind);
    for (piece, pair) in edge.windows(2).enumerate() {
        let (Some(from), Some(to)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        // Cloth that hangs is gathered at the pole, and its rows lie closer.
        let level = |at: &Vec3| (at.x.hypot(at.z) / at.length().max(1e-3)).max(0.35);
        let deep = |at: &Vec3| flag.high_m * if at.length() < 1e-3 { 1.0 } else { level(at) };
        let along = (piece as f32 + 0.5) / pieces.max(1) as f32;
        let normal = (*to - *from).cross(Vec3::Y).normalize_or(Vec3::Z);
        for row in 0..rows {
            let share = |row: usize| row as f32 / rows as f32;
            let down = |at: &Vec3, row: usize| top + *at - Vec3::Y * (deep(at) * share(row));
            let [red, green, blue] = color(flag.kind, row, along, waves_m);
            let base = mesh.positions.len() as u32;
            for corner in [
                down(from, row + 1),
                down(to, row + 1),
                down(to, row),
                down(from, row),
            ] {
                mesh.positions.push(corner.to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push([red, green, blue, 1.0]);
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
        }
    }
}

impl FlagLayer {
    /// How many flags are drawn.
    pub(crate) fn count(&self) -> usize {
        self.flying
    }

    /// Draws the flags of the landmarks near the eye as they are at a moment.
    pub(crate) fn update<'a>(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        landmarks: impl Iterator<Item = &'a PlacedLandmark>,
        air: &Air,
    ) {
        let render = ports.render.as_mut();
        let frame = LocalFrame::at(Geodetic::from_ecef(eye));
        let wind = Vec3::new(air.wind_m_s.0 as f32, 0.0, -air.wind_m_s.1 as f32);
        // Whole turns of the slowest wave go by, so that the time stays exact enough.
        let seconds = air.seconds.rem_euclid(3600.0) as f32;
        let mut mesh = MeshData::default();
        let mut flying = 0;
        for landmark in landmarks.filter(|landmark| !landmark.model.flags.is_empty()) {
            if landmark.foot.to_ecef().distance(eye) > SHOWN_WITHIN_M {
                continue;
            }
            for flag in &landmark.model.flags {
                if flag.kind == FlagKind::Surf && air.sun_rad < TAKEN_IN_BELOW_RAD {
                    continue;
                }
                let top = landmark.place(flag.at, Quat::IDENTITY).translation;
                let pieces = if top.distance(eye) < FINE_WITHIN_M {
                    PIECES.0
                } else {
                    PIECES.1
                };
                let top = frame.to_local(top).as_vec3();
                push_flag(&mut mesh, top, flag, (wind, seconds, air.waves_m), pieces);
                flying += 1;
            }
        }
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        self.flying = flying;
        if flying > 0 {
            self.drawn = self.show(render, mesh, &frame);
        }
    }

    fn show(
        &mut self,
        render: &mut dyn RenderPort,
        mesh: MeshData,
        frame: &LocalFrame,
    ) -> Option<(MeshHandle, InstanceHandle)> {
        let cloth = match self.cloth {
            Some(cloth) => cloth,
            None => *self.cloth.insert(
                render
                    .create_material(MaterialDesc {
                        roughness: ROUGHNESS,
                        double_sided: true,
                        ..MaterialDesc::default()
                    })
                    .ok()?,
            ),
        };
        let mesh = render.create_mesh(mesh).ok()?;
        let at =
            Transform::from_translation(frame.origin).with_rotation(frame.orientation().as_quat());
        match render.spawn_instance(InstanceDesc::new(mesh, cloth, at)) {
            Ok(instance) => Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flag_hangs_in_still_air_and_flies_out_in_a_wind() {
        let end = |wind_m_s: f32| {
            let places = edge(1.5, Vec3::X * wind_m_s, 12.0, 0.4, 14);
            *places.last().unwrap()
        };
        let still = end(0.0);
        assert!(still.y < -1.2 && still.x.abs() < 0.5, "{still:?}");
        let breeze = end(4.0);
        assert!(breeze.x > 0.6 && breeze.y < -0.3, "{breeze:?}");
        let gale = end(16.0);
        assert!(gale.x > 1.25 && gale.y > -0.3, "{gale:?}");
        // It is cloth: no longer in a gale than on the ground.
        for wind_m_s in [0.0, 4.0, 16.0] {
            let places = edge(1.5, Vec3::X * wind_m_s, 3.0, 0.1, 14);
            let long: f32 = places
                .windows(2)
                .map(|pair| (pair[1] - pair[0]).length())
                .sum();
            assert!((long - 1.5).abs() < 0.01, "{long}");
        }
    }

    #[test]
    fn the_colour_of_a_lifeguards_flag_goes_with_the_surf() {
        let at = |waves_m| color(FlagKind::Surf, 0, 0.5, waves_m);
        assert_eq!((at(0.4), at(1.2), at(2.5)), (GREEN, YELLOW, RED));
        assert_eq!(color(FlagKind::Country, 0, 0.1, 0.0), OLD_GLORY_BLUE);
        assert_eq!(color(FlagKind::Country, 0, 0.9, 0.0), OLD_GLORY_RED);
        assert_eq!(color(FlagKind::Country, 1, 0.9, 0.0), WHITE);
    }
}
