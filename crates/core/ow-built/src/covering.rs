//! What pitched roofs are covered with: shingles, or tiles of clay.
//!
//! Both are pictures under those of the walls, as wide as all of them, and
//! are multiplied into the roof's own colour. A face of a roof is cut where
//! the picture begins again, and lies on it so that the courses run level.

use crate::facade::{ALL_CELLS, CELL_PX, Dot, WALL_CELLS, cell_uv, shaded};
use crate::mesh::BuiltMesh;
use ow_math::DVec3;

/// How many cells high each picture is, so that most faces are not cut.
pub(crate) const CELLS_HIGH: u32 = 2;
/// How high and how wide a pixel of the picture is on a roof, in metres.
const PIXEL_M: f64 = 0.025;
/// How high a course of shingles is and how wide a shingle, in pixels.
const COURSE_PX: u32 = 8;
const SHINGLE_PX: u32 = 16;
/// How high a course of clay tiles is and how wide a tile, in pixels.
const TILE_COURSE_PX: u32 = 16;
const TILE_PX: u32 = 8;
/// How much of its colour a roof keeps under the picture, of 255.
const KEEPS: u8 = 224;
/// How much one shingle or tile differs from the next, as a share.
const APART: f64 = 0.2;
/// How dark the lower edge of a course is, and the valley between two rows of tiles, as shares.
const EDGE: f64 = -0.32;
const VALLEY: f64 = -0.34;
/// How much brighter the crown of a tile is, as a share.
const CROWN: f64 = 0.12;
/// How much further out the foot of a shingle is than its top, the crown of a tile than the
/// valley beside it, and the foot of a tile than its top, in centimetres.
const SHINGLE_OUT_CM: f64 = 1.2;
const CROWN_OUT_CM: f64 = 3.0;
const TILE_FOOT_OUT_CM: f64 = 1.0;
/// How much brighter a roof's own colour is under the picture, so that it is as bright from far
/// away, where it has none.
const MADE_UP: f32 = 1.3;
/// A roof whose red is this much over its blue, both of 255, is of clay.
const CLAY_FROM: u8 = 36;
/// The smallest piece of a face that is drawn, in square metres.
const SMALLEST_M2: f64 = 1e-4;

/// What a pitched roof is covered with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Covering {
    /// Flat shingles, each course over the next.
    Shingles,
    /// Round tiles of clay in rows down the slope.
    Clay,
}

impl Covering {
    /// Both, in the order their pictures are under one another.
    pub(crate) const ALL: [Self; 2] = [Self::Shingles, Self::Clay];

    /// What a roof of a colour, as sRGB, is covered with.
    pub(crate) fn of([red, _, blue]: [u8; 3]) -> Self {
        if red.saturating_sub(blue) >= CLAY_FROM {
            Self::Clay
        } else {
            Self::Shingles
        }
    }

    /// The pixel so far across the whole picture and down this one, `grain` brighter.
    pub(crate) fn dot(self, x: u32, y: u32, grain: f64) -> Dot {
        // A number from 0 to 1 for each piece, the same each time.
        let own = |column: u32, course: u32| {
            (f64::from(column) * 0.754_877 + f64::from(course) * 0.569_84 + 0.31).fract()
        };
        let (brighter, out_cm) = match self {
            Self::Shingles => {
                let course = y / COURSE_PX;
                // No two courses have their joints in line.
                let shifted = x + (course * 7) % SHINGLE_PX;
                let column = shifted / SHINGLE_PX % (ALL_CELLS * CELL_PX / SHINGLE_PX);
                let is_joint = shifted.is_multiple_of(SHINGLE_PX);
                let brighter = match y % COURSE_PX {
                    7 => EDGE,
                    _ if is_joint => EDGE * 0.6,
                    _ => (own(column, course) - 0.5) * APART,
                };
                let leans = f64::from(y % COURSE_PX) / f64::from(COURSE_PX - 1);
                let thick = 0.6 + 0.8 * own(column, course);
                let out_cm = SHINGLE_OUT_CM * leans * thick;
                (brighter, if is_joint { 0.0 } else { out_cm })
            }
            Self::Clay => {
                let (column, course) = (x / TILE_PX, y / TILE_COURSE_PX);
                let across = f64::from(x % TILE_PX) / f64::from(TILE_PX - 1) * 2.0 - 1.0;
                let round = CROWN + (VALLEY - CROWN) * across * across;
                let foot = if y % TILE_COURSE_PX >= TILE_COURSE_PX - 2 {
                    EDGE
                } else {
                    0.0
                };
                let leans = f64::from(y % TILE_COURSE_PX) / f64::from(TILE_COURSE_PX - 1);
                (
                    round + foot + (own(column, course) - 0.5) * APART,
                    CROWN_OUT_CM * (0.5 - across * across) + TILE_FOOT_OUT_CM * leans,
                )
            }
        };
        shaded([KEEPS; 3], brighter + grain).out(out_cm)
    }

    /// The texture coordinates of a place `across` the picture and `up` from its foot, each a
    /// share from 0 to 1.
    fn uv(self, across: f64, up: f64) -> [f32; 2] {
        let number = f64::from(self == Self::Clay);
        // Half a pixel stays clear of the pictures over and under it.
        let edge = 0.5 / f64::from(CELLS_HIGH * CELL_PX);
        let down = (1.0 - up).clamp(edge, 1.0 - edge);
        let side = f64::from(ALL_CELLS);
        cell_uv(
            across * side,
            f64::from(WALL_CELLS) + (number + down) * f64::from(CELLS_HIGH),
        )
    }
}

/// The outside of a roof.
pub(crate) struct Skin {
    /// Its colour, linear.
    pub(crate) color: [f32; 4],
    /// What covers it, or `None` for a roof only seen from far away.
    pub(crate) covering: Option<Covering>,
    /// A point of the building, in Earth-centred metres, that courses are counted from.
    pub(crate) from: DVec3,
    /// The way up there.
    pub(crate) up: DVec3,
    /// What it is like where it reaches out past the walls.
    pub(crate) eaves: Eaves,
}

/// How a pitched roof ends past the walls.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Eaves {
    /// How far it reaches out past the walls, and past those under a gable, in metres.
    pub(crate) out_m: f64,
    pub(crate) rake_m: f64,
    /// The paint of the boards along its edges, linear, or `None` where it has none.
    pub(crate) boards: Option<[f32; 4]>,
    /// Whether the ends of the rafters show under it.
    pub(crate) has_rafters: bool,
}

impl Eaves {
    /// Those of a roof of no style.
    pub(crate) const PLAIN: Self = Self {
        out_m: 0.5,
        rake_m: 0.0,
        boards: None,
        has_rafters: false,
    };
}

/// A place on a face: metres along its foot and up its slope.
type OnFace = (f64, f64);

/// The part of a convex face from one to another value of what `side` gives.
fn cut(face: &[OnFace], side: impl Fn(&OnFace) -> f64, (least, most): (f64, f64)) -> Vec<OnFace> {
    let clip = |face: &[OnFace], over: &dyn Fn(&OnFace) -> f64| -> Vec<OnFace> {
        let mut kept = Vec::with_capacity(face.len() + 1);
        for (from, to) in face.iter().zip(face.iter().cycle().skip(1)) {
            let (a, b) = (over(from), over(to));
            if a >= 0.0 {
                kept.push(*from);
            }
            if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                let share = a / (a - b);
                kept.push((
                    from.0 + (to.0 - from.0) * share,
                    from.1 + (to.1 - from.1) * share,
                ));
            }
        }
        kept
    };
    let above = clip(face, &|at| side(at) - least);
    clip(&above, &|at| most - side(at))
}

/// Twice the area of a flat face, in square metres.
fn twice_area_m2(face: &[OnFace]) -> f64 {
    let ahead = face.iter().cycle().skip(1);
    face.iter()
        .zip(ahead)
        .map(|(a, b)| a.0 * b.1 - a.1 * b.0)
        .sum()
}

impl Skin {
    /// Adds a flat convex face of the roof, its corners in Earth-centred metres and
    /// counter-clockwise from outside.
    pub(crate) fn face(&self, mesh: &mut BuiltMesh, corners: &[DVec3]) {
        let ahead = corners.iter().cycle().skip(1);
        let local = |at: &DVec3| *at - self.from;
        let turned = corners
            .iter()
            .zip(ahead)
            .fold(DVec3::ZERO, |sum, (a, b)| sum + local(a).cross(local(b)));
        let Some(normal) = turned.try_normalize() else {
            return;
        };
        let level = self.up.cross(normal).try_normalize();
        let Some((covering, along)) = self.covering.zip(level) else {
            self.piece(mesh, normal, corners.iter().map(|at| (*at, None)));
            return;
        };
        let slope = normal.cross(along);
        let out_m = corners.first().map_or(0.0, |at| local(at).dot(normal));
        let face: Vec<OnFace> = corners
            .iter()
            .map(|at| (local(at).dot(along), local(at).dot(slope)))
            .collect();
        let (wide_m, high_m) = (
            f64::from(ALL_CELLS * CELL_PX) * PIXEL_M,
            f64::from(CELLS_HIGH * CELL_PX) * PIXEL_M,
        );
        // Which turns of the picture a face is on. A hair is no turn of its own.
        let turns = |side: fn(&OnFace) -> f64, of_m: f64| {
            let least = face.iter().map(side).fold(f64::INFINITY, f64::min);
            let most = face.iter().map(side).fold(f64::NEG_INFINITY, f64::max);
            let first = ((least + 1e-3) / of_m).floor() as i32;
            let last = ((most - 1e-3) / of_m).floor() as i32;
            first..=last.max(first)
        };
        for column in turns(|at| at.0, wide_m) {
            let left = f64::from(column) * wide_m;
            let strip = cut(&face, |at| at.0, (left, left + wide_m));
            for row in turns(|at| at.1, high_m) {
                let foot = f64::from(row) * high_m;
                let piece = cut(&strip, |at| at.1, (foot, foot + high_m));
                if twice_area_m2(&piece) < 2.0 * SMALLEST_M2 {
                    continue;
                }
                let places = piece.iter().map(|at| {
                    let place = self.from + along * at.0 + slope * at.1 + normal * out_m;
                    let uv = covering.uv((at.0 - left) / wide_m, (at.1 - foot) / high_m);
                    (place, Some(uv))
                });
                self.piece(mesh, normal, places);
            }
        }
    }

    /// Adds one convex piece, its corners sharing one normal.
    fn piece(
        &self,
        mesh: &mut BuiltMesh,
        normal: DVec3,
        places: impl Iterator<Item = (DVec3, Option<[f32; 2]>)>,
    ) {
        mesh.bare_from_here();
        let [red, green, blue, alpha] = self.color;
        let made_up = |channel: f32| (channel * MADE_UP).min(1.0);
        let mut corners = Vec::new();
        for (place, uv) in places {
            let color = match uv {
                Some(_) => [made_up(red), made_up(green), made_up(blue), alpha],
                None => self.color,
            };
            corners.push(mesh.vertex(place, normal, color));
            if let Some(uv) = uv {
                mesh.uvs.push(uv);
            }
        }
        mesh.bare_from_here();
        if let Some((first, rest)) = corners.split_first() {
            for pair in rest.windows(2) {
                if let [b, c] = pair {
                    mesh.join([*first, *b, *c]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::facade::facade_pictures;
    use crate::tile::tests::sample;

    fn skin(covering: Option<Covering>) -> (BuiltMesh, Skin) {
        let mesh = BuiltMesh::new(&sample());
        let skin = Skin {
            color: [0.4, 0.3, 0.2, 1.0],
            covering,
            from: mesh.center,
            up: DVec3::Y,
            eaves: Eaves::PLAIN,
        };
        (mesh, skin)
    }

    fn area_m2(mesh: &BuiltMesh) -> f32 {
        let at = |index: u32| ow_math::Vec3::from_array(mesh.positions[index as usize]);
        let all = mesh.indices.as_chunks::<3>().0.iter();
        all.map(|corners| {
            let [a, b, c] = corners.map(at);
            let turned = (b - a).cross(c - a);
            let normal = ow_math::Vec3::from_array(mesh.normals[corners[0] as usize]);
            assert!(turned.dot(normal) > 0.0);
            turned.length() / 2.0
        })
        .sum()
    }

    #[test]
    fn a_face_is_cut_where_the_picture_begins_again_and_covered_once() {
        for covering in Covering::ALL {
            let (mut mesh, skin) = skin(Some(covering));
            let at = |x: f64, up: f64, z: f64| mesh.center + DVec3::new(x, up, z);
            // A slope of 60 by 10 metres, seen from the south.
            let face = [
                at(-30.0, 0.0, 8.0),
                at(30.0, 0.0, 8.0),
                at(30.0, 6.0, 0.0),
                at(-30.0, 6.0, 0.0),
            ];
            skin.face(&mut mesh, &face);
            assert_eq!(mesh.uvs.len(), mesh.positions.len());
            assert!((area_m2(&mesh) - 600.0).abs() < 0.1);
            let number = f64::from(covering == Covering::Clay);
            let strip = [number, number + 1.0]
                .map(|down| cell_uv(0.0, f64::from(WALL_CELLS) + down * 2.0)[1]);
            for uv in &mesh.uvs {
                assert!((0.0..=1.0).contains(&uv[0]) && (strip[0]..=strip[1]).contains(&uv[1]));
            }
        }
    }

    #[test]
    fn a_roof_from_far_away_and_a_flat_one_have_no_picture() {
        let (mut mesh, plain) = skin(None);
        let at = |x: f64, up: f64, z: f64| mesh.center + DVec3::new(x, up, z);
        let slope = [at(0.0, 0.0, 8.0), at(9.0, 0.0, 8.0), at(4.0, 6.0, 0.0)];
        let flat = [at(0.0, 0.0, 8.0), at(9.0, 0.0, 8.0), at(4.0, 0.0, 0.0)];
        plain.face(&mut mesh, &slope);
        let (_, covered) = skin(Some(Covering::Clay));
        covered.face(&mut mesh, &flat);
        covered.face(&mut mesh, &[slope[0]; 3]);
        assert_eq!(mesh.triangle_count(), 2);
        assert!(mesh.uvs.iter().all(|uv| *uv == crate::BARE_WALL_UV));
    }

    #[test]
    fn red_roofs_are_of_clay_and_the_pictures_are_about_as_bright_as_each_other() {
        assert_eq!(Covering::of([146, 100, 78]), Covering::Clay);
        assert_eq!(Covering::of([120, 116, 112]), Covering::Shingles);
        let pictures = facade_pictures();
        let wide = pictures.width_px as usize;
        for (number, _) in Covering::ALL.iter().enumerate() {
            let size = (CELLS_HIGH * CELL_PX) as usize * wide * 4;
            let from = (ALL_CELLS * CELL_PX) as usize * wide * 4 + number * size;
            let strip = &pictures.color[from..from + size];
            let sum: u64 = strip.iter().step_by(4).map(|red| u64::from(*red)).sum();
            let mean = sum as f64 / (strip.len() / 4) as f64;
            assert!((195.0..230.0).contains(&mean), "{number}: {mean}");
        }
    }
}
