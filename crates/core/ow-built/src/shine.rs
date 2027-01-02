//! What lamps beside front doors and the windows of shops light after dark.
//!
//! A house has a lantern beside its door. After dark it lights the wall round it, the step and
//! the ground before the door, and the windows of a shop light the pavement before them. That
//! light is laid over what it falls on, each corner as opaque as it is strong, and costs the
//! renderer no light of its own.

use crate::mesh::{BuiltMesh, ROAD_LIFT_M};
use crate::shopfront::shop_windows;
use crate::tile::BuiltTile;
use ow_geo::Geodetic;
use ow_math::{DVec3, hypot};

/// How far the middle of a lantern is from the middle of its door, how high over the step, and how
/// far out from the wall, in metres.
pub(crate) const LANTERN_M: (f64, f64, f64) = (0.92, 1.85, 0.13);
/// How wide and how high it is, in metres, and its lid and foot more than that.
pub(crate) const LANTERN_SIZE_M: (f64, f64) = (0.15, 0.24);
/// How much wall a lantern needs on its side of the door, in metres from the door's middle.
pub(crate) const LANTERN_WALL_M: f64 = 1.15;
/// The share of houses whose lantern is lit at night.
const LIT_SHARE: f64 = 0.72;
/// How far the light of a lantern reaches over its wall, and over the ground, in metres.
const ON_WALL_M: f64 = 2.3;
const ON_GROUND_M: f64 = 3.2;
/// How opaque its light is at most on the wall and on the ground. The glass itself is at 1.
const WALL_OPACITY: f64 = 0.17;
const GROUND_OPACITY: f64 = 0.085;
/// How near the lamp, in metres, the light is half as strong as at the brightest.
const HALF_M: f64 = 0.75;
/// How far the light of a shop's window reaches out over the pavement and to either side of the
/// glass, in metres, and how opaque it is at most.
const SHOP_OUT_M: f64 = 3.6;
const SHOP_ASIDE_M: f64 = 1.1;
const SHOP_OPACITY: f64 = 0.13;
/// How far before the wall the light on it is laid, over a closed door with its frame, and over
/// the ground, over a pavement with its slabs, in metres.
const BEFORE_M: f64 = 0.065;
const OVER_M: f64 = ROAD_LIFT_M + 0.04;
/// How deep the step before a door is and how much wider to each side than the middle, in metres.
const STEP_M: (f64, f64) = (0.8, 0.75);
/// Ground this much lower or higher than the door is not before it, in metres.
const LEVEL_M: f64 = 2.5;
/// Into how many pieces light is laid each way.
const PIECES: usize = 7;

/// The front of a house with a lantern beside its door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LampFront {
    /// A number that tells the house from others.
    pub house: u64,
    /// The middle of the step before its door, in Earth-centred metres.
    pub door: DVec3,
    /// The compass direction the door looks, in radians.
    pub faces_rad: f64,
    /// How far the wall goes to the right of the door of whoever looks out of it, and to the
    /// left, as less than 0, in metres.
    pub wall_m: (f64, f64),
    /// How far the wall goes up from the step, in metres.
    pub high_m: f64,
    /// How light the wall is, from 0 to 1.
    pub light: f32,
}

/// On which side of its door a lantern hangs, for walls that go `right_m` and `left_m` metres from
/// the middle of it: 1 for the right of whoever looks out, -1 for the left. `None` where there is
/// no room for one.
pub(crate) fn lantern_side(right_m: f64, left_m: f64) -> Option<f64> {
    if right_m >= LANTERN_WALL_M {
        Some(1.0)
    } else {
        (left_m >= LANTERN_WALL_M).then_some(-1.0)
    }
}

/// A place by a wall: its origin, and one metre to the right, up and out, seen from inside.
struct By {
    foot: DVec3,
    right: DVec3,
    up: DVec3,
    out: DVec3,
}

impl By {
    fn at(&self, right_m: f64, up_m: f64, out_m: f64) -> DVec3 {
        self.foot + self.right * right_m + self.up * up_m + self.out * out_m
    }

    /// Lays light over a flat piece that goes from `from` to `to`, where `place` says where each
    /// of its places is and `strength` how opaque the light is there. Pieces of which `place`
    /// does not know a corner are left out.
    fn lay(
        mesh: &mut BuiltMesh,
        normal: DVec3,
        (from, to): ((f64, f64), (f64, f64)),
        place: &dyn Fn(f64, f64) -> Option<DVec3>,
        strength: &dyn Fn(f64, f64) -> f64,
    ) {
        let mut before: Option<[Option<u32>; PIECES + 1]> = None;
        for row in 0..=PIECES {
            let b = from.1 + (to.1 - from.1) * row as f64 / PIECES as f64;
            let here: [Option<u32>; PIECES + 1] = std::array::from_fn(|column| {
                let a = from.0 + (to.0 - from.0) * column as f64 / PIECES as f64;
                let opacity = strength(a, b).clamp(0.0, 1.0) as f32;
                mesh.vertex(place(a, b)?, normal, [1.0, 1.0, 1.0, opacity])
            });
            if let Some(below) = before {
                for (low, high) in below.windows(2).zip(here.windows(2)) {
                    if let ([a, b], [d, c]) = (low, high) {
                        mesh.join([*a, *b, *c]);
                        mesh.join([*a, *c, *d]);
                    }
                }
            }
            before = Some(here);
        }
    }
}

/// How much of a light is left `away_m` metres from it that ends after `reach_m`.
fn left_of(away_m: f64, reach_m: f64) -> f64 {
    let near = away_m / HALF_M;
    let end = (1.0 - (away_m / reach_m) * (away_m / reach_m)).max(0.0);
    end * end / (1.0 + near * near)
}

/// Where the ground is under a place, in Earth-centred metres, as far as it is known.
type Ground<'a> = &'a dyn Fn(f64, f64) -> Option<f64>;

fn on_ground(at: DVec3, level_m: f64, ground: Ground<'_>) -> Option<DVec3> {
    let at = Geodetic::from_ecef(at);
    let height_m = ground(at.latitude_rad, at.longitude_rad)? + OVER_M;
    ((height_m - level_m).abs() < LEVEL_M)
        .then(|| Geodetic::new(at.latitude_rad, at.longitude_rad, height_m).to_ecef())
}

fn add_lantern(mesh: &mut BuiltMesh, front: &LampFront, ground: Ground<'_>) {
    let Some(side) = lantern_side(front.wall_m.0, -front.wall_m.1) else {
        return;
    };
    // The numbers of houses are mixed well, and the last bits are as good as any.
    if (front.house % 1_000) as f64 >= LIT_SHARE * 1_000.0 {
        return;
    }
    let door = Geodetic::from_ecef(front.door);
    let frame = ow_geo::LocalFrame::at(door);
    let (sin, cos) = front.faces_rad.sin_cos();
    let way =
        |east: f64, up: f64, north: f64| frame.to_world(DVec3::new(east, up, -north)) - front.door;
    let by = By {
        foot: front.door,
        right: way(cos, 0.0, -sin),
        up: way(0.0, 1.0, 0.0),
        out: way(sin, 0.0, cos),
    };
    let (aside_m, up_m, out_m) = (LANTERN_M.0 * side, LANTERN_M.1, LANTERN_M.2);
    // The glass, a little larger than the dark one.
    let (half_m, high_m) = (LANTERN_SIZE_M.0 * 0.53, LANTERN_SIZE_M.1 * 0.5);
    let white = [1.0, 1.0, 1.0, 1.0];
    for (right, out) in [(0.0, 1.0), (1.0, 0.0), (-1.0, 0.0)] {
        let corner = |along: f64, up: f64| {
            // Along is to the left of whoever looks at it from inside, so that it faces out.
            by.at(
                aside_m + (right - along * out) * half_m,
                up_m + up * high_m,
                out_m + (out + along * right) * half_m,
            )
        };
        let corners = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        mesh.quad(corners, white);
    }
    let light = f64::from(front.light.clamp(0.0, 1.0));
    let on_wall = (
        ((aside_m - ON_WALL_M).max(front.wall_m.1), 0.0),
        (
            (aside_m + ON_WALL_M).min(front.wall_m.0),
            (up_m + ON_WALL_M).min(front.high_m),
        ),
    );
    // Right is to the left of whoever looks at the wall, so the piece is laid from there.
    let turned = ((-on_wall.1.0, on_wall.0.1), (-on_wall.0.0, on_wall.1.1));
    By::lay(
        mesh,
        by.out,
        turned,
        &|left, up| Some(by.at(-left, up, BEFORE_M)),
        &|left, up| WALL_OPACITY * light * left_of(hypot(-left - aside_m, up - up_m), ON_WALL_M),
    );
    let on_floor = |right: f64, out: f64| {
        GROUND_OPACITY * left_of(hypot(right - aside_m, out - out_m) * 0.6, ON_GROUND_M * 0.6)
    };
    By::lay(
        mesh,
        by.up,
        ((-STEP_M.1, BEFORE_M), (STEP_M.1, STEP_M.0)),
        &|right, out| Some(by.at(right, 0.012, out)),
        &on_floor,
    );
    By::lay(
        mesh,
        by.up,
        (
            (aside_m - ON_GROUND_M, BEFORE_M),
            (aside_m + ON_GROUND_M, ON_GROUND_M),
        ),
        &|right, out| on_ground(by.at(right, 0.0, out), door.height_m, ground),
        &on_floor,
    );
}

fn add_shop_light(
    mesh: &mut BuiltMesh,
    (middle, right, up): (DVec3, DVec3, DVec3),
    ground: Ground<'_>,
) {
    let half_m = right.length();
    let Some(right) = (half_m > 0.1).then(|| right * (1.0 / half_m)) else {
        return;
    };
    let up = up.normalize_or(DVec3::Y);
    let out = right.cross(up);
    let level_m = Geodetic::from_ecef(middle).height_m - 1.4;
    let wide_m = half_m + SHOP_ASIDE_M;
    By::lay(
        mesh,
        up,
        ((-wide_m, 0.1), (wide_m, SHOP_OUT_M)),
        &|across, out_m| on_ground(middle + right * -across + out * out_m, level_m, ground),
        &|across, out_m| {
            let past_m = (across.abs() - half_m).max(0.0);
            // The sill keeps the light off the ground right under it.
            let from_sill = (out_m / 0.7).min(1.0);
            let share = left_of(
                hypot(past_m * 1.6, (out_m - 0.7).max(0.0) * 0.7),
                SHOP_OUT_M * 0.68,
            );
            SHOP_OPACITY * from_sill * share
        },
    );
}

/// The light that the lanterns of those houses and the windows of a tile's shops throw on walls
/// and on the ground, and the glass of the lanterns, as a mesh whose corners are the more opaque
/// the brighter it is there. `ground` gives the height of the ground as it is drawn at a latitude
/// and longitude in radians, in metres above the ellipsoid; where it is not known there is none.
pub fn shine_mesh(tile: &BuiltTile, fronts: &[LampFront], ground: Ground<'_>) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    for window in shop_windows(tile) {
        add_shop_light(&mut mesh, (window.middle, window.right, window.up), ground);
    }
    for front in fronts {
        add_lantern(&mut mesh, front, ground);
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    fn front() -> LampFront {
        LampFront {
            house: 3,
            door: Geodetic::from_degrees(34.0, -118.5, 20.0).to_ecef(),
            faces_rad: 0.7,
            wall_m: (4.0, -3.0),
            high_m: 3.1,
            light: 0.7,
        }
    }

    /// The triangles of a mesh: the middle of each in Earth-centred metres, which way it faces and
    /// the way its corners say.
    fn faces(mesh: &BuiltMesh) -> Vec<(DVec3, Vec3, Vec3)> {
        let corner = |index: &u32| Vec3::from_array(mesh.positions[*index as usize]);
        let triangles = mesh.indices.chunks(3);
        triangles
            .map(|of| {
                let [a, b, c] = [corner(&of[0]), corner(&of[1]), corner(&of[2])];
                let middle = mesh.center + ((a + b + c) * (1.0 / 3.0)).as_dvec3();
                let normal = Vec3::from_array(mesh.normals[of[0] as usize]);
                (middle, (b - a).cross(c - a).normalize_or(Vec3::Y), normal)
            })
            .collect()
    }

    #[test]
    fn a_lantern_lights_its_wall_and_the_ground_and_all_of_it_faces_out() {
        let tile = BuiltTile::empty(sample().id);
        let front = front();
        let mesh = shine_mesh(&tile, &[front], &|_, _| Some(19.9));
        assert!(!mesh.is_empty());
        let up = front.door.normalize_or(DVec3::Y);
        for (at, faces, says) in faces(&mesh) {
            assert!(faces.dot(says) > 0.99, "{faces:?} {says:?}");
            let over_m = (at - front.door).dot(up);
            assert!((-0.2..=front.high_m).contains(&over_m), "{over_m}");
        }
        let brightest = |from: f32, to: f32| {
            let all = mesh.colors.iter().map(|color| color[3]);
            all.filter(|it| (from..to).contains(it)).count()
        };
        assert!(brightest(0.02, 0.2) > 10 && brightest(0.2, 0.99) == 0);
        // One that is not lit, and one with no room beside its door.
        for dark in [
            LampFront {
                house: 999,
                ..front
            },
            LampFront {
                wall_m: (0.9, -0.9),
                ..front
            },
        ] {
            assert!(shine_mesh(&tile, &[dark], &|_, _| Some(19.9)).is_empty());
        }
    }

    #[test]
    fn light_falls_out_of_the_windows_of_shops_where_the_ground_is_known() {
        let mut tile = sample();
        // Wide enough for windows on both sides of the door.
        tile.places.truncate(1);
        let windows = shop_windows(&tile);
        assert!(!windows.is_empty());
        let level_m = Geodetic::from_ecef(windows[0].middle).height_m - 1.4;
        let lit = shine_mesh(&tile, &[], &|_, _| Some(level_m));
        assert!(
            faces(&lit)
                .iter()
                .all(|(_, faces, says)| faces.dot(*says) > 0.99)
        );
        assert!(lit.triangle_count() >= PIECES * PIECES * 2);
        assert_eq!(shine_mesh(&tile, &[], &|_, _| None).triangle_count(), 0);
    }
}
