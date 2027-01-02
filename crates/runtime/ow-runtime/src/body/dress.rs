//! Trunks and what is worn on them: tops of several cuts, skirts and bags. All of it is for
//! somebody 1.8 m tall, in metres from between the hips.

use super::carried::push_other_bag;
use super::form::{Own, PLAIN, Place, Ring, eased, push_form, push_form_of, refined};
use super::mesh::{WHITE, push_blob_of, squared};
use crate::primitives::push_box;
use ow_math::Vec3;
use ow_port_render::MeshData;
use ow_session::{Bag, Feature, Frame, Guise, Print, Top};

/// The trunk in a shirt, from the collar to the hem.
const TRUNK: [Ring; 12] = [
    (0.6, 0.016, 0.064, 0.064),
    (0.59, 0.016, 0.073, 0.071),
    (0.572, 0.013, 0.106, 0.078),
    (0.552, 0.01, 0.158, 0.088),
    (0.525, 0.008, 0.194, 0.097),
    (0.48, 0.004, 0.197, 0.109),
    (0.42, 0.0, 0.184, 0.117),
    (0.34, -0.004, 0.17, 0.12),
    (0.2, 0.0, 0.152, 0.108),
    (0.06, 0.004, 0.172, 0.126),
    (-0.025, 0.004, 0.186, 0.142),
    (-0.035, 0.004, 0.182, 0.138),
];
/// The same of a narrow frame.
const CURVED: [Ring; 12] = [
    (0.6, 0.016, 0.055, 0.056),
    (0.59, 0.016, 0.063, 0.062),
    (0.572, 0.013, 0.094, 0.07),
    (0.552, 0.01, 0.14, 0.079),
    (0.525, 0.008, 0.169, 0.087),
    (0.48, 0.004, 0.171, 0.097),
    (0.42, 0.001, 0.162, 0.104),
    (0.34, 0.001, 0.148, 0.103),
    (0.2, 0.0, 0.129, 0.091),
    (0.06, 0.006, 0.165, 0.12),
    (-0.025, 0.008, 0.188, 0.143),
    (-0.035, 0.008, 0.184, 0.139),
];
/// How far a heavy belly stands out before the middle, in metres.
const BELLY_M: f32 = 0.05;
/// What is under an open jacket.
const UNDER: [f32; 4] = [0.66, 0.66, 0.65, 1.0];

/// Which trunk somebody has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Trunk {
    frame: Frame,
    has_belly: bool,
}

/// What a top that is on somebody is like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Worn {
    pub(super) trunk: Trunk,
    pub(super) top: Top,
    pub(super) print: Print,
}

impl Worn {
    /// The same without what is too small to be made out from afar.
    pub(super) fn seen_afar(self) -> Self {
        let print = match self.print {
            Print::Band => Print::Band,
            Print::Halves => Print::Halves,
            _ => Print::Plain,
        };
        Self { print, ..self }
    }
}

impl Trunk {
    /// The trunk of a guise.
    pub(super) fn of(guise: &Guise) -> Self {
        Self {
            frame: guise.frame(),
            has_belly: guise.kind(Feature::Girth) >= 3,
        }
    }

    fn rings(self) -> &'static [Ring; 12] {
        match self.frame {
            Frame::Broad => &TRUNK,
            Frame::Curved => &CURVED,
        }
    }

    /// How far out before the rings the body is at a place, in metres.
    fn stands_out_m(self, place: Place) -> f32 {
        let ahead = eased(-place.behind * 1.6);
        let across = |falls: f32| (-(place.right / falls).powi(2)).exp();
        let belly = if self.has_belly {
            BELLY_M * place.between(0.46, 0.13) * place.between(-0.12, 0.1) * across(1.1)
        } else {
            0.0
        };
        let chest = match self.frame {
            Frame::Curved => {
                0.026 * place.between(0.5, 0.4) * place.between(0.27, 0.385) * across(0.72)
            }
            Frame::Broad => {
                0.004 * place.between(0.5, 0.42) * place.between(0.3, 0.4) * across(0.8)
            }
        };
        (belly + chest) * ahead
    }
}

/// Folds that hang down from the first height, where they begin, to the second, both in metres,
/// and are so many metres deep there.
pub(super) fn hanging(place: Place, (from_m, to_m): (f32, f32), deep_m: f32) -> Own {
    let share = place.between(from_m, to_m);
    let turned = place.turned_rad();
    let fold = (turned * 5.0 + place.up_m * 7.0).sin() * 0.65 + (turned * 9.0 + 1.3).sin() * 0.35;
    (fold * share * deep_m, 1.0 + fold * share * 0.12)
}

/// The folds, the seams and the shade of a shirt on the trunk.
fn shirt_folds(place: Place) -> Own {
    let (out_m, bright) = hanging(place, (0.36, 0.0), 0.0065);
    // Cloth is drawn from the shoulders towards the middle, and lies in the shade of the arms.
    let pulled = (place.up_m * 60.0 + place.right.abs() * 9.0).sin()
        * place.between(0.5, 0.42)
        * place.between(0.26, 0.36)
        * place.right.abs();
    let armpit = place.between(0.5, 0.43) * place.between(0.2, 0.4);
    let shaded = 1.0 - 0.3 * armpit * ((place.right.abs() - 0.75) * 4.0).clamp(0.0, 1.0);
    let edge = if place.up_m > 0.587 {
        (0.002, 0.84)
    } else if place.up_m < -0.012 {
        (0.0, 0.88)
    } else {
        PLAIN
    };
    (
        out_m + pulled * 0.0025 + edge.0,
        bright * (1.0 + pulled * 0.09) * shaded * edge.1,
    )
}

/// How the cloth of a top is at a place: how far out it is beside its folds, in metres, and what
/// it is of its own colour.
fn cut(worn: Worn, place: Place, right_m: f32) -> (f32, [f32; 3]) {
    let is_before = place.behind < -0.2;
    match worn.top {
        Top::Tee => (0.0, [1.0; 3]),
        Top::Sweater => {
            let is_rib = place.up_m < 0.025 || place.up_m > 0.578;
            let ribs = 1.0 - 0.14 * (place.turned_rad() * 45.0).sin().max(0.0);
            (0.004, if is_rib { [0.92 * ribs; 3] } else { [1.0; 3] })
        }
        Top::Shirt | Top::LongShirt => {
            // The edge down the front with its buttons.
            let edge = is_before && (0.013..0.017).contains(&right_m);
            (0.001, if edge { [0.7; 3] } else { [1.0; 3] })
        }
        Top::Vest => {
            // Cut out round the neck and the arms, where it sinks under the skin little by
            // little: the edge is where the two meet.
            let (aside, neck_m) = (right_m.abs(), if is_before { 0.465 } else { 0.505 });
            let neck_wide_m = 0.074;
            let under_neck_m = place.up_m
                - neck_m
                - 0.1
                    * (1.0
                        - (1.0 - (aside / neck_wide_m).min(1.0).powi(2))
                            .max(0.0)
                            .sqrt());
            let neck = under_neck_m.min(neck_wide_m - aside);
            let arms = (place.up_m - 0.395).min(aside - 0.098 - 0.9 * (0.47 - place.up_m).max(0.0));
            let over = place.up_m - 0.566;
            let past_m = neck.max(arms).max(over);
            let out_m = 0.0015 - 0.75 * past_m.clamp(-0.004, 0.03);
            let is_edge = (-0.011..0.004).contains(&past_m);
            (out_m, if is_edge { [0.86; 3] } else { [1.0; 3] })
        }
        Top::Hoodie => {
            let aside = right_m.abs();
            let is_pocket = is_before
                && (0.045..0.19).contains(&place.up_m)
                && aside < 0.115 - 0.25 * (place.up_m - 0.1).max(0.0);
            let edge = is_pocket
                && (place.up_m > 0.182 || aside > 0.098 - 0.25 * (place.up_m - 0.1).max(0.0));
            let hem = place.up_m < 0.022;
            let color = if edge || hem { [0.8; 3] } else { [1.0; 3] };
            (if is_pocket { 0.013 } else { 0.006 }, color)
        }
        Top::Jacket => {
            // Open down the front, wider at the top and at the hem.
            let open =
                0.03 + 0.1 * (place.up_m - 0.33).max(0.0) + 0.09 * (0.2 - place.up_m).max(0.0);
            let aside = right_m.abs();
            let past_m = open - aside;
            if is_before && past_m > 0.0 {
                (0.011 - 1.2 * past_m.min(0.03), [0.6; 3])
            } else if is_before && place.up_m > 0.3 && aside < open + 0.032 {
                // The lapels.
                (0.016, [1.12; 3])
            } else {
                (0.011, [1.0; 3])
            }
        }
    }
}

/// What is printed on the cloth at a place, as a share of its colour.
fn printed(print: Print, place: Place, right_m: f32) -> [f32; 3] {
    match print {
        Print::Plain => [1.0; 3],
        Print::Stripes => {
            let is_dark = (place.up_m / 0.052).rem_euclid(1.0) < 0.42 && place.up_m < 0.55;
            if is_dark { [0.28; 3] } else { [1.0; 3] }
        }
        Print::Band => {
            if (0.29..0.39).contains(&place.up_m) {
                [0.34, 0.36, 0.42]
            } else {
                [1.0; 3]
            }
        }
        Print::Picture => {
            let (across, up) = (right_m / 0.075, (place.up_m - 0.375) / 0.062);
            if place.behind > -0.3 || across.abs() > 1.0 || up.abs() > 1.0 {
                [1.0; 3]
            } else if across.powi(2) + (up - 0.2).powi(2) < 0.22 {
                // A sun over a dark hill.
                [1.35, 0.95, 0.4]
            } else if up < 0.35 * (across * 4.0).sin() - 0.25 {
                [0.12, 0.2, 0.26]
            } else {
                [0.6, 0.85, 1.05]
            }
        }
        finer => printed_finely(finer, place),
    }
}

/// What of the later prints is on the cloth at a place, as a share of its colour.
fn printed_finely(print: Print, place: Place) -> [f32; 3] {
    // How far round the trunk it is in metres, about, so that a pattern is as wide everywhere.
    let round_m = place.turned_rad() * 0.15;
    match print {
        Print::Check => {
            let is_in =
                |at_m: f32, every_m: f32, share: f32| (at_m / every_m).rem_euclid(1.0) < share;
            let bands = u8::from(is_in(place.up_m, 0.085, 0.42))
                + u8::from(is_in(round_m + 0.018, 0.085, 0.42));
            [[1.0; 3], [0.56; 3], [0.26; 3]][usize::from(bands.min(2))]
        }
        Print::Dots => {
            const APART_M: f32 = 0.056;
            let row = (place.up_m / APART_M).floor();
            let aside = if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
            let up = (place.up_m / APART_M).rem_euclid(1.0) - 0.5;
            let across = (round_m / APART_M + aside).rem_euclid(1.0) - 0.5;
            if up.hypot(across) < 0.27 {
                [2.2, 2.2, 2.1]
            } else {
                [0.8; 3]
            }
        }
        Print::Flowers => {
            const APART_M: f32 = 0.088;
            let row = (place.up_m / APART_M).floor();
            let aside = if row.rem_euclid(2.0) < 1.0 { 0.0 } else { 0.5 };
            let along = round_m / APART_M + aside;
            let up = (place.up_m / APART_M).rem_euclid(1.0) - 0.5;
            let across = along.rem_euclid(1.0) - 0.5;
            let far = up.hypot(across);
            // Five petals round a middle, and a leaf between one flower and the next.
            let petals = 0.28 + 0.1 * (up.atan2(across) * 5.0).cos();
            let which = (row * 2.0 + along.floor()).rem_euclid(3.0);
            if far < 0.1 {
                [2.0, 1.5, 0.35]
            } else if far < petals {
                match which {
                    flower if flower < 1.0 => [2.1, 2.0, 1.9],
                    flower if flower < 2.0 => [1.9, 0.7, 0.75],
                    _ => [1.8, 1.2, 0.45],
                }
            } else if far > 0.55 {
                [0.5, 0.85, 0.5]
            } else {
                [0.8; 3]
            }
        }
        Print::Halves => {
            if place.up_m > 0.36 {
                [0.3; 3]
            } else if place.up_m > 0.345 {
                [1.7; 3]
            } else {
                [1.0; 3]
            }
        }
        _ => [1.0; 3],
    }
}

/// How fine a top is made: finer where there is something on it that has edges.
fn fineness(worn: Worn) -> (usize, usize) {
    let is_plain = matches!(worn.top, Top::Tee | Top::Sweater) && worn.print == Print::Plain;
    if is_plain { (28, 3) } else { (56, 6) }
}

/// The trunk in a top.
pub(super) fn push_top(mesh: &mut MeshData, worn: Worn) {
    let (around, steps) = fineness(worn);
    let turned = |corner: usize| corner as f32 / around as f32 * std::f32::consts::TAU;
    push_form_of(
        mesh,
        (around, steps),
        worn.trunk.rings(),
        turned,
        |at, place| {
            let (folds_m, bright) = shirt_folds(place);
            let (cut_m, own) = cut(worn, place, at.x);
            let print = printed(worn.print, place, at.x);
            let way = Vec3::new(place.right, 0.0, place.behind);
            let out_m = folds_m + cut_m;
            let at = at + way * out_m - Vec3::Z * worn.trunk.stands_out_m(place);
            let color = |channel: usize| bright * own[channel] * print[channel];
            (at, [color(0), color(1), color(2), 1.0])
        },
    );
    let ahead_m = |up_m: f32| ahead_m(worn.trunk, up_m);
    match worn.top {
        Top::Shirt | Top::LongShirt => {
            push_collar(mesh, worn.trunk);
            for button in 0..6_u8 {
                let up_m = 0.52 - f32::from(button) * 0.085;
                let at = Vec3::new(0.0, up_m, ahead_m(up_m) - 0.005);
                let color = [0.45, 0.45, 0.45, 1.0];
                push_blob_of(
                    mesh,
                    (6, 4),
                    (at, Vec3::new(0.0055, 0.0055, 0.003)),
                    color,
                    |_| 1.0,
                );
            }
        }
        Top::Jacket => push_collar(mesh, worn.trunk),
        Top::Hoodie => {
            // The hood lies behind the neck and round it.
            let hood = Vec3::new(0.0, 0.575, 0.075);
            push_blob_of(
                mesh,
                (20, 12),
                (hood, Vec3::new(0.115, 0.055, 0.068)),
                WHITE,
                |way| 1.0 + 0.06 * (way.x * 7.0).sin().abs(),
            );
            push_form(
                mesh,
                (24, 2),
                &[
                    (0.612, 0.012, 0.075, 0.078),
                    (0.6, 0.01, 0.092, 0.092),
                    (0.572, 0.008, 0.108, 0.094),
                    (0.56, 0.008, 0.09, 0.08),
                ],
                WHITE,
                |_| (0.0, 0.93),
            );
            for side in [-0.028, 0.028] {
                for piece in 0..4_u8 {
                    let up_m = 0.53 - f32::from(piece) * 0.028;
                    let at = Vec3::new(side, up_m, ahead_m(up_m) - 0.011);
                    push_box(
                        mesh,
                        at,
                        Vec3::new(0.005, 0.03, 0.005),
                        [1.9, 1.9, 1.9, 1.0],
                    );
                }
            }
            mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
        }
        Top::Tee | Top::Sweater | Top::Vest => {}
    }
}

/// How far ahead of the middle the front of a trunk is at a height, in metres, as a place on the
/// Z axis.
pub(super) fn ahead_m(trunk: Trunk, up_m: f32) -> f32 {
    let rings = trunk.rings();
    let below = rings.iter().position(|ring| ring.0 <= up_m);
    let below = below.unwrap_or(rings.len() - 1).max(1);
    let (over, under) = (rings[below - 1], rings[below]);
    let share = ((over.0 - up_m) / (over.0 - under.0)).clamp(0.0, 1.0);
    let at = |ring: Ring| ring.1 - ring.3;
    let front = Place {
        up_m,
        right: 0.0,
        behind: -1.0,
    };
    at(over) + (at(under) - at(over)) * share - trunk.stands_out_m(front)
}

/// A collar turned down round the neck, open before the throat.
fn push_collar(mesh: &mut MeshData, trunk: Trunk) {
    let narrow = if trunk.frame == Frame::Curved {
        0.88
    } else {
        1.0
    };
    let ring = |up_m: f32, back_m: f32, wide_m: f32| {
        (up_m, back_m, wide_m * narrow, wide_m * narrow * 0.98)
    };
    push_form_of(
        mesh,
        (32, 2),
        &[
            ring(0.6, 0.016, 0.06),
            ring(0.632, 0.02, 0.066),
            ring(0.63, 0.02, 0.071),
            ring(0.606, 0.014, 0.088),
            ring(0.585, 0.011, 0.103),
            ring(0.582, 0.011, 0.095),
        ],
        |corner| corner as f32 / 32.0 * std::f32::consts::TAU,
        |at, place| {
            // It goes down into the shirt where it is open, as far as there is room before the
            // middle.
            let open = eased((-place.behind - 0.86) / 0.1);
            let wide_m = at.x.hypot(at.z - 0.016);
            let way = Vec3::new(place.right, 0.0, place.behind);
            let edge = if place.up_m < 0.59 { 0.86 } else { 1.0 };
            let at = at - way * (0.045_f32.min(wide_m * 0.5) * open);
            (at, [edge, edge, edge, 1.0])
        },
    );
}

/// The skin over a top that leaves the shoulders bare.
pub(super) fn push_shoulders(mesh: &mut MeshData, trunk: Trunk) {
    let rings: Vec<Ring> = trunk
        .rings()
        .iter()
        .take(7)
        .map(|(up_m, back_m, wide_m, deep_m)| {
            (up_m - 0.004, *back_m, wide_m - 0.007, deep_m - 0.007)
        })
        .collect();
    push_form_of(
        mesh,
        (32, 4),
        &rings,
        |corner| corner as f32 / 32.0 * std::f32::consts::TAU,
        |at, place| {
            // The bones over the chest.
            let aside = at.x.abs();
            let bone = (-((place.up_m - 0.545 - aside * 0.12) / 0.007).powi(2)).exp()
                * eased((aside - 0.015) / 0.02)
                * eased((0.12 - aside) / 0.03)
                * eased(-place.behind * 2.0);
            let out_m = trunk.stands_out_m(place) * 0.9 + bone * 0.003;
            let bright = 1.0 + bone * 0.05;
            (at - Vec3::Z * out_m, [bright, bright, bright, 1.0])
        },
    );
}

/// The shirt under an open jacket.
pub(super) fn push_under(mesh: &mut MeshData, trunk: Trunk) {
    push_form_of(
        mesh,
        (28, 3),
        trunk.rings(),
        |corner| corner as f32 / 28.0 * std::f32::consts::TAU,
        |at, place| {
            let (_, bright) = shirt_folds(place);
            let way = Vec3::new(place.right, 0.0, place.behind);
            let at = at - way * 0.005 - Vec3::Z * trunk.stands_out_m(place);
            let [red, green, blue, alpha] = UNDER;
            (at, [red * bright, green * bright, blue * bright, alpha])
        },
    );
}

/// A skirt to the knee that hangs from the waist, on somebody whose legs stand straight.
pub(super) fn push_skirt(mesh: &mut MeshData) {
    push_form(
        mesh,
        (40, 3),
        &[
            // Well within the hem of the top: it gets deeper with every stride.
            (0.1, 0.004, 0.13, 0.08),
            (0.09, 0.004, 0.138, 0.086),
            (0.0, 0.006, 0.162, 0.106),
            (-0.045, 0.006, 0.18, 0.134),
            (-0.14, 0.004, 0.192, 0.15),
            (-0.32, 0.0, 0.212, 0.172),
            (-0.5, 0.0, 0.232, 0.194),
            (-0.51, 0.0, 0.23, 0.192),
            // And up again inside, dark.
            (-0.5, 0.0, 0.218, 0.18),
            (-0.3, 0.0, 0.16, 0.12),
        ],
        WHITE,
        |place| {
            let turned = place.turned_rad();
            let share = place.between(0.02, -0.4);
            let pleat = (turned * 11.0).sin() * 0.7 + (turned * 17.0 + 0.8).sin() * 0.3;
            let hem = if place.up_m < -0.49 { 0.88 } else { 1.0 };
            (pleat * share * 0.011, (1.0 + pleat * share * 0.17) * hem)
        },
    );
}

/// How far the middle of a strap lies off a shirt at the least, in metres: half its thickness and
/// what a sweater or a fold takes.
const STRAP_OFF_M: f32 = 0.013;
/// How much farther out a jacket pushes it, in metres.
const OVER_JACKET_M: f32 = 0.014;
/// From which height on a strap lies on the shoulder and no longer on the chest, in metres.
const SHOULDER_M: f32 = 0.53;

/// Where a strap goes that was to go through a place: out of the trunk and what is on it.
pub(super) fn off_the_trunk(trunk: Trunk, is_over_jacket: bool, at: Vec3) -> Vec3 {
    let jacket_m = if is_over_jacket { OVER_JACKET_M } else { 0.0 };
    if at.y > SHOULDER_M {
        return at + Vec3::Y * jacket_m;
    }
    let rings = refined(trunk.rings(), 4);
    let below = rings.iter().position(|ring| ring.0 <= at.y);
    let Some((_, back_m, wide_m, deep_m)) = below.and_then(|below| rings.get(below)).copied()
    else {
        return at;
    };
    let (right, behind) = (at.x / wide_m, (at.z - back_m) / deep_m);
    let far = right.hypot(behind).max(0.001);
    let place = Place {
        up_m: at.y,
        right: right / far,
        behind: behind / far,
    };
    let way = Vec3::new(place.right, 0.0, place.behind);
    let cloth = Vec3::new(place.right * wide_m, at.y, back_m + place.behind * deep_m)
        - Vec3::Z * trunk.stands_out_m(place)
        + way * (STRAP_OFF_M + jacket_m);
    let axis = Vec3::new(0.0, at.y, back_m);
    if (cloth - axis).length() > (at - axis).length() {
        cloth
    } else {
        at
    }
}

/// Adds the two straps of a pack, over the shoulders, down the front and back under the arms.
pub(super) fn push_shoulder_straps(
    mesh: &mut MeshData,
    over: impl Fn(Vec3) -> Vec3,
    color: [f32; 4],
) {
    for side in [-1.0, 1.0] {
        let strap = [
            Vec3::new(side * 0.075, 0.5, 0.125),
            Vec3::new(side * 0.088, 0.578, 0.06),
            Vec3::new(side * 0.095, 0.587, 0.0),
            Vec3::new(side * 0.105, 0.556, -0.085),
            Vec3::new(side * 0.115, 0.48, -0.121),
            Vec3::new(side * 0.131, 0.39, -0.121),
            Vec3::new(side * 0.162, 0.31, -0.074),
            Vec3::new(side * 0.168, 0.26, 0.0),
            Vec3::new(side * 0.15, 0.225, 0.08),
            Vec3::new(side * 0.12, 0.2, 0.13),
        ]
        .map(&over);
        push_strap(mesh, &strap, Vec3::X, (0.042, 0.012), color);
    }
}

/// What is carried, on its straps, which go over the trunk and a jacket where there is one.
pub(super) fn push_bag(mesh: &mut MeshData, bag: Bag, trunk: Trunk, is_over_jacket: bool) {
    let dark = [0.6, 0.6, 0.6, 1.0];
    let over = |place: Vec3| off_the_trunk(trunk, is_over_jacket, place);
    match bag {
        Bag::Bare => {}
        Bag::Backpack => {
            let sack = (Vec3::new(0.0, 0.34, 0.185), Vec3::new(0.14, 0.205, 0.078));
            push_blob_of(mesh, (24, 16), sack, WHITE, squared);
            let pocket = (Vec3::new(0.0, 0.265, 0.25), Vec3::new(0.105, 0.095, 0.035));
            push_blob_of(mesh, (20, 12), pocket, [0.86, 0.86, 0.86, 1.0], squared);
            push_box(
                mesh,
                Vec3::new(0.0, 0.365, 0.283),
                Vec3::new(0.17, 0.006, 0.006),
                dark,
            );
            push_shoulder_straps(mesh, over, dark);
        }
        Bag::Satchel => {
            let sack = (Vec3::new(-0.225, 0.0, 0.03), Vec3::new(0.048, 0.115, 0.145));
            push_blob_of(mesh, (24, 14), sack, WHITE, squared);
            let flap = (
                Vec3::new(-0.268, 0.045, 0.03),
                Vec3::new(0.012, 0.068, 0.14),
            );
            push_blob_of(mesh, (18, 10), flap, [0.85, 0.85, 0.85, 1.0], squared);
            // One strap from the bag up over the other shoulder and down behind.
            let strap = [
                Vec3::new(-0.222, 0.1, -0.075),
                Vec3::new(-0.15, 0.2, -0.122),
                Vec3::new(-0.05, 0.33, -0.142),
                Vec3::new(0.03, 0.44, -0.138),
                Vec3::new(0.09, 0.54, -0.1),
                Vec3::new(0.115, 0.588, -0.02),
                Vec3::new(0.105, 0.575, 0.06),
                Vec3::new(0.04, 0.48, 0.12),
                Vec3::new(-0.05, 0.35, 0.128),
                Vec3::new(-0.15, 0.2, 0.125),
                Vec3::new(-0.222, 0.1, 0.12),
            ]
            .map(over);
            push_strap(mesh, &strap, Vec3::new(0.6, 0.0, 0.8), (0.032, 0.008), dark);
        }
        other => push_other_bag(mesh, other, trunk, over),
    }
    mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
}

/// A strap through places, so wide and so thick in metres, its flat side towards the body.
pub(super) fn push_strap(
    mesh: &mut MeshData,
    places: &[Vec3],
    aside: Vec3,
    (wide_m, thick_m): (f32, f32),
    color: [f32; 4],
) {
    push_ribbon(mesh, places, aside, (|_| wide_m, thick_m), color);
}

/// The same as wide at each place, by its number from 0, as `wide_m` says.
pub(super) fn push_ribbon(
    mesh: &mut MeshData,
    places: &[Vec3],
    aside: Vec3,
    (wide_m, thick_m): (impl Fn(usize) -> f32, f32),
    color: [f32; 4],
) {
    let first = mesh.positions.len() as u32;
    let first_index = mesh.indices.len();
    let last = places.len().saturating_sub(1);
    for (index, at) in places.iter().enumerate() {
        let before = places[index.saturating_sub(1)];
        let after = places[(index + 1).min(last)];
        let along = (after - before).normalize_or(Vec3::Y);
        // Out from the middle of the body.
        let middle = Vec3::new(0.0, at.y.min(0.5), 0.0);
        let out = *at - middle;
        let across = along.cross(out).normalize_or(aside);
        let out = across.cross(along).normalize_or(Vec3::Z);
        let out = if out.dot(*at - middle) < 0.0 {
            -out
        } else {
            out
        };
        for (way, over) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let corner = *at + across * (way * wide_m(index) * 0.5) + out * (over * thick_m * 0.5);
            mesh.positions.push(corner.to_array());
            mesh.normals.push(out.to_array());
            mesh.uvs.push([0.0, 0.0]);
            mesh.colors.push(color);
        }
    }
    let mut face = |a: u32, b: u32, c: u32| mesh.indices.extend([first + a, first + b, first + c]);
    for index in 0..last as u32 {
        let row = index * 4;
        for side in 0..4 {
            let (a, b) = (row + side, row + (side + 1) % 4);
            face(a, b, b + 4);
            face(a, b + 4, a + 4);
        }
    }
    face(0, 2, 1);
    face(0, 3, 2);
    let end = last as u32 * 4;
    face(end, end + 1, end + 2);
    face(end, end + 2, end + 3);
    // The corners go round one way or the other with the way it runs: what it encloses says.
    let at = |index: u32| Vec3::from_array(mesh.positions[index as usize]);
    let own = &mesh.indices[first_index..];
    let volume: f32 = (own.as_chunks::<3>().0.iter())
        .map(|[a, b, c]| at(*a).dot(at(*b).cross(at(*c))))
        .sum();
    if volume < 0.0 {
        for corners in mesh.indices[first_index..].as_chunks_mut::<3>().0 {
            corners.swap(1, 2);
        }
    }
    super::form::smooth(mesh, first as usize, first_index);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trunk(frame: Frame, has_belly: bool) -> Trunk {
        Trunk { frame, has_belly }
    }

    fn reaches(mesh: &MeshData, up: std::ops::Range<f32>) -> (f32, f32) {
        let at = mesh.positions.iter().filter(|at| up.contains(&at[1]));
        at.fold((0.0, 0.0), |(wide, ahead), at| {
            (f32::max(wide, at[0].abs()), f32::max(ahead, -at[2]))
        })
    }

    #[test]
    fn trunks_differ_where_bodies_do() {
        let top = |trunk| {
            let mut mesh = MeshData::default();
            let worn = Worn {
                trunk,
                top: Top::Tee,
                print: Print::Plain,
            };
            push_top(&mut mesh, worn);
            mesh
        };
        let broad = top(trunk(Frame::Broad, false));
        let curved = top(trunk(Frame::Curved, false));
        let heavy = top(trunk(Frame::Broad, true));
        assert!(reaches(&broad, 0.45..0.55).0 > reaches(&curved, 0.45..0.55).0 + 0.02);
        assert!(reaches(&broad, 0.18..0.22).0 > reaches(&curved, 0.18..0.22).0 + 0.015);
        assert!(reaches(&heavy, 0.1..0.25).1 > reaches(&broad, 0.1..0.25).1 + 0.03);
    }

    #[test]
    fn a_top_without_sleeves_shows_the_shoulders_and_a_jacket_the_shirt() {
        let mut skin = MeshData::default();
        push_shoulders(&mut skin, trunk(Frame::Curved, false));
        let mut vest = MeshData::default();
        let worn = Worn {
            trunk: trunk(Frame::Curved, false),
            top: Top::Vest,
            print: Print::Plain,
        };
        push_top(&mut vest, worn);
        // Beside the neck the skin is outside, and on the chest the cloth is.
        assert!(reaches(&skin, 0.52..0.53).0 > reaches(&vest, 0.52..0.53).0);
        assert!(reaches(&skin, 0.37..0.4).1 < reaches(&vest, 0.37..0.4).1);
    }

    #[test]
    fn the_straps_of_a_bag_lie_on_what_is_worn() {
        for (frame, has_belly) in [
            (Frame::Broad, false),
            (Frame::Broad, true),
            (Frame::Curved, false),
            (Frame::Curved, true),
        ] {
            let trunk = trunk(frame, has_belly);
            for top in [Top::Tee, Top::Jacket] {
                let mut cloth = MeshData::default();
                let print = Print::Plain;
                push_top(&mut cloth, Worn { trunk, top, print });
                let mut bag = MeshData::default();
                push_bag(&mut bag, Bag::Backpack, trunk, top == Top::Jacket);
                // Towards the sides the trunk turns away, and how far ahead a place is says nothing.
                let on_the_chest = |at: &&[f32; 3]| {
                    (0.3..0.5).contains(&at[1]) && at[2] < -0.05 && at[0].abs() < 0.15
                };
                // Each place on the front of a strap is before the cloth nearest to it.
                for [x, y, _] in bag.positions.iter().filter(on_the_chest) {
                    let near = |mesh: &MeshData| {
                        mesh.positions
                            .iter()
                            .filter(on_the_chest)
                            .filter(|at| (at[0] - x).hypot(at[1] - y) < 0.022)
                            .map(|at| at[2])
                            .fold(0.0, f32::min)
                    };
                    let (strap, cloth) = (near(&bag), near(&cloth));
                    assert!(
                        strap < cloth,
                        "{frame:?} {has_belly} {top:?} {x} {y}: {strap} {cloth}"
                    );
                }
            }
        }
    }
}
