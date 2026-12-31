//! What there is to see of things nobody planned: the signs and the cloth of a march, a cluster
//! of bees, and a road that cracks and falls in.

use crate::car_mesh::push_face;
use crate::occasion_mesh::push_turned;
use crate::primitives::{push_box, shade};
use ow_agents::Cause;
use ow_destruction::{SINKHOLE_CORNERS, sinkhole_edge};
use ow_math::{SeededRng, Vec3, wrap_angle};
use ow_port_render::MeshData;

/// The width, height and depth of the cloth of a march with its poles, in metres.
pub(crate) const BANNER_M: Vec3 = Vec3::new(3.5, 2.1, 0.06);
/// The same of a cluster of bees.
pub(crate) const BEES_M: Vec3 = Vec3::new(0.34, 0.6, 0.34);
/// How deep a part of a road is that only sags, in metres.
pub(crate) const SAGS_M: f32 = 0.05;

const BOARD: [f32; 4] = [0.82, 0.81, 0.77, 1.0];
const POLE: [f32; 4] = [0.36, 0.23, 0.12, 1.0];
const ASPHALT: [f32; 4] = [0.05, 0.05, 0.052, 1.0];
const BROKEN: [f32; 4] = [0.115, 0.11, 0.105, 1.0];
const GRAVEL: [f32; 4] = [0.24, 0.21, 0.17, 1.0];
const EARTH: [f32; 4] = [0.15, 0.09, 0.05, 1.0];
const DEEP_EARTH: [f32; 4] = [0.075, 0.045, 0.028, 1.0];
const PIPE: [f32; 4] = [0.17, 0.09, 0.06, 1.0];
const CRACK: [f32; 4] = [0.006, 0.006, 0.006, 1.0];

/// Adds a flat shape on both faces of a board whose middle is at `middle` and whose size is
/// `size`: four corners across and up as shares of it, from -0.5 to 0.5, counter-clockwise for
/// whoever stands behind it.
fn push_drawn(
    mesh: &mut MeshData,
    (middle, size): (Vec3, Vec3),
    corners: [(f32, f32); 4],
    color: [f32; 4],
) {
    let off_m = size.z * 0.5 + 0.004;
    let at = |(across, up): (f32, f32), z: f32| middle + Vec3::new(across * size.x, up * size.y, z);
    push_face(mesh, corners.map(|corner| at(corner, off_m)), color);
    // The same from the front, where left and right are the other way about.
    let front = corners.map(|(across, up)| at((-across, up), -off_m));
    push_face(mesh, front, color);
}

/// Adds the picture that says what a march is for to both faces of a board.
fn push_picture(mesh: &mut MeshData, cause: Cause, board: (Vec3, Vec3)) {
    let color = cause.color();
    let box_of = |(left, low): (f32, f32), (right, high): (f32, f32)| {
        [(left, low), (right, low), (right, high), (left, high)]
    };
    let mut draw = |corners, color| push_drawn(mesh, board, corners, color);
    match cause {
        Cause::CleanBay => {
            // Three rows of waves.
            for (row, tint) in [(-0.3, 1.0), (-0.02, 1.25), (0.26, 1.5)] {
                for wave in 0..4_u8 {
                    let left = f32::from(wave) * 0.22 - 0.44;
                    let up = (left, row - 0.05);
                    let crest = (left + 0.11, row + 0.1);
                    let rising = [
                        up,
                        (left + 0.05, row - 0.09),
                        (crest.0, crest.1 - 0.04),
                        crest,
                    ];
                    draw(rising, shade(color, tint));
                    let end = (left + 0.22, row - 0.05);
                    let falling = [
                        (crest.0, crest.1 - 0.04),
                        (left + 0.17, row - 0.09),
                        end,
                        crest,
                    ];
                    draw(falling, shade(color, tint));
                }
            }
        }
        Cause::MoreTrees => {
            draw(box_of((-0.035, -0.44), (0.035, -0.1)), POLE);
            for (low, wide) in [(-0.22, 0.3), (-0.02, 0.24), (0.18, 0.17)] {
                let top = (0.0, low + 0.27);
                draw([(-wide, low), (wide, low), top, top], color);
            }
        }
        Cause::SlowStreets => {
            // A crossing as it is painted on a street, seen from the kerb.
            for stripe in 0..4_u8 {
                let left = f32::from(stripe) * 0.23 - 0.42;
                let narrow = |x: f32| x * 0.55;
                draw(
                    [
                        (left, -0.42),
                        (left + 0.14, -0.42),
                        (narrow(left + 0.14), 0.12),
                        (narrow(left), 0.12),
                    ],
                    color,
                );
            }
            draw(box_of((-0.42, 0.24), (0.42, 0.34)), color);
        }
        Cause::OpenLibrary => {
            // An open book.
            draw(
                [(-0.4, -0.2), (-0.02, -0.32), (-0.02, 0.22), (-0.4, 0.34)],
                color,
            );
            draw(
                [(0.02, -0.32), (0.4, -0.2), (0.4, 0.34), (0.02, 0.22)],
                color,
            );
        }
    }
}

/// Adds a board with the picture of a cause on both faces, its middle at a place, so large in
/// metres.
pub(crate) fn push_sign(mesh: &mut MeshData, cause: Cause, (middle, size): (Vec3, Vec3)) {
    push_box(mesh, middle, size, BOARD);
    push_picture(mesh, cause, (middle, size));
}

/// Adds the cloth at the head of a march, which faces -Z.
pub(crate) fn push_banner(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let cause = Cause::of_color(color);
    let half = size.x * 0.5 - 0.02;
    for side in [-1.0, 1.0] {
        let pole = Vec3::new(side * half, floor + size.y * 0.5, 0.0);
        push_box(mesh, pole, Vec3::new(0.035, size.y, 0.035), POLE);
    }
    let cloth = Vec3::new(size.x - 0.08, size.y * 0.5, 0.012);
    let middle = Vec3::new(0.0, floor + size.y * 0.72, 0.0);
    push_box(mesh, middle, cloth, BOARD);
    for up in [-0.47, 0.47] {
        let hem = Vec3::new(cloth.x, cloth.y * 0.06, 0.02);
        push_box(mesh, middle + Vec3::Y * (up * cloth.y), hem, color);
    }
    // The picture three times beside each other, each as wide as it is on a sign.
    for place in [-1.0, 0.0, 1.0] {
        let across = Vec3::X * (place * cloth.x * 0.31);
        let part = Vec3::new(cloth.y * 1.02, cloth.y * 0.86, cloth.z);
        push_picture(mesh, cause, (middle + across, part));
    }
}

/// Adds a cluster of bees that hangs from a branch, rough with those that sit on the others.
pub(crate) fn push_bees(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let half = size.x * 0.5;
    let rings = [
        (0.0, 0.12),
        (0.14, 0.5),
        (0.36, 0.86),
        (0.62, 0.94),
        (0.86, 0.6),
        (1.0, 0.22),
    ]
    .map(|(up, out)| (up * size.y, out * half));
    push_turned(mesh, Vec3::Y * floor, &rings, 12, color);
    let mut rng = SeededRng::new(0x6265_6573);
    for bee in 0..120_u32 {
        let up = rng.range(0.08, 0.93) as f32;
        let turn = rng.range(0.0, std::f64::consts::TAU) as f32;
        // On the outside of the cluster at that height.
        let at = up * size.y;
        let out = rings.windows(2).find_map(|pair| match pair {
            [low, high] if (low.0..=high.0).contains(&at) => {
                let share = (at - low.0) / (high.0 - low.0).max(1e-6);
                Some(low.1 + (high.1 - low.1) * share)
            }
            _ => None,
        });
        let out = out.unwrap_or(half);
        let place = Vec3::new(turn.cos() * out, floor + at, turn.sin() * out);
        let tint = if bee % 3 == 0 { 1.9 } else { 0.55 };
        push_box(
            mesh,
            place,
            Vec3::new(0.022, 0.03, 0.022),
            shade(color, tint),
        );
    }
}

/// The seed of the shape of a hole `across_m` metres across: every client and the server have
/// to make the same.
fn seed_of(across_m: f32) -> u64 {
    // To the millimetre, which is more than what comes over the wire keeps.
    (f64::from(across_m) * 1_000.0).round() as u64
}

/// The edge of a hole so many metres across, in metres right and ahead of its middle,
/// counter-clockwise from above.
pub(crate) fn sinkhole_outline(across_m: f32) -> Vec<(f64, f64)> {
    sinkhole_edge(f64::from(across_m), seed_of(across_m))
}

/// The line of corners round a hole that lies so many metres out from its edge, `out_m`, and at
/// a height given for each corner.
fn ring(edge: &[(f64, f64)], out: impl Fn(f32) -> f32, up_m: impl Fn(usize) -> f32) -> Vec<Vec3> {
    edge.iter()
        .enumerate()
        .map(|(corner, (east, north))| {
            let (x, z) = (*east as f32, -*north as f32);
            let far = Vec3::new(x, 0.0, z).length().max(1e-3);
            let share = out(far) / far;
            Vec3::new(x * share, up_m(corner), z * share)
        })
        .collect()
}

/// Adds what lies between two of those lines, seen from above or from the middle.
fn push_between(mesh: &mut MeshData, outer: &[Vec3], inner: &[Vec3], color: [f32; 4]) {
    for corner in 0..outer.len().min(inner.len()) {
        let next = (corner + 1) % outer.len();
        push_face(
            mesh,
            [outer[corner], outer[next], inner[next], inner[corner]],
            color,
        );
    }
}

/// How deep a hole is just inside its edge at a corner, in metres: the ground has slipped in on
/// one side, where one can walk out.
fn wall_deep_m(corner: usize, deep_m: f32, slips_rad: f64) -> f32 {
    const SLIPPED_M: f32 = 0.3;
    let turn = corner as f64 / SINKHOLE_CORNERS as f64 * std::f64::consts::TAU;
    let away = wrap_angle(turn - slips_rad).abs();
    let steep = (((away - 0.75) / 1.1).clamp(0.0, 1.0)) as f32;
    SLIPPED_M + (deep_m - SLIPPED_M).max(0.0) * steep
}

/// The middle of the floor of a hole is so deep, as a share of its walls.
const MIDDLE_DEEP: f32 = 0.52;

/// Adds the walls and the floor of a hole, which are solid.
fn push_pit(mesh: &mut MeshData, size: Vec3, floor: f32) {
    let edge = sinkhole_outline(size.x);
    let slips_rad = SeededRng::new(seed_of(size.x) ^ 1).range(0.0, std::f64::consts::TAU);
    let deep = |corner: usize| wall_deep_m(corner, size.y, slips_rad);
    let top = ring(&edge, |far| far, |_| floor + 0.012);
    let bed = ring(&edge, |far| far * 0.985, |_| floor - 0.18);
    let earth = ring(
        &edge,
        |far| far * 0.95,
        |corner| floor - 0.2 - (deep(corner) - 0.2) * 0.4,
    );
    let foot = ring(&edge, |far| far * 0.86, |corner| floor - deep(corner));
    push_between(mesh, &top, &bed, BROKEN);
    push_between(mesh, &bed, &earth, GRAVEL);
    push_between(mesh, &earth, &foot, EARTH);
    let middle = vec![Vec3::Y * (floor - size.y * MIDDLE_DEEP); edge.len()];
    push_between(mesh, &foot, &middle, DEEP_EARTH);
}

/// Adds a hole where a road has fallen in, `size` metres across and deep: a broken rim that lies
/// over the edge of the road, walls of gravel and earth, and what fell on its floor.
pub(crate) fn push_sinkhole(mesh: &mut MeshData, size: Vec3, floor: f32) {
    push_pit(mesh, size, floor);
    let edge = sinkhole_outline(size.x);
    let mut rng = SeededRng::new(seed_of(size.x) ^ 2);
    let wide: Vec<f32> = (0..edge.len())
        .map(|_| rng.range(0.25, 0.7) as f32)
        .collect();
    // The road bends down towards the edge and is cracked round it.
    let far_out: Vec<Vec3> = ring(&edge, |far| far + 0.3, |_| floor + 0.006)
        .into_iter()
        .zip(&wide)
        .map(|(at, wide)| {
            let level = Vec3::new(at.x, 0.0, at.z);
            level + level.normalize_or(Vec3::X) * *wide + Vec3::Y * at.y
        })
        .collect();
    let rim = ring(&edge, |far| far + 0.12, |_| floor + 0.03);
    let lip = ring(&edge, |far| far - 0.08, |_| floor + 0.012);
    push_between(mesh, &far_out, &rim, shade(ASPHALT, 1.9));
    push_between(mesh, &rim, &lip, BROKEN);
    // Slabs of the road on the floor, and the end of a pipe.
    let half = size.x * 0.5;
    let slips_rad = SeededRng::new(seed_of(size.x) ^ 1).range(0.0, std::f64::consts::TAU);
    for slab in 0..7_u32 {
        let turn = rng.range(0.0, std::f64::consts::TAU) as f32;
        let out = rng.range(0.1, 0.5) as f32 * half;
        let long = rng.range(0.5, 1.2) as f32;
        // The floor goes from its middle to the foot of the wall there.
        let corner = (turn / std::f32::consts::TAU * SINKHOLE_CORNERS as f32) as usize;
        let foot_m = wall_deep_m(corner, size.y, slips_rad);
        let middle_m = size.y * MIDDLE_DEEP;
        let deep_m = middle_m + (foot_m - middle_m) * (out / (half * 0.86));
        let at = Vec3::new(turn.cos() * out, floor - deep_m, -turn.sin() * out);
        let block = Vec3::new(long, 0.16, long * 0.7);
        push_box(
            mesh,
            at,
            block,
            if slab % 2 == 0 { ASPHALT } else { BROKEN },
        );
    }
    let (sin, cos) = slips_rad.sin_cos();
    // Opposite to where the ground slipped, where the wall is highest.
    let wall = Vec3::new(-cos as f32, 0.0, sin as f32) * (half * 0.86);
    let pipe = wall + Vec3::Y * (floor - size.y * 0.5);
    push_box(mesh, pipe, Vec3::new(0.32, 0.32, 0.32), PIPE);
    push_box(mesh, pipe * 0.93, Vec3::new(0.24, 0.24, 0.24), CRACK);
}

/// The walls and the floor of such a hole as triangles to stand on, from the middle of the hole
/// on the road, in metres.
pub(crate) fn sinkhole_solid(size: Vec3) -> (Vec<[f32; 3]>, Vec<u32>) {
    let mut mesh = MeshData::default();
    push_pit(&mut mesh, size, 0.0);
    (mesh.positions, mesh.indices)
}

/// Adds the cracks in a part of a road that sags, `size` metres across.
pub(crate) fn push_sagging(mesh: &mut MeshData, size: Vec3, floor: f32) {
    let edge = sinkhole_outline(size.x);
    let mut rng = SeededRng::new(seed_of(size.x) ^ 3);
    let up = floor + 0.014;
    let mut line = |from: Vec3, to: Vec3, wide: f32| {
        let way = to - from;
        let across = Vec3::new(-way.z, 0.0, way.x).normalize_or(Vec3::X) * (wide * 0.5);
        let up = Vec3::Y * up;
        push_face(
            mesh,
            [
                from - across + up,
                from + across + up,
                to + across + up,
                to - across + up,
            ],
            CRACK,
        );
    };
    let level = |share: f32| ring(&edge, move |far| far * share, |_| 0.0);
    let (outer, inner) = (level(1.0), level(0.55));
    for corner in 0..edge.len() {
        let next = (corner + 1) % edge.len();
        line(outer[corner], outer[next], rng.range(0.03, 0.09) as f32);
        if corner % 3 != 1 {
            line(inner[corner], inner[next], 0.035);
        }
        if corner % 2 == 0 {
            line(inner[corner] * 0.3, inner[corner], 0.04);
            line(inner[corner], outer[corner], 0.05);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOLE_M: Vec3 = Vec3::new(6.4, 2.7, 6.4);

    fn drawn(make: impl Fn(&mut MeshData)) -> MeshData {
        let mut mesh = MeshData::default();
        make(&mut mesh);
        assert_eq!(mesh.validate(), Ok(()));
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let corners = triangle.map(|at| Vec3::from_array(mesh.positions[at as usize]));
            let face = (corners[1] - corners[0]).cross(corners[2] - corners[0]);
            let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            assert!(face.dot(normal) > 0.0, "wound backwards at {corners:?}");
        }
        mesh
    }

    #[test]
    fn a_hole_is_open_and_deep_and_can_be_walked_out_of_on_one_side() {
        drawn(|mesh| push_sinkhole(mesh, HOLE_M, 0.0));
        drawn(|mesh| push_sagging(mesh, HOLE_M, 0.0));
        // Its walls and floor face up or to the middle.
        let pit = drawn(|mesh| push_pit(mesh, HOLE_M, 0.0));
        for (at, normal) in pit.positions.iter().zip(&pit.normals) {
            let toward = -at[0] * normal[0] - at[2] * normal[2];
            assert!(normal[1] > 0.0 || toward > 0.0, "{at:?} faces {normal:?}");
        }
        // On one side the edge of the floor is hardly lower than the road, on the other deep.
        let feet = pit.positions.iter().filter(|at| {
            let out = at[0].hypot(at[2]);
            (0.75 * 0.5 * HOLE_M.x..0.89 * 0.5 * HOLE_M.x).contains(&out)
        });
        let (low, high) = feet.fold((f32::MAX, f32::MIN), |(low, high), at| {
            (low.min(at[1]), high.max(at[1]))
        });
        assert!(low < -2.5 && high > -0.5, "from {low} to {high}");
    }

    #[test]
    fn signs_show_their_picture_to_both_sides() {
        for cause in Cause::ALL {
            let size = Vec3::new(0.78, 0.56, 0.02);
            let mesh = drawn(|mesh| push_sign(mesh, cause, (Vec3::ZERO, size)));
            let front = mesh.positions.iter().filter(|at| at[2] < -0.0105).count();
            let back = mesh.positions.iter().filter(|at| at[2] > 0.0105).count();
            assert!(front > 0 && front == back, "{cause:?}: {front} and {back}");
            for (at, normal) in mesh.positions.iter().zip(&mesh.normals) {
                assert!(at[2].abs() < 0.0105 || at[2] * normal[2] > 0.0);
            }
            drawn(|mesh| push_banner(mesh, BANNER_M, 0.0, cause.color()));
        }
        drawn(|mesh| push_bees(mesh, BEES_M, -0.3, [0.2, 0.1, 0.02, 1.0]));
    }
}
