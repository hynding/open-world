//! A yard sale: a table of odds and ends, a blanket with more of them, a rail of clothes and
//! a sign, on the grass before a house.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// How wide, how high and how deep a yard sale is, in metres.
pub(crate) const YARD_SALE_M: Vec3 = Vec3::new(4.6, 1.62, 2.4);
/// The table's width, height and depth, and how far ahead of the middle it is, in metres.
const TABLE_M: Vec3 = Vec3::new(1.9, 0.74, 0.72);
const TABLE_AHEAD_M: f32 = 0.85;
/// How thick its top and its legs are, in metres.
const TOP_M: f32 = 0.04;
const LEG_M: f32 = 0.035;
/// Where the blanket lies, to the side and ahead, and its size, in metres.
const BLANKET_AT_M: (f32, f32) = (-1.62, 0.5);
const BLANKET_M: Vec3 = Vec3::new(1.2, 0.012, 1.1);
/// Where the rail begins and ends to the side and how far ahead it is, in metres.
const RAIL_M: ((f32, f32), f32) = ((1.12, 2.28), 0.35);
/// How thick its tubes are, and how long the feet it stands on are, in metres.
const TUBE_M: f32 = 0.03;
const FOOT_M: f32 = 0.5;
/// How many clothes hang on it.
const CLOTHES: usize = 8;
/// Where the sign stands, to the side and ahead, its width and height, and how high its top
/// is, in metres.
const SIGN_AT_M: (f32, f32) = (-2.0, 1.17);
const SIGN_M: (f32, f32, f32) = (0.6, 0.38, 1.1);
/// The side of a square that its letters are made of, in metres.
const DOT_M: f32 = 0.023;

const TABLE: [f32; 4] = [0.62, 0.6, 0.55, 1.0];
const TUBE: [f32; 4] = [0.32, 0.33, 0.35, 1.0];
const CARDBOARD: [f32; 4] = [0.42, 0.27, 0.13, 1.0];
const WOOD: [f32; 4] = [0.36, 0.22, 0.1, 1.0];
const INK: [f32; 4] = [0.03, 0.03, 0.05, 1.0];
const WHITE: [f32; 4] = [0.8, 0.78, 0.72, 1.0];
/// What cloth, crockery, books and toys are coloured, as linear red, green and blue.
const TINTS: [[f32; 4]; 9] = [
    [0.55, 0.05, 0.04, 1.0],
    [0.04, 0.14, 0.42, 1.0],
    [0.7, 0.45, 0.05, 1.0],
    [0.05, 0.27, 0.12, 1.0],
    [0.7, 0.68, 0.62, 1.0],
    [0.35, 0.1, 0.32, 1.0],
    [0.05, 0.35, 0.38, 1.0],
    [0.62, 0.25, 0.2, 1.0],
    [0.1, 0.1, 0.12, 1.0],
];
/// The letters on the sign, each by five rows of three dots from the top, the left dot first.
const WORDS: [[[u8; 5]; 4]; 2] = [
    [
        [0b101, 0b101, 0b010, 0b010, 0b010],
        [0b010, 0b101, 0b111, 0b101, 0b101],
        [0b110, 0b101, 0b110, 0b101, 0b101],
        [0b110, 0b101, 0b101, 0b101, 0b110],
    ],
    [
        [0b011, 0b100, 0b010, 0b001, 0b110],
        [0b010, 0b101, 0b111, 0b101, 0b101],
        [0b100, 0b100, 0b100, 0b100, 0b111],
        [0b111, 0b100, 0b110, 0b100, 0b111],
    ],
];

/// The solid parts of a yard sale, the table and the rail of clothes, as boxes: the middle of
/// each from the ground under the sale's, and its size, in metres.
pub(crate) fn yard_sale_solids() -> [(Vec3, Vec3); 2] {
    let ((from, to), ahead_m) = RAIL_M;
    [
        (Vec3::new(0.0, TABLE_M.y * 0.5, -TABLE_AHEAD_M), TABLE_M),
        (
            Vec3::new((from + to) * 0.5, YARD_SALE_M.y * 0.5, -ahead_m),
            Vec3::new(to - from, YARD_SALE_M.y, 0.3),
        ),
    ]
}

/// Adds a yard sale `size` metres large on a `floor`, with those who come to it towards -Z.
/// What there is goes with its `color`.
pub(crate) fn push_yard_sale(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let first = mesh.positions.len();
    let mut drawn = (color[0] * 40.0 + color[1] * 90.0 + color[2] * 170.0) as usize;
    let mut tint = || {
        drawn = (drawn * 5 + 7) % 1024;
        TINTS[(drawn / 3) % TINTS.len()]
    };
    push_table(mesh, &mut tint);
    push_blanket(mesh, color, &mut tint);
    push_rail(mesh, &mut tint);
    push_sign(mesh);
    let grown = Vec3::new(
        size.x / YARD_SALE_M.x,
        size.y / YARD_SALE_M.y,
        size.z / YARD_SALE_M.z,
    );
    for position in mesh.positions.iter_mut().skip(first) {
        position[0] *= grown.x;
        position[1] = floor + position[1] * grown.y;
        position[2] *= grown.z;
    }
}

/// Puts a box on something `up` metres high, at so far to the side and ahead of the middle.
fn put(mesh: &mut MeshData, (aside, ahead): (f32, f32), up: f32, size: Vec3, color: [f32; 4]) {
    let middle = Vec3::new(aside, up + size.y * 0.5, -ahead);
    push_box(mesh, middle, size, color);
}

fn push_table(mesh: &mut MeshData, tint: &mut dyn FnMut() -> [f32; 4]) {
    let top = TABLE_M.y;
    let under = top - TOP_M;
    let size = Vec3::new(TABLE_M.x, TOP_M, TABLE_M.z);
    put(mesh, (0.0, TABLE_AHEAD_M), under, size, TABLE);
    let (half_w, half_d) = (TABLE_M.x * 0.5 - 0.1, TABLE_M.z * 0.5 - 0.06);
    for (aside, ahead) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let at = (aside * half_w, TABLE_AHEAD_M + ahead * half_d);
        put(mesh, at, 0.0, Vec3::new(LEG_M, under, LEG_M), TUBE);
    }
    // A lamp with its shade.
    let lamp = (-0.76, TABLE_AHEAD_M - 0.12);
    put(mesh, lamp, top, Vec3::new(0.14, 0.03, 0.14), WOOD);
    put(mesh, lamp, top + 0.03, Vec3::new(0.03, 0.24, 0.03), WOOD);
    put(mesh, lamp, top + 0.24, Vec3::new(0.24, 0.18, 0.24), WHITE);
    // Books, standing in a box with the backs up.
    let books = (-0.36, TABLE_AHEAD_M + 0.12);
    put(mesh, books, top, Vec3::new(0.4, 0.13, 0.24), CARDBOARD);
    for number in 0..9_u8 {
        let aside = books.0 + (f32::from(number) - 4.0) * 0.04;
        let high = 0.17 + 0.015 * f32::from(number * 5 % 4);
        let size = Vec3::new(0.034, high, 0.19);
        put(mesh, (aside, books.1), top, size, tint());
    }
    // Plates in a pile, cups, a clock, a toaster and a toy car.
    for number in 0..4_u8 {
        let up = top + f32::from(number) * 0.022;
        let at = (0.02, TABLE_AHEAD_M - 0.14);
        put(mesh, at, up, Vec3::new(0.21, 0.014, 0.21), WHITE);
    }
    for number in 0..4_u8 {
        let at = (
            0.05 + 0.11 * f32::from(number % 2),
            TABLE_AHEAD_M + 0.12 + 0.12 * f32::from(number / 2),
        );
        put(mesh, at, top, Vec3::new(0.07, 0.09, 0.07), tint());
    }
    let clock = (0.4, TABLE_AHEAD_M - 0.18);
    put(mesh, clock, top, Vec3::new(0.24, 0.26, 0.08), WOOD);
    let face = Vec3::new(0.15, 0.15, 0.01);
    put(mesh, (clock.0, clock.1 + 0.045), top + 0.06, face, WHITE);
    let toaster = (0.74, TABLE_AHEAD_M - 0.1);
    put(mesh, toaster, top, Vec3::new(0.28, 0.19, 0.17), TUBE);
    let car = (0.55, TABLE_AHEAD_M + 0.2);
    let paint = tint();
    put(mesh, car, top + 0.015, Vec3::new(0.24, 0.05, 0.1), paint);
    put(mesh, car, top + 0.065, Vec3::new(0.12, 0.04, 0.09), INK);
    // Boxes that are not unpacked yet, under it.
    put(
        mesh,
        (-0.45, TABLE_AHEAD_M),
        0.0,
        Vec3::new(0.5, 0.36, 0.4),
        CARDBOARD,
    );
    let other = shade(CARDBOARD, 0.8);
    let size = Vec3::new(0.42, 0.28, 0.38);
    put(mesh, (0.35, TABLE_AHEAD_M - 0.04), 0.0, size, other);
}

fn push_blanket(mesh: &mut MeshData, color: [f32; 4], tint: &mut dyn FnMut() -> [f32; 4]) {
    put(mesh, BLANKET_AT_M, 0.0, BLANKET_M, color);
    let up = BLANKET_M.y;
    let (aside, ahead) = BLANKET_AT_M;
    // Games in their boxes, one on the other.
    for number in 0..3_u8 {
        let on = up + f32::from(number) * 0.055;
        let less = 0.03 * f32::from(number);
        let size = Vec3::new(0.42 - less, 0.05, 0.3);
        put(mesh, (aside - 0.32, ahead - 0.3), on, size, tint());
    }
    // A pair of boots.
    for side in [-0.07, 0.07] {
        let at = (aside + 0.1 + side, ahead - 0.28);
        put(mesh, at, up, Vec3::new(0.09, 0.08, 0.27), WOOD);
        let leg = (at.0, at.1 - 0.08);
        put(mesh, leg, up + 0.08, Vec3::new(0.09, 0.17, 0.11), WOOD);
    }
    // A suitcase, a bear and a radio.
    let case = tint();
    let at = (aside + 0.4, ahead - 0.2);
    put(mesh, at, up, Vec3::new(0.2, 0.4, 0.55), case);
    let handle = Vec3::new(0.03, 0.04, 0.16);
    put(mesh, at, up + 0.4, handle, INK);
    let bear = (aside - 0.05, ahead + 0.25);
    put(mesh, bear, up, Vec3::new(0.16, 0.17, 0.13), WOOD);
    put(mesh, bear, up + 0.17, Vec3::new(0.12, 0.11, 0.11), WOOD);
    for side in [-0.05, 0.05] {
        let ear = Vec3::new(0.035, 0.04, 0.03);
        put(mesh, (bear.0 + side, bear.1), up + 0.27, ear, WOOD);
    }
    let radio = (aside - 0.4, ahead + 0.25);
    put(mesh, radio, up, Vec3::new(0.32, 0.18, 0.1), INK);
    for side in [-0.09, 0.09] {
        let speaker = (radio.0 + side, radio.1 + 0.055);
        put(mesh, speaker, up + 0.04, Vec3::new(0.1, 0.1, 0.01), TUBE);
    }
}

fn push_rail(mesh: &mut MeshData, tint: &mut dyn FnMut() -> [f32; 4]) {
    let ((from, to), ahead) = RAIL_M;
    let top = YARD_SALE_M.y;
    for aside in [from, to] {
        put(
            mesh,
            (aside, ahead),
            0.0,
            Vec3::new(TUBE_M, top, TUBE_M),
            TUBE,
        );
        let foot = Vec3::new(TUBE_M, TUBE_M, FOOT_M);
        put(mesh, (aside, ahead), 0.0, foot, TUBE);
    }
    let middle = f32::midpoint(from, to);
    let bar = Vec3::new(to - from, TUBE_M, TUBE_M);
    put(mesh, (middle, ahead), top - TUBE_M, bar, TUBE);
    let apart = (to - from - 0.2) / CLOTHES as f32;
    for number in 0..CLOTHES {
        let aside = from + 0.1 + (number as f32 + 0.5) * apart;
        // Shirts and longer coats, seen from their sleeves.
        let long = [0.72, 0.68, 1.02, 0.7, 0.75, 0.95, 0.66, 0.74][number % CLOTHES];
        let cloth = tint();
        let size = Vec3::new(0.05, long, 0.38);
        put(mesh, (aside, ahead), top - 0.09 - long, size, cloth);
        let sleeve = Vec3::new(0.055, 0.5, 0.1);
        let darker = shade(cloth, 0.8);
        put(mesh, (aside, ahead + 0.2), top - 0.63, sleeve, darker);
        let hook = Vec3::new(0.012, 0.07, 0.012);
        put(mesh, (aside, ahead), top - 0.09, hook, TUBE);
    }
}

fn push_sign(mesh: &mut MeshData) {
    let (aside, ahead) = SIGN_AT_M;
    let (wide, high, top) = SIGN_M;
    put(
        mesh,
        (aside, ahead - 0.03),
        0.0,
        Vec3::new(0.04, top - 0.04, 0.03),
        WOOD,
    );
    let board = Vec3::new(wide, high, 0.02);
    put(mesh, (aside, ahead), top - high, board, WHITE);
    // The letters, as whoever stands before it reads them: they look the other way than the
    // sign, so what is left to them is on the +X side.
    let z = -ahead - 0.012;
    for (row, word) in WORDS.iter().enumerate() {
        let head = top - 0.05 - row as f32 * 0.16;
        for (place, letter) in word.iter().enumerate() {
            let left = aside + DOT_M * (7.5 - place as f32 * 4.0);
            for (line, dots) in letter.iter().enumerate() {
                for dot in 0..3_u8 {
                    if dots & (0b100 >> dot) == 0 {
                        continue;
                    }
                    let x = left - DOT_M * f32::from(dot);
                    let y = head - DOT_M * line as f32;
                    push_face(
                        mesh,
                        [
                            Vec3::new(x, y - DOT_M, z),
                            Vec3::new(x - DOT_M, y - DOT_M, z),
                            Vec3::new(x - DOT_M, y, z),
                            Vec3::new(x, y, z),
                        ],
                        INK,
                    );
                }
            }
        }
    }
}
