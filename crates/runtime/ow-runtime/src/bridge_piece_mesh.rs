//! A piece of a bridge that has come down: the deck with the road on it, what is left of the
//! walls beside it, and steel that sticks out where it broke.

use crate::primitives::{push_box, shade};
use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

/// How high the walls beside the road on a part are, and how thick, in metres.
pub(crate) const PARAPET_M: (f32, f32) = (1.0, 0.25);

const CONCRETE: [f32; 4] = [0.37, 0.35, 0.31, 1.0];
const WALL: [f32; 4] = [0.49, 0.47, 0.41, 1.0];
const BROKEN: [f32; 4] = [0.27, 0.25, 0.22, 1.0];
const ASPHALT: [f32; 4] = [0.055, 0.055, 0.058, 1.0];
const PAVED: [f32; 4] = [0.4, 0.39, 0.36, 1.0];
const PAINT: [f32; 4] = [0.6, 0.42, 0.06, 1.0];
const STEEL: [f32; 4] = [0.16, 0.08, 0.045, 1.0];
/// How much of the deck beside the road is a pavement, and how far the road stands out of it
/// where it is drawn, in metres.
const BESIDE_M: f32 = 1.9;
const LIFT_M: f32 = 0.012;
/// How long the dashes along the middle of a road are and how far apart they begin, in metres.
const DASH_M: (f32, f32) = (3.0, 9.0);
/// How far apart along the break the steel sticks out, how thick it is and how far it does at
/// the most, in metres.
const STEEL_EVERY_M: f32 = 0.55;
const STEEL_M: (f32, f32) = (0.035, 0.9);
/// How long the pieces of wall are between which one is missing now and then, in metres.
const WALL_EVERY_M: f32 = 2.0;

/// Adds such a piece, as wide, as thick and as long as `size`, with its road at height zero and
/// along Z.
pub(crate) fn push_bridge_piece(mesh: &mut MeshData, size: Vec3, is_path: bool) {
    let (wide, thick, long) = (size.x, size.y, size.z);
    // The same piece looks the same each time.
    let mut rng = SeededRng::new(u64::from((long * 100.0) as u32) ^ 0x6272);
    let deck = Vec3::new(0.0, -thick * 0.5, 0.0);
    push_box(mesh, deck, size, CONCRETE);
    for end in [-1.0_f32, 1.0] {
        // Where it broke it is rough and darker.
        let steps = (wide / 1.1).ceil().max(1.0);
        for number in 0..steps as u16 {
            let each = wide / steps;
            let across = (f32::from(number) + 0.5) * each - wide * 0.5;
            let out = rng.range(0.05, 0.34) as f32;
            let high = thick * rng.range(0.45, 0.95) as f32;
            push_box(
                mesh,
                Vec3::new(across, -thick + high * 0.5 + 0.01, end * (long + out) * 0.5),
                Vec3::new(each * 0.98, high, out),
                shade(BROKEN, rng.range(0.8, 1.2) as f32),
            );
        }
        let bars = (wide / STEEL_EVERY_M).floor().max(1.0);
        for number in 0..bars as u16 {
            let across = (f32::from(number) + 0.5) * wide / bars - wide * 0.5;
            let out = STEEL_M.1 * rng.range(0.35, 1.0) as f32;
            let up = -thick * rng.range(0.2, 0.8) as f32;
            push_box(
                mesh,
                Vec3::new(across, up, end * (long + out) * 0.5),
                Vec3::new(STEEL_M.0, STEEL_M.0, out),
                STEEL,
            );
        }
    }
    let (wall_high, wall_wide) = PARAPET_M;
    let walls = (long / WALL_EVERY_M).round().max(1.0);
    for side in [-1.0_f32, 1.0] {
        for number in 0..walls as u16 {
            let each = long / walls;
            let along = (f32::from(number) + 0.5) * each - long * 0.5;
            // Here and there the top has come off.
            let high = wall_high * if rng.chance(0.18) { 0.35 } else { 1.0 };
            push_box(
                mesh,
                Vec3::new(side * (wide - wall_wide) * 0.5, high * 0.5, along),
                Vec3::new(wall_wide, high, each * 0.992),
                WALL,
            );
        }
    }
    let road_wide = if is_path {
        wide - wall_wide * 2.0
    } else {
        (wide - BESIDE_M * 2.0).max(wide * 0.6)
    };
    let top = |mesh: &mut MeshData, (across, along): (f32, f32), flat: (f32, f32), up, color| {
        push_box(
            mesh,
            Vec3::new(across, up, along),
            Vec3::new(flat.0, LIFT_M, flat.1),
            color,
        );
    };
    let surface = if is_path { PAVED } else { ASPHALT };
    top(mesh, (0.0, 0.0), (road_wide, long), LIFT_M * 0.5, surface);
    if !is_path {
        let begins = -long * 0.5 + DASH_M.0;
        let dashes = ((long - DASH_M.0) / DASH_M.1).ceil().max(0.0);
        for number in 0..dashes as u16 {
            let along = begins + f32::from(number) * DASH_M.1;
            top(mesh, (0.0, along), (0.12, DASH_M.0), LIFT_M, PAINT);
        }
        // Cracks across the road.
        for _ in 0..(long / 4.0) as u16 {
            let along = rng.range(-0.46, 0.46) as f32 * long;
            let across = rng.range(-0.25, 0.25) as f32 * road_wide;
            let crack = (road_wide * rng.range(0.3, 0.5) as f32, 0.05);
            top(
                mesh,
                (across, along),
                crack,
                LIFT_M * 1.2,
                shade(ASPHALT, 0.25),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_as_large_as_it_is_solid_but_for_its_steel() {
        for is_path in [false, true] {
            let mut mesh = MeshData::default();
            let size = Vec3::new(12.0, 0.9, 19.0);
            push_bridge_piece(&mut mesh, size, is_path);
            let most = |of: usize| {
                let all = mesh.positions.iter().map(|at| at[of].abs());
                all.fold(0.0, f32::max)
            };
            assert!((most(0) - 6.0).abs() < 1e-3);
            assert!((most(1) - 1.0).abs() < 1e-3);
            assert!((9.5..10.5).contains(&most(2)));
            assert!(mesh.indices.len() / 3 < 3_000);
        }
    }
}
