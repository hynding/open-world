//! How ships look that pass far out at sea: one that carries containers and one that carries
//! oil. Nobody's name or colours are on them.
//!
//! X is to the right, Y up from the water, and the bow is towards -Z.

use crate::car_mesh::push_face;
use crate::primitives::{push_box, shade};
use ow_math::{SeededRng, Vec3};
use ow_port_render::MeshData;

type Color = [f32; 4];

/// The hull from the bow to the stern: how far back, as a share of the length, half the width
/// at the deck and at the water, as shares of half the width, and how much higher than the deck
/// the side is, in metres.
const HULL: [(f32, f32, f32, f32); 9] = [
    (-0.5, 0.02, 0.0, 4.5),
    (-0.485, 0.3, 0.02, 4.3),
    (-0.46, 0.55, 0.16, 4.0),
    (-0.42, 0.82, 0.45, 3.6),
    (-0.41, 0.86, 0.52, 0.0),
    (-0.34, 1.0, 0.88, 0.0),
    (-0.28, 1.0, 1.0, 0.0),
    (0.42, 1.0, 0.95, 0.0),
    (0.5, 0.88, 0.55, 0.0),
];
/// How far under the water the hull is drawn, and how high the band over the water is, in
/// metres.
const UNDER_M: f32 = 4.0;
const BAND_M: f32 = 1.4;
/// Where the house is that the ship is steered from, how long it is and how high over the
/// deck, as a share of the length and in metres, and how high one floor of it is.
const HOUSE_BACK: f32 = 0.36;
const HOUSE_LONG_M: f32 = 13.0;
const HOUSE_FLOORS: usize = 8;
const FLOOR_M: f32 = 2.9;
/// A container: how wide, how high and how long, and how far apart one row and the next are, in
/// metres.
const BOX_M: Vec3 = Vec3::new(2.44, 2.6, 12.2);
const ROWS_APART_M: f32 = 13.6;
const ASIDE_M: f32 = 2.55;
/// Between where containers stand, as shares of the length, and how high at most.
const STACKS: (f32, f32) = (-0.36, 0.29);
const STACKS_HIGH: (i64, i64) = (3, 7);

const HULLS: [Color; 5] = [
    [0.02, 0.05, 0.13, 1.0],
    [0.02, 0.1, 0.07, 1.0],
    [0.22, 0.03, 0.025, 1.0],
    [0.03, 0.03, 0.035, 1.0],
    [0.04, 0.09, 0.16, 1.0],
];
const RED: Color = [0.2, 0.03, 0.02, 1.0];
const DECK: Color = [0.16, 0.05, 0.035, 1.0];
const WHITE: Color = [0.72, 0.72, 0.68, 1.0];
const GLASS: Color = [0.03, 0.04, 0.05, 1.0];
const STEEL: Color = [0.35, 0.34, 0.31, 1.0];
/// The colours of containers.
const BOXES: [Color; 7] = [
    [0.3, 0.045, 0.03, 1.0],
    [0.03, 0.1, 0.28, 1.0],
    [0.42, 0.15, 0.02, 1.0],
    [0.35, 0.35, 0.33, 1.0],
    [0.03, 0.2, 0.12, 1.0],
    [0.16, 0.04, 0.03, 1.0],
    [0.02, 0.22, 0.3, 1.0],
];

/// Whether a ship of a look carries containers. The others carry oil.
fn has_containers(number: u64) -> bool {
    number < 3
}

/// The hull of a ship so wide, high to its deck and long, in metres.
fn push_hull(mesh: &mut MeshData, size: Vec3, color: Color) {
    // The corners of one side at a ring, from under the water to the edge.
    let line = |(back, deck, water, over_m): (f32, f32, f32, f32), side: f32| {
        let half = size.x * 0.5 * side;
        let z = back * size.z;
        let at = |wide: f32, up: f32| Vec3::new(half * wide, up, z);
        let band = water + (deck - water) * (BAND_M / size.y);
        [
            at(water, -UNDER_M),
            at(water, 0.0),
            at(band, BAND_M),
            at(deck, size.y + over_m),
        ]
    };
    for pair in HULL.windows(2) {
        let &[from, to] = pair else { continue };
        for side in [-1.0_f32, 1.0] {
            let (near, far) = (line(from, side), line(to, side));
            for part in 0..3 {
                let corners = [near[part], near[part + 1], far[part + 1], far[part]];
                let [a, b, c, d] = corners;
                let corners = if side > 0.0 { corners } else { [d, c, b, a] };
                push_face(mesh, corners, if part < 2 { RED } else { color });
            }
        }
        let (left, right) = (
            (line(from, -1.0)[3], line(to, -1.0)[3]),
            (line(from, 1.0)[3], line(to, 1.0)[3]),
        );
        push_face(mesh, [left.0, left.1, right.1, right.0], DECK);
    }
    let last = HULL[HULL.len() - 1];
    let (left, right) = (line(last, -1.0), line(last, 1.0));
    for part in 0..3 {
        push_face(
            mesh,
            [left[part], right[part], right[part + 1], left[part + 1]],
            if part < 2 { RED } else { color },
        );
    }
}

/// The house at the back of a ship: its floors with their windows, the bridge across the whole
/// width on top, the funnel and the masts.
fn push_house(mesh: &mut MeshData, size: Vec3, color: Color) {
    let (middle_m, wide_m) = (HOUSE_BACK * size.z, size.x * 0.78);
    let high_m = HOUSE_FLOORS as f32 * FLOOR_M;
    let top_m = size.y + high_m;
    push_box(
        mesh,
        Vec3::new(0.0, size.y + high_m * 0.5, middle_m),
        Vec3::new(wide_m, high_m, HOUSE_LONG_M),
        WHITE,
    );
    for up_m in windows_m(size) {
        push_box(
            mesh,
            Vec3::new(0.0, up_m, middle_m),
            Vec3::new(wide_m * 0.92, 0.9, HOUSE_LONG_M + 0.2),
            GLASS,
        );
    }
    // The bridge.
    push_box(
        mesh,
        Vec3::new(0.0, top_m + 1.5, middle_m - 1.5),
        Vec3::new(size.x, 3.0, 7.0),
        WHITE,
    );
    push_box(
        mesh,
        Vec3::new(0.0, top_m + 1.9, middle_m - 1.6),
        Vec3::new(size.x * 0.96, 1.2, 7.2),
        GLASS,
    );
    push_box(
        mesh,
        Vec3::new(0.0, size.y + high_m * 0.52, middle_m + 13.0),
        Vec3::new(size.x * 0.28, high_m * 1.04, 8.0),
        color,
    );
    push_box(
        mesh,
        Vec3::new(0.0, size.y + high_m * 1.06, middle_m + 13.0),
        Vec3::new(size.x * 0.24, 2.0, 7.0),
        shade(STEEL, 0.3),
    );
    for (back_m, up_m, from_m) in masts_m(size) {
        push_box(
            mesh,
            Vec3::new(0.0, (up_m + from_m) * 0.5, back_m),
            Vec3::new(0.9, up_m - from_m, 0.9),
            WHITE,
        );
    }
}

/// How high the rows of windows of the house are, in metres.
fn windows_m(size: Vec3) -> impl Iterator<Item = f32> {
    (1..HOUSE_FLOORS).map(move |floor| size.y + (floor as f32 + 0.55) * FLOOR_M)
}

/// The masts with the white lights: how far back each is, how high it goes and from where, in
/// metres.
fn masts_m(size: Vec3) -> [(f32, f32, f32); 2] {
    let house_m = size.y + HOUSE_FLOORS as f32 * FLOOR_M;
    [
        (-0.44 * size.z, size.y + 17.0, size.y),
        (HOUSE_BACK * size.z, house_m + 11.0, house_m),
    ]
}

/// The containers of a ship, as stacks of uneven height. Those within others are left out.
fn push_containers(mesh: &mut MeshData, size: Vec3, rng: &mut SeededRng) {
    let aside = ((size.x - 0.6) / ASIDE_M).floor() as i32;
    let rows = ((STACKS.1 - STACKS.0) * size.z / ROWS_APART_M).floor() as i32;
    for row in 0..rows {
        let back_m = STACKS.0 * size.z + (row as f32 + 0.5) * ROWS_APART_M;
        let (least, most) = STACKS_HIGH;
        let high = least + rng.index((most - least) as usize) as i64;
        for place in 0..aside {
            let own = (high - rng.index(2) as i64).max(1);
            let at_edge = place == 0 || place == aside - 1;
            let right_m = (place as f32 - (aside - 1) as f32 * 0.5) * ASIDE_M;
            for level in 0..own {
                let color = BOXES[rng.index(BOXES.len())];
                if !at_edge && level + 2 < least.max(own) {
                    continue;
                }
                push_box(
                    mesh,
                    Vec3::new(
                        right_m,
                        size.y + 0.8 + (level as f32 + 0.5) * BOX_M.y,
                        back_m,
                    ),
                    BOX_M * 0.985,
                    color,
                );
            }
        }
    }
}

/// What is on the deck of a ship that carries oil: pipes along it, and a derrick for hoses.
fn push_pipes(mesh: &mut MeshData, size: Vec3) {
    let (from_m, to_m) = (-0.38 * size.z, 0.3 * size.z);
    let (middle_m, long_m) = ((from_m + to_m) * 0.5, to_m - from_m);
    for right_m in [-3.0_f32, -1.0, 1.0, 3.0] {
        push_box(
            mesh,
            Vec3::new(right_m, size.y + 1.6, middle_m),
            Vec3::new(0.7, 0.7, long_m),
            STEEL,
        );
    }
    // The pipes across, where hoses are joined on, and the tanks' hatches.
    for along_m in [-6.0_f32, -2.0, 2.0, 6.0] {
        push_box(
            mesh,
            Vec3::new(0.0, size.y + 1.9, middle_m + along_m),
            Vec3::new(size.x * 0.86, 0.7, 0.7),
            STEEL,
        );
    }
    for tank in 0..10 {
        let back_m = from_m + (tank as f32 + 0.5) / 10.0 * long_m;
        for side in [-0.3_f32, 0.3] {
            push_box(
                mesh,
                Vec3::new(side * size.x, size.y + 0.7, back_m),
                Vec3::new(2.2, 1.4, 2.2),
                shade(DECK, 1.4),
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        push_box(
            mesh,
            Vec3::new(side * size.x * 0.22, size.y + 8.0, middle_m),
            Vec3::new(1.1, 16.0, 1.1),
            WHITE,
        );
    }
}

/// A ship of a look, so wide, high to its deck and long, in metres.
pub(crate) fn ship_mesh(number: u64, size: Vec3) -> MeshData {
    let mut mesh = MeshData::default();
    let mut rng = SeededRng::new(number * 31 + 7);
    let color = HULLS[number as usize % HULLS.len()];
    push_hull(&mut mesh, size, color);
    if has_containers(number) {
        push_containers(&mut mesh, size, &mut rng);
    } else {
        push_pipes(&mut mesh, size);
    }
    push_house(&mut mesh, size, color);
    mesh.uvs.clear();
    mesh
}

/// What is lit of the same ship at night: the windows of its house, the lights on its masts and
/// those along its deck.
pub(crate) fn ship_lights_mesh(number: u64, size: Vec3) -> MeshData {
    let mut mesh = MeshData::default();
    let white = [1.0; 4];
    let mut rng = SeededRng::new(number * 31 + 8);
    let (middle_m, wide_m) = (HOUSE_BACK * size.z, size.x * 0.78);
    let places = 12;
    for up_m in windows_m(size) {
        for place in 0..places {
            if rng.next_f64() > 0.6 {
                continue;
            }
            let right_m = ((place as f32 + 0.5) / places as f32 - 0.5) * wide_m * 0.9;
            push_box(
                &mut mesh,
                Vec3::new(right_m, up_m, middle_m),
                Vec3::new(1.1, 0.8, HOUSE_LONG_M + 0.4),
                white,
            );
        }
    }
    for (back_m, up_m, _) in masts_m(size) {
        push_box(
            &mut mesh,
            Vec3::new(0.0, up_m, back_m),
            Vec3::ONE * 1.6,
            white,
        );
    }
    for place in 0..6 {
        let back_m = (-0.36 + 0.13 * place as f32) * size.z;
        for side in [-0.5_f32, 0.5] {
            push_box(
                &mut mesh,
                Vec3::new(side * size.x, size.y + 1.4, back_m),
                Vec3::ONE * 0.8,
                white,
            );
        }
    }
    mesh.uvs.clear();
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ship_is_as_large_as_it_says_and_its_lights_are_on_it() {
        for number in 0..5 {
            let size = Vec3::new(32.0, 10.0, 230.0);
            let ship = ship_mesh(number, size);
            assert!(ship.indices.len() < 60_000, "{}", ship.indices.len());
            for mesh in [&ship, &ship_lights_mesh(number, size)] {
                for at in &mesh.positions {
                    assert!(at[0].abs() <= 17.1 && at[2].abs() <= 115.1, "{at:?}");
                    assert!((-4.1..56.0).contains(&at[1]), "{at:?}");
                }
            }
        }
    }

    #[test]
    fn the_sides_of_a_hull_are_seen_from_outside() {
        let mut mesh = MeshData::default();
        push_hull(&mut mesh, Vec3::new(30.0, 10.0, 200.0), WHITE);
        for (at, normal) in mesh.positions.iter().zip(&mesh.normals) {
            if normal[0].abs() > 0.9 {
                assert!(at[0] * normal[0] >= 0.0, "{at:?} {normal:?}");
            }
        }
        let down = mesh.normals.iter().zip(&mesh.colors);
        assert!(
            down.filter(|(_, color)| **color == DECK)
                .all(|(normal, _)| normal[1] > 0.3)
        );
    }
}
