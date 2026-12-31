//! A plain mesh, and the shapes that things are put together from.

use ow_math::{Quat, Vec3};
use std::f32::consts::TAU;

/// A colour as linear red, green, blue and alpha, each 0 to 1.
pub type Color = [f32; 4];

/// A colour made lighter or darker, keeping its alpha.
pub fn shade([red, green, blue, alpha]: Color, times: f32) -> Color {
    let grown = |channel: f32| (channel * times).clamp(0.0, 1.0);
    [grown(red), grown(green), grown(blue), alpha]
}

/// A mesh in a frame of its own, with Y up, coloured per vertex.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Solid {
    /// Where each vertex is, in metres.
    pub positions: Vec<[f32; 3]>,
    /// The way out of the surface at each vertex, one unit long.
    pub normals: Vec<[f32; 3]>,
    /// The colour of each vertex.
    pub colors: Vec<Color>,
    /// Three vertices for each triangle, anticlockwise as seen from outside.
    pub indices: Vec<u32>,
}

/// A place along a turned shape: how far along its axis it is and how far out from it, in
/// metres.
pub type Rim = (f32, f32);

impl Solid {
    /// A mesh with nothing in it.
    pub fn new() -> Self {
        Self::default()
    }

    /// How many triangles there are.
    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// The lowest and the highest corner of the box that holds all of it, in metres; the origin
    /// twice when there is nothing.
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut places = self.positions.iter().map(|at| Vec3::from_array(*at));
        let first = places.next().unwrap_or(Vec3::ZERO);
        places.fold((first, first), |(low, high), at| {
            (
                Vec3::new(low.x.min(at.x), low.y.min(at.y), low.z.min(at.z)),
                Vec3::new(high.x.max(at.x), high.y.max(at.y), high.z.max(at.z)),
            )
        })
    }

    /// The volume it encloses, in cubic metres: less than nothing if it is inside out. Shapes
    /// that go into each other are counted once each.
    pub fn volume_m3(&self) -> f32 {
        let at = |index: &u32| {
            let found = self.positions.get(*index as usize);
            found.map_or(Vec3::ZERO, |at| Vec3::from_array(*at))
        };
        let of = |[a, b, c]: &[u32; 3]| at(a).dot(at(b).cross(at(c))) / 6.0;
        self.indices.as_chunks::<3>().0.iter().map(of).sum()
    }

    fn vertex(&mut self, at: Vec3, normal: Vec3, color: Color) -> u32 {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        self.colors.push(color);
        self.positions.len() as u32 - 1
    }

    /// Adds a flat face with its corners anticlockwise as seen from outside. It has to be
    /// convex.
    pub fn face(&mut self, corners: &[Vec3], color: Color) {
        // The sum over all corners holds for a face with some of them in one place, too.
        let Some(first) = corners.first() else { return };
        let ring = corners.iter().zip(corners.iter().cycle().skip(1));
        let turned = ring.fold(Vec3::ZERO, |sum, (a, b)| {
            sum + (*a - *first).cross(*b - *first)
        });
        let Some(normal) = turned.try_normalize() else {
            return;
        };
        let base = self.positions.len() as u32;
        for corner in corners {
            self.vertex(*corner, normal, color);
        }
        for next in 1..corners.len().saturating_sub(1) as u32 {
            self.indices.extend([base, base + next, base + next + 1]);
        }
    }

    /// Adds a flat face of a convex shape round `middle`, with its corners either way round.
    pub(crate) fn face_from(&mut self, middle: Vec3, corners: &[Vec3], color: Color) {
        let [a, b, c, ..] = corners else { return };
        if (*b - *a).cross(*c - *a).dot(*a - middle) < 0.0 {
            let back: Vec<Vec3> = corners.iter().rev().copied().collect();
            self.face(&back, color);
        } else {
            self.face(corners, color);
        }
    }

    /// Adds a box by its middle and its size, in metres, with sharp edges.
    pub fn block(&mut self, middle: Vec3, size: Vec3, color: Color) {
        self.bevelled(middle, size, 0.0, color);
    }

    /// Adds a box whose edges are cut off `bevel` metres from each corner, as those of
    /// whatever is made and handled are: they catch the light.
    pub fn bevelled(&mut self, middle: Vec3, size: Vec3, bevel: f32, color: Color) {
        let half = size * 0.5;
        let bevel = bevel.clamp(0.0, half.x.min(half.y).min(half.z) * 0.9);
        let halves = half.to_array();
        let at = |corner: [f32; 3], along: usize| {
            // The end of a corner that lies in the face across the axis `along`.
            let mut place = [0.0; 3];
            for (axis, (value, (sign, half))) in
                place.iter_mut().zip(corner.iter().zip(halves)).enumerate()
            {
                *value = sign * (half - if axis == along { 0.0 } else { bevel });
            }
            middle + Vec3::from_array(place)
        };
        let signs = [-1.0_f32, 1.0];
        for along in 0..3 {
            let u = (along + 1) % 3;
            let corner = |out: f32, a: f32, b: f32| {
                let mut corner = [0.0; 3];
                for (axis, value) in corner.iter_mut().enumerate() {
                    *value = match axis {
                        _ if axis == along => out,
                        _ if axis == u => a,
                        _ => b,
                    };
                }
                corner
            };
            for out in signs {
                let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
                let face = ring.map(|(a, b)| at(corner(out, a, b), along));
                self.face_from(middle, &face, color);
                if bevel <= 0.0 {
                    continue;
                }
                // The edges between this face and the next axis' faces.
                for a in signs {
                    let edge = [
                        at(corner(out, a, -1.0), along),
                        at(corner(out, a, 1.0), along),
                        at(corner(out, a, 1.0), u),
                        at(corner(out, a, -1.0), u),
                    ];
                    self.face_from(middle, &edge, color);
                }
            }
        }
        if bevel > 0.0 {
            for x in signs {
                for y in signs {
                    for z in signs {
                        let corner = [0, 1, 2].map(|along| at([x, y, z], along));
                        self.face_from(middle, &corner, color);
                    }
                }
            }
        }
    }

    /// Adds a shape turned about an axis through `foot`: rims one after the other the way
    /// `along`, the first and the last closed off. It is round to the light about its axis and
    /// has an edge at every rim.
    pub fn turned(&mut self, (foot, along): (Vec3, Vec3), rims: &[Rim], sides: u32, color: Color) {
        let along = along.normalize_or(Vec3::Y);
        let (Some(first), Some(last)) = (rims.first(), rims.last()) else {
            return;
        };
        let closed: Vec<Rim> = std::iter::once((first.0, 0.0))
            .chain(rims.iter().copied())
            .chain(std::iter::once((last.0, 0.0)))
            .collect();
        for pair in closed.windows(2) {
            if let [low, high] = pair {
                self.band((foot, along), (*low, *high), sides, color);
            }
        }
    }

    /// Adds one band of a turned shape, from one rim to the next.
    pub fn band(
        &mut self,
        (foot, along): (Vec3, Vec3),
        (low, high): (Rim, Rim),
        sides: u32,
        color: Color,
    ) {
        let (rise, grows) = (high.0 - low.0, high.1 - low.1);
        if rise.hypot(grows) < 1e-7 || low.1.max(high.1) < 1e-7 {
            return;
        }
        let (across, up) = across(along);
        let sides = sides.max(3);
        let base = self.positions.len() as u32;
        for side in 0..=sides {
            let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
            let out = across * cos + up * sin;
            let normal = (out * rise - along * grows).normalize_or(out);
            for (far, radius) in [low, high] {
                self.vertex(foot + along * far + out * radius, normal, color);
            }
        }
        for side in 0..sides {
            let [a, d, b, c] = [0, 1, 2, 3].map(|corner| base + side * 2 + corner);
            if low.1 > 1e-7 {
                self.indices.extend([a, b, d]);
            }
            if high.1 > 1e-7 {
                self.indices.extend([d, b, c]);
            }
        }
    }

    /// Adds a round bar from one place to another, `radius` metres thick from its middle.
    pub fn bar(&mut self, from: Vec3, to: Vec3, radius: f32, sides: u32, color: Color) {
        let along = to - from;
        let rims = [(0.0, radius), (along.length(), radius)];
        self.turned((from, along), &rims, sides, color);
    }

    /// Adds a pipe bent along a path, `radius` metres thick from its middle, closed at both
    /// ends.
    pub fn pipe(&mut self, path: &[Vec3], radius: f32, sides: u32, color: Color) {
        self.bend(path, radius, sides, color, false);
    }

    /// Adds a pipe that goes round and back to where it begins.
    pub fn hoop(&mut self, path: &[Vec3], radius: f32, sides: u32, color: Color) {
        self.bend(path, radius, sides, color, true);
    }

    fn bend(&mut self, path: &[Vec3], radius: f32, sides: u32, color: Color, is_round: bool) {
        let sides = sides.max(3);
        let count = path.len();
        let (Some(first), Some(last)) = (path.first(), path.last()) else {
            return;
        };
        if count < 2 {
            return;
        }
        let way_at = |index: usize| {
            let get = |index: usize| path.get(index).copied().unwrap_or(Vec3::ZERO);
            let (before, after) = if is_round {
                (get((index + count - 1) % count), get((index + 1) % count))
            } else {
                (
                    get(index.saturating_sub(1)),
                    get((index + 1).min(count - 1)),
                )
            };
            (after - before).normalize_or(Vec3::Y)
        };
        let base = self.positions.len() as u32;
        let (mut across, _) = across(way_at(0));
        let rings = if is_round { count + 1 } else { count };
        for ring in 0..rings {
            let index = ring % count;
            let way = way_at(index);
            // Turned no more about the path than the path itself turns; where it closes, the
            // seam is hidden in the thickness.
            across = (across - way * across.dot(way)).normalize_or(self::across(way).0);
            let up = way.cross(across);
            let middle = path.get(index).copied().unwrap_or(Vec3::ZERO);
            for side in 0..=sides {
                let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
                let out = across * cos + up * sin;
                self.vertex(middle + out * radius, out, color);
            }
        }
        let round = sides + 1;
        for ring in 0..rings as u32 - 1 {
            for side in 0..sides {
                let a = base + ring * round + side;
                let [b, d, c] = [a + 1, a + round, a + round + 1];
                self.indices.extend([a, b, d, d, b, c]);
            }
        }
        if !is_round {
            self.band(
                (*first, way_at(0)),
                ((0.0, 0.0), (0.0, radius)),
                sides,
                color,
            );
            let end = (*last, way_at(count - 1));
            self.band(end, ((0.0, radius), (0.0, 0.0)), sides, color);
        }
    }

    /// Adds a ball stretched to a size, in metres, with a colour for each way out of it.
    pub fn ball(&mut self, middle: Vec3, size: Vec3, sides: u32, color: &dyn Fn(Vec3) -> Color) {
        let (sides, bands) = (sides.max(4), sides.max(4) / 2);
        let base = self.positions.len() as u32;
        let half = size * 0.5;
        for band in 0..=bands {
            let (out, up) = (band as f32 / bands as f32 * TAU * 0.5).sin_cos();
            for side in 0..=sides {
                let (sin, cos) = (side as f32 / sides as f32 * TAU).sin_cos();
                let way = Vec3::new(out * sin, -up, out * cos);
                let normal = Vec3::new(way.x / half.x, way.y / half.y, way.z / half.z);
                let at = middle + way.mul_elements(half);
                self.vertex(at, normal.normalize_or(Vec3::Y), color(way));
            }
        }
        for band in 0..bands {
            for side in 0..sides {
                let a = base + band * (sides + 1) + side;
                let [b, d, c] = [a + 1, a + sides + 1, a + sides + 2];
                if band > 0 {
                    self.indices.extend([a, b, d]);
                }
                if band + 1 < bands {
                    self.indices.extend([d, b, c]);
                }
            }
        }
    }

    /// Adds a plate cut to an outline given as places to the side and up, in metres, about
    /// `middle`: it faces Z and is `thick` metres deep. Every place of the outline has to be in
    /// sight of the middle of them all.
    pub fn plate(
        &mut self,
        middle: Vec3,
        outline: &[(f32, f32)],
        thick: f32,
        (color, rim): (Color, Color),
    ) {
        let count = outline.len() as f32;
        let next = |index: usize| outline.get((index + 1) % outline.len()).copied();
        let twice_area: f32 = (outline.iter().enumerate())
            .filter_map(|(index, a)| next(index).map(|b| a.0 * b.1 - b.0 * a.1))
            .sum();
        let turns = if twice_area < 0.0 { -1.0 } else { 1.0 };
        let sum = (outline.iter()).fold((0.0, 0.0), |sum, at| (sum.0 + at.0, sum.1 + at.1));
        let heart = (sum.0 / count, sum.1 / count);
        let at = |(x, y): (f32, f32), side: f32| middle + Vec3::new(x, y, thick * 0.5 * side);
        for (index, a) in outline.iter().enumerate() {
            let Some(b) = next(index) else { continue };
            let (a, b) = if turns < 0.0 { (b, *a) } else { (*a, b) };
            self.face(&[at(heart, 1.0), at(a, 1.0), at(b, 1.0)], color);
            self.face(&[at(heart, -1.0), at(b, -1.0), at(a, -1.0)], color);
            self.face(&[at(a, 1.0), at(a, -1.0), at(b, -1.0), at(b, 1.0)], rim);
        }
    }

    /// Adds what `make` puts together about the origin, turned and then moved.
    pub fn placed(&mut self, at: Vec3, turned: Quat, make: impl FnOnce(&mut Self)) {
        let from = self.positions.len();
        make(self);
        for position in self.positions.iter_mut().skip(from) {
            *position = (at + turned.rotate(Vec3::from_array(*position))).to_array();
        }
        for normal in self.normals.iter_mut().skip(from) {
            *normal = turned.rotate(Vec3::from_array(*normal)).to_array();
        }
    }

    /// Adds another mesh as it is.
    pub fn add(&mut self, other: &Self) {
        let base = self.positions.len() as u32;
        self.positions.extend_from_slice(&other.positions);
        self.normals.extend_from_slice(&other.normals);
        self.colors.extend_from_slice(&other.colors);
        self.indices
            .extend(other.indices.iter().map(|index| base + index));
    }

    /// The same shape moved and shrunk to be one unit each way about the origin, for an
    /// instance to stretch it back to any size. The light falls on it as it should once it is
    /// stretched to its own size.
    #[must_use]
    pub fn to_unit(mut self) -> Self {
        let (low, high) = self.bounds();
        let middle = (low + high) * 0.5;
        let size = high - low;
        let size = Vec3::new(size.x.max(1e-6), size.y.max(1e-6), size.z.max(1e-6));
        for position in &mut self.positions {
            let at = Vec3::from_array(*position) - middle;
            *position = [at.x / size.x, at.y / size.y, at.z / size.z];
        }
        for normal in &mut self.normals {
            let out = Vec3::from_array(*normal).mul_elements(size);
            *normal = out.normalize_or(Vec3::Y).to_array();
        }
        self
    }
}

/// Two ways across an axis, each one unit long, which turn into each other about it.
fn across(along: Vec3) -> (Vec3, Vec3) {
    let aside = if along.y.abs() > 0.9 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let across = aside.cross(along).normalize_or(Vec3::X);
    (across, along.cross(across))
}

/// Places round a circle or an oval in the flat across `along`, `count` of them.
pub fn round(middle: Vec3, along: Vec3, (wide, high): (f32, f32), count: u32) -> Vec<Vec3> {
    let (across, up) = across(along);
    (0..count.max(3))
        .map(|step| {
            let (sin, cos) = (step as f32 / count.max(3) as f32 * TAU).sin_cos();
            middle + across * (cos * wide) + up * (sin * high)
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    const RED: Color = [1.0, 0.0, 0.0, 1.0];

    pub(crate) fn assert_faces_out(solid: &Solid, what: &str) {
        for corners in solid.indices.as_chunks::<3>().0 {
            let at = |index: u32| Vec3::from_array(solid.positions[index as usize]);
            let turned = (at(corners[1]) - at(corners[0])).cross(at(corners[2]) - at(corners[0]));
            let out = (corners.iter()).fold(Vec3::ZERO, |sum, index| {
                sum + Vec3::from_array(solid.normals[*index as usize])
            });
            assert!(turned.dot(out) > -1e-8, "{what} has a face the wrong way");
        }
        assert!(solid.volume_m3() > 0.0, "{what} is inside out");
    }

    #[test]
    fn every_shape_encloses_what_it_should() {
        type Make = fn(&mut Solid);
        let shapes: [(&str, Make, f32); 8] = [
            (
                "a block",
                |it| it.block(Vec3::X, Vec3::new(2.0, 1.0, 3.0), RED),
                6.0,
            ),
            (
                "a bevelled box",
                |it| it.bevelled(Vec3::ONE, Vec3::ONE, 0.05, RED),
                0.98,
            ),
            (
                "a turned shape",
                |it| it.turned((Vec3::Y, Vec3::X), &[(0.0, 0.5), (2.0, 0.5)], 48, RED),
                1.57,
            ),
            (
                "a cone",
                |it| it.turned((Vec3::Y, Vec3::Y), &[(0.0, 0.5), (3.0, 0.0)], 48, RED),
                0.785,
            ),
            (
                "a bar",
                |it| it.bar(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0), 0.1, 48, RED),
                0.0544,
            ),
            (
                "a ball",
                |it| it.ball(Vec3::X, Vec3::new(1.0, 2.0, 1.0), 48, &|_| RED),
                1.047,
            ),
            (
                "a hoop",
                |it| it.hoop(&round(Vec3::Y, Vec3::X, (1.0, 1.0), 48), 0.1, 24, RED),
                0.197,
            ),
            (
                "a plate",
                |it| {
                    let outline = [(0.0, 0.0), (0.0, 1.0), (1.0, 1.0), (1.0, 0.0)];
                    it.plate(Vec3::X, &outline, 0.5, (RED, RED));
                },
                0.5,
            ),
        ];
        for (what, make, volume_m3) in shapes {
            let mut solid = Solid::new();
            make(&mut solid);
            assert_faces_out(&solid, what);
            let holds = solid.volume_m3();
            assert!((holds / volume_m3 - 1.0).abs() < 0.03, "{what}: {holds}");
        }
    }

    #[test]
    fn a_pipe_turns_corners() {
        let mut solid = Solid::new();
        let path = [
            Vec3::ZERO,
            Vec3::Y,
            Vec3::new(0.5, 1.5, 0.0),
            Vec3::new(1.5, 1.5, 0.2),
        ];
        solid.pipe(&path, 0.05, 8, RED);
        assert_faces_out(&solid, "a pipe");
    }

    #[test]
    fn a_unit_shape_is_one_unit_each_way() {
        let mut solid = Solid::new();
        solid.bevelled(Vec3::ONE, Vec3::new(4.0, 0.2, 1.0), 0.05, RED);
        let (low, high) = solid.to_unit().bounds();
        assert!((low + Vec3::splat(0.5)).length() < 1e-5);
        assert!((high - Vec3::splat(0.5)).length() < 1e-5);
    }
}
