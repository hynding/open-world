//! The look of a helicopter: a rounded cabin with a glass front, a thin tail
//! with its fins and small rotor, a mast and two skids, and the main rotor,
//! which is drawn apart because it turns.

use crate::apart::Marks;
use crate::car_mesh::{push_line, push_post};
use crate::loft::{Oval, oval, places_along, push_loft, smoothed};
use crate::primitives::{push_box, shade};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_vehicles::helicopter_part;

const GLASS: [f32; 4] = [0.06, 0.09, 0.12, 1.0];
const METAL: [f32; 4] = [0.3, 0.31, 0.33, 1.0];
const BLADE: [f32; 4] = [0.09, 0.09, 0.1, 1.0];
const TIP: [f32; 4] = [0.85, 0.7, 0.1, 1.0];
const LAMP: [f32; 4] = [0.95, 0.93, 0.8, 1.0];

/// How far ahead of the balance point the nose is, as a share of the length.
const NOSE_SHARE: f32 = 0.235;
/// The cabin's greatest width, as a share of the length.
const CABIN_SHARE: f32 = 0.165;
/// How far below the top of the mast the rotor turns, in metres.
const HUB_BELOW_TOP_M: f32 = 0.09;

/// The outline of the body at one place along it. Heights are shares of the
/// height from the skids to the rotor.
struct Ring {
    /// Behind the balance point, as a share of the length.
    back: f32,
    /// Half the width, as a share of half the cabin's.
    wide: f32,
    low: f32,
    high: f32,
}

const fn ring(back: f32, wide: f32, low: f32, high: f32) -> Ring {
    Ring {
        back,
        wide,
        low,
        high,
    }
}

/// The body from the nose to the end of the tail.
const RINGS: [Ring; 12] = [
    ring(-NOSE_SHARE, 0.05, 0.31, 0.335),
    ring(-0.2315, 0.22, 0.27, 0.38),
    ring(-0.215, 0.6, 0.2, 0.46),
    ring(-0.165, 0.88, 0.16, 0.6),
    ring(-0.1, 1.0, 0.145, 0.73),
    ring(-0.02, 1.0, 0.145, 0.76),
    ring(0.06, 0.96, 0.16, 0.75),
    ring(0.12, 0.7, 0.26, 0.7),
    ring(0.17, 0.3, 0.44, 0.63),
    ring(0.22, 0.16, 0.5, 0.605),
    ring(0.68, 0.09, 0.555, 0.615),
    ring(0.7, 0.05, 0.57, 0.6),
];
/// How far along glass reaches, from the nose back, and where the posts between its panes are, as
/// shares of the length behind the balance point.
const GLASS_BACK: (f32, f32) = (-0.222, 0.055);
const POSTS: [f32; 2] = [-0.108, -0.024];
/// How wide such a post is, as a share of the length.
const POST_SHARE: f32 = 0.007;
/// From how far up glass begins and to where it reaches, from -1 at the belly to 1 at the roof,
/// and from how far back the roof is not glass.
const GLASS_UP: (f32, f32) = (-0.3, 0.9);
const ROOF_FROM: f32 = -0.108;
/// How near to the tip the nose is a lamp, as a share of the length.
const LAMP_SHARE: f32 = 0.0035;
/// How square the body is across: 1 for an oval, less for a box.
const SQUARE: f32 = 0.82;
/// The cowl round the mast, as the body is.
const COWL: [Ring; 5] = [
    ring(-0.075, 0.1, 0.7, 0.74),
    ring(-0.055, 0.42, 0.68, 0.82),
    ring(0.0, 0.52, 0.66, 0.88),
    ring(0.07, 0.44, 0.64, 0.84),
    ring(0.14, 0.16, 0.6, 0.68),
];

/// A ring as an oval for one of `size` that stands on `floor`.
fn across(ring: &Ring, size: Vec3, floor: f32) -> Oval {
    oval(
        ring.back * size.z,
        (
            ring.wide * size.z * CABIN_SHARE * 0.5,
            (ring.high - ring.low) * size.y * 0.5,
        ),
        floor + (ring.high + ring.low) * 0.5 * size.y,
    )
}

/// Adds the cabin with its glass, the tail and the cowl round the mast, all as one round body.
fn push_body(mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
    let l = size.z;
    let body = RINGS.each_ref().map(|ring| across(ring, size, floor));
    let mut places = places_along(&body, 4, l * 0.1);
    let edges = POSTS.iter().flat_map(|post| {
        let half = POST_SHARE * 0.5;
        [(post - half) * l, (post + half) * l]
    });
    places.extend(edges.chain([GLASS_BACK.0 * l, GLASS_BACK.1 * l]));
    places.sort_by(f32::total_cmp);
    places.dedup_by(|a, b| (*a - *b).abs() < l * 0.001);
    let body = smoothed(&body, places);
    let under = shade(color, 0.75);
    push_loft(mesh, &body, (0.0, SQUARE), |number, (_, up)| {
        let middle = match (body.get(number), body.get(number + 1)) {
            (Some(from), Some(to)) => (from.z + to.z) * 0.5 / l,
            // The end of the nose is a lamp, and that of the tail is not.
            (_, _) => return color,
        };
        if number == 0 || middle < LAMP_SHARE - NOSE_SHARE {
            return LAMP;
        }
        let is_post = POSTS
            .iter()
            .any(|post| (middle - post).abs() < POST_SHARE * 0.5);
        let is_glass = (GLASS_BACK.0..GLASS_BACK.1).contains(&middle)
            && up > GLASS_UP.0
            && (up < GLASS_UP.1 || middle < ROOF_FROM)
            && !is_post;
        if is_glass {
            GLASS
        } else if up < -0.6 {
            under
        } else {
            color
        }
    });
    // The post down the middle of the front.
    let front = body.iter().filter(|own| {
        let along = own.z / l;
        (GLASS_BACK.0..=ROOF_FROM + POST_SHARE).contains(&along)
    });
    let front: Vec<Vec3> = front
        .map(|own| Vec3::new(0.0, own.up + own.half.1, own.z))
        .collect();
    for pair in front.windows(2) {
        if let [from, to] = pair {
            push_line(mesh, POST_SHARE * l * 0.7, (*from, *to), color);
        }
    }
    let cowl = COWL.each_ref().map(|ring| across(ring, size, floor));
    let cowl = smoothed(&cowl, places_along(&cowl, 3, l));
    push_loft(mesh, &cowl, (0.0, SQUARE), |_, _| shade(color, 0.85));
}

/// Adds a helicopter without its main rotor. `size` is the rotor's width, the
/// height from the skids to the rotor and the length, in metres. Its parts are marked.
pub(crate) fn push_helicopter(
    mesh: &mut MeshData,
    size: Vec3,
    floor: f32,
    color: [f32; 4],
    marks: &mut Marks,
) {
    let (h, l) = (size.y, size.z);
    push_body(mesh, size, floor, color);
    let half = l * CABIN_SHARE * 0.5;

    // The mast, up to the rotor's hub.
    let up = |share: f32| floor + share * h;
    push_box(
        mesh,
        Vec3::new(0.0, (up(0.8) + up(1.0)) * 0.5, 0.0),
        Vec3::new(0.12, up(1.0) - up(0.8), 0.12),
        METAL,
    );

    // The fins, and the small rotor on the left of the tail.
    let tail = l * 0.7;
    let from = mesh.positions.len();
    push_box(
        mesh,
        Vec3::new(0.0, up(0.62), tail),
        Vec3::new(0.06, h * 0.34, l * 0.055),
        color,
    );
    push_box(
        mesh,
        Vec3::new(0.0, up(0.6), l * 0.56),
        Vec3::new(l * 0.13, 0.05, l * 0.045),
        color,
    );
    marks.mark(helicopter_part::FINS, from, mesh);
    let from = mesh.positions.len();
    push_box(
        mesh,
        Vec3::new(-0.13, up(0.6), tail),
        Vec3::new(0.2, 0.06, 0.06),
        METAL,
    );
    push_box(
        mesh,
        Vec3::new(-0.22, up(0.6), tail),
        Vec3::new(0.03, l * 0.14, 0.12),
        BLADE,
    );
    marks.mark(helicopter_part::TAIL_ROTOR, from, mesh);

    // Two skids, turned up in front, on four legs.
    let skid_top = floor + 0.07;
    for side in [-1.0_f32, 1.0] {
        let x = side * half * 1.25;
        let from = mesh.positions.len();
        push_box(
            mesh,
            Vec3::new(x, floor + 0.035, -l * 0.02),
            Vec3::new(0.07, 0.07, l * 0.3),
            METAL,
        );
        push_post(
            mesh,
            Vec3::new(x, skid_top - 0.02, -l * 0.17),
            Vec3::new(x, skid_top + 0.13, -l * 0.2),
            METAL,
        );
        for z in [-l * 0.1, l * 0.06] {
            push_post(
                mesh,
                Vec3::new(x, skid_top - 0.02, z),
                Vec3::new(side * half * 0.5, up(0.19), z),
                METAL,
            );
        }
        let skid = helicopter_part::LEFT_SKID + usize::from(side > 0.0);
        marks.mark(skid, from, mesh);
    }
}

/// The main rotor: two blades and their hub, turning about its origin.
/// `width_m` is from tip to tip.
pub(crate) fn rotor_mesh(width_m: f32) -> MeshData {
    let mut mesh = MeshData::default();
    push_box(&mut mesh, Vec3::ZERO, Vec3::new(0.7, 0.1, 0.16), METAL);
    let chord = width_m * 0.026;
    for side in [-1.0_f32, 1.0] {
        let tip = width_m * 0.03;
        let blade = width_m * 0.5 - tip - 0.3;
        push_box(
            &mut mesh,
            Vec3::new(side * (0.3 + blade * 0.5), 0.0, 0.0),
            Vec3::new(blade, 0.035, chord),
            BLADE,
        );
        push_box(
            &mut mesh,
            Vec3::new(side * (width_m * 0.5 - tip * 0.5), 0.0, 0.0),
            Vec3::new(tip, 0.035, chord),
            TIP,
        );
    }
    mesh
}

/// Where the main rotor turns, from the balance point, for a helicopter of
/// `size` whose skids are `ground_drop` metres below it.
pub(crate) fn hub(size: Vec3, ground_drop: f32) -> Vec3 {
    Vec3::new(0.0, size.y - ground_drop - HUB_BELOW_TOP_M, 0.0)
}
