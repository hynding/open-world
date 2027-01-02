//! Birds on the wing: a smooth body, and two wings that bend at the wrist as they beat.

use super::Motion;
use crate::car_mesh::push_face;
use crate::primitives::shade;
use crate::tube::{Ring, Tube, push_tube};
use ow_math::{Quat, Transform, Vec3};
use ow_port_render::MeshData;
use ow_wildlife::{PetKind, Species};
use std::f32::consts::{PI, TAU};

/// From how far on with folding its wings a bird that comes down lets its legs be seen, 0 to 1,
/// and how far aside each is, as a share of its length.
const LEGS_FROM: f32 = 0.35;
const STANDS_ASIDE: f32 = 0.05;
/// How many corners the body has round it.
const SIDES: usize = 10;
/// How much of half its span a wing reaches to the wrist.
const ARM_SHARE: f32 = 0.45;
/// How much later the hand beats than the arm, as a share of a beat, and how much further.
const HAND_LATER: f32 = 0.14;
const HAND_FURTHER: f32 = 0.8;
/// How far the wrists come forward and the hands go back as the wings fold in a plunge, in
/// radians.
const ARMS_FOLD_RAD: f32 = 0.35;
const HANDS_FOLD_RAD: f32 = 1.95;
/// How far back the wings and the hands go when it sits, and how far the edge behind comes up
/// over its back, in radians.
const ARMS_PERCH_RAD: f32 = 1.35;
const HANDS_PERCH_RAD: f32 = 0.12;
const PERCH_TWIST_RAD: f32 = 0.7;
/// How far one feather at the end of a wing stands from the next, in radians.
const SPREAD_RAD: f32 = 0.17;

/// A sort of bird as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Sort {
    Gull,
    Pelican,
    Crow,
    Hawk,
    Owl,
    Vulture,
    Parakeet,
    /// A quail, which goes on foot.
    Quail,
    /// Somebody's parrot, red or blue.
    RedParrot,
    BlueParrot,
}

/// The sorts there are and the species each is drawn of.
const SORTS: [(Sort, Species); 8] = [
    (Sort::Gull, Species::Gull),
    (Sort::Pelican, Species::Pelican),
    (Sort::Crow, Species::Crow),
    (Sort::Hawk, Species::Hawk),
    (Sort::Owl, Species::Owl),
    (Sort::Vulture, Species::Vulture),
    (Sort::Parakeet, Species::Parakeet),
    (Sort::Quail, Species::Quail),
];

/// Which part of a wing: whether it is the hand or the arm, and whether of the right wing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WingPart {
    is_hand: bool,
    is_right: bool,
}

/// How the end of a wing looks.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Tip {
    /// It comes to a point.
    Pointed,
    /// So many feathers stand apart like fingers.
    Fingers(u8),
}

/// The colours of a bird, linear.
#[derive(Debug, Clone, Copy)]
struct Coat {
    back: [f32; 4],
    belly: [f32; 4],
    head: [f32; 4],
    beak: [f32; 4],
    /// The front of a wing from above, its flight feathers, the end of it, and all of it
    /// from below.
    wing: [f32; 4],
    feathers: [f32; 4],
    tip: [f32; 4],
    under: [f32; 4],
    tail: [f32; 4],
}

/// How a bird is built. Lengths are shares of how long it is, and for the wings of half its
/// span.
#[derive(Debug, Clone, Copy)]
pub(super) struct Build {
    /// The body from the tail to the head, ahead being below 0.
    body: &'static [Ring],
    /// From behind which place it is the head, and where the beak begins and ends.
    head_from: f32,
    beak: &'static [Ring],
    /// Where the wings join: how far aside, up and behind.
    shoulder: Vec3,
    /// How deep the wing is at the body, at the wrist and at the root of the fingers.
    chords: [f32; 3],
    /// How far back the wrist and the tip are swept.
    sweeps: (f32, f32),
    tip: Tip,
    /// The tail: how long it is, how wide at its end, and how much shorter in its middle.
    tail: (f32, f32, f32),
    coat: Coat,
    /// How many times a second it beats its wings, and how far up and down, in radians.
    pub(super) beats_hz: f32,
    beats_rad: f32,
    /// How far up it holds its wings as it glides, in radians.
    held_rad: f32,
    /// How long it takes from one glide to the next, in seconds, and the share of that time
    /// that it glides.
    pub(super) bout_s: f32,
    pub(super) glides_share: f32,
    /// How long the legs of one that goes on foot are, or 0 for one on the wing.
    leg: f32,
    /// How long those of one on the wing are, which it lets down to stand on the ground, or 0
    /// for one that is never seen to.
    stands: f32,
    /// What stands up from its head.
    plume: &'static [Ring],
}

const fn grey(light: f32) -> [f32; 4] {
    [light, light, light, 1.0]
}

const SLIM: &[Ring] = &[
    (0.1, 0.34, 0.015, 0.012),
    (0.11, 0.2, 0.06, 0.05),
    (0.11, 0.02, 0.1, 0.095),
    (0.115, -0.16, 0.098, 0.092),
    (0.14, -0.3, 0.06, 0.058),
    (0.155, -0.38, 0.056, 0.056),
    (0.15, -0.44, 0.025, 0.026),
];

const GULL: Build = Build {
    body: SLIM,
    head_from: -0.26,
    beak: &[
        (0.15, -0.42, 0.017, 0.02),
        (0.145, -0.48, 0.012, 0.016),
        (0.135, -0.51, 0.004, 0.005),
    ],
    shoulder: Vec3::new(0.06, 0.16, -0.12),
    chords: [0.23, 0.2, 0.13],
    sweeps: (-0.06, 0.16),
    tip: Tip::Pointed,
    tail: (0.2, 0.2, 0.0),
    coat: Coat {
        back: [0.3, 0.33, 0.37, 1.0],
        belly: [0.85, 0.85, 0.83, 1.0],
        head: [0.85, 0.85, 0.83, 1.0],
        beak: [0.75, 0.5, 0.06, 1.0],
        wing: [0.26, 0.29, 0.33, 1.0],
        feathers: [0.3, 0.33, 0.37, 1.0],
        tip: grey(0.03),
        under: [0.7, 0.71, 0.72, 1.0],
        tail: [0.85, 0.85, 0.83, 1.0],
    },
    beats_hz: 2.9,
    beats_rad: 0.55,
    held_rad: 0.12,
    bout_s: 7.0,
    glides_share: 0.55,
    leg: 0.0,
    stands: 0.17,
    plume: &[],
};

const PELICAN: Build = Build {
    // The neck is drawn back on the shoulders.
    body: &[
        (0.09, 0.34, 0.02, 0.016),
        (0.09, 0.2, 0.08, 0.06),
        (0.09, 0.02, 0.11, 0.095),
        (0.1, -0.13, 0.095, 0.09),
        (0.14, -0.2, 0.055, 0.06),
        (0.17, -0.25, 0.042, 0.045),
        (0.165, -0.3, 0.025, 0.026),
    ],
    head_from: -0.17,
    beak: &[
        (0.16, -0.28, 0.02, 0.026),
        (0.14, -0.38, 0.018, 0.034),
        (0.13, -0.5, 0.012, 0.018),
        (0.13, -0.55, 0.005, 0.006),
    ],
    shoulder: Vec3::new(0.07, 0.14, -0.1),
    chords: [0.25, 0.25, 0.2],
    sweeps: (-0.07, 0.06),
    tip: Tip::Fingers(5),
    tail: (0.12, 0.17, -0.02),
    coat: Coat {
        back: [0.24, 0.21, 0.18, 1.0],
        belly: [0.13, 0.1, 0.08, 1.0],
        head: [0.72, 0.62, 0.42, 1.0],
        beak: [0.4, 0.33, 0.24, 1.0],
        wing: [0.32, 0.28, 0.24, 1.0],
        feathers: [0.1, 0.085, 0.075, 1.0],
        tip: grey(0.03),
        under: [0.22, 0.2, 0.18, 1.0],
        tail: [0.2, 0.18, 0.16, 1.0],
    },
    beats_hz: 1.9,
    beats_rad: 0.5,
    held_rad: 0.04,
    bout_s: 11.0,
    glides_share: 0.62,
    leg: 0.0,
    stands: 0.0,
    plume: &[],
};

const CROW: Build = Build {
    body: &[
        (0.12, 0.3, 0.02, 0.016),
        (0.12, 0.16, 0.08, 0.07),
        (0.12, 0.0, 0.11, 0.11),
        (0.125, -0.16, 0.1, 0.1),
        (0.14, -0.28, 0.07, 0.07),
        (0.145, -0.36, 0.06, 0.06),
        (0.14, -0.42, 0.03, 0.03),
    ],
    head_from: -0.26,
    beak: &[
        (0.145, -0.4, 0.024, 0.03),
        (0.135, -0.47, 0.014, 0.018),
        (0.125, -0.51, 0.004, 0.005),
    ],
    shoulder: Vec3::new(0.07, 0.17, -0.1),
    chords: [0.36, 0.34, 0.27],
    sweeps: (-0.05, 0.08),
    tip: Tip::Fingers(5),
    tail: (0.28, 0.3, 0.05),
    coat: Coat {
        back: grey(0.018),
        belly: grey(0.02),
        head: grey(0.018),
        beak: grey(0.012),
        wing: [0.02, 0.02, 0.026, 1.0],
        feathers: grey(0.014),
        tip: grey(0.012),
        under: grey(0.03),
        tail: grey(0.014),
    },
    beats_hz: 4.0,
    beats_rad: 0.6,
    held_rad: 0.1,
    bout_s: 13.0,
    glides_share: 0.12,
    leg: 0.0,
    stands: 0.0,
    plume: &[],
};

const HAWK: Build = Build {
    body: &[
        (0.13, 0.28, 0.03, 0.022),
        (0.13, 0.14, 0.09, 0.075),
        (0.13, -0.02, 0.12, 0.115),
        (0.135, -0.17, 0.11, 0.105),
        (0.15, -0.28, 0.075, 0.072),
        (0.155, -0.35, 0.062, 0.06),
        (0.15, -0.4, 0.03, 0.03),
    ],
    head_from: -0.26,
    beak: &[
        (0.15, -0.38, 0.02, 0.024),
        (0.14, -0.42, 0.014, 0.018),
        (0.12, -0.435, 0.004, 0.006),
    ],
    shoulder: Vec3::new(0.08, 0.18, -0.1),
    chords: [0.36, 0.36, 0.3],
    sweeps: (-0.06, 0.03),
    tip: Tip::Fingers(6),
    tail: (0.26, 0.42, 0.06),
    coat: Coat {
        back: [0.13, 0.075, 0.04, 1.0],
        belly: [0.6, 0.5, 0.38, 1.0],
        head: [0.15, 0.085, 0.045, 1.0],
        beak: grey(0.05),
        wing: [0.13, 0.075, 0.04, 1.0],
        feathers: [0.09, 0.055, 0.035, 1.0],
        tip: grey(0.03),
        under: [0.5, 0.42, 0.33, 1.0],
        tail: [0.42, 0.14, 0.05, 1.0],
    },
    beats_hz: 2.6,
    beats_rad: 0.55,
    held_rad: 0.17,
    bout_s: 26.0,
    glides_share: 0.9,
    leg: 0.0,
    stands: 0.0,
    plume: &[],
};

const OWL: Build = Build {
    body: &[
        (0.17, 0.3, 0.03, 0.025),
        (0.17, 0.14, 0.11, 0.1),
        (0.17, -0.04, 0.15, 0.15),
        (0.18, -0.2, 0.15, 0.145),
        (0.19, -0.32, 0.135, 0.13),
        (0.19, -0.42, 0.11, 0.11),
        (0.18, -0.47, 0.05, 0.05),
    ],
    head_from: -0.24,
    beak: &[(0.17, -0.47, 0.018, 0.022), (0.145, -0.49, 0.005, 0.006)],
    shoulder: Vec3::new(0.1, 0.24, -0.08),
    chords: [0.42, 0.42, 0.34],
    sweeps: (-0.05, 0.05),
    tip: Tip::Fingers(5),
    tail: (0.18, 0.3, 0.04),
    coat: Coat {
        back: [0.14, 0.1, 0.065, 1.0],
        belly: [0.34, 0.26, 0.17, 1.0],
        head: [0.22, 0.14, 0.075, 1.0],
        beak: grey(0.05),
        wing: [0.15, 0.105, 0.07, 1.0],
        feathers: [0.2, 0.145, 0.1, 1.0],
        tip: [0.08, 0.06, 0.045, 1.0],
        under: [0.42, 0.34, 0.24, 1.0],
        tail: [0.17, 0.12, 0.08, 1.0],
    },
    beats_hz: 2.3,
    beats_rad: 0.6,
    held_rad: 0.02,
    bout_s: 8.0,
    glides_share: 0.45,
    leg: 0.0,
    stands: 0.0,
    plume: &[],
};

const VULTURE: Build = Build {
    body: &[
        (0.13, 0.28, 0.03, 0.022),
        (0.13, 0.14, 0.09, 0.075),
        (0.13, -0.02, 0.115, 0.11),
        (0.135, -0.17, 0.105, 0.1),
        (0.14, -0.27, 0.06, 0.06),
        (0.14, -0.33, 0.036, 0.038),
        (0.135, -0.39, 0.02, 0.022),
    ],
    head_from: -0.27,
    beak: &[
        (0.135, -0.38, 0.015, 0.018),
        (0.13, -0.42, 0.012, 0.015),
        (0.115, -0.44, 0.004, 0.006),
    ],
    shoulder: Vec3::new(0.08, 0.18, -0.1),
    chords: [0.36, 0.36, 0.31],
    sweeps: (-0.05, 0.03),
    tip: Tip::Fingers(6),
    tail: (0.3, 0.26, -0.03),
    coat: Coat {
        back: [0.03, 0.022, 0.018, 1.0],
        belly: [0.03, 0.023, 0.02, 1.0],
        // Bare and red.
        head: [0.36, 0.05, 0.045, 1.0],
        beak: [0.6, 0.52, 0.42, 1.0],
        wing: [0.03, 0.022, 0.017, 1.0],
        feathers: [0.035, 0.028, 0.024, 1.0],
        tip: [0.06, 0.052, 0.048, 1.0],
        // Its flight feathers are pale from below.
        under: [0.12, 0.11, 0.105, 1.0],
        tail: [0.05, 0.043, 0.04, 1.0],
    },
    beats_hz: 2.2,
    beats_rad: 0.55,
    // It holds its wings up in a wide V.
    held_rad: 0.36,
    bout_s: 40.0,
    glides_share: 0.95,
    leg: 0.0,
    stands: 0.0,
    plume: &[],
};

const PARAKEET: Build = Build {
    body: &[
        (0.1, 0.1, 0.03, 0.025),
        (0.1, 0.0, 0.085, 0.075),
        (0.1, -0.14, 0.105, 0.1),
        (0.105, -0.27, 0.092, 0.09),
        (0.115, -0.36, 0.08, 0.08),
        (0.115, -0.43, 0.07, 0.072),
        (0.11, -0.47, 0.035, 0.04),
    ],
    head_from: -0.34,
    beak: &[
        (0.11, -0.46, 0.03, 0.036),
        (0.095, -0.5, 0.018, 0.024),
        (0.075, -0.505, 0.005, 0.006),
    ],
    shoulder: Vec3::new(0.06, 0.15, -0.2),
    chords: [0.36, 0.33, 0.2],
    sweeps: (-0.05, 0.2),
    tip: Tip::Pointed,
    // Long, and coming to a point.
    tail: (0.42, 0.1, 0.08),
    coat: Coat {
        back: [0.1, 0.36, 0.035, 1.0],
        belly: [0.24, 0.52, 0.07, 1.0],
        head: [0.12, 0.38, 0.04, 1.0],
        beak: [0.62, 0.42, 0.25, 1.0],
        wing: [0.08, 0.31, 0.03, 1.0],
        feathers: [0.05, 0.2, 0.08, 1.0],
        tip: [0.03, 0.09, 0.09, 1.0],
        under: [0.3, 0.4, 0.09, 1.0],
        tail: [0.09, 0.33, 0.04, 1.0],
    },
    beats_hz: 7.5,
    beats_rad: 0.6,
    held_rad: 0.02,
    bout_s: 3.0,
    glides_share: 0.08,
    leg: 0.0,
    stands: 0.0,
    plume: &[],
};

/// A parrot that is somebody's: a stout head and beak, and a long tail.
const RED_PARROT: Build = Build {
    beats_hz: 5.5,
    beats_rad: 0.6,
    bout_s: 4.0,
    glides_share: 0.2,
    chords: [0.4, 0.36, 0.24],
    tail: (0.45, 0.13, 0.1),
    coat: Coat {
        back: [0.62, 0.02, 0.015, 1.0],
        belly: [0.66, 0.03, 0.02, 1.0],
        head: [0.68, 0.03, 0.02, 1.0],
        beak: [0.6, 0.52, 0.42, 1.0],
        wing: [0.7, 0.42, 0.02, 1.0],
        feathers: [0.02, 0.1, 0.5, 1.0],
        tip: [0.02, 0.07, 0.38, 1.0],
        under: [0.55, 0.05, 0.03, 1.0],
        tail: [0.5, 0.02, 0.03, 1.0],
    },
    ..PARAKEET
};

const BLUE_PARROT: Build = Build {
    coat: Coat {
        back: [0.02, 0.19, 0.55, 1.0],
        belly: [0.8, 0.44, 0.02, 1.0],
        head: [0.03, 0.22, 0.5, 1.0],
        beak: grey(0.02),
        wing: [0.02, 0.18, 0.56, 1.0],
        feathers: [0.015, 0.09, 0.42, 1.0],
        tip: [0.01, 0.06, 0.3, 1.0],
        under: [0.68, 0.4, 0.04, 1.0],
        tail: [0.02, 0.14, 0.5, 1.0],
    },
    ..RED_PARROT
};

const QUAIL: Build = Build {
    body: &[
        (0.34, 0.38, 0.04, 0.025),
        (0.36, 0.26, 0.13, 0.11),
        (0.38, 0.08, 0.2, 0.2),
        (0.44, -0.12, 0.2, 0.2),
        (0.58, -0.25, 0.115, 0.12),
        (0.7, -0.3, 0.095, 0.1),
        (0.78, -0.31, 0.085, 0.075),
        (0.83, -0.3, 0.03, 0.03),
    ],
    head_from: -0.24,
    beak: &[(0.75, -0.38, 0.035, 0.035), (0.73, -0.44, 0.008, 0.01)],
    shoulder: Vec3::ZERO,
    chords: [0.0; 3],
    sweeps: (0.0, 0.0),
    tip: Tip::Pointed,
    tail: (0.2, 0.3, 0.0),
    coat: Coat {
        back: [0.17, 0.17, 0.18, 1.0],
        belly: [0.34, 0.27, 0.17, 1.0],
        head: [0.07, 0.05, 0.04, 1.0],
        beak: grey(0.03),
        wing: grey(0.17),
        feathers: grey(0.17),
        tip: grey(0.17),
        under: grey(0.17),
        tail: [0.16, 0.16, 0.17, 1.0],
    },
    beats_hz: 0.0,
    beats_rad: 0.0,
    held_rad: 0.0,
    bout_s: 1.0,
    glides_share: 1.0,
    leg: 0.24,
    stands: 0.0,
    // A drop that nods forward.
    plume: &[
        (0.84, -0.31, 0.008, 0.008),
        (0.92, -0.35, 0.012, 0.014),
        (0.96, -0.42, 0.03, 0.034),
        (0.93, -0.46, 0.012, 0.014),
    ],
};

/// How many corners a leg of a bird has round it, how thick it is, how long its toes are, as
/// shares of the length of the bird, and how far each swings, in radians.
const SHANK_SIDES: usize = 5;
const SHANK: f32 = 0.018;
const TOES: f32 = 0.1;
const SHANK_SWINGS_RAD: f32 = 0.6;
/// How far a foot is drawn up on its way, as a share of the leg.
const SHANK_LIFTS: f32 = 0.22;
/// How far aside of the middle its legs are.
const SHANKS_ASIDE: f32 = 0.08;

impl Sort {
    /// The sort that is most like a bird of a size in metres and a colour. What is sent of a
    /// bird is rounded a little, so none need be just alike.
    pub(super) fn of(size: Vec3, [red, green, blue, _]: [f32; 4]) -> Self {
        let unlike = |(span_m, _, long_m): (f64, f64, f64), [r, g, b, _]: [f32; 4]| {
            let sized = (size.x / span_m as f32 - 1.0).abs() + (size.z / long_m as f32 - 1.0).abs();
            sized + (red - r).abs() + (green - g).abs() + (blue - b).abs()
        };
        let wild = SORTS
            .into_iter()
            .map(|(sort, species)| (sort, unlike(species.size_m(), species.color())));
        let pets = [Self::RedParrot, Self::BlueParrot]
            .into_iter()
            .zip(PetKind::Parrot.coats())
            .map(|(sort, coat)| (sort, unlike(coat.size_m, coat.color)));
        wild.chain(pets)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(Self::Gull, |(sort, _)| sort)
    }

    /// How it is built.
    pub(super) fn build(self) -> &'static Build {
        match self {
            Self::Gull => &GULL,
            Self::Pelican => &PELICAN,
            Self::Crow => &CROW,
            Self::Hawk => &HAWK,
            Self::Owl => &OWL,
            Self::Vulture => &VULTURE,
            Self::Parakeet => &PARAKEET,
            Self::Quail => &QUAIL,
            Self::RedParrot => &RED_PARROT,
            Self::BlueParrot => &BLUE_PARROT,
        }
    }
}

/// Adds a thin face with one colour above and another below. Its corners are given either
/// way round.
fn push_vane(mesh: &mut MeshData, corners: [Vec3; 4], above: [f32; 4], below: [f32; 4]) {
    let [a, b, c, d] = corners;
    let looks_up = (c - a).cross(d - b).y > 0.0;
    let turned = [d, c, b, a];
    let (up, down) = if looks_up {
        (corners, turned)
    } else {
        (turned, corners)
    };
    push_face(mesh, up, above);
    push_face(mesh, down, below);
}

impl Build {
    /// Adds all but the wings of a bird of `size` metres with its underside at `floor`.
    pub(super) fn push_body(&self, mesh: &mut MeshData, size: Vec3, floor: f32, _color: [f32; 4]) {
        let from = mesh.positions.len();
        let coat = self.coat;
        for rings in [self.body, self.beak, self.plume] {
            let is_beak = std::ptr::eq(rings, self.beak);
            let is_plume = std::ptr::eq(rings, self.plume);
            let tube = Tube {
                rings,
                sides: SIDES,
                moved: Vec3::ZERO,
            };
            push_tube(mesh, tube, |at, out| {
                if is_beak || is_plume {
                    coat.beak
                } else if at.z < self.head_from {
                    coat.head
                } else if out.y > 0.15 {
                    coat.back
                } else {
                    coat.belly
                }
            });
        }
        // The tail opens like a fan.
        let (long, wide, notch) = self.tail;
        let root = self.body.first().copied().unwrap_or_default();
        let (up, behind) = (root.0, root.1 - 0.1);
        let at = |across: f32, back: f32| Vec3::new(across, up, behind + back);
        for side in [-1.0, 1.0] {
            let corners = [
                at(0.0, 0.0),
                at(side * wide * 0.5, long + 0.1),
                at(0.0, long + 0.1 + notch),
                at(0.0, 0.0),
            ];
            push_vane(mesh, corners, coat.tail, shade(coat.tail, 1.15));
            let narrow = [
                at(side * 0.03, 0.0),
                at(side * wide * 0.5, long + 0.1),
                at(0.0, 0.0),
                at(0.0, 0.0),
            ];
            push_vane(mesh, narrow, coat.tail, shade(coat.tail, 1.15));
        }
        for at in mesh.positions.iter_mut().skip(from) {
            let [x, y, z] = *at;
            *at = [x * size.z, y * size.z + floor, z * size.z];
        }
    }

    /// Whether it goes on foot.
    pub(super) fn is_on_foot(&self) -> bool {
        self.leg > 0.0
    }

    /// Whether it is standing on legs it has let down.
    pub(super) fn is_standing(&self, motion: &Motion) -> bool {
        self.stands > 0.0 && motion.perched > LEGS_FROM
    }

    /// Where the whole of one of `size` metres on the wing is, from where it is said to be: it
    /// leans into its turns, and raised on its legs it stands level and bends to the ground.
    pub(super) fn posed(&self, size: Vec3, motion: &Motion) -> Transform {
        if self.stands <= 0.0 || motion.perched <= 0.0 {
            return motion.leaning();
        }
        // That its nose is up was only to tell that it stands.
        let level = Quat::from_rotation_x(-motion.told_rad * motion.perched);
        let up = level.rotate(Vec3::Y * (self.stands * size.z * motion.perched));
        let dips = Quat::from_rotation_x(-motion.dips_rad());
        let leans = motion.leaning().rotation;
        Transform::from_translation(up.as_dvec3()).with_rotation(level * dips * leans)
    }

    /// How far one of `size` metres that goes on foot goes in a stride, in metres.
    pub(super) fn stride_m(&self, size: Vec3) -> f32 {
        (4.0 * self.leg.max(self.stands) * SHANK_SWINGS_RAD.sin() * size.z).max(1e-3)
    }

    /// A leg of one that goes on foot, hanging from the origin, as shares of its length.
    pub(super) fn shank(&self) -> MeshData {
        let leg = self.leg.max(self.stands);
        let mut mesh = MeshData::default();
        let rings = [
            (0.06, 0.0, SHANK * 2.2, SHANK * 2.6),
            (-leg * 0.4, 0.0, SHANK, SHANK),
            (-leg, 0.0, SHANK * 0.8, SHANK * 0.8),
        ];
        let toes = [
            (-leg, 0.03, SHANK, SHANK * 0.6),
            (-leg, -TOES, SHANK * 1.6, SHANK * 0.4),
        ];
        for rings in [&rings[..], &toes[..]] {
            let tube = Tube {
                rings,
                sides: SHANK_SIDES,
                moved: Vec3::ZERO,
            };
            push_tube(&mut mesh, tube, |_, _| self.coat.beak);
        }
        mesh
    }

    /// Where the legs of one of `size` metres are: whether each is the right one, and where.
    pub(super) fn shanks(&self, size: Vec3, motion: &Motion) -> [(bool, Transform); 2] {
        [false, true].map(|is_right| {
            let (side, later) = if is_right { (1.0, 0.5) } else { (-1.0, 0.0) };
            let through = (motion.strides + later).fract();
            let goes = (motion.speed_m_s / 0.3).min(1.0);
            // For half a stride a foot stays where it is while the bird goes over it, and then
            // it is drawn up and put ahead.
            let (ahead, lifted) = if through < 0.5 {
                (1.0 - 4.0 * through, 0.0)
            } else {
                let share = 2.0 * through - 1.0;
                let eased = share * share * (3.0 - 2.0 * share);
                (2.0 * eased - 1.0, (share * PI).sin())
            };
            let swung = (ahead * SHANK_SWINGS_RAD.sin()).asin() * goes;
            let swung = Quat::from_rotation_x(swung);
            let (leg, aside) = if self.is_on_foot() {
                (self.leg, SHANKS_ASIDE)
            } else {
                // Its body has been raised by them.
                (0.0, STANDS_ASIDE)
            };
            let long = self.leg.max(self.stands);
            let hip = Vec3::new(aside * side, leg + SHANK_LIFTS * long * lifted * goes, 0.0);
            let hip = hip * size.z;
            let at = Transform {
                translation: hip.as_dvec3(),
                // They stay upright as it bends down.
                rotation: Quat::from_rotation_x(motion.dips_rad()) * swung,
                scale: Vec3::new(size.z, size.z, size.z),
            };
            (is_right, at)
        })
    }

    /// A part of a wing, with its joint at the origin, for a bird with half a span of a metre.
    pub(super) fn wing(&self, part: WingPart, _color: [f32; 4]) -> MeshData {
        let mut mesh = MeshData::default();
        let coat = self.coat;
        let side = if part.is_right { 1.0 } else { -1.0 };
        let [at_body, at_wrist, at_fingers] = self.chords;
        let (wrist_back, tip_back) = self.sweeps;
        // The front edge at each station, and how deep the wing is there.
        let at = |out: f32, front: f32, deep: f32, share: f32| {
            // It is arched from front to back.
            let arch = 0.12 * deep * (share * 3.0).min(1.0) * (1.4 - share);
            Vec3::new(side * out, arch, front + deep * share)
        };
        let mut panel = |from: (f32, f32, f32), to: (f32, f32, f32), ends: bool| {
            for (near, far, above) in [
                (0.0, 0.35, coat.wing),
                (0.35, 0.62, shade(coat.wing, 0.9)),
                (0.62, 1.0, coat.feathers),
            ] {
                let above = if ends { shade(coat.tip, 1.2) } else { above };
                let below = if ends { coat.tip } else { coat.under };
                let below = if far >= 1.0 { shade(below, 0.8) } else { below };
                let corners = [
                    at(from.0, from.1, from.2, near),
                    at(to.0, to.1, to.2, near),
                    at(to.0, to.1, to.2, far),
                    at(from.0, from.1, from.2, far),
                ];
                push_vane(&mut mesh, corners, above, below);
            }
        };
        if !part.is_hand {
            let half = ARM_SHARE * 0.5;
            let mix = (at_body + at_wrist) * 0.5;
            panel((-0.03, 0.0, at_body), (half, wrist_back * 0.7, mix), false);
            panel(
                (half, wrist_back * 0.7, mix),
                (ARM_SHARE + 0.01, wrist_back, at_wrist),
                false,
            );
            return mesh;
        }
        // From the wrist, which is where the arm ends, out.
        let hand = 1.0 - ARM_SHARE;
        match self.tip {
            Tip::Pointed => {
                panel(
                    (0.0, 0.0, at_wrist),
                    (hand * 0.55, tip_back * 0.35, at_fingers),
                    false,
                );
                panel(
                    (hand * 0.55, tip_back * 0.35, at_fingers),
                    (hand, tip_back, 0.015),
                    true,
                );
            }
            Tip::Fingers(count) => {
                let root = hand * 0.5;
                panel(
                    (0.0, 0.0, at_wrist),
                    (root, tip_back * 0.3, at_fingers),
                    false,
                );
                let long = hand - root;
                for finger in 0..count {
                    let share = f32::from(finger) / f32::from(count.max(2) - 1);
                    let turned = (share - 0.25) * SPREAD_RAD * f32::from(count - 1);
                    let (sin, cos) = turned.sin_cos();
                    let from = at(root, tip_back * 0.3, at_fingers, share * 0.8 + 0.04);
                    // The second and the third are the longest.
                    let long = long * (1.0 - 1.1 * (share - 0.3).powi(2));
                    let wide = at_fingers / f32::from(count) * 0.62;
                    let place = |out: f32, back: f32| {
                        from + Vec3::new(
                            side * (cos * out - sin * back),
                            out * 0.06,
                            sin * out + cos * back,
                        )
                    };
                    let corners = [
                        place(-0.02, -wide * 0.7),
                        place(long * 0.9, -wide * 0.45),
                        place(long, wide * 0.1),
                        place(-0.02, wide * 0.7),
                    ];
                    push_vane(&mut mesh, corners, coat.tip, shade(coat.tip, 1.5));
                }
            }
        }
        mesh
    }

    /// Where the parts of the wings of a bird of `size` metres are.
    pub(super) fn wings(&self, size: Vec3, motion: &Motion) -> [(WingPart, Transform); 4] {
        let half_m = size.x * 0.5;
        let beat = motion.beat * TAU;
        let open = 1.0 - motion.folded;
        let arm_rad = (self.held_rad + self.beats_rad * motion.beats * beat.sin()) * open;
        // The hand trails the arm, and bends down as the wing comes up.
        let trails = (beat - HAND_LATER * TAU).sin();
        let hand_rad = (self.beats_rad * HAND_FURTHER * motion.beats * (trails - 0.25)
            - self.held_rad * 0.6)
            * open;
        let (perched, up) = (motion.perched, 1.0 - motion.perched);
        let arms_rad = -ARMS_FOLD_RAD * motion.folded * up + ARMS_PERCH_RAD * perched;
        // It draws its hands in a little on the way up.
        let drawn_in = 0.45 * motion.beats * beat.cos().max(0.0);
        let hands_rad =
            (HANDS_FOLD_RAD * motion.folded + drawn_in * open) * up + HANDS_PERCH_RAD * perched;
        let twist = Quat::from_rotation_x(-PERCH_TWIST_RAD * perched);
        let scale = Vec3::new(half_m, half_m, half_m);
        [(false, false), (true, false), (false, true), (true, true)].map(|(is_hand, is_right)| {
            let side = if is_right { 1.0 } else { -1.0 };
            // What is to the right goes up by a turn about Z and back by one against Y.
            let arm = Quat::from_rotation_y(-side * arms_rad)
                * Quat::from_rotation_z(side * arm_rad)
                * twist;
            let shoulder = Vec3::new(self.shoulder.x * side, self.shoulder.y, self.shoulder.z);
            let shoulder = shoulder * size.z;
            let (at, rotation) = if is_hand {
                let wrist = Vec3::new(side * ARM_SHARE, 0.0, self.sweeps.0) * half_m;
                let hand = Quat::from_rotation_y(-side * hands_rad)
                    * Quat::from_rotation_z(side * hand_rad);
                (shoulder + arm.rotate(wrist), arm * hand)
            } else {
                (shoulder, arm)
            };
            let part = WingPart { is_hand, is_right };
            let at = Transform {
                translation: at.as_dvec3(),
                rotation,
                scale,
            };
            (part, at)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::Motion;
    use super::*;
    use ow_session::NetId;

    fn size_of(species: Species) -> Vec3 {
        let (width, height, length) = species.size_m();
        Vec3::new(width as f32, height as f32, length as f32)
    }

    /// The places of the wings of a bird that holds itself so.
    fn wings(sort: Sort, size: Vec3, motion: &Motion) -> Vec<Vec3> {
        let parts = sort.build().wings(size, motion).into_iter();
        parts
            .flat_map(|(part, at)| {
                let mesh = sort.build().wing(part, grey(0.5));
                assert_eq!(mesh.validate(), Ok(()));
                let place = move |place: &[f32; 3]| {
                    let place = Vec3::from_array(*place).mul_elements(at.scale);
                    at.translation.as_vec3() + at.rotation.rotate(place)
                };
                mesh.positions.iter().map(place).collect::<Vec<_>>()
            })
            .collect()
    }

    #[test]
    fn each_species_that_flies_has_a_sort_of_its_own_and_its_span() {
        let mut motion = Motion::new(NetId(1));
        motion.beats = 0.0;
        let birds = Species::ALL
            .iter()
            .copied()
            .filter(|species| species.flies());
        for species in birds {
            let size = size_of(species);
            let sort = Sort::of(size, species.color());
            let own = SORTS.into_iter().find(|(_, of)| *of == species);
            assert_eq!(own.map(|(sort, _)| sort), Some(sort), "{species:?}");
            let places = wings(sort, size, &motion);
            let out = places.iter().map(|at| at.x).fold(0.0, f32::max);
            assert!(
                (0.85..1.2).contains(&(out * 2.0 / size.x)),
                "{species:?} {out}"
            );
            let mut body = MeshData::default();
            sort.build().push_body(&mut body, size, 0.0, grey(0.5));
            assert_eq!(body.validate(), Ok(()));
            let along = body.positions.iter().map(|at| at[2]);
            let (ahead, behind) = along.fold((f32::MAX, f32::MIN), |(low, high), z| {
                (low.min(z), high.max(z))
            });
            let long = (behind - ahead) / size.z;
            assert!((0.8..1.2).contains(&long), "{species:?} is {long} as long");
        }
    }

    #[test]
    fn somebodys_parrots_are_red_and_blue_and_folded_when_they_sit() {
        let coats = PetKind::Parrot.coats();
        for (coat, wanted) in coats.iter().zip([Sort::RedParrot, Sort::BlueParrot]) {
            let (wide, high, long) = coat.size_m;
            let size = Vec3::new(wide as f32, high as f32, long as f32);
            let sort = Sort::of(size, coat.color);
            assert_eq!(sort, wanted);
            let mut motion = Motion::new(NetId(1));
            let out = |motion: &Motion| {
                let places = wings(sort, size, motion);
                places.iter().map(|at| at.x).fold(0.0, f32::max)
            };
            let open = out(&motion);
            (motion.folded, motion.perched) = (1.0, 1.0);
            assert!(out(&motion) < open * 0.6, "{} of {open}", out(&motion));
        }
    }

    #[test]
    fn both_wings_beat_alike_and_fold_back_in_a_plunge() {
        let size = size_of(Species::Pelican);
        let mut motion = Motion::new(NetId(1));
        let mut reach = (f32::MAX, f32::MIN);
        for step in 0..20 {
            motion.beat = step as f32 / 20.0;
            let places = wings(Sort::Pelican, size, &motion);
            let highest = |side: f32| {
                let on_side = places.iter().filter(|at| at.x * side > size.x * 0.3);
                on_side.map(|at| at.y).fold(f32::MIN, f32::max)
            };
            let (left, right) = (highest(-1.0), highest(1.0));
            assert!((left - right).abs() < 1e-3, "{left} {right}");
            reach = (reach.0.min(right), reach.1.max(right));
        }
        assert!(reach.1 - reach.0 > 0.7, "{reach:?}");
        motion.folded = 1.0;
        let places = wings(Sort::Pelican, size, &motion);
        let out = places.iter().map(|at| at.x).fold(0.0, f32::max);
        assert!(out < size.x * 0.33, "{out} m out");
    }
    #[test]
    fn a_quail_goes_on_two_legs_that_reach_the_ground() {
        let size = size_of(Species::Quail);
        let sort = Sort::of(size, Species::Quail.color());
        assert_eq!(sort, Sort::Quail);
        let build = sort.build();
        assert!(build.is_on_foot() && !Sort::Crow.build().is_on_foot());
        let mut motion = Motion::new(NetId(1));
        motion.speed_m_s = 0.0;
        for (_, at) in build.shanks(size, &motion) {
            let mesh = build.shank();
            assert_eq!(mesh.validate(), Ok(()));
            let low = mesh.positions.iter().map(|place| place[1] * size.z);
            let low = low.fold(f32::MAX, f32::min) + at.translation.y as f32;
            assert!(low.abs() < 0.01, "{low}");
        }
        let mut body = MeshData::default();
        build.push_body(&mut body, size, 0.0, grey(0.5));
        assert_eq!(body.validate(), Ok(()));
        let high = body.positions.iter().map(|at| at[1]).fold(0.0, f32::max);
        assert!((0.9..1.1).contains(&(high / size.y)), "{high} m high");
    }
}
