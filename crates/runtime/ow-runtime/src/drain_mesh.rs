//! Meshes of what is under the covers in the streets: a storm drain and the chambers it goes
//! from and to, both seen from within, the open hole over one; and of a small tent.

use crate::car_mesh::{push_face, push_line};
use crate::primitives::push_box;
use ow_built::{CHAMBER_HIGH_M, CHAMBER_M, MANHOLE_M};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::{PI, TAU};

/// How large a tent for one is, in metres.
pub(crate) const TENT_M: Vec3 = Vec3::new(1.8, 1.25, 2.4);

/// How high the straight part of the walls of a drain is, as a share of its height, and how
/// high the water has stained them.
const STRAIGHT: f32 = 0.56;
const STAINED: f32 = 0.24;
/// How wide the joint between two pipes is, in metres.
const JOINT_M: f32 = 0.05;
/// How many faces its vault has, and how far apart the corners of a chamber are, in radians.
const VAULT: u32 = 8;
const CORNERS_RAD: f32 = TAU / 24.0;
/// How far from the middle the rungs are and how far apart, in metres.
const RUNGS_OUT_M: f32 = 0.34;
const RUNGS_EVERY_M: f32 = 0.3;
const RUNG_WIDE_M: f32 = 0.38;
/// Where the lamp of a chamber hangs, from the middle of its floor, in metres.
pub(crate) const LAMP_AT_M: Vec3 = Vec3::new(0.0, CHAMBER_HIGH_M as f32 - 0.1, 0.75);

/// What a drain and its chambers are painted in, and how long the lengths are that it is laid
/// of, in metres.
pub(crate) struct Paint {
    pub(crate) wet: [f32; 4],
    pub(crate) floor: [f32; 4],
    pub(crate) stain: [f32; 4],
    pub(crate) wall: [f32; 4],
    pub(crate) joint: [f32; 4],
    pub(crate) every_m: f32,
}

/// A storm drain, of concrete pipes.
const CONCRETE: Paint = Paint {
    wet: [0.07, 0.075, 0.07, 1.0],
    floor: [0.2, 0.195, 0.18, 1.0],
    stain: [0.17, 0.165, 0.135, 1.0],
    wall: [0.34, 0.33, 0.305, 1.0],
    joint: [0.1, 0.1, 0.095, 1.0],
    every_m: 2.5,
};
const IRON: [f32; 4] = [0.045, 0.04, 0.036, 1.0];
const RUST: [f32; 4] = [0.16, 0.075, 0.04, 1.0];
const LAMP: [f32; 4] = [1.0, 0.93, 0.75, 1.0];
const BLACK: [f32; 4] = [0.004, 0.004, 0.004, 1.0];

/// A face that is seen from `from`.
pub(crate) fn push_seen(mesh: &mut MeshData, corners: [Vec3; 4], from: Vec3, color: [f32; 4]) {
    let [a, b, c, d] = corners;
    let normal = (c - a).cross(d - b);
    if normal.dot(from - (a + b + c + d) * 0.25) < 0.0 {
        push_face(mesh, [d, c, b, a], color);
    } else {
        push_face(mesh, corners, color);
    }
}

fn darker(color: [f32; 4], times: f32) -> [f32; 4] {
    let [r, g, b, a] = color;
    [r * times, g * times, b * times, a]
}

/// How high the vault of a drain is so far from its middle.
fn vault_m(aside_m: f32, wide_m: f32, high_m: f32) -> f32 {
    let share = (aside_m / (wide_m * 0.5)).clamp(-1.0, 1.0);
    high_m * (STRAIGHT + (1.0 - STRAIGHT) * (1.0 - share * share).max(0.0).sqrt())
}

/// The corners of the vault of a drain: how far each is from its middle, from right to left.
fn vault_corners(wide_m: f32) -> impl Iterator<Item = f32> {
    (0..=VAULT).map(move |step| wide_m * 0.5 * (step as f32 / VAULT as f32 * PI).cos())
}

/// A storm drain as long, high and wide as `size`, whose far end is `falls_m` metres lower.
pub(crate) fn push_drain(mesh: &mut MeshData, size: Vec3, falls_m: f32) {
    push_pipe(mesh, size, falls_m, &CONCRETE);
}

/// A storm drain, or a sewer, in some paint.
pub(crate) fn push_pipe(mesh: &mut MeshData, size: Vec3, falls_m: f32, paint: &Paint) {
    let (w, h, l) = (size.x, size.y, size.z);
    let half = w * 0.5;
    // Round it once: each corner, and what is between it and the next.
    let mut round = vec![
        (-half * 0.3, 0.0, paint.wet),
        (half * 0.3, 0.0, paint.floor),
        (half, 0.04, paint.stain),
        (half, h * STAINED, paint.wall),
    ];
    round.extend(vault_corners(w).map(|aside| (aside, vault_m(aside, w, h), paint.wall)));
    round.extend([
        (-half, h * STAINED, paint.stain),
        (-half, 0.04, paint.floor),
    ]);
    let chamber_m = CHAMBER_M as f32;
    let begins = |aside: f32| (chamber_m * chamber_m - aside * aside).max(0.0).sqrt();
    let pipes = ((l - chamber_m * 2.0) / paint.every_m).round().max(1.0);
    // Where a pipe begins, from its chamber or along the drain.
    let row = |number: f32, aside: f32| match number {
        number if number <= 0.0 => begins(aside),
        number if number >= pipes => l - begins(aside),
        number => chamber_m + (l - chamber_m * 2.0) * number / pipes,
    };
    // It falls from the one chamber to the other, and its mouths are as high as their floors.
    let fallen =
        |along: f32| ((along - chamber_m) / (l - chamber_m * 2.0).max(0.1)).clamp(0.0, 1.0);
    let at =
        |aside: f32, up: f32, along: f32| Vec3::new(aside, up - falls_m * fallen(along), -along);
    for pipe in 0..pipes as u32 {
        let number = pipe as f32;
        let middle = at(0.0, h * 0.5, row(number + 0.5, 0.0));
        // No two pipes are of quite the same colour.
        let shade = 0.9 + 0.2 * ((number * 2.4).sin() * 0.5 + 0.5);
        for (index, (x0, y0, color)) in round.iter().enumerate() {
            let (x1, y1, _) = round[(index + 1) % round.len()];
            let (from, to) = (number, number + 1.0);
            let joint_m = if to < pipes { JOINT_M } else { 0.0 };
            push_seen(
                mesh,
                [
                    at(*x0, *y0, row(from, *x0)),
                    at(x1, y1, row(from, x1)),
                    at(x1, y1, row(to, x1) - joint_m),
                    at(*x0, *y0, row(to, *x0) - joint_m),
                ],
                middle,
                darker(*color, shade),
            );
            if joint_m > 0.0 {
                push_seen(
                    mesh,
                    [
                        at(*x0, *y0, row(to, *x0) - joint_m),
                        at(x1, y1, row(to, x1) - joint_m),
                        at(x1, y1, row(to, x1)),
                        at(*x0, *y0, row(to, *x0)),
                    ],
                    middle,
                    if *color == paint.wet {
                        paint.wet
                    } else {
                        paint.joint
                    },
                );
            }
        }
    }
}

/// The chamber under a cover that is `size` wide and high, with drains that go off to the left
/// of the rungs by these shares of a full turn, and so wide and high.
pub(crate) fn push_drain_chamber(mesh: &mut MeshData, size: Vec3, drains: [f32; 4]) {
    push_chamber(mesh, size, drains, &CONCRETE);
}

/// The chamber of a storm drain, or of a sewer, in some paint.
pub(crate) fn push_chamber(mesh: &mut MeshData, size: Vec3, drains: [f32; 4], paint: &Paint) {
    let radius = size.x * 0.5;
    let high = size.y;
    let ceiling = (CHAMBER_HIGH_M as f32).min(high - 0.3);
    let (wide, tall) = (ow_built::DRAIN_WIDE_M as f32, ow_built::DRAIN_HIGH_M as f32);
    let half_rad = (wide * 0.5 / radius).clamp(0.0, 1.0).asin();
    let ways: Vec<f32> = drains[..3]
        .iter()
        .filter(|it| **it > 0.0)
        .map(|it| it * TAU)
        .collect();
    let out = |angle: f32, far: f32, up: f32| Vec3::new(-angle.sin() * far, up, -angle.cos() * far);
    let off_rad = |angle: f32, way: f32| (angle - way + PI).rem_euclid(TAU) - PI;
    // Over the mouth of a drain the wall has the corners its vault has and no others, or light
    // comes in between the two.
    let mut corners: Vec<f32> = (0..24)
        .map(|step| step as f32 * CORNERS_RAD)
        .filter(|angle| {
            ways.iter()
                .all(|way| off_rad(*angle, *way).abs() > half_rad)
        })
        .collect();
    for way in &ways {
        let asides = vault_corners(wide);
        corners.extend(
            asides.map(|aside| (way + (aside / radius).clamp(-1.0, 1.0).asin()).rem_euclid(TAU)),
        );
    }
    corners.sort_by(f32::total_cmp);
    let middle = Vec3::new(0.0, ceiling * 0.5, 0.0);
    for (index, a) in corners.iter().enumerate() {
        let b = corners
            .get(index + 1)
            .map_or(corners[0] + TAU, |next| *next);
        if b - a < 1e-4 {
            continue;
        }
        let mid = (a + b) * 0.5;
        let way = ways.iter().find(|way| off_rad(mid, **way).abs() < half_rad);
        let low = |angle: f32| match way {
            Some(way) => vault_m(radius * (angle - way).sin(), wide, tall),
            None => 0.0,
        };
        let band = |from: [f32; 2], to: f32, color| {
            (
                [
                    out(*a, radius, from[0]),
                    out(b, radius, from[1]),
                    out(b, radius, to),
                    out(*a, radius, to),
                ],
                color,
            )
        };
        let mut walls = vec![band(
            [low(*a), low(b)].map(|up| up.max(tall * STAINED)),
            ceiling,
            paint.wall,
        )];
        if way.is_none() {
            walls.push(band([0.0, 0.0], tall * STAINED, paint.stain));
        }
        for (wall, color) in walls {
            push_seen(mesh, wall, middle, color);
        }
        // The floor, and the ceiling round the way up.
        let (hole, centre) = (MANHOLE_M as f32 + 0.05, Vec3::new(0.0, 0.0, 0.0));
        push_seen(
            mesh,
            [
                centre,
                out(*a, radius, 0.0),
                out(mid, radius * 1.0, 0.0),
                out(b, radius, 0.0),
            ],
            middle,
            paint.floor,
        );
        push_seen(
            mesh,
            [
                out(*a, hole, ceiling),
                out(*a, radius, ceiling),
                out(b, radius, ceiling),
                out(b, hole, ceiling),
            ],
            middle,
            darker(paint.wall, 0.8),
        );
        let up = Vec3::new(0.0, (ceiling + high) * 0.5, 0.0);
        push_seen(
            mesh,
            [
                out(*a, hole, ceiling),
                out(b, hole, ceiling),
                out(b, hole, high),
                out(*a, hole, high),
            ],
            up,
            darker(paint.wall, 0.75),
        );
        // The cover from below.
        let top = high - 0.04;
        push_seen(
            mesh,
            [
                Vec3::new(0.0, top, 0.0),
                out(*a, hole, top),
                out(mid, hole, top),
                out(b, hole, top),
            ],
            up,
            IRON,
        );
    }
    // The rungs, between two rails as far as the chamber goes.
    let rungs = ((high - 0.35) / RUNGS_EVERY_M) as u32;
    for rung in 1..=rungs {
        let up = rung as f32 * RUNGS_EVERY_M;
        push_box(
            mesh,
            Vec3::new(0.0, up, -RUNGS_OUT_M),
            Vec3::new(RUNG_WIDE_M, 0.025, 0.025),
            RUST,
        );
    }
    for side in [-0.5, 0.5] {
        push_box(
            mesh,
            Vec3::new(side * RUNG_WIDE_M, (ceiling + 0.3) * 0.5, -RUNGS_OUT_M),
            Vec3::new(0.035, ceiling + 0.3, 0.035),
            RUST,
        );
    }
    let over = Vec3::new(0.0, ceiling - LAMP_AT_M.y, 0.0);
    push_box(
        mesh,
        LAMP_AT_M + over * 0.5,
        Vec3::new(0.16, over.y.max(0.02), 0.16),
        IRON,
    );
    push_box(
        mesh,
        LAMP_AT_M - Vec3::Y * 0.05,
        Vec3::new(0.11, 0.1, 0.11),
        LAMP,
    );
}

/// A hole as wide as `size` in a road, with its iron cover beside it.
pub(crate) fn push_open_manhole(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const SIDES: u32 = 20;
    let radius = size.x * 0.5;
    let mut disc = |middle: Vec3, far: f32, deep: f32, paint: [f32; 4]| {
        for step in 0..SIDES {
            let [a, b] = [step, step + 1].map(|step| {
                let angle = step as f32 / SIDES as f32 * TAU;
                middle + Vec3::new(angle.cos(), 0.0, angle.sin()) * far
            });
            let between = (a + b) * 0.5 + (middle - (a + b) * 0.5) * 0.0;
            push_seen(mesh, [middle, a, between, b], middle + Vec3::Y, paint);
            if deep > 0.0 {
                let down = Vec3::Y * deep;
                let seen = middle + (between - middle) * 3.0;
                push_seen(mesh, [a, b, b - down, a - down], seen, darker(paint, 0.7));
            }
        }
    };
    disc(
        Vec3::new(0.0, floor + 0.015, 0.0),
        radius + 0.06,
        0.0,
        darker(color, 1.6),
    );
    disc(Vec3::new(0.0, floor + 0.022, 0.0), radius, 0.0, BLACK);
    let aside = Vec3::new(radius * 2.2, floor + 0.03 + size.y, radius * 0.3);
    disc(aside, radius, size.y, color);
}

/// A tent that is as wide, high and long as `size`, with its way in toward -Z.
pub(crate) fn push_tent(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x * w * 0.5, floor + y * h, z * l * 0.5);
    let inside = at(0.0, 0.3, 0.0);
    let mut cloth = |corners: [Vec3; 4], paint: [f32; 4]| {
        push_seen(mesh, corners, inside, darker(paint, 0.55));
        let middle = (corners[0] + corners[1] + corners[2] + corners[3]) * 0.25;
        push_seen(mesh, corners, middle * 2.0 - inside, paint);
    };
    // The ridge hangs a little between its poles, and the walls bow inward.
    let ridge = [(-0.96, 1.0), (-0.3, 0.95), (0.3, 0.94), (0.96, 0.99)];
    for side in [-1.0, 1.0] {
        for ends in ridge.windows(2) {
            let [(z0, y0), (z1, y1)] = [ends[0], ends[1]];
            let bow = |z: f32, y: f32| at(side * 0.46, y * 0.5 - 0.03, z);
            cloth(
                [at(0.0, y0, z0), at(0.0, y1, z1), bow(z1, y1), bow(z0, y0)],
                color,
            );
            cloth(
                [
                    bow(z0, y0),
                    bow(z1, y1),
                    at(side, 0.0, z1),
                    at(side, 0.0, z0),
                ],
                darker(color, 0.92),
            );
        }
    }
    cloth(
        [
            at(0.0, 0.99, 0.96),
            at(0.46, 0.465, 0.96),
            at(0.0, 0.0, 1.0),
            at(-0.46, 0.465, 0.96),
        ],
        darker(color, 0.85),
    );
    for side in [-1.0, 1.0] {
        cloth(
            [
                at(0.0, 0.0, 1.0),
                at(side * 0.46, 0.465, 0.96),
                at(side, 0.0, 0.96),
                at(side * 0.5, 0.0, 1.0),
            ],
            darker(color, 0.85),
        );
        // The two flaps of the way in, tied back.
        cloth(
            [
                at(0.0, 1.0, -0.96),
                at(side * 0.46, 0.47, -0.96),
                at(side * 0.5, 0.2, -0.99),
                at(side * 0.3, 0.45, -0.99),
            ],
            darker(color, 0.8),
        );
        cloth(
            [
                at(side * 0.46, 0.47, -0.96),
                at(side, 0.0, -0.96),
                at(side * 0.7, 0.0, -0.99),
                at(side * 0.5, 0.2, -0.99),
            ],
            darker(color, 0.8),
        );
    }
    let sheet = [
        at(-1.0, 0.02, -0.96),
        at(1.0, 0.02, -0.96),
        at(1.0, 0.02, 0.96),
        at(-1.0, 0.02, 0.96),
    ];
    push_seen(mesh, sheet, inside, [0.07, 0.08, 0.09, 1.0]);
    // A mat and a rolled sleeping bag.
    push_box(
        mesh,
        at(0.3, 0.05, 0.05),
        Vec3::new(w * 0.32, 0.04, l * 0.8),
        [0.12, 0.2, 0.3, 1.0],
    );
    push_box(
        mesh,
        at(0.3, 0.11, 0.66),
        Vec3::new(w * 0.28, 0.1, 0.24),
        [0.45, 0.43, 0.38, 1.0],
    );
    for (z, way) in [(-0.96, -1.0), (0.96, 1.0)] {
        push_line(
            mesh,
            0.025,
            (at(0.0, 0.0, z), at(0.0, 1.0, z)),
            [0.5, 0.5, 0.5, 1.0],
        );
        push_line(
            mesh,
            0.008,
            (at(0.0, 1.0, z), at(0.0, 0.0, z + way * 0.35)),
            [0.6, 0.55, 0.4, 1.0],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a ray from `from` along `way` goes to the first face that is seen from there.
    fn met_m(mesh: &MeshData, from: Vec3, way: Vec3) -> Option<f32> {
        let point = |index: u32| {
            let [x, y, z] = mesh.positions[index as usize];
            Vec3::new(x, y, z)
        };
        let met = mesh.indices.chunks(3).filter_map(|corners| {
            let [a, b, c] = [corners[0], corners[1], corners[2]].map(point);
            let (ab, ac) = (b - a, c - a);
            let normal = ab.cross(ac);
            let against = -way.dot(normal);
            if against <= 1e-9 {
                return None;
            }
            let to = from - a;
            let far = to.dot(normal) / against;
            let side = to.cross(way) * -1.0;
            let (u, v) = (-ac.dot(side) / against, ab.dot(side) / against);
            (far > 0.0 && u >= -1e-3 && v >= -1e-3 && u + v <= 1.001).then_some(far)
        });
        met.min_by(f32::total_cmp)
    }

    fn all_round(mut see: impl FnMut(Vec3)) {
        for turn in 0..40 {
            for tilt in -9..=9 {
                let (sin, cos) = (turn as f32 * 0.157 + 0.013).sin_cos();
                let (up, level) = (tilt as f32 * 0.16 + 0.007).sin_cos();
                see(Vec3::new(sin * level, up, cos * level));
            }
        }
    }

    #[test]
    fn nobody_in_a_chamber_or_a_drain_sees_out_but_along_the_drains() {
        let wide = (CHAMBER_M * 2.0) as f32;
        let mut mesh = MeshData::default();
        push_drain_chamber(&mut mesh, Vec3::new(wide, 4.2, wide), [0.3, 0.72, 0.0, 1.0]);
        // A drain that goes off each way, as the server lays them.
        let size = Vec3::new(
            ow_built::DRAIN_WIDE_M as f32,
            ow_built::DRAIN_HIGH_M as f32,
            40.0,
        );
        for share in [0.3_f32, 0.72] {
            let mut drain = MeshData::default();
            push_drain(&mut drain, size, 1.0);
            let (sin, cos) = (share * TAU).sin_cos();
            let first = mesh.positions.len() as u32;
            mesh.positions.extend(
                drain
                    .positions
                    .iter()
                    .map(|[x, y, z]| [x * cos + z * sin, *y, -x * sin + z * cos]),
            );
            mesh.indices
                .extend(drain.indices.iter().map(|index| index + first));
        }
        let mut open = 0;
        all_round(|way| {
            let met = met_m(&mesh, Vec3::new(0.1, 1.5, 0.05), way);
            open += u32::from(met.is_none_or(|far| far > 39.0));
        });
        // The far end of a drain is open, for the next chamber is there.
        assert!(open <= 2, "{open} ways out");
        // And closely round the mouth of each drain, from within a chamber.
        for share in [0.3_f32, 0.72] {
            for turn in -60_i32..=60 {
                for tilt in -40..=20 {
                    let (sin, cos) = (share * TAU + turn as f32 * 0.0131).sin_cos();
                    let way =
                        Vec3::new(-sin, tilt as f32 * 0.021 + 0.0003, -cos).normalize_or(Vec3::Y);
                    let met = met_m(&mesh, Vec3::new(0.02, 1.4, 0.03), way);
                    let is_out = met.is_none_or(|far| far > 39.0);
                    assert!(!is_out || turn.abs() < 4, "out at {turn}, {tilt}");
                }
            }
        }
        // Nor past the rim of a mouth, where the wall and the vault meet.
        let from = Vec3::new(0.1, 1.5, 0.05);
        let radius = CHAMBER_M as f32;
        for share in [0.3_f32, 0.72] {
            for step in -99..=99 {
                let aside = size.x * 0.5 * step as f32 * 0.01;
                let angle = share * TAU + (aside / radius).asin();
                for over_m in [-0.03, -0.01, 0.0, 0.01, 0.03] {
                    let up = vault_m(aside, size.x, size.y) + over_m;
                    let rim = Vec3::new(-angle.sin() * radius, up, -angle.cos() * radius);
                    let met = met_m(
                        &mesh,
                        from,
                        (rim - from).normalize_or(Vec3::new(0.0, 1.0, 0.0)),
                    );
                    assert!(met.is_some(), "a way out at {aside} m, {up} m up");
                }
            }
        }
    }

    #[test]
    fn a_tent_is_as_large_as_it_says_and_has_a_way_in() {
        let mut mesh = MeshData::default();
        push_tent(&mut mesh, TENT_M, 0.0, [0.2, 0.4, 0.3, 1.0]);
        let high = mesh.positions.iter().map(|it| it[1]).fold(0.0, f32::max);
        assert!((high - TENT_M.y).abs() < 0.05);
        let front = Vec3::new(0.0, TENT_M.y * 0.3, -3.0);
        let in_m = met_m(&mesh, front, Vec3::new(0.02, 0.0, 1.0)).unwrap();
        assert!(in_m > 3.0, "{in_m}");
        let side = met_m(&mesh, Vec3::new(-3.0, 0.4, 0.1), Vec3::X).unwrap();
        assert!(side < 3.0, "{side}");
    }
}
