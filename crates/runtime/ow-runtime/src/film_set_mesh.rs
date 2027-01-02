//! What a film crew sets up in a street: a painted wall to play before, a camera on
//! rails, two lamps on stands and a screen to watch the picture on.

use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

const METAL: [f32; 4] = [0.35, 0.35, 0.37, 1.0];
const BLACK: [f32; 4] = [0.025, 0.025, 0.03, 1.0];
const GLASS: [f32; 4] = [0.05, 0.07, 0.12, 1.0];
const WOOD: [f32; 4] = [0.35, 0.24, 0.13, 1.0];
const LIT: [f32; 4] = [1.0, 0.93, 0.78, 1.0];
/// How thick the painted wall is, and how far from the back it stands, in metres.
const WALL_M: f32 = 0.1;
const WALL_IN_M: f32 = 0.5;
/// How high the camera's lens is, and how far from the front the rails lie, in metres.
const LENS_UP_M: f32 = 1.5;
const RAILS_IN_M: f32 = 0.9;
/// How far from the sides the lamps stand, in metres.
const LAMPS_IN_M: f32 = 0.5;

/// The solid parts of a film set `size` metres large, as boxes: the middle of each from
/// the ground under the set's, and its size, in metres. They are the painted wall, the
/// camera, the two lamps and the screen.
pub(crate) fn film_set_solids(size: Vec3) -> [(Vec3, Vec3); 5] {
    let lamp = |side: f32| {
        (
            Vec3::new(
                side * (size.x * 0.5 - LAMPS_IN_M),
                size.y * 0.45,
                -size.z * 0.12,
            ),
            Vec3::new(0.35, size.y * 0.9, 0.35),
        )
    };
    let rails_z = -size.z * 0.5 + RAILS_IN_M;
    [
        (
            Vec3::new(0.0, size.y * 0.5, size.z * 0.5 - WALL_IN_M),
            Vec3::new(size.x * 0.66, size.y, WALL_M),
        ),
        (
            Vec3::new(0.7, LENS_UP_M * 0.55, rails_z),
            Vec3::new(0.7, LENS_UP_M * 1.1, 0.7),
        ),
        lamp(-1.0),
        lamp(1.0),
        (Vec3::new(-1.1, 0.6, rails_z), Vec3::new(0.62, 1.2, 0.3)),
    ]
}

/// Adds a film set `size` metres large with its open side towards -Z. Its painted wall
/// has the colour.
pub(crate) fn push_film_set(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let up = Vec3::new(0.0, floor, 0.0);
    let [wall, camera, lamps @ .., screen] = film_set_solids(size);
    let mut put = |at: Vec3, size_m: Vec3, dyed: [f32; 4]| push_box(mesh, up + at, size_m, dyed);

    // The front of a house, painted: a door, two windows and a ledge, held up behind.
    put(wall.0, wall.1, color);
    let face_z = wall.0.z - WALL_M * 0.5 - 0.01;
    let (wide_m, high_m) = (wall.1.x, wall.1.y);
    put(
        Vec3::new(0.0, high_m * 0.36, face_z),
        Vec3::new(0.95, high_m * 0.72, 0.02),
        shade(color, 0.35),
    );
    for side in [-1.0, 1.0] {
        let x = side * wide_m * 0.33;
        put(
            Vec3::new(x, high_m * 0.55, face_z),
            Vec3::new(0.95, 1.05, 0.02),
            LIT,
        );
        put(
            Vec3::new(x, high_m * 0.55, face_z - 0.01),
            Vec3::new(0.85, 0.95, 0.02),
            GLASS,
        );
        put(
            Vec3::new(x, high_m * 0.45, wall.0.z + 0.35),
            Vec3::new(0.07, high_m * 0.9, 0.07),
            WOOD,
        );
    }
    put(
        Vec3::new(0.0, high_m - 0.12, face_z - 0.05),
        Vec3::new(wide_m, 0.16, 0.14),
        shade(color, 0.6),
    );

    // The camera on its rails.
    for z in [-0.28, 0.28] {
        put(
            Vec3::new(0.35, 0.04, camera.0.z + z),
            Vec3::new(size.x * 0.55, 0.05, 0.05),
            METAL,
        );
    }
    let on = Vec3::new(camera.0.x, 0.0, camera.0.z);
    for (at, size_m, dyed) in [
        // Its trolley and the column on it.
        (Vec3::new(0.0, 0.18, 0.0), Vec3::new(0.75, 0.12, 0.7), BLACK),
        (Vec3::new(0.0, 0.7, 0.0), Vec3::new(0.12, 1.1, 0.12), METAL),
        // The camera, its lens, the shade before that, and the reel on top.
        (
            Vec3::new(0.0, LENS_UP_M, -0.05),
            Vec3::new(0.2, 0.26, 0.5),
            BLACK,
        ),
        (
            Vec3::new(0.0, LENS_UP_M, 0.3),
            Vec3::new(0.13, 0.13, 0.22),
            METAL,
        ),
        (
            Vec3::new(0.0, LENS_UP_M, 0.44),
            Vec3::new(0.3, 0.22, 0.06),
            BLACK,
        ),
        (
            Vec3::new(0.0, LENS_UP_M + 0.23, -0.1),
            Vec3::new(0.09, 0.22, 0.42),
            BLACK,
        ),
    ] {
        put(on + at, size_m, dyed);
    }

    // The lamps, with their light towards the wall.
    for (at, size_m) in lamps {
        let foot = Vec3::new(at.x, 0.0, at.z);
        put(
            foot + Vec3::Y * (size_m.y * 0.5),
            Vec3::new(0.06, size_m.y, 0.06),
            METAL,
        );
        put(foot + Vec3::Y * 0.03, Vec3::new(0.85, 0.05, 0.05), METAL);
        put(foot + Vec3::Y * 0.03, Vec3::new(0.05, 0.05, 0.85), METAL);
        let head = foot + Vec3::Y * size_m.y;
        put(head, Vec3::new(0.7, 0.5, 0.2), BLACK);
        put(
            head + Vec3::new(0.0, 0.0, 0.11),
            Vec3::new(0.62, 0.42, 0.03),
            LIT,
        );
    }

    // The screen on its cart, seen from the front.
    let (at, size_m) = screen;
    put(Vec3::new(at.x, 0.4, at.z), Vec3::new(0.5, 0.8, 0.28), METAL);
    put(
        Vec3::new(at.x, 0.98, at.z),
        Vec3::new(size_m.x, 0.38, 0.06),
        BLACK,
    );
    put(
        Vec3::new(at.x, 0.98, at.z - 0.035),
        Vec3::new(size_m.x - 0.06, 0.32, 0.01),
        shade(color, 0.7),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_set_stays_within_its_size_and_leaves_room_to_play() {
        let size = Vec3::new(7.0, 3.2, 4.5);
        let mut mesh = MeshData::default();
        push_film_set(&mut mesh, size, 0.0, [0.5, 0.4, 0.3, 1.0]);
        for at in &mesh.positions {
            assert!(at[0].abs() <= size.x * 0.5 && at[2].abs() <= size.z * 0.5);
            assert!((-0.01..=size.y + 0.3).contains(&at[1]));
        }
        for (at, size_m) in film_set_solids(size) {
            let is_in_middle = at.x.abs() < size_m.x * 0.5 + 1.0 && at.z.abs() < size_m.z * 0.5;
            assert!(!is_in_middle, "something stands where they play: {at:?}");
        }
    }
}
