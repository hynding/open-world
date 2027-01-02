//! What people carry and wear on days that are not like others: a drum and a flag in a parade,
//! a gown at a wedding, and what children go from door to door in.
//!
//! Each is one part that goes with the chest, for somebody 1.8 m tall, in metres from between
//! the hips.

use super::mesh::{ANKLE_M, SHIN_M, THIGH_M};
use crate::car_mesh::push_face;
use crate::occasion_mesh::push_turned;
use crate::primitives::{push_box, shade};
use crate::surprise_mesh::push_sign;
use ow_agents::Cause;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::StandIn;

/// How far under the hips the ground is, in metres.
const GROUND_M: f32 = THIGH_M + SHIN_M + ANKLE_M;
const WHITE: [f32; 4] = [0.82, 0.82, 0.8, 1.0];
const RED: [f32; 4] = [0.5, 0.01, 0.04, 1.0];
const BLUE: [f32; 4] = [0.015, 0.025, 0.15, 1.0];
const BRASS: [f32; 4] = [0.6, 0.42, 0.12, 1.0];
const WOOD: [f32; 4] = [0.36, 0.23, 0.12, 1.0];
const BLACK: [f32; 4] = [0.018, 0.015, 0.024, 1.0];
const PURPLE: [f32; 4] = [0.13, 0.02, 0.19, 1.0];
const ORANGE: [f32; 4] = [0.75, 0.22, 0.01, 1.0];
const LEAF: [f32; 4] = [0.05, 0.16, 0.04, 1.0];
const NET: [f32; 4] = [0.03, 0.03, 0.035, 1.0];
const STRAW: [f32; 4] = [0.62, 0.55, 0.36, 1.0];
const ROSE: [f32; 4] = [0.75, 0.32, 0.38, 1.0];

/// Something worn or carried on such a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Costume {
    /// A drum on a strap.
    Drum,
    /// A flag on a pole held before them.
    Flag,
    /// A white gown with a veil, and flowers in the hands.
    Gown,
    /// A sheet over all of them, with holes for the eyes.
    Sheet,
    /// A pointed hat and a cloak.
    Witch,
    /// A sign on a stick, for something people want.
    Placard(Cause),
    /// The hat, the veil and the smock of somebody who keeps bees.
    Veil,
}

impl Costume {
    /// Those there are.
    #[cfg(test)]
    pub(crate) const ALL: [Self; 10] = [
        Self::Drum,
        Self::Flag,
        Self::Gown,
        Self::Sheet,
        Self::Witch,
        Self::Placard(Cause::CleanBay),
        Self::Placard(Cause::MoreTrees),
        Self::Placard(Cause::SlowStreets),
        Self::Placard(Cause::OpenLibrary),
        Self::Veil,
    ];

    /// What a figure of a kind has whose shirt is of a colour, if anything.
    pub(crate) fn of(kind: StandIn, shirt: [f32; 4]) -> Option<Self> {
        match kind {
            StandIn::Drumming => Some(Self::Drum),
            StandIn::BearingFlag => Some(Self::Flag),
            StandIn::Gowned => Some(Self::Gown),
            StandIn::Ghost => Some(Self::Sheet),
            StandIn::Witch => Some(Self::Witch),
            StandIn::Placard => Some(Self::Placard(Cause::of_color(shirt))),
            StandIn::Beekeeper => Some(Self::Veil),
            _ => None,
        }
    }

    pub(crate) fn mesh(self, mesh: &mut MeshData) {
        match self {
            Self::Drum => {
                let foot = Vec3::new(0.0, 0.0, -0.36);
                push_turned(mesh, foot, &[(0.0, 0.19), (0.22, 0.19)], 14, RED);
                for up in [-0.015, 0.2] {
                    let rim = [(up, 0.2), (up + 0.035, 0.2)];
                    push_turned(mesh, foot, &rim, 14, BRASS);
                }
                let skin = foot + Vec3::Y * 0.234;
                push_turned(mesh, skin, &[(0.0, 0.18), (0.005, 0.18)], 14, WHITE);
                push_box(
                    mesh,
                    Vec3::new(0.0, 0.33, -0.155),
                    Vec3::new(0.05, 0.4, 0.02),
                    WHITE,
                );
            }
            Self::Flag => push_flag(mesh),
            Self::Gown => {
                let skirt = [
                    (0.03 - GROUND_M, 0.46),
                    (-0.55, 0.34),
                    (-0.15, 0.225),
                    (0.1, 0.165),
                ];
                push_turned(mesh, Vec3::ZERO, &skirt, 16, WHITE);
                // The veil falls from the back of the head.
                let across = [
                    (0.86, 0.09, 0.1),
                    (0.7, 0.13, 0.16),
                    (0.35, 0.2, 0.2),
                    (-0.1, 0.25, 0.27),
                ];
                for pair in across.windows(2) {
                    let ([low, high], pale) = ([pair[1], pair[0]], shade(WHITE, 0.95));
                    let at = |(up, wide, back): (f32, f32, f32), side: f32| {
                        Vec3::new(side * wide, up, back)
                    };
                    let face = [at(low, -1.0), at(low, 1.0), at(high, 1.0), at(high, -1.0)];
                    push_face(mesh, face, pale);
                    let [a, b, c, d] = face;
                    push_face(mesh, [d, c, b, a], pale);
                }
                for flower in 0..9_u8 {
                    let at = Vec3::new(
                        f32::from(flower % 3) * 0.06 - 0.06,
                        0.14 + f32::from(flower * 5 % 4) * 0.02,
                        f32::from(flower / 3) * 0.05 - 0.4,
                    );
                    let own = [ROSE, WHITE, LEAF][usize::from(flower % 3)];
                    push_turned(mesh, at, &[(0.0, 0.02), (0.04, 0.05), (0.08, 0.02)], 6, own);
                }
            }
            Self::Sheet => {
                let falls = [
                    (0.3 - GROUND_M, 0.42),
                    (-0.2, 0.36),
                    (0.3, 0.33),
                    (0.52, 0.27),
                    (0.66, 0.17),
                    (0.84, 0.15),
                    (0.93, 0.08),
                    (0.95, 0.0),
                ];
                push_turned(mesh, Vec3::ZERO, &falls, 14, WHITE);
                for side in [-0.055, 0.055] {
                    let eye = Vec3::new(side, 0.77, -0.15);
                    push_box(mesh, eye, Vec3::new(0.045, 0.06, 0.03), BLACK);
                }
                let mouth = Vec3::new(0.0, 0.68, -0.158);
                push_box(mesh, mouth, Vec3::new(0.05, 0.035, 0.03), BLACK);
            }
            Self::Witch => {
                let gown = [(0.35 - GROUND_M, 0.33), (-0.1, 0.2), (0.08, 0.16)];
                push_turned(mesh, Vec3::ZERO, &gown, 12, PURPLE);
                push_turned(mesh, Vec3::ZERO, &[(0.06, 0.17), (0.11, 0.17)], 12, ORANGE);
                let hat = Vec3::Y * 0.83;
                push_turned(mesh, hat, &[(0.0, 0.25), (0.02, 0.25)], 14, BLACK);
                push_turned(mesh, hat, &[(0.02, 0.125), (0.07, 0.118)], 14, ORANGE);
                let point = [(0.07, 0.116), (0.25, 0.06), (0.4, 0.004)];
                push_turned(mesh, hat, &point, 14, BLACK);
            }
            Self::Placard(cause) => {
                let foot = Vec3::new(0.0, 0.0, -0.24);
                let long_m = 1.2;
                push_box(
                    mesh,
                    foot + Vec3::Y * (long_m * 0.5),
                    Vec3::new(0.03, long_m, 0.03),
                    WOOD,
                );
                let middle = foot + Vec3::Y * (long_m + 0.18);
                push_sign(mesh, cause, (middle, Vec3::new(0.78, 0.56, 0.02)));
            }
            Self::Veil => {
                let smock = [
                    (-0.42, 0.25),
                    (-0.1, 0.2),
                    (0.12, 0.185),
                    (0.5, 0.2),
                    (0.56, 0.09),
                ];
                push_turned(mesh, Vec3::ZERO, &smock, 14, WHITE);
                // The net before the face hangs from the brim to the shoulders.
                let net = [(0.55, 0.17), (0.66, 0.165), (0.83, 0.175)];
                push_turned(mesh, Vec3::ZERO, &net, 14, NET);
                let hat = Vec3::Y * 0.83;
                push_turned(mesh, hat, &[(0.0, 0.27), (0.02, 0.265)], 16, STRAW);
                push_turned(
                    mesh,
                    hat,
                    &[(0.02, 0.13), (0.1, 0.115), (0.13, 0.06)],
                    14,
                    STRAW,
                );
            }
        }
        mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
    }
}

/// A flag of thirteen stripes on a pole that leans a little ahead.
fn push_flag(mesh: &mut MeshData) {
    let foot = Vec3::new(0.0, -0.08, -0.24);
    let way = Vec3::new(0.0, 0.985, -0.17);
    const PIECES: u8 = 16;
    const LONG_M: f32 = 2.5;
    for piece in 0..PIECES {
        let along = (f32::from(piece) + 0.5) / f32::from(PIECES) * LONG_M;
        let size = Vec3::new(0.032, LONG_M / f32::from(PIECES) + 0.012, 0.032);
        push_box(mesh, foot + way * along, size, WOOD);
    }
    push_turned(
        mesh,
        foot + way * LONG_M,
        &[(0.0, 0.02), (0.05, 0.045), (0.1, 0.004)],
        8,
        BRASS,
    );
    // It hangs back from the pole beside whoever bears it, in folds.
    let (high, long) = (0.95, 1.35);
    const FOLDS: usize = 6;
    let place = |fold: usize, down: f32| {
        let back = fold as f32 / FOLDS as f32;
        let folded = if fold.is_multiple_of(2) { 0.0 } else { 0.07 };
        let sinks = back * back * 0.45;
        let top = foot + way * (LONG_M - 0.04);
        top + Vec3::new(
            0.02 + folded + back * 0.2,
            -down - sinks,
            back * long * 0.75,
        )
    };
    for fold in 0..FOLDS {
        for stripe in 0..13_u8 {
            let (from, to) = (f32::from(stripe) / 13.0, f32::from(stripe + 1) / 13.0);
            let color = if fold < 3 && stripe < 7 {
                BLUE
            } else if stripe % 2 == 0 {
                RED
            } else {
                WHITE
            };
            let face = [
                place(fold, to * high),
                place(fold + 1, to * high),
                place(fold + 1, from * high),
                place(fold, from * high),
            ];
            push_face(mesh, face, color);
            let [a, b, c, d] = face;
            push_face(mesh, [d, c, b, a], color);
        }
    }
}
