//! Heads: faces that differ in their features and their age, the hair on them, and what is
//! worn there. All of it stands on the neck, for somebody 1.8 m tall, in metres.

use super::form::{Place, Ring, eased, push_form, push_form_of, shade, smooth};
use super::hair::{push_other_hair, push_past_jaw};
use super::headwear::{push_other_glasses, push_other_hat};
use super::mesh::{WHITE, push_blob, push_blob_of};
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::{Age, Beard, Feature, Frame, Glasses, Guise, Hair, Hat};
use std::f32::consts::PI;

/// The middle of the skull and half its size, from the neck, in metres.
pub(super) const SKULL: Vec3 = Vec3::new(0.0, 0.18, 0.0);
pub(super) const SKULL_M: Vec3 = Vec3::new(0.075, 0.105, 0.096);
/// How much the hair stands out from the skull, and lies under the skin where
/// the face is.
pub(super) const HAIR_OUT: f32 = 1.09;
pub(super) const HAIR_UNDER: f32 = 0.9;
/// How much a helmet stands out from the skull.
const HELMET_OUT: f32 = 1.3;
/// How fine hair is made, and a head and what is worn close round it.
pub(super) const HAIR_FINE: (usize, usize) = (88, 24);
const TRESSES_FINE: (usize, usize) = (60, 5);
const HEAD_SIDES: usize = 16;
const HEAD_LAYERS: usize = 12;

/// What a white of an eye, a pupil and lips are, and the skin of lids, brows and ears as a share
/// of that round them.
const EYE_WHITE: [f32; 4] = [0.68, 0.66, 0.63, 1.0];
const PUPIL: [f32; 4] = [0.008, 0.007, 0.007, 1.0];
const LID: [f32; 4] = [0.93, 0.88, 0.86, 1.0];
const IN_EAR: [f32; 4] = [0.75, 0.66, 0.63, 1.0];
const BROW: [f32; 4] = [0.3, 0.26, 0.24, 1.0];
const LIPS: [f32; 4] = [0.8, 0.55, 0.52, 1.0];
const IN_MOUTH: [f32; 4] = [0.09, 0.015, 0.015, 1.0];
/// The glass and the frame of dark glasses, and the frame of clear ones.
pub(super) const SHADE: [f32; 4] = [0.012, 0.012, 0.016, 1.0];
pub(super) const RIM: [f32; 4] = [0.03, 0.025, 0.022, 1.0];

/// The skull and the jaw from the crown to the chin, as the rings of a tube: height, how far
/// behind the neck, half the width and half the depth, in metres.
const FACE: [Ring; 13] = [
    (0.283, 0.0, 0.012, 0.014),
    (0.272, 0.0, 0.037, 0.047),
    (0.25, 0.0, 0.056, 0.071),
    (0.222, 0.0, 0.069, 0.088),
    (0.19, 0.0, 0.074, 0.095),
    (0.16, -0.001, 0.073, 0.093),
    (0.135, -0.004, 0.067, 0.088),
    (0.1235, -0.0068, 0.0632, 0.0842),
    (0.1135, -0.0098, 0.0595, 0.0805),
    (0.1035, -0.0145, 0.0555, 0.0735),
    (0.09, -0.022, 0.049, 0.063),
    (0.073, -0.035, 0.034, 0.043),
    (0.064, -0.041, 0.016, 0.02),
];
/// The neck in the same way. It widens into the shoulders, no farther than a shirt hides.
const NECK: [Ring; 7] = [
    (0.13, 0.0, 0.05, 0.055),
    (0.08, 0.003, 0.0505, 0.054),
    (0.035, 0.007, 0.0525, 0.055),
    (0.005, 0.01, 0.058, 0.0575),
    (-0.016, 0.012, 0.066, 0.0605),
    (-0.032, 0.013, 0.074, 0.06),
    (-0.046, 0.013, 0.078, 0.055),
];
/// How many corners its rings have, and how many rings from each to the next.
const NECK_FINE: (usize, usize) = (28, 3);
/// From which height to which the cords of a neck come together, how far they stand out, how deep
/// the hollow between them is, and how far a throat stands out, in metres.
const CORDS_M: (f32, f32) = (0.08, -0.03);
const CORD_M: f32 = 0.0045;
const HOLLOW_M: f32 = 0.007;
const APPLE_M: f32 = 0.0045;
/// Where the middle of the mouth is, from the neck.
pub(super) const MOUTH: Vec3 = Vec3::new(0.0, 0.1135, -0.0925);
/// How many corners the rings of a head have, and how many rings from each to the next.
const FACE_FINE: (usize, usize) = (44, 4);
/// How much closer together the corners are in the middle of the face, as a share.
const FACE_CLOSER: f32 = 0.35;
/// The eyes: how far out from the middle, and how high, in metres.
pub(super) const EYES_M: (f32, f32) = (0.031, 0.177);
/// How big the ball of an eye is, from its middle, in metres.
const EYE_M: f32 = 0.0128;
/// How fine its lids are, and how bright their lashes are, as a share of the skin.
const LID_FINE: (usize, usize) = (24, 24);
const LASHES: f32 = 0.25;

/// Which face somebody has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Face {
    number: u8,
    frame: Frame,
    age: Age,
}

impl Face {
    /// The face of a guise.
    pub(super) fn of(guise: &Guise) -> Self {
        Self {
            number: guise.kind(Feature::Face),
            frame: guise.frame(),
            age: guise.age(),
        }
    }

    /// A usual face on the same frame, for somebody whose own cannot be made out.
    pub(super) fn of_anybody(self) -> Self {
        Self {
            number: 0,
            age: Age::Young,
            ..self
        }
    }
}

/// What the features of a face are, each as a share of the usual.
#[derive(Debug, Clone, Copy)]
struct Features {
    /// How wide the jaw is, and how far the chin and the cheeks stand out.
    jaw: f32,
    chin: f32,
    cheeks: f32,
    /// How long, how wide and how far out the nose is.
    nose: (f32, f32, f32),
    /// How full the lips are, and how wide the mouth is.
    lips: f32,
    mouth: f32,
    /// How heavy the ridge over the eyes and the brows are, and how much higher the brows are,
    /// in metres.
    ridge: f32,
    brows: f32,
    brows_up_m: f32,
    /// How deep the lines of age are, from 0 to 1.
    lines: f32,
}

/// The faces there are, before what the frame and the age make of them.
const FACES: [Features; 6] = {
    const USUAL: Features = Features {
        jaw: 1.0,
        chin: 1.0,
        cheeks: 1.0,
        nose: (1.0, 1.0, 1.0),
        lips: 1.0,
        mouth: 1.0,
        ridge: 1.0,
        brows: 1.0,
        brows_up_m: 0.0,
        lines: 0.0,
    };
    [
        USUAL,
        // Narrow, with a long nose.
        Features {
            jaw: 0.9,
            chin: 1.3,
            cheeks: 1.4,
            nose: (1.08, 0.85, 1.25),
            lips: 0.75,
            brows_up_m: 0.001,
            ..USUAL
        },
        // Round, with a small one.
        Features {
            jaw: 1.09,
            chin: 0.6,
            cheeks: 1.9,
            nose: (0.9, 1.1, 0.75),
            lips: 1.1,
            mouth: 0.9,
            ridge: 0.6,
            brows_up_m: 0.002,
            ..USUAL
        },
        // Broad, with full lips and a wide nose.
        Features {
            jaw: 1.05,
            cheeks: 1.5,
            nose: (0.96, 1.4, 0.9),
            lips: 1.6,
            mouth: 1.12,
            ..USUAL
        },
        // Square, with heavy brows.
        Features {
            jaw: 1.1,
            chin: 1.7,
            cheeks: 0.7,
            nose: (1.04, 1.1, 1.15),
            lips: 0.85,
            mouth: 1.08,
            ridge: 1.6,
            brows: 1.3,
            ..USUAL
        },
        // Fine and pointed.
        Features {
            jaw: 0.94,
            chin: 1.1,
            cheeks: 1.7,
            nose: (0.94, 0.9, 0.95),
            lips: 1.3,
            mouth: 0.95,
            ridge: 0.7,
            brows: 0.85,
            brows_up_m: 0.002,
            ..USUAL
        },
    ]
};

impl Features {
    fn of(face: Face) -> Self {
        let own = FACES
            .get(usize::from(face.number))
            .copied()
            .unwrap_or(FACES[0]);
        let own = match face.frame {
            Frame::Broad => Self {
                chin: own.chin * 1.15,
                ridge: own.ridge * 1.15,
                brows: own.brows * 1.15,
                ..own
            },
            Frame::Curved => Self {
                jaw: own.jaw * 0.94,
                chin: own.chin * 0.75,
                nose: (own.nose.0 * 0.98, own.nose.1 * 0.92, own.nose.2 * 0.85),
                lips: own.lips * 1.25,
                ridge: own.ridge * 0.35,
                brows: own.brows * 0.68,
                brows_up_m: own.brows_up_m + 0.0015,
                ..own
            },
        };
        let lines = match face.age {
            Age::Young => 0.0,
            Age::Middle => 0.4,
            Age::Old => 1.0,
        };
        Self {
            lines,
            lips: own.lips * (1.0 - 0.25 * lines),
            nose: (
                own.nose.0,
                own.nose.1 * (1.0 + 0.08 * lines),
                own.nose.2 * (1.0 + 0.08 * lines),
            ),
            ..own
        }
    }
}

/// A hill as high as one in its middle that falls off by so much across and up, all in metres.
fn hill(at: (f32, f32), middle: (f32, f32), falls: (f32, f32)) -> f32 {
    let (across, up) = ((at.0 - middle.0) / falls.0, (at.1 - middle.1) / falls.1);
    (-across * across - up * up).exp()
}

/// A line from one place to another that falls off by so much to its sides, all in metres.
fn furrow(at: (f32, f32), from: (f32, f32), to: (f32, f32), falls_m: f32) -> f32 {
    let way = (to.0 - from.0, to.1 - from.1);
    let long = way.0 * way.0 + way.1 * way.1;
    let along = (((at.0 - from.0) * way.0 + (at.1 - from.1) * way.1) / long).clamp(0.0, 1.0);
    let near = (from.0 + way.0 * along, from.1 + way.1 * along);
    let off = (at.0 - near.0).hypot(at.1 - near.1) / falls_m;
    (-off * off).exp()
}

/// How far the features stand out at a place on the front of the face, in metres, how red it is
/// there, from 0 to 1, and how bright.
fn features(right_m: f32, up_m: f32, own: &Features) -> (f32, f32, f32) {
    // Both halves are alike.
    let at = (right_m.abs(), up_m);
    let (long, wide, out) = own.nose;
    // The tip is so far down.
    let tip_m = 0.194 - 0.054 * long;
    let down = ((0.194 - up_m) / (0.194 - tip_m)).clamp(0.0, 1.0);
    let ends = eased((up_m - tip_m + 0.005) / 0.008) * eased((0.204 - up_m) / 0.012);
    let bridge = hill(
        (at.0, 0.0),
        (0.0, 0.0),
        ((0.0065 + 0.0035 * down) * wide, 1.0),
    );
    let nose = (0.004 + 0.0155 * down) * bridge * ends * out;
    let wings = 0.007 * hill(at, (0.0105 * wide, tip_m + 0.0045), (0.0055 * wide, 0.006));
    let socket = -0.006 * hill(at, EYES_M, (0.017, 0.011));
    let over_eyes = 0.0035 * hill(at, (0.028, 0.197), (0.02, 0.007)) * own.ridge;
    let cheek = 0.003 * hill(at, (0.042, 0.148), (0.017, 0.016)) * own.cheeks;
    let across = 1.0 - eased((at.0 - 0.008 * own.mouth) / (0.017 * own.mouth));
    // The corners of the mouth are a little higher.
    let mouth_up_m = up_m - 5.0 * at.0 * at.0;
    let full = own.lips.sqrt();
    let upper = hill((0.0, mouth_up_m), (0.0, 0.1185), (1.0, 0.0036 * full)) * across;
    let lower = hill((0.0, mouth_up_m), (0.0, 0.1085), (1.0, 0.0042 * full)) * across;
    let shut = hill(
        (at.0, mouth_up_m),
        (0.0, 0.1135),
        (0.021 * own.mouth, 0.0019),
    );
    let chin = 0.005 * hill(at, (0.0, 0.082), (0.017, 0.011)) * own.chin;
    let under_lip = -0.0025 * hill(at, (0.0, 0.0985), (0.018, 0.005));
    let mouth = (0.0036 * upper + 0.0044 * lower) * own.lips - 0.0034 * shut;
    // What age draws: from the nose to the mouth and on, across the brow, beside and under the
    // eyes, and between the brows.
    let folds = furrow(at, (0.016, 0.142), (0.029, 0.116), 0.0028)
        + 0.6 * furrow(at, (0.03, 0.112), (0.031, 0.092), 0.0028);
    let brow = [0.214, 0.226, 0.237].map(|line| {
        let bent = up_m - line + 2.0 * at.0 * at.0;
        hill((at.0, bent), (0.0, 0.0), (0.04, 0.0015))
    });
    let brow: f32 = brow.iter().sum();
    let corners = furrow(at, (0.05, 0.178), (0.06, 0.184), 0.0018)
        + furrow(at, (0.05, 0.174), (0.06, 0.169), 0.0018);
    let bags = furrow(at, (0.018, 0.163), (0.042, 0.162), 0.0026);
    let frown = furrow(at, (0.0055, 0.192), (0.005, 0.205), 0.0016);
    let sags = 0.0028 * hill(at, (0.043, 0.112), (0.014, 0.012));
    let aged = own.lines;
    let drawn = folds + 0.5 * brow + 0.5 * corners + 0.6 * bags + 0.5 * frown;
    let out_m = nose
        + wings
        + socket
        + over_eyes
        + cheek
        + mouth
        + chin
        + under_lip
        + aged * (sags - 0.0014 * drawn);
    let bright = (1.0 - 0.55 * shut) * (1.0 - 0.34 * aged * drawn.min(1.2));
    (out_m, (upper + lower).min(1.0), bright)
}

/// The neck from within the skull down into the shoulders, `thick` times as thick as most, and the cords from behind the ears to the hollow of the throat.
fn push_neck(mesh: &mut MeshData, thick: f32, frame: Frame) {
    let rings =
        NECK.map(|(up_m, back_m, wide_m, deep_m)| (up_m, back_m, wide_m * thick, deep_m * thick));
    let apple_m = if frame == Frame::Broad { APPLE_M } else { 0.0 };
    let turned = |corner: usize| corner as f32 / NECK_FINE.0 as f32 * PI * 2.0;
    push_form_of(mesh, NECK_FINE, &rings, turned, |at, place| {
        let front = eased(-place.behind * 3.0);
        // The cords come together towards the throat as they go down.
        let down = eased((CORDS_M.0 - place.up_m) / (CORDS_M.0 - CORDS_M.1));
        let beside = place.right.abs() - (0.82 - 0.66 * down);
        let cord = (-(beside / 0.13).powi(2)).exp() * front * eased((0.1 - place.up_m) / 0.03);
        let between = (-(place.right / 0.16).powi(2)).exp() * front;
        let hollow = between * eased((-0.005 - place.up_m) / 0.025);
        let apple = between * (-((place.up_m - 0.035) / 0.011).powi(2)).exp();
        let out_m = CORD_M * cord + apple_m * apple - HOLLOW_M * hollow;
        // It is in the shade of the chin.
        let shade = 1.0 - 0.16 * front * eased((place.up_m - 0.015) / 0.05);
        let bright = 0.96 * shade * (1.0 + 0.05 * cord - 0.14 * hollow);
        let way = Vec3::new(place.right, 0.0, place.behind);
        (at + way * out_m, [bright, bright, bright, 1.0])
    });
}

/// The skull with its nose, mouth and chin, the lids of the eyes, the brows, the ears and the
/// neck.
pub(super) fn push_head(mesh: &mut MeshData, face: Face) {
    let own = Features::of(face);
    let thick = if face.frame == Frame::Curved {
        0.86
    } else {
        1.0
    };
    push_neck(mesh, thick, face.frame);
    let rings = FACE.map(|(up_m, back_m, wide_m, deep_m)| {
        let share = eased((0.15 - up_m) / 0.045);
        let wide = 1.0 + (own.jaw - 1.0) * share;
        (up_m, back_m, wide_m * wide, deep_m)
    });
    // The corners are closest together in the middle of the face.
    let turned = |corner: usize| {
        let way = corner as f32 / FACE_FINE.0 as f32 * 2.0 - 1.0;
        -PI * 0.5 + PI * way * (FACE_CLOSER + (1.0 - FACE_CLOSER) * way * way)
    };
    push_form_of(mesh, FACE_FINE, &rings, turned, |at, place| {
        let front = eased((-place.behind - 0.2) * 2.5);
        let (out_m, red, bright) = features(at.x, at.y, &own);
        let bright = 1.0 + (bright - 1.0) * front;
        let mut color = [bright, bright, bright, 1.0];
        for (channel, lip) in color.iter_mut().zip(LIPS) {
            *channel *= 1.0 + (lip - 1.0) * red * front;
        }
        (at - Vec3::Z * out_m * front, color)
    });
    for side in [-1.0, 1.0] {
        push_lids(mesh, side, 0.4, 0.86);
        push_brow(mesh, side, &own);
        let ear = Vec3::new(side * 0.076, 0.157, 0.008);
        push_blob(mesh, ear, Vec3::new(0.009, 0.03, 0.018), WHITE, |_| 1.0);
        let inner = Vec3::new(side * 0.0795, 0.16, 0.003);
        push_blob(mesh, inner, Vec3::new(0.006, 0.017, 0.009), IN_EAR, |_| 1.0);
    }
}

/// The middle of an eye, to the right (1) or the left (-1).
fn eye(side: f32) -> Vec3 {
    Vec3::new(side * EYES_M.0, EYES_M.1, -0.0697)
}

/// Both eyes, with an iris of a colour.
pub(super) fn push_eyes(mesh: &mut MeshData, [red, green, blue]: [f32; 3]) {
    let iris = [red, green, blue, 1.0];
    for side in [-1.0, 1.0] {
        let eye = eye(side);
        push_blob(mesh, eye, Vec3::splat(EYE_M), EYE_WHITE, |_| 1.0);
        let ahead = eye - Vec3::Z * (EYE_M - 0.0006);
        push_blob(mesh, ahead, Vec3::new(0.0052, 0.0052, 0.0012), iris, |_| {
            1.0
        });
        push_blob(
            mesh,
            ahead,
            Vec3::new(0.0027, 0.0027, 0.0016),
            PUPIL,
            |_| 1.0,
        );
    }
}

/// The lids of both eyes when they are shut.
pub(super) fn push_shut_lids(mesh: &mut MeshData) {
    for side in [-1.0, 1.0] {
        push_lids(mesh, side, -0.34, 1.02);
    }
}

/// The lids of an eye, the upper one as far up in the middle as `open`, `sunk` as far out where
/// there are none as a share of the ball.
fn push_lids(mesh: &mut MeshData, side: f32, open: f32, sunk: f32) {
    let (eye, ball) = (eye(side), Vec3::splat(EYE_M));
    let first_vertex = mesh.positions.len();
    // How far a place is past the edge of the lid that it is on: they meet in the corners.
    let past = |way: Vec3| {
        let wide = (1.0 - way.x * way.x * 1.25).max(0.0);
        (way.y - open * wide).max(-0.36 * wide - way.y)
    };
    push_blob_of(mesh, LID_FINE, (eye, ball), LID, |way| {
        sunk + (1.11 - sunk) * eased(past(way) / 0.12 + 0.5)
    });
    // The lashes of the upper one.
    shade(mesh, first_vertex, |at| {
        let way = (at - eye).normalize_or(Vec3::Y);
        let edge = if way.y > open.min(0.0) {
            eased((0.2 - past(way)) / 0.12)
        } else {
            0.0
        };
        1.0 + (LASHES - 1.0) * edge
    });
}

/// A brow over an eye, thinner towards its outer end, bent round the forehead.
fn push_brow(mesh: &mut MeshData, side: f32, own: &Features) {
    let first_vertex = mesh.positions.len();
    let middle = Vec3::new(side * 0.031, 0.1955 + own.brows_up_m, -0.0905);
    let size = Vec3::new(0.0185, 0.0034 * own.brows, 0.005);
    push_blob(mesh, middle, size, BROW, |_| 1.0);
    for position in mesh.positions.iter_mut().skip(first_vertex) {
        let out = (position[0] * side - middle.x * side) / size.x;
        position[1] = middle.y + (position[1] - middle.y) * (1.0 - 0.35 * out) - 0.003 * out * out;
        position[2] += 0.0075 * out + 0.0025 * out * out;
    }
}

/// The dark of an open mouth between its lips, round the middle of the mouth.
pub(super) fn push_mouth(mesh: &mut MeshData) {
    let lips = Vec3::new(0.0195, 0.0125, 0.006);
    push_blob(mesh, Vec3::ZERO, lips, [0.34, 0.12, 0.1, 1.0], |_| 1.0);
    let within = Vec3::new(0.0, 0.0, -0.0022);
    push_blob(
        mesh,
        within,
        Vec3::new(0.016, 0.0085, 0.0052),
        IN_MOUTH,
        |_| 1.0,
    );
}

/// What grows on a face, close round the jaw.
pub(super) fn push_beard(mesh: &mut MeshData, beard: Beard) {
    let (first_vertex, first_index) = (mesh.positions.len(), mesh.indices.len());
    let jaw = Vec3::new(0.0, 0.108, -0.024);
    let size = Vec3::new(0.064, 0.057, 0.074);
    let under = HAIR_UNDER * 0.9;
    let out = match beard {
        Beard::Stubble => 1.022,
        Beard::Moustache | Beard::Goatee | Beard::Handlebar => 1.055,
        Beard::Sideburns => 1.05,
        _ => 1.075,
    };
    push_blob_of(mesh, HAIR_FINE, (jaw, size), WHITE, |way| {
        let ahead = eased(-way.z * 4.0);
        // It runs up before the ears, and round the mouth.
        let ends = 0.78 - 0.75 * eased((-way.z - 0.1) / 0.6);
        let cheek = eased((ends - way.y) / 0.2);
        let mouth = hill((way.x, way.y), (0.0, 0.1), (0.42, 0.2)) * ahead;
        let over_lip = hill((way.x, way.y), (0.0, 0.33), (0.4, 0.13)) * ahead;
        let on_chin = hill((way.x, way.y), (0.0, -0.45), (0.38, 0.42)) * ahead;
        let round = furrow((way.x.abs(), way.y), (0.42, 0.3), (0.36, -0.3), 0.12) * ahead;
        let free = eased(1.3 - mouth * 1.6);
        let grows = match beard {
            Beard::Shaved => 0.0,
            Beard::Moustache | Beard::Handlebar => eased(over_lip * 2.0 - 0.5),
            Beard::Sideburns => {
                let before_ear = eased((way.x.abs() - 0.55) / 0.15) * eased((-0.05 - way.z) / 0.2);
                before_ear * eased((way.y + 0.35) / 0.15) * eased((0.85 - way.y) / 0.2)
            }
            Beard::Goatee => eased((over_lip + on_chin + round) * 2.0 - 0.6) * free,
            Beard::Stubble | Beard::Full | Beard::Long => {
                (cheek * free).max(eased((over_lip + round) * 2.4 - 0.5) * free)
            }
        };
        let rough = if beard == Beard::Stubble { 0.0 } else { 0.015 };
        under + (out + 0.035 * over_lip + strand(way) * rough - under) * grows
    });
    smooth(mesh, first_vertex, first_index);
    if beard != Beard::Stubble {
        shade(mesh, first_vertex, |at| {
            1.0 + 0.3 * strand((at - jaw).normalize_or(Vec3::Y))
        });
    }
    push_past_jaw(mesh, beard);
}

/// How low hair grows by how far round the head it is from the brow, in radians, as the height
/// from the middle of the skull from -1 to 1: over the forehead, ahead of the ear, round it and
/// down to the nape.
pub(super) const HAIR_ENDS: [(f32, f32); 8] = [
    (0.0, 0.5),
    (0.75, 0.52),
    (1.05, 0.3),
    (1.22, -0.2),
    (1.42, -0.16),
    (1.6, 0.12),
    (1.95, -0.12),
    (2.3, -0.62),
];
/// The same where it has gone from the brow, and where it hangs down over the ears.
const RECEDED_ENDS: [(f32, f32); 7] = [
    (0.0, 1.1),
    (0.7, 1.05),
    (1.0, 0.45),
    (1.22, -0.2),
    (1.6, 0.12),
    (1.95, -0.12),
    (2.3, -0.62),
];
pub(super) const HANGING_ENDS: [(f32, f32); 5] = [
    (0.0, 0.5),
    (0.7, 0.48),
    (0.95, 0.2),
    (1.15, -1.3),
    (3.2, -1.3),
];

/// How low hair grows on one side of the head, by such a list.
fn hair_ends(way: Vec3, ends: &[(f32, f32)]) -> f32 {
    let round = way.x.abs().atan2(-way.z);
    let after = ends.iter().position(|end| end.0 > round);
    let Some(after) = after.filter(|after| *after > 0) else {
        let end = if round < 0.1 {
            ends.first()
        } else {
            ends.last()
        };
        return end.map_or(0.0, |end| end.1);
    };
    let (from, to) = (ends[after - 1], ends[after]);
    from.1 + (to.1 - from.1) * eased((round - from.0) / (to.0 - from.0))
}

/// How a lock of hair lies that goes one way from the middle of the skull, from -1 to 1: they
/// all run back and down from the crown.
pub(super) fn strand(way: Vec3) -> f32 {
    let turned = way.x.atan2(way.z + 0.2);
    locks(turned, way.y * 2.1)
}

/// How hair lies so far round the head, in radians, and so far down it, from -1 to 1: thin
/// strands in locks of different widths, of which no two are alike.
pub(super) fn locks(turned: f32, lies: f32) -> f32 {
    let drawn = (turned * 3.0 + 1.3 + lies * 0.4).sin() * 0.11
        + (turned * 5.0 - lies * 0.7).sin() * 0.06
        + (turned * 8.0 + 0.6).sin() * 0.03;
    let at = turned + drawn;
    let lock = (at * 7.0 + lies * 0.5).sin() * 0.2 + (at * 12.0 - lies * 0.6 + 2.0).sin() * 0.18;
    lock + (at * 23.0 + lies).sin() * 0.3 + (at * 36.0 - lies * 1.3).sin() * 0.32
}

/// How a curl lies that goes one way from the middle of the skull, from -1 to 1.
pub(super) fn curl(way: Vec3) -> f32 {
    let at = way * 15.0;
    (at.x + (at.y * 0.7).sin()).sin() * (at.y + (at.z * 0.8).sin()).sin()
        + (at.z * 1.1 + (at.x * 0.6).sin()).sin() * 0.6
}

/// Adds hair over the skull: down to where `ends` says, and as far out each way as `out`, as a
/// share of the skull. `lies` says how far each place of it is up or down among the rest, from
/// -1 to 1, and `light` how much brighter that makes it.
pub(super) fn push_shell(
    mesh: &mut MeshData,
    ends: &[(f32, f32)],
    out: impl Fn(Vec3) -> f32,
    lies: fn(Vec3) -> f32,
    light: f32,
) {
    let (first_vertex, first_index) = (mesh.positions.len(), mesh.indices.len());
    push_blob_of(mesh, HAIR_FINE, (SKULL, SKULL_M), WHITE, |way| {
        let grows = eased((way.y - hair_ends(way, ends) - lies(way) * 0.03) / 0.2 + 0.5);
        HAIR_UNDER + (out(way) - HAIR_UNDER) * grows
    });
    smooth(mesh, first_vertex, first_index);
    shade(mesh, first_vertex, |at| {
        let way = (at - SKULL).normalize_or(Vec3::Y);
        // Smooth hair has a bright band round the crown, and is darker where it hangs.
        let sleek = (light - 0.3).max(0.0) * 10.0;
        let band = (-((way.y - 0.55) / 0.16).powi(2)).exp();
        let hangs = eased((0.1 - way.y) / 0.9);
        (1.05 + light * lies(way)) * (1.0 + sleek * (0.22 * band - 0.2 * hangs))
    });
}

/// Adds hair that hangs down behind, through rings from the top down, in waves so many metres
/// deep.
pub(super) fn push_tresses(mesh: &mut MeshData, rings: &[Ring], waves_m: f32) {
    push_form(mesh, TRESSES_FINE, rings, WHITE, |place: Place| {
        let turned = place.turned_rad();
        let lock = locks(turned, place.up_m * 8.0);
        let wave = (place.up_m * 75.0 + turned * 2.0).sin();
        let bright = 1.0 + 0.28 * lock + if waves_m > 0.0 { 0.2 * wave } else { 0.0 };
        (lock * 0.002 + wave * waves_m, bright)
    });
}

pub(super) fn push_hair(mesh: &mut MeshData, hair: Hair) {
    let short = |way: Vec3| HAIR_OUT + strand(way) * 0.014;
    // Drawn back flat.
    let tied = |way: Vec3| 1.055 + strand(way) * 0.01;
    match hair {
        Hair::Bald => {}
        Hair::Short => push_shell(mesh, &HAIR_ENDS, short, strand, 0.4),
        Hair::Cropped => push_shell(
            mesh,
            &HAIR_ENDS,
            |way| 1.03 + curl(way * 2.0) * 0.003,
            |way| curl(way * 2.0) * 0.5,
            0.12,
        ),
        Hair::Receding => push_shell(
            mesh,
            &RECEDED_ENDS,
            |way| 1.045 + strand(way) * 0.014,
            strand,
            0.35,
        ),
        Hair::Swept => push_shell(
            mesh,
            &HAIR_ENDS,
            |way| {
                // Highest over the brow, to one side of the parting.
                let on_top = eased((way.y - 0.35) / 0.5) * eased(0.75 - way.z * 0.7);
                let aside = eased((way.x + 0.55) / 0.35);
                short(way) - 0.03 + on_top * (0.05 + 0.1 * aside)
            },
            |way| {
                // The locks go across.
                (way.z * 21.0 + way.x * 5.0).sin() * 0.7 + strand(way) * 0.3
            },
            0.35,
        ),
        Hair::Curls => push_shell(mesh, &HAIR_ENDS, |way| 1.14 + curl(way) * 0.028, curl, 0.32),
        Hair::Full => push_shell(
            mesh,
            &HAIR_ENDS,
            |way| {
                let ahead = eased((-way.z - 0.35) * 2.0);
                1.44 - 0.16 * ahead + curl(way * 1.3) * 0.032
            },
            |way| curl(way * 1.3),
            0.3,
        ),
        Hair::Bob => push_shell(
            mesh,
            &HANGING_ENDS,
            |way| {
                // It falls straight from the widest place of the head.
                let ring = way.x.hypot(way.z).max(0.64 + strand(way) * 0.06);
                let falls = if way.y < 0.0 { 1.15 / ring } else { 1.15 };
                // Its ends turn in to the neck.
                let falls = falls * (1.0 - 0.1 * eased((-way.y - 0.5) / 0.3));
                falls - 0.05 * eased((way.y - 0.2) / 0.6) + strand(way) * 0.013
            },
            strand,
            0.4,
        ),
        Hair::Long | Hair::Wavy => {
            let is_wavy = hair == Hair::Wavy;
            let wide = if is_wavy { 1.12 } else { 1.0 };
            push_shell(
                mesh,
                &HANGING_ENDS,
                |way| {
                    let ring = way.x.hypot(way.z).max(0.7);
                    let falls = if way.y < 0.0 { 1.1 / ring } else { 1.1 };
                    falls + strand(way) * 0.013 + if is_wavy { curl(way) * 0.012 } else { 0.0 }
                },
                strand,
                0.4,
            );
            push_tresses(
                mesh,
                &[
                    (0.21, 0.03, 0.074 * wide, 0.07),
                    (0.1, 0.045, 0.09 * wide, 0.06),
                    (0.02, 0.066, 0.098 * wide, 0.048),
                    (-0.08, 0.088, 0.096 * wide, 0.036),
                    (-0.17, 0.1, 0.08 * wide, 0.028),
                    (-0.215, 0.1, 0.055 * wide, 0.014),
                ],
                if is_wavy { 0.006 } else { 0.0 },
            );
        }
        Hair::Ponytail => {
            push_shell(mesh, &HAIR_ENDS, tied, strand, 0.4);
            push_tresses(
                mesh,
                &[
                    (0.262, 0.108, 0.012, 0.012),
                    (0.25, 0.122, 0.026, 0.026),
                    (0.2, 0.142, 0.033, 0.03),
                    (0.1, 0.143, 0.034, 0.028),
                    (0.0, 0.13, 0.028, 0.022),
                    (-0.07, 0.12, 0.012, 0.01),
                ],
                0.0,
            );
        }
        Hair::Bun => {
            push_shell(mesh, &HAIR_ENDS, tied, strand, 0.4);
            let first_vertex = mesh.positions.len();
            let knot = Vec3::new(0.0, 0.262, 0.088);
            push_blob_of(
                mesh,
                (20, 12),
                (knot, Vec3::new(0.044, 0.04, 0.04)),
                WHITE,
                |way| 1.0 + 0.05 * (way.y * 9.0 + way.x.atan2(way.z) * 2.0).sin(),
            );
            shade(mesh, first_vertex, |at| {
                let way = (at - knot).normalize_or(Vec3::Y);
                1.0 + 0.3 * (way.y * 9.0 + way.x.atan2(way.z) * 2.0).sin()
            });
        }
        other => push_other_hair(mesh, other),
    }
}

pub(super) fn push_helmet(mesh: &mut MeshData) {
    push_blob_of(
        mesh,
        (HEAD_SIDES, HEAD_LAYERS),
        (SKULL, SKULL_M),
        WHITE,
        |way| {
            let face = way.z < -0.3 && way.y < 0.5;
            let neck = way.y < -0.75;
            if face || neck { HAIR_UNDER } else { HELMET_OUT }
        },
    );
}

pub(super) fn push_hat(mesh: &mut MeshData, hat: Hat) {
    let fine = (HEAD_SIDES * 2, HEAD_LAYERS * 2);
    match hat {
        Hat::Bare => {}
        Hat::Cap => {
            push_blob_of(mesh, fine, (SKULL, SKULL_M), WHITE, |way| {
                if way.y > 0.42 { 1.15 } else { HAIR_UNDER }
            });
            let first_vertex = mesh.positions.len();
            let peak = SKULL + Vec3::new(0.0, 0.05, -0.122);
            push_blob_of(
                mesh,
                (24, 8),
                (peak, Vec3::new(0.072, 0.006, 0.075)),
                WHITE,
                |_| 1.0,
            );
            // It is bent down to its sides.
            for position in mesh.positions.iter_mut().skip(first_vertex) {
                position[1] -= 2.6 * position[0] * position[0];
            }
            let button = SKULL + Vec3::Y * (SKULL_M.y * 1.15);
            push_blob(mesh, button, Vec3::new(0.007, 0.004, 0.007), WHITE, |_| 1.0);
        }
        Hat::Brimmed => {
            push_form(
                mesh,
                (32, 3),
                &[
                    (0.319, 0.004, 0.05, 0.062),
                    (0.312, 0.004, 0.08, 0.1),
                    (0.29, 0.004, 0.088, 0.109),
                    (0.236, 0.002, 0.092, 0.114),
                    (0.231, 0.0, 0.12, 0.142),
                    (0.224, 0.0, 0.185, 0.2),
                    (0.219, 0.0, 0.186, 0.201),
                    (0.224, 0.0, 0.11, 0.13),
                    (0.226, 0.0, 0.09, 0.11),
                ],
                WHITE,
                |place| {
                    let is_band = (0.238..0.262).contains(&place.up_m);
                    let woven = 1.0 + 0.07 * (place.up_m * 900.0).sin();
                    (0.0, if is_band { 0.16 } else { woven })
                },
            );
        }
        Hat::Knitted => {
            let first_vertex = mesh.positions.len();
            push_blob_of(mesh, (44, 24), (SKULL, SKULL_M), WHITE, |way| {
                let ends = if way.z > 0.0 {
                    -0.15
                } else {
                    0.4 - 0.55 * (1.0 + way.z).min(1.0)
                };
                let fold = eased((way.y - ends) / 0.08) * eased((ends + 0.42 - way.y) / 0.08);
                let grows = eased((way.y - ends) / 0.08);
                let rib = 0.012 * (way.x.atan2(way.z) * 26.0).sin();
                HAIR_UNDER + (1.14 + 0.05 * fold + rib - HAIR_UNDER) * grows
            });
            shade(mesh, first_vertex, |at| {
                let way = at - SKULL;
                1.0 + 0.16 * (way.x.atan2(way.z) * 26.0).sin()
            });
        }
        other => push_other_hat(mesh, other),
    }
}

pub(super) fn push_glasses(mesh: &mut MeshData, glasses: Glasses) {
    match glasses {
        Glasses::Bare => {}
        Glasses::Dark => {
            for side in [-1.0, 1.0] {
                let glass = Vec3::new(side * 0.031, 0.175, -0.08);
                push_blob(mesh, glass, Vec3::new(0.028, 0.02, 0.024), SHADE, |_| 1.0);
                let arm = Vec3::new(side * 0.068, 0.182, -0.035);
                push_blob(mesh, arm, Vec3::new(0.008, 0.004, 0.055), SHADE, |_| 1.0);
            }
            let bridge = Vec3::new(0.0, 0.181, -0.098);
            push_blob(mesh, bridge, Vec3::new(0.013, 0.004, 0.005), SHADE, |_| 1.0);
        }
        Glasses::Clear => {
            const THICK_M: f32 = 0.0032;
            let front = |x: f32, y: f32| Vec3::new(x, y, -0.103 + 5.0 * x * x);
            for side in [-1.0, 1.0] {
                let middle = side * 0.0325;
                for up in [-0.0165, 0.0165] {
                    // In three pieces, for the face is round.
                    for piece in [-1.0, 0.0, 1.0] {
                        let at = front(middle + piece * 0.0135, EYES_M.1 + up);
                        push_box(mesh, at, Vec3::new(0.0142, THICK_M, THICK_M), RIM);
                    }
                }
                for out in [-0.0205, 0.0205] {
                    let at = front(middle + out, EYES_M.1);
                    push_box(mesh, at, Vec3::new(THICK_M, 0.0355, THICK_M), RIM);
                }
                let arm = Vec3::new(side * 0.0735, EYES_M.1 + 0.008, -0.04);
                push_box(mesh, arm, Vec3::new(0.003, 0.0045, 0.1), RIM);
            }
            let bridge = front(0.0, EYES_M.1 + 0.005);
            push_box(mesh, bridge, Vec3::new(0.026, THICK_M, THICK_M), RIM);
            mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
        }
        other => push_other_glasses(mesh, other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(number: u8, frame: Frame, age: Age) -> MeshData {
        let mut mesh = MeshData::default();
        push_head(&mut mesh, Face { number, frame, age });
        mesh
    }

    #[test]
    fn faces_differ_and_age_draws_lines_on_them() {
        let usual = face(0, Frame::Broad, Age::Young);
        for (other, name) in [
            (face(1, Frame::Broad, Age::Young), "another"),
            (face(0, Frame::Curved, Age::Young), "on another frame"),
            (face(0, Frame::Broad, Age::Old), "older"),
        ] {
            let apart = usual.positions.iter().zip(&other.positions);
            let most = apart.map(|(a, b)| Vec3::from_array(*a).distance(Vec3::from_array(*b)));
            let most = most.fold(0.0, f32::max);
            assert!((0.0012..0.02).contains(&most), "{name}: {most}");
        }
        let dark = |mesh: &MeshData| {
            let brow = mesh.positions.iter().zip(&mesh.colors);
            let brow = brow.filter(|(at, _)| (0.21..0.24).contains(&at[1]) && at[2] < -0.08);
            brow.map(|(_, color)| color[0]).fold(f32::MAX, f32::min)
        };
        let old = face(0, Frame::Broad, Age::Old);
        assert!(dark(&usual) > 0.99 && dark(&old) < 0.9, "{}", dark(&old));
    }

    #[test]
    fn hair_leaves_the_face_free() {
        for hair in Hair::ALL {
            let mut mesh = MeshData::default();
            push_hair(&mut mesh, *hair);
            // Nothing before the eyes, the nose and the mouth.
            let over = mesh
                .positions
                .iter()
                .filter(|at| at[0].abs() < 0.045 && (0.08..0.2).contains(&at[1]) && at[2] < -0.1);
            assert_eq!(over.count(), 0, "{hair:?}");
        }
    }
}
