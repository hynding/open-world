//! What is worn on the feet, and the feet themselves.
//!
//! Each is made under an ankle at the origin, the toes towards -Z, and stands on the ground
//! [`ANKLE_M`] under it.

use super::form::{PLAIN, push_form};
use super::mesh::{ANKLE_M, WHITE, push_blob};
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::Footwear;

/// What a sole is of, and a dark one of leather or thick rubber.
const SOLE: [f32; 4] = [0.45, 0.43, 0.42, 1.0];
const DARK_SOLE: [f32; 4] = [0.16, 0.14, 0.13, 1.0];
/// How high a high heel lifts the back of a foot, in metres, and the height nothing is lifted at.
const LIFTS_M: f32 = 0.042;
const LIFTS_BELOW_M: f32 = 0.03;

/// The rings of something round a foot, from the top down: the height of each, how far behind the
/// ankle its middle is, and half its width and length, in metres.
type Rings<'a> = &'a [(f32, f32, f32, f32)];

fn upper(mesh: &mut MeshData, rings: Rings<'_>, laced: bool) {
    push_form(mesh, (16, 2), rings, WHITE, |place| {
        // The laces, over the instep.
        let is_laced = laced && place.behind < -0.8 && (-0.035..0.0).contains(&place.up_m);
        (0.0, if is_laced { 1.7 } else { 1.0 })
    });
}

/// A sole so thick under a shoe so long and wide, half of each, in metres.
fn sole(mesh: &mut MeshData, thick_m: f32, (wide_m, long_m): (f32, f32), color: [f32; 4]) {
    let top_m = thick_m - ANKLE_M;
    push_form(
        mesh,
        (16, 1),
        &[
            (top_m + 0.002, -0.055, wide_m - 0.001, long_m - 0.002),
            (top_m - 0.004, -0.055, wide_m, long_m),
            (-ANKLE_M, -0.055, wide_m - 0.002, long_m - 0.003),
        ],
        color,
        |_| PLAIN,
    );
}

/// Adds what is worn: nothing for a bare foot.
pub(super) fn push_shoe(mesh: &mut MeshData, footwear: Footwear) {
    match footwear {
        Footwear::Trainers => {
            let sole_m = 0.022 - ANKLE_M;
            upper(
                mesh,
                &[
                    (0.03, 0.004, 0.036, 0.042),
                    (0.005, 0.002, 0.042, 0.054),
                    (-0.012, -0.03, 0.045, 0.09),
                    (-0.03, -0.05, 0.047, 0.125),
                    (sole_m, -0.055, 0.049, 0.137),
                ],
                true,
            );
            sole(mesh, 0.022, (0.054, 0.145), SOLE);
        }
        Footwear::Leather => {
            upper(
                mesh,
                &[
                    (0.022, 0.004, 0.037, 0.044),
                    (0.0, 0.0, 0.041, 0.056),
                    (-0.022, -0.036, 0.042, 0.1),
                    (-0.042, -0.058, 0.044, 0.136),
                    (0.012 - ANKLE_M, -0.06, 0.046, 0.147),
                ],
                false,
            );
            sole(mesh, 0.012, (0.049, 0.152), DARK_SOLE);
        }
        Footwear::Boots => {
            upper(
                mesh,
                &[
                    // No higher and no wider than stays in a trouser leg at every step.
                    (0.08, 0.006, 0.041, 0.047),
                    (0.04, 0.004, 0.042, 0.051),
                    (0.008, 0.0, 0.046, 0.06),
                    (-0.012, -0.03, 0.05, 0.096),
                    (-0.028, -0.05, 0.052, 0.13),
                    (0.03 - ANKLE_M, -0.055, 0.053, 0.143),
                ],
                true,
            );
            sole(mesh, 0.03, (0.057, 0.15), DARK_SOLE);
        }
        Footwear::Heels => {
            upper(
                mesh,
                &[
                    (0.0, 0.006, 0.033, 0.05),
                    (-0.03, -0.03, 0.037, 0.095),
                    (-0.05, -0.055, 0.039, 0.132),
                    (0.006 - ANKLE_M, -0.058, 0.037, 0.143),
                    (-ANKLE_M, -0.058, 0.035, 0.139),
                ],
                false,
            );
            // The foot goes up over the heel, all of it in proportion, so that nothing crosses.
            for position in &mut mesh.positions {
                let back = ((position[2] + 0.1) / 0.14).clamp(0.0, 1.0);
                let share = back * back * (3.0 - 2.0 * back);
                let under = (LIFTS_BELOW_M - position[1]) / (LIFTS_BELOW_M + ANKLE_M);
                position[1] += LIFTS_M * share * under;
            }
            push_form(
                mesh,
                (10, 1),
                &[
                    (LIFTS_M - ANKLE_M + 0.006, 0.055, 0.017, 0.017),
                    (LIFTS_M * 0.5 - ANKLE_M, 0.058, 0.008, 0.008),
                    (-ANKLE_M, 0.06, 0.0065, 0.0065),
                ],
                DARK_SOLE,
                |_| PLAIN,
            );
        }
        Footwear::Sandals => {
            sole(mesh, 0.014, (0.049, 0.142), DARK_SOLE);
            let strap = Vec3::new(0.0, -0.05, -0.105);
            let size = Vec3::new(0.0465, 0.026, 0.019);
            push_blob(mesh, strap, size, WHITE, |_| 1.0);
        }
        Footwear::Bare => {}
    }
    stand(mesh);
}

/// Adds a foot with nothing on it.
pub(super) fn push_foot(mesh: &mut MeshData) {
    push_form(
        mesh,
        (16, 2),
        &[
            (0.03, 0.004, 0.033, 0.039),
            (0.0, 0.002, 0.036, 0.05),
            (-0.022, -0.028, 0.037, 0.083),
            (-0.042, -0.05, 0.041, 0.116),
            (-0.058, -0.053, 0.043, 0.127),
            (-ANKLE_M, -0.053, 0.039, 0.121),
        ],
        WHITE,
        |place| {
            // The gaps between the toes.
            let is_toes = place.behind < -0.75 && place.up_m < -0.035;
            let shade = if is_toes { 0.86 } else { 1.0 };
            (0.0, shade)
        },
    );
    stand(mesh);
}

/// Nothing goes into the ground.
fn stand(mesh: &mut MeshData) {
    for position in &mut mesh.positions {
        position[1] = position[1].max(-ANKLE_M);
    }
}
