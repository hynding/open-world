//! A stone chess table with its two stools, and the pieces on it.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// How wide, high and long a table and its stools are together, in metres.
pub(crate) const CHESS_TABLE_M: Vec3 = Vec3::new(0.74, 0.74, 1.9);
/// How far from the middle of the table the middle of each stool is, in metres.
pub(crate) const STOOL_AT_M: f32 = 0.74;
/// How wide a square of the board is, in metres.
const SQUARE_M: f32 = 0.066;
/// How thick the top of the table and that of a stool is, and how high a stool, in metres.
const TOP_THICK_M: f32 = 0.07;
const STOOL_HIGH_M: f32 = 0.45;
const STOOL_WIDE_M: f32 = 0.4;
/// How high the board and what marks the last move lie over the top, in metres.
const BOARD_UP_M: f32 = 0.004;
const MARK_UP_M: f32 = 0.003;
const STONE: [f32; 4] = [0.42, 0.4, 0.37, 1.0];
const LIGHT: [f32; 4] = [0.68, 0.62, 0.48, 1.0];
const DARK: [f32; 4] = [0.07, 0.13, 0.08, 1.0];
const MARK: [f32; 4] = [0.75, 0.5, 0.04, 1.0];
const WHITE: [f32; 4] = [0.8, 0.76, 0.66, 1.0];
const BLACK: [f32; 4] = [0.018, 0.015, 0.014, 1.0];
/// How many sides a turned piece has.
const SIDES: usize = 8;

/// How high each ring of a turned piece is and how thick, in metres.
type Turned = &'static [(f32, f32)];
const PAWN: Turned = &[
    (0.0, 0.021),
    (0.008, 0.021),
    (0.014, 0.012),
    (0.036, 0.008),
    (0.042, 0.014),
    (0.054, 0.014),
    (0.062, 0.0),
];
const KNIGHT: Turned = &[(0.0, 0.024), (0.01, 0.024), (0.018, 0.015), (0.026, 0.0)];
const BISHOP: Turned = &[
    (0.0, 0.023),
    (0.01, 0.023),
    (0.018, 0.012),
    (0.056, 0.009),
    (0.064, 0.016),
    (0.078, 0.013),
    (0.094, 0.0),
];
const ROOK: Turned = &[
    (0.0, 0.025),
    (0.01, 0.025),
    (0.018, 0.017),
    (0.052, 0.015),
    (0.056, 0.021),
    (0.074, 0.021),
    (0.075, 0.013),
    (0.066, 0.0),
];
const QUEEN: Turned = &[
    (0.0, 0.026),
    (0.012, 0.026),
    (0.022, 0.014),
    (0.076, 0.01),
    (0.094, 0.021),
    (0.096, 0.012),
    (0.11, 0.0),
];
const KING: Turned = &[
    (0.0, 0.026),
    (0.012, 0.026),
    (0.022, 0.015),
    (0.08, 0.012),
    (0.098, 0.019),
    (0.106, 0.008),
    (0.107, 0.0),
];

/// The solid parts of a table and its stools: the middle of each from the ground and its
/// size, in metres.
pub(crate) fn chess_table_solids() -> [(Vec3, Vec3); 3] {
    let stool = |side: f32| {
        (
            Vec3::new(0.0, STOOL_HIGH_M * 0.5, STOOL_AT_M * side),
            Vec3::new(STOOL_WIDE_M, STOOL_HIGH_M, STOOL_WIDE_M),
        )
    };
    let table = Vec3::new(CHESS_TABLE_M.x, CHESS_TABLE_M.y, CHESS_TABLE_M.x);
    [
        (Vec3::Y * (CHESS_TABLE_M.y * 0.5), table),
        stool(-1.0),
        stool(1.0),
    ]
}

/// The middle of a square, 0 to 63, from the middle of the board, in metres.
fn square_at(square: u8) -> (f32, f32) {
    let (column, row) = (f32::from(square % 8), f32::from(square / 8));
    ((column - 3.5) * SQUARE_M, (3.5 - row) * SQUARE_M)
}

/// Adds a flat plate that is seen from above.
fn push_plate(mesh: &mut MeshData, middle: Vec3, half_m: f32, color: [f32; 4]) {
    let at = |x: f32, z: f32| middle + Vec3::new(x * half_m, 0.0, z * half_m);
    push_face(
        mesh,
        [at(-1.0, 1.0), at(1.0, 1.0), at(1.0, -1.0), at(-1.0, -1.0)],
        color,
    );
}

/// Adds a table whose foot is at `floor`, with a stool on the side of -Z and one on that of
/// +Z.
pub(crate) fn push_chess_table(mesh: &mut MeshData, floor: f32) {
    let top_m = CHESS_TABLE_M.y;
    let wide = CHESS_TABLE_M.x;
    let boxes = [
        (0.0, top_m - TOP_THICK_M * 0.5, wide, TOP_THICK_M, 1.0),
        (
            0.0,
            (top_m - TOP_THICK_M) * 0.5,
            0.26,
            top_m - TOP_THICK_M,
            0.8,
        ),
        (0.0, 0.03, 0.44, 0.06, 0.7),
    ];
    let stools = [-STOOL_AT_M, STOOL_AT_M].into_iter().flat_map(|z| {
        let under = STOOL_HIGH_M - TOP_THICK_M;
        [
            (
                z,
                STOOL_HIGH_M - TOP_THICK_M * 0.5,
                STOOL_WIDE_M,
                TOP_THICK_M,
                1.0,
            ),
            (z, under * 0.5, 0.2, under, 0.8),
        ]
    });
    for (z, up, wide, high, tint) in boxes.into_iter().chain(stools) {
        push_box(
            mesh,
            Vec3::new(0.0, floor + up, z),
            Vec3::new(wide, high, wide),
            shade(STONE, tint),
        );
    }
    for square in 0..64 {
        let (x, z) = square_at(square);
        let is_dark = (square % 8 + square / 8).is_multiple_of(2);
        push_plate(
            mesh,
            Vec3::new(x, floor + top_m + BOARD_UP_M, z),
            SQUARE_M * 0.5,
            if is_dark { DARK } else { LIGHT },
        );
    }
}

/// Adds a piece turned on a lathe that stands at a place.
fn push_turned(mesh: &mut MeshData, foot: Vec3, rings: Turned, color: [f32; 4]) {
    let at = |(up, thick): (f32, f32), side: usize| {
        let (sin, cos) = (side as f32 / SIDES as f32 * TAU).sin_cos();
        foot + Vec3::new(sin * thick, up, cos * thick)
    };
    for pair in rings.windows(2) {
        let &[low, high] = pair else { continue };
        for side in 0..SIDES {
            let next = side + 1;
            push_face(
                mesh,
                [at(low, side), at(low, next), at(high, next), at(high, side)],
                color,
            );
        }
    }
}

/// The pieces of a game on the table whose foot is at the origin. `squares` holds what is on
/// two squares in each byte, and `last` the two squares of the last move.
pub(crate) fn chessmen_mesh(squares: &[u8; 32], last: [u8; 2]) -> MeshData {
    let mut mesh = MeshData::default();
    let up_m = CHESS_TABLE_M.y + BOARD_UP_M;
    if last[0] != last[1] {
        for square in last.into_iter().filter(|square| *square < 64) {
            let (x, z) = square_at(square);
            let middle = Vec3::new(x, up_m + MARK_UP_M, z);
            push_plate(&mut mesh, middle, SQUARE_M * 0.46, MARK);
        }
    }
    for square in 0..64_u8 {
        let both = squares[usize::from(square / 2)];
        let what = if square.is_multiple_of(2) {
            both & 0xf
        } else {
            both >> 4
        };
        if !(1..=12).contains(&what) {
            continue;
        }
        let is_white = what <= 6;
        let color = if is_white { WHITE } else { BLACK };
        let (x, z) = square_at(square);
        let foot = Vec3::new(x, up_m + MARK_UP_M, z);
        let rings = [PAWN, KNIGHT, BISHOP, ROOK, QUEEN, KING][usize::from((what - 1) % 6)];
        push_turned(&mut mesh, foot, rings, color);
        // A knight's head looks at the other side, and a king has a cross on.
        let ahead = if is_white { -1.0 } else { 1.0 };
        let more: &[(f32, f32, [f32; 3])] = match (what - 1) % 6 {
            1 => &[
                (0.042, -0.004, [0.016, 0.044, 0.02]),
                (0.062, 0.008, [0.015, 0.02, 0.036]),
            ],
            5 => &[
                (0.116, 0.0, [0.005, 0.024, 0.005]),
                (0.118, 0.0, [0.016, 0.005, 0.005]),
            ],
            _ => &[],
        };
        for (up, before, size) in more {
            let middle = foot + Vec3::new(0.0, *up, *before * ahead);
            push_box(&mut mesh, middle, Vec3::from_array(*size), color);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pieces_stand_on_their_squares() {
        let empty = chessmen_mesh(&[0; 32], [0, 0]);
        assert!(empty.positions.is_empty());
        // A white king on e1, whose square is dark and in the row nearest to +Z.
        let mut squares = [0; 32];
        squares[2] = 6;
        let king = chessmen_mesh(&squares, [0, 0]);
        let (x, z) = square_at(4);
        assert!(x > 0.0 && z > 0.2);
        for at in &king.positions {
            assert!((at[0] - x).abs() < SQUARE_M * 0.5 && (at[2] - z).abs() < SQUARE_M * 0.5);
            assert!((CHESS_TABLE_M.y..CHESS_TABLE_M.y + 0.15).contains(&at[1]));
        }
        // What cannot be is left out, and the last move is marked.
        assert!(chessmen_mesh(&[0xff; 32], [0, 0]).positions.is_empty());
        assert_eq!(chessmen_mesh(&[0; 32], [12, 28]).positions.len(), 8);
    }
}
