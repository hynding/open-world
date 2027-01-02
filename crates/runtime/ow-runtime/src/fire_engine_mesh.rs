//! How a fire engine is drawn.

use crate::car_mesh::{CAB_GLASS, push_pane};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;

/// How far behind its nose the cab ends, as a share of its length.
pub(crate) const CAB_SHARE: f32 = 0.27;
/// How high the body is over the road where it begins, and how high the roof of the
/// cab and the top of the body are, as shares of its height.
pub(crate) const FOOT: f32 = 0.16;
const ROOF: f32 = 0.88;
const BODY: f32 = 0.8;

/// Where the light bar of a fire engine of a size is, from its origin
/// `ground_drop` above the road: the middle of its left and its right half, and how
/// large each half is, in metres.
pub(crate) fn fire_engine_lights(size: Vec3, ground_drop: f32) -> ([Vec3; 2], Vec3) {
    let y = size.y * (ROOF + 0.03) - ground_drop;
    let z = -size.z * (0.5 - CAB_SHARE * 0.35);
    let half = Vec3::new(size.x * 0.4, size.y * 0.06, 0.3);
    (
        [-1.0, 1.0].map(|side| Vec3::new(side * size.x * 0.22, y, z)),
        half,
    )
}

/// Adds a fire engine: a square cab with a tall windscreen, a body of lockers with
/// roller shutters, a pump panel between them, a ladder on its roof and a pale
/// stripe all along it.
pub(crate) fn push_fire_engine(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
    const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
    const TAIL: [f32; 4] = [0.7, 0.05, 0.04, 1.0];
    const STRIPE: [f32; 4] = [0.85, 0.84, 0.78, 1.0];
    const STEEL: [f32; 4] = [0.5, 0.52, 0.54, 1.0];
    const LIGHTS: [[f32; 4]; 2] = [[0.45, 0.02, 0.02, 1.0], [0.02, 0.06, 0.45, 1.0]];
    let (w, h, l) = (size.x, size.y, size.z);
    let radius = h * 0.165;
    let (foot, nose) = (floor + h * FOOT, -l * 0.5);
    let mut part = |at: [f32; 3], large: [f32; 3], color: [f32; 4]| {
        push_box(mesh, Vec3::from_array(at), Vec3::from_array(large), color);
    };
    let (cab_l, cab_z) = (l * CAB_SHARE, nose + l * CAB_SHARE * 0.5 + 0.12);
    let cab_h = h * (ROOF - FOOT);
    let body_h = h * (BODY - FOOT);
    let body_from = nose + 0.12 + cab_l;
    let (body_l, body_z) = (l * 0.5 - body_from, (l * 0.5 + body_from) * 0.5);
    part(
        [0.0, foot + cab_h * 0.5, cab_z],
        [w * 0.96, cab_h, cab_l],
        color,
    );
    part(
        [0.0, foot + body_h * 0.5, body_z],
        [w * 0.96, body_h, body_l],
        color,
    );
    part(
        [0.0, foot - h * 0.01, 0.0],
        [w * 0.7, h * 0.08, l * 0.94],
        DARK,
    );
    // The bumper, the grille and the windscreen.
    part([0.0, foot + h * 0.02, nose + 0.1], [w, h * 0.1, 0.2], STEEL);
    part(
        [0.0, foot + h * 0.17, nose + 0.11],
        [w * 0.5, h * 0.14, 0.04],
        DARK,
    );
    for side in [-1.0_f32, 1.0] {
        let face = side * w * 0.48;
        part(
            [face, foot + h * 0.22, 0.05],
            [0.04, h * 0.05, l * 0.94],
            STRIPE,
        );
        // The lockers behind their shutters, and the pump panel before them.
        part(
            [face, foot + body_h * 0.62, body_from + body_l * 0.09],
            [0.04, body_h * 0.6, body_l * 0.12],
            STEEL,
        );
        for locker in 0..3 {
            let z = body_from + body_l * (0.31 + 0.265 * locker as f32);
            part(
                [face, foot + body_h * 0.66, z],
                [0.03, body_h * 0.52, body_l * 0.23],
                shade(STEEL, 0.75),
            );
        }
        part(
            [side * w * 0.38, foot + h * 0.13, nose + 0.1],
            [w * 0.13, h * 0.06, 0.04],
            LAMP,
        );
        part(
            [side * w * 0.42, foot + h * 0.12, l * 0.495],
            [w * 0.09, h * 0.1, 0.04],
            TAIL,
        );
        part(
            [side * w * 0.53, foot + h * 0.5, nose + 0.35],
            [0.14, h * 0.14, 0.07],
            DARK,
        );
        // The rails of the ladder.
        part(
            [side * w * 0.12 + w * 0.2, floor + h * 0.97, l * 0.12],
            [0.06, h * 0.06, l * 0.7],
            STEEL,
        );
    }
    for rung in 0..14 {
        let z = l * (0.12 + 0.7 * ((rung as f32 + 0.5) / 14.0 - 0.5));
        part(
            [w * 0.2, floor + h * 0.965, z],
            [w * 0.24, 0.04, 0.04],
            STEEL,
        );
    }
    for z in [l * -0.17, l * 0.4] {
        part(
            [w * 0.2, floor + h * 0.87, z],
            [w * 0.3, h * 0.15, 0.08],
            DARK,
        );
    }
    // Hoses folded on top, and the shutter at the back.
    part(
        [-w * 0.2, floor + h * 0.83, l * 0.12],
        [w * 0.36, h * 0.07, l * 0.55],
        shade(STRIPE, 0.7),
    );
    part(
        [0.0, foot + body_h * 0.6, l * 0.495],
        [w * 0.5, body_h * 0.6, 0.03],
        shade(STEEL, 0.75),
    );
    let (halves, half) = fire_engine_lights(size, -floor);
    for (at, color) in halves.into_iter().zip(LIGHTS) {
        part(at.to_array(), half.to_array(), color);
    }
    let screen = Vec3::new(0.0, foot + h * 0.48, nose + 0.11);
    let pane = (screen, Vec3::new(w * 0.88, h * 0.28, 0.04));
    push_pane(mesh, pane, Vec3::Z * -1.0, CAB_GLASS);
    for side in [-1.0_f32, 1.0] {
        for window in [0.3, 0.74] {
            let z = body_from - cab_l * (1.0 - window);
            let middle = Vec3::new(side * w * 0.48, foot + h * 0.48, z);
            let pane = (middle, Vec3::new(0.03, h * 0.24, cab_l * 0.34));
            push_pane(mesh, pane, Vec3::X * side, CAB_GLASS);
        }
    }
    for side in [-1.0, 1.0] {
        for end in [-0.32, 0.24] {
            push_wheel(
                mesh,
                Vec3::new(side * (w * 0.5 - 0.16), floor + radius, l * end),
                radius,
                0.32,
                DARK,
            );
        }
    }
}

/// Adds a section of a ladder on a fire engine, which goes off along -Z: two rails of lattice
/// with rungs between them.
pub(crate) fn push_raised_ladder(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    /// How thick a rail and a rung are, and how far apart the rungs are, in metres.
    const RAIL_M: f32 = 0.06;
    const RUNG_M: f32 = 0.035;
    const EVERY_M: f32 = 0.33;
    let (half_m, middle) = (size.x * 0.5, -size.z * 0.5);
    for side in [-1.0_f32, 1.0] {
        let x = side * (half_m - RAIL_M * 0.5);
        for y in [RAIL_M * 0.5, size.y - RAIL_M * 0.5] {
            push_box(
                mesh,
                Vec3::new(x, floor + y, middle),
                Vec3::new(RAIL_M, RAIL_M, size.z),
                color,
            );
        }
    }
    let rungs = (size.z / EVERY_M).floor().max(1.0);
    for rung in 0..rungs as u16 {
        let z = -(f32::from(rung) + 0.5) * size.z / rungs;
        push_box(
            mesh,
            Vec3::new(0.0, floor + RAIL_M * 0.5, z),
            Vec3::new(size.x - RAIL_M * 2.0, RUNG_M, RUNG_M),
            shade(color, 0.7),
        );
        // Every third one has a post from rail to rail on each side.
        if rung % 3 != 1 {
            continue;
        }
        for side in [-1.0_f32, 1.0] {
            push_box(
                mesh,
                Vec3::new(side * (half_m - RAIL_M * 0.5), floor + size.y * 0.5, z),
                Vec3::new(RUNG_M, size.y - RAIL_M * 2.0, RUNG_M),
                shade(color, 0.8),
            );
        }
    }
}
