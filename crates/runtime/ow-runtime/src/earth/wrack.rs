//! What the sea leaves on the beach: a line of torn kelp, driftwood, shells and small stones
//! along where the waves of the last high tide got to.
//!
//! Nothing of it is sent. What lies where follows from the place, and how far up from the
//! tides of the day before, so that players side by side see the same.

use crate::ClientPorts;
use crate::earth::kelp::{Drawn, GroundM, erase, push_piece, show, square_rng};
use crate::earth::swash::is_open;
use ow_geo::{Geodetic, LocalFrame, MEAN_RADIUS_M};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_ocean::Swash;
use ow_port_render::{MaterialDesc, MaterialHandle, MeshData};
use ow_props::{Prop, Solid};
use std::f64::consts::TAU;

/// How far from the eye it is drawn, in metres, and how high over the beach the eye may be.
const SEEN_WITHIN_M: f64 = 55.0;
const SEEN_FROM_M: f64 = 25.0;
/// It is looked again what lies there once the eye has gone this far, in metres, the line
/// has moved so much up or down, in metres, or so many seconds have gone by.
const LOOKED_AFTER_M: f64 = 5.0;
const LOOKED_AFTER_LINE_M: f64 = 0.03;
const LOOKED_EVERY_S: f64 = 4.0;
/// The sides of the squares that have at most one thing each, in metres.
const SQUARE_M: f64 = 0.85;
/// How far up of the most the waves may run they left the line, as a share, how much higher
/// and lower it goes along the beach, in metres, and over how long, in metres.
const LINE_SHARE: f64 = 0.72;
const WANDERS_M: f64 = 0.07;
const WANDERS_OVER_M: [f64; 2] = [17.0, 6.3];
/// How far over and under the line things lie, in metres of height, kelp nearer to it than
/// shells and stones, and the share of the squares there that have some.
const KELP_WITHIN_M: f64 = 0.045;
const KELP: f64 = 0.75;
const SMALL_WITHIN_M: f64 = 0.16;
const SMALL: f64 = 0.24;
/// The share of what lies on the line that is driftwood.
const WOOD: f64 = 0.05;
/// Stretches of the beach this long, in metres, have more of it or less, down to this share.
const STRETCH_M: f64 = 23.0;
const LEAST: f64 = 0.25;
/// How far over the sand it is drawn, in metres.
const LIES_OVER_M: f64 = 0.03;
/// How long the blades of kelp are, how wide, and how many there are in a tangle, from and
/// to, lengths in metres.
const BLADE_M: (f64, f64) = (0.3, 0.95);
const BLADE_WIDE_M: f64 = 0.1;
const BLADES: (f64, f64) = (9.0, 22.0);
/// The colours, linear: kelp fresh and dried, wood, and shells and stones.
const KELP_COLOR: [[f32; 3]; 2] = [[0.115, 0.078, 0.02], [0.06, 0.04, 0.018]];
const WOOD_COLOR: [f32; 3] = [0.25, 0.2, 0.15];
const SMALL_COLOR: [[f32; 3]; 5] = [
    [0.78, 0.73, 0.65],
    [0.62, 0.5, 0.42],
    [0.36, 0.3, 0.34],
    [0.2, 0.2, 0.2],
    [0.3, 0.24, 0.18],
];
/// What is whole enough to be looked at: how often a piece of wood, a tangle of kelp or a small
/// thing is one of these, as a share of them, and its main colour, linear.
type Find = (Left, f64, Prop, [f32; 3]);
const FINDS: [Find; 13] = [
    (Left::Wood, 0.35, Prop::Driftwood, [0.45, 0.38, 0.3]),
    (Left::Kelp, 0.05, Prop::KelpHeap, [0.16, 0.13, 0.03]),
    (Left::Small, 0.07, Prop::SeaShells, [0.75, 0.55, 0.42]),
    (Left::Small, 0.04, Prop::SeaStar, [0.75, 0.25, 0.06]),
    (Left::Small, 0.025, Prop::Conch, [0.8, 0.5, 0.38]),
    (Left::Small, 0.006, Prop::GlassFloats, [0.05, 0.4, 0.32]),
    (Left::Small, 0.004, Prop::BottleMessage, [0.1, 0.3, 0.16]),
    (Left::Small, 0.03, Prop::SandDollar, [0.62, 0.57, 0.48]),
    (Left::Small, 0.02, Prop::SeaUrchin, [0.3, 0.12, 0.3]),
    (Left::Small, 0.03, Prop::CrabShell, [0.6, 0.2, 0.06]),
    (Left::Small, 0.02, Prop::SeaGlass, [0.1, 0.45, 0.35]),
    (Left::Small, 0.008, Prop::CoralBranch, [0.7, 0.35, 0.28]),
    (Left::Kelp, 0.01, Prop::StrandedJellyfish, [0.5, 0.45, 0.55]),
];
/// The least and the most of its size such a thing has.
const FIND_SIZE: (f64, f64) = (0.7, 1.05);
const SALT: u64 = 0x7772_6163_6b00;

/// What lies in a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Left {
    Kelp,
    Wood,
    Small,
}

/// What the last high tide left round the eye.
#[derive(Debug, Default)]
pub(crate) struct WrackLayer {
    /// Where the eye was, when, and how high the line was when it was last looked.
    looked: Option<(DVec3, f64, f64)>,
    material: Option<MaterialHandle>,
    drawn: Option<Drawn>,
    count: usize,
    /// The models it has drawn so far, for making one takes a while.
    models: Vec<(Prop, Solid)>,
}

/// Which of the finds lies there instead, if one does.
fn find_in(left: Left, rng: &mut SeededRng) -> Option<(Prop, [f32; 3])> {
    let mut lot = rng.next_f64();
    let same = FINDS.iter().filter(|(of, ..)| *of == left);
    for (_, share, prop, color) in same {
        if lot < *share {
            return Some((*prop, *color));
        }
        lot -= share;
    }
    None
}

/// Adds a model that lies at `at`, with Y up, turned any way.
fn push_model(mesh: &mut MeshData, model: &Solid, at: Vec3, slope: Slope, rng: &mut SeededRng) {
    let (sin, cos) = (rng.range(0.0, TAU) as f32).sin_cos();
    let size = rng.range(FIND_SIZE.0, FIND_SIZE.1) as f32;
    let base = mesh.positions.len() as u32;
    let turned = |[x, y, z]: [f32; 3]| Vec3::new(x * cos + z * sin, y, z * cos - x * sin);
    for (position, normal) in model.positions.iter().zip(&model.normals) {
        let mut off = turned(*position) * size;
        // It lies as the sand does: north is against Z.
        off.y += slope.0 as f32 * off.x - slope.1 as f32 * off.z;
        mesh.positions.push((at + off).to_array());
        mesh.normals.push(turned(*normal).to_array());
    }
    mesh.colors.extend(&model.colors);
    mesh.indices
        .extend(model.indices.iter().map(|index| base + index));
}

/// A slope of the sand at a place: metres up for each metre east and north.
type Slope = (f64, f64);

/// Adds a tangle of kelp that lies at `at`, with Y up.
fn push_kelp(mesh: &mut MeshData, at: Vec3, slope: Slope, rng: &mut SeededRng) {
    let blades = rng.range(BLADES.0, BLADES.1) as u32;
    for _ in 0..blades {
        let mut way = rng.range(0.0, TAU);
        let (mut east, mut north) = (rng.range(-0.3, 0.3), rng.range(-0.3, 0.3));
        let long_m = rng.range(BLADE_M.0, BLADE_M.1) / 3.0;
        let [r, g, b] = KELP_COLOR[rng.index(KELP_COLOR.len())];
        let shade = rng.range(0.6, 1.5) as f32;
        let color = [r * shade, g * shade, b * shade, 1.0];
        let wide_m = BLADE_WIDE_M * rng.range(0.4, 1.2);
        let place = |east: f64, north: f64, up: f64| {
            let rises = slope.0 * east + slope.1 * north + up;
            at + DVec3::new(east, rises, -north).as_vec3()
        };
        let mut edge = None::<[Vec3; 2]>;
        // Three pieces, each bent a little from the one before, over what is under it.
        for step in 0..=3 {
            let half_m = wide_m * [0.4, 1.0, 0.95, 0.3][step] * 0.5;
            let (sin, cos) = way.sin_cos();
            let up = if step == 0 || step == 3 {
                0.0
            } else {
                rng.range(0.01, 0.07)
            };
            let sides = [
                place(east - cos * half_m, north + sin * half_m, up),
                place(east + cos * half_m, north - sin * half_m, up),
            ];
            if let Some([left, right]) = edge {
                push_piece(mesh, [left, right, sides[1], sides[0]], Vec3::Y, [color; 4]);
            }
            edge = Some(sides);
            east += sin * long_m;
            north += cos * long_m;
            way += rng.range(-0.8, 0.8);
        }
    }
}

/// Adds a rod from one place to another, `thick` metres across, with four sides.
fn push_wood(mesh: &mut MeshData, at: Vec3, slope: Slope, rng: &mut SeededRng) {
    let (sin, cos) = rng.range(0.0, TAU).sin_cos();
    let half_m = rng.range(0.25, 0.9);
    let thick = rng.range(0.015, 0.05);
    let [r, g, b] = WOOD_COLOR;
    let shade = rng.range(0.7, 1.2) as f32;
    let color = [r * shade, g * shade, b * shade, 1.0];
    let corner = |end: f64, side: f64, up: f64| {
        let thin = if end > 0.0 { 0.6 } else { 1.0 };
        let (east, north) = (
            sin * half_m * end + cos * side * thick * thin,
            cos * half_m * end - sin * side * thick * thin,
        );
        let rises = slope.0 * east + slope.1 * north + up * thick * thin;
        at + DVec3::new(east, rises, -north).as_vec3()
    };
    let round = [(-1.0, 0.0), (0.0, 1.6), (1.0, 0.0)];
    for pair in round.windows(2) {
        let &[(from, low), (to, high)] = pair else {
            continue;
        };
        let across = Vec3::new((cos * (from + to)) as f32, 0.8, (sin * (from + to)) as f32);
        push_piece(
            mesh,
            [
                corner(-1.0, from, low),
                corner(-1.0, to, high),
                corner(1.0, to, high),
                corner(1.0, from, low),
            ],
            across.normalize_or(Vec3::Y),
            [color; 4],
        );
    }
}

/// Adds a few shells and stones round `at`, with Y up.
fn push_small(mesh: &mut MeshData, at: Vec3, slope: Slope, rng: &mut SeededRng) {
    let count = rng.range(1.0, 4.0) as u32;
    for _ in 0..count {
        let (east, north) = (rng.range(-0.4, 0.4), rng.range(-0.4, 0.4));
        let size_m = rng.range(0.012, 0.038);
        let turn = rng.range(0.0, TAU);
        let color = SMALL_COLOR[rng.index(SMALL_COLOR.len())];
        let [r, g, b] = color;
        let (top, foot) = ([r, g, b, 1.0], [r * 0.6, g * 0.6, b * 0.6, 1.0]);
        let place = |way: f64, out: f64, up: f64| {
            let (sin, cos) = (turn + way * TAU).sin_cos();
            let (east, north) = (east + sin * out * size_m, north + cos * out * size_m);
            let rises = slope.0 * east + slope.1 * north + up * size_m;
            at + DVec3::new(east, rises, -north).as_vec3()
        };
        let peak = place(0.0, 0.1, 0.55);
        for side in 0..3 {
            let way = |part: f64| (f64::from(side) + part) / 3.0;
            let long = |part: f64| 1.0 - 0.3 * (way(part) * TAU * 2.0).cos().abs();
            let corners = [
                peak,
                place(way(0.0), long(0.0), 0.0),
                place(way(0.5), long(0.5), 0.0),
                place(way(1.0), long(1.0), 0.0),
            ];
            push_piece(mesh, corners, Vec3::Y, [top, foot, foot, foot]);
        }
    }
}

/// Smooth noise along the beach, 0 to 1, in patches of a size.
fn patchy(east_m: f64, north_m: f64, size_m: f64) -> f64 {
    let turns = TAU / (size_m * 2.0);
    let one = (east_m * turns + 1.3).sin() * (north_m * turns * 1.21 + 0.4).cos();
    let two = (east_m * turns * 0.47 - north_m * turns * 0.61).sin();
    (0.5 + 0.35 * one + 0.25 * two).clamp(0.0, 1.0)
}

/// What the sea left in a square whose sand is `off_m` over the line there, on a stretch
/// with so much of it, 0 to 1.
fn left_in(off_m: f64, much: f64, rng: &mut SeededRng) -> Option<Left> {
    let lot = rng.next_f64();
    let near = |within_m: f64| (1.0 - (off_m / within_m).powi(2)).max(0.0);
    let kelp = near(KELP_WITHIN_M) * KELP * much;
    if lot < kelp * WOOD {
        Some(Left::Wood)
    } else if lot < kelp {
        Some(Left::Kelp)
    } else if lot > 1.0 - near(SMALL_WITHIN_M) * SMALL {
        Some(Left::Small)
    } else {
        None
    }
}

impl WrackLayer {
    /// How many things are drawn.
    pub(crate) fn count(&self) -> usize {
        self.count
    }

    /// Draws what lies round `eye`: `high_m` is the highest the still sea stood in the last
    /// day, and `waves` run up from there.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        eye: DVec3,
        (seconds, high_m): (f64, f64),
        waves: &Swash,
        ground_m: GroundM<'_>,
    ) {
        let line_m = high_m + waves.highest_m() * LINE_SHARE;
        let is_known = self.looked.is_some_and(|(from, at_s, was_m)| {
            from.distance(eye) < LOOKED_AFTER_M
                && (was_m - line_m).abs() < LOOKED_AFTER_LINE_M
                && (0.0..LOOKED_EVERY_S).contains(&(seconds - at_s))
        });
        if is_known {
            return;
        }
        self.looked = Some((eye, seconds, line_m));
        let render = ports.render.as_mut();
        erase(render, &mut self.drawn);
        self.count = 0;
        let place = Geodetic::from_ecef(eye);
        if place.height_m - line_m > SEEN_FROM_M || waves.highest_m() <= 0.0 {
            return;
        }
        let frame = LocalFrame::at(Geodetic {
            height_m: line_m,
            ..place
        });
        let mesh = self.mesh(&frame, (high_m, line_m), waves, ground_m);
        if self.material.is_none() {
            let look = MaterialDesc {
                roughness: 0.65,
                double_sided: true,
                ..MaterialDesc::default()
            };
            self.material = render.create_material(look).ok();
        }
        if let Some(material) = self.material {
            self.drawn = show(render, mesh, material, &frame);
        }
    }

    /// Everything that lies round the middle of `frame`.
    fn mesh(
        &mut self,
        frame: &LocalFrame,
        (high_m, line_m): (f64, f64),
        waves: &Swash,
        ground_m: GroundM<'_>,
    ) -> MeshData {
        let mut mesh = MeshData::default();
        let middle = Geodetic::from_ecef(frame.origin);
        // The same squares for everyone near: the grid narrows by whole tenths of a degree.
        let band = (middle.latitude_rad.to_degrees() * 10.0).round() / 10.0;
        let narrow = band.to_radians().cos().max(0.01);
        let square = |radians: f64| (radians * MEAN_RADIUS_M / SQUARE_M).floor() as i64;
        let (middle_row, middle_column) = (
            square(middle.latitude_rad),
            square(middle.longitude_rad * narrow),
        );
        let reach = (SEEN_WITHIN_M / SQUARE_M).ceil() as i64;
        for row in middle_row - reach..=middle_row + reach {
            for column in middle_column - reach..=middle_column + reach {
                let mut rng = square_rng(row, column, SALT);
                let north_m = (row as f64 + rng.next_f64()) * SQUARE_M;
                let east_m = (column as f64 + rng.next_f64()) * SQUARE_M;
                let (latitude, longitude) =
                    (north_m / MEAN_RADIUS_M, east_m / (MEAN_RADIUS_M * narrow));
                let height = |north: f64, east: f64| {
                    ground_m(
                        latitude + north / MEAN_RADIUS_M,
                        longitude + east / (MEAN_RADIUS_M * narrow),
                    )
                };
                let Some(sand_m) = height(0.0, 0.0) else {
                    continue;
                };
                let off_m = sand_m - line_m;
                if off_m.abs() > SMALL_WITHIN_M + WANDERS_M {
                    continue;
                }
                let wanders: f64 = WANDERS_OVER_M
                    .iter()
                    .map(|over_m| patchy(east_m, north_m, *over_m) - 0.5)
                    .sum();
                let off_m = off_m - wanders * WANDERS_M;
                let much = LEAST + (1.0 - LEAST) * patchy(east_m, north_m, STRETCH_M);
                let Some(left) = left_in(off_m, much, &mut rng) else {
                    continue;
                };
                let at = Geodetic::new(latitude, longitude, sand_m + LIES_OVER_M);
                let local = frame.to_local(at.to_ecef());
                if local.length() > SEEN_WITHIN_M || !is_open(at, high_m, &waves.surf, ground_m) {
                    continue;
                }
                let slope = (
                    height(0.0, 0.5).unwrap_or(sand_m) - height(0.0, -0.5).unwrap_or(sand_m),
                    height(0.5, 0.0).unwrap_or(sand_m) - height(-0.5, 0.0).unwrap_or(sand_m),
                );
                let local = local.as_vec3();
                self.count += 1;
                if let Some((prop, [r, g, b])) = find_in(left, &mut rng) {
                    if !self.models.iter().any(|(of, _)| *of == prop) {
                        self.models.push((prop, prop.solid([r, g, b, 1.0])));
                    }
                    if let Some((_, model)) = self.models.iter().find(|(of, _)| *of == prop) {
                        // It is heavy enough to sink in a little.
                        let foot = local - Vec3::Y * LIES_OVER_M as f32;
                        push_model(&mut mesh, model, foot, slope, &mut rng);
                    }
                    continue;
                }
                match left {
                    Left::Kelp => push_kelp(&mut mesh, local, slope, &mut rng),
                    Left::Wood => push_wood(&mut mesh, local, slope, &mut rng),
                    Left::Small => push_small(&mut mesh, local, slope, &mut rng),
                }
            }
        }
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_ocean::SurfRules;

    const HIGH_M: f64 = 1.4;

    /// A beach that rises 5 m in 100 to the north from where the high tide stood.
    fn beach(latitude: f64, _: f64) -> Option<f64> {
        Some(HIGH_M + (latitude - 34.0_f64.to_radians()) * MEAN_RADIUS_M * 0.05)
    }

    fn waves(wave_m: f64) -> Swash {
        Swash {
            surf: SurfRules::default(),
            from_s: 0.0,
            wave_m,
        }
    }

    fn shown(wave_m: f64, ground_m: GroundM<'_>) -> (WrackLayer, MeshData) {
        let line_m = HIGH_M + waves(wave_m).highest_m() * LINE_SHARE;
        let frame = LocalFrame::at(Geodetic::from_degrees(34.0002, -118.5, line_m));
        let mut layer = WrackLayer::default();
        let mesh = layer.mesh(&frame, (HIGH_M, line_m), &waves(wave_m), ground_m);
        (layer, mesh)
    }

    #[test]
    fn it_lies_in_a_line_on_the_sand_and_is_the_same_each_time() {
        let (layer, mesh) = shown(0.6, &beach);
        assert!((40..900).contains(&layer.count()), "{}", layer.count());
        assert_eq!(mesh.validate(), Ok(()));
        // Close to the height of the line, all of it.
        let far = mesh.positions.iter().map(|at| at[1].abs());
        assert!(far.fold(0.0, f32::max) < 0.7);
        assert!(!layer.models.is_empty(), "nothing worth a look");
        assert_eq!(shown(0.6, &beach).1, mesh);
    }

    #[test]
    fn there_is_none_by_a_harbour() {
        let shallow = |latitude: f64, longitude: f64| {
            beach(latitude, longitude).map(|ground_m| ground_m.max(HIGH_M - 0.3))
        };
        assert_eq!(shown(0.6, &shallow).0.count(), 0);
    }

    #[test]
    fn it_is_drawn_once_and_goes_when_the_eye_does() {
        let mut ports = ClientPorts::null();
        let mut layer = WrackLayer::default();
        let eye = Geodetic::from_degrees(34.0002, -118.5, 4.0).to_ecef();
        layer.update(&mut ports, eye, (10.0, HIGH_M), &waves(0.6), &beach);
        let drawn = layer.drawn;
        assert!(drawn.is_some());
        layer.update(&mut ports, eye, (11.0, HIGH_M), &waves(0.6), &beach);
        assert_eq!(layer.drawn, drawn);
        let far = Geodetic::from_degrees(34.1, -118.5, 4.0).to_ecef();
        layer.update(&mut ports, far, (12.0, HIGH_M), &waves(0.6), &beach);
        assert!(layer.drawn.is_none());
    }
}
