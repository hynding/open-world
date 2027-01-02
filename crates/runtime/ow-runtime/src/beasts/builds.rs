//! How each animal on four legs is built, and the colours of its coat.
//!
//! Heights and lengths are in metres at the size the animal is made at, ahead being below 0.

use super::Way;
use super::four_legged::{Build, Ears, Leg, On, Skin};
use crate::primitives::shade;
use ow_math::Vec3;
use ow_session::StandIn;

const BLACK: [f32; 4] = [0.02, 0.018, 0.018, 1.0];
const WHITE: [f32; 4] = [0.7, 0.68, 0.62, 1.0];
const PALE: [f32; 4] = [0.5, 0.45, 0.37, 1.0];
const PINK: [f32; 4] = [0.5, 0.26, 0.23, 1.0];

/// How many rows of spots there are from the middle of a side to the back.
const ROWS: f32 = 2.2;
/// A deer lower than this is a fawn, and a bobcat a house cat, in metres.
const FAWN_UP_TO_M: f32 = 1.1;
const CAT_UP_TO_M: f32 = 0.42;

/// An animal on four legs as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Make {
    Deer,
    Fawn,
    Coyote,
    Dog,
    Rabbit,
    Raccoon,
    Bobcat,
    Cat,
    MountainLion,
    Skunk,
    Opossum,
    Rat,
}

impl Make {
    /// How an animal of a kind and a size in metres is drawn, if it is one of these.
    pub(super) fn of(kind: StandIn, size: Vec3) -> Option<Self> {
        Some(match kind {
            StandIn::Deer if size.y < FAWN_UP_TO_M => Self::Fawn,
            StandIn::Deer => Self::Deer,
            StandIn::Coyote => Self::Coyote,
            StandIn::Dog => Self::Dog,
            StandIn::Rabbit => Self::Rabbit,
            StandIn::Raccoon => Self::Raccoon,
            StandIn::Bobcat if size.y < CAT_UP_TO_M => Self::Cat,
            StandIn::Bobcat => Self::Bobcat,
            StandIn::MountainLion => Self::MountainLion,
            StandIn::Skunk => Self::Skunk,
            StandIn::Opossum => Self::Opossum,
            StandIn::Rat => Self::Rat,
            _ => return None,
        })
    }

    /// How it is built.
    pub(super) fn build(self) -> &'static Build {
        match self {
            Self::Deer => &DEER,
            Self::Fawn => &FAWN,
            Self::Coyote => &COYOTE,
            Self::Dog => &DOG,
            Self::Rabbit => &RABBIT,
            Self::Raccoon => &RACCOON,
            Self::Bobcat => &BOBCAT,
            Self::Cat => &CAT,
            Self::MountainLion => &MOUNTAIN_LION,
            Self::Skunk => &SKUNK,
            Self::Opossum => &OPOSSUM,
            Self::Rat => &RAT,
        }
    }
}

/// How an animal of a kind and a size is built, if it is one on four legs.
pub(super) fn of(kind: StandIn, size: Vec3) -> Option<&'static Build> {
    Make::of(kind, size).map(Make::build)
}

/// A colour some share of the way from one to another.
fn mixed(from: [f32; 4], to: [f32; 4], share: f32) -> [f32; 4] {
    let share = share.clamp(0.0, 1.0);
    let mut mixed = from;
    for (channel, to) in mixed.iter_mut().zip(to) {
        *channel += (to - *channel) * share;
    }
    mixed
}

/// How far a bit of skin looks down, 0 to 1.
fn under(skin: &Skin) -> f32 {
    ((-skin.out.y - 0.25) / 0.5).clamp(0.0, 1.0)
}

/// 0 or more, 1 in the middle of spots that lie in rows along the sides of an animal, so many
/// to a metre.
fn spots(skin: &Skin, per_m: f32) -> f32 {
    let row = (skin.out.y * ROWS).round();
    // Those of a row lie between those of the next.
    let along = ((skin.at.z * per_m + row * 0.5) * std::f32::consts::TAU).cos();
    let across = ((skin.out.y * ROWS - row) * std::f32::consts::TAU).cos();
    ((along + across - 0.7) * 1.6).clamp(0.0, 1.0)
}

fn deer_coat(skin: Skin) -> [f32; 4] {
    let color = skin.color;
    match skin.on {
        // The white rump, and the pale belly.
        On::Trunk if skin.at.z > 0.5 && skin.at.y > 0.86 => WHITE,
        On::Trunk => mixed(color, PALE, under(&skin)),
        On::Head if skin.at.z < -0.69 => mixed(color, WHITE, 0.7),
        On::Head if skin.at.y > 1.36 && skin.at.z > -0.62 => shade(color, 0.55),
        On::Head => mixed(color, PALE, under(&skin) * 0.8),
        On::Ear if skin.out.z < 0.0 => mixed(color, PALE, 0.6),
        // A white tail with a black end.
        On::Tail if skin.at.y < 0.85 => BLACK,
        On::Tail => WHITE,
        On::Leg if skin.at.y < 0.05 => BLACK,
        _ => shade(color, 0.92),
    }
}

/// A mule deer.
const DEER: Build = Build {
    made_m: Vec3::new(0.42, 1.45, 1.5),
    way: Way::Stots,
    trunk: &[
        (0.98, -0.42, 0.05, 0.07),
        (0.97, -0.37, 0.1, 0.15),
        (0.95, -0.22, 0.135, 0.2),
        (0.94, 0.02, 0.165, 0.2),
        (0.96, 0.22, 0.16, 0.185),
        (1.0, 0.4, 0.145, 0.17),
        (1.01, 0.52, 0.1, 0.13),
        (1.0, 0.58, 0.04, 0.06),
    ],
    neck_at: (1.0, -0.31),
    neck: &[
        (0.99, -0.24, 0.085, 0.13),
        (1.06, -0.36, 0.08, 0.13),
        (1.18, -0.46, 0.06, 0.09),
        (1.28, -0.52, 0.05, 0.07),
        (1.33, -0.54, 0.045, 0.055),
    ],
    head: &[
        (1.36, -0.5, 0.03, 0.035),
        (1.35, -0.54, 0.055, 0.062),
        (1.32, -0.61, 0.052, 0.058),
        (1.28, -0.68, 0.036, 0.04),
        (1.255, -0.735, 0.026, 0.03),
        (1.25, -0.752, 0.014, 0.016),
    ],
    ears: Ears {
        root: Vec3::new(0.045, 1.375, -0.51),
        long_m: 0.17,
        wide_m: 0.056,
        leans: 0.95,
        back: 0.2,
    },
    eye: Vec3::new(0.05, 1.335, -0.6),
    eye_m: 0.013,
    nose: (1.26, -0.755, 0.035),
    nose_color: BLACK,
    tail: &[
        (1.05, 0.55, 0.03, 0.03),
        (0.98, 0.6, 0.035, 0.03),
        (0.88, 0.62, 0.025, 0.022),
        (0.8, 0.62, 0.012, 0.012),
    ],
    tail_up_rad: 0.7,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.085, 0.88, -0.26),
        bend: (0.44, 0.0),
        top: (0.05, 0.085),
        middle: (0.023, 0.028),
        foot: (0.022, 0.034),
    },
    hind: Leg {
        joint: Vec3::new(0.09, 0.93, 0.36),
        bend: (0.47, 0.1),
        top: (0.06, 0.125),
        middle: (0.025, 0.036),
        foot: (0.022, 0.034),
    },
    feeds_rad: 1.45,
    feeds_share: 0.7,
    carries_low: 0.12,
    wary_m: 45.0,
    sits_share: 0.0,
    coat: deer_coat,
};

fn coyote_coat(skin: Skin) -> [f32; 4] {
    let color = skin.color;
    let red = [color[0] * 1.15, color[1] * 0.85, color[2] * 0.6, 1.0];
    match skin.on {
        // Black hairs along the back.
        On::Trunk if skin.out.y > 0.75 => shade(color, 0.6),
        On::Trunk => mixed(color, PALE, under(&skin)),
        On::Head if skin.at.z < -0.4 => mixed(red, PALE, 0.35 + under(&skin)),
        On::Head => mixed(color, PALE, under(&skin)),
        On::Ear => red,
        On::Tail if skin.at.z > 0.47 => BLACK,
        On::Tail => mixed(color, PALE, under(&skin) * 0.6),
        On::Leg => red,
    }
}

/// The trunk of an animal like a dog.
const DOG_TRUNK: &[(f32, f32, f32, f32)] = &[
    (0.45, -0.28, 0.025, 0.035),
    (0.445, -0.24, 0.065, 0.09),
    (0.43, -0.14, 0.09, 0.115),
    (0.435, 0.0, 0.09, 0.105),
    (0.455, 0.15, 0.075, 0.085),
    (0.46, 0.26, 0.068, 0.08),
    (0.455, 0.32, 0.028, 0.035),
];

/// A coyote.
const COYOTE: Build = Build {
    made_m: Vec3::new(0.26, 0.66, 1.1),
    way: Way::Gallops,
    trunk: DOG_TRUNK,
    neck_at: (0.47, -0.21),
    neck: &[
        (0.455, -0.16, 0.068, 0.085),
        (0.49, -0.24, 0.066, 0.085),
        (0.54, -0.3, 0.055, 0.068),
        (0.565, -0.33, 0.045, 0.05),
    ],
    head: &[
        (0.58, -0.29, 0.03, 0.03),
        (0.578, -0.33, 0.052, 0.052),
        (0.565, -0.38, 0.046, 0.046),
        (0.545, -0.43, 0.025, 0.027),
        (0.535, -0.5, 0.017, 0.019),
        (0.533, -0.52, 0.009, 0.01),
    ],
    ears: Ears {
        root: Vec3::new(0.032, 0.61, -0.32),
        long_m: 0.085,
        wide_m: 0.028,
        leans: 0.2,
        back: 0.05,
    },
    eye: Vec3::new(0.034, 0.585, -0.405),
    eye_m: 0.007,
    nose: (0.541, -0.523, 0.018),
    nose_color: BLACK,
    tail: &[
        (0.475, 0.29, 0.02, 0.02),
        (0.44, 0.37, 0.034, 0.036),
        (0.37, 0.43, 0.042, 0.046),
        (0.29, 0.47, 0.034, 0.036),
        (0.22, 0.5, 0.01, 0.01),
    ],
    tail_up_rad: 0.45,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.055, 0.4, -0.18),
        bend: (0.2, 0.0),
        top: (0.032, 0.05),
        middle: (0.015, 0.018),
        foot: (0.017, 0.026),
    },
    hind: Leg {
        joint: Vec3::new(0.055, 0.43, 0.22),
        bend: (0.25, 0.06),
        top: (0.036, 0.068),
        middle: (0.014, 0.018),
        foot: (0.017, 0.026),
    },
    feeds_rad: 1.0,
    feeds_share: 0.25,
    carries_low: 0.35,
    wary_m: 40.0,
    sits_share: 0.0,
    coat: coyote_coat,
};

fn dog_coat(skin: Skin) -> [f32; 4] {
    let color = skin.color;
    match skin.on {
        On::Trunk | On::Head => mixed(color, PALE, under(&skin) * 0.35),
        On::Ear => shade(color, 0.72),
        _ => shade(color, 0.92),
    }
}

/// A dog.
const DOG: Build = Build {
    made_m: Vec3::new(0.32, 0.62, 0.95),
    way: Way::Gallops,
    trunk: &[
        (0.42, -0.28, 0.03, 0.045),
        (0.415, -0.24, 0.08, 0.1),
        (0.4, -0.14, 0.105, 0.13),
        (0.405, 0.0, 0.105, 0.12),
        (0.42, 0.13, 0.092, 0.1),
        (0.43, 0.24, 0.085, 0.09),
        (0.425, 0.3, 0.035, 0.04),
    ],
    neck_at: (0.44, -0.21),
    neck: &[
        (0.43, -0.16, 0.08, 0.09),
        (0.47, -0.24, 0.072, 0.085),
        (0.515, -0.29, 0.064, 0.07),
        (0.54, -0.31, 0.055, 0.055),
    ],
    head: &[
        (0.56, -0.265, 0.035, 0.035),
        (0.56, -0.3, 0.066, 0.06),
        (0.545, -0.355, 0.06, 0.057),
        (0.523, -0.395, 0.038, 0.038),
        (0.515, -0.45, 0.032, 0.03),
        (0.515, -0.468, 0.018, 0.018),
    ],
    // They hang down beside the head.
    ears: Ears {
        root: Vec3::new(0.055, 0.6, -0.305),
        long_m: -0.095,
        wide_m: 0.032,
        leans: -0.25,
        back: 0.1,
    },
    eye: Vec3::new(0.036, 0.572, -0.385),
    eye_m: 0.009,
    nose: (0.527, -0.47, 0.026),
    nose_color: BLACK,
    tail: &[
        (0.47, 0.27, 0.022, 0.022),
        (0.5, 0.34, 0.022, 0.022),
        (0.55, 0.4, 0.018, 0.02),
        (0.6, 0.43, 0.008, 0.008),
    ],
    tail_up_rad: -0.2,
    wags: true,
    fore: Leg {
        joint: Vec3::new(0.07, 0.36, -0.18),
        bend: (0.18, 0.0),
        top: (0.036, 0.055),
        middle: (0.021, 0.024),
        foot: (0.024, 0.034),
    },
    hind: Leg {
        joint: Vec3::new(0.068, 0.39, 0.2),
        bend: (0.22, 0.05),
        top: (0.042, 0.074),
        middle: (0.02, 0.024),
        foot: (0.024, 0.034),
    },
    feeds_rad: 0.8,
    feeds_share: 0.2,
    carries_low: 0.0,
    wary_m: 14.0,
    sits_share: 0.0,
    coat: dog_coat,
};

fn rabbit_coat(skin: Skin) -> [f32; 4] {
    match skin.on {
        On::Tail => [0.82, 0.8, 0.76, 1.0],
        On::Trunk | On::Head => mixed(skin.color, PALE, under(&skin)),
        On::Ear if skin.out.z < 0.0 => mixed(skin.color, PINK, 0.4),
        _ => shade(skin.color, 0.85),
    }
}

/// A brush rabbit.
const RABBIT: Build = Build {
    made_m: Vec3::new(0.13, 0.24, 0.34),
    way: Way::Hops,
    trunk: &[
        (0.085, -0.075, 0.018, 0.022),
        (0.088, -0.06, 0.035, 0.038),
        (0.093, -0.015, 0.046, 0.052),
        (0.098, 0.045, 0.057, 0.066),
        (0.092, 0.1, 0.053, 0.06),
        (0.08, 0.135, 0.024, 0.03),
    ],
    neck_at: (0.1, -0.055),
    neck: &[
        (0.095, -0.03, 0.034, 0.036),
        (0.112, -0.062, 0.03, 0.032),
        (0.124, -0.085, 0.026, 0.026),
    ],
    head: &[
        (0.132, -0.068, 0.014, 0.014),
        (0.134, -0.085, 0.028, 0.029),
        (0.128, -0.112, 0.027, 0.028),
        (0.118, -0.138, 0.017, 0.019),
        (0.114, -0.15, 0.008, 0.009),
    ],
    ears: Ears {
        root: Vec3::new(0.013, 0.155, -0.08),
        long_m: 0.078,
        wide_m: 0.018,
        leans: 0.18,
        back: 0.35,
    },
    eye: Vec3::new(0.0255, 0.134, -0.105),
    eye_m: 0.0058,
    nose: (0.117, -0.151, 0.007),
    nose_color: PINK,
    tail: &[
        (0.098, 0.128, 0.012, 0.012),
        (0.1, 0.145, 0.021, 0.021),
        (0.104, 0.162, 0.011, 0.012),
    ],
    tail_up_rad: 0.4,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.024, 0.075, -0.045),
        bend: (0.035, 0.0),
        top: (0.013, 0.02),
        middle: (0.008, 0.009),
        foot: (0.008, 0.013),
    },
    hind: Leg {
        joint: Vec3::new(0.034, 0.075, 0.085),
        bend: (0.045, 0.02),
        top: (0.02, 0.038),
        middle: (0.01, 0.013),
        foot: (0.01, 0.03),
    },
    feeds_rad: 0.55,
    feeds_share: 0.75,
    carries_low: 0.0,
    wary_m: 18.0,
    sits_share: 0.0,
    coat: rabbit_coat,
};

fn raccoon_coat(skin: Skin) -> [f32; 4] {
    match skin.on {
        // Dark round the eyes, pale over them and on the muzzle.
        On::Head if skin.at.z < -0.385 => WHITE,
        On::Head if skin.at.z < -0.325 && skin.at.y < 0.232 && skin.at.y > 0.18 => BLACK,
        On::Head if skin.at.z < -0.325 => WHITE,
        On::Ear => mixed(skin.color, WHITE, 0.6),
        // Six rings, the last of them dark.
        On::Tail => {
            let ring = ((skin.at.z - 0.18) / 0.045) as i32;
            if ring % 2 == 1 { BLACK } else { PALE }
        }
        On::Leg if skin.at.y < 0.12 => BLACK,
        _ => skin.color,
    }
}

/// A raccoon.
const RACCOON: Build = Build {
    made_m: Vec3::new(0.24, 0.34, 0.85),
    way: Way::Gallops,
    trunk: &[
        (0.18, -0.22, 0.03, 0.035),
        (0.19, -0.18, 0.07, 0.075),
        (0.205, -0.08, 0.095, 0.1),
        (0.225, 0.04, 0.112, 0.112),
        (0.215, 0.14, 0.1, 0.1),
        (0.19, 0.2, 0.045, 0.05),
    ],
    neck_at: (0.2, -0.17),
    neck: &[
        (0.2, -0.13, 0.065, 0.07),
        (0.205, -0.21, 0.062, 0.066),
        (0.21, -0.26, 0.055, 0.055),
    ],
    head: &[
        (0.225, -0.24, 0.035, 0.035),
        (0.225, -0.275, 0.068, 0.06),
        (0.215, -0.33, 0.064, 0.054),
        (0.198, -0.37, 0.034, 0.032),
        (0.19, -0.41, 0.018, 0.018),
        (0.19, -0.42, 0.009, 0.01),
    ],
    ears: Ears {
        root: Vec3::new(0.048, 0.262, -0.275),
        long_m: 0.045,
        wide_m: 0.024,
        leans: 0.3,
        back: 0.0,
    },
    eye: Vec3::new(0.038, 0.219, -0.363),
    eye_m: 0.008,
    nose: (0.196, -0.424, 0.017),
    nose_color: BLACK,
    tail: &[
        (0.2, 0.18, 0.03, 0.03),
        (0.18, 0.24, 0.042, 0.042),
        (0.14, 0.31, 0.042, 0.042),
        (0.11, 0.38, 0.034, 0.034),
        (0.1, 0.44, 0.012, 0.012),
    ],
    tail_up_rad: 0.4,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.055, 0.17, -0.13),
        bend: (0.08, 0.0),
        top: (0.026, 0.036),
        middle: (0.016, 0.018),
        foot: (0.017, 0.026),
    },
    hind: Leg {
        joint: Vec3::new(0.065, 0.18, 0.12),
        bend: (0.095, 0.03),
        top: (0.035, 0.055),
        middle: (0.017, 0.02),
        foot: (0.018, 0.034),
    },
    feeds_rad: 0.6,
    feeds_share: 0.65,
    carries_low: 0.2,
    wary_m: 14.0,
    sits_share: 0.0,
    coat: raccoon_coat,
};

fn bobcat_coat(skin: Skin) -> [f32; 4] {
    let spotted = |color: [f32; 4]| mixed(color, shade(skin.color, 0.3), spots(&skin, 11.0));
    match skin.on {
        On::Trunk => mixed(spotted(skin.color), WHITE, under(&skin)),
        On::Head if skin.at.z < -0.375 => WHITE,
        On::Head => mixed(skin.color, WHITE, under(&skin)),
        // Black behind, with tufts.
        On::Ear if skin.out.z > 0.0 || skin.at.y > 0.6 => BLACK,
        On::Ear => WHITE,
        On::Tail if skin.at.z > 0.37 => BLACK,
        On::Leg => spotted(shade(skin.color, 0.95)),
        On::Tail => skin.color,
    }
}

/// A bobcat.
const BOBCAT: Build = Build {
    made_m: Vec3::new(0.24, 0.6, 0.85),
    way: Way::Gallops,
    trunk: &[
        (0.41, -0.25, 0.025, 0.035),
        (0.41, -0.21, 0.065, 0.085),
        (0.4, -0.12, 0.085, 0.105),
        (0.4, 0.02, 0.085, 0.1),
        (0.425, 0.16, 0.085, 0.095),
        (0.44, 0.25, 0.075, 0.085),
        (0.43, 0.3, 0.03, 0.04),
    ],
    neck_at: (0.43, -0.2),
    neck: &[
        (0.42, -0.15, 0.065, 0.075),
        (0.45, -0.23, 0.06, 0.07),
        (0.475, -0.28, 0.055, 0.055),
    ],
    head: &[
        (0.505, -0.25, 0.035, 0.035),
        (0.505, -0.28, 0.072, 0.064),
        (0.495, -0.33, 0.076, 0.062),
        (0.48, -0.37, 0.045, 0.04),
        (0.472, -0.4, 0.032, 0.028),
        (0.472, -0.413, 0.016, 0.016),
    ],
    ears: Ears {
        root: Vec3::new(0.042, 0.545, -0.29),
        long_m: 0.075,
        wide_m: 0.026,
        leans: 0.15,
        back: 0.0,
    },
    eye: Vec3::new(0.034, 0.51, -0.367),
    eye_m: 0.0085,
    nose: (0.483, -0.413, 0.016),
    nose_color: PINK,
    tail: &[
        (0.46, 0.27, 0.022, 0.022),
        (0.45, 0.33, 0.022, 0.024),
        (0.42, 0.39, 0.02, 0.022),
        (0.4, 0.42, 0.009, 0.01),
    ],
    tail_up_rad: 0.4,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.055, 0.37, -0.16),
        bend: (0.18, 0.0),
        top: (0.034, 0.05),
        middle: (0.022, 0.026),
        foot: (0.026, 0.036),
    },
    hind: Leg {
        joint: Vec3::new(0.055, 0.41, 0.2),
        bend: (0.23, 0.06),
        top: (0.042, 0.075),
        middle: (0.021, 0.026),
        foot: (0.025, 0.038),
    },
    feeds_rad: 0.8,
    feeds_share: 0.1,
    carries_low: 0.45,
    wary_m: 50.0,
    sits_share: 0.0,
    coat: bobcat_coat,
};

/// The coat of a fawn: rows of white spots over its back until the autumn.
fn fawn_coat(skin: Skin) -> [f32; 4] {
    let coat = deer_coat(skin);
    if skin.on == On::Trunk && skin.at.y > 0.78 && skin.out.y > -0.3 {
        return mixed(coat, WHITE, spots(&skin, 7.5) * 0.8);
    }
    coat
}

/// A fawn, which is made as large as a deer and drawn smaller.
const FAWN: Build = Build {
    coat: fawn_coat,
    feeds_share: 0.35,
    ..DEER
};

/// Darker than this a cat is black all over, or with a white breast and white feet if there
/// is more blue than red in it; lighter than that it is white. Any other has stripes.
const DARK_CAT: f32 = 0.06;
const WHITE_CAT: f32 = 0.6;

fn cat_coat(skin: Skin) -> [f32; 4] {
    let color = skin.color;
    let [red, _, blue, _] = color;
    if skin.on == On::Ear && skin.out.z < 0.0 {
        return mixed(color, PINK, 0.6);
    }
    if red < DARK_CAT {
        let is_white = match skin.on {
            On::Leg => skin.at.y < 0.12,
            On::Trunk => under(&skin) > 0.5 || skin.at.z < -0.225,
            On::Head => skin.at.y < 0.5 && skin.at.z < -0.24,
            _ => false,
        };
        return if blue > red && is_white { WHITE } else { color };
    }
    if red > WHITE_CAT {
        return color;
    }
    // Across the trunk and round the legs and the tail.
    let along = match skin.on {
        On::Leg => skin.at.y,
        _ => skin.at.z + skin.at.y * 0.25,
    };
    let bar = ((along * 70.0 + (skin.at.y * 23.0).sin() * 0.8).sin() * 2.0).clamp(0.0, 1.0);
    let striped = mixed(color, shade(color, 0.35), bar * 0.8);
    match skin.on {
        On::Head if skin.at.z < -0.375 => WHITE,
        On::Head if skin.at.y < 0.52 => mixed(color, WHITE, under(&skin)),
        _ => mixed(striped, PALE, under(&skin) * 0.8),
    }
}

/// A house cat. It is made as large as a bobcat and drawn half as large.
const CAT: Build = Build {
    made_m: Vec3::new(0.24, 0.6, 1.1),
    ears: Ears {
        root: Vec3::new(0.042, 0.545, -0.29),
        long_m: 0.06,
        wide_m: 0.028,
        leans: 0.2,
        back: 0.0,
    },
    trunk: &[
        (0.41, -0.25, 0.025, 0.035),
        (0.41, -0.21, 0.058, 0.075),
        (0.4, -0.12, 0.078, 0.095),
        (0.4, 0.02, 0.085, 0.098),
        (0.41, 0.16, 0.08, 0.09),
        (0.425, 0.25, 0.066, 0.078),
        (0.43, 0.3, 0.025, 0.035),
    ],
    tail: &[
        (0.455, 0.27, 0.022, 0.024),
        (0.45, 0.38, 0.021, 0.022),
        (0.47, 0.5, 0.02, 0.021),
        (0.53, 0.6, 0.019, 0.02),
        (0.6, 0.66, 0.017, 0.018),
        (0.63, 0.69, 0.007, 0.008),
    ],
    tail_up_rad: 0.2,
    feeds_rad: 0.9,
    feeds_share: 0.08,
    carries_low: 0.1,
    wary_m: 9.0,
    sits_share: 0.6,
    coat: cat_coat,
    ..BOBCAT
};

fn mountain_lion_coat(skin: Skin) -> [f32; 4] {
    match skin.on {
        On::Trunk => mixed(skin.color, WHITE, under(&skin) * 0.7),
        On::Head if skin.at.z < -0.82 => WHITE,
        On::Head => mixed(skin.color, WHITE, under(&skin) * 0.7),
        On::Ear if skin.out.z > 0.0 => BLACK,
        On::Tail if skin.at.z > 0.93 => BLACK,
        _ => skin.color,
    }
}

/// A mountain lion.
const MOUNTAIN_LION: Build = Build {
    made_m: Vec3::new(0.36, 0.95, 2.1),
    way: Way::Gallops,
    trunk: &[
        (0.64, -0.55, 0.04, 0.06),
        (0.64, -0.49, 0.1, 0.135),
        (0.62, -0.34, 0.135, 0.17),
        (0.61, -0.08, 0.13, 0.155),
        (0.64, 0.16, 0.125, 0.14),
        (0.66, 0.31, 0.115, 0.135),
        (0.64, 0.4, 0.045, 0.06),
    ],
    neck_at: (0.67, -0.46),
    neck: &[
        (0.65, -0.38, 0.1, 0.12),
        (0.69, -0.52, 0.092, 0.11),
        (0.73, -0.62, 0.08, 0.085),
    ],
    head: &[
        (0.785, -0.58, 0.045, 0.045),
        (0.785, -0.63, 0.092, 0.08),
        (0.77, -0.72, 0.096, 0.08),
        (0.745, -0.79, 0.062, 0.055),
        (0.732, -0.85, 0.046, 0.042),
        (0.732, -0.872, 0.024, 0.024),
    ],
    ears: Ears {
        root: Vec3::new(0.062, 0.845, -0.65),
        long_m: 0.072,
        wide_m: 0.036,
        leans: 0.25,
        back: 0.0,
    },
    eye: Vec3::new(0.047, 0.79, -0.782),
    eye_m: 0.011,
    nose: (0.748, -0.872, 0.026),
    nose_color: PINK,
    tail: &[
        (0.68, 0.35, 0.045, 0.045),
        (0.58, 0.5, 0.036, 0.036),
        (0.42, 0.65, 0.033, 0.033),
        (0.32, 0.8, 0.032, 0.032),
        (0.31, 0.93, 0.034, 0.034),
        (0.36, 1.05, 0.016, 0.016),
    ],
    tail_up_rad: 0.35,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.09, 0.56, -0.4),
        bend: (0.28, 0.0),
        top: (0.056, 0.085),
        middle: (0.036, 0.042),
        foot: (0.044, 0.062),
    },
    hind: Leg {
        joint: Vec3::new(0.09, 0.61, 0.26),
        bend: (0.36, 0.09),
        top: (0.066, 0.12),
        middle: (0.034, 0.042),
        foot: (0.042, 0.062),
    },
    feeds_rad: 0.7,
    feeds_share: 0.05,
    carries_low: 0.5,
    wary_m: 80.0,
    sits_share: 0.0,
    coat: mountain_lion_coat,
};

fn skunk_coat(skin: Skin) -> [f32; 4] {
    match skin.on {
        // Two stripes from the neck, with black between them.
        On::Trunk if skin.out.y > 0.35 && skin.at.x.abs() > 0.018 && skin.at.x.abs() < 0.06 => {
            WHITE
        }
        On::Head if skin.at.z > -0.24 && skin.out.y > 0.4 => WHITE,
        On::Head if skin.at.x.abs() < 0.008 && skin.out.y > 0.5 => WHITE,
        On::Tail if skin.at.x.abs() > 0.02 || skin.at.y > 0.3 => WHITE,
        _ => skin.color,
    }
}

/// A striped skunk.
const SKUNK: Build = Build {
    made_m: Vec3::new(0.2, 0.34, 0.68),
    way: Way::Gallops,
    trunk: &[
        (0.12, -0.18, 0.022, 0.026),
        (0.13, -0.14, 0.05, 0.052),
        (0.14, -0.05, 0.068, 0.068),
        (0.15, 0.06, 0.082, 0.082),
        (0.145, 0.14, 0.076, 0.076),
        (0.13, 0.19, 0.03, 0.035),
    ],
    neck_at: (0.135, -0.14),
    neck: &[
        (0.135, -0.1, 0.045, 0.048),
        (0.13, -0.17, 0.042, 0.044),
        (0.125, -0.21, 0.036, 0.036),
    ],
    head: &[
        (0.13, -0.19, 0.022, 0.022),
        (0.13, -0.22, 0.041, 0.037),
        (0.122, -0.26, 0.036, 0.033),
        (0.11, -0.3, 0.018, 0.018),
        (0.106, -0.325, 0.009, 0.01),
    ],
    ears: Ears {
        root: Vec3::new(0.03, 0.15, -0.22),
        long_m: 0.02,
        wide_m: 0.013,
        leans: 0.3,
        back: 0.0,
    },
    eye: Vec3::new(0.023, 0.128, -0.277),
    eye_m: 0.005,
    nose: (0.109, -0.327, 0.012),
    nose_color: [0.06, 0.045, 0.045, 1.0],
    // It stands up over the back like a plume.
    tail: &[
        (0.15, 0.17, 0.022, 0.022),
        (0.2, 0.225, 0.045, 0.05),
        (0.26, 0.25, 0.062, 0.062),
        (0.305, 0.265, 0.05, 0.05),
        (0.335, 0.28, 0.014, 0.014),
    ],
    tail_up_rad: 0.2,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.04, 0.095, -0.1),
        bend: (0.042, 0.0),
        top: (0.018, 0.026),
        middle: (0.012, 0.013),
        foot: (0.013, 0.02),
    },
    hind: Leg {
        joint: Vec3::new(0.05, 0.1, 0.11),
        bend: (0.05, 0.018),
        top: (0.025, 0.04),
        middle: (0.013, 0.015),
        foot: (0.014, 0.024),
    },
    feeds_rad: 0.45,
    feeds_share: 0.8,
    carries_low: 0.4,
    wary_m: 6.0,
    sits_share: 0.0,
    coat: skunk_coat,
};

fn opossum_coat(skin: Skin) -> [f32; 4] {
    match skin.on {
        On::Trunk if skin.out.y > 0.8 => shade(skin.color, 0.6),
        On::Head if skin.at.z < -0.2 => WHITE,
        On::Ear | On::Leg if skin.at.y > 0.025 => BLACK,
        On::Leg | On::Tail => PINK,
        _ => skin.color,
    }
}

/// A Virginia opossum.
const OPOSSUM: Build = Build {
    made_m: Vec3::new(0.2, 0.27, 0.78),
    way: Way::Gallops,
    trunk: &[
        (0.15, -0.2, 0.025, 0.03),
        (0.155, -0.16, 0.058, 0.062),
        (0.165, -0.06, 0.078, 0.08),
        (0.17, 0.05, 0.086, 0.086),
        (0.16, 0.12, 0.074, 0.076),
        (0.145, 0.165, 0.028, 0.034),
    ],
    neck_at: (0.155, -0.16),
    neck: &[
        (0.155, -0.12, 0.05, 0.054),
        (0.155, -0.18, 0.046, 0.05),
        (0.155, -0.22, 0.04, 0.042),
    ],
    head: &[
        (0.16, -0.2, 0.026, 0.026),
        (0.16, -0.23, 0.046, 0.042),
        (0.15, -0.28, 0.038, 0.036),
        (0.136, -0.33, 0.02, 0.021),
        (0.128, -0.375, 0.011, 0.012),
        (0.127, -0.383, 0.006, 0.007),
    ],
    ears: Ears {
        root: Vec3::new(0.034, 0.188, -0.225),
        long_m: 0.036,
        wide_m: 0.02,
        leans: 0.5,
        back: 0.0,
    },
    eye: Vec3::new(0.025, 0.157, -0.298),
    eye_m: 0.0065,
    nose: (0.13, -0.386, 0.013),
    nose_color: PINK,
    tail: &[
        (0.15, 0.15, 0.02, 0.02),
        (0.1, 0.2, 0.014, 0.014),
        (0.045, 0.26, 0.011, 0.011),
        (0.018, 0.33, 0.009, 0.009),
        (0.014, 0.39, 0.004, 0.004),
    ],
    tail_up_rad: 0.2,
    wags: false,
    fore: Leg {
        joint: Vec3::new(0.045, 0.12, -0.12),
        bend: (0.055, 0.0),
        top: (0.02, 0.028),
        middle: (0.012, 0.013),
        foot: (0.013, 0.021),
    },
    hind: Leg {
        joint: Vec3::new(0.05, 0.125, 0.1),
        bend: (0.065, 0.02),
        top: (0.026, 0.042),
        middle: (0.013, 0.015),
        foot: (0.014, 0.025),
    },
    feeds_rad: 0.45,
    feeds_share: 0.7,
    carries_low: 0.3,
    wary_m: 9.0,
    sits_share: 0.0,
    coat: opossum_coat,
};

fn rat_coat(skin: Skin) -> [f32; 4] {
    match skin.on {
        On::Trunk if skin.out.y > 0.7 => shade(skin.color, 0.75),
        On::Ear | On::Leg | On::Tail => shade(PINK, 0.6),
        _ => skin.color,
    }
}

/// A brown rat, which is much like a small opossum with larger ears.
const RAT: Build = Build {
    made_m: Vec3::new(0.2, 0.256, 0.74),
    ears: Ears {
        root: Vec3::new(0.034, 0.19, -0.235),
        long_m: 0.05,
        wide_m: 0.032,
        leans: 0.7,
        back: 0.1,
    },
    head: &[
        (0.155, -0.2, 0.03, 0.03),
        (0.152, -0.23, 0.044, 0.04),
        (0.142, -0.27, 0.036, 0.034),
        (0.13, -0.31, 0.02, 0.021),
        (0.124, -0.335, 0.011, 0.012),
        (0.123, -0.342, 0.006, 0.007),
    ],
    eye: Vec3::new(0.028, 0.155, -0.283),
    nose: (0.126, -0.345, 0.01),
    wary_m: 5.0,
    coat: rat_coat,
    ..OPOSSUM
};

#[cfg(test)]
mod tests {
    use super::super::four_legged::LimbPart;
    use super::super::{Motion, beast_parts, push_beast};
    use super::*;
    use crate::beasts::steps_along;
    use ow_port_render::MeshData;
    use ow_session::NetId;

    /// Each kind, and how much of the size it is made at the least of it is.
    const KINDS: [(StandIn, f32); 12] = [
        (StandIn::Deer, 1.0),
        (StandIn::Deer, 0.6),
        (StandIn::Coyote, 1.0),
        (StandIn::Dog, 1.0),
        (StandIn::Rabbit, 1.0),
        (StandIn::Raccoon, 1.0),
        (StandIn::Bobcat, 1.0),
        (StandIn::Bobcat, 0.5),
        (StandIn::MountainLion, 1.0),
        (StandIn::Skunk, 1.0),
        (StandIn::Opossum, 1.0),
        (StandIn::Rat, 1.0),
    ];

    /// The build of one of them, and the size it is drawn at.
    fn drawn((kind, share): (StandIn, f32)) -> (&'static Build, Vec3) {
        let large = of(kind, Vec3::new(9.0, 9.0, 9.0)).unwrap().made_m;
        let build = of(kind, large * share).unwrap();
        (build, build.made_m * share)
    }
    const GREY: [f32; 4] = [0.3, 0.3, 0.3, 1.0];

    /// Checks that the triangles of a mesh face the way its normals do.
    fn faces_out(mesh: &MeshData) {
        assert_eq!(mesh.validate(), Ok(()));
        let at = |index: &u32| Vec3::from_array(mesh.positions[*index as usize]);
        let normal = |index: &u32| Vec3::from_array(mesh.normals[*index as usize]);
        for [a, b, c] in mesh.indices.as_chunks::<3>().0 {
            let face = (at(b) - at(a)).cross(at(c) - at(a));
            let out = normal(a) + normal(b) + normal(c);
            assert!(face.dot(out) >= -1e-6, "{:?} {out:?}", at(a));
        }
    }

    /// Every place of the skin of an animal of a kind that holds itself so.
    fn whole(kind: StandIn, size: Vec3, motion: &Motion) -> Vec<Vec3> {
        let mut trunk = MeshData::default();
        assert!(push_beast(&mut trunk, kind, size, 0.0, GREY));
        faces_out(&trunk);
        let mut places: Vec<Vec3> = trunk
            .positions
            .iter()
            .map(|at| Vec3::from_array(*at))
            .collect();
        for (part, at) in beast_parts(kind, size, GREY, motion) {
            let mesh = part.mesh(GREY);
            faces_out(&mesh);
            places.extend(mesh.positions.iter().map(|place| {
                let place = Vec3::from_array(*place).mul_elements(at.scale);
                at.translation.as_vec3() + at.rotation.rotate(place)
            }));
        }
        places
    }

    #[test]
    fn each_is_as_large_as_it_is_said_and_stands_on_the_ground() {
        for made in KINDS {
            let (kind, (_, size)) = (made.0, drawn(made));
            for size in [size, size * 0.95] {
                let mut motion = Motion::new(NetId(1));
                motion.clock_s = 0.0;
                let places = whole(kind, size, &motion);
                let far = |of: fn(&Vec3) -> f32| {
                    let along = places.iter().map(of);
                    along.fold((f32::MAX, f32::MIN), |(low, high), at| {
                        (low.min(at), high.max(at))
                    })
                };
                let ((low, high), (ahead, behind)) = (far(|at| at.y), far(|at| at.z));
                let wide = far(|at| at.x).1 * 2.0;
                assert!(low.abs() < size.y * 0.03, "{kind:?} stands at {low}");
                assert!(
                    (0.85..1.12).contains(&(high / size.y)),
                    "{kind:?} is {high} high"
                );
                let long = (behind - ahead) / size.z;
                assert!((0.85..1.1).contains(&long), "{kind:?} is {long} as long");
                assert!(
                    (0.6..1.75).contains(&(wide / size.x)),
                    "{kind:?} is {wide} wide"
                );
            }
        }
    }

    #[test]
    fn each_can_feed_near_the_ground_and_never_puts_its_head_in_it() {
        for made in KINDS {
            let (kind, (_, size)) = (made.0, drawn(made));
            let mut motion = Motion::new(NetId(1));
            motion.lowered = 1.0;
            let parts = beast_parts(kind, size, GREY, &motion);
            let (part, at) = parts[0];
            let make = Make::of(kind, size).unwrap();
            assert_eq!(part, super::super::BeastPart::Limb(make, LimbPart::Head));
            let mesh = part.mesh(GREY);
            let low = mesh
                .positions
                .iter()
                .map(|place| {
                    let place = Vec3::from_array(*place).mul_elements(at.scale);
                    at.translation.as_vec3().y + at.rotation.rotate(place).y
                })
                .fold(f32::MAX, f32::min);
            assert!(
                (0.0..size.y * 0.5).contains(&low),
                "{kind:?} feeds at {low}"
            );
        }
    }

    #[test]
    fn a_foot_on_the_ground_stays_where_it_is_set_down() {
        for made in KINDS {
            let (kind, (build, size)) = (made.0, drawn(made));
            let leg_m = build.leg_m(size);
            let soles = |motion: &Motion| {
                let parts = build.limbs(size, motion);
                let sole = |index: usize, leg: &super::super::four_legged::Leg| {
                    let (_, at) = parts[index];
                    let down = Vec3::Y * -(leg.joint.y - leg.bend.0) * at.scale.y;
                    at.translation.as_vec3() + at.rotation.rotate(down)
                };
                let soles = [
                    sole(3, &build.hind),
                    sole(5, &build.fore),
                    sole(7, &build.hind),
                    sole(9, &build.fore),
                ];
                (soles, build.posed(size, motion))
            };
            for as_horse_m_s in [1.3, 4.0, 9.0] {
                let speed_m_s = as_horse_m_s * (leg_m / 1.16).sqrt();
                let (low_m, high_m, slid) = steps_along((kind, size), speed_m_s, soles);
                assert!(
                    low_m > -0.03 * leg_m,
                    "{kind:?} goes {low_m} m under the ground"
                );
                assert!(high_m > 0.04 * leg_m, "{kind:?} lifts its feet {high_m} m");
                assert!(
                    slid < 0.06,
                    "{kind:?} slides {slid} of its way at {speed_m_s}"
                );
            }
        }
    }

    #[test]
    fn a_cat_sits_on_its_haunches_with_its_front_feet_on_the_ground() {
        let (build, size) = drawn((StandIn::Bobcat, 0.5));
        let mut motion = Motion::new(NetId(1));
        motion.sat = 1.0;
        let whole = build.posed(size, &motion);
        let place = |at: Vec3| whole.translation.as_vec3() + whole.rotation.rotate(at);
        for (part, at) in build.limbs(size, &motion) {
            let mesh = build.part(part, GREY);
            let low = mesh.positions.iter().map(|skin| {
                let skin = Vec3::from_array(*skin).mul_elements(at.scale);
                place(at.translation.as_vec3() + at.rotation.rotate(skin)).y
            });
            let low = low.fold(f32::MAX, f32::min);
            assert!(low > -0.02, "{part:?} is {low} m under the ground");
            if part == LimbPart::ForeLower {
                assert!(low < 0.02, "a front foot is {low} m up");
            }
            if part == LimbPart::Head {
                assert!(low > size.y * 0.5, "its head is at {low}");
            }
        }
    }
}
