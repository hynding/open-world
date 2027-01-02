//! What hangs over the streets at a festival: garlands of lanterns and flags between two poles,
//! and a gate with the festival's name at either end.
//!
//! Each festival has colours of its own, by which its gate knows what it is called.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_agents::Festival;
use ow_built::sign_letters;
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// A garland's width, height and depth, in metres: from pole to pole, over the footpath and the
/// stalls beside it.
pub(crate) const GARLAND_M: Vec3 = Vec3::new(9.4, 4.8, 0.5);
/// The same for a gate.
pub(crate) const GATE_M: Vec3 = Vec3::new(6.4, 5.0, 0.6);
/// How thick a pole of a garland and one of a gate is, in metres.
const POLE_M: f32 = 0.09;
const POST_M: f32 = 0.3;
/// How wide and how high the foot is that holds a pole up, in metres.
const FOOT_M: (f32, f32) = (0.46, 0.24);
/// How far the string sags in its middle, how many lanterns hang from it, and how large one is
/// across and high, in metres.
const SAGS_M: f32 = 0.7;
const LANTERNS: usize = 7;
const LANTERN_M: (f32, f32) = (0.36, 0.34);
/// How many flags hang between two lanterns, and how wide and how deep each is, in metres.
const FLAGS: usize = 3;
const FLAG_M: (f32, f32) = (0.2, 0.26);
/// How thick the string is, and how large a bulb on it is at night, in metres.
const STRING_M: f32 = 0.014;
const BULB_M: f32 = 0.05;
/// How high the board of a gate is, and how high its letters are, in metres.
const BOARD_M: f32 = 0.95;
const LETTER_M: f64 = 0.46;

const METAL: [f32; 4] = [0.16, 0.16, 0.17, 1.0];
const CONCRETE: [f32; 4] = [0.34, 0.33, 0.31, 1.0];
const GOLD: [f32; 4] = [0.78, 0.5, 0.08, 1.0];
const WARM: [f32; 4] = [1.0, 0.72, 0.34, 1.0];

/// The colour of a festival, and the other two of its flags, linear. The first of each is unlike
/// all others, as a gate knows by it whose it is.
fn colors_of(festival: Festival) -> [[f32; 4]; 3] {
    match festival {
        Festival::Lanterns => [[0.62, 0.02, 0.02, 1.0], GOLD, [0.75, 0.12, 0.03, 1.0]],
        Festival::Blossom => [
            [0.76, 0.24, 0.42, 1.0],
            [0.85, 0.82, 0.8, 1.0],
            [0.24, 0.46, 0.14, 1.0],
        ],
        Festival::Seaside => [
            [0.02, 0.16, 0.5, 1.0],
            [0.85, 0.85, 0.84, 1.0],
            [0.08, 0.46, 0.6, 1.0],
        ],
        Festival::Harvest => [
            [0.76, 0.26, 0.03, 1.0],
            [0.74, 0.54, 0.12, 1.0],
            [0.34, 0.09, 0.03, 1.0],
        ],
    }
}

/// The colour that the things of a festival are sent with.
pub(crate) fn color_of(festival: Festival) -> [f32; 4] {
    colors_of(festival)[0]
}

/// The festival whose colour is most like one.
pub(crate) fn festival_of(color: [f32; 4]) -> Festival {
    let off = |festival: &Festival| {
        let own = color_of(*festival);
        let parts = own.iter().zip(&color);
        parts.map(|(a, b)| (a - b) * (a - b)).sum::<f32>()
    };
    let nearest = Festival::ALL
        .into_iter()
        .min_by(|a, b| off(a).total_cmp(&off(b)));
    nearest.unwrap_or(Festival::Lanterns)
}

/// The solid parts of a garland or a gate `size` metres large whose poles are so thick, as
/// boxes: the middle of each from the ground under it, and its size, in metres.
fn poles(size: Vec3, thick_m: f32) -> [(Vec3, Vec3); 2] {
    [-1.0, 1.0].map(|side| {
        (
            Vec3::new(side * (size.x - FOOT_M.0) * 0.5, size.y * 0.5, 0.0),
            Vec3::new(thick_m, size.y, thick_m),
        )
    })
}

/// The poles of a garland.
pub(crate) fn garland_solids() -> [(Vec3, Vec3); 2] {
    poles(GARLAND_M, POLE_M)
}

/// The posts of a gate.
pub(crate) fn gate_solids() -> [(Vec3, Vec3); 2] {
    poles(GATE_M, POST_M)
}

/// A place on the string of a garland, by its share of the way from pole to pole.
fn on_string(size: Vec3, share: f32) -> Vec3 {
    let sags = SAGS_M * 4.0 * share * (1.0 - share);
    let half = (size.x - FOOT_M.0) * 0.5;
    Vec3::new(half * (share * 2.0 - 1.0), size.y - 0.08 - sags, 0.0)
}

/// Where the lanterns of a garland hang: the middle of each.
fn lanterns(size: Vec3) -> impl Iterator<Item = Vec3> {
    (0..LANTERNS).map(move |number| {
        let share = (number as f32 + 0.5) / LANTERNS as f32;
        on_string(size, share) - Vec3::Y * (LANTERN_M.1 * 0.5 + 0.09)
    })
}

/// Adds a round paper lantern with a dark rim above and below.
fn push_lantern(mesh: &mut MeshData, middle: Vec3, grows: f32, color: [f32; 4]) {
    const SIDES: usize = 10;
    /// How far up and how far out each ring is, as shares of its half sizes.
    const RINGS: [(f32, f32); 5] = [
        (-1.0, 0.5),
        (-0.6, 0.86),
        (0.0, 1.0),
        (0.6, 0.86),
        (1.0, 0.5),
    ];
    let (out, up) = (LANTERN_M.0 * 0.5 * grows, LANTERN_M.1 * 0.5 * grows);
    let at = |(high, wide): (f32, f32), side: usize| {
        let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
        middle + Vec3::new(cos * out * wide, up * high, sin * out * wide)
    };
    for (ring, pair) in RINGS.windows(2).enumerate() {
        let tint = shade(color, if ring.is_multiple_of(2) { 0.86 } else { 1.0 });
        for side in 0..SIDES {
            let corners = [
                at(pair[0], side),
                at(pair[1], side),
                at(pair[1], side + 1),
                at(pair[0], side + 1),
            ];
            push_face(mesh, corners, tint);
        }
    }
    for side in [-1.0, 1.0] {
        let rim = Vec3::new(out * 1.02, up * 0.12, out * 1.02);
        push_box(mesh, middle + Vec3::Y * up * side, rim, METAL);
    }
}

fn push_feet(mesh: &mut MeshData, size: Vec3, floor: f32) {
    for side in [-1.0, 1.0] {
        let at = Vec3::new(
            side * (size.x - FOOT_M.0) * 0.5,
            floor + FOOT_M.1 * 0.5,
            0.0,
        );
        push_box(mesh, at, Vec3::new(FOOT_M.0, FOOT_M.1, FOOT_M.0), CONCRETE);
    }
}

/// Adds a garland `size` metres large across a path along Z.
pub(crate) fn push_garland(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let colors = colors_of(festival_of(color));
    let up = Vec3::Y * floor;
    push_feet(mesh, size, floor);
    for (middle, pole_m) in poles(size, POLE_M) {
        push_box(mesh, up + middle, pole_m, METAL);
        let ball = Vec3::new(middle.x, size.y + 0.05, 0.0);
        push_box(mesh, up + ball, Vec3::splat(0.14), GOLD);
        // Ribbons in the colours wound round it.
        for ring in 0..4_u8 {
            let at = Vec3::new(middle.x, 1.7 + f32::from(ring) * 0.62, 0.0);
            let ribbon = Vec3::new(POLE_M + 0.03, 0.3, POLE_M + 0.03);
            push_box(mesh, up + at, ribbon, colors[usize::from(ring) % 2]);
        }
    }
    const PARTS: usize = 14;
    for part in 0..PARTS {
        let [a, b] = [part, part + 1].map(|end| on_string(size, end as f32 / PARTS as f32));
        let thick = Vec3::Y * STRING_M;
        for corners in [[a, b, b + thick, a + thick], [a + thick, b + thick, b, a]] {
            push_face(mesh, corners.map(|corner| up + corner), METAL);
        }
    }
    for (number, middle) in lanterns(size).enumerate() {
        push_lantern(mesh, up + middle, 1.0, colors[number % 2]);
        push_box(
            mesh,
            up + middle + Vec3::Y * (LANTERN_M.1 * 0.5 + 0.05),
            Vec3::new(STRING_M, 0.1, STRING_M),
            METAL,
        );
    }
    // The flags hang between the lanterns, seen from both ways.
    let share_of_flag = FLAG_M.0 / (size.x - FOOT_M.0);
    for gap in 0..=LANTERNS {
        for flag in 0..FLAGS {
            let aside = (flag as f32 - (FLAGS as f32 - 1.0) * 0.5) * share_of_flag * 1.12;
            let share = gap as f32 / LANTERNS as f32 + aside;
            if !(share_of_flag..=1.0 - share_of_flag).contains(&share) {
                continue;
            }
            let left = on_string(size, share - share_of_flag * 0.5);
            let right = on_string(size, share + share_of_flag * 0.5);
            let tip = (left + right) * 0.5 - Vec3::Y * FLAG_M.1;
            let dyed = colors[(gap + flag) % 3];
            let [left, right, tip] = [left, right, tip].map(|corner| up + corner);
            push_face(mesh, [left, right, tip, tip], dyed);
            push_face(mesh, [tip, tip, right, left], dyed);
        }
    }
}

/// Adds a gate `size` metres large over a path along Z, with the festival's name on both sides.
pub(crate) fn push_festival_gate(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let festival = festival_of(color);
    let colors = colors_of(festival);
    let up = Vec3::Y * floor;
    push_feet(mesh, size, floor);
    for (middle, post_m) in poles(size, POST_M) {
        let parts = 8;
        let part_m = size.y / parts as f32;
        for part in 0..parts {
            let at = Vec3::new(middle.x, part_m * (part as f32 + 0.5), 0.0);
            let dyed = colors[part % 2];
            push_box(mesh, up + at, Vec3::new(post_m.x, part_m, post_m.z), dyed);
        }
        let top = Vec3::new(middle.x, size.y + 0.16, 0.0);
        push_lantern(mesh, up + top, 1.2, colors[1]);
    }
    let between_m = size.x - FOOT_M.0 - POST_M;
    let board = Vec3::new(0.0, size.y - BOARD_M * 0.5 - 0.2, 0.0);
    push_box(
        mesh,
        up + board,
        Vec3::new(between_m, BOARD_M, 0.08),
        colors[0],
    );
    for edge in [-1.0, 1.0] {
        let at = board + Vec3::Y * edge * (BOARD_M * 0.5);
        push_box(mesh, up + at, Vec3::new(between_m, 0.07, 0.12), GOLD);
    }
    let words = festival.name().to_uppercase();
    let (strokes, _) = sign_letters(&words, LETTER_M, f64::from(between_m) * 0.92);
    let foot = board.y - LETTER_M as f32 * 0.5;
    for face in [-1.0, 1.0] {
        for stroke in &strokes {
            // Read from left to right by whoever stands before that face.
            let corners = stroke.map(|(right, over)| {
                up + Vec3::new(face * right as f32, foot + over as f32, face * 0.05)
            });
            push_face(mesh, corners, WARM);
        }
    }
}

/// Adds what shines of a garland at night: its lanterns, and a bulb by each flag.
pub(crate) fn push_garland_lights(mesh: &mut MeshData, color: [f32; 4], at: &dyn Fn(Vec3) -> Vec3) {
    let colors = colors_of(festival_of(color));
    let mut own = MeshData::default();
    for (number, middle) in lanterns(GARLAND_M).enumerate() {
        // Paper with a light in it is brighter than its colour.
        let [red, green, blue, _] = colors[number % 2];
        let lit = [red, green, blue].map(|part| (part * 1.5 + 0.12).min(1.0));
        push_lantern(&mut own, middle, 1.03, [lit[0], lit[1], lit[2], 1.0]);
    }
    let bulbs = LANTERNS * 5;
    for number in 0..=bulbs {
        let place = on_string(GARLAND_M, number as f32 / bulbs as f32);
        push_box(&mut own, place - Vec3::Y * 0.03, Vec3::splat(BULB_M), WARM);
    }
    let base = mesh.positions.len() as u32;
    let turned = |way: Vec3| at(way) - at(Vec3::ZERO);
    let places = own.positions.iter().map(|place| at(Vec3::from(*place)));
    mesh.positions.extend(places.map(|place| place.to_array()));
    let normals = own.normals.iter().map(|way| turned(Vec3::from(*way)));
    mesh.normals.extend(normals.map(|way| way.to_array()));
    mesh.colors.append(&mut own.colors);
    mesh.indices
        .extend(own.indices.iter().map(|index| base + index));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(mesh: &MeshData) -> (Vec3, Vec3) {
        let places = || mesh.positions.iter().map(|place| Vec3::from(*place));
        (
            places().fold(Vec3::splat(f32::MAX), Vec3::min),
            places().fold(Vec3::splat(f32::MIN), Vec3::max),
        )
    }

    #[test]
    fn whoever_walks_under_a_garland_or_a_gate_does_not_touch_it() {
        for festival in Festival::ALL {
            let color = color_of(festival);
            for (push, size, clear_m) in [
                (
                    push_garland as fn(&mut MeshData, Vec3, f32, [f32; 4]),
                    GARLAND_M,
                    3.0,
                ),
                (push_festival_gate, GATE_M, 3.0),
            ] {
                let mut mesh = MeshData::default();
                push(&mut mesh, size, 0.0, color);
                let (low, high) = bounds(&mesh);
                assert!(low.y >= 0.0 && high.y < size.y + 0.5);
                assert!(high.x <= size.x * 0.5 + 1e-3 && low.x >= -size.x * 0.5 - 1e-3);
                // Between the poles nothing hangs lower than people are tall.
                let inner = size.x * 0.5 - FOOT_M.0 - 0.1;
                let lowest = mesh.positions.iter().filter(|it| it[0].abs() < inner);
                let lowest = lowest.map(|it| it[1]).fold(f32::MAX, f32::min);
                assert!(lowest > clear_m, "{lowest}");
                assert!(mesh.indices.len() < 9_000, "{}", mesh.indices.len());
                assert_eq!(mesh.colors.len(), mesh.positions.len());
            }
        }
    }

    #[test]
    fn a_gate_knows_its_festival_by_a_colour_that_was_sent() {
        for festival in Festival::ALL {
            let sent = color_of(festival).map(|part| (part * 255.0).round() / 255.0);
            assert_eq!(festival_of(sent), festival);
        }
    }

    #[test]
    fn the_lights_hang_where_the_lanterns_do() {
        let mut lights = MeshData::default();
        let aside = Vec3::new(3.0, 1.0, -2.0);
        push_garland_lights(&mut lights, color_of(Festival::Lanterns), &|at| at + aside);
        let (low, high) = bounds(&lights);
        assert!(low.y > 3.5 && high.y < GARLAND_M.y + 1.1);
        assert!((low.x + high.x - 6.0).abs() < 0.1);
        assert!(
            lights
                .normals
                .iter()
                .all(|way| (Vec3::from(*way).length() - 1.0).abs() < 0.01)
        );
    }
}
