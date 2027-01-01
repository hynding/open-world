//! A light aeroplane with a high wing, on wheels or on floats.

use crate::apart::Marks;
use crate::car_mesh::{GLASS, push_face, push_post};
use crate::loft::{Oval, oval, places_along, push_loft, smoothed};
use crate::primitives::{push_box, push_wheel, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::plane_part;

/// The size it is drawn from: its wing span and length in metres. Everything below is in
/// metres for an aeroplane of that size, forward of its balance point being negative.
pub(crate) const DRAWN_AT: (f32, f32) = (11.0, 8.3);
/// How far the top of its fin is over its balance point, in metres.
const FIN_TOP_M: f32 = 1.44;
const DARK: [f32; 4] = [0.07, 0.07, 0.08, 1.0];
const WHITE: [f32; 4] = [0.85, 0.85, 0.83, 1.0];
const FLOAT: [f32; 4] = [0.62, 0.64, 0.66, 1.0];

/// One cut through a hull: how far along, half its width, its foot and its top.
type Cut = (f32, f32, f32, f32);

/// The body from the nose to the tail.
const BODY: [Cut; 9] = [
    (-3.95, 0.2, -0.22, 0.2),
    (-3.8, 0.38, -0.4, 0.33),
    (-3.1, 0.48, -0.52, 0.4),
    (-2.3, 0.54, -0.58, 0.46),
    (-1.9, 0.56, -0.58, 0.5),
    (0.6, 0.55, -0.5, 0.52),
    (1.9, 0.3, -0.2, 0.42),
    (3.5, 0.12, 0.04, 0.32),
    (4.1, 0.05, 0.12, 0.28),
];
/// The cabin over it, up to the wing.
const CABIN: [Cut; 4] = [
    (-1.95, 0.5, 0.4, 0.5),
    (-1.35, 0.48, 0.4, 0.96),
    (0.35, 0.46, 0.4, 0.96),
    (1.35, 0.26, 0.36, 0.5),
];
/// A float, as deep as it is over the water that carries it, from bow to stern, up from
/// its keel.
const HULL: [Cut; 6] = [
    (-3.6, 0.1, 0.42, 0.55),
    (-3.1, 0.3, 0.16, 0.64),
    (-2.0, 0.38, 0.0, 0.66),
    (0.3, 0.38, 0.0, 0.64),
    (0.35, 0.36, 0.14, 0.64),
    (2.6, 0.12, 0.36, 0.52),
];
/// How far out from the middle the floats are.
pub(crate) const FLOAT_OUT_M: f32 = 1.35;

/// Adds a hull of eight sides through `cuts`, its middle at `middle`, with the faces at
/// its shoulders painted `side` and those at its top and foot `top` and `foot`.
fn push_hull(mesh: &mut MeshData, cuts: &[Cut], middle: Vec3, [top, side, foot]: [[f32; 4]; 3]) {
    let ring = |cut: &Cut| -> [Vec3; 8] {
        let (z, half, low, high) = *cut;
        let bevel = (high - low).min(half * 2.0) * 0.28;
        [
            (half, low + bevel),
            (half, high - bevel),
            (half - bevel, high),
            (bevel - half, high),
            (-half, high - bevel),
            (-half, low + bevel),
            (bevel - half, low),
            (half - bevel, low),
        ]
        .map(|(x, y)| middle + Vec3::new(x, y, z))
    };
    let rings: Vec<[Vec3; 8]> = cuts.iter().map(ring).collect();
    for pair in rings.windows(2) {
        let [front, back] = pair else { continue };
        for from in 0..8 {
            let to = (from + 1) % 8;
            let paint = match from {
                0 | 4 => side,
                1..=3 => top,
                _ => foot,
            };
            push_face(mesh, [front[from], front[to], back[to], back[from]], paint);
        }
    }
    for (end, is_front) in [(rings.first(), true), (rings.last(), false)] {
        let Some(r) = end else { continue };
        for four in [[0, 1, 4, 5], [1, 2, 3, 4], [0, 5, 6, 7]] {
            let mut corners = four.map(|index: usize| r[index]);
            if is_front {
                corners.reverse();
            }
            push_face(mesh, corners, top);
        }
    }
}

/// Adds a body with rounded edges through `cuts`, `square` of which is 1 for ovals and less for
/// boxes, painted by how far up it is, from -1 to 1.
fn push_round(mesh: &mut MeshData, cuts: &[Cut], square: f32, paint: impl Fn(f32) -> [f32; 4]) {
    let ovals: Vec<Oval> = cuts
        .iter()
        .map(|(z, half, low, high)| {
            let (tall, up) = ((high - low) * 0.5, (high + low) * 0.5);
            oval(*z, (*half, tall), up)
        })
        .collect();
    let ovals = smoothed(&ovals, places_along(&ovals, 3, 2.0));
    push_loft(mesh, &ovals, (0.0, square), |_, (_, up)| paint(up));
}

/// Adds a flat wing between two edges, each from its leading to its trailing corner,
/// `thick` metres thick across `up`.
pub(crate) fn push_wing(
    mesh: &mut MeshData,
    root: [Vec3; 2],
    tip: [Vec3; 2],
    up: Vec3,
    color: [f32; 4],
) {
    let over = |at: Vec3, by: f32| at + up * by;
    let [a, b] = root;
    let [d, c] = tip;
    // Thickest a third of the way back, thin behind.
    let crest = |edge: [Vec3; 2]| edge[0].lerp(edge[1], 0.3);
    let (m, n) = (crest(root), crest(tip));
    let mut faces = Vec::new();
    for by in [0.5, -0.5] {
        faces.push([a, over(m, by), over(n, by), d]);
        faces.push([over(m, by), b, c, over(n, by)]);
        faces.push([d, over(n, by), c, c]);
        faces.push([a, over(m, by), b, b]);
    }
    let middle = (a + b + c + d) * 0.25;
    for mut face in faces {
        let [p, q, r, s] = face;
        let normal = (r - p).cross(s - q);
        if normal.dot((p + q + r + s) * 0.25 - middle) < 0.0 {
            face.reverse();
        }
        push_face(mesh, face, color);
    }
}

/// Adds an aeroplane so many metres across, high and long whose wheels, or the keels of
/// whose `floats`, are at `floor`, and marks its parts. It faces -Z and is painted `color`.
pub(crate) fn push_plane(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    floats: bool,
    marks: &mut Marks,
) {
    let first = mesh.positions.len();
    let trim = if floats {
        WHITE
    } else {
        [0.45, 0.06, 0.05, 1.0]
    };
    let under = shade(color, 0.85);
    push_round(mesh, &BODY, 0.66, |up| match up {
        up if up < -0.45 => under,
        up if up < 0.25 => trim,
        _ => color,
    });
    push_round(mesh, &CABIN, 0.5, |_| GLASS);
    // The posts of the cabin.
    for side in [-1.0, 1.0] {
        for (z, half) in [(-1.35, 0.47), (-0.4, 0.475), (0.35, 0.465)] {
            push_post(
                mesh,
                Vec3::new(side * half, 0.42, z),
                Vec3::new(side * half, 0.96, z),
                color,
            );
        }
        let part = |left: usize| left + usize::from(side > 0.0);
        // The wing, a little up towards its tip, its strut and the tail.
        let at = |x: f32, y: f32, z: f32| Vec3::new(side * x, y, z);
        let thick = Vec3::new(0.0, 0.17, 0.0);
        push_wing(
            mesh,
            [at(0.0, 0.98, -1.45), at(0.0, 0.98, 0.2)],
            [at(3.0, 1.03, -1.42), at(3.0, 1.03, 0.18)],
            thick,
            color,
        );
        let from = mesh.positions.len();
        push_wing(
            mesh,
            [at(3.0, 1.03, -1.42), at(3.0, 1.03, 0.18)],
            [at(5.5, 1.09, -1.22), at(5.5, 1.09, -0.12)],
            thick * 0.8,
            color,
        );
        marks.mark(part(plane_part::LEFT_WING), from, mesh);
        push_post(mesh, at(0.5, -0.36, -0.9), at(2.6, 0.95, -0.75), WHITE);
        let from = mesh.positions.len();
        push_wing(
            mesh,
            [at(0.05, 0.26, 3.0), at(0.05, 0.26, 4.1)],
            [at(1.7, 0.28, 3.3), at(1.7, 0.28, 4.05)],
            thick * 0.5,
            color,
        );
        marks.mark(part(plane_part::LEFT_TAIL), from, mesh);
    }
    let fin = |y: f32, z: f32| Vec3::new(0.0, y, z);
    let from = mesh.positions.len();
    push_wing(
        mesh,
        [fin(0.28, 2.6), fin(0.2, 4.15)],
        [fin(FIN_TOP_M, 3.65), fin(FIN_TOP_M, 4.3)],
        Vec3::new(0.09, 0.0, 0.0),
        trim,
    );
    marks.mark(plane_part::FIN, from, mesh);
    // The propeller stands across, with its hub before the nose.
    let from = mesh.positions.len();
    push_box(mesh, fin(0.0, -4.02), Vec3::new(0.2, 0.2, 0.16), WHITE);
    push_box(mesh, fin(0.0, -4.05), Vec3::new(1.86, 0.13, 0.04), DARK);
    marks.mark(plane_part::PROPELLER, from, mesh);
    if floats {
        for side in [-1.0, 1.0] {
            let keel = Vec3::new(side * FLOAT_OUT_M, floor, 0.0);
            let from = mesh.positions.len();
            push_hull(mesh, &HULL, keel, [FLOAT, FLOAT, shade(FLOAT, 0.7)]);
            for z in [-1.7, 0.2] {
                push_post(
                    mesh,
                    Vec3::new(side * 0.42, -0.45, z * 0.8),
                    keel + Vec3::new(0.0, 0.64, z),
                    WHITE,
                );
                // Across from one to the other.
                push_post(
                    mesh,
                    keel + Vec3::new(0.0, 0.62, z),
                    Vec3::new(0.0, floor + 0.62, z),
                    WHITE,
                );
            }
            let float = plane_part::LEFT_GEAR + usize::from(side > 0.0);
            marks.mark(float, from, mesh);
        }
    } else {
        let radius = 0.21;
        for (x, z, part) in [
            (-1.15, -0.1, plane_part::LEFT_GEAR),
            (1.15, -0.1, plane_part::RIGHT_GEAR),
            (0.0, -2.9, plane_part::NOSE_GEAR),
        ] {
            let from = mesh.positions.len();
            let hub = Vec3::new(x, floor + radius, z);
            push_wheel(mesh, hub, radius, 0.15, DARK);
            // The leg goes down outside of the wheel's rim.
            push_post(
                mesh,
                Vec3::new(x * 0.4, -0.45, z),
                hub + Vec3::Y * radius,
                WHITE,
            );
            marks.mark(part, from, mesh);
        }
    }
    let scale = Vec3::new(size.x / DRAWN_AT.0, 1.0, size.z / DRAWN_AT.1);
    for position in mesh.positions.iter_mut().skip(first) {
        let [x, y, z] = *position;
        *position = [x * scale.x, y, z * scale.z];
    }
}
