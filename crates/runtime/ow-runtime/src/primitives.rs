//! Unit-sized meshes for the simple solids a snapshot can ask for.

use crate::apart::Marks;
use crate::beasts::push_beast;
use crate::bike_mesh::push_bike;
use crate::body::Costume;
use crate::body::Hand;
use crate::body::{
    Cloth, Fineness, Looks, Part, Pose, body_mesh, head_mesh, limb_mesh, torso_mesh,
};
use crate::breaker_mesh::breaker_mesh;
use crate::car_mesh::{
    CAB_GLASS, Rounds, dirt_in, has_cab, open_windows, push_cab, push_car, push_car_of,
    push_inside, push_open_hood, push_pane, push_police_car, soil,
};
use crate::chess_mesh::push_chess_table;
use crate::cleaners_mesh::{push_platform, push_ropes};
use crate::dents::knock_in;
use crate::film_set_mesh::push_film_set;
use crate::fire_engine_mesh::push_fire_engine;
use crate::garbage_truck_mesh::{Arm, push_garbage_truck};
use crate::garland_mesh::{push_festival_gate, push_garland};
use crate::heavy_helicopter_mesh::{heavy_rotor_mesh, push_heavy_helicopter};
use crate::helicopter_mesh::{hub, push_helicopter, rotor_mesh};
use crate::horse_mesh::push_horse;
use crate::ice_cream_truck_mesh::push_ice_cream_truck;
use crate::jet_mesh::push_jet;
use crate::jet_ski_mesh::push_jet_ski;
use crate::kayak_mesh::push_kayak;
use crate::occasion_mesh::{push_clean_up, push_float, push_litter, push_wallet, push_wedding};
use crate::plane_mesh::push_plane;
use crate::play::lamps::shown_by;
use crate::race_arch_mesh::push_race_arch;
use crate::ring_mesh::{push_hand_ring, push_ring_frame};
use crate::sail_mesh::push_dinghy;
use crate::seats::DECK_UP_SHARE;
use crate::signal_mesh::push_signal;
use crate::sky_mesh::{push_canopy, push_suit};
use crate::slide_mesh::{push_heap, push_hole, push_hole_floor, push_mud, push_stone};
use crate::snake_mesh::push_snake;
use crate::stage_mesh::push_stage;
use crate::stall_mesh::push_stall;
use crate::surfboard_mesh::{push_paddleboard, push_surfboard};
use crate::surprise_mesh::{push_banner, push_bees, push_sagging, push_sinkhole};
use crate::telescope_mesh::push_telescope;
use crate::truck_mesh::push_food_truck;
use crate::wind_board_mesh::push_wind_board;
use crate::works_mesh::{push_barrier, push_cone, push_tape, push_works_sign};
use crate::yard_sale_mesh::push_yard_sale;
use ow_built::{BoatPiece, OpenBoat, open_boat, open_boat_in_pieces};
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
use ow_session::{Dents, StandIn};
use ow_vehicles::{Build, Held, Parts, boat_part, helicopter_part};
use std::f32::consts::{PI, TAU};

/// A box one metre on each side, centred on the origin, with flat faces.
pub fn cuboid_mesh() -> MeshData {
    // Each face: its outward normal and two axes spanning it, chosen so that
    // `u` cross `v` equals the normal and the winding is anticlockwise.
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ];
    let mut mesh = MeshData::default();
    for (normal, u, v) in faces {
        let base = mesh.positions.len() as u32;
        for (su, sv) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            let corner: [f32; 3] = std::array::from_fn(|i| normal[i] * 0.5 + u[i] * su + v[i] * sv);
            mesh.positions.push(corner);
            mesh.normals.push(normal);
            mesh.uvs.push([su + 0.5, 0.5 - sv]);
        }
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh
}

/// A sphere one metre across, centred on the origin. `segments` is the number
/// of divisions around the equator; it is raised to at least 3.
pub fn sphere_mesh(segments: u32) -> MeshData {
    let around = segments.max(3);
    let rings = (around / 2).max(2);
    let mut mesh = MeshData::default();
    for ring in 0..=rings {
        let polar = PI * ring as f32 / rings as f32;
        let (sin_polar, cos_polar) = polar.sin_cos();
        for step in 0..=around {
            let (sin_az, cos_az) = (TAU * step as f32 / around as f32).sin_cos();
            let normal = [sin_polar * cos_az, cos_polar, sin_polar * sin_az];
            mesh.positions.push(normal.map(|n| n * 0.5));
            mesh.normals.push(normal);
            mesh.uvs
                .push([step as f32 / around as f32, ring as f32 / rings as f32]);
        }
    }
    let row = around + 1;
    for ring in 0..rings {
        for step in 0..around {
            let a = ring * row + step;
            let b = a + row;
            mesh.indices.extend([a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    mesh
}

/// A flat square one metre on each side in the XZ plane, facing up.
pub fn plane_mesh() -> MeshData {
    MeshData {
        positions: vec![
            [-0.5, 0.0, -0.5],
            [0.5, 0.0, -0.5],
            [0.5, 0.0, 0.5],
            [-0.5, 0.0, 0.5],
        ],
        normals: vec![[0.0, 1.0, 0.0]; 4],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        colors: Vec::new(),
        indices: vec![0, 2, 1, 0, 3, 2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_math::Vec3;

    /// Every triangle's geometric normal must agree with its vertex normals,
    /// which proves the winding faces outwards.
    fn assert_outward(mesh: &MeshData) {
        mesh.validate().unwrap();
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] =
                [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
            let Some(face) = (b - a).cross(c - a).try_normalize() else {
                continue;
            };
            let vertex_normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
            assert!(
                face.dot(vertex_normal) > 0.5,
                "triangle {triangle:?} faces inwards"
            );
        }
    }

    #[test]
    fn the_cuboid_is_a_closed_unit_box() {
        let mesh = cuboid_mesh();
        assert_outward(&mesh);
        assert_eq!(mesh.triangle_count(), 12);
        let bounds = mesh.bounds().unwrap();
        assert_eq!(
            (bounds.min, bounds.max),
            (Vec3::splat(-0.5), Vec3::splat(0.5))
        );
    }

    #[test]
    fn the_sphere_has_unit_diameter_and_faces_outwards() {
        let mesh = sphere_mesh(24);
        assert_outward(&mesh);
        for p in &mesh.positions {
            assert!((Vec3::from_array(*p).length() - 0.5).abs() < 1e-5);
        }
        assert!(sphere_mesh(0).validate().is_ok());
    }

    #[test]
    fn the_plane_faces_up() {
        assert_outward(&plane_mesh());
    }
}

/// The wood of a spade against the metal of its blade, as linear red, green and blue.
const SPADE_WOOD: [f32; 4] = [0.95, 0.55, 0.26, 1.0];

/// A spade one metre wide, thick and long, about its middle, with its blade towards -Z.
pub fn spade_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    let metal = [1.0; 4];
    for (center, size, color) in [
        // The blade, the shaft and the grip across its end.
        ((0.0, 0.0, -0.36), (1.0, 0.3, 0.28), metal),
        ((0.0, 0.0, 0.11), (0.2, 0.6, 0.68), SPADE_WOOD),
        ((0.0, 0.0, 0.475), (0.65, 0.8, 0.05), SPADE_WOOD),
    ] {
        let at = |(x, y, z): (f32, f32, f32)| Vec3::new(x, y, z);
        push_box(&mut mesh, at(center), at(size), color);
    }
    mesh
}

/// A metal detector's coil and grips, and the metal of its shaft, as linear red, green, blue
/// and alpha.
const DETECTOR_DARK: [f32; 4] = [0.02, 0.02, 0.024, 1.0];
const DETECTOR_SHAFT: [f32; 4] = [0.42, 0.43, 0.45, 1.0];
/// How large a metal detector is that its coil is shaped for, in metres, and how far down
/// its shaft points when it is held, in radians: the coil lies level then.
const DETECTOR_M: Vec3 = Vec3::new(0.24, 0.2, 1.35);
const DETECTOR_DOWN_RAD: f32 = 0.7;

/// A metal detector one unit wide, high and long, with its coil towards -Z.
pub fn detector_mesh() -> MeshData {
    const SIDES: u32 = 14;
    let mut mesh = MeshData::default();
    for (center, size, color) in [
        // The shaft, the box with its dial, the grip that stands up and the arm rest.
        ((0.0, 0.0, 0.02), (0.1, 0.12, 0.86), DETECTOR_SHAFT),
        ((0.0, 0.2, 0.2), (0.36, 0.32, 0.1), [1.0; 4]),
        ((0.0, 0.37, 0.2), (0.24, 0.03, 0.06), DETECTOR_DARK),
        ((0.0, 0.25, 0.39), (0.12, 0.5, 0.03), DETECTOR_DARK),
        ((0.0, 0.0, 0.47), (0.36, 0.14, 0.06), DETECTOR_DARK),
    ] {
        let at = |(x, y, z): (f32, f32, f32)| Vec3::new(x, y, z);
        push_box(&mut mesh, at(center), at(size), color);
    }
    // The coil is a flat round plate at the end, tilted against the shaft.
    let level = Quat::from_rotation_x(DETECTOR_DOWN_RAD);
    let middle = Vec3::new(0.0, 0.0, -0.5 * DETECTOR_M.z + 0.11);
    let on = |step: u32, up_m: f32, share: f32| {
        let turn = TAU * (step % SIDES) as f32 / SIDES as f32;
        let radius_m = DETECTOR_M.x * 0.5 * share;
        let out = Vec3::new(turn.sin() * radius_m, up_m, turn.cos() * radius_m);
        let at = middle + level.rotate(out);
        Vec3::new(
            at.x / DETECTOR_M.x,
            at.y / DETECTOR_M.y,
            at.z / DETECTOR_M.z,
        )
    };
    let half_m = 0.012;
    for step in 0..SIDES {
        let next = step + 1;
        for (up, inner, corners) in [
            (half_m, 0.0, [0, 1, 1, 0]),
            (-half_m, 0.0, [1, 0, 0, 1]),
            (0.0, 1.0, [0, 1, 1, 0]),
        ] {
            let [a, b, c, d] = corners.map(|which| if which == 0 { step } else { next });
            let face = if inner > 0.5 {
                [
                    on(a, -half_m, 1.0),
                    on(b, -half_m, 1.0),
                    on(c, half_m, 1.0),
                    on(d, half_m, 1.0),
                ]
            } else {
                [
                    on(a, up, 1.0),
                    on(b, up, 1.0),
                    on(c, up, 0.0),
                    on(d, up, 0.0),
                ]
            };
            crate::car_mesh::push_face(&mut mesh, face, DETECTOR_DARK);
        }
    }
    mesh
}

/// The grip of a golf club, as linear red, green, blue and alpha.
const CLUB_GRIP: [f32; 4] = [0.015, 0.015, 0.018, 1.0];

/// A golf club one unit wide, thick and long, with its head towards -Z and its face to the
/// left.
pub fn club_mesh() -> MeshData {
    let mut mesh = MeshData::default();
    let shaft = [0.6, 0.6, 0.62, 1.0];
    for (center, size, color) in [
        (
            Vec3::new(-0.35, 0.0, -0.475),
            Vec3::new(1.0, 2.6, 0.05),
            [1.0; 4],
        ),
        (
            Vec3::new(0.0, 0.0, -0.09),
            Vec3::new(0.13, 0.9, 0.72),
            shaft,
        ),
        (
            Vec3::new(0.0, 0.0, 0.385),
            Vec3::new(0.26, 1.8, 0.23),
            CLUB_GRIP,
        ),
    ] {
        push_box(&mut mesh, center, size, color);
    }
    mesh
}

/// The wrapped handle of a racket and its strings, as linear red, green, blue and alpha.
const RACKET_GRIP: [f32; 4] = [0.02, 0.02, 0.025, 1.0];
const RACKET_STRINGS: [f32; 4] = [0.8, 0.8, 0.72, 1.0];

/// A racket one unit wide, thick and long, with its head towards -Z.
pub fn racket_mesh() -> MeshData {
    const SIDES: u32 = 14;
    const ACROSS: u32 = 6;
    let mut mesh = MeshData::default();
    // The head is an oval ring of short bars, half as long as the racket.
    let middle = -0.26;
    let (wide, long) = (0.46, 0.24);
    let on = |step: u32| {
        let turn = std::f32::consts::TAU * step as f32 / SIDES as f32;
        (turn.cos() * wide, middle + turn.sin() * long)
    };
    let bars = (0..SIDES).map(|step| (on(step), on(step + 1), 0.07, [1.0; 4]));
    let strings = (1..ACROSS).flat_map(|step| {
        let share = step as f32 / ACROSS as f32 * 2.0 - 1.0;
        let reach = (1.0 - share * share).sqrt();
        let (x, z) = (share * wide, middle + share * long);
        [
            (
                (x, middle - reach * long),
                (x, middle + reach * long),
                0.016,
                RACKET_STRINGS,
            ),
            ((-reach * wide, z), (reach * wide, z), 0.008, RACKET_STRINGS),
        ]
    });
    let throat = [
        ((-0.25, -0.05), (0.0, 0.16), 0.05, [1.0; 4]),
        ((0.25, -0.05), (0.0, 0.16), 0.05, [1.0; 4]),
    ];
    for (from, to, half, color) in bars.chain(strings).chain(throat) {
        push_flat_bar(&mut mesh, from, to, half * 0.5, color);
    }
    push_box(
        &mut mesh,
        Vec3::new(0.0, 0.0, 0.33),
        Vec3::new(0.12, 1.2, 0.34),
        RACKET_GRIP,
    );
    mesh
}

/// Adds a bar from one place to another in the flat of X and Z, one unit thick and so wide to
/// each side.
fn push_flat_bar(
    mesh: &mut MeshData,
    from: (f32, f32),
    to: (f32, f32),
    half: f32,
    color: [f32; 4],
) {
    let way = Vec3::new(to.0 - from.0, 0.0, to.1 - from.1);
    let long = way.length().max(1e-6);
    let along = way * (1.0 / long);
    let aside = Vec3::new(-along.z, 0.0, along.x);
    let unit = cuboid_mesh();
    let base = mesh.positions.len() as u32;
    let middle = Vec3::new((from.0 + to.0) * 0.5, 0.0, (from.1 + to.1) * 0.5);
    for (position, normal) in unit.positions.iter().zip(&unit.normals) {
        let turned = |[x, y, z]: [f32; 3]| aside * x + Vec3::Y * y + along * -z;
        let [x, y, z] = *position;
        let at = middle + turned([x * half * 2.0, y, z * (long + half)]);
        mesh.positions.push(at.to_array());
        mesh.normals.push(turned(*normal).to_array());
        mesh.colors.push(color);
    }
    mesh.indices
        .extend(unit.indices.iter().map(|index| base + index));
}

/// Adds a box of one colour to a mesh.
pub(crate) fn push_box(mesh: &mut MeshData, center: Vec3, size: Vec3, color: [f32; 4]) {
    let unit = cuboid_mesh();
    let base = mesh.positions.len() as u32;
    for (position, normal) in unit.positions.iter().zip(&unit.normals) {
        mesh.positions.push([
            center.x + position[0] * size.x,
            center.y + position[1] * size.y,
            center.z + position[2] * size.z,
        ]);
        mesh.normals.push(*normal);
        mesh.colors.push(color);
    }
    mesh.indices
        .extend(unit.indices.iter().map(|index| base + index));
}

/// Adds a wheel to a mesh: a short cylinder with its axle along X.
pub(crate) fn push_wheel(
    mesh: &mut MeshData,
    center: Vec3,
    radius: f32,
    width: f32,
    color: [f32; 4],
) {
    const SIDES: u32 = 12;
    push_wheel_of(mesh, SIDES, (center, radius, width), color);
}

/// The same with so many sides, by its middle, its radius and its width.
pub(crate) fn push_wheel_of(
    mesh: &mut MeshData,
    sides: u32,
    (center, radius, width): (Vec3, f32, f32),
    color: [f32; 4],
) {
    let half = width * 0.5;
    // The tread: one quad per side, with normals pointing outward.
    for side in 0..sides {
        let base = mesh.positions.len() as u32;
        for step in [side, side + 1] {
            let angle = step as f32 / sides as f32 * TAU;
            let (y, z) = (angle.cos(), angle.sin());
            for x in [-half, half] {
                mesh.positions
                    .push([center.x + x, center.y + y * radius, center.z + z * radius]);
                mesh.normals.push([0.0, y, z]);
                mesh.colors.push(color);
            }
        }
        mesh.indices
            .extend([base, base + 3, base + 1, base, base + 2, base + 3]);
    }
    // The two flat faces, each a fan about its middle.
    for (x, normal) in [(-half, -1.0), (half, 1.0)] {
        let hub = mesh.positions.len() as u32;
        mesh.positions.push([center.x + x, center.y, center.z]);
        mesh.normals.push([normal, 0.0, 0.0]);
        mesh.colors.push(color);
        for step in 0..=sides {
            let angle = step as f32 / sides as f32 * TAU;
            mesh.positions.push([
                center.x + x,
                center.y + angle.cos() * radius,
                center.z + angle.sin() * radius,
            ]);
            mesh.normals.push([normal, 0.0, 0.0]);
            mesh.colors.push(color);
        }
        for step in 0..sides {
            let (a, b) = (hub + 1 + step, hub + 2 + step);
            if normal > 0.0 {
                mesh.indices.extend([hub, a, b]);
            } else {
                mesh.indices.extend([hub, b, a]);
            }
        }
    }
}

pub(crate) fn shade(color: [f32; 4], by: f32) -> [f32; 4] {
    [color[0] * by, color[1] * by, color[2] * by, color[3]]
}

/// Which light of a level crossing the colour of its post says is lit: whether that is the
/// left one, or neither.
pub(crate) fn crossing_light(color: [f32; 4]) -> Option<bool> {
    match color {
        [red, ..] if red > 0.5 => Some(true),
        [_, green, ..] if green > 0.5 => Some(false),
        _ => None,
    }
}

/// How many staves the bucket under a helicopter is drawn with.
const BUCKET_STAVES: usize = 8;

/// How thick the panels, the floor and the roof of a bus are, in metres.
const BUS_PANEL_M: f32 = 0.06;
/// How high the floor of a bus is above the road, the sills of its windows
/// and the tops of them, as shares of its height.
const BUS_LEVELS: (f32, f32, f32) = (0.1, 0.42, 0.78);
/// Where the doors of a bus are, on its right, as shares of its length
/// behind its middle, and how wide they are, in metres.
const BUS_DOORS: ([f32; 2], f32) = ([-0.42, 0.06], 1.2);
/// How far apart the rows of seats in a bus are, how wide a seat is, how
/// high its cushion is above the floor and how high its back is above that,
/// in metres.
const BUS_SEATS_M: (f32, f32, f32, f32) = (0.8, 0.44, 0.42, 0.55);
/// Where the first and the last row of seats are, as shares of the length of
/// the bus behind its middle.
const BUS_ROWS: (f32, f32) = (-0.27, 0.45);

/// A city bus: a hollow box with open windows, a low floor, two doors on its
/// right and its number over the windscreen, with its seats, its poles and
/// its driver inside.
/// Soot on a road, as linear red, green, blue and alpha.
const SOOT: [f32; 4] = [0.02, 0.019, 0.018, 1.0];

/// Something flat that has run out on the ground, with an uneven edge, that fills `size` in
/// metres with its underside at `floor`.
fn push_pool(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    /// How many corners it has, and how far in the middle ones lie.
    const CORNERS: u32 = 16;
    let first = mesh.positions.len() as u32;
    let top = floor + size.y;
    let mut put = |at: Vec3| {
        mesh.positions.push(at.to_array());
        mesh.normals.push([0.0, 1.0, 0.0]);
        mesh.colors.push(color);
    };
    put(Vec3::new(0.0, top, 0.0));
    for corner in 0..CORNERS {
        let turn = TAU * corner as f32 / CORNERS as f32;
        // Full across its four sides, and dented between them.
        let share = 1.0 - 0.14 * (turn * 2.0).sin().abs() * ((corner % 3) as f32 * 0.5);
        let out = Vec3::new(turn.sin() * size.x, 0.0, turn.cos() * size.z) * (0.5 * share);
        put(Vec3::new(out.x, top, out.z));
    }
    for corner in 0..CORNERS {
        let next = (corner + 1) % CORNERS;
        mesh.indices
            .extend([first, first + 1 + corner, first + 1 + next]);
    }
    // A point below, so that it reaches the ground.
    put(Vec3::new(0.0, floor, 0.0));
}

fn push_bus(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const TINT: [f32; 4] = [0.04, 0.05, 0.06, 1.0];
    const TRIM: [f32; 4] = [0.82, 0.84, 0.84, 1.0];
    const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
    const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
    const TAIL: [f32; 4] = [0.7, 0.05, 0.04, 1.0];
    const SIGN: [f32; 4] = [0.95, 0.55, 0.08, 1.0];
    let (w, h, l) = (size.x, size.y, size.z);
    let radius = h * 0.16;
    let foot = floor + h * BUS_LEVELS.0;
    let sill = floor + h * BUS_LEVELS.1;
    let roof_low = floor + h * BUS_LEVELS.2;
    let top = floor + h;
    push_bus_inside(mesh, size, foot);
    let mut part = |x: f32, y: f32, z: f32, wide: f32, high: f32, long: f32, color: [f32; 4]| {
        push_box(mesh, Vec3::new(x, y, z), Vec3::new(wide, high, long), color);
    };
    let thick = BUS_PANEL_M;
    part(0.0, foot + thick * 0.5, 0.0, w, thick, l, DARK);
    part(0.0, (roof_low + top) * 0.5, 0.0, w, top - roof_low, l, TRIM);
    let panel_y = (foot + sill) * 0.5;
    let window_y = (sill + roof_low) * 0.5;
    for side in [-1.0, 1.0] {
        let x = side * (w - thick) * 0.5;
        part(x, panel_y, 0.0, thick, sill - foot, l, color);
        // Posts between the windows.
        for post in 0..7 {
            let z = (l - 0.12) * (post as f32 / 6.0 - 0.5);
            part(x, window_y, z, thick, roof_low - sill, 0.12, color);
        }
        let z = side * (l - thick) * 0.5;
        part(0.0, panel_y, z, w, sill - foot, thick, color);
    }
    // The dark band over the glass in front, the post in its middle and its wipers.
    let screen_z = -(l - thick) * 0.5;
    let tint = (roof_low - sill) * 0.2;
    part(
        0.0,
        roof_low - tint * 0.5,
        screen_z,
        w,
        tint,
        thick * 0.5,
        TINT,
    );
    part(0.0, window_y, screen_z, 0.05, roof_low - sill, thick, DARK);
    for side in [-1.0, 1.0] {
        let y = sill + 0.06;
        part(
            side * w * 0.24,
            y,
            screen_z - 0.03,
            w * 0.32,
            0.025,
            0.02,
            DARK,
        );
    }
    let sign_y = (roof_low + top) * 0.5;
    // The sign over the screen, and the smaller one by the front door. One with a number is
    // dark and has the number lit; one without is lit all over.
    let number = crate::bus_sign::number_of_bus(color);
    let board = number.map_or(SIGN, |_| DARK);
    let side_z = l * (BUS_DOORS.0[0] + 0.09);
    part(0.0, sign_y, -l * 0.5, w * 0.6, h * 0.1, 0.06, board);
    part(w * 0.5, sign_y, side_z, 0.06, h * 0.09, 0.62, board);
    if let Some(number) = number {
        for ((x, y), (wide, high)) in lit_number(number, h * 0.08) {
            let front_x = -x;
            part(
                front_x,
                sign_y + y,
                -l * 0.5 - 0.035,
                wide,
                high,
                0.02,
                SIGN,
            );
            // Read from the right side of the bus, on is to the front.
            part(
                w * 0.5 + 0.035,
                sign_y + y,
                side_z - x,
                0.02,
                high,
                wide,
                SIGN,
            );
        }
    }
    let mut doors = Vec::new();
    for z in BUS_DOORS.0 {
        let door_h = roof_low - foot - 0.1;
        let y = foot + door_h * 0.5;
        doors.push((
            Vec3::new(w * 0.5, y, l * z),
            Vec3::new(0.05, door_h, BUS_DOORS.1),
        ));
    }
    for side in [-1.0, 1.0] {
        let lamp_y = foot + h * 0.12;
        part(
            side * w * 0.38,
            lamp_y,
            -l * 0.5,
            w * 0.14,
            h * 0.06,
            0.05,
            LAMP,
        );
        part(
            side * w * 0.42,
            lamp_y + h * 0.08,
            l * 0.5,
            w * 0.1,
            h * 0.1,
            0.05,
            TAIL,
        );
    }
    for door in doors {
        push_pane(mesh, door, Vec3::X, CAB_GLASS);
    }
    for side in [-1.0, 1.0] {
        for end in [-0.27, 0.27] {
            push_wheel(
                mesh,
                Vec3::new(side * (w * 0.5 - 0.12), floor + radius, l * end),
                radius,
                0.28,
                DARK,
            );
        }
    }
}

/// The bars of a number `high_m` metres high as a sign of lamps shows it: the middle of each,
/// to the right of the middle of the number and up from it as somebody reads it, and how wide
/// and high it is, in metres.
fn lit_number(number: u8, high_m: f32) -> Vec<((f32, f32), (f32, f32))> {
    // Which of the seven bars of each digit are lit: top, both upper sides from the left,
    // middle, both lower sides, bottom.
    const LIT: [u8; 10] = [
        0b111_0111, 0b010_0100, 0b101_1101, 0b110_1101, 0b010_1110, 0b110_1011, 0b111_1011,
        0b010_0101, 0b111_1111, 0b110_1111,
    ];
    let (wide, thick) = (high_m * 0.5, high_m * 0.13);
    let (up, across) = (high_m * 0.5 - thick * 0.5, wide * 0.5 - thick * 0.5);
    let bars = [
        ((0.0, up), true),
        ((-across, up * 0.5), false),
        ((across, up * 0.5), false),
        ((0.0, 0.0), true),
        ((-across, -up * 0.5), false),
        ((across, -up * 0.5), false),
        ((0.0, -up), true),
    ];
    let digits: Vec<u8> = if number < 10 {
        vec![number]
    } else {
        vec![number / 10 % 10, number % 10]
    };
    let step = wide * 1.35;
    let first = -step * 0.5 * (digits.len() - 1) as f32;
    let mut lit = Vec::new();
    for (place, digit) in digits.iter().enumerate() {
        let x = first + step * place as f32;
        let mask = LIT.get(usize::from(*digit)).copied().unwrap_or(0);
        for (bit, ((bar_x, y), is_level)) in bars.iter().enumerate() {
            if mask >> bit & 1 == 1 {
                let size = if *is_level {
                    (wide, thick)
                } else {
                    (thick, up)
                };
                lit.push(((x + bar_x, *y), size));
            }
        }
    }
    lit
}

/// Where the light bar of an ambulance of a size is, from its origin
/// `ground_drop` above the road: the middle of its left and its right half, and
/// how large each half is, in metres.
pub(crate) fn ambulance_lights(size: Vec3, ground_drop: f32) -> ([Vec3; 2], Vec3) {
    let y = size.y * 0.97 - ground_drop;
    let z = -size.z * 0.17;
    let half = Vec3::new(size.x * 0.36, size.y * 0.055, 0.24);
    (
        [-1.0, 1.0].map(|side| Vec3::new(side * size.x * 0.2, y, z)),
        half,
    )
}

/// An ambulance: a cab like a van's and a square box behind it with a stripe
/// round it, a star on its sides and a bar of lights over the cab.
fn push_ambulance(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
    const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
    const STRIPE: [f32; 4] = [0.75, 0.09, 0.05, 1.0];
    const STAR: [f32; 4] = [0.04, 0.16, 0.55, 1.0];
    const LIGHTS: [[f32; 4]; 2] = [[0.45, 0.02, 0.02, 1.0], [0.02, 0.06, 0.45, 1.0]];
    let (w, h, l) = (size.x, size.y, size.z);
    let radius = h * 0.145;
    let foot = floor + h * 0.12;
    let mut part = |x: f32, y: f32, z: f32, wide: f32, high: f32, long: f32, color: [f32; 4]| {
        push_box(mesh, Vec3::new(x, y, z), Vec3::new(wide, high, long), color);
    };
    // From the front: the bonnet, the cab, the box.
    let cab_w = w * 0.88;
    part(
        0.0,
        foot + h * 0.15,
        -l * 0.41,
        cab_w,
        h * 0.3,
        l * 0.18,
        color,
    );
    part(
        0.0,
        foot + h * 0.31,
        -l * 0.235,
        cab_w,
        h * 0.62,
        l * 0.19,
        color,
    );
    part(0.0, foot + h * 0.4, l * 0.17, w, h * 0.8, l * 0.62, color);
    part(0.0, foot - h * 0.01, 0.0, w * 0.8, h * 0.06, l * 0.96, DARK);
    for side in [-1.0, 1.0] {
        // The stripe round the box and along the cab.
        part(
            side * w * 0.5,
            foot + h * 0.3,
            l * 0.17,
            0.03,
            h * 0.1,
            l * 0.62,
            STRIPE,
        );
        part(
            side * cab_w * 0.5,
            foot + h * 0.24,
            -l * 0.32,
            0.03,
            h * 0.08,
            l * 0.36,
            STRIPE,
        );
        // The star, of three bars.
        for turn in 0..3 {
            let (sin, cos) = (turn as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
            for step in -2..=2 {
                let out = step as f32 * h * 0.04;
                let at = (foot + h * 0.58 + cos * out, l * 0.2 + sin * out);
                part(side * w * 0.505, at.0, at.1, 0.02, h * 0.05, h * 0.05, STAR);
            }
        }
        part(
            side * cab_w * 0.4,
            foot + h * 0.17,
            -l * 0.5,
            w * 0.14,
            h * 0.06,
            0.04,
            LAMP,
        );
        part(
            side * w * 0.43,
            foot + h * 0.12,
            l * 0.482,
            w * 0.09,
            h * 0.1,
            0.04,
            STRIPE,
        );
        // The mirrors.
        part(
            side * w * 0.52,
            foot + h * 0.42,
            -l * 0.31,
            0.12,
            h * 0.1,
            0.06,
            DARK,
        );
    }
    part(0.0, foot + h * 0.3, l * 0.482, w, h * 0.1, 0.03, STRIPE);
    part(
        0.0,
        foot + h * 0.16,
        -l * 0.502,
        w * 0.5,
        h * 0.1,
        0.03,
        DARK,
    );
    let (halves, half) = ambulance_lights(size, -floor);
    for (at, color) in halves.into_iter().zip(LIGHTS) {
        part(at.x, at.y, at.z, half.x, half.y, half.z, color);
    }
    // The screen, the side windows and those of the back doors.
    let up = foot + h * 0.45;
    let screen = (
        Vec3::new(0.0, up, -l * 0.331),
        Vec3::new(cab_w * 0.9, h * 0.24, 0.04),
    );
    push_pane(mesh, screen, Vec3::Z * -1.0, CAB_GLASS);
    for side in [-1.0_f32, 1.0] {
        let door = (
            Vec3::new(side * cab_w * 0.5, up, -l * 0.235),
            Vec3::new(0.04, h * 0.2, l * 0.12),
        );
        push_pane(mesh, door, Vec3::X * side, CAB_GLASS);
        let back = (
            Vec3::new(side * w * 0.22, foot + h * 0.55, l * 0.48),
            Vec3::new(w * 0.26, h * 0.2, 0.04),
        );
        push_pane(mesh, back, Vec3::Z, CAB_GLASS);
    }
    for side in [-1.0, 1.0] {
        for end in [-0.34, 0.27] {
            push_wheel(
                mesh,
                Vec3::new(side * (cab_w * 0.5 - 0.1), floor + radius, l * end),
                radius,
                0.26,
                DARK,
            );
        }
    }
}

/// Adds the panes between the posts of a bus or of half a tram, which from farther off are only
/// open: so many on each side between two heights and two ends, and those at its ends.
fn push_side_panes(
    mesh: &mut MeshData,
    wide: f32,
    (low, high): (f32, f32),
    (front, back): (f32, f32),
    many: u8,
) {
    let long = (back - front) / f32::from(many);
    for side in [-1.0_f32, 1.0] {
        for number in 0..many {
            let middle = Vec3::new(
                side * (wide * 0.5 - BUS_PANEL_M * 0.6),
                (low + high) * 0.5,
                front + long * (f32::from(number) + 0.5),
            );
            let size = Vec3::new(0.0, high - low, long - 0.12);
            push_pane(mesh, (middle, size), Vec3::X * side, CAB_GLASS);
        }
    }
}

/// What a vehicle that can be looked into has more from close by: its windows are seen
/// through, and there is somebody's place behind them.
fn open_up(mesh: &mut MeshData, kind: StandIn, size: Vec3, floor: f32, color: [f32; 4]) {
    let (w, h, l) = (size.x, size.y, size.z);
    let level = |share: f32| floor + h * share;
    match kind {
        StandIn::Bus => {
            let (sill, lintel) = (level(BUS_LEVELS.1), level(BUS_LEVELS.2));
            let half = (l - 0.12) * 0.5;
            push_side_panes(mesh, w, (sill, lintel), (-half, half), 6);
            for side in [-1.0_f32, 1.0] {
                let middle = Vec3::new(
                    0.0,
                    (sill + lintel) * 0.5,
                    side * (l * 0.5 - BUS_PANEL_M * 0.6),
                );
                let pane = (middle, Vec3::new(w - 0.1, lintel - sill, 0.0));
                push_pane(mesh, pane, Vec3::Z * side, CAB_GLASS);
            }
        }
        StandIn::Tram => {
            let (sill, lintel) = (level(TRAM_LEVELS.2), level(TRAM_LEVELS.3));
            let (long, middle) = (l - TRAM_NOSE_M, TRAM_NOSE_M * 0.5);
            let half = (long - 0.12) * 0.5;
            let ends = (middle - half, middle + half);
            push_side_panes(mesh, w, (sill, lintel), ends, 7);
        }
        _ => {
            push_cab(mesh, kind, size, floor, color);
            open_windows(mesh);
        }
    }
}

/// What is inside a bus of that size whose floor is at `foot`: two seats a
/// row on each side of an aisle, poles to hold on to, and the driver.
fn push_bus_inside(mesh: &mut MeshData, size: Vec3, foot: f32) {
    const CLOTH: [f32; 4] = [0.05, 0.09, 0.2, 1.0];
    const POLE: [f32; 4] = [0.75, 0.52, 0.05, 1.0];
    let (w, l) = (size.x, size.z);
    let floor = foot + BUS_PANEL_M;
    let ceiling = foot + size.y * (BUS_LEVELS.2 - BUS_LEVELS.0);
    let (row_m, seat_w, seat_h, back_h) = BUS_SEATS_M;
    let mut part = |x: f32, y: f32, z: f32, wide: f32, high: f32, long: f32, color: [f32; 4]| {
        push_box(mesh, Vec3::new(x, y, z), Vec3::new(wide, high, long), color);
    };
    let mut seat = |x: f32, z: f32| {
        let cushion_y = floor + seat_h - 0.05;
        part(x, cushion_y, z, seat_w, 0.1, seat_w, CLOTH);
        let back_y = floor + seat_h + back_h * 0.5;
        part(x, back_y, z + seat_w * 0.5, seat_w, back_h, 0.07, CLOTH);
    };
    let beside_wall = w * 0.5 - BUS_PANEL_M - seat_w * 0.5 - 0.03;
    let beside_aisle = beside_wall - seat_w - 0.03;
    let rows = (l * (BUS_ROWS.1 - BUS_ROWS.0) / row_m) as u32;
    for row in 0..=rows {
        let z = l * BUS_ROWS.0 + row as f32 * row_m;
        for side in [-1.0, 1.0] {
            // Nobody sits before a door.
            let at_door = side > 0.0
                && BUS_DOORS
                    .0
                    .iter()
                    .any(|door| (z - l * door).abs() < (BUS_DOORS.1 + row_m) * 0.5);
            if !at_door {
                seat(side * beside_wall, z);
                seat(side * beside_aisle, z);
            }
        }
    }
    let driver = Vec3::new(-w * 0.25, floor + seat_h, -l * 0.43);
    seat(driver.x, driver.z);
    // The desk with the dials, under the screen, and the pillar the wheel is on.
    let dark = shade(CLOTH, 0.3);
    let desk_z = -l * 0.5 + 0.28;
    part(0.0, floor + 0.55, desk_z, w * 0.94, 0.3, 0.4, dark);
    part(
        driver.x,
        floor + 0.6,
        driver.z - 0.52,
        0.06,
        0.3,
        0.06,
        dark,
    );
    let pole_x = beside_aisle - seat_w * 0.5;
    for row in (0..=rows).step_by(3) {
        let z = l * BUS_ROWS.0 + (row as f32 + 0.5) * row_m;
        for side in [-1.0, 1.0] {
            let y = (floor + ceiling) * 0.5;
            part(side * pole_x, y, z, 0.035, ceiling - floor, 0.035, POLE);
        }
    }
    let wheel = Vec3::new(driver.x, floor + 0.78, driver.z - 0.5);
    push_wheel_to_steer(mesh, wheel, 0.24, dark);
    push_driver(mesh, Vec3::new(driver.x, floor, driver.z), DRIVERS_SHIRT);
}

/// What drivers of buses wear.
const DRIVERS_SHIRT: [f32; 4] = [0.3, 0.42, 0.62, 1.0];

/// The rim of a wheel to steer by that lies almost flat, about its middle.
fn push_wheel_to_steer(mesh: &mut MeshData, middle: Vec3, radius: f32, color: [f32; 4]) {
    const PIECES: u16 = 10;
    let leans = Quat::from_rotation_x(0.45);
    for piece in 0..PIECES {
        let turn = f32::from(piece) / f32::from(PIECES) * TAU;
        let first = mesh.positions.len();
        let long = radius * TAU / f32::from(PIECES) * 1.1;
        push_box(mesh, Vec3::ZERO, Vec3::new(long, 0.035, 0.035), color);
        let turned = leans * Quat::from_rotation_y(turn);
        let at = middle + turned * Vec3::new(0.0, 0.0, radius);
        for position in mesh.positions.iter_mut().skip(first) {
            *position = (at + turned * Vec3::from_array(*position)).to_array();
        }
        for normal in mesh.normals.iter_mut().skip(first) {
            *normal = (turned * Vec3::from_array(*normal)).to_array();
        }
    }
}

/// Somebody who sits with both hands before them, whose feet are on the floor at `foot`.
fn push_driver(mesh: &mut MeshData, foot: Vec3, shirt: [f32; 4]) {
    let first = mesh.positions.len();
    let (of, pose) = ((shirt, Looks::of(1)), Pose::of(StandIn::Riding));
    body_mesh(mesh, 1.74, 0.0, of, &pose, Fineness::Middle);
    for position in mesh.positions.iter_mut().skip(first) {
        *position = (Vec3::from_array(*position) + foot).to_array();
    }
    mesh.uvs.clear();
}

/// How high the bottom of a tram's side, its floor, the sills of its windows,
/// the tops of them and its roof are above the rails, as shares of its
/// height.
const TRAM_LEVELS: (f32, f32, f32, f32, f32) = (0.1, 0.275, 0.52, 0.82, 0.92);
/// Where the doors of half a tram are, on both sides, as shares of its length
/// behind its middle, and how wide they are, in metres.
const TRAM_DOORS: ([f32; 2], f32) = ([-0.2, 0.2], 1.3);
/// How much shorter the roof is than the car at the driver's end, in metres.
const TRAM_NOSE_M: f32 = 0.6;

/// Half of a tram's car: a hollow box with open windows, doors on both
/// sides, a sloping screen at the driver's end and an open one at the other,
/// with seats inside, wheels below and what feeds it on the roof.
fn push_tram(mesh: &mut MeshData, size: Vec3, rail: f32, color: [f32; 4]) {
    const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
    const STRIPE: [f32; 4] = [0.75, 0.55, 0.04, 1.0];
    const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
    const TAIL: [f32; 4] = [0.7, 0.05, 0.04, 1.0];
    const SIGN: [f32; 4] = [0.95, 0.55, 0.08, 1.0];
    const CLOTH: [f32; 4] = [0.05, 0.09, 0.2, 1.0];
    const POLE: [f32; 4] = [0.75, 0.52, 0.05, 1.0];
    let (w, h, l) = (size.x, size.y, size.z);
    let level = |share: f32| rail + h * share;
    let (skirt, foot, sill, lintel, roof) = (
        level(TRAM_LEVELS.0),
        level(TRAM_LEVELS.1),
        level(TRAM_LEVELS.2),
        level(TRAM_LEVELS.3),
        level(TRAM_LEVELS.4),
    );
    let thick = BUS_PANEL_M;
    let front = -l * 0.5;
    // The cabin begins behind the nose.
    let (long, middle) = (l - TRAM_NOSE_M, TRAM_NOSE_M * 0.5);
    let mut panes: Vec<(Vec3, Vec3, Vec3)> = Vec::new();
    let mut part = |x: f32, y: f32, z: f32, wide: f32, high: f32, deep: f32, color: [f32; 4]| {
        push_box(mesh, Vec3::new(x, y, z), Vec3::new(wide, high, deep), color);
    };
    // Between two heights.
    let mut band = |x: f32, low: f32, high: f32, z: f32, wide: f32, deep: f32, color: [f32; 4]| {
        part(x, (low + high) * 0.5, z, wide, high - low, deep, color);
    };
    band(0.0, foot - 0.1, foot, 0.0, w, l, DARK);
    band(0.0, lintel, roof, middle, w, long, color);
    for side in [-1.0_f32, 1.0] {
        let x = side * (w - thick) * 0.5;
        band(x, skirt, sill, middle, thick, long, color);
        let stripe_x = side * (w * 0.5 - 0.01);
        band(
            stripe_x,
            sill - 0.22,
            sill - 0.1,
            middle,
            0.02,
            long,
            STRIPE,
        );
        for post in 0..8 {
            let z = middle + (long - 0.12) * (post as f32 / 7.0 - 0.5);
            band(x, sill, lintel, z, thick, 0.12, color);
        }
        for door in TRAM_DOORS.0 {
            let door_x = side * (w * 0.5 - 0.02);
            for leaf in [-0.25, 0.25] {
                let z = l * door + leaf * TRAM_DOORS.1;
                let wide = TRAM_DOORS.1 * 0.48;
                let size = Vec3::new(0.04, lintel - 0.05 - foot, wide);
                let middle = Vec3::new(door_x, foot + size.y * 0.5, z);
                panes.push((middle, size, Vec3::X * side));
            }
        }
        // Lamps: white over red, as either end may lead.
        let lamp_x = side * w * 0.36;
        band(
            lamp_x,
            skirt + 0.42,
            skirt + 0.6,
            front + 0.02,
            0.3,
            0.04,
            LAMP,
        );
        band(
            lamp_x,
            skirt + 0.26,
            skirt + 0.38,
            front + 0.02,
            0.24,
            0.04,
            TAIL,
        );
    }
    // The nose, its screen and the number over it.
    band(
        0.0,
        skirt,
        sill - 0.1,
        front + TRAM_NOSE_M * 0.5 + 0.04,
        w * 0.94,
        TRAM_NOSE_M - 0.08,
        color,
    );
    let screen = Vec3::new(w * 0.86, lintel - sill + 0.1, 0.06);
    let middle = Vec3::new(0.0, sill - 0.1 + screen.y * 0.5, front + TRAM_NOSE_M * 0.75);
    panes.push((middle, screen, Vec3::Z * -1.0));
    band(
        0.0,
        lintel,
        roof - 0.04,
        front + TRAM_NOSE_M * 0.7,
        w * 0.9,
        TRAM_NOSE_M * 0.6,
        color,
    );
    band(
        0.0,
        lintel + 0.05,
        roof - 0.1,
        front + TRAM_NOSE_M * 0.38,
        w * 0.5,
        0.04,
        SIGN,
    );
    // The dark folds at the joint.
    for side in [-1.0, 1.0] {
        let x = side * (w * 0.5 - 0.15);
        band(x, foot, lintel, l * 0.5 - 0.1, 0.1, 0.2, DARK);
    }
    // What is on the roof, and the arm that reaches for the wire.
    band(
        0.0,
        roof,
        level(0.98),
        l * 0.12,
        w * 0.6,
        l * 0.3,
        shade(color, 0.7),
    );
    band(0.0, roof, level(1.0), -l * 0.2, w * 0.45, 0.9, DARK);
    // Seats in twos beside an aisle, away from the doors.
    let (row_m, seat_w, seat_h, back_h) = BUS_SEATS_M;
    let rows = ((l * 0.8) / row_m) as u32;
    for row in 0..=rows {
        let z = -l * 0.36 + row as f32 * row_m;
        let at_door = TRAM_DOORS
            .0
            .iter()
            .any(|door| (z - l * door).abs() < (TRAM_DOORS.1 + row_m) * 0.5);
        for side in [-1.0, 1.0] {
            let by_wall = w * 0.5 - thick - seat_w * 0.5 - 0.03;
            let by_aisle = by_wall - seat_w - 0.03;
            if at_door {
                let x = side * (by_aisle - seat_w * 0.5);
                band(x, foot, lintel, z, 0.035, 0.035, POLE);
                continue;
            }
            for x in [side * by_wall, side * by_aisle] {
                let cushion = foot + seat_h;
                band(x, cushion - 0.1, cushion, z, seat_w, seat_w, CLOTH);
                let back_z = z + seat_w * 0.5;
                band(x, cushion, cushion + back_h, back_z, seat_w, 0.07, CLOTH);
            }
        }
    }
    for (middle, size, toward) in panes {
        push_pane(mesh, (middle, size), toward, CAB_GLASS);
    }
    let radius = h * 0.1;
    for bogie in [-0.32, 0.32] {
        for axle in [-0.95, 0.95] {
            for side in [-0.75, 0.75] {
                let at = Vec3::new(side, rail + radius, l * bogie + axle);
                push_wheel(mesh, at, radius, 0.12, DARK);
            }
        }
    }
}

/// A figure built from a few solids at its real size, coloured per vertex,
/// facing -Z. It stands in for a model until the model library has one.
///
/// `size` is the figure's overall width, height and length in metres and
/// `ground_drop` how far below its origin it reaches.
pub fn figure_mesh(kind: StandIn, size: Vec3, color: [f32; 4], ground_drop: f32) -> MeshData {
    figure_mesh_of(
        kind,
        size,
        color,
        ground_drop,
        (Looks::of(0), Fineness::Whole),
        Dents::NONE,
    )
}

/// The mesh of one part that has come off a vehicle, about its own middle, and where that is
/// on the vehicle. `size`, `color` and `ground_drop` are the vehicle's, and `dents` say which
/// part it is.
pub(crate) fn part_in_place(
    build: Build,
    (size, color, ground_drop): (Vec3, [f32; 4], f32),
    dents: Dents,
) -> (MeshData, Vec3) {
    let mut mesh = MeshData::default();
    let Some(part) = dents.part() else {
        return (mesh, Vec3::ZERO);
    };
    if (build, part) == (Build::Helicopter, helicopter_part::ROTOR) {
        return (rotor_mesh(size.x), hub(size, ground_drop));
    }
    if (build, part) == (Build::HeavyHelicopter, helicopter_part::ROTOR) {
        return (heavy_rotor_mesh(size.x), hub(size, ground_drop));
    }
    let mut marks = Marks::new(Parts::WHOLE.with(part, Held::Off));
    let floor = -ground_drop;
    match build {
        Build::Car => {
            let (dirt, paint) = dirt_in(color);
            push_car(&mut mesh, (size, floor, ground_drop), paint, &mut marks);
            soil(&mut mesh, (size, floor), paint, dirt);
            knock_in(&mut mesh, size, floor, dents);
        }
        Build::Motorcycle => push_bike(&mut mesh, size, floor, color, &mut marks),
        Build::Boat => mesh = boat_mesh(size, color, ground_drop, &mut marks),
        Build::Aeroplane => push_plane(&mut mesh, size, floor, color, false, &mut marks),
        Build::Seaplane => push_plane(&mut mesh, size, floor, color, true, &mut marks),
        Build::Helicopter => push_helicopter(&mut mesh, size, floor, color, &mut marks),
        Build::Jet => push_jet(&mut mesh, size, floor, color, true, &mut marks),
        Build::HeavyHelicopter => {
            push_heavy_helicopter(&mut mesh, size, floor, color, &mut marks);
        }
    }
    let middle = marks.only(&mut mesh, part);
    (mesh, middle)
}

/// An open boat, and which vertices its parts have if any of them is loose or gone.
fn boat_mesh(size: Vec3, color: [f32; 4], ground_drop: f32, marks: &mut Marks) -> MeshData {
    let shape = OpenBoat {
        length_m: size.z.into(),
        width_m: size.x.into(),
        floor_m: (size.y * DECK_UP_SHARE - ground_drop).into(),
        draught_m: ground_drop.into(),
    };
    let is_whole = (0..Build::Boat.parts().len()).all(|part| !marks.is_open(part));
    let boat = if is_whole {
        open_boat(&shape, color)
    } else {
        let (boat, pieces) = open_boat_in_pieces(&shape, color);
        for (piece, vertices) in pieces {
            let part = match piece {
                BoatPiece::Motor => boat_part::MOTOR,
                BoatPiece::Windscreen => boat_part::WINDSCREEN,
                BoatPiece::Foredeck => boat_part::FOREDECK,
                BoatPiece::Seat(number) => boat_part::SEATS + number,
            };
            marks.add(part, vertices);
        }
        boat
    };
    MeshData {
        positions: boat.positions,
        normals: boat.normals,
        uvs: Vec::new(),
        colors: boat.colors,
        indices: boat.indices,
    }
}

/// The same for a person with these looks, or a vehicle with these dents and these parts
/// loose or gone.
pub(crate) fn figure_mesh_of(
    kind: StandIn,
    size: Vec3,
    color: [f32; 4],
    ground_drop: f32,
    (looks, fineness): (Looks, Fineness),
    dents: Dents,
) -> MeshData {
    const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
    const GLASS: [f32; 4] = [0.16, 0.22, 0.27, 1.0];
    const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];
    let mut mesh = MeshData::default();
    let (w, h, l) = (size.x, size.y, size.z);
    let floor = -ground_drop;
    if let Some(build) = kind.came_off() {
        return part_in_place(build, (size, color, ground_drop), dents).0;
    }
    let mut marks = Marks::new(dents.parts());
    match kind {
        StandIn::Person
        | StandIn::Striking
        | StandIn::Guarding
        | StandIn::Sitting
        | StandIn::Riding
        | StandIn::Strumming
        | StandIn::Dancing
        | StandIn::Filming
        | StandIn::Directing
        | StandIn::Climbing
        | StandIn::Vaulting
        | StandIn::Crouching
        | StandIn::Sliding
        | StandIn::Rolling
        | StandIn::Hanging
        | StandIn::InCover
        | StandIn::LookingLeft
        | StandIn::LookingRight
        | StandIn::LookingOver
        | StandIn::Leaping
        | StandIn::OnLadder
        | StandIn::OnRings
        | StandIn::SwingingOut
        | StandIn::SwingingBack
        | StandIn::GoingDown
        | StandIn::YogaReaching
        | StandIn::YogaTree
        | StandIn::YogaWarrior
        | StandIn::YogaDownDog
        | StandIn::YogaSeated
        | StandIn::StarJumping
        | StandIn::Squatting
        | StandIn::PushingUp
        | StandIn::SideBending
        | StandIn::Startled
        | StandIn::Covering
        | StandIn::Cheering
        | StandIn::Clapping
        | StandIn::Pointing
        | StandIn::Gasping
        | StandIn::Waving
        | StandIn::Struggling
        | StandIn::Floating
        | StandIn::Kneeling
        | StandIn::Hosing
        | StandIn::Paddling
        | StandIn::Windsurfing
        | StandIn::Kayaking
        | StandIn::Drumming
        | StandIn::BearingFlag
        | StandIn::Placard
        | StandIn::Beekeeper
        | StandIn::Gowned
        | StandIn::Ghost
        | StandIn::Witch
        | StandIn::Swimming => {
            let looks = looks
                .with_guitar(kind == StandIn::Strumming)
                .with_paddle(kind == StandIn::Paddling)
                .with_two_blades(kind == StandIn::Kayaking)
                .with_phone(kind == StandIn::Filming)
                .in_costume(Costume::of(kind, color));
            let mut pose = Pose::of(kind);
            if looks.is_under_umbrella() {
                pose = pose.under_umbrella();
            }
            body_mesh(&mut mesh, h, floor, (color, looks), &pose, fineness);
        }
        StandIn::Car => {
            let (dirt, paint) = dirt_in(color);
            push_car_of(
                &mut mesh,
                (size, floor, ground_drop),
                paint,
                &mut marks,
                Rounds::of(fineness == Fineness::Whole),
            );
            soil(&mut mesh, (size, floor), paint, dirt);
            if fineness == Fineness::Whole {
                push_inside(&mut mesh, size, floor, paint);
                if has_cab(kind, size) {
                    open_up(&mut mesh, kind, size, floor, paint);
                }
            }
            knock_in(&mut mesh, size, floor, dents);
        }
        StandIn::PoliceCar | StandIn::PoliceCarHurrying | StandIn::PoliceCarThere => {
            push_police_car(
                &mut mesh,
                (size, floor, ground_drop),
                color,
                &mut marks,
                Rounds::of(fineness == Fineness::Whole),
            );
            if fineness == Fineness::Whole {
                push_inside(&mut mesh, size, floor, color);
            }
            knock_in(&mut mesh, size, floor, dents);
        }
        // Drawn above.
        StandIn::CarPart
        | StandIn::BikePart
        | StandIn::BoatPart
        | StandIn::PlanePart
        | StandIn::SeaplanePart
        | StandIn::HelicopterPart
        | StandIn::JetPart
        | StandIn::HeavyHelicopterPart => {}
        StandIn::OpenHood => push_open_hood(&mut mesh, size, floor, color),
        StandIn::Bus => push_bus(&mut mesh, size, floor, color),
        StandIn::CleaningRopes => push_ropes(&mut mesh, size, floor),
        StandIn::CleaningPlatform => push_platform(&mut mesh, floor, color),
        StandIn::MailTruck => {
            crate::mail_truck_mesh::push_mail_truck(&mut mesh, size, floor, color);
        }
        StandIn::Sweeper => crate::sweeper_mesh::push_sweeper(&mut mesh, size, floor, color),
        StandIn::GarbageTruck => push_garbage_truck(&mut mesh, size, floor, color, Arm::In),
        StandIn::GarbageTruckReaching => {
            push_garbage_truck(&mut mesh, size, floor, color, Arm::Out);
        }
        StandIn::GarbageTruckTipping => {
            push_garbage_truck(&mut mesh, size, floor, color, Arm::Over);
        }
        StandIn::IceCreamTruck | StandIn::IceCreamTruckSelling => {
            let is_open = kind == StandIn::IceCreamTruckSelling;
            push_ice_cream_truck(&mut mesh, size, floor, color, is_open);
        }
        StandIn::Ambulance | StandIn::AmbulanceHurrying | StandIn::AmbulanceThere => {
            push_ambulance(&mut mesh, size, floor, color)
        }
        StandIn::FireEngine | StandIn::FireEngineHurrying | StandIn::FireEngineThere => {
            push_fire_engine(&mut mesh, size, floor, color);
        }
        StandIn::Tram => push_tram(&mut mesh, size, floor, color),
        StandIn::Locomotive
        | StandIn::PassengerCar
        | StandIn::CabCar
        | StandIn::FreightLocomotive
        | StandIn::BoxCar
        | StandIn::TankCar
        | StandIn::HopperCar
        | StandIn::ContainerCar => {
            crate::train_mesh::push_vehicle(&mut mesh, kind, size, floor, color);
        }
        StandIn::CrossingSignal => {
            let left = crossing_light(color);
            crate::train_mesh::push_crossing_signal(&mut mesh, h, floor, left);
        }
        StandIn::CrossingArm => crate::train_mesh::push_crossing_arm(&mut mesh, size),
        StandIn::Helicopter | StandIn::HelicopterRunning => {
            push_helicopter(&mut mesh, size, floor, color, &mut marks);
        }
        StandIn::HeavyHelicopter | StandIn::HeavyHelicopterRunning => {
            push_heavy_helicopter(&mut mesh, size, floor, color, &mut marks);
        }
        StandIn::Jet => {
            let wheels = !dents.rigged().wheels_up;
            push_jet(&mut mesh, size, floor, color, wheels, &mut marks);
        }
        StandIn::Plane | StandIn::TroubledPlane | StandIn::Seaplane => {
            let floats = kind == StandIn::Seaplane;
            push_plane(&mut mesh, size, floor, color, floats, &mut marks);
        }
        StandIn::Dinghy => push_dinghy(&mut mesh, size, floor, color),
        StandIn::Breaker => {
            mesh = breaker_mesh(color);
            for position in &mut mesh.positions {
                let [x, y, z] = *position;
                *position = [x * w, y * h + floor + h * 0.5, z * l];
            }
        }
        StandIn::JetSki => push_jet_ski(&mut mesh, size, floor, color),
        StandIn::Paddleboard | StandIn::WindBoardSailed => {
            push_paddleboard(&mut mesh, size, floor, color);
        }
        StandIn::Kayak => push_kayak(&mut mesh, size, floor, color),
        StandIn::WindBoard => push_wind_board(&mut mesh, size, floor, color),
        StandIn::Boat => mesh = boat_mesh(size, color, ground_drop, &mut marks),
        StandIn::Bike => push_bike(&mut mesh, size, floor, color, &mut marks),
        StandIn::Stall => push_stall(&mut mesh, size, floor, color),
        StandIn::YardSale => push_yard_sale(&mut mesh, size, floor, color),
        StandIn::Float => push_float(&mut mesh, size, floor, color),
        StandIn::CleanUpTent => push_clean_up(&mut mesh, size, floor, color),
        StandIn::Litter => push_litter(&mut mesh, size, floor, color),
        StandIn::Wallet => push_wallet(&mut mesh, size, floor),
        StandIn::Wedding => push_wedding(&mut mesh, size, floor, color),
        StandIn::Telescope => push_telescope(&mut mesh, floor),
        StandIn::ChessTable => push_chess_table(&mut mesh, floor),
        StandIn::RingFrame => push_ring_frame(&mut mesh, floor),
        StandIn::HandRing => push_hand_ring(&mut mesh, floor),
        StandIn::FoodTruck => push_food_truck(&mut mesh, size, floor, color),
        StandIn::Stage => push_stage(&mut mesh, size, floor, color),
        StandIn::FilmSet => push_film_set(&mut mesh, size, floor, color),
        StandIn::RaceArch => push_race_arch(&mut mesh, size, floor, color),
        StandIn::Garland => push_garland(&mut mesh, size, floor, color),
        StandIn::FestivalGate => push_festival_gate(&mut mesh, size, floor, color),
        StandIn::Stone => push_stone(&mut mesh, size, floor, color),
        StandIn::Cone => push_cone(&mut mesh, size, floor, color),
        StandIn::Barrier => push_barrier(&mut mesh, size, floor, color),
        StandIn::Tape => push_tape(&mut mesh, size, floor, color),
        StandIn::WorksSign => push_works_sign(&mut mesh, size, floor, color),
        StandIn::Heap => push_heap(&mut mesh, size, floor, color),
        StandIn::Hole => push_hole(&mut mesh, size, floor, color),
        StandIn::LowerSoil => push_hole_floor(&mut mesh, size, (floor, false), color),
        StandIn::RockFloor => push_hole_floor(&mut mesh, size, (floor, true), color),
        StandIn::Mud => push_mud(&mut mesh, size, floor, color),
        StandIn::Banner => push_banner(&mut mesh, size, floor, color),
        StandIn::Bees | StandIn::BeesRestless | StandIn::BeesRoused => {
            push_bees(&mut mesh, size, floor, color);
        }
        StandIn::Drain => crate::drain_mesh::push_drain(&mut mesh, size, ground_drop),
        StandIn::DrainChamber => crate::drain_mesh::push_drain_chamber(&mut mesh, size, color),
        StandIn::Sewer => crate::sewer_mesh::push_sewer(&mut mesh, size, ground_drop),
        StandIn::SewerChamber => crate::sewer_mesh::push_sewer_chamber(&mut mesh, size, color),
        StandIn::Blockage => crate::sewer_mesh::push_blockage(&mut mesh, size, color),
        StandIn::OpenManhole => {
            crate::drain_mesh::push_open_manhole(&mut mesh, size, floor, color);
        }
        StandIn::Tent => crate::drain_mesh::push_tent(&mut mesh, size, floor, color),
        StandIn::LiftBalloon => crate::lifter_mesh::push_balloon(&mut mesh, size, color),
        StandIn::GasThruster => crate::lifter_mesh::push_thruster(&mut mesh, size, color),
        StandIn::GasPlume => crate::lifter_mesh::push_plume(&mut mesh, size, color),
        StandIn::BridgePiece | StandIn::FootbridgePiece => {
            let is_path = kind == StandIn::FootbridgePiece;
            crate::bridge_piece_mesh::push_bridge_piece(&mut mesh, size, is_path);
        }
        StandIn::Sagging => push_sagging(&mut mesh, size, floor),
        StandIn::Sinkhole => push_sinkhole(&mut mesh, size, floor),
        StandIn::Flier | StandIn::Wingsuit => {
            // Lying flat, head toward -Z: `l` is head to toe, `h` the depth
            // of the body, `w` the arm span. The origin is under the belly.
            let (pose, foot) = (Pose::of(kind), -l * 0.5);
            if kind == StandIn::Wingsuit {
                let lift = body_mesh(
                    &mut mesh,
                    l,
                    foot,
                    (color, looks.in_suit()),
                    &pose,
                    fineness,
                );
                push_suit(&mut mesh, l, foot + lift, color, &pose);
            } else {
                body_mesh(&mut mesh, l, foot, (color, looks), &pose, fineness);
            }
            // Tipped forward onto the belly.
            let down = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
            for part in mesh.positions.iter_mut().chain(&mut mesh.normals) {
                let turned = down.rotate(Vec3::new(part[0], part[1], part[2]));
                *part = [turned.x, turned.y, turned.z];
            }
            let low = mesh.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            for position in &mut mesh.positions {
                position[1] += floor - low;
            }
        }
        StandIn::BrokenHydrant => {
            // The flange it was bolted to, and the end of the pipe.
            for (across, high) in [(1.0, 0.03), (0.55, 0.1)] {
                push_box(
                    &mut mesh,
                    Vec3::new(0.0, floor + high * 0.5, 0.0),
                    Vec3::new(w * across, high, l * across),
                    shade(color, across),
                );
            }
        }
        StandIn::Bucket => {
            // Eight staves, wider at the top, with a dark rim and the inside dark.
            for stave in 0..BUCKET_STAVES {
                let turned = stave as f32 / BUCKET_STAVES as f32 * std::f32::consts::TAU;
                let (sin, cos) = turned.sin_cos();
                for (from, high, out, paint) in [
                    (0.0, 0.5, 0.3, color),
                    (0.45, 0.47, 0.33, shade(color, 0.92)),
                    (0.92, 0.08, 0.35, shade(color, 0.25)),
                ] {
                    push_box(
                        &mut mesh,
                        Vec3::new(
                            cos * w * out,
                            floor + h * (from + high * 0.5),
                            sin * l * out,
                        ),
                        Vec3::new(w * 0.3, h * high, l * 0.3),
                        paint,
                    );
                }
            }
            push_box(
                &mut mesh,
                Vec3::new(0.0, floor + h * 0.4, 0.0),
                Vec3::new(w * 0.62, h * 0.8, l * 0.62),
                shade(color, 0.15),
            );
        }
        // The water is drawn apart: this is where it wets the ground.
        StandIn::FallingWater => push_box(
            &mut mesh,
            Vec3::new(0.0, floor + 0.01, 0.0),
            Vec3::new(w, 0.02, l),
            shade(color, 0.3),
        ),
        // Soot and burnt paint on the road: the flames are drawn apart.
        StandIn::CarFire => push_pool(&mut mesh, Vec3::new(w, 0.01, l), floor, SOOT),
        StandIn::FuelPool => push_pool(&mut mesh, Vec3::new(w, h, l), floor, color),
        StandIn::GasLeak | StandIn::GasFlame => {
            // Broken edges of asphalt about a dark crack.
            push_box(
                &mut mesh,
                Vec3::new(0.0, floor + 0.01, 0.0),
                Vec3::new(w * 0.3, 0.02, l),
                shade(color, 0.3),
            );
            for (side, along, high) in [(-1.0, 0.2, 0.09), (1.0, -0.15, 0.12)] {
                push_box(
                    &mut mesh,
                    Vec3::new(side * w * 0.32, floor + high * 0.5, along * l),
                    Vec3::new(w * 0.36, high, l * 0.6),
                    shade(color, 1.4),
                );
            }
        }
        StandIn::Snake | StandIn::SnakeRattling => {
            let is_coiled = kind == StandIn::SnakeRattling;
            push_snake(&mut mesh, size, floor, color, is_coiled);
        }
        // What moves of these by itself is drawn apart.
        StandIn::Bird
        | StandIn::Dolphin
        | StandIn::Whale
        | StandIn::SeaLion
        | StandIn::HarbourSeal
        | StandIn::Shark
        | StandIn::Dog
        | StandIn::Coyote
        | StandIn::Deer
        | StandIn::Rabbit
        | StandIn::Raccoon
        | StandIn::Bobcat
        | StandIn::MountainLion
        | StandIn::Skunk
        | StandIn::Opossum
        | StandIn::Rat => {
            push_beast(&mut mesh, kind, size, floor, color);
        }
        StandIn::Horse => push_horse(&mut mesh, size, floor, color),
        StandIn::Surfer => {
            // A board, and someone standing on it.
            let board = (h * 0.04).max(0.05);
            push_surfboard(&mut mesh, Vec3::new(w, board, l), floor);
            let pose = Pose::of(kind);
            body_mesh(
                &mut mesh,
                h - board,
                floor + board,
                (color, looks),
                &pose,
                fineness,
            );
        }
        StandIn::Torso
        | StandIn::Head
        | StandIn::Hips
        | StandIn::UpperArm
        | StandIn::Forearm
        | StandIn::Thigh
        | StandIn::Shin => {
            let limb = |part| limb_mesh(part, h, looks, color);
            let part = match kind {
                StandIn::Head => head_mesh(size, looks, color),
                StandIn::Hips => torso_mesh(size, looks.color(Cloth::Trousers, color)),
                StandIn::UpperArm => limb(Part::UpperArm),
                StandIn::Forearm => limb(Part::Forearm(Hand::STRAIGHT)),
                StandIn::Thigh => limb(Part::Thigh),
                StandIn::Shin => limb(Part::Shin),
                _ => torso_mesh(size, color),
            };
            let up = floor + h * 0.5;
            mesh = part;
            for position in &mut mesh.positions {
                position[1] += up;
            }
        }
        StandIn::TrafficLight => {
            push_signal(&mut mesh, h, floor, shown_by(color));
        }
        StandIn::Submersible => {
            // Two skids, the pressure hull, a glass nose, a hatch tower
            // on top and a thruster each side of the stern.
            for side in [-0.32, 0.32] {
                push_box(
                    &mut mesh,
                    Vec3::new(w * side, floor + h * 0.05, 0.0),
                    Vec3::new(w * 0.1, h * 0.1, l * 0.8),
                    DARK,
                );
            }
            push_box(
                &mut mesh,
                Vec3::new(0.0, floor + h * 0.47, l * 0.08),
                Vec3::new(w * 0.8, h * 0.74, l * 0.72),
                color,
            );
            push_box(
                &mut mesh,
                Vec3::new(0.0, floor + h * 0.5, -l * 0.38),
                Vec3::new(w * 0.62, h * 0.6, l * 0.24),
                GLASS,
            );
            push_box(
                &mut mesh,
                Vec3::new(0.0, floor + h * 0.92, l * 0.05),
                Vec3::new(w * 0.34, h * 0.16, l * 0.22),
                shade(color, 0.8),
            );
            for side in [-0.45, 0.45] {
                push_box(
                    &mut mesh,
                    Vec3::new(w * side, floor + h * 0.45, l * 0.42),
                    Vec3::new(w * 0.1, h * 0.22, l * 0.16),
                    DARK,
                );
            }
        }
        StandIn::Parachutist => {
            body_mesh(
                &mut mesh,
                h,
                floor,
                (color, looks.in_helmet(true)),
                &Pose::of(kind),
                fineness,
            );
            push_canopy(&mut mesh, h, floor);
        }
        StandIn::Jetpacker => {
            body_mesh(
                &mut mesh,
                h,
                floor,
                (color, looks),
                &Pose::of(kind),
                fineness,
            );
            push_box(
                &mut mesh,
                Vec3::new(0.0, floor + h * 0.64, l * 0.5 + 0.11),
                Vec3::new(w * 0.75, h * 0.3, 0.22),
                DARK,
            );
            for side in [-1.0, 1.0] {
                push_box(
                    &mut mesh,
                    Vec3::new(side * w * 0.5, floor + h * 0.5, l * 0.5 + 0.11),
                    Vec3::new(0.12, h * 0.22, 0.12),
                    shade(LAMP, 0.6),
                );
            }
        }
    }
    if fineness == Fineness::Whole && kind != StandIn::Car && has_cab(kind, size) {
        open_up(&mut mesh, kind, size, floor, color);
    }
    // A picture's places are for all of a mesh or for none of it.
    if !mesh.uvs.is_empty() {
        mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
    }
    if let Some(build) = kind.build() {
        marks.take_apart(&mut mesh, build);
    }
    mesh
}

#[cfg(test)]
mod figure_tests {
    use super::*;
    use ow_session::{Feature, Guise, Hair};

    #[test]
    fn figures_fill_their_size_and_stand_on_their_floor() {
        // Each figure, its size, how far it reaches below its origin, and
        // how tall it stands as a multiple of its size's height.
        for (kind, size, drop, tall) in [
            (StandIn::Person, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Car, Vec3::new(1.8, 1.45, 4.4), 0.52, 1.0),
            (StandIn::Car, Vec3::new(1.8, 1.54, 4.09), 0.52, 1.0),
            (StandIn::Car, Vec3::new(1.8, 1.74, 4.58), 0.52, 1.0),
            (StandIn::Car, Vec3::new(1.84, 1.72, 4.93), 0.52, 1.0),
            (StandIn::Car, Vec3::new(1.89, 1.22, 4.4), 0.46, 1.0),
            (StandIn::Car, Vec3::new(2.03, 2.49, 5.59), 0.78, 1.0),
            (StandIn::Car, Vec3::new(2.27, 3.19, 7.04), 1.01, 1.0),
            (StandIn::Bus, Vec3::new(2.55, 3.05, 12.0), 0.52, 1.0),
            (
                StandIn::GarbageTruck,
                crate::garbage_truck_mesh::GARBAGE_TRUCK_M,
                0.52,
                1.0,
            ),
            (
                StandIn::MailTruck,
                crate::mail_truck_mesh::MAIL_TRUCK_M,
                0.0,
                1.0,
            ),
            (StandIn::Sweeper, crate::sweeper_mesh::SWEEPER_M, 0.52, 1.0),
            (
                StandIn::IceCreamTruck,
                crate::ice_cream_truck_mesh::ICE_CREAM_TRUCK_M,
                0.52,
                1.0,
            ),
            (StandIn::Ambulance, Vec3::new(2.3, 2.75, 6.2), 0.52, 1.0),
            (StandIn::FireEngine, Vec3::new(2.5, 3.1, 9.2), 0.52, 1.0),
            (StandIn::Tram, Vec3::new(2.65, 3.6, 13.3), 0.0, 1.0),
            (StandIn::Plane, Vec3::new(11.0, 2.64, 8.3), 1.2, 1.0),
            (StandIn::Seaplane, Vec3::new(11.0, 3.54, 8.3), 2.1, 1.0),
            (StandIn::Helicopter, Vec3::new(10.0, 3.3, 9.0), 1.25, 1.0),
            (StandIn::Jet, Vec3::new(14.0, 4.3, 14.4), 1.5, 1.0),
            (
                StandIn::HeavyHelicopter,
                Vec3::new(16.4, 4.9, 15.6),
                2.0,
                1.0,
            ),
            // The height of a boat is that of its hull, and the backs of its seats and its
            // motor stand over that.
            (StandIn::Boat, Vec3::new(2.2, 1.3, 6.0), 0.45, 1.38),
            (StandIn::Dinghy, Vec3::new(1.6, 0.65, 4.2), 0.2, 1.0),
            (StandIn::JetSki, Vec3::new(1.2, 0.95, 3.3), 0.3, 1.25),
            (StandIn::Paddleboard, Vec3::new(0.8, 0.15, 3.4), 0.07, 1.0),
            (
                StandIn::WindBoardSailed,
                Vec3::new(0.64, 0.12, 2.45),
                0.05,
                1.0,
            ),
            (StandIn::Kayak, Vec3::new(0.62, 0.34, 4.4), 0.13, 1.4),
            (StandIn::Bike, Vec3::new(0.8, 1.35, 2.1), 0.0, 0.65),
            (StandIn::Bike, Vec3::new(0.82, 1.6, 2.0), 0.0, 0.67),
            (StandIn::Bike, Vec3::new(0.62, 1.6, 1.8), 0.0, 0.63),
            (StandIn::Flier, Vec3::new(1.9, 0.3, 1.8), 0.0, 1.0),
            (StandIn::Wingsuit, Vec3::new(1.9, 0.3, 1.8), 0.0, 1.0),
            (StandIn::Parachutist, Vec3::new(0.5, 1.8, 0.3), 0.0, 3.27),
            (StandIn::Jetpacker, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            // Only the stub of its pipe is a mesh; the water is drawn apart.
            (
                StandIn::BrokenHydrant,
                Vec3::new(0.32, 9.0, 0.32),
                0.0,
                0.0111,
            ),
            (StandIn::Bucket, Vec3::new(1.2, 1.2, 1.2), 0.0, 1.0),
            (StandIn::FallingWater, Vec3::new(0.5, 20.0, 0.5), 0.0, 0.001),
            (StandIn::GasLeak, Vec3::new(0.9, 3.0, 0.9), 0.0, 0.04),
            (StandIn::GasFlame, Vec3::new(0.9, 3.0, 0.9), 0.0, 0.04),
            (StandIn::CarFire, Vec3::new(1.3, 3.0, 1.3), 0.0, 0.01),
            (StandIn::Tape, Vec3::new(4.1, 1.05, 0.3), 0.0, 1.0),
            (StandIn::FuelPool, Vec3::new(2.0, 0.02, 2.0), 0.0, 1.0),
            (StandIn::Snake, Vec3::new(0.3, 0.05, 1.1), 0.0, 1.0),
            (StandIn::SnakeRattling, Vec3::new(0.42, 0.3, 0.42), 0.0, 1.0),
            (StandIn::Submersible, Vec3::new(2.2, 2.0, 4.2), 1.0, 1.0),
            (StandIn::Surfer, Vec3::new(0.55, 1.85, 2.0), 0.0, 1.0),
            (StandIn::Striking, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Guarding, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Stall, Vec3::new(3.0, 3.1, 2.6), 0.0, 1.0),
            (
                StandIn::YardSale,
                crate::yard_sale_mesh::YARD_SALE_M,
                0.0,
                1.0,
            ),
            (
                StandIn::Telescope,
                crate::telescope_mesh::TELESCOPE_M,
                0.0,
                1.0,
            ),
            (StandIn::RingFrame, crate::ring_mesh::RING_FRAME_M, 0.0, 1.0),
            (StandIn::HandRing, crate::ring_mesh::HAND_RING_M, 0.0, 1.0),
            (
                StandIn::ChessTable,
                crate::chess_mesh::CHESS_TABLE_M,
                0.0,
                1.0,
            ),
            (StandIn::Float, crate::occasion_mesh::FLOAT_M, 0.0, 1.0),
            (StandIn::CleanUpTent, crate::occasion_mesh::TENT_M, 0.0, 1.0),
            (StandIn::Litter, crate::occasion_mesh::LITTER_M, 0.0, 1.0),
            (StandIn::Wallet, crate::occasion_mesh::WALLET_M, 0.0, 1.0),
            (StandIn::Wedding, crate::occasion_mesh::WEDDING_M, 0.0, 1.0),
            (StandIn::Drumming, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::BearingFlag, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.87),
            (StandIn::Gowned, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Ghost, Vec3::new(0.5, 1.3, 0.3), 0.0, 1.04),
            (StandIn::Witch, Vec3::new(0.5, 1.3, 0.3), 0.0, 1.2),
            (StandIn::FoodTruck, crate::truck_mesh::TRUCK_M, 0.0, 1.0),
            (StandIn::Stage, Vec3::new(7.0, 5.2, 4.5), 0.0, 1.0),
            (StandIn::RaceArch, Vec3::new(7.2, 4.4, 1.0), 0.0, 1.0),
            (StandIn::Garland, crate::garland_mesh::GARLAND_M, 0.0, 1.025),
            (
                StandIn::FestivalGate,
                crate::garland_mesh::GATE_M,
                0.0,
                1.075,
            ),
            (StandIn::Bike, Vec3::new(0.46, 1.15, 1.15), 0.0, 1.0),
            (StandIn::Dancing, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Filming, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Directing, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Stone, Vec3::new(1.2, 0.9, 1.0), 0.45, 1.0),
            (StandIn::Cone, Vec3::new(0.38, 0.74, 0.38), 0.37, 1.0),
            (StandIn::Barrier, Vec3::new(1.9, 1.15, 0.6), 0.575, 1.0),
            (StandIn::WorksSign, Vec3::new(1.1, 1.75, 0.7), 0.875, 1.0),
            (StandIn::Heap, Vec3::new(12.0, 1.6, 6.0), 0.0, 1.0),
            (StandIn::Heap, Vec3::new(1.2, 0.4, 1.2), 0.0, 1.0),
            (StandIn::Hole, Vec3::new(0.8, 0.07, 0.8), 0.0, 1.0),
            (StandIn::LowerSoil, Vec3::new(0.8, 0.07, 0.6), 0.0, 1.0),
            (StandIn::RockFloor, Vec3::new(0.8, 0.07, 0.4), 0.0, 1.0),
            (StandIn::Mud, Vec3::new(18.0, 0.3, 11.0), 0.0, 1.0),
            (StandIn::Placard, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.4),
            (StandIn::Beekeeper, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.02),
            (StandIn::Banner, crate::surprise_mesh::BANNER_M, 0.0, 1.0),
            (StandIn::Bees, crate::surprise_mesh::BEES_M, 0.3, 1.0),
            (StandIn::TroubledPlane, Vec3::new(11.0, 2.64, 8.3), 1.2, 1.0),
            (StandIn::Strumming, Vec3::new(0.5, 1.8, 0.3), 0.0, 1.0),
            (StandIn::Sitting, Vec3::new(0.5, 1.8, 0.3), 0.0, 0.79),
            (StandIn::Kneeling, Vec3::new(0.5, 1.8, 0.3), 0.0, 0.805),
            (StandIn::Riding, Vec3::new(0.5, 1.8, 0.3), 0.0, 0.79),
            (StandIn::Torso, Vec3::new(0.45, 0.42, 0.27), 0.21, 1.0),
            (StandIn::Head, Vec3::new(0.23, 0.28, 0.23), 0.14, 1.0),
        ] {
            let color = [0.2, 0.4, 0.8, 1.0];
            let mesh = if kind == StandIn::Head {
                // Long hair hangs over the edge of what a head lies on.
                let short = Guise::invented(0).with(Feature::Hair, Hair::Short as u8);
                let looks = (Looks::with_guise(0, Some(short)), Fineness::Whole);
                figure_mesh_of(kind, size, color, drop, looks, Dents::NONE)
            } else {
                figure_mesh(kind, size, color, drop)
            };
            assert_eq!(mesh.positions.len(), mesh.normals.len());
            assert_eq!(mesh.positions.len(), mesh.colors.len());
            assert!(
                mesh.indices
                    .iter()
                    .all(|i| (*i as usize) < mesh.positions.len())
            );
            assert_eq!(mesh.indices.len() % 3, 0);
            assert_eq!(mesh.validate(), Ok(()), "{kind:?}");
            let low = mesh.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
            let high = mesh.positions.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
            assert!((low + drop).abs() < 1e-4, "{kind:?} floor at {low}");
            assert!(
                (high - low - size.y * tall).abs() < 0.1,
                "{kind:?} is {} tall",
                high - low
            );
            // Every triangle faces the way its normals say.
            for triangle in mesh.indices.chunks(3) {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
                let face = (b - a).cross(c - a);
                let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                assert!(
                    face.dot(normal) > 0.0,
                    "{kind:?} has a triangle wound backwards at {a:?}: {face:?} for {normal:?}"
                );
            }
        }
    }

    #[test]
    fn whoever_is_drawn_with_looks_has_their_own() {
        let size = Vec3::new(0.5, 1.8, 0.3);
        let drawn = |kind: StandIn, number: u64| {
            let looks = (Looks::of(number), Fineness::Far);
            figure_mesh_of(kind, size, [0.2, 0.4, 0.8, 1.0], 0.0, looks, Dents::NONE)
        };
        let parts = [
            StandIn::Head,
            StandIn::Torso,
            StandIn::Hips,
            StandIn::UpperArm,
            StandIn::Forearm,
            StandIn::Thigh,
            StandIn::Shin,
        ];
        for kind in StandIn::ALL.iter().copied() {
            if kind.is_person() || parts.contains(&kind) {
                continue;
            }
            let (one, other) = (drawn(kind, 3), drawn(kind, 8));
            assert_eq!(one.colors, other.colors, "{kind:?} is somebody");
        }
    }
}
