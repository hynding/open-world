//! Animals of the sea: dolphins and whales that beat their flukes up and down, sharks that
//! sweep their tails from side to side, sea lions that row with their front flippers, and
//! harbour seals that swim with their hind ones.
//!
//! A body is one smooth skin cut in four at the joints of its tail. Each part turns a little
//! more than the one before it and a little later, so that a wave runs down the body. Places
//! are shares of the size: across from the middle, up from the underside, and back from the
//! nose.

use super::Motion;
use crate::primitives::shade;
use ow_math::{Quat, Transform, Vec3, smoothstep};
use ow_port_render::MeshData;
use ow_session::StandIn;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// How many corners a ring of a body has, and how many rings are drawn for each that is given.
const SIDES: usize = 20;
const RINGS_BETWEEN: usize = 4;
/// The same for the outline of a fin.
const STATIONS_BETWEEN: usize = 4;
/// How much later each joint of a tail turns than the one before, in beats.
const LATER: f32 = 0.13;
/// How far the front of the body tips against its tail, as a share of the turn of the first
/// joint.
const HEAD_AGAINST: f32 = 0.35;
/// How much of its beat an animal keeps that hardly moves, and at how many of its lengths a
/// second it beats its tail as far as it goes.
const IDLES: f32 = 0.35;
const FULL_AT_LENGTHS_S: f32 = 1.0;
/// The slowest and the fastest a tail beats, in times a second.
const BEATS_HZ: (f32, f32) = (0.1, 2.6);
/// The rounded end a part has at a joint: where its rings are, in radians, and how wide it is
/// against the skin that covers it.
const CAP_RAD: [f32; 3] = [0.5, 1.0, 1.4];
const CAP_SHARE: f32 = 0.975;
const EYE_COLOR: [f32; 4] = [0.008, 0.008, 0.01, 1.0];

/// A ring of a body: how far back it is, half its width, and how high its underside and its
/// back are.
type Ring = (f32, f32, f32, f32);
/// A place: across, up and back.
type Place = (f32, f32, f32);

/// A fin: its front and its back edge from the root to the tip, how thick it is at the root,
/// in metres, and whether there is another on the other side.
#[derive(Debug, Clone, Copy)]
struct Fin {
    edges: &'static [(Place, Place)],
    thick_m: f32,
    is_twin: bool,
}

/// A bit of skin to be coloured.
#[derive(Debug, Clone, Copy)]
struct Skin {
    /// Where it is on the whole animal.
    at: Place,
    /// How far up it is from the underside to the back of the body there, 0 to 1.
    up: f32,
    is_fin: bool,
    /// Which way it faces up or down, -1 to 1.
    faces_up: f32,
    color: [f32; 4],
}

/// What an animal of the sea is made of.
#[derive(Debug)]
pub(super) struct Body {
    made_m: Vec3,
    rings: &'static [Ring],
    /// How far back the joints of its tail are, how far each turns, in radians, and whether
    /// they turn to the sides rather than up and down.
    joints: [f32; 3],
    /// Where they are, once that was worked out, which takes too long to do in every frame.
    joints_m: OnceLock<[Vec3; 3]>,
    bends_rad: [f32; 3],
    is_sideways: bool,
    /// Whether it has the slits of gills, and whether it comes ashore, where it lies still.
    has_gills: bool,
    comes_ashore: bool,
    /// How many times it beats its tail for each of its lengths it goes.
    beats: f32,
    on_trunk: &'static [Fin],
    /// Those behind the last joint.
    on_tail: &'static [Fin],
    /// One of the pair at its front, on its right side, and how far it goes up and down, in
    /// radians.
    flipper: Fin,
    flaps_rad: f32,
    /// How far back the eyes are, how far up the side of the head, 0 to 1, and how large, in
    /// metres.
    eye: (f32, f32, f32),
    coat: fn(Skin) -> [f32; 4],
}

/// An animal of the sea as it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Swimmer {
    Dolphin,
    Whale,
    Shark,
    SeaLion,
    HarbourSeal,
}

/// A part that moves by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SwimPart {
    /// The part of the tail behind a joint, from 0.
    Tail(u8),
    /// A front flipper, and whether it is the right one.
    Flipper(bool),
}

static DOLPHIN: Body = Body {
    made_m: Vec3::new(0.6, 0.6, 2.8),
    rings: &[
        (0.0, 0.04, 0.295, 0.35),
        (0.01, 0.075, 0.27, 0.37),
        (0.035, 0.092, 0.25, 0.38),
        (0.06, 0.112, 0.23, 0.402),
        (0.076, 0.165, 0.205, 0.475),
        (0.112, 0.235, 0.155, 0.58),
        (0.17, 0.31, 0.1, 0.645),
        (0.24, 0.38, 0.045, 0.71),
        (0.34, 0.415, 0.005, 0.752),
        (0.45, 0.405, 0.0, 0.752),
        (0.56, 0.34, 0.035, 0.715),
        (0.67, 0.25, 0.105, 0.645),
        (0.77, 0.16, 0.19, 0.575),
        (0.86, 0.085, 0.265, 0.51),
        (0.92, 0.05, 0.315, 0.462),
        (0.955, 0.03, 0.35, 0.425),
    ],
    joints: [0.6, 0.75, 0.88],
    joints_m: OnceLock::new(),
    bends_rad: [0.09, 0.16, 0.3],
    is_sideways: false,
    has_gills: false,
    comes_ashore: false,
    beats: 0.9,
    on_trunk: &[Fin {
        // It leans back, with a hollow behind it.
        edges: &[
            ((0.0, 0.7, 0.435), (0.0, 0.7, 0.575)),
            ((0.0, 0.79, 0.478), (0.0, 0.79, 0.566)),
            ((0.0, 0.9, 0.522), (0.0, 0.9, 0.572)),
            ((0.0, 0.975, 0.562), (0.0, 0.975, 0.588)),
            ((0.0, 1.0, 0.592), (0.0, 1.0, 0.6)),
        ],
        thick_m: 0.022,
        is_twin: false,
    }],
    on_tail: &[Fin {
        edges: &[
            ((0.0, 0.388, 0.895), (0.0, 0.388, 0.972)),
            ((0.1, 0.388, 0.912), (0.1, 0.388, 0.985)),
            ((0.26, 0.388, 0.94), (0.26, 0.388, 0.99)),
            ((0.4, 0.388, 0.968), (0.4, 0.388, 0.996)),
            ((0.5, 0.388, 0.995), (0.5, 0.388, 1.0)),
        ],
        thick_m: 0.018,
        is_twin: true,
    }],
    flipper: Fin {
        edges: &[
            ((0.28, 0.2, 0.225), (0.28, 0.2, 0.295)),
            ((0.37, 0.13, 0.25), (0.37, 0.13, 0.312)),
            ((0.45, 0.06, 0.285), (0.45, 0.06, 0.327)),
            ((0.5, 0.01, 0.325), (0.5, 0.01, 0.34)),
        ],
        thick_m: 0.02,
        is_twin: false,
    },
    flaps_rad: 0.12,
    eye: (0.128, 0.36, 0.013),
    coat: dolphin_coat,
};

static WHALE: Body = Body {
    made_m: Vec3::new(5.0, 2.6, 12.5),
    rings: &[
        (0.0, 0.05, 0.4, 0.5),
        (0.015, 0.095, 0.3, 0.565),
        (0.05, 0.14, 0.19, 0.67),
        (0.1, 0.185, 0.1, 0.785),
        (0.16, 0.235, 0.055, 0.86),
        (0.2, 0.26, 0.04, 0.88),
        (0.28, 0.305, 0.012, 0.945),
        (0.38, 0.325, 0.0, 0.982),
        (0.48, 0.31, 0.02, 0.985),
        (0.58, 0.265, 0.08, 0.955),
        (0.68, 0.195, 0.175, 0.89),
        (0.78, 0.125, 0.295, 0.81),
        (0.87, 0.068, 0.405, 0.72),
        (0.93, 0.04, 0.465, 0.645),
        (0.96, 0.022, 0.505, 0.595),
    ],
    joints: [0.62, 0.77, 0.885],
    joints_m: OnceLock::new(),
    bends_rad: [0.07, 0.13, 0.26],
    is_sideways: false,
    has_gills: false,
    comes_ashore: false,
    beats: 0.95,
    // No fin on its back, only knuckles along the tail.
    on_trunk: &[],
    on_tail: &[Fin {
        edges: &[
            ((0.0, 0.55, 0.9), (0.0, 0.55, 0.968)),
            ((0.07, 0.55, 0.905), (0.07, 0.55, 0.982)),
            ((0.18, 0.55, 0.926), (0.18, 0.55, 0.99)),
            ((0.29, 0.55, 0.958), (0.29, 0.55, 0.997)),
            ((0.37, 0.55, 0.993), (0.37, 0.55, 1.0)),
        ],
        thick_m: 0.15,
        is_twin: true,
    }],
    flipper: Fin {
        edges: &[
            ((0.2, 0.17, 0.215), (0.2, 0.17, 0.29)),
            ((0.28, 0.115, 0.235), (0.28, 0.115, 0.315)),
            ((0.35, 0.06, 0.27), (0.35, 0.06, 0.33)),
            ((0.4, 0.02, 0.315), (0.4, 0.02, 0.34)),
        ],
        thick_m: 0.17,
        is_twin: false,
    },
    flaps_rad: 0.14,
    eye: (0.165, 0.3, 0.05),
    coat: whale_coat,
};

static SHARK: Body = Body {
    made_m: Vec3::new(1.1, 0.8, 2.4),
    rings: &[
        (0.0, 0.012, 0.35, 0.375),
        (0.02, 0.05, 0.315, 0.4),
        (0.05, 0.095, 0.255, 0.435),
        (0.09, 0.145, 0.175, 0.485),
        (0.15, 0.195, 0.09, 0.55),
        (0.24, 0.24, 0.025, 0.615),
        (0.34, 0.255, 0.0, 0.64),
        (0.44, 0.238, 0.01, 0.625),
        (0.55, 0.19, 0.065, 0.57),
        (0.66, 0.13, 0.145, 0.495),
        (0.76, 0.082, 0.22, 0.425),
        (0.84, 0.06, 0.268, 0.385),
        (0.9, 0.05, 0.295, 0.37),
        (0.935, 0.018, 0.31, 0.4),
    ],
    joints: [0.56, 0.7, 0.83],
    joints_m: OnceLock::new(),
    bends_rad: [0.12, 0.19, 0.3],
    is_sideways: true,
    has_gills: true,
    comes_ashore: false,
    beats: 1.15,
    on_trunk: &[
        Fin {
            edges: &[
                ((0.0, 0.59, 0.345), (0.0, 0.59, 0.475)),
                ((0.0, 0.73, 0.39), (0.0, 0.73, 0.472)),
                ((0.0, 0.88, 0.432), (0.0, 0.88, 0.482)),
                ((0.0, 0.97, 0.463), (0.0, 0.97, 0.494)),
                ((0.0, 1.0, 0.487), (0.0, 1.0, 0.497)),
            ],
            thick_m: 0.03,
            is_twin: false,
        },
        // The small pair under it.
        Fin {
            edges: &[
                ((0.1, 0.13, 0.565), (0.1, 0.13, 0.62)),
                ((0.15, 0.075, 0.592), (0.15, 0.075, 0.632)),
                ((0.19, 0.045, 0.62), (0.19, 0.045, 0.638)),
            ],
            thick_m: 0.012,
            is_twin: true,
        },
    ],
    // The tail stands upright, its upper half a little longer.
    on_tail: &[
        Fin {
            edges: &[
                ((0.0, 0.34, 0.885), (0.0, 0.34, 0.955)),
                ((0.0, 0.5, 0.92), (0.0, 0.5, 0.955)),
                ((0.0, 0.68, 0.95), (0.0, 0.68, 0.977)),
                ((0.0, 0.83, 0.977), (0.0, 0.83, 0.995)),
                ((0.0, 0.92, 0.994), (0.0, 0.92, 1.0)),
            ],
            thick_m: 0.022,
            is_twin: false,
        },
        Fin {
            edges: &[
                ((0.0, 0.36, 0.885), (0.0, 0.36, 0.955)),
                ((0.0, 0.2, 0.918), (0.0, 0.2, 0.953)),
                ((0.0, 0.06, 0.947), (0.0, 0.06, 0.97)),
                ((0.0, -0.01, 0.97), (0.0, -0.01, 0.982)),
            ],
            thick_m: 0.022,
            is_twin: false,
        },
    ],
    flipper: Fin {
        edges: &[
            ((0.17, 0.165, 0.265), (0.17, 0.165, 0.375)),
            ((0.3, 0.11, 0.315), (0.3, 0.11, 0.385)),
            ((0.42, 0.06, 0.37), (0.42, 0.06, 0.415)),
            ((0.5, 0.03, 0.42), (0.5, 0.03, 0.435)),
        ],
        thick_m: 0.028,
        is_twin: false,
    },
    flaps_rad: 0.04,
    eye: (0.072, 0.58, 0.014),
    coat: shark_coat,
};

static SEA_LION: Body = Body {
    made_m: Vec3::new(1.5, 0.75, 2.1),
    rings: &[
        (0.0, 0.026, 0.7, 0.79),
        (0.025, 0.05, 0.672, 0.845),
        (0.055, 0.07, 0.655, 0.905),
        (0.09, 0.098, 0.63, 0.985),
        (0.13, 0.108, 0.585, 1.0),
        (0.18, 0.115, 0.475, 0.965),
        (0.24, 0.15, 0.315, 0.905),
        (0.32, 0.2, 0.145, 0.825),
        (0.42, 0.222, 0.045, 0.74),
        (0.53, 0.21, 0.015, 0.65),
        (0.65, 0.165, 0.045, 0.535),
        (0.76, 0.112, 0.09, 0.43),
        (0.85, 0.065, 0.135, 0.34),
        (0.91, 0.03, 0.17, 0.275),
    ],
    joints: [0.62, 0.74, 0.86],
    joints_m: OnceLock::new(),
    bends_rad: [0.03, 0.06, 0.12],
    is_sideways: false,
    has_gills: false,
    comes_ashore: true,
    beats: 0.5,
    on_trunk: &[
        // Its ears are small and lie back.
        Fin {
            edges: &[
                ((0.095, 0.835, 0.128), (0.095, 0.835, 0.14)),
                ((0.112, 0.812, 0.142), (0.112, 0.812, 0.15)),
                ((0.118, 0.79, 0.154), (0.118, 0.79, 0.157)),
            ],
            thick_m: 0.012,
            is_twin: true,
        },
    ],
    on_tail: &[Fin {
        edges: &[
            ((0.015, 0.22, 0.875), (0.015, 0.22, 0.925)),
            ((0.05, 0.215, 0.905), (0.045, 0.215, 0.965)),
            ((0.12, 0.21, 0.955), (0.09, 0.21, 0.995)),
            ((0.16, 0.205, 0.985), (0.14, 0.205, 1.0)),
        ],
        thick_m: 0.03,
        is_twin: true,
    }],
    flipper: Fin {
        edges: &[
            ((0.17, 0.2, 0.33), (0.17, 0.2, 0.45)),
            ((0.29, 0.11, 0.37), (0.28, 0.11, 0.48)),
            ((0.41, 0.045, 0.43), (0.39, 0.045, 0.515)),
            ((0.5, 0.01, 0.505), (0.48, 0.01, 0.545)),
        ],
        thick_m: 0.04,
        is_twin: false,
    },
    flaps_rad: 0.6,
    eye: (0.062, 0.62, 0.016),
    coat: sea_lion_coat,
};

/// Short and round, with no neck to speak of and hind flippers that it holds up behind it.
static HARBOUR_SEAL: Body = Body {
    made_m: Vec3::new(0.95, 0.52, 1.65),
    rings: &[
        (0.0, 0.03, 0.56, 0.68),
        (0.02, 0.07, 0.515, 0.755),
        (0.045, 0.092, 0.49, 0.83),
        (0.075, 0.125, 0.465, 0.94),
        (0.115, 0.15, 0.435, 1.0),
        (0.16, 0.156, 0.37, 0.985),
        (0.21, 0.175, 0.25, 0.925),
        (0.28, 0.235, 0.11, 0.87),
        (0.38, 0.285, 0.02, 0.85),
        (0.5, 0.29, 0.0, 0.83),
        (0.62, 0.245, 0.02, 0.76),
        (0.73, 0.175, 0.09, 0.68),
        (0.81, 0.11, 0.2, 0.62),
        (0.87, 0.06, 0.32, 0.585),
        (0.9, 0.04, 0.38, 0.57),
    ],
    joints: [0.64, 0.76, 0.86],
    joints_m: OnceLock::new(),
    bends_rad: [0.05, 0.1, 0.2],
    is_sideways: true,
    has_gills: false,
    comes_ashore: true,
    beats: 0.8,
    on_trunk: &[],
    on_tail: &[Fin {
        // The soles of its two feet are all but together.
        edges: &[
            ((0.02, 0.34, 0.875), (0.02, 0.6, 0.88)),
            ((0.05, 0.38, 0.915), (0.05, 0.68, 0.925)),
            ((0.085, 0.42, 0.95), (0.085, 0.76, 0.97)),
            ((0.12, 0.5, 0.975), (0.12, 0.8, 1.0)),
        ],
        thick_m: 0.03,
        is_twin: true,
    }],
    flipper: Fin {
        edges: &[
            ((0.21, 0.3, 0.29), (0.21, 0.26, 0.39)),
            ((0.31, 0.17, 0.315), (0.3, 0.14, 0.42)),
            ((0.4, 0.07, 0.35), (0.385, 0.05, 0.44)),
            ((0.46, 0.02, 0.395), (0.45, 0.01, 0.445)),
        ],
        thick_m: 0.032,
        is_twin: false,
    },
    flaps_rad: 0.1,
    eye: (0.062, 0.68, 0.019),
    coat: harbour_seal_coat,
};

/// A colour some share of the way from one to another.
fn mixed(from: [f32; 4], to: [f32; 4], share: f32) -> [f32; 4] {
    let share = share.clamp(0.0, 1.0);
    std::array::from_fn(|at| from[at] + (to[at] - from[at]) * share)
}

/// 0 up to one number, 1 from another on.
fn from_to(from: f32, to: f32, at: f32) -> f32 {
    smoothstep(f64::from(from), f64::from(to), f64::from(at)) as f32
}

/// Blotches over a body, -1 to 1, that are the same on every one.
fn blotches((across, up, back): Place, often: f32) -> f32 {
    let side = across.signum() * 1.7;
    let one = (back * 41.0 * often + 3.0 * (up * 9.0 * often + side).sin()).sin();
    let two = (up * 13.0 * often - back * 23.0 * often + side * 2.0).sin();
    let three = (back * 97.0 * often + up * 31.0 * often + side).sin();
    (one * two + three * 0.4) / 1.4
}

/// Grey in three tones, the darkest over its back like a cape, and pale underneath.
fn dolphin_coat(skin: Skin) -> [f32; 4] {
    let (dark, side) = (shade(skin.color, 0.62), skin.color);
    let pale = [0.62, 0.61, 0.6, 1.0];
    if skin.is_fin {
        return shade(skin.color, 0.55);
    }
    let (_, _, back) = skin.at;
    // The cape hangs lowest under the fin, and the pale of the belly ends before the tail.
    let cape = 0.74 - 0.14 * from_to(0.15, 0.45, back) + 0.2 * from_to(0.55, 0.85, back);
    let belly = 0.36 - 0.3 * from_to(0.5, 0.8, back);
    let color = mixed(side, dark, from_to(cape - 0.07, cape + 0.07, skin.up));
    let color = mixed(pale, color, from_to(belly - 0.1, belly + 0.08, skin.up));
    // The line of its mouth, and the dark about its eye.
    let mouth = 1.0 - from_to(0.03, 0.07, (skin.up - 0.44).abs());
    let on_beak = 1.0 - from_to(0.08, 0.11, back);
    mixed(color, dark, mouth * on_beak * 0.7)
}

/// Dark grey all over, mottled, with pale patches of barnacles, most of them on its head.
fn whale_coat(skin: Skin) -> [f32; 4] {
    let (_, _, back) = skin.at;
    let mottled = shade(skin.color, 1.0 + 0.35 * blotches(skin.at, 1.0));
    let crusted = [0.4, 0.38, 0.33, 1.0];
    let most = 0.5 + 0.45 * from_to(0.1, 0.6, back);
    let patch = from_to(most, most + 0.2, blotches(skin.at, 1.9));
    let color = mixed(mottled, crusted, patch * 0.8);
    if skin.is_fin {
        return mixed(color, shade(skin.color, 0.8), 0.5);
    }
    // The line of its mouth bends down before the eye.
    let line = 0.5 - 0.22 * from_to(0.05, 0.17, back);
    let mouth = 1.0 - from_to(0.02, 0.07, (skin.up - line).abs());
    let on_head = 1.0 - from_to(0.15, 0.18, back);
    mixed(color, crusted, mouth * on_head * 0.75)
}

/// Grey above and white below, with a ragged line between them and five slits of gills.
fn shark_coat(skin: Skin) -> [f32; 4] {
    let (across, up, back) = skin.at;
    let white = [0.72, 0.72, 0.7, 1.0];
    if skin.is_fin {
        // The fins at its sides are white below with black tips.
        let is_level = across.abs() > 0.01;
        if !is_level || skin.faces_up > 0.0 {
            return shade(skin.color, 0.88);
        }
        return mixed(
            white,
            [0.03, 0.03, 0.03, 1.0],
            from_to(0.4, 0.45, across.abs()),
        );
    }
    let ragged = 0.022 * (back * 23.0).sin() + 0.012 * (back * 41.0 + up).sin();
    let line = 0.46 + ragged + 0.12 * from_to(0.7, 0.9, back) - 0.05 * from_to(0.12, 0.0, back);
    let grey = shade(skin.color, 0.8 + 0.35 * (1.0 - skin.up));
    mixed(white, grey, from_to(line - 0.03, line + 0.03, skin.up))
}

/// Brown, darker below and on its flippers, and a little lighter on its forehead and muzzle.
fn sea_lion_coat(skin: Skin) -> [f32; 4] {
    if skin.is_fin {
        return shade(skin.color, 0.45);
    }
    let (_, up, back) = skin.at;
    let lit = shade(skin.color, 0.8 + 0.5 * skin.up);
    let head = (1.0 - from_to(0.1, 0.2, back)) * from_to(0.7, 0.95, up);
    mixed(lit, shade(skin.color, 2.1), head * 0.6)
}

/// Silver grey, paler below, with dark spots that run together over its back.
fn harbour_seal_coat(skin: Skin) -> [f32; 4] {
    if skin.is_fin {
        return shade(skin.color, 0.5);
    }
    let lit = shade(skin.color, 1.25 - 0.5 * skin.up);
    let spots = from_to(0.12, 0.34, blotches(skin.at, 2.6));
    let thick = 0.35 + 0.5 * from_to(0.3, 0.9, skin.up);
    mixed(lit, shade(skin.color, 0.22), spots * thick)
}

/// The curve through the middle two of four numbers, at a share of the way between them.
fn curved([a, b, c, d]: [f32; 4], share: f32) -> f32 {
    let bends = (2.0 * a - 5.0 * b + 4.0 * c - d) + (3.0 * b - a - 3.0 * c + d) * share;
    b + 0.5 * share * ((c - a) + share * bends)
}

/// Rows of numbers with others between them on a smooth curve through them all.
fn smoothed<const N: usize>(rows: &[[f32; N]], between: usize) -> Vec<[f32; N]> {
    let at = |index: usize| rows[index.min(rows.len() - 1)];
    let mut all = Vec::with_capacity(rows.len() * between);
    for index in 0..rows.len().saturating_sub(1) {
        let four = [
            at(index.saturating_sub(1)),
            at(index),
            at(index + 1),
            at(index + 2),
        ];
        for step in 0..between {
            let share = step as f32 / between as f32;
            all.push(std::array::from_fn(|one| {
                curved(four.map(|row| row[one]), share)
            }));
        }
    }
    all.extend(rows.last());
    all
}

/// The two triangles between two rows of corners, turned so that they face as their normals do.
fn push_square(mesh: &mut MeshData, [a, b, c, d]: [u32; 4]) {
    for corners in [[a, b, d], [a, d, c]] {
        push_outward(mesh, corners);
    }
}

fn push_outward(mesh: &mut MeshData, corners: [u32; 3]) {
    let at = |from: &[[f32; 3]], index: u32| from.get(index as usize).copied();
    let [Some(a), Some(b), Some(c)] = corners.map(|index| at(&mesh.positions, index)) else {
        return;
    };
    let [a, b, c] = [a, b, c].map(Vec3::from_array);
    let out = corners
        .iter()
        .filter_map(|index| at(&mesh.normals, *index))
        .fold(Vec3::ZERO, |sum, one| sum + Vec3::from_array(one));
    let face = (b - a).cross(c - a);
    if face.length() < 1e-9 {
        return;
    }
    let [first, second, third] = corners;
    mesh.indices.extend(if face.dot(out) >= 0.0 {
        [first, second, third]
    } else {
        [first, third, second]
    });
}

impl Swimmer {
    pub(super) fn of(kind: StandIn) -> Option<Self> {
        Some(match kind {
            StandIn::Dolphin => Self::Dolphin,
            StandIn::Whale => Self::Whale,
            StandIn::Shark => Self::Shark,
            StandIn::SeaLion => Self::SeaLion,
            StandIn::HarbourSeal => Self::HarbourSeal,
            _ => return None,
        })
    }

    pub(super) fn body(self) -> &'static Body {
        match self {
            Self::Dolphin => &DOLPHIN,
            Self::Whale => &WHALE,
            Self::Shark => &SHARK,
            Self::SeaLion => &SEA_LION,
            Self::HarbourSeal => &HARBOUR_SEAL,
        }
    }
}

impl Body {
    /// A place in metres at the size it is made at, over its underside.
    fn metres(&self, (across, up, back): Place) -> Vec3 {
        Vec3::new(across, up, back - 0.5).mul_elements(self.made_m)
    }

    fn scale(&self, size: Vec3) -> Vec3 {
        let made = self.made_m;
        Vec3::new(size.x / made.x, size.y / made.y, size.z / made.z)
    }

    /// The rings of its whole skin, close together.
    fn skin(&self) -> Vec<Ring> {
        let rows: Vec<[f32; 4]> = self
            .rings
            .iter()
            .map(|&(a, b, c, d)| [a, b, c, d])
            .collect();
        smoothed(&rows, RINGS_BETWEEN)
            .into_iter()
            .map(|[a, b, c, d]| (a, b, c, d))
            .collect()
    }

    /// Where the joints of the tail are, on the line down the middle of the body.
    fn joints_m(&self) -> [Vec3; 3] {
        *self.joints_m.get_or_init(|| {
            let skin = self.skin();
            self.joints.map(|back| {
                let (_, _, low, high) = ring_at(&skin, back);
                self.metres((0.0, (low + high) * 0.5, back))
            })
        })
    }

    /// Adds the skin between two places along the body, measured from `from`. An end at a joint
    /// is rounded, so that no gap opens as the part behind it turns.
    fn push_skin(
        &self,
        mesh: &mut MeshData,
        (start, end): (f32, f32),
        from: Vec3,
        color: [f32; 4],
    ) {
        let whole = self.skin();
        let mut rings = vec![ring_at(&whole, start)];
        rings.extend(
            whole
                .iter()
                .filter(|ring| ring.0 > start + 1e-4 && ring.0 < end - 1e-4),
        );
        rings.push(ring_at(&whole, end));
        let place = |ring: Ring, corner: usize| {
            let (sin, cos) = (corner as f32 / SIDES as f32 * TAU).sin_cos();
            let (back, wide, low, high) = ring;
            (
                cos * wide,
                (low + high) * 0.5 + sin * (high - low) * 0.5,
                back,
            )
        };
        let base = mesh.positions.len() as u32;
        let mut rows = 0;
        const STEP: f32 = 0.004;
        for ring in &rings {
            let (before, after) = (
                ring_at(&whole, ring.0 - STEP),
                ring_at(&whole, ring.0 + STEP),
            );
            for corner in 0..SIDES {
                let at = place(*ring, corner);
                let along = self.metres(place(after, corner)) - self.metres(place(before, corner));
                let round = self.metres(place(*ring, corner + 1))
                    - self.metres(place(*ring, corner + SIDES - 1));
                let normal = round.cross(along).normalize_or(Vec3::Y);
                // The corners go round from the right side over the back.
                self.push_corner(mesh, at, normal, (from, color), corner);
            }
            rows += 1;
        }
        let Some(&(back, wide, low, high)) = rings.last() else {
            return;
        };
        if end < whole.last().map_or(1.0, |ring| ring.0) - 1e-4 {
            let middle = (low + high) * 0.5;
            let deep_m = (high - low) * 0.5 * self.made_m.y;
            for turn in CAP_RAD {
                let (sin, cos) = turn.sin_cos();
                let share = cos * CAP_SHARE;
                let half = (high - low) * 0.5 * share;
                let ring = (
                    back + sin * deep_m * CAP_SHARE / self.made_m.z,
                    wide * share,
                    middle - half,
                    middle + half,
                );
                for corner in 0..SIDES {
                    let (up, right) = (corner as f32 / SIDES as f32 * TAU).sin_cos();
                    let normal = Vec3::new(right * cos, up * cos, sin);
                    self.push_corner(mesh, place(ring, corner), normal, (from, color), corner);
                }
                rows += 1;
            }
        }
        let sides = SIDES as u32;
        for row in 0..rows - 1 {
            for corner in 0..sides {
                let next = (corner + 1) % sides;
                let (one, other) = (base + row * sides, base + (row + 1) * sides);
                push_square(
                    mesh,
                    [one + corner, one + next, other + corner, other + next],
                );
            }
        }
        // Both ends are closed.
        for (row, faces) in [(0, -Vec3::Z), (rows - 1, Vec3::Z)] {
            let first = base + row * sides;
            let middle = (0..sides)
                .filter_map(|corner| mesh.positions.get((first + corner) as usize))
                .fold(Vec3::ZERO, |sum, at| sum + Vec3::from_array(*at))
                * (1.0 / SIDES as f32);
            let color = mesh.colors.get(first as usize + SIDES / 4).copied();
            let index = mesh.positions.len() as u32;
            mesh.positions.push(middle.to_array());
            mesh.normals.push(faces.to_array());
            mesh.colors.push(color.unwrap_or([1.0; 4]));
            for corner in 0..sides {
                push_outward(mesh, [index, first + corner, first + (corner + 1) % sides]);
            }
        }
    }

    fn push_corner(
        &self,
        mesh: &mut MeshData,
        at: Place,
        normal: Vec3,
        (from, color): (Vec3, [f32; 4]),
        corner: usize,
    ) {
        let up = (corner as f32 / SIDES as f32 * TAU).sin() * 0.5 + 0.5;
        mesh.positions.push((self.metres(at) - from).to_array());
        mesh.normals.push(normal.to_array());
        mesh.colors.push((self.coat)(Skin {
            at,
            up,
            is_fin: false,
            faces_up: normal.y,
            color,
        }));
    }

    /// Adds a fin, and the one on the other side of a pair, measured from `from`.
    fn push_fin(&self, mesh: &mut MeshData, fin: &Fin, from: Vec3, color: [f32; 4]) {
        self.push_one_fin(mesh, fin, 1.0, from, color);
        if fin.is_twin {
            self.push_one_fin(mesh, fin, -1.0, from, color);
        }
    }

    /// Adds a fin on the right side at 1 and on the left at -1: a thin leaf, thickest behind
    /// its front edge, that thins out to its tip.
    fn push_one_fin(&self, mesh: &mut MeshData, fin: &Fin, side: f32, from: Vec3, color: [f32; 4]) {
        /// How far back over the fin its corners are, and how thick it is there.
        const ACROSS: [(f32, f32); 5] = [
            (0.0, 0.0),
            (0.12, 0.75),
            (0.35, 1.0),
            (0.7, 0.55),
            (1.0, 0.0),
        ];
        let rows: Vec<[f32; 6]> = fin
            .edges
            .iter()
            .map(|&(front, back)| [front.0, front.1, front.2, back.0, back.1, back.2])
            .collect();
        let rows = smoothed(&rows, STATIONS_BETWEEN);
        let edges = |row: &[f32; 6]| {
            let [a, b, c, d, e, f] = *row;
            ((a * side, b, c), (d * side, e, f))
        };
        let (Some(root), Some(tip)) = (rows.first().map(edges), rows.last().map(edges)) else {
            return;
        };
        let span = self.metres(tip.0) - self.metres(root.0);
        let chord = self.metres(root.1) - self.metres(root.0);
        let through = span.cross(chord).normalize_or(Vec3::Y);
        let ahead = -chord.normalize_or(Vec3::Z);
        let last = (rows.len() - 1).max(1) as f32;
        for face in [1.0, -1.0] {
            let base = mesh.positions.len() as u32;
            for (row, number) in rows.iter().zip(0_u8..) {
                let (front, back) = edges(row);
                // As thin as it is short toward the tip, but never nothing.
                let left = 1.0 - 0.85 * f32::from(number) / last;
                for (share, thick) in ACROSS {
                    let mix = |a: f32, b: f32| a + (b - a) * share;
                    let at = (
                        mix(front.0, back.0),
                        mix(front.1, back.1),
                        mix(front.2, back.2),
                    );
                    let out_m = fin.thick_m * 0.5 * thick * left;
                    let normal = (through * face + ahead * (0.35 - share).max(0.0) * 2.0)
                        .normalize_or(through * face);
                    let skin = Skin {
                        at,
                        up: 0.5,
                        is_fin: true,
                        faces_up: normal.y,
                        color,
                    };
                    let place = self.metres(at) + through * (face * out_m) - from;
                    mesh.positions.push(place.to_array());
                    mesh.normals.push(normal.to_array());
                    mesh.colors.push((self.coat)(skin));
                }
            }
            let across = ACROSS.len() as u32;
            for row in 0..rows.len() as u32 - 1 {
                for one in 0..across - 1 {
                    let first = base + row * across + one;
                    push_square(mesh, [first, first + 1, first + across, first + across + 1]);
                }
            }
        }
    }

    /// Adds a small flat round thing on both sides of the body, that looks out from it.
    fn push_eyes(&self, mesh: &mut MeshData) {
        const CORNERS: u32 = 8;
        let (back, up, large_m) = self.eye;
        let (_, wide, low, high) = ring_at(&self.skin(), back);
        let turn = (up * 2.0 - 1.0).clamp(-1.0, 1.0).asin();
        let place = (
            turn.cos() * wide,
            (low + high) * 0.5 + turn.sin() * (high - low) * 0.5,
            back,
        );
        for side in [1.0, -1.0] {
            let out = Vec3::new(turn.cos() * side, turn.sin(), -0.25).normalize_or(Vec3::X);
            let middle = self.metres((place.0 * side, place.1, place.2));
            let above = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
            let ahead = above.cross(out);
            let base = mesh.positions.len() as u32;
            let mut push = |at: Vec3, normal: Vec3| {
                mesh.positions.push(at.to_array());
                mesh.normals.push(normal.to_array());
                mesh.colors.push(EYE_COLOR);
            };
            push(middle + out * (large_m * 0.55), out);
            for corner in 0..CORNERS {
                let (sin, cos) = (corner as f32 / CORNERS as f32 * TAU).sin_cos();
                let aside = above * sin + ahead * cos;
                push(
                    middle + aside * large_m - out * (large_m * 0.2),
                    (out + aside).normalize_or(out),
                );
            }
            for corner in 0..CORNERS {
                let next = (corner + 1) % CORNERS;
                push_outward(mesh, [base, base + 1 + corner, base + 1 + next]);
            }
        }
    }

    /// Adds the slits of the gills of a shark.
    fn push_gills(&self, mesh: &mut MeshData) {
        const SLITS: usize = 5;
        const STEPS: usize = 6;
        let whole = self.skin();
        for slit in 0..SLITS {
            let back = 0.196 + slit as f32 * 0.012;
            for side in [1.0, -1.0] {
                let base = mesh.positions.len() as u32;
                for step in 0..=STEPS {
                    let share = step as f32 / STEPS as f32;
                    let turn = -0.6 + 1.0 * share;
                    // It bends forward at the top and is widest in the middle.
                    let bent = back - 0.012 * share * share;
                    let half = 0.0021 * (share * PI).sin().max(0.1);
                    let normal = Vec3::new(turn.cos() * side, turn.sin(), 0.0);
                    for along in [bent - half, bent + half] {
                        let (_, wide, low, high) = ring_at(&whole, along);
                        let at = self.metres((
                            turn.cos() * wide * side,
                            (low + high) * 0.5 + turn.sin() * (high - low) * 0.5,
                            along,
                        )) + normal * 0.006;
                        mesh.positions.push(at.to_array());
                        mesh.normals.push(normal.to_array());
                        mesh.colors.push([0.05, 0.05, 0.055, 1.0]);
                    }
                }
                for step in 0..STEPS as u32 {
                    let first = base + step * 2;
                    push_square(mesh, [first, first + 1, first + 2, first + 3]);
                }
            }
        }
    }

    /// Adds what of one of `size` does not move by itself, over its underside at `floor`.
    pub(super) fn push_trunk(&self, mesh: &mut MeshData, size: Vec3, floor: f32, color: [f32; 4]) {
        let from = mesh.positions.len();
        self.push_skin(mesh, (0.0, self.joints[0]), Vec3::ZERO, color);
        for fin in self.on_trunk {
            self.push_fin(mesh, fin, Vec3::ZERO, color);
        }
        self.push_eyes(mesh);
        if self.has_gills {
            self.push_gills(mesh);
        }
        let scale = self.scale(size);
        for at in mesh.positions.iter_mut().skip(from) {
            let [x, y, z] = *at;
            *at = [x * scale.x, y * scale.y + floor, z * scale.z];
        }
    }

    /// A part that moves, with its joint at the origin, at the size it is made at.
    pub(super) fn part(&self, part: SwimPart, color: [f32; 4]) -> MeshData {
        let mut mesh = MeshData::default();
        match part {
            SwimPart::Tail(index) => {
                let index = usize::from(index);
                let from = self.joints_m().get(index).copied().unwrap_or(Vec3::ZERO);
                let start = self.joints.get(index).copied().unwrap_or(1.0);
                let end = self.joints.get(index + 1).copied();
                let end = end.or(self.rings.last().map(|ring| ring.0)).unwrap_or(1.0);
                self.push_skin(&mut mesh, (start, end), from, color);
                if index + 1 == self.joints.len() {
                    for fin in self.on_tail {
                        self.push_fin(&mut mesh, fin, from, color);
                    }
                }
            }
            SwimPart::Flipper(is_right) => {
                let side = if is_right { 1.0 } else { -1.0 };
                self.push_one_fin(&mut mesh, &self.flipper, side, self.shoulder(side), color);
            }
        }
        mesh
    }

    /// Where a flipper hangs, on the right side at 1 and on the left at -1.
    fn shoulder(&self, side: f32) -> Vec3 {
        let Some((front, back)) = self.flipper.edges.first() else {
            return Vec3::ZERO;
        };
        let middle = (front.2 + back.2) * 0.5;
        self.metres((front.0 * side * 0.8, front.1, middle))
    }

    /// How many times a second one of `size` beats its tail at a speed, and how much of the
    /// way it goes, 0 to 1.
    pub(super) fn beat(&self, size: Vec3, speed_m_s: f32) -> (f32, f32) {
        let lengths_s = speed_m_s / size.z.max(0.1);
        let hz = (lengths_s * self.beats).clamp(BEATS_HZ.0, BEATS_HZ.1);
        // One that lies on the sand does not swim.
        let idles = if self.comes_ashore { 0.0 } else { IDLES };
        let goes = (lengths_s / FULL_AT_LENGTHS_S).min(1.0);
        (hz, idles + (1.0 - idles) * goes)
    }

    /// How far the joint with a number turns by now, in radians.
    fn turned(&self, index: usize, motion: &Motion) -> f32 {
        let bend = self.bends_rad.get(index).copied().unwrap_or(0.0);
        let when = motion.beat - index as f32 * LATER;
        bend * motion.beats * (when * TAU).sin()
    }

    /// Turned so far the way its tail beats, and bent to the side by its turning.
    fn rotation(&self, beaten_rad: f32, bent_rad: f32) -> Quat {
        if self.is_sideways {
            Quat::from_rotation_y(beaten_rad + bent_rad)
        } else {
            Quat::from_rotation_y(bent_rad) * Quat::from_rotation_x(beaten_rad)
        }
    }

    /// Where the whole of it is, from where it is said to be: its front goes against its tail.
    pub(super) fn posed(&self, motion: &Motion) -> Transform {
        let back_rad = -HEAD_AGAINST * self.turned(0, motion);
        Transform::IDENTITY.with_rotation(self.rotation(back_rad, 0.0))
    }

    /// Where the parts of one of `size` are, from its underside.
    pub(super) fn parts(&self, size: Vec3, motion: &Motion) -> [(SwimPart, Transform); 5] {
        let scale = self.scale(size);
        let placed = |at: Vec3, rotation: Quat| Transform {
            translation: at.as_dvec3(),
            rotation,
            scale,
        };
        let joints = self.joints_m().map(|at| at.mul_elements(scale));
        let joint = |index: usize| joints.get(index).copied().unwrap_or(Vec3::ZERO);
        // One that turns to the left has its tail to the left too.
        let bent_rad = -motion.turned_rad;
        let mut at = joint(0);
        let mut rotation = Quat::IDENTITY;
        let tail = [0, 1, 2].map(|index: usize| {
            if index > 0 {
                at += rotation.rotate(joint(index) - joint(index - 1));
            }
            rotation = rotation * self.rotation(self.turned(index, motion), bent_rad);
            (SwimPart::Tail(index as u8), placed(at, rotation))
        });
        let [first, second, third] = tail;
        let flapped = self.flaps_rad * motion.beats * (motion.beat * TAU + 0.8).sin();
        // A sea lion pulls its flippers down hard and brings them up to its sides again.
        let flipper = |side: f32| {
            let turned = Quat::from_rotation_z(flapped.max(0.0) * side);
            (
                SwimPart::Flipper(side > 0.0),
                placed(self.shoulder(side).mul_elements(scale), turned),
            )
        };
        [first, second, third, flipper(1.0), flipper(-1.0)]
    }
}

/// The ring of a skin so far back, between those there are.
fn ring_at(rings: &[Ring], back: f32) -> Ring {
    let (Some(first), Some(last)) = (rings.first(), rings.last()) else {
        return (back, 0.0, 0.0, 0.0);
    };
    if back <= first.0 {
        return *first;
    }
    let after = rings.iter().position(|ring| ring.0 >= back);
    let Some((one, other)) = after.and_then(|at| rings.get(at - 1).zip(rings.get(at))) else {
        return *last;
    };
    let share = (back - one.0) / (other.0 - one.0).max(1e-6);
    let mix = |a: f32, b: f32| a + (b - a) * share;
    (
        back,
        mix(one.1, other.1),
        mix(one.2, other.2),
        mix(one.3, other.3),
    )
}

#[cfg(test)]
mod tests {
    use super::super::{beast_parts, push_beast};
    use super::*;
    use ow_session::NetId;

    const KINDS: [(StandIn, Swimmer); 5] = [
        (StandIn::Dolphin, Swimmer::Dolphin),
        (StandIn::Whale, Swimmer::Whale),
        (StandIn::Shark, Swimmer::Shark),
        (StandIn::SeaLion, Swimmer::SeaLion),
        (StandIn::HarbourSeal, Swimmer::HarbourSeal),
    ];
    const GREY: [f32; 4] = [0.3, 0.3, 0.3, 1.0];

    fn still() -> Motion {
        let mut motion = Motion::new(NetId(1));
        (motion.beat, motion.beats) = (0.0, 0.0);
        motion
    }

    fn places(kind: StandIn, size: Vec3, motion: &Motion) -> Vec<Vec3> {
        let mut trunk = MeshData::default();
        assert!(push_beast(&mut trunk, kind, size, 0.0, GREY));
        assert_eq!(trunk.validate(), Ok(()));
        let own = trunk.positions.iter().map(|at| Vec3::from_array(*at));
        let mut all: Vec<Vec3> = own.collect();
        for (part, at) in beast_parts(kind, size, GREY, motion) {
            let mesh = part.mesh(GREY);
            assert_eq!(mesh.validate(), Ok(()));
            all.extend(mesh.positions.iter().map(|place| {
                let place = Vec3::from_array(*place).mul_elements(at.scale);
                at.translation.as_vec3() + at.rotation.rotate(place)
            }));
        }
        all
    }

    fn reach(places: &[Vec3], of: fn(&Vec3) -> f32) -> (f32, f32) {
        places
            .iter()
            .map(of)
            .fold((f32::MAX, f32::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            })
    }

    #[test]
    fn each_fills_the_size_it_is_said_to_have() {
        for (kind, swimmer) in KINDS {
            for size in [swimmer.body().made_m, swimmer.body().made_m * 0.7] {
                let all = places(kind, size, &still());
                let (left, right) = reach(&all, |at| at.x);
                let (low, high) = reach(&all, |at| at.y);
                let (ahead, behind) = reach(&all, |at| at.z);
                assert!((left + right).abs() < size.x * 0.02, "{kind:?}");
                assert!(((right - left) / size.x - 0.9).abs() < 0.12, "{kind:?}");
                assert!(low.abs() < size.y * 0.03, "{kind:?} {low}");
                assert!((high / size.y - 1.0).abs() < 0.03, "{kind:?} {high}");
                assert!((ahead + size.z * 0.5).abs() < size.z * 0.01, "{kind:?}");
                assert!((behind - size.z * 0.5).abs() < size.z * 0.01, "{kind:?}");
            }
        }
    }

    #[test]
    fn its_skin_faces_away_from_its_middle() {
        for (kind, swimmer) in KINDS {
            let mut skin = MeshData::default();
            let body = swimmer.body();
            body.push_skin(&mut skin, (0.0, 0.5), Vec3::ZERO, GREY);
            for (at, normal) in skin.positions.iter().zip(&skin.normals).take(SIDES * 20) {
                let (_, _, low, high) = ring_at(&body.skin(), at[2] / body.made_m.z + 0.5);
                let middle = (low + high) * 0.5 * body.made_m.y;
                let out = Vec3::new(at[0], at[1] - middle, 0.0);
                assert!(
                    out.dot(Vec3::from_array(*normal)) > 0.0,
                    "{kind:?} at {at:?}"
                );
            }
        }
    }

    #[test]
    fn a_wave_runs_down_the_tail_the_way_the_animal_swims() {
        for (kind, swimmer) in KINDS {
            let size = swimmer.body().made_m;
            let mut motion = still();
            motion.beats = 1.0;
            let mut swings = (0.0_f32, 0.0_f32);
            let rest = beast_parts(kind, size, GREY, &still());
            for step in 0..20 {
                motion.beat = step as f32 / 20.0;
                let parts = beast_parts(kind, size, GREY, &motion);
                let tail = |parts: &[(super::super::BeastPart, Transform)]| {
                    let at = &parts[2].1;
                    at.translation.as_vec3() + at.rotation.rotate(Vec3::Z * size.z * 0.12)
                };
                let off = tail(&parts) - tail(&rest);
                swings = (swings.0.max(off.x.abs()), swings.1.max(off.y.abs()));
            }
            let (most, least) = if swimmer.body().is_sideways {
                swings
            } else {
                (swings.1, swings.0)
            };
            let share = most / size.z;
            assert!(least < 1e-4, "{kind:?} {swings:?}");
            assert!((0.01..0.16).contains(&share), "{kind:?} {share}");
        }
    }

    #[test]
    fn what_comes_ashore_lies_still_there_and_the_others_never_do() {
        for (kind, swimmer) in KINDS {
            let (_, still) = swimmer.body().beat(swimmer.body().made_m, 0.0);
            assert_eq!(
                still == 0.0,
                matches!(kind, StandIn::SeaLion | StandIn::HarbourSeal)
            );
            let (hz, goes) = swimmer.body().beat(swimmer.body().made_m, 30.0);
            assert!(hz <= BEATS_HZ.1 && goes == 1.0);
        }
    }

    #[test]
    fn a_shark_that_turns_left_bends_its_tail_to_the_left() {
        let size = SHARK.made_m;
        let mut motion = still();
        motion.turned_rad = 0.15;
        let (_, at) = beast_parts(StandIn::Shark, size, GREY, &motion)[2];
        assert!(at.translation.x < -0.01);
    }
}
