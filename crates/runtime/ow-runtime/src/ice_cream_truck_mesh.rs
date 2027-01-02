//! An ice cream truck: a white van with a window on its right side and a cone on its roof.

use crate::car_mesh::push_face;
use crate::car_mesh::{CAB_GLASS, push_pane};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::TAU;

/// Its width, height with the cone, and length, in metres.
pub(crate) const ICE_CREAM_TRUCK_M: Vec3 = Vec3::new(2.05, 3.5, 5.4);
/// How far behind its front the middle of its window is, in metres.
pub(crate) const WINDOW_BEHIND_FRONT_M: f32 = 3.1;
/// How high the body is off the ground and how high its roof is, in metres.
const BODY_M: (f32, f32) = (0.38, 2.55);
/// How far back the front of the body is over the bonnet, in metres.
const BONNET_M: f32 = 0.6;
/// The window: how long it is, its sill and its top, in metres.
const WINDOW_M: (f32, (f32, f32)) = (1.7, (1.25, 2.1));
/// How deep the window goes in, in metres.
const DEEP_M: f32 = 0.7;
/// How far out the flap over the open window goes, in metres.
const FLAP_M: f32 = 0.75;
/// The radius and the width of its wheels, and where its axles are from the front, in
/// metres.
const WHEEL_M: (f32, f32) = (0.37, 0.23);
const AXLES_M: [f32; 2] = [0.95, 4.25];
/// The cone on the roof: how far behind the front it stands, how high its wafer is and how
/// wide at the top, in metres.
const CONE_M: (f32, f32, f32) = (1.7, 0.42, 0.24);
/// The three rounds of cream on it: how high each starts over the wafer, how high it is, and
/// its radius at the bottom and at the top, in metres.
const CREAM_M: [(f32, f32, f32, f32); 3] = [
    (0.0, 0.18, 0.3, 0.24),
    (0.18, 0.16, 0.24, 0.15),
    (0.34, 0.19, 0.15, 0.01),
];
/// How many sides the cone has.
const SIDES: u8 = 10;

const DARK: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const STEEL: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
const INSIDE: [f32; 4] = [0.5, 0.52, 0.52, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
const TAIL: [f32; 4] = [0.4, 0.02, 0.02, 1.0];
const AMBER: [f32; 4] = [0.8, 0.35, 0.02, 1.0];
const WAFER: [f32; 4] = [0.55, 0.27, 0.08, 1.0];
const CREAM: [f32; 4] = [0.88, 0.82, 0.7, 1.0];
const STICK: [f32; 4] = [0.6, 0.42, 0.22, 1.0];
/// The colours of the band along the body, of the flap and of the ices in the pictures.
const BAND: [f32; 4] = [0.15, 0.5, 0.62, 1.0];
const ICES: [[f32; 4]; 5] = [
    [0.8, 0.08, 0.12, 1.0],
    [0.9, 0.42, 0.04, 1.0],
    [0.85, 0.3, 0.45, 1.0],
    [0.12, 0.45, 0.2, 1.0],
    [0.16, 0.07, 0.035, 1.0],
];

/// Adds one that faces -Z. `size` is its width, height and length with its wheels on the
/// `floor`, in metres. Its window `is_open` while it sells.
pub(crate) fn push_ice_cream_truck(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    is_open: bool,
) {
    let first = mesh.positions.len();
    push_as_built(mesh, color, is_open);
    push_windows(mesh);
    let own = ICE_CREAM_TRUCK_M;
    for position in mesh.positions.iter_mut().skip(first) {
        position[0] *= size.x / own.x;
        position[1] = floor + position[1] * size.y / own.y;
        position[2] *= size.z / own.z;
    }
}

/// Adds its windows. Each is told by how far out, up and back from its front it reaches, in
/// metres, and the way it faces.
fn push_windows(mesh: &mut MeshData) {
    let (half_w, long) = (ICE_CREAM_TRUCK_M.x * 0.5, ICE_CREAM_TRUCK_M.z);
    let (wide, narrow, out) = (half_w * 0.88, half_w * 0.6, half_w + 0.008);
    let (front, back) = (BONNET_M - 0.02, long + 0.005);
    let beside = ((1.4, 2.25), (BONNET_M + 0.15, BONNET_M + 0.85));
    let panes = [
        ((-wide, wide), (1.38, 2.3), (front, front), Vec3::Z * -1.0),
        ((-narrow, narrow), (1.4, 2.15), (back, back), Vec3::Z),
        ((-out, -out), beside.0, beside.1, Vec3::X * -1.0),
        ((out, out), beside.0, beside.1, Vec3::X),
    ];
    for (x, y, z, toward) in panes {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_pane(mesh, ((from + to) * 0.5, to - from), toward, CAB_GLASS);
    }
}

fn push_as_built(mesh: &mut MeshData, color: [f32; 4], is_open: bool) {
    let (half_w, long) = (ICE_CREAM_TRUCK_M.x * 0.5, ICE_CREAM_TRUCK_M.z);
    let (low, top) = BODY_M;
    let (wide, (sill, lintel)) = WINDOW_M;
    let window = (
        WINDOW_BEHIND_FRONT_M - wide * 0.5,
        WINDOW_BEHIND_FRONT_M + wide * 0.5,
    );
    // Boxes by the least and the most of them, with what is along it told from its front.
    let mut part = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
        let from = Vec3::new(x.0, y.0, z.0 - long * 0.5);
        let to = Vec3::new(x.1, y.1, z.1 - long * 0.5);
        push_box(mesh, (from + to) * 0.5, to - from, color);
    };
    let both = |half: f32| (-half, half);
    // The body, which has a hole on its right for the window.
    let inner = half_w - DEEP_M;
    part((-half_w, inner), (low, top), (BONNET_M, long), color);
    for z in [(BONNET_M, window.0), (window.1, long)] {
        part((inner, half_w), (low, top), z, color);
    }
    part((inner, half_w), (low, sill), window, color);
    part((inner, half_w), (lintel, top), window, color);
    part((inner, inner + 0.01), (sill, lintel), window, INSIDE);
    // What it sells from: a freezer, and boxes of cones on it.
    let freezer = (inner + 0.02, inner + 0.42);
    part(
        freezer,
        (sill, sill + 0.12),
        (window.0 + 0.1, window.1 - 0.5),
        STEEL,
    );
    for (number, ice) in ICES.into_iter().enumerate() {
        let at = window.0 + 0.16 + number as f32 * 0.2;
        part(
            (inner + 0.02, inner + 0.12),
            (sill + 0.12, sill + 0.4),
            (at, at + 0.15),
            ice,
        );
    }
    // The bonnet, the windscreen, the bumpers and what lights it.
    part(
        both(half_w * 0.96),
        (low, 1.25),
        (0.05, BONNET_M + 0.02),
        color,
    );
    part(both(half_w * 0.5), (0.6, 1.0), (0.03, 0.06), DARK);
    part(both(half_w), (low, 0.56), (0.0, 0.12), STEEL);
    part(both(half_w), (low, 0.52), (long - 0.02, long), STEEL);
    // The horn of the loudspeaker that its tune comes from.
    part(
        (-0.18, 0.18),
        (top, top + 0.24),
        (BONNET_M + 0.3, BONNET_M + 0.6),
        STEEL,
    );
    for side in [-1.0_f32, 1.0] {
        let mut beside = |x: (f32, f32), y: (f32, f32), z: (f32, f32), color: [f32; 4]| {
            let (a, b) = (side * x.0, side * x.1);
            part((a.min(b), a.max(b)), y, z, color);
        };
        beside((0.6, 0.86), (0.7, 0.92), (0.03, 0.07), LAMP);
        beside((0.8, 0.96), (0.85, 1.15), (long - 0.01, long + 0.01), TAIL);
        beside(
            (0.72, 0.92),
            (top, top + 0.12),
            (BONNET_M + 0.1, BONNET_M + 0.25),
            AMBER,
        );
        let out = (half_w - 0.01, half_w + 0.008);
        // The band along the body.
        beside(out, (0.62, 0.95), (BONNET_M + 0.02, long - 0.02), BAND);
        beside(
            (half_w, half_w + 0.18),
            (1.55, 1.9),
            (BONNET_M + 0.02, BONNET_M + 0.08),
            DARK,
        );
        // Pictures of what there is: ices on sticks.
        for (number, ice) in ICES.into_iter().enumerate() {
            let (row, column) = ((number / 3) as f32, (number % 3) as f32);
            let from = if side > 0.0 { window.1 + 0.14 } else { 2.3 };
            let z = from + column * 0.24 + row * 0.12;
            let y = 1.72 - row * 0.48;
            let out = (half_w - 0.01, half_w + 0.012);
            beside(out, (y, y + 0.27), (z, z + 0.14), ice);
            beside(out, (y - 0.1, y), (z + 0.055, z + 0.085), STICK);
        }
    }
    for side in [-1.0_f32, 1.0] {
        for axle in AXLES_M {
            let x = side * (half_w - WHEEL_M.1 * 0.5 + 0.005);
            let middle = Vec3::new(x, WHEEL_M.0, axle - long * 0.5);
            push_wheel(mesh, middle, WHEEL_M.0, WHEEL_M.1, DARK);
            let hub = middle + Vec3::new(side * 0.012, 0.0, 0.0);
            push_wheel(mesh, hub, WHEEL_M.0 * 0.5, WHEEL_M.1, STEEL);
        }
    }
    push_flap(mesh, window, is_open);
    push_cone(mesh);
}

/// The flap of its window: shut, or up over whoever buys.
fn push_flap(mesh: &mut MeshData, window: (f32, f32), is_open: bool) {
    let (half_w, long) = (ICE_CREAM_TRUCK_M.x * 0.5, ICE_CREAM_TRUCK_M.z);
    let (_, (sill, lintel)) = WINDOW_M;
    let stripes = 6_u8;
    let wide = (window.1 - window.0) / f32::from(stripes);
    for stripe in 0..stripes {
        let z = window.0 + f32::from(stripe) * wide - long * 0.5;
        let cloth = if stripe % 2 == 0 { CREAM } else { ICES[2] };
        let (x, y) = if is_open {
            (half_w + FLAP_M, lintel + 0.18)
        } else {
            (half_w + 0.012, sill)
        };
        let hinge = Vec3::new(half_w + 0.012, lintel, z);
        let edge = Vec3::new(x, y, z);
        let along = Vec3::new(0.0, 0.0, wide);
        push_face(mesh, [hinge, edge, edge + along, hinge + along], cloth);
        push_face(
            mesh,
            [hinge, hinge + along, edge + along, edge],
            shade(cloth, 0.7),
        );
    }
    if is_open {
        let middle = (window.0 + window.1) * 0.5 - long * 0.5;
        let shelf = Vec3::new(0.26, 0.04, window.1 - window.0);
        push_box(mesh, Vec3::new(half_w + 0.12, sill, middle), shelf, STEEL);
    }
}

/// The cone on its roof.
fn push_cone(mesh: &mut MeshData) {
    let (behind, wafer, radius) = CONE_M;
    let foot = Vec3::new(0.0, BODY_M.1, behind - ICE_CREAM_TRUCK_M.z * 0.5);
    let mut ring = |low: (f32, f32), high: (f32, f32), color: [f32; 4]| {
        let at = |side: u8, (up, radius): (f32, f32)| {
            let (sin, cos) = (f32::from(side) / f32::from(SIDES) * TAU).sin_cos();
            foot + Vec3::new(cos * radius, up, sin * radius)
        };
        for side in 0..SIDES {
            let next = side + 1;
            let light = if side % 2 == 0 { 1.0 } else { 0.94 };
            push_face(
                mesh,
                [at(side, low), at(side, high), at(next, high), at(next, low)],
                shade(color, light),
            );
        }
    };
    ring((0.0, radius * 0.35), (wafer, radius), WAFER);
    ring((wafer, radius), (wafer, CREAM_M[0].2), CREAM);
    for (from, high, wide, narrow) in CREAM_M {
        ring((wafer + from, wide), (wafer + from + high, narrow), CREAM);
    }
}
