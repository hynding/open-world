//! The parts of a body and what they look like.
//!
//! Every part is made for someone 1.8 m tall and scaled to who it is drawn
//! for. Its origin is the joint it turns about: the arms and legs hang from
//! theirs along -Y, and the body and the head stand on theirs. Parts are
//! white where the material gives the colour, so that people share them.

use super::adorned::{push_neckwear, push_wristwear};
use super::coarse::Fineness;
use super::dress::{
    Trunk, Worn, hanging, push_bag, push_shoulders, push_skirt, push_top, push_under,
};
use super::form::{Own, PLAIN, Place, light_from_ahead, push_form};
use super::hand::Hand;
use super::head::{
    Face, HAIR_OUT, SKULL, SKULL_M, push_beard, push_eyes, push_glasses, push_hair, push_hat,
    push_head, push_helmet, push_mouth, push_shut_lids,
};
use super::looks::{Cloth, Looks};
use super::pose::{Frames, Joint, Pose};
use super::shoes::{push_foot, push_shoe};
use super::worn::Costume;
use crate::primitives::push_box;
use ow_math::{Quat, Vec3};
use ow_port_render::{Finish, MeshData};
use ow_session::{
    Bag, Beard, Bottom, Feature, Footwear, Frame, Glasses, Hair, Hat, Neckwear, Top, Wristwear,
};
use std::f32::consts::{PI, TAU};

/// How tall the parts are made for, in metres.
pub(crate) const MADE_FOR_M: f32 = 1.8;

/// How far it is from the hip to the knee, from the knee to the ankle, from
/// there to the sole, from the shoulder to the elbow and from the elbow to the middle of the hand,
/// in metres.
pub(crate) const THIGH_M: f32 = 0.44;
pub(crate) const SHIN_M: f32 = 0.43;
pub(crate) const ANKLE_M: f32 = 0.07;
pub(crate) const UPPER_ARM_M: f32 = 0.29;
pub(crate) const FOREARM_M: f32 = 0.33;
/// How much of that is the hand, in metres.
const PALM_M: f32 = 0.05;

pub(super) const WHITE: [f32; 4] = [1.0; 4];

/// How much wider and deeper a trunk is on somebody thin, slim, medium, heavy and stout than it
/// is made, and how much thicker their arms and legs are and wider their heads.
const WIDE: [f32; 5] = [0.93, 1.0, 1.07, 1.15, 1.25];
const DEEP: [f32; 5] = [0.9, 1.0, 1.09, 1.18, 1.32];
const ARMS: [f32; 5] = [0.88, 1.0, 1.08, 1.18, 1.3];
const LEGS: [f32; 5] = [0.9, 1.0, 1.07, 1.15, 1.26];
const HEADS: [f32; 5] = [0.97, 1.0, 1.02, 1.05, 1.09];
/// How much of what a trunk is wider the shoulders and the hips are further out.
const JOINTS_FOLLOW: f32 = 0.8;
/// How far out the shoulders of a narrow frame are, as a share of a broad one's.
const NARROW: f32 = 0.86;

/// How much further out the shoulders and the hips of somebody are than a pose has them.
pub(super) fn built(looks: Looks) -> (f32, f32) {
    let guise = looks.guise();
    let wide = WIDE.get(usize::from(guise.kind(Feature::Girth)));
    let wide = 1.0 + (wide.copied().unwrap_or(1.0) - 1.0) * JOINTS_FOLLOW;
    let (shoulders, hips) = match guise.frame() {
        Frame::Broad => (1.0, 1.0),
        Frame::Curved => (NARROW, 1.04),
    };
    (shoulders * wide, hips * wide)
}

/// One part of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Part {
    /// The hips on a frame, in trousers.
    Hips(Frame),
    /// The trunk in what is worn on it.
    Chest(Worn),
    /// The skin round a top without sleeves, and the shirt under an open jacket.
    Shoulders(Trunk),
    Under(Trunk),
    Head(Face),
    /// Both eyes, by the bits of the colour of the iris.
    Eyes([u32; 3]),
    /// The lids when they are shut, and the dark of an open mouth.
    ShutLids,
    Mouth,
    Hair(Hair),
    Helmet,
    UpperArm,
    /// One without a sleeve.
    BareArm,
    /// The upper arm in a long sleeve, which goes on over the elbow.
    LongArm,
    Forearm(Hand),
    /// The lower half of a long sleeve, and the hand that comes out of it.
    Sleeve,
    Hand(Hand),
    Thigh,
    Shin,
    /// The leg of short trousers, the knee under it and the bare shin.
    ShortLeg,
    Knee,
    BareShin,
    /// A skirt to the knee, over both legs.
    Skirt,
    /// A foot with nothing on it, or what shows of it in a sandal.
    Foot,
    Shoe(Footwear),
    Hat(Hat),
    Glasses(Glasses),
    Beard(Beard),
    /// What is carried, on which trunk, and whether its straps go over a jacket.
    Bag(Bag, Trunk, bool),
    /// What is round the neck, in the same way.
    Neck(Neckwear, Trunk, bool),
    /// What is round a wrist, and whether that is the left one.
    Wrist(Wristwear, bool),
    Guitar,
    Phone,
    /// A phone in the left hand.
    SmallPhone,
    Umbrella,
    Paddle,
    /// The paddle of a kayak, with a blade at each end.
    TwoBlades,
    /// What somebody wears or carries on some day.
    Worn(Costume),
}

impl Part {
    /// What it is of.
    pub(crate) fn cloth(self) -> Cloth {
        match self {
            Self::Chest(_) | Self::UpperArm | Self::LongArm | Self::Sleeve => Cloth::Shirt,
            Self::Hips(_) | Self::Thigh | Self::ShortLeg | Self::Shin | Self::Skirt => {
                Cloth::Trousers
            }
            Self::Shoe(_) => Cloth::Shoes,
            Self::Head(_)
            | Self::ShutLids
            | Self::Shoulders(_)
            | Self::BareArm
            | Self::Forearm(_)
            | Self::Hand(_)
            | Self::Knee
            | Self::BareShin
            | Self::Foot => Cloth::Skin,
            Self::Beard(Beard::Stubble) => Cloth::Stubble,
            Self::Hair(_) | Self::Beard(_) => Cloth::Hair,
            Self::Helmet | Self::Hat(_) => Cloth::Helmet,
            Self::Bag(..) => Cloth::Bag,
            Self::Neck(Neckwear::Chain | Neckwear::Lanyard, ..) | Self::Wrist(..) => Cloth::Own,
            Self::Neck(..) => Cloth::Neck,
            Self::Guitar
            | Self::Phone
            | Self::SmallPhone
            | Self::Glasses(_)
            | Self::Paddle
            | Self::TwoBlades
            | Self::Under(_)
            | Self::Eyes(_)
            | Self::Mouth
            | Self::Worn(_) => Cloth::Own,
            Self::Umbrella => Cloth::Umbrella,
        }
    }

    /// What is seen of it from close by.
    pub(crate) fn finish(self) -> Option<Finish> {
        match self.cloth() {
            Cloth::Shirt | Cloth::Trousers | Cloth::Bag => Some(Finish::Cloth),
            Cloth::Skin | Cloth::Stubble => Some(Finish::Skin),
            Cloth::Hair => Some(Finish::Hair),
            Cloth::Own => match self {
                // Eyes are wet.
                Self::Eyes(_) => Some(Finish::Lacquer),
                Self::Under(_) | Self::Worn(_) => Some(Finish::Cloth),
                _ => None,
            },
            Cloth::Neck => match self {
                Self::Neck(Neckwear::Headphones | Neckwear::Beads, ..) => None,
                _ => Some(Finish::Cloth),
            },
            Cloth::Shoes | Cloth::Helmet | Cloth::Umbrella => None,
        }
    }

    /// Whether it is a head or close round one.
    pub(crate) fn is_on_head(self) -> bool {
        matches!(
            self,
            Self::Head(_)
                | Self::Hair(_)
                | Self::Helmet
                | Self::Hat(_)
                | Self::Glasses(_)
                | Self::Beard(_)
        )
    }

    /// Whether somebody has it with them, whoever they look like.
    pub(super) fn is_with_anybody(self) -> bool {
        matches!(
            self,
            Self::Guitar
                | Self::Phone
                | Self::SmallPhone
                | Self::Umbrella
                | Self::Paddle
                | Self::TwoBlades
                | Self::Worn(_)
        )
    }

    /// What someone is made of: each part and the joint it hangs on.
    pub(crate) fn all(looks: Looks) -> impl Iterator<Item = (Self, Joint)> {
        let guise = *looks.guise();
        let trunk = Trunk::of(&guise);
        let top = looks.top();
        let has_skirt = matches!(looks.bottom(), Bottom::Skirt | Bottom::Dress);
        let chest = Self::Chest(Worn {
            trunk,
            top,
            print: looks.print(),
        });
        let limbs = [0, 1].into_iter().flat_map(move |side| {
            let hung =
                |part: Self, joint: Joint| Self::worn_as(part, looks).map(move |p| (p, joint));
            let wrist = looks.wrist(side).map(|worn| {
                let part = Self::Wrist(worn, side == 0);
                (part, Joint::Elbow(side))
            });
            hung(Self::UpperArm, Joint::Shoulder(side))
                .chain(hung(Self::Forearm(looks.hand(side)), Joint::Elbow(side)))
                .chain(hung(Self::Thigh, Joint::Hip(side)))
                .chain(hung(Self::Shin, Joint::Knee(side)))
                .chain(hung(Self::Shoe(looks.footwear()), Joint::Ankle(side)))
                .chain(wrist)
        });
        let has = |is: bool, part: Self, joint: Joint| is.then_some((part, joint));
        let (hat, glasses, beard, bag) = (looks.hat(), looks.glasses(), looks.beard(), looks.bag());
        // Lids and a mouth are only seen from close by.
        let is_close = looks.is_close() && !matches!(looks.costume(), Some(Costume::Sheet));
        let eyes = guise.color(Feature::Eyes).unwrap_or_default();
        [
            Some((Self::Hips(guise.frame()), Joint::Hips)),
            Some((chest, Joint::Chest)),
            Some((Self::Head(Face::of(&guise)), Joint::Neck)),
            has(true, Self::Eyes(eyes.map(f32::to_bits)), Joint::Eyes),
            has(is_close, Self::ShutLids, Joint::Lids),
            has(is_close, Self::Mouth, Joint::Mouth),
            looks.hair().map(|hair| (Self::Hair(hair), Joint::Neck)),
            has(looks.has_helmet(), Self::Helmet, Joint::Neck),
            has(top == Top::Vest, Self::Shoulders(trunk), Joint::Chest),
            has(top == Top::Jacket, Self::Under(trunk), Joint::Chest),
            has(has_skirt, Self::Skirt, Joint::Skirt),
            has(hat != Hat::Bare, Self::Hat(hat), Joint::Neck),
            has(
                glasses != Glasses::Bare,
                Self::Glasses(glasses),
                Joint::Neck,
            ),
            has(beard != Beard::Shaved, Self::Beard(beard), Joint::Neck),
            has(
                bag != Bag::Bare,
                Self::Bag(bag, trunk, top == Top::Jacket),
                Joint::Chest,
            ),
            looks.neck().map(|worn| {
                let part = Self::Neck(worn, trunk, top == Top::Jacket);
                (part, Joint::Chest)
            }),
            has(looks.has_guitar(), Self::Guitar, Joint::Chest),
            has(looks.has_phone(), Self::Phone, Joint::Chest),
            has(looks.reads(), Self::SmallPhone, Joint::Elbow(0)),
            has(looks.has_paddle(), Self::Paddle, Joint::Paddle),
            has(looks.has_two_blades(), Self::TwoBlades, Joint::Paddle),
            looks
                .costume()
                .map(|costume| (Self::Worn(costume), Joint::Chest)),
            has(looks.is_under_umbrella(), Self::Umbrella, Joint::Chest),
        ]
        .into_iter()
        .flatten()
        .chain(limbs)
    }

    /// What a limb is made of in somebody's clothes.
    fn worn_as(self, looks: Looks) -> impl Iterator<Item = Self> {
        let bottom = looks.bottom();
        let has_skirt = matches!(bottom, Bottom::Skirt | Bottom::Dress);
        let (first, second) = match self {
            Self::UpperArm if looks.top() == Top::Vest => (Self::BareArm, None),
            Self::UpperArm if looks.has_long_sleeves() => (Self::LongArm, None),
            Self::Forearm(hand) if looks.has_long_sleeves() => {
                (Self::Sleeve, Some(Self::Hand(hand)))
            }
            Self::Thigh if has_skirt => (Self::Knee, None),
            Self::Thigh if bottom == Bottom::Shorts => (Self::ShortLeg, Some(Self::Knee)),
            Self::Shin if has_skirt || bottom == Bottom::Shorts => (Self::BareShin, None),
            Self::Shoe(Footwear::Bare) => (Self::Foot, None),
            Self::Shoe(Footwear::Sandals) => (self, Some(Self::Foot)),
            other => (other, None),
        };
        std::iter::once(first).chain(second)
    }

    /// How much larger it is each way on somebody than it is made.
    pub(super) fn stretch(self, looks: Looks) -> Vec3 {
        let guise = looks.guise();
        let girth = usize::from(guise.kind(Feature::Girth));
        let of = |shares: [f32; 5]| shares.get(girth).copied().unwrap_or(1.0);
        let is_curved = guise.frame() == Frame::Curved;
        let round = |share: f32| Vec3::new(share, 1.0, share);
        match self {
            // What is carried lies on the trunk, so its straps are as wide as that.
            Self::Chest(_)
            | Self::Shoulders(_)
            | Self::Under(_)
            | Self::Hips(_)
            | Self::Skirt
            | Self::Neck(..)
            | Self::Bag(..) => Vec3::new(of(WIDE), 1.0, of(DEEP)),
            Self::UpperArm | Self::BareArm | Self::LongArm => {
                round(of(ARMS) * if is_curved { 0.84 } else { 1.0 })
            }
            Self::Sleeve => round(of(ARMS).sqrt() * if is_curved { 0.88 } else { 1.0 }),
            Self::Forearm(_) | Self::Hand(_) | Self::Wrist(..) => {
                round(of(ARMS).sqrt() * if is_curved { 0.86 } else { 1.0 })
            }
            // Both halves of a leg are as wide where they meet.
            Self::Thigh | Self::ShortLeg | Self::Shin => {
                round(of(LEGS) * if is_curved { 0.98 } else { 1.0 })
            }
            Self::Knee | Self::BareShin => {
                round(of(LEGS).sqrt() * if is_curved { 0.92 } else { 1.0 })
            }
            Self::Shoe(_) | Self::Foot if is_curved => Vec3::new(0.88, 1.0, 0.9),
            part if part.is_on_head() || matches!(part, Self::Eyes(_) | Self::ShutLids) => {
                // A child's head is larger for its height, and a stout person's a little wider.
                if looks.is_child() {
                    Vec3::splat(1.18)
                } else {
                    let whole = if is_curved { 0.96 } else { 1.0 };
                    Vec3::new(whole * of(HEADS), whole, whole)
                }
            }
            _ => Vec3::ONE,
        }
    }

    /// The part itself, white where the material colours it.
    pub(crate) fn mesh(self) -> MeshData {
        let mut mesh = MeshData::default();
        match self {
            Self::Hips(frame) => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (
                        0.1,
                        0.0,
                        if frame == Frame::Curved { 0.142 } else { 0.15 },
                        0.1,
                    ),
                    (0.0, 0.006, 0.168, 0.118),
                    (-0.06, 0.01, 0.158, 0.114),
                    (-0.1, 0.004, 0.09, 0.075),
                    (-0.115, 0.0, 0.04, 0.045),
                ],
                WHITE,
                |_| PLAIN,
            ),
            Self::Chest(worn) => push_top(&mut mesh, worn),
            Self::Shoulders(trunk) => push_shoulders(&mut mesh, trunk),
            Self::Under(trunk) => push_under(&mut mesh, trunk),
            Self::Skirt => push_skirt(&mut mesh),
            Self::Bag(bag, trunk, is_over_jacket) => {
                push_bag(&mut mesh, bag, trunk, is_over_jacket)
            }
            Self::Neck(worn, trunk, is_over_jacket) => {
                push_neckwear(&mut mesh, worn, trunk, is_over_jacket)
            }
            Self::Wrist(worn, is_left) => push_wristwear(&mut mesh, worn, is_left),
            Self::Head(face) => push_head(&mut mesh, face),
            Self::Eyes(iris) => push_eyes(&mut mesh, iris.map(f32::from_bits)),
            Self::ShutLids => push_shut_lids(&mut mesh),
            Self::Mouth => push_mouth(&mut mesh),
            Self::Helmet => push_helmet(&mut mesh),
            Self::Hair(hair) => push_hair(&mut mesh, hair),
            Self::Hat(hat) => push_hat(&mut mesh, hat),
            Self::Glasses(glasses) => push_glasses(&mut mesh, glasses),
            Self::Beard(beard) => push_beard(&mut mesh, beard),
            Self::BareArm => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.02, 0.0, 0.012, 0.02),
                    (0.012, 0.0, 0.031, 0.04),
                    (-0.008, 0.0, 0.045, 0.052),
                    (-0.05, 0.0, 0.049, 0.055),
                    (-0.13, -0.002, 0.042, 0.048),
                    (-0.22, 0.0, 0.038, 0.041),
                    (-UPPER_ARM_M, 0.0, 0.037, 0.039),
                    (-UPPER_ARM_M - 0.02, 0.0, 0.028, 0.03),
                ],
                WHITE,
                |_| PLAIN,
            ),
            Self::SmallPhone => {
                // In the palm, its picture towards the face over the bent arm.
                let at = Vec3::new(0.022, -0.345, -0.012);
                push_box(&mut mesh, at, Vec3::new(0.009, 0.145, 0.072), PHONE);
                let picture = at + Vec3::X * 0.005;
                push_box(&mut mesh, picture, Vec3::new(0.002, 0.13, 0.064), PICTURE);
                mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
            }
            Self::UpperArm => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.022, 0.0, 0.014, 0.022),
                    (0.014, 0.0, 0.032, 0.042),
                    (-0.006, 0.0, 0.046, 0.054),
                    (-0.045, 0.0, 0.052, 0.058),
                    (-0.1, 0.0, 0.05, 0.055),
                    (-0.2, 0.0, 0.047, 0.051),
                    (-0.245, 0.0, 0.051, 0.054),
                    (-0.25, 0.0, 0.048, 0.051),
                ],
                WHITE,
                sleeve_folds,
            ),
            Self::LongArm => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.022, 0.0, 0.014, 0.022),
                    (0.014, 0.0, 0.032, 0.042),
                    (-0.006, 0.0, 0.046, 0.054),
                    (-0.045, 0.0, 0.052, 0.058),
                    (-0.1, 0.0, 0.05, 0.055),
                    (-0.2, 0.0, 0.0475, 0.0515),
                    (-UPPER_ARM_M, 0.0, 0.0475, 0.0505),
                    (-UPPER_ARM_M - 0.022, 0.0, 0.044, 0.047),
                    (-UPPER_ARM_M - 0.04, 0.0, 0.03, 0.032),
                ],
                WHITE,
                |place| {
                    let (at_elbow, by_elbow) = creases(place, (-0.27, -0.16), 0.0022);
                    let fades = place.between(-UPPER_ARM_M, -0.25);
                    (at_elbow * fades, 1.0 + (by_elbow - 1.0) * fades)
                },
            ),
            Self::Sleeve => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.05, 0.0, 0.019, 0.02),
                    (0.043, 0.0, 0.034, 0.036),
                    (0.026, 0.0, 0.0435, 0.0465),
                    (0.0, 0.0, 0.045, 0.048),
                    (-0.08, 0.0, 0.042, 0.045),
                    (-0.21, 0.0, 0.033, 0.036),
                    (-0.235, 0.0, 0.031, 0.035),
                    (-0.25, 0.0, 0.03, 0.034),
                ],
                WHITE,
                |place| {
                    let cuff = if place.up_m < -0.222 { 0.86 } else { 1.0 };
                    let (out_m, bright) = creases(place, (0.05, -0.06), 0.0022);
                    (out_m, bright * cuff)
                },
            ),
            Self::Hand(hand) => {
                let wrist = [(-0.2, 0.0, 0.024, 0.027), (-0.26, 0.0, 0.021, 0.026)];
                push_tube(&mut mesh, &wrist, WHITE);
                hand.push(&mut mesh);
            }
            Self::ShortLeg => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.04, 0.0, 0.05, 0.06),
                    (-0.03, 0.0, 0.08, 0.096),
                    (-0.15, 0.0, 0.084, 0.097),
                    (-0.35, 0.0, 0.083, 0.094),
                    (-0.36, 0.0, 0.078, 0.088),
                ],
                WHITE,
                |place| {
                    let hem = if place.up_m < -0.33 { 0.85 } else { 1.0 };
                    let (out_m, bright) = hanging(place, (-0.12, -0.36), 0.004);
                    (out_m, bright * hem)
                },
            ),
            Self::Knee => push_tube(
                &mut mesh,
                &[
                    (-0.3, 0.0, 0.058, 0.066),
                    (-0.38, 0.0, 0.054, 0.06),
                    (-THIGH_M, -0.004, 0.051, 0.057),
                    (-THIGH_M - 0.05, -0.004, 0.032, 0.036),
                ],
                WHITE,
            ),
            Self::BareShin => push_tube(
                &mut mesh,
                &[
                    (0.03, -0.004, 0.04, 0.045),
                    (0.0, -0.002, 0.05, 0.055),
                    (-0.06, 0.006, 0.047, 0.054),
                    (-0.13, 0.014, 0.05, 0.06),
                    (-0.3, 0.004, 0.034, 0.039),
                    (-SHIN_M - 0.01, 0.0, 0.034, 0.042),
                ],
                WHITE,
            ),
            Self::Forearm(hand) => {
                push_tube(
                    &mut mesh,
                    &[
                        // The elbow is round, for it is seen when the arm is bent.
                        (0.049, 0.0, 0.016, 0.017),
                        (0.042, 0.0, 0.029, 0.031),
                        (0.026, 0.0, 0.037, 0.039),
                        (0.0, 0.0, 0.038, 0.041),
                        (-0.08, 0.0, 0.037, 0.039),
                        (-0.225, 0.0, 0.0245, 0.0275),
                        (-0.262, 0.0, 0.018, 0.024),
                    ],
                    WHITE,
                );
                hand.push(&mut mesh);
            }
            Self::Thigh => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.04, 0.0, 0.05, 0.06),
                    (-0.03, 0.002, 0.079, 0.093),
                    (-0.15, 0.0, 0.08, 0.091),
                    (-0.33, -0.002, 0.064, 0.071),
                    (-THIGH_M, -0.004, 0.0575, 0.0635),
                    (-THIGH_M - 0.03, -0.002, 0.0555, 0.0615),
                    (-THIGH_M - 0.05, -0.004, 0.04, 0.045),
                ],
                WHITE,
                |place| {
                    // The seam down the outer side is on both, for the legs are alike.
                    let seam = if place.behind.abs() < 0.1 { 0.86 } else { 1.0 };
                    let (at_hip, by_hip) = creases(place, (0.0, -0.13), 0.0026);
                    let (at_knee, by_knee) = creases(place, (-0.4, -0.3), 0.0024);
                    // None at the very end, where it goes over into the shin.
                    let fades = place.between(-0.45, -0.4);
                    let by_knee = 1.0 + (by_knee - 1.0) * fades;
                    (at_hip + at_knee * fades, by_hip * by_knee * seam)
                },
            ),
            Self::Shoe(footwear) => push_shoe(&mut mesh, footwear),
            Self::Foot => push_foot(&mut mesh),
            Self::Guitar => push_guitar(&mut mesh),
            Self::Phone => push_phone(&mut mesh),
            Self::Umbrella => push_umbrella(&mut mesh),
            Self::Paddle => push_paddle(&mut mesh),
            Self::TwoBlades => push_two_blades(&mut mesh),
            Self::Worn(costume) => costume.mesh(&mut mesh),
            Self::Shin => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.03, -0.004, 0.04, 0.045),
                    (0.0, 0.0, 0.0545, 0.0605),
                    (-0.05, 0.004, 0.0565, 0.064),
                    (-0.12, 0.012, 0.057, 0.066),
                    (-0.3, 0.004, 0.049, 0.054),
                    (-SHIN_M + 0.02, -0.002, 0.051, 0.058),
                    (-SHIN_M - 0.022, -0.004, 0.054, 0.064),
                ],
                WHITE,
                |place| {
                    let seam = if place.behind.abs() < 0.1 { 0.86 } else { 1.0 };
                    let hem = if place.up_m < -SHIN_M { 0.85 } else { 1.0 };
                    let (at_knee, by_knee) = creases(place, (-0.06, -0.14), 0.0016);
                    let fades = place.between(-0.02, -0.07);
                    let (at_knee, by_knee) = (at_knee * fades, 1.0 + (by_knee - 1.0) * fades);
                    let (at_foot, by_foot) = creases(place, (-SHIN_M, -0.3), 0.0036);
                    (at_knee + at_foot, by_knee * by_foot * seam * hem)
                },
            ),
        }
        // One leg of cloth goes on over the knee, though it is two parts.
        match self {
            Self::Thigh => light_as_upright(&mut mesh, -THIGH_M - 0.032, -THIGH_M + 0.03),
            Self::Shin => light_as_upright(&mut mesh, -0.06, 0.01),
            Self::LongArm => light_as_upright(&mut mesh, -UPPER_ARM_M - 0.024, -0.26),
            Self::Sleeve => light_as_upright(&mut mesh, -0.05, 0.02),
            _ => {}
        }
        light_from_ahead(&mut mesh);
        mesh
    }
}

/// How many corners the rings of clothes have, and how many rings from each to the next.
const CLOTH_FINE: (usize, usize) = (16, 3);

/// Lights what is between two heights, in metres, as if its sides went straight up there.
fn light_as_upright(mesh: &mut MeshData, from_m: f32, to_m: f32) {
    for (at, normal) in mesh.positions.iter().zip(&mut mesh.normals) {
        if (from_m..=to_m).contains(&at[1]) {
            let level = Vec3::new(normal[0], 0.0, normal[2]);
            *normal = level.normalize_or(Vec3::from_array(*normal)).to_array();
        }
    }
}

/// Folds round a limb where it bends, deepest at the first height and gone at the second, both
/// in metres, and so many metres deep.
fn creases(place: Place, (from_m, to_m): (f32, f32), deep_m: f32) -> Own {
    let share = 1.0 - place.between(from_m, to_m);
    // They run a little aslant, and are not as deep all the way round.
    let turn = place.up_m * 190.0 + place.right * 1.7 + (place.turned_rad() * 2.0).sin();
    let fold = turn.sin() * (0.65 + 0.35 * place.behind) * share;
    (fold * deep_m, 1.0 + fold * 0.13)
}

/// The folds and the hem of a short sleeve.
fn sleeve_folds(place: Place) -> Own {
    let (out_m, bright) = hanging(place, (-0.06, -0.24), 0.0035);
    let (at_elbow, by_elbow) = creases(place, (-0.24, -0.1), 0.0016);
    let hem = if place.up_m < -0.225 { 0.88 } else { 1.0 };
    (out_m + at_elbow, bright * by_elbow * hem)
}

/// The colours of a guitar: its sides, its top, its neck and its hole.
const WOOD: [f32; 4] = [0.2, 0.075, 0.025, 1.0];
const TOP: [f32; 4] = [0.62, 0.32, 0.1, 1.0];
const NECK: [f32; 4] = [0.07, 0.035, 0.02, 1.0];
/// Where the middle of a guitar is on whoever plays it, from between the hips,
/// in metres, and how far its neck points up and ahead, in radians.
const GUITAR_AT: Vec3 = Vec3::new(0.08, 0.2, -0.195);
const GUITAR_UP_RAD: f32 = 0.284;
const GUITAR_AHEAD_RAD: f32 = 0.165;
/// How many corners the halves of its box have.
const DISC_SIDES: usize = 14;

/// Adds a flat round box that lies across Z: its middle, half its size, and
/// the colours of its rim and of its two faces.
fn push_disc(mesh: &mut MeshData, middle: Vec3, half: Vec3, rim: [f32; 4], face: [f32; 4]) {
    let around = |corner: usize| {
        let (sin, cos) = (corner as f32 / DISC_SIDES as f32 * TAU).sin_cos();
        Vec3::new(cos, sin, 0.0)
    };
    let mut put = |at: Vec3, normal: Vec3, color: [f32; 4]| {
        mesh.positions.push(at.to_array());
        mesh.normals.push(normal.normalize_or(Vec3::Z).to_array());
        mesh.uvs.push([0.0, 0.0]);
        mesh.colors.push(color);
        mesh.positions.len() as u32 - 1
    };
    let mut indices = Vec::new();
    for corner in 0..DISC_SIDES {
        let ways = [around(corner), around(corner + 1)];
        let [a, b] = ways.map(|way| middle + way.mul_elements(half));
        let deep = Vec3::new(0.0, 0.0, half.z);
        for (normal, [one, other]) in [(Vec3::Z, [a, b]), (-Vec3::Z, [b, a])] {
            let out = normal * half.z;
            let corners = [middle, one, other].map(|at| put(at + out, normal, face));
            indices.extend(corners);
        }
        let [n, m] = ways.map(|way| Vec3::new(way.x / half.x, way.y / half.y, 0.0));
        let [low_a, low_b] = [(a, n), (b, m)].map(|(at, normal)| put(at - deep, normal, rim));
        let [high_a, high_b] = [(a, n), (b, m)].map(|(at, normal)| put(at + deep, normal, rim));
        indices.extend([low_a, low_b, high_b, low_a, high_b, high_a]);
    }
    mesh.indices.extend(indices);
}

/// Where the middle of a phone is that is held up, from between the hips, in metres, how
/// large it is on its side, and what it and its picture look like.
pub(crate) const PHONE_AT: Vec3 = Vec3::new(0.0, 0.7, -0.44);
const PHONE_M: Vec3 = Vec3::new(0.155, 0.075, 0.009);
const PHONE: [f32; 4] = [0.015, 0.015, 0.018, 1.0];
const PICTURE: [f32; 4] = [0.5, 0.66, 0.85, 1.0];

fn push_phone(mesh: &mut MeshData) {
    let mut own = MeshData::default();
    push_box(&mut own, PHONE_AT, PHONE_M, PHONE);
    // The side with the picture is towards the face.
    let picture = Vec3::new(PHONE_M.x * 0.92, PHONE_M.y * 0.88, 0.002);
    let ahead = Vec3::new(0.0, 0.0, PHONE_M.z * 0.5);
    push_box(&mut own, PHONE_AT + ahead, picture, PICTURE);
    own.uvs.resize(own.positions.len(), [0.0, 0.0]);
    add(mesh, &own, (Vec3::ZERO, Quat::IDENTITY), Vec3::ONE, WHITE);
}

/// How far the grip of a paddle is over the lower hand, and the throat and the tip of its blade
/// below it, in metres.
const GRIP_UP_M: f32 = 0.66;
const THROAT_DOWN_M: f32 = 0.82;
const TIP_DOWN_M: f32 = 1.24;
/// How wide and how thick the blade is, in metres, and how far it is bent ahead of the shaft,
/// in radians.
const BLADE_M: (f32, f32) = (0.2, 0.012);
const BLADE_BENT_RAD: f32 = 0.17;
const SHAFT_M: f32 = 0.03;
const SHAFT: [f32; 4] = [0.035, 0.035, 0.04, 1.0];
const BLADE: [f32; 4] = [0.85, 0.6, 0.06, 1.0];

/// How far apart the hands on the paddle of a kayak are, how far its shaft goes on past each,
/// and how long, wide and thick a blade is, in metres.
const HANDS_APART_M: f32 = 0.66;
const PAST_HAND_M: f32 = 0.4;
const KAYAK_BLADE_M: Vec3 = Vec3::new(0.17, 0.46, 0.014);

/// The paddle of a kayak, with the right hand at the origin and the left one straight above.
fn push_two_blades(mesh: &mut MeshData) {
    let mut own = MeshData::default();
    let middle = Vec3::Y * (HANDS_APART_M * 0.5);
    let half_m = HANDS_APART_M * 0.5 + PAST_HAND_M;
    push_box(
        &mut own,
        middle,
        Vec3::new(SHAFT_M, half_m * 2.0, SHAFT_M),
        SHAFT,
    );
    let half = KAYAK_BLADE_M * 0.5;
    for side in [-1.0, 1.0] {
        let at = middle + Vec3::Y * (side * (half_m + half.y * 0.85));
        push_disc(&mut own, at, half, BLADE, BLADE);
    }
    own.uvs.resize(own.positions.len(), [0.0, 0.0]);
    add(mesh, &own, (Vec3::ZERO, Quat::IDENTITY), Vec3::ONE, WHITE);
}

/// A paddle for someone who stands, with the lower hand at the origin and the blade down.
fn push_paddle(mesh: &mut MeshData) {
    let mut own = MeshData::default();
    let long_m = GRIP_UP_M + THROAT_DOWN_M;
    let middle_m = (GRIP_UP_M - THROAT_DOWN_M) * 0.5;
    let shaft = Vec3::new(SHAFT_M, long_m, SHAFT_M);
    push_box(&mut own, Vec3::new(0.0, middle_m, 0.0), shaft, SHAFT);
    let grip = Vec3::new(0.11, 0.035, 0.035);
    push_box(&mut own, Vec3::new(0.0, GRIP_UP_M, 0.0), grip, SHAFT);
    own.uvs.resize(own.positions.len(), [0.0, 0.0]);
    add(mesh, &own, (Vec3::ZERO, Quat::IDENTITY), Vec3::ONE, WHITE);
    // The blade, as a flat drop, wider toward its tip.
    let mut blade = MeshData::default();
    let (wide_m, thick_m) = BLADE_M;
    let half = Vec3::new(
        wide_m * 0.5,
        (TIP_DOWN_M - THROAT_DOWN_M) * 0.54,
        thick_m * 0.5,
    );
    push_disc(
        &mut blade,
        Vec3::new(0.0, -half.y * 0.92, 0.0),
        half,
        BLADE,
        BLADE,
    );
    blade.uvs.resize(blade.positions.len(), [0.0, 0.0]);
    let bent = Quat::from_rotation_x(BLADE_BENT_RAD);
    let throat = Vec3::new(0.0, -THROAT_DOWN_M, 0.0);
    add(mesh, &blade, (throat, bent), Vec3::ONE, WHITE);
}

/// A guitar with its neck to the left and its strings ahead.
fn push_guitar(mesh: &mut MeshData) {
    let mut own = MeshData::default();
    // The larger and the smaller half of its box, and the hole.
    for (along_m, half_m) in [(0.1, 0.185), (-0.12, 0.14)] {
        let half = Vec3::new(half_m * 0.92, half_m, 0.045);
        push_disc(&mut own, Vec3::new(along_m, 0.0, 0.0), half, WOOD, TOP);
    }
    let hole = Vec3::new(-0.05, 0.0, -0.046);
    push_disc(&mut own, hole, Vec3::new(0.045, 0.045, 0.002), NECK, NECK);
    // The bridge, the neck and the head.
    for (at, size) in [
        (Vec3::new(0.12, 0.0, -0.049), Vec3::new(0.025, 0.13, 0.01)),
        (Vec3::new(-0.37, 0.0, -0.05), Vec3::new(0.56, 0.052, 0.022)),
        (Vec3::new(-0.71, 0.0, -0.044), Vec3::new(0.14, 0.075, 0.018)),
    ] {
        push_box(&mut own, at, size, NECK);
    }
    own.uvs.resize(own.positions.len(), [0.0, 0.0]);
    let turned = Quat::from_rotation_y(-GUITAR_AHEAD_RAD) * Quat::from_rotation_z(-GUITAR_UP_RAD);
    add(mesh, &own, (GUITAR_AT, turned), Vec3::ONE, WHITE);
}

/// The lower end of an umbrella's stick, in the hand, and the upper, from between the
/// hips, in metres.
pub(crate) const STICK: (Vec3, Vec3) = (Vec3::new(0.19, 0.34, -0.37), Vec3::new(0.07, 1.2, -0.1));
/// How thick the stick is, in metres.
const STICK_M: f32 = 0.014;
/// The rings of its cloth from the top out: how wide each is and how far below the top.
const CLOTH_RINGS_M: [(f32, f32); 3] = [(0.21, 0.035), (0.39, 0.11), (0.54, 0.24)];
/// How many ribs it has, and how bright the cloth is from below.
const RIBS: usize = 8;
const FROM_BELOW: f32 = 0.6;
/// How much of the lean of the stick the cloth has: it is held nearly level.
const CLOTH_LEANS: f32 = 0.35;
const STEEL: [f32; 4] = [0.4, 0.4, 0.42, 1.0];

/// An umbrella over the head of whoever holds it.
fn push_umbrella(mesh: &mut MeshData) {
    let (hand, top) = STICK;
    let along = top - hand;
    let way = along.normalize_or(Vec3::Y);
    let turned = |share: f32| {
        Quat::from_rotation_z((-way.x).atan2(way.y) * share)
            * Quat::from_rotation_x(way.z.asin() * share)
    };
    let mut own = MeshData::default();
    let stick = Vec3::new(STICK_M, along.length(), STICK_M);
    push_box(&mut own, Vec3::new(0.0, -stick.y * 0.5, 0.0), stick, STEEL);
    own.uvs.resize(own.positions.len(), [0.0, 0.0]);
    add(mesh, &own, (top, turned(1.0)), Vec3::ONE, WHITE);
    let mut cloth = MeshData::default();
    let place = |ring: usize, rib: usize| {
        let Some((wide_m, down_m)) = ring.checked_sub(1).and_then(|r| CLOTH_RINGS_M.get(r)) else {
            return Vec3::ZERO;
        };
        let (sin, cos) = (rib as f32 / RIBS as f32 * TAU).sin_cos();
        Vec3::new(cos * wide_m, -down_m, sin * wide_m)
    };
    let mut face = |corners: [Vec3; 3]| {
        let [a, b, c] = corners;
        let Some(normal) = (b - a).cross(c - a).try_normalize() else {
            return;
        };
        for (corners, normal, light) in [([a, b, c], normal, 1.0), ([a, c, b], -normal, FROM_BELOW)]
        {
            for corner in corners {
                cloth.indices.push(cloth.positions.len() as u32);
                cloth.positions.push(corner.to_array());
                cloth.normals.push(normal.to_array());
                cloth.uvs.push([0.0, 0.0]);
                cloth.colors.push([light, light, light, 1.0]);
            }
        }
    };
    for rib in 0..RIBS {
        for ring in 0..CLOTH_RINGS_M.len() {
            let [a, b] = [rib, rib + 1].map(|rib| place(ring, rib));
            let [c, d] = [rib, rib + 1].map(|rib| place(ring + 1, rib));
            face([a, b, d]);
            face([a, d, c]);
        }
    }
    add(mesh, &cloth, (top, turned(CLOTH_LEANS)), Vec3::ONE, WHITE);
}

/// How many corners the rings of a part have, and how many rings a blob has
/// from top to bottom.
const SIDES: usize = 10;
const LAYERS: usize = 7;

/// Adds a tube round the Y axis through rings from the top down, each its
/// height, how far behind the axis its middle is, and half its width and its
/// depth, in metres. Both ends are closed and all of it is smooth.
pub(super) fn push_tube(mesh: &mut MeshData, rings: &[(f32, f32, f32, f32)], color: [f32; 4]) {
    push_tube_of(mesh, SIDES, rings, color);
}

/// The same with as many corners to a ring as `around`.
fn push_tube_of(
    mesh: &mut MeshData,
    around: usize,
    rings: &[(f32, f32, f32, f32)],
    color: [f32; 4],
) {
    let base = mesh.positions.len() as u32;
    let mut push = |at: Vec3, normal: Vec3| {
        mesh.positions.push([at.x, at.y, at.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
        mesh.uvs.push([0.0, 0.0]);
        mesh.colors.push(color);
    };
    for (index, (y, back, wide, deep)) in rings.iter().enumerate() {
        let above = rings[index.saturating_sub(1)];
        let below = rings[(index + 1).min(rings.len() - 1)];
        // How much wider it gets on the way down.
        let falls = (above.0 - below.0).max(1e-4);
        let widens = ((below.2 + below.3) - (above.2 + above.3)) * 0.5 / falls;
        for corner in 0..around {
            let (sin, cos) = (corner as f32 / around as f32 * TAU).sin_cos();
            let at = Vec3::new(cos * wide, *y, back + sin * deep);
            let out = Vec3::new(cos * deep, widens * wide.min(*deep), sin * wide);
            push(at, out.normalize_or(Vec3::Y));
        }
    }
    let ends = [(rings.first(), Vec3::Y), (rings.last(), -Vec3::Y)];
    for (end, normal) in ends {
        if let Some((y, back, wide, deep)) = end {
            let bulge = wide.min(*deep) * 0.35;
            push(Vec3::new(0.0, *y + normal.y * bulge, *back), normal);
        }
    }
    let sides = around as u32;
    let last = rings.len() as u32 - 1;
    for ring in 0..last {
        for corner in 0..sides {
            let next = (corner + 1) % sides;
            let (a, b) = (base + ring * sides + corner, base + ring * sides + next);
            let (c, d) = (a + sides, b + sides);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    let top = base + (last + 1) * sides;
    for corner in 0..sides {
        let next = (corner + 1) % sides;
        mesh.indices.extend([top, base + next, base + corner]);
        let low = base + last * sides;
        mesh.indices.extend([top + 1, low + corner, low + next]);
    }
}

/// Adds an ellipsoid round `middle` with half the size `half`, both in
/// metres. `swell` says how far out it is each way, as a share.
pub(super) fn push_blob(
    mesh: &mut MeshData,
    middle: Vec3,
    half: Vec3,
    color: [f32; 4],
    swell: impl Fn(Vec3) -> f32,
) {
    push_blob_of(mesh, (SIDES, LAYERS), (middle, half), color, swell);
}

/// The same with as many corners to a ring and as many rings as `fine`, round a middle and with
/// half a size.
pub(super) fn push_blob_of(
    mesh: &mut MeshData,
    fine: (usize, usize),
    (middle, half): (Vec3, Vec3),
    color: [f32; 4],
    swell: impl Fn(Vec3) -> f32,
) {
    let (around, layers) = fine;
    let base = mesh.positions.len() as u32;
    for layer in 0..=layers {
        let (ring, up) = (layer as f32 / layers as f32 * PI).sin_cos();
        for corner in 0..around {
            let (sin, cos) = (corner as f32 / around as f32 * TAU).sin_cos();
            let way = Vec3::new(cos * ring, up, sin * ring);
            let at = middle + way.mul_elements(half) * swell(way);
            let normal = Vec3::new(way.x / half.x, way.y / half.y, way.z / half.z);
            let normal = normal.normalize_or(Vec3::Y);
            mesh.positions.push([at.x, at.y, at.z]);
            mesh.normals.push([normal.x, normal.y, normal.z]);
            mesh.uvs.push([0.0, 0.0]);
            mesh.colors.push(color);
        }
    }
    let sides = around as u32;
    for layer in 0..layers as u32 {
        for corner in 0..sides {
            let next = (corner + 1) % sides;
            let (a, b) = (base + layer * sides + corner, base + layer * sides + next);
            let (c, d) = (a + sides, b + sides);
            if layer > 0 {
                mesh.indices.extend([a, b, c]);
            }
            if layer + 1 < layers as u32 {
                mesh.indices.extend([b, d, c]);
            }
        }
    }
}

/// Adds a part to a mesh of many, turned, moved, scaled and coloured.
fn add(mesh: &mut MeshData, part: &MeshData, at: (Vec3, Quat), scale: Vec3, color: [f32; 4]) {
    let base = mesh.positions.len() as u32;
    let (from, turned) = at;
    // What came before may have none: they are for faces only.
    mesh.uvs.resize(mesh.positions.len(), [0.0, 0.0]);
    for (position, normal) in part.positions.iter().zip(&part.normals) {
        let here = Vec3::new(position[0], position[1], position[2]).mul_elements(scale);
        let placed = from + turned.rotate(here);
        // A stretched face looks more the way it was not stretched.
        let own = Vec3::new(
            normal[0] / scale.x,
            normal[1] / scale.y,
            normal[2] / scale.z,
        );
        let normal = turned.rotate(own.normalize_or(Vec3::Y));
        mesh.positions.push([placed.x, placed.y, placed.z]);
        mesh.normals.push([normal.x, normal.y, normal.z]);
    }
    mesh.uvs.extend(&part.uvs);
    mesh.colors.extend(part.colors.iter().map(|own| {
        [
            own[0] * color[0],
            own[1] * color[1],
            own[2] * color[2],
            color[3],
        ]
    }));
    mesh.indices.extend(part.indices.iter().map(|i| base + i));
}

/// Adds someone `height_m` tall in a pose to a mesh, with their feet at
/// `floor` metres up. Gives how much higher than the pose says they had to be put for that, in
/// metres.
pub(crate) fn body_mesh(
    mesh: &mut MeshData,
    height_m: f32,
    floor: f32,
    (shirt, looks): ([f32; 4], Looks),
    pose: &Pose,
    fineness: Fineness,
) -> f32 {
    let begins = mesh.positions.len();
    let looks = looks.dressed_in(shirt).as_tall_as(height_m);
    let scale = height_m / MADE_FOR_M;
    let frames = Frames::built(pose, built(looks));
    let mut low = f32::MAX;
    for (part, joint) in Part::all(looks) {
        let part_begins = mesh.positions.len();
        let (from, turned) = frames.at(joint);
        let stretch = part.stretch(looks).mul_elements(frames.stretch(joint));
        let from = from * scale + Vec3::new(0.0, floor, 0.0);
        let color = looks.color(part.cloth(), shirt);
        add(
            mesh,
            &fineness.of(part),
            (from, turned),
            stretch * scale,
            color,
        );
        // Toes that hang are the lowest there is of someone in the air. A paddle goes under
        // what they stand on.
        if part != Part::Paddle {
            let own = mesh.positions.iter().skip(part_begins);
            low = own.map(|at| at[1]).fold(low, f32::min);
        }
    }
    let lift = (floor - low).max(0.0);
    for position in &mut mesh.positions[begins..] {
        position[1] += lift;
    }
    lift
}

/// A trunk by itself, `size` metres large round the origin.
pub(crate) fn torso_mesh(size: Vec3, shirt: [f32; 4]) -> MeshData {
    let mut mesh = MeshData::default();
    push_blob(&mut mesh, Vec3::ZERO, size * 0.5, shirt, squared);
    mesh
}

/// How far out a rounded box is each way, as a share of the ellipsoid that
/// touches its sides.
pub(super) fn squared(way: Vec3) -> f32 {
    let widest = way.x.abs().max(way.y.abs()).max(way.z.abs()).max(1e-3);
    1.0 + (1.0 / widest - 1.0) * 0.55
}

/// A limb by itself, its joint `length_m` over the next one and the middle of
/// the two at the origin. A shin has its shoe.
pub(crate) fn limb_mesh(part: Part, length_m: f32, looks: Looks, shirt: [f32; 4]) -> MeshData {
    let made_m = match part {
        Part::UpperArm => UPPER_ARM_M,
        Part::Forearm(_) => FOREARM_M - PALM_M,
        Part::Thigh => THIGH_M,
        _ => SHIN_M + ANKLE_M,
    };
    let scale = length_m / made_m;
    let from = Vec3::new(0.0, length_m * 0.5, 0.0);
    let mut mesh = MeshData::default();
    let mut hang = |part: Part, at: Vec3| {
        let color = looks.color(part.cloth(), shirt);
        let at = (at, Quat::IDENTITY);
        let stretch = part.stretch(looks);
        add(&mut mesh, &part.mesh(), at, stretch * scale, color);
    };
    // What hangs over both legs cannot be on one by itself.
    let looks = looks.dressed_in(shirt).in_trousers();
    for part in part.worn_as(looks) {
        hang(part, from);
    }
    if part == Part::Shin {
        for part in Part::Shoe(looks.footwear()).worn_as(looks) {
            hang(part, from - Vec3::new(0.0, SHIN_M * scale, 0.0));
        }
    }
    mesh
}

/// A head by itself, `size` metres large round the origin.
pub(crate) fn head_mesh(size: Vec3, looks: Looks, shirt: [f32; 4]) -> MeshData {
    let mut mesh = MeshData::default();
    // From the chin to the top of the hair, and from ear to ear.
    let (low, high) = (SKULL.y - SKULL_M.y * 1.1, SKULL.y + SKULL_M.y * HAIR_OUT);
    let scale = size.y / (high - low);
    let from = Vec3::new(0.0, -(low + high) * 0.5 * scale, 0.0);
    let looks = looks.dressed_in(shirt);
    let guise = *looks.guise();
    let eyes = guise.color(Feature::Eyes).unwrap_or_default();
    let parts = [
        Some(Part::Head(Face::of(&guise))),
        Some(Part::Eyes(eyes.map(f32::to_bits))),
        looks.hair().map(Part::Hair),
        (looks.beard() != Beard::Shaved).then(|| Part::Beard(looks.beard())),
    ];
    for part in parts.into_iter().flatten() {
        let color = looks.color(part.cloth(), shirt);
        let mut own = part.mesh();
        // Without the neck, which stays on the trunk. Hair hangs on.
        if !matches!(part, Part::Hair(_)) {
            let is_left = |index: &u32| {
                let at = own.positions.get(*index as usize);
                at.is_some_and(|at| at[1] > low)
            };
            let faces = own.indices.as_chunks::<3>().0.iter();
            let left = faces.filter(|corners| corners.iter().any(is_left));
            own.indices = left.flatten().copied().collect();
            for position in &mut own.positions {
                position[1] = position[1].max(low);
            }
        }
        add(
            &mut mesh,
            &own,
            (from, Quat::IDENTITY),
            Vec3::splat(scale),
            color,
        );
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limb_by_itself_fills_the_length_between_its_joints() {
        for (part, past_m) in [
            (Part::UpperArm, 0.06),
            (Part::Forearm(Hand::STRAIGHT), 0.19),
            (Part::Thigh, 0.07),
            (Part::Shin, 0.05),
        ] {
            let mesh = limb_mesh(part, 0.42, Looks::of(3), [0.2, 0.4, 0.8, 1.0]);
            let up = mesh.positions.iter().map(|at| at[1]);
            let (low, high) = up.fold((f32::MAX, f32::MIN), |(low, high), at| {
                (low.min(at), high.max(at))
            });
            assert!((0.18..0.31).contains(&high), "{part:?} up to {high}");
            assert!((low + 0.21).abs() < past_m, "{part:?} down to {low}");
        }
    }

    /// Everything there is to wear and carry, on both trunks.
    fn every_kind() -> impl Iterator<Item = (Part, Joint)> {
        let on_head = (Hair::ALL.iter().filter(|hair| **hair != Hair::Bald))
            .map(|hair| Part::Hair(*hair))
            .chain(Hat::ALL.iter().skip(1).map(|hat| Part::Hat(*hat)))
            .chain(Glasses::ALL.iter().skip(1).map(|it| Part::Glasses(*it)))
            .chain(Beard::ALL.iter().skip(1).map(|it| Part::Beard(*it)));
        let on_trunk = [0, 1].into_iter().flat_map(|frame| {
            let guise = *Looks::of(1).guise();
            let trunk = Trunk::of(&guise.with(Feature::Frame, frame));
            let bags = Bag::ALL.iter().skip(1);
            let necks = Neckwear::ALL.iter().skip(1);
            [false, true].into_iter().flat_map(move |over| {
                let bags = bags.clone().map(move |it| Part::Bag(*it, trunk, over));
                bags.chain(necks.clone().map(move |it| Part::Neck(*it, trunk, over)))
            })
        });
        let on_wrists = Wristwear::ALL.iter().skip(1);
        let on_wrists =
            on_wrists.flat_map(|it| [true, false].map(|is_left| Part::Wrist(*it, is_left)));
        let all = on_head.chain(on_trunk).chain(on_wrists);
        all.map(|part| (part, Joint::Neck))
    }

    #[test]
    fn nothing_worn_is_heavy_to_draw() {
        for (part, _) in every_kind() {
            let count = part.mesh().triangle_count();
            assert!(count < 7_500, "{part:?} has {count} triangles");
        }
    }

    #[test]
    fn every_part_is_whole_and_faces_outwards() {
        for (part, _) in Part::all(
            Looks::of(1)
                .with_guitar(true)
                .with_phone(true)
                .under_umbrella(true),
        )
        .chain(
            [
                Part::ShutLids,
                Part::Mouth,
                Part::BareArm,
                Part::Skirt,
                Part::SmallPhone,
                Part::Forearm(Hand::STRAIGHT),
                Part::Sleeve,
                Part::LongArm,
                Part::Hand(Hand::STRAIGHT),
                Part::Thigh,
                Part::Shin,
                Part::ShortLeg,
                Part::Knee,
                Part::BareShin,
            ]
            .map(|part| (part, Joint::Neck)),
        )
        // Everything that some of many people wear.
        .chain((0..400).flat_map(|id| Part::all(Looks::of(id))))
        .chain(Footwear::ALL.iter().flat_map(|footwear| {
            let shoe = Part::Shoe(*footwear).worn_as(Looks::of(1));
            shoe.map(|part| (part, Joint::Neck))
        }))
        .chain(Costume::ALL.map(|costume| (Part::Worn(costume), Joint::Chest)))
        .chain(every_kind())
        {
            let mesh = part.mesh();
            mesh.validate().unwrap();
            // What it encloses is positive where its faces look out.
            let at = |i: u32| {
                let [x, y, z] = mesh.positions[i as usize];
                Vec3::new(x, y, z)
            };
            let volume: f32 = mesh
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .map(|t| at(t[0]).dot(at(t[1]).cross(at(t[2]))) / 6.0)
                .sum();
            assert!(volume > 5e-6, "{part:?} encloses {volume}");
            // None is lit from behind.
            for t in mesh.indices.as_chunks::<3>().0 {
                let faces = (at(t[1]) - at(t[0])).cross(at(t[2]) - at(t[0]));
                let normal = Vec3::from_array(mesh.normals[t[0] as usize]);
                let along = faces.dot(normal);
                assert!(along > 0.0, "{part:?} at {:?}: {along:e}", at(t[0]));
            }
        }
    }

    #[test]
    fn whoever_builds_wears_a_hard_hat_trousers_and_boots() {
        for shirt in crate::play::BUILDER_COLORS {
            for looks in (0..60).map(|id| Looks::of(id).dressed_in(shirt)) {
                assert_eq!(looks.hat(), Hat::Cap);
                let hat = looks.color(Cloth::Helmet, shirt);
                assert!(hat[0] > 0.7, "{hat:?}");
                assert_eq!(looks.bottom(), Bottom::Trousers);
                assert_eq!(looks.footwear(), Footwear::Boots);
                assert!(!Part::all(looks).any(|(worn, _)| worn == Part::Skirt));
            }
        }
        let others = (0..60).map(|id| Looks::of(id).dressed_in([0.7, 0.2, 0.2, 1.0]));
        assert!(others.filter(|looks| looks.hat() == Hat::Bare).count() > 20);
    }

    #[test]
    fn people_look_different_and_always_the_same() {
        assert_eq!(Looks::of(17), Looks::of(17));
        let mut seen: Vec<Looks> = (0..40).map(Looks::of).collect();
        seen.sort_by_key(|looks| format!("{looks:?}"));
        seen.dedup();
        assert!(seen.len() > 30, "{} of 40 differ", seen.len());
        // The police wear one cloth.
        let blue = [0.05, 0.07, 0.15, 1.0];
        let trousers = Looks::of(3).dressed_in(blue).color(Cloth::Trousers, blue);
        assert!(trousers[2] > trousers[0] && trousers[2] < 0.15);
        let wears = |shirt, part| {
            let who = (0..60).map(|id| Looks::of(id).dressed_in(shirt));
            who.filter(|looks| Part::all(*looks).any(|(worn, _)| worn == part))
                .count()
        };
        for part in [
            Part::ShortLeg,
            Part::Sleeve,
            Part::Hat(Hat::Cap),
            Part::Skirt,
        ] {
            assert!((1..40).contains(&wears([0.7, 0.2, 0.2, 1.0], part)));
            for uniform in [blue].into_iter().chain(crate::play::UNIFORM_COLORS) {
                assert_eq!(wears(uniform, part), 0, "{part:?} with a uniform");
            }
        }
    }
}
