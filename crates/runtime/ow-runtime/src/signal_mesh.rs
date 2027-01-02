//! How a traffic light is drawn: a steel pole beside the road, an arm that reaches over the
//! lanes, and two heads of three lenses, one at the end of the arm and one on the pole. Where
//! there is a lane for turning left the arm reaches as far as that, with a head of two arrows
//! over it. Two
//! small heads show people on foot a walking figure or a raised hand: one those who cross the
//! road it stands on, and one those who cross the road beside it.
//!
//! It faces -Z, toward the drivers, so the lanes they come on are to its +X.

use crate::car_mesh::push_line;
use crate::play::lamps::Shows;
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_traffic::Lamp;
use std::f32::consts::TAU;

/// Galvanised steel, the heads and the plates behind them, and the box with the button for
/// people on foot, as linear red, green, blue and alpha.
const STEEL: [f32; 4] = [0.3, 0.32, 0.32, 1.0];
const HOUSING: [f32; 4] = [0.018, 0.02, 0.018, 1.0];
const PLATE: [f32; 4] = [0.028, 0.03, 0.028, 1.0];
const BUTTON_BOX: [f32; 4] = [0.75, 0.5, 0.03, 1.0];
/// The lenses from the top: red, yellow and green, lit.
const LENSES: [[f32; 4]; 3] = [
    [1.0, 0.06, 0.03, 1.0],
    [1.0, 0.6, 0.03, 1.0],
    [0.05, 1.0, 0.4, 1.0],
];
/// How bright a lens is that is not lit, as a share of one that is.
const UNLIT: f32 = 0.07;
/// The radius of the pole at its foot and at its top, and how thick the arm is, in metres.
const POLE_M: (f32, f32) = (0.12, 0.08);
const ARM_THICK_M: f32 = 0.11;
/// The side and the height of the plate the pole stands on, in metres.
const FOOT_M: (f32, f32) = (0.42, 0.07);
/// How far the arm reaches over the road and how much it rises, and how far under the top of
/// the pole it begins, in metres.
const ARM_M: (f32, f32) = (4.3, 0.25);
const ARM_UNDER_TOP_M: f32 = 0.35;
/// The same where it reaches over a lane for turning left, and how far from the end of it the
/// head over the lanes beside that is then, in metres.
const LONG_ARM_M: (f32, f32) = (6.35, 0.3);
const BESIDE_LEFT_M: f32 = 3.4;
/// The heights of the arrows of the head for turning left from the middle of the lenses of the
/// others, which are yellow and green, and its height, in metres.
const ARROW_HEAD_M: f32 = 0.7;
/// An arrow to the left as a driver sees it: lines and how thick each is, as shares of the
/// radius of a lens to the right and up from its middle.
const ARROW_BARS: [Bar; 3] = [
    ([0.72, 0.0], [-0.55, 0.0], 0.26),
    ([-0.72, -0.08], [-0.06, 0.58], 0.26),
    ([-0.72, 0.08], [-0.06, -0.58], 0.26),
];
/// The middle of the head on the arm, as metres from the end of the arm; and the height of the
/// middle of the one on the pole.
const FROM_END_M: f32 = 0.35;
const LOW_HEAD_M: f32 = 3.0;
/// The width, height and depth of a head, and how far the plate behind it goes past it, in
/// metres.
const HEAD_M: Vec3 = Vec3::new(0.34, 1.02, 0.2);
const PLATE_PAST_M: f32 = 0.11;
/// The radius of a lens, and how far its hood stands out over it, in metres.
const LENS_M: f32 = 0.125;
const HOOD_M: f32 = 0.2;
/// The number of sides of the pole, of a lens and of a hood.
const POLE_SIDES: usize = 8;
const LENS_SIDES: usize = 14;
const HOOD_SIDES: usize = 6;
/// How far before a lens the light of it is drawn, in metres.
const LIT_BEFORE_M: f32 = 0.006;
/// The height of the button for people on foot, and the width, height and depth of its box, in
/// metres.
const BUTTON_M: f32 = 1.05;
const BUTTON_BOX_M: Vec3 = Vec3::new(0.13, 0.26, 0.09);

/// The height of the middle of a head for people on foot, its width, height and depth, and how
/// far its middle is from that of the pole, in metres.
const WALK_HEAD_M: f32 = 2.5;
const WALK_BOX_M: Vec3 = Vec3::new(0.4, 0.42, 0.14);
const WALK_OUT_M: f32 = 0.24;
/// The walking figure and the raised hand, lit, as linear red, green, blue and alpha.
const WALKER: [f32; 4] = [0.95, 1.0, 1.0, 1.0];
const HAND: [f32; 4] = [1.0, 0.3, 0.02, 1.0];
/// A thick line of a sign: from, to and how thick, as shares of half the sign's height to its
/// right and up from its middle.
type Bar = ([f32; 2], [f32; 2], f32);
/// The walking figure: the head, the body, two arms and two legs.
const WALKER_BARS: [Bar; 8] = [
    ([0.05, 0.78], [0.05, 0.56], 0.22),
    ([0.02, 0.44], [-0.02, -0.12], 0.24),
    ([0.04, 0.4], [0.3, 0.12], 0.11),
    ([0.3, 0.12], [0.5, 0.16], 0.1),
    ([0.0, 0.4], [-0.32, 0.02], 0.11),
    ([0.0, -0.08], [0.3, -0.78], 0.15),
    ([-0.04, -0.08], [-0.14, -0.44], 0.15),
    ([-0.14, -0.44], [-0.44, -0.74], 0.14),
];
/// The raised hand: the palm, four fingers and the thumb.
const HAND_BARS: [Bar; 6] = [
    ([0.0, 0.0], [0.0, -0.72], 0.6),
    ([-0.23, 0.0], [-0.25, 0.48], 0.13),
    ([-0.08, 0.0], [-0.08, 0.72], 0.13),
    ([0.08, 0.0], [0.08, 0.76], 0.13),
    ([0.23, 0.0], [0.24, 0.58], 0.13),
    ([-0.24, -0.5], [-0.54, -0.02], 0.14),
];

/// Where the middle of each head for people on foot is, over a floor, and the way it faces:
/// across the road the light stands on, and the way that road's cars go.
fn walk_heads(floor: f32) -> [(Vec3, Vec3); 2] {
    [Vec3::X, Vec3::Z].map(|faces| (faces * WALK_OUT_M + Vec3::Y * (floor + WALK_HEAD_M), faces))
}

/// Whether each of the two heads shows the walking figure.
fn walks(shows: Shows) -> [bool; 2] {
    [Lamp::Red, Lamp::Green].map(|lamp| shows.walk && shows.lamp == Some(lamp))
}

/// Adds the figure or the hand of a head, `before_m` metres in front of it.
fn push_sign(mesh: &mut MeshData, (middle, faces): (Vec3, Vec3), walk: bool, before_m: f32) {
    let right = Vec3::Y.cross(faces);
    let half_m = WALK_BOX_M.y * 0.5;
    let face = middle + faces * (WALK_BOX_M.z * 0.5 + before_m);
    let (bars, color) = if walk {
        (&WALKER_BARS[..], WALKER)
    } else {
        (&HAND_BARS[..], HAND)
    };
    push_bars(mesh, (face, right, faces), half_m, bars, color);
}

/// Adds thick lines about a middle that are seen from one way, `faces`, where `right` is to the
/// right, with a length of so many metres for 1.
fn push_bars(
    mesh: &mut MeshData,
    (middle, right, faces): (Vec3, Vec3, Vec3),
    one_m: f32,
    bars: &[Bar],
    color: [f32; 4],
) {
    let place = |across: f32, up: f32| middle + (right * across + Vec3::Y * up) * one_m;
    for &([ax, ay], [bx, by], thick) in bars {
        let long = (bx - ax).hypot(by - ay).max(1e-6);
        let side = [
            -(by - ay) / long * thick * 0.5,
            (bx - ax) / long * thick * 0.5,
        ];
        let [p, q, r, s] = [
            place(ax - side[0], ay - side[1]),
            place(bx - side[0], by - side[1]),
            place(bx + side[0], by + side[1]),
            place(ax + side[0], ay + side[1]),
        ]
        .map(|at| corner(mesh, at, faces, color));
        mesh.indices.extend([p, q, r, p, r, s]);
    }
}

/// Which lens shows a lamp, counted from the top.
fn lens_of(lamp: Lamp) -> usize {
    match lamp {
        Lamp::Red => 0,
        Lamp::Yellow => 1,
        Lamp::Green => 2,
    }
}

/// How far the arm of a light reaches and how much it rises, in metres.
fn arm_m(shows: Shows) -> (f32, f32) {
    if shows.arrow.is_some() {
        LONG_ARM_M
    } else {
        ARM_M
    }
}

/// Where the middle of a head is that hangs on the arm so far from its end, in metres, over a
/// floor, for a pole of a height.
fn on_arm(high_m: f32, floor: f32, arm_m: (f32, f32), from_end_m: f32) -> Vec3 {
    let arm_y = floor + high_m - ARM_UNDER_TOP_M + arm_m.1;
    Vec3::new(
        arm_m.0 - from_end_m,
        arm_y - 0.1,
        -ARM_THICK_M - HEAD_M.z * 0.5,
    )
}

/// Where the middles of the two heads are, over a floor, for a pole of a height.
fn heads(high_m: f32, floor: f32, shows: Shows) -> [Vec3; 2] {
    let from_end_m = if shows.arrow.is_some() {
        BESIDE_LEFT_M
    } else {
        FROM_END_M
    };
    [
        on_arm(high_m, floor, arm_m(shows), from_end_m),
        Vec3::new(0.0, floor + LOW_HEAD_M, -POLE_M.0 - HEAD_M.z * 0.5),
    ]
}

/// Where the middles of the yellow and the green arrow of the head for turning left are, over a
/// floor, for a pole of a height, and the middle of that head.
fn arrows(high_m: f32, floor: f32) -> (Vec3, [Vec3; 2]) {
    let head = on_arm(high_m, floor, LONG_ARM_M, FROM_END_M);
    let at = [0.25, -0.25]
        .map(|share: f32| head + Vec3::new(0.0, ARROW_HEAD_M * share, -HEAD_M.z * 0.5 - 0.004));
    (head, at)
}

/// Adds an arrow to the left, as the drivers see it.
fn push_arrow(mesh: &mut MeshData, middle: Vec3, color: [f32; 4]) {
    // To their right is this way.
    push_bars(
        mesh,
        (middle, -Vec3::X, -Vec3::Z),
        LENS_M,
        &ARROW_BARS,
        color,
    );
}

/// The middle of a lens of a head, counted from the top.
fn lens_at(head: Vec3, index: usize) -> Vec3 {
    let third = HEAD_M.y / 3.0;
    head + Vec3::new(0.0, third * (1.0 - index as f32), -HEAD_M.z * 0.5 - 0.004)
}

fn corner(mesh: &mut MeshData, at: Vec3, normal: Vec3, color: [f32; 4]) -> u32 {
    mesh.positions.push(at.to_array());
    mesh.normals.push(normal.to_array());
    mesh.colors.push(color);
    mesh.positions.len() as u32 - 1
}

/// Adds a round lens that faces -Z.
fn push_lens(mesh: &mut MeshData, middle: Vec3, color: [f32; 4]) {
    let hub = corner(mesh, middle, -Vec3::Z, color);
    let rim: Vec<u32> = (0..LENS_SIDES)
        .map(|side| {
            let around = TAU * side as f32 / LENS_SIDES as f32;
            let at = middle + Vec3::new(around.cos(), around.sin(), 0.0) * LENS_M;
            corner(mesh, at, -Vec3::Z, color)
        })
        .collect();
    for (side, &a) in rim.iter().enumerate() {
        let b = rim[(side + 1) % LENS_SIDES];
        // Anticlockwise as the drivers see it, who look the other way.
        mesh.indices.extend([hub, b, a]);
    }
}

/// Adds the hood over a lens: the upper part of a tube, seen from both sides.
fn push_hood(mesh: &mut MeshData, middle: Vec3) {
    let radius = LENS_M * 1.12;
    for side in 0..HOOD_SIDES {
        let at = |step: usize| {
            let around = -0.35 + (std::f32::consts::PI + 0.7) * step as f32 / HOOD_SIDES as f32;
            Vec3::new(around.cos(), around.sin(), 0.0)
        };
        let (a, b) = (at(side), at(side + 1));
        // Shorter at its two sides than on top.
        let out = |way: Vec3| -Vec3::Z * HOOD_M * (0.45 + 0.55 * way.y.max(0.0));
        let quad = [
            middle + a * radius,
            middle + b * radius,
            middle + b * radius + out(b),
            middle + a * radius + out(a),
        ];
        for sign in [1.0_f32, -1.0] {
            let normal = (a + b).normalize_or(Vec3::Y) * sign;
            let [p, q, r, s] = quad.map(|at| corner(mesh, at, normal, HOUSING));
            if sign > 0.0 {
                mesh.indices.extend([p, r, q, p, s, r]);
            } else {
                mesh.indices.extend([p, q, r, p, r, s]);
            }
        }
    }
}

/// Adds the pole, round and thinner toward its top.
fn push_pole(mesh: &mut MeshData, high_m: f32, floor: f32) {
    let ring = |mesh: &mut MeshData, up: f32, radius: f32| -> Vec<u32> {
        (0..=POLE_SIDES)
            .map(|side| {
                let around = TAU * side as f32 / POLE_SIDES as f32;
                let out = Vec3::new(around.cos(), 0.0, around.sin());
                corner(mesh, out * radius + Vec3::Y * (floor + up), out, STEEL)
            })
            .collect()
    };
    let (low, high) = (ring(mesh, 0.0, POLE_M.0), ring(mesh, high_m, POLE_M.1));
    for (low, high) in low.windows(2).zip(high.windows(2)) {
        if let (&[a, b], &[c, d]) = (low, high) {
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    let lid = Vec3::new(0.0, floor + high_m, 0.0);
    push_box(mesh, lid, Vec3::splat(POLE_M.1 * 1.5), STEEL);
    push_box(
        mesh,
        Vec3::new(0.0, floor + FOOT_M.1 * 0.5, 0.0),
        Vec3::new(FOOT_M.0, FOOT_M.1, FOOT_M.0),
        STEEL,
    );
}

/// Adds a traffic light `high_m` metres high that stands on `floor`, with what it shows alight.
pub(crate) fn push_signal(mesh: &mut MeshData, high_m: f32, floor: f32, shows: Shows) {
    let lit = shows.lamp.map(lens_of);
    push_pole(mesh, high_m, floor);
    let from = Vec3::new(0.0, floor + high_m - ARM_UNDER_TOP_M, 0.0);
    let arm_m = arm_m(shows);
    let to = from + Vec3::new(arm_m.0, arm_m.1, 0.0);
    push_line(mesh, ARM_THICK_M, (from, to), STEEL);
    push_box(
        mesh,
        Vec3::new(0.0, floor + BUTTON_M, -POLE_M.0 - BUTTON_BOX_M.z * 0.4),
        BUTTON_BOX_M,
        BUTTON_BOX,
    );
    push_box(
        mesh,
        Vec3::new(0.0, floor + BUTTON_M, -POLE_M.0 - BUTTON_BOX_M.z * 0.95),
        Vec3::new(0.05, 0.05, 0.02),
        STEEL,
    );
    for (head, walk) in walk_heads(floor).into_iter().zip(walks(shows)) {
        let (middle, faces) = head;
        let size = if faces.x > 0.5 {
            Vec3::new(WALK_BOX_M.z, WALK_BOX_M.y, WALK_BOX_M.x)
        } else {
            WALK_BOX_M
        };
        push_box(mesh, middle, size, HOUSING);
        if lit.is_some() {
            push_sign(mesh, head, walk, LIT_BEFORE_M);
        }
    }
    for head in heads(high_m, floor, shows) {
        push_housing(mesh, head, HEAD_M);
        for (index, lens) in LENSES.iter().enumerate() {
            let at = lens_at(head, index);
            push_lens(mesh, at, dimmed(*lens, Some(index) == lit));
            push_hood(mesh, at);
        }
    }
    if let Some(arrow) = shows.arrow {
        let (head, at) = arrows(high_m, floor);
        push_housing(mesh, head, Vec3::new(HEAD_M.x, ARROW_HEAD_M, HEAD_M.z));
        for (at, lamp) in at.into_iter().zip([Lamp::Yellow, Lamp::Green]) {
            let color = dimmed(LENSES[lens_of(lamp)], arrow == lamp);
            push_arrow(mesh, at, color);
            push_hood(mesh, at);
        }
    }
}

/// The colour of a lens that is lit, or is not.
fn dimmed([r, g, b, a]: [f32; 4], is_lit: bool) -> [f32; 4] {
    let bright = if is_lit { 1.0 } else { UNLIT };
    [r * bright, g * bright, b * bright, a]
}

/// Adds the box of a head of a size, in metres, with the plate behind it.
fn push_housing(mesh: &mut MeshData, head: Vec3, size_m: Vec3) {
    let past = Vec3::new(PLATE_PAST_M, PLATE_PAST_M, 0.0) * 2.0;
    push_box(
        mesh,
        head + Vec3::Z * size_m.z * 0.3,
        Vec3::new(size_m.x, size_m.y, 0.02) + past,
        PLATE,
    );
    push_box(mesh, head, size_m, HOUSING);
}

/// The light of what is lit alone, to be drawn over it, for a traffic light `high_m` metres
/// high that stands on `floor`.
pub(crate) fn signal_light_mesh(high_m: f32, floor: f32, shows: Shows) -> MeshData {
    let mut mesh = MeshData::default();
    let Some(lit) = shows.lamp.map(lens_of) else {
        return mesh;
    };
    for (head, walk) in walk_heads(floor).into_iter().zip(walks(shows)) {
        push_sign(&mut mesh, head, walk, LIT_BEFORE_M * 2.0);
    }
    let color = LENSES.get(lit).copied().unwrap_or(LENSES[0]);
    for head in heads(high_m, floor, shows) {
        let at = lens_at(head, lit) - Vec3::Z * LIT_BEFORE_M;
        push_lens(&mut mesh, at, color);
    }
    let (_, [yellow, green]) = arrows(high_m, floor);
    let lit_arrow = match shows.arrow {
        Some(lamp @ Lamp::Yellow) => Some((yellow, lamp)),
        Some(lamp @ Lamp::Green) => Some((green, lamp)),
        _ => None,
    };
    if let Some((at, lamp)) = lit_arrow {
        push_arrow(
            &mut mesh,
            at - Vec3::Z * LIT_BEFORE_M,
            LENSES[lens_of(lamp)],
        );
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_traffic_light_reaches_over_the_lanes_high_enough_for_a_bus() {
        let mut mesh = MeshData::default();
        push_signal(&mut mesh, 5.6, -2.8, Shows::new(Some(Lamp::Red), true));
        mesh.validate().unwrap();
        let over_road = |at: &&[f32; 3]| at[0] > 0.5;
        let lowest = mesh.positions.iter().filter(over_road).map(|at| at[1]);
        assert!(lowest.fold(f32::MAX, f32::min) + 2.8 > 4.4);
        let farthest = mesh.positions.iter().map(|at| at[0]).fold(0.0, f32::max);
        assert!((3.8..5.0).contains(&farthest), "{farthest}");
        assert!(mesh.indices.len() / 3 < 900, "{}", mesh.indices.len() / 3);
    }

    #[test]
    fn an_arrow_is_over_the_lane_for_turning_left_and_lit_when_it_says_so() {
        let shows = |arrow| Shows::new(Some(Lamp::Red), false).with_arrow(arrow);
        let lit = |arrow| signal_light_mesh(5.6, 0.0, shows(arrow));
        let dark = lit(Some(Lamp::Red));
        for lamp in [Lamp::Yellow, Lamp::Green] {
            let light = lit(Some(lamp));
            light.validate().unwrap();
            let arrow = &light.positions[dark.positions.len()..];
            assert_eq!(arrow.len(), ARROW_BARS.len() * 4);
            // The light stands at the right edge of a street 9 to 10.5 m wide.
            assert!(
                arrow.iter().all(|at| (5.0..6.3).contains(&at[0])),
                "{arrow:?}"
            );
            // Its tip is to the left of the drivers, who look the other way.
            let middle = arrow.iter().map(|at| at[0]).sum::<f32>() / arrow.len() as f32;
            let farthest = arrow.iter().map(|at| at[0]).fold(0.0, f32::max);
            let nearest = arrow.iter().map(|at| at[0]).fold(f32::MAX, f32::min);
            assert!(farthest - middle < middle - nearest, "{arrow:?}");
            let normals = &light.normals[dark.normals.len()..];
            assert!(normals.iter().all(|normal| normal[2] < -0.9));
        }
        let mut mesh = MeshData::default();
        push_signal(&mut mesh, 5.6, 0.0, shows(Some(Lamp::Green)));
        mesh.validate().unwrap();
    }

    #[test]
    fn faces_look_the_way_their_light_says() {
        let mut mesh = MeshData::default();
        push_signal(&mut mesh, 5.6, 0.0, Shows::default());
        for lamp in [Lamp::Red, Lamp::Yellow, Lamp::Green] {
            let light = signal_light_mesh(5.6, 0.0, Shows::new(Some(lamp), true));
            light.validate().unwrap();
            // The lenses face the drivers, and the signs the people on foot.
            let facing = |way: Vec3| {
                let faces = |normal: &&[f32; 3]| Vec3::from_array(**normal).dot(way) > 0.9;
                light.normals.iter().filter(faces).count()
            };
            let (figure, hand) = (WALKER_BARS.len() * 4, HAND_BARS.len() * 4);
            let count = |walks: bool| if walks { figure } else { hand };
            assert_eq!(facing(-Vec3::Z), 2 * (LENS_SIDES + 1));
            assert_eq!(facing(Vec3::X), count(lamp == Lamp::Red));
            assert_eq!(facing(Vec3::Z), count(lamp == Lamp::Green));
            let from = mesh.positions.len() as u32;
            mesh.positions.extend(&light.positions);
            mesh.normals.extend(&light.normals);
            mesh.colors.extend(&light.colors);
            mesh.indices.extend(light.indices.iter().map(|i| i + from));
        }
        for face in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[face[i] as usize]));
            let normal = Vec3::from_array(mesh.normals[face[0] as usize]);
            assert!((b - a).cross(c - a).dot(normal) >= 0.0, "{a:?} {b:?} {c:?}");
        }
    }
}
