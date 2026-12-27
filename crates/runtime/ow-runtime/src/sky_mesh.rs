//! The look of what somebody flies with: the wings of a wingsuit, and the canopy of a
//! parachute with its lines.

use crate::body::{Joint, Pose, sleeve_ends};
use crate::car_mesh::{push_face, push_line};
use crate::primitives::shade;
use ow_math::Vec3;
use ow_port_render::MeshData;
use std::f32::consts::PI;

/// How thick the wings of a suit are blown up at the arms and round the legs, as shares of how
/// tall whoever wears it is.
const ARM_WING_SHARE: f32 = 0.026;
const LEG_WING_SHARE: f32 = 0.05;
/// How far past the ankles the wing between the legs reaches to either side, as a share of the
/// same.
const TAIL_OUT_SHARE: f32 = 0.1;
/// The stripe across the wings.
const STRIPE: [f32; 4] = [0.93, 0.93, 0.9, 1.0];

/// Adds a wing between corners that go counter-clockwise seen from behind whoever wears it,
/// thick by twice `out_m` metres in the middle and closed at its edges.
fn push_wing(mesh: &mut MeshData, corners: [Vec3; 4], out_m: f32, color: [f32; 4]) {
    let middle = corners.iter().fold(Vec3::ZERO, |sum, at| sum + *at) * 0.25;
    for (index, from) in corners.iter().enumerate() {
        let to = corners[(index + 1) % 4];
        for way in [1.0, -1.0] {
            let top = middle + Vec3::new(0.0, 0.0, way * out_m);
            let (a, b) = if way > 0.0 { (*from, to) } else { (to, *from) };
            push_face(mesh, [top, a, b, b], color);
        }
    }
}

/// Adds the wings of a suit to somebody `height_m` tall in a pose who stands on `floor`.
pub(crate) fn push_suit(
    mesh: &mut MeshData,
    height_m: f32,
    floor: f32,
    color: [f32; 4],
    pose: &Pose,
) {
    let joint = |joint: Joint| pose.place_of(joint, height_m) + Vec3::new(0.0, floor, 0.0);
    let wings = shade(color, 0.7);
    let hands = sleeve_ends(pose, height_m).map(|at| at + Vec3::new(0.0, floor, 0.0));
    let ankles = [0, 1].map(|side| joint(Joint::Ankle(side)));
    for (side, out) in [(0, -1.0_f32), (1, 1.0)] {
        let (shoulder, hip) = (joint(Joint::Shoulder(side)), joint(Joint::Hip(side)));
        let knee = joint(Joint::Knee(side));
        let far = |at: Vec3, share: f32| at + Vec3::new(out * share * height_m, 0.0, 0.0);
        let hand = hands[side];
        // Over the arm, and from the hand down to the knee.
        let mut wing = [shoulder, hand, far(knee, 0.05), hip];
        let half = |a: Vec3, b: Vec3, share: f32| a + (b - a) * share;
        let mut stripe = [
            half(shoulder, hand, 0.72),
            half(shoulder, hand, 0.86),
            half(hip, far(knee, 0.05), 0.86),
            half(hip, far(knee, 0.05), 0.72),
        ];
        if out > 0.0 {
            wing.reverse();
            stripe.reverse();
        }
        push_wing(mesh, wing, ARM_WING_SHARE * height_m, wings);
        push_wing(mesh, stripe, ARM_WING_SHARE * 1.15 * height_m, STRIPE);
    }
    // Between the legs, round both of them.
    let hips = [0, 1].map(|side| joint(Joint::Hip(side)));
    let out = Vec3::new(TAIL_OUT_SHARE * height_m, 0.0, 0.0);
    let brim = Vec3::new(0.04 * height_m, 0.0, 0.0);
    push_wing(
        mesh,
        [
            hips[1] + brim,
            hips[0] - brim,
            ankles[0] - out,
            ankles[1] + out,
        ],
        LEG_WING_SHARE * height_m,
        wings,
    );
}

/// The colours of the cells of a canopy.
const CELLS: [[f32; 4]; 2] = [[0.95, 0.42, 0.08, 1.0], [0.94, 0.92, 0.86, 1.0]];
const LINES: [f32; 4] = [0.75, 0.74, 0.7, 1.0];
/// How thick a line is drawn, in metres: thicker than it is, to be seen from behind.
const LINE_M: f32 = 0.014;
const INTAKE: [f32; 4] = [0.05, 0.05, 0.06, 1.0];
/// How many cells it has from tip to tip, and how far each reaches to either side of the
/// middle of the circle it is bent along, in radians.
const CELL_COUNT: usize = 9;
const BENT_RAD: f32 = 0.56;
/// Half its span, and how high the middle of its top is above the feet, as shares of how
/// tall whoever hangs under it is.
const HALF_SPAN_SHARE: f32 = 1.5;
const TOP_SHARE: f32 = 3.27;
/// How much each cell bulges in its middle, and how high the shoulders with the ends of the
/// lines are, as shares of the same.
const BULGE_SHARE: f32 = 0.035;
const RISERS_SHARE: (f32, f32) = (0.13, 1.02);
/// The canopy from its front edge to its back: how far behind the middle and how high its top
/// and its underside are above where the lines meet it, as shares of the same.
const PROFILE: [(f32, f32, f32); 6] = [
    (-0.62, 0.085, 0.0),
    (-0.5, 0.135, -0.005),
    (-0.25, 0.155, 0.0),
    (0.1, 0.125, 0.005),
    (0.4, 0.07, 0.01),
    (0.66, 0.02, 0.012),
];

/// Adds the canopy of a parachute over somebody `height_m` tall who stands on `floor`, facing
/// -Z, and the lines they hang by.
pub(crate) fn push_canopy(mesh: &mut MeshData, height_m: f32, floor: f32) {
    let bend = HALF_SPAN_SHARE / BENT_RAD.sin();
    let thick = PROFILE.iter().map(|at| at.1).fold(0.0, f32::max);
    let middle = TOP_SHARE - BULGE_SHARE - thick - bend;
    // A place on it: how far round, how far back and how far out from where the lines are.
    let at = |round_rad: f32, back: f32, out: f32| {
        let far = bend + out;
        Vec3::new(
            round_rad.sin() * far * height_m,
            floor + (middle + round_rad.cos() * far) * height_m,
            back * height_m,
        )
    };
    let step = 2.0 * BENT_RAD / CELL_COUNT as f32;
    for cell in 0..CELL_COUNT {
        let color = CELLS[cell % CELLS.len()];
        let from = cell as f32 * step - BENT_RAD;
        // Each cell in two halves, which bulge where they meet.
        for half in 0..2 {
            let ends = [half, half + 1].map(|side| from + side as f32 * step * 0.5);
            let bulge = [half, half + 1].map(|side| (side as f32 * PI * 0.5).sin() * BULGE_SHARE);
            for (index, pair) in PROFILE.windows(2).enumerate() {
                let [(front, top, under), (back, top_next, under_next)] = [pair[0], pair[1]];
                let high = |side: usize, z: f32, up: f32| at(ends[side], z, up + bulge[side]);
                push_face(
                    mesh,
                    [
                        high(0, back, top_next),
                        high(1, back, top_next),
                        high(1, front, top),
                        high(0, front, top),
                    ],
                    color,
                );
                push_face(
                    mesh,
                    [
                        at(ends[0], front, under),
                        at(ends[1], front, under),
                        at(ends[1], back, under_next),
                        at(ends[0], back, under_next),
                    ],
                    shade(color, 0.75),
                );
                let last = index + 2 == PROFILE.len();
                if index == 0 {
                    // The mouth the air comes in by.
                    let mouth = [
                        high(0, front, top),
                        high(1, front, top),
                        at(ends[1], front, under),
                        at(ends[0], front, under),
                    ];
                    push_face(mesh, mouth, INTAKE);
                }
                if last {
                    let seam = [
                        at(ends[0], back, under_next),
                        at(ends[1], back, under_next),
                        high(1, back, top_next),
                        high(0, back, top_next),
                    ];
                    push_face(mesh, seam, color);
                }
            }
        }
    }
    // The ribs that close the two tips.
    for (round_rad, color) in [(-BENT_RAD, CELLS[0]), (BENT_RAD, CELLS[0])] {
        for pair in PROFILE.windows(2) {
            let [(front, top, under), (back, top_next, under_next)] = [pair[0], pair[1]];
            let mut rib = [
                at(round_rad, front, under),
                at(round_rad, back, under_next),
                at(round_rad, back, top_next),
                at(round_rad, front, top),
            ];
            if round_rad > 0.0 {
                rib.reverse();
            }
            push_face(mesh, rib, shade(color, 0.85));
        }
    }
    // The lines from every other rib to the risers over the shoulders.
    for rib in (0..=CELL_COUNT).step_by(3) {
        let round_rad = rib as f32 * step - BENT_RAD;
        let side = if round_rad < 0.0 { -1.0 } else { 1.0 };
        let riser = Vec3::new(
            side * RISERS_SHARE.0 * height_m,
            floor + RISERS_SHARE.1 * height_m,
            0.0,
        );
        for (back, _, under) in [PROFILE[1], PROFILE[4]] {
            let end = at(round_rad, back, under);
            push_line(mesh, LINE_M, (riser, end), LINES);
        }
    }
}
