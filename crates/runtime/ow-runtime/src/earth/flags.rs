//! Flags on the poles of landmarks and in front of schools, post offices and the like, which
//! fly in the wind.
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
pub(crate) const SHOWN_WITHIN_M: f64 = 420.0;
/// From how far off a flag is made of fewer pieces, in metres.
const FINE_WITHIN_M: f64 = 90.0;
/// How many pieces a flag has along it, near and further off, and how many the bear needs near.
const PIECES: (usize, usize) = (20, 6);
const BEAR_PIECES: usize = 30;
/// From how near the stars of the country's flag are told apart, in metres.
const STARS_WITHIN_M: f64 = 60.0;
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
/// The rows of its stars, how large one is from its middle and how far off the cloth it is
/// drawn, in metres.
const STAR_ROWS: usize = 9;
const STAR_M: f32 = 0.045;
const STAR_OFF_M: f32 = 0.012;
const BEAR_BROWN: [f32; 3] = [0.14, 0.06, 0.025];
const BEAR_GRASS: [f32; 3] = [0.05, 0.2, 0.05];
/// California's flag from the top: `*` the star, `b` the bear, `g` the grass it walks on and
/// `r` the stripe.
const STATE: [&str; 18] = [
    "..............................",
    "..*...........................",
    ".***..........................",
    "..*...........................",
    ".*.*..........................",
    "...........bbbbb..............",
    "........bbbbbbbbbbbb..........",
    "....bbbbbbbbbbbbbbbbbb........",
    "...bbbbbbbbbbbbbbbbbbbb.......",
    "....bb.bbbbbbbbbbbbbbbb.......",
    "........bbbbbb..bbbbbbb.......",
    "........bbb.bb...bb.bbb.......",
    ".......bbb..bbb..bb..bbb......",
    ".....gggggggggggggggggggg.....",
    "..............................",
    "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
    "rrrrrrrrrrrrrrrrrrrrrrrrrrrrrr",
];
/// The two flags of a flagpole: how far under its top each is held, how long and how high it is,
/// in metres.
const COUNTRY_M: (f32, f32, f32) = (0.15, 2.4, 1.35);
const STATE_M: (f32, f32, f32) = (1.62, 1.8, 1.2);
/// How far from the middle of a flagpole its flags begin, in metres.
const FROM_POLE_M: f32 = 0.05;

/// The wind and the sea that the flags show.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Air {
    /// How the wind blows some ten metres up, in metres per second east and north.
    pub wind_m_s: (f64, f64),
    /// How high the waves are, in metres.
    pub waves_m: f32,
    /// Whether a surge or a tsunami moves the sea, which has lifeguards fly red.
    pub is_sea_unsafe: bool,
    /// How high the sun is over the horizon, in radians.
    pub sun_rad: f32,
    /// The time, in seconds.
    pub seconds: f64,
}

/// How long a flag waves on as it was last made, in seconds, where the nearest is close by and
/// where none is, and how far the eye may go before they are made anew, in metres.
const MADE_EVERY_S: (f64, f64) = (0.03, 0.08);
const MADE_AFTER_M: f64 = 4.0;

/// The flags near the eye.
#[derive(Debug, Default)]
pub(crate) struct FlagLayer {
    /// When and for which eye they were last made, and how long that is good for, in seconds.
    made: Option<(f64, DVec3, f64)>,
    cloth: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
    flying: usize,
}

/// How many rows of colour a flag has, from the top.
fn rows(kind: FlagKind) -> usize {
    match kind {
        FlagKind::Surf => 4,
        FlagKind::Country => STRIPES,
        FlagKind::State => STATE.len(),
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
        FlagKind::State => {
            let parts = STATE.get(row).map_or(&[][..], |parts| parts.as_bytes());
            match parts.get((along * parts.len() as f32) as usize) {
                Some(b'*' | b'r') => OLD_GLORY_RED,
                Some(b'b') => BEAR_BROWN,
                Some(b'g') => BEAR_GRASS,
                _ => WHITE,
            }
        }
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

/// Adds the stars of the country's flag to a mesh, on both sides of the cloth. `on` is the place
/// so far along the cloth and so far down it, each from 0 to 1, and the way out of the cloth
/// there.
fn push_stars(mesh: &mut MeshData, flag: &Flag, on: &dyn Fn(f32, f32) -> (Vec3, Vec3)) {
    let field_down = FIELD.0 as f32 / STRIPES as f32;
    let (half_along, half_down) = (STAR_M / flag.long_m, STAR_M / flag.high_m);
    for row in 0..STAR_ROWS {
        let down = field_down * (row + 1) as f32 / (STAR_ROWS + 1) as f32;
        let is_short = row % 2;
        for star in 0..6 - is_short {
            let along = FIELD.1 * (star * 2 + 1 + is_short) as f32 / 12.0;
            for off_m in [-STAR_OFF_M, STAR_OFF_M] {
                let base = mesh.positions.len() as u32;
                for (along, down) in [
                    (along - half_along, down),
                    (along, down + half_down),
                    (along + half_along, down),
                    (along, down - half_down),
                ] {
                    let (at, out) = on(along, down);
                    mesh.positions.push((at + out * off_m).to_array());
                    mesh.normals.push(out.to_array());
                    mesh.colors.push([WHITE[0], WHITE[1], WHITE[2], 1.0]);
                }
                mesh.indices
                    .extend([0, 1, 2, 0, 2, 3].map(|corner| base + corner));
            }
        }
    }
}

/// How the air is about a flag by the axes of its mesh: the wind in metres per second, the time
/// in seconds and how high the waves are, in metres.
type Around = (Vec3, f32, f32);

/// Adds one flag that hangs from `top`, in metres, to a mesh. `away_m` is how far off it is seen
/// from, in metres.
fn push_flag(mesh: &mut MeshData, top: Vec3, flag: &Flag, air: Around, away_m: f64) {
    let (wind, seconds, waves_m) = air;
    let pieces = match flag.kind {
        _ if away_m > FINE_WITHIN_M => PIECES.1,
        FlagKind::State => BEAR_PIECES,
        FlagKind::Surf | FlagKind::Country => PIECES.0,
    };
    // Flags beside each other do not wave together.
    let seed = SeededRng::new(u64::from((top.x + top.z * 3.0).to_bits())).next_f64() as f32 * 6.3;
    let edge = edge(flag.long_m, wind, seconds, seed, pieces);
    let rows = rows(flag.kind);
    // Cloth that hangs is gathered at the pole, and its rows lie closer.
    let level = |at: &Vec3| (at.x.hypot(at.z) / at.length().max(1e-3)).max(0.35);
    let deep = |at: &Vec3| flag.high_m * if at.length() < 1e-3 { 1.0 } else { level(at) };
    if flag.kind == FlagKind::Country && away_m < STARS_WITHIN_M {
        push_stars(mesh, flag, &|along, down| {
            let part = (along * pieces as f32).clamp(0.0, pieces as f32 - 0.01);
            let first = part as usize;
            let place = |index: usize| edge.get(index).copied().unwrap_or(Vec3::ZERO);
            let (from, to) = (place(first), place(first + 1));
            let share = part.fract();
            let deep = deep(&from) * (1.0 - share) + deep(&to) * share;
            let at = top + from.lerp(to, share) - Vec3::Y * (deep * down);
            (at, (to - from).cross(Vec3::Y).normalize_or(Vec3::Z))
        });
    }
    for (piece, pair) in edge.windows(2).enumerate() {
        let (Some(from), Some(to)) = (pair.first(), pair.get(1)) else {
            continue;
        };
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

    /// Draws the flags of the landmarks near the eye, and those of flagpoles by their tops, as
    /// they are at a moment.
    pub(crate) fn update<'a>(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        landmarks: impl Iterator<Item = &'a PlacedLandmark>,
        poles: impl FnOnce() -> Vec<Geodetic>,
        air: &Air,
    ) {
        if self.made.is_some_and(|(at_s, by, good_s)| {
            (0.0..good_s).contains(&(air.seconds - at_s)) && by.distance(eye) < MADE_AFTER_M
        }) {
            return;
        }
        let render = ports.render.as_mut();
        let frame = LocalFrame::at(Geodetic::from_ecef(eye));
        let wind = Vec3::new(air.wind_m_s.0 as f32, 0.0, -air.wind_m_s.1 as f32);
        // Whole turns of the slowest wave go by, so that the time stays exact enough.
        let seconds = air.seconds.rem_euclid(3600.0) as f32;
        let mut mesh = MeshData::default();
        let mut flying = 0;
        let mut nearest_m = f64::INFINITY;
        let told_m = if air.is_sea_unsafe { RED_FROM_M } else { 0.0 };
        let around = (wind, seconds, air.waves_m.max(told_m));
        for pole in &poles() {
            let top = frame.to_local(pole.to_ecef()).as_vec3();
            let out = wind.normalize_or(Vec3::X) * FROM_POLE_M;
            let pair = [(FlagKind::Country, COUNTRY_M), (FlagKind::State, STATE_M)];
            for (kind, (under_m, long_m, high_m)) in pair {
                let flag = Flag {
                    at: out - Vec3::Y * under_m,
                    long_m,
                    high_m,
                    kind,
                };
                let away_m = f64::from(top.length());
                nearest_m = nearest_m.min(away_m);
                push_flag(&mut mesh, top + flag.at, &flag, around, away_m);
                flying += 1;
            }
        }
        for landmark in landmarks.filter(|landmark| !landmark.model.flags.is_empty()) {
            if landmark.foot.to_ecef().distance(eye) > SHOWN_WITHIN_M {
                continue;
            }
            for flag in &landmark.model.flags {
                if flag.kind == FlagKind::Surf && air.sun_rad < TAKEN_IN_BELOW_RAD {
                    continue;
                }
                let top = landmark.place(flag.at, Quat::IDENTITY).translation;
                let away_m = top.distance(eye);
                let top = frame.to_local(top).as_vec3();
                nearest_m = nearest_m.min(away_m);
                push_flag(&mut mesh, top, flag, around, away_m);
                flying += 1;
            }
        }
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        self.flying = flying;
        let (close_s, far_s) = MADE_EVERY_S;
        let good_s = if nearest_m < FINE_WITHIN_M {
            close_s
        } else {
            far_s
        };
        self.made = Some((air.seconds, eye, good_s));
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
        assert_eq!(color(FlagKind::State, 8, 0.4, 0.0), BEAR_BROWN);
        assert_eq!(color(FlagKind::State, 17, 0.4, 0.0), OLD_GLORY_RED);
        assert!(STATE.iter().all(|row| row.len() == BEAR_PIECES));
    }

    #[test]
    fn a_flagpole_near_has_both_flags_with_fifty_stars() {
        let flag = Flag {
            at: Vec3::ZERO,
            long_m: 2.4,
            high_m: 1.35,
            kind: FlagKind::Country,
        };
        let corners = |away_m: f64| {
            let mut mesh = MeshData::default();
            push_flag(
                &mut mesh,
                Vec3::ZERO,
                &flag,
                (Vec3::X * 6.0, 1.0, 0.0),
                away_m,
            );
            mesh.positions.len()
        };
        assert_eq!(corners(20.0) - corners(80.0), 50 * 2 * 4);
        let mut ports = ClientPorts::null();
        let mut layer = FlagLayer::default();
        let pole = Geodetic::from_degrees(34.0, -118.5, 20.0);
        let air = Air {
            wind_m_s: (3.0, 2.0),
            waves_m: 1.0,
            is_sea_unsafe: false,
            sun_rad: 1.0,
            seconds: 5.0,
        };
        let mut looks = |seconds: f64| {
            let (eye, now) = (pole.to_ecef(), Air { seconds, ..air });
            let mut has_looked = false;
            let poles = || {
                has_looked = true;
                vec![pole]
            };
            layer.update(&mut ports, eye, std::iter::empty(), poles, &now);
            assert_eq!(layer.count(), 2);
            has_looked
        };
        // They wave on for a moment as they were made, and are made anew when time goes back.
        assert!(looks(5.0) && !looks(5.01) && looks(5.05) && looks(2.0));
    }
}
