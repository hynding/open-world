//! The parts of a body and what they look like.
//!
//! Every part is made for someone 1.8 m tall and scaled to who it is drawn
//! for. Its origin is the joint it turns about: the arms and legs hang from
//! theirs along -Y, and the body and the head stand on theirs. Parts are
//! white where the material gives the colour, so that people share them.

use super::coarse::Fineness;
use super::form::{Own, PLAIN, Place, Ring, eased, push_form, push_form_of, shade, smooth};
use super::pose::{Frames, Joint, Pose};
use super::worn::Costume;
use crate::primitives::push_box;
use ow_math::{Quat, Vec3};
use ow_port_render::MeshData;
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

const WHITE: [f32; 4] = [1.0; 4];
/// What a sole, an eye and lips are of the colour round them.
const SOLE: [f32; 4] = [0.45, 0.43, 0.42, 1.0];
/// How thick a sole is, in metres.
const SOLE_M: f32 = 0.022;
const EYE: [f32; 4] = [0.08, 0.07, 0.07, 1.0];
const EYE_WHITE: [f32; 4] = [1.6, 1.7, 1.8, 1.0];
const IRIS: [f32; 4] = [0.2, 0.13, 0.09, 1.0];
const LID: [f32; 4] = [0.93, 0.88, 0.86, 1.0];
const IN_EAR: [f32; 4] = [0.75, 0.66, 0.63, 1.0];
const BROW: [f32; 4] = [0.3, 0.26, 0.24, 1.0];
const LIPS: [f32; 4] = [0.8, 0.55, 0.52, 1.0];

/// The colours of skin, hair and trousers there are, as linear red, green and
/// blue.
const SKINS: [[f32; 3]; 7] = [
    [0.78, 0.55, 0.42],
    [0.7, 0.45, 0.32],
    [0.6, 0.36, 0.23],
    [0.46, 0.26, 0.155],
    [0.32, 0.17, 0.1],
    [0.2, 0.105, 0.065],
    [0.13, 0.068, 0.045],
];
const HAIRS: [[f32; 3]; 7] = [
    [0.012, 0.01, 0.01],
    [0.025, 0.016, 0.012],
    [0.06, 0.033, 0.02],
    [0.13, 0.07, 0.035],
    [0.36, 0.23, 0.1],
    [0.4, 0.4, 0.4],
    [0.2, 0.06, 0.025],
];
const HELMETS: [[f32; 3]; 5] = [
    [0.03, 0.03, 0.035],
    [0.7, 0.7, 0.7],
    [0.5, 0.04, 0.03],
    [0.04, 0.12, 0.35],
    [0.15, 0.15, 0.16],
];
/// How many of the hair colours go with every skin.
const DARK_HAIRS: u64 = 3;
/// The skins from which on hair is dark.
const DARK_HAIRED_FROM: u64 = 4;
const TROUSERS: [[f32; 3]; 6] = [
    [0.03, 0.05, 0.11],
    [0.06, 0.1, 0.19],
    [0.025, 0.025, 0.028],
    [0.28, 0.21, 0.13],
    [0.12, 0.12, 0.13],
    [0.09, 0.1, 0.06],
];
const SHOES: [[f32; 3]; 6] = [
    [0.68, 0.67, 0.64],
    [0.03, 0.03, 0.032],
    [0.11, 0.06, 0.035],
    [0.3, 0.31, 0.33],
    [0.68, 0.67, 0.64],
    [0.05, 0.08, 0.16],
];
/// The one of these that goes with a uniform.
const BLACK_SHOES: u8 = 1;
const UMBRELLAS: [[f32; 3]; 6] = [
    [0.02, 0.02, 0.022],
    [0.02, 0.02, 0.022],
    [0.02, 0.035, 0.1],
    [0.32, 0.03, 0.04],
    [0.03, 0.14, 0.09],
    [0.5, 0.33, 0.04],
];
/// Of so many people, one leaves home without an umbrella.
const GOES_WITHOUT_ONE_IN: u8 = 3;
/// Whoever wears a shirt whose luminance is below this, as the police do, wears trousers
/// of the same cloth.
const UNIFORM_BELOW: f32 = 0.13;

/// Of so many people one wears each of these: short trousers, long sleeves, a cap and dark
/// glasses. Of so many with short hair one has a beard.
const SHORTS_ONE_IN: u64 = 3;
const LONG_SLEEVES_ONE_IN: u64 = 4;
const CAP_ONE_IN: u64 = 6;
const SHADES_ONE_IN: u64 = 5;
const BEARD_ONE_IN: u64 = 4;

/// What tells one person from another besides their clothes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct Looks {
    skin: u8,
    hair: u8,
    trousers: u8,
    long_hair: bool,
    helmet: bool,
    guitar: bool,
    paddle: bool,
    phone: bool,
    costume: Option<Costume>,
    /// Which umbrella they own, and whether it is up.
    umbrella: u8,
    is_under_umbrella: bool,
    shorts: bool,
    long_sleeves: bool,
    cap: bool,
    shades: bool,
    beard: bool,
    suit: bool,
}

impl Looks {
    /// The looks that go with a number: always the same, and spread evenly.
    pub(crate) fn of(number: u64) -> Self {
        // The number is stirred, or people met one after another would look
        // alike.
        let mut stirred = number.wrapping_add(0x9e37_79b9_7f4a_7c15);
        stirred = (stirred ^ (stirred >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        stirred = (stirred ^ (stirred >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        stirred ^= stirred >> 31;
        let mut pick = |of: u64| {
            let one = stirred % of;
            stirred /= of;
            one
        };
        let skin = pick(SKINS.len() as u64);
        let hairs = if skin >= DARK_HAIRED_FROM {
            DARK_HAIRS
        } else {
            HAIRS.len() as u64
        };
        let hair = pick(hairs) as u8;
        let trousers = pick(TROUSERS.len() as u64) as u8;
        let long_hair = pick(5) < 2;
        Self {
            skin: skin as u8,
            hair,
            trousers,
            long_hair,
            helmet: false,
            guitar: false,
            paddle: false,
            phone: false,
            costume: None,
            umbrella: pick(UMBRELLAS.len() as u64 * u64::from(GOES_WITHOUT_ONE_IN)) as u8,
            is_under_umbrella: false,
            shorts: pick(SHORTS_ONE_IN) == 0,
            long_sleeves: pick(LONG_SLEEVES_ONE_IN) == 0,
            cap: pick(CAP_ONE_IN) == 0,
            shades: pick(SHADES_ONE_IN) == 0,
            beard: pick(BEARD_ONE_IN) == 0 && !long_hair,
            suit: false,
        }
    }

    /// The same person in a shirt of a colour: whoever wears a uniform has all of it on.
    pub(crate) fn dressed_in(self, shirt: [f32; 4]) -> Self {
        if luminance(shirt) >= UNIFORM_BELOW {
            return self;
        }
        Self {
            shorts: false,
            long_sleeves: false,
            cap: false,
            ..self
        }
    }

    /// The same person dressed for the beach.
    pub(crate) fn for_the_beach(self) -> Self {
        Self {
            shorts: true,
            long_sleeves: false,
            suit: false,
            ..self
        }
    }

    /// The same person with a helmet on, or without.
    pub(crate) fn in_helmet(self, helmet: bool) -> Self {
        Self { helmet, ..self }
    }

    /// The same person in a helmet and a suit for the air, which covers arms and legs.
    pub(crate) fn in_suit(self) -> Self {
        Self {
            helmet: true,
            shorts: false,
            long_sleeves: true,
            suit: true,
            ..self
        }
    }

    /// The same person with a guitar, or without.
    pub(crate) fn with_guitar(self, guitar: bool) -> Self {
        Self { guitar, ..self }
    }

    /// The same person with a paddle, or without.
    pub(crate) fn with_paddle(self, paddle: bool) -> Self {
        Self { paddle, ..self }
    }

    /// The same person with a phone held up, or without.
    pub(crate) fn with_phone(self, phone: bool) -> Self {
        Self { phone, ..self }
    }

    /// The same person with what they wear or carry on some day, or without.
    pub(crate) fn in_costume(self, costume: Option<Costume>) -> Self {
        let own_hat = !matches!(
            costume,
            Some(Costume::Sheet | Costume::Witch | Costume::Gown)
        );
        Self {
            costume,
            cap: self.cap && own_hat,
            shades: self.shades && own_hat,
            beard: self.beard && own_hat,
            ..self
        }
    }

    /// Whether they have an umbrella with them.
    pub(crate) fn has_umbrella(&self) -> bool {
        !self.umbrella.is_multiple_of(GOES_WITHOUT_ONE_IN)
    }

    /// The same person with their umbrella up, or down and out of sight.
    pub(crate) fn under_umbrella(self, is_under_umbrella: bool) -> Self {
        Self {
            is_under_umbrella,
            ..self
        }
    }

    /// Whether their umbrella is up.
    pub(crate) fn is_under_umbrella(&self) -> bool {
        self.is_under_umbrella
    }

    /// The colour of a kind of cloth, or of what is not covered by any, for
    /// someone in a shirt of colour `shirt`.
    pub(crate) fn color(&self, cloth: Cloth, shirt: [f32; 4]) -> [f32; 4] {
        let of = |colors: &[[f32; 3]], index: u8| {
            let [red, green, blue] = colors.get(usize::from(index)).copied().unwrap_or([0.5; 3]);
            [red, green, blue, shirt[3]]
        };
        match cloth {
            Cloth::Shirt => shirt,
            Cloth::Own => WHITE,
            Cloth::Skin => of(&SKINS, self.skin),
            Cloth::Hair => of(&HAIRS, self.hair),
            Cloth::Helmet => of(&HELMETS, (self.hair + self.trousers) % HELMETS.len() as u8),
            Cloth::Shoes if self.suit || luminance(shirt) < UNIFORM_BELOW => {
                of(&SHOES, BLACK_SHOES)
            }
            Cloth::Shoes => of(&SHOES, (self.skin + self.trousers * 5 + self.hair) % 6),
            Cloth::Umbrella => of(&UMBRELLAS, self.umbrella / GOES_WITHOUT_ONE_IN),
            Cloth::Trousers if self.suit || luminance(shirt) < UNIFORM_BELOW => {
                [shirt[0] * 0.7, shirt[1] * 0.7, shirt[2] * 0.7, shirt[3]]
            }
            Cloth::Trousers => of(&TROUSERS, self.trousers),
        }
    }
}

/// How bright a linear colour is, from 0 to 1.
fn luminance(color: [f32; 4]) -> f32 {
    color[0] * 0.2126 + color[1] * 0.7152 + color[2] * 0.0722
}

/// What a part is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Cloth {
    Shirt,
    Trousers,
    Shoes,
    Skin,
    Hair,
    Helmet,
    Umbrella,
    /// Nothing of theirs: it has colours of its own.
    Own,
}

/// One part of a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Part {
    Hips,
    Chest,
    Head,
    Hair,
    LongHair,
    Helmet,
    UpperArm,
    Forearm,
    /// The lower half of a long sleeve, and the hand that comes out of it.
    Sleeve,
    Hand,
    Thigh,
    Shin,
    /// The leg of short trousers, the knee under it and the bare shin.
    ShortLeg,
    Knee,
    BareShin,
    Shoe,
    Cap,
    Shades,
    Beard,
    Guitar,
    Phone,
    Umbrella,
    Paddle,
    /// What somebody wears or carries on some day.
    Worn(Costume),
}

impl Part {
    /// What it is of.
    pub(crate) fn cloth(self) -> Cloth {
        match self {
            Self::Chest | Self::UpperArm | Self::Sleeve => Cloth::Shirt,
            Self::Hips | Self::Thigh | Self::ShortLeg | Self::Shin => Cloth::Trousers,
            Self::Shoe => Cloth::Shoes,
            Self::Head | Self::Forearm | Self::Hand | Self::Knee | Self::BareShin => Cloth::Skin,
            Self::Hair | Self::LongHair | Self::Beard => Cloth::Hair,
            Self::Helmet | Self::Cap => Cloth::Helmet,
            Self::Guitar | Self::Phone | Self::Shades | Self::Paddle | Self::Worn(_) => Cloth::Own,
            Self::Umbrella => Cloth::Umbrella,
        }
    }

    /// Whether it is a head or close round one.
    pub(crate) fn is_on_head(self) -> bool {
        matches!(
            self,
            Self::Head
                | Self::Hair
                | Self::LongHair
                | Self::Helmet
                | Self::Cap
                | Self::Shades
                | Self::Beard
        )
    }

    /// What someone is made of: each part and the joint it hangs on.
    pub(crate) fn all(looks: Looks) -> impl Iterator<Item = (Self, Joint)> {
        let hair = if looks.helmet {
            Self::Helmet
        } else if looks.long_hair {
            Self::LongHair
        } else {
            Self::Hair
        };
        let limbs = [0, 1].into_iter().flat_map(move |side| {
            let hung =
                |part: Self, joint: Joint| Self::worn_as(part, looks).map(move |p| (p, joint));
            hung(Self::UpperArm, Joint::Shoulder(side))
                .chain(hung(Self::Forearm, Joint::Elbow(side)))
                .chain(hung(Self::Thigh, Joint::Hip(side)))
                .chain(hung(Self::Shin, Joint::Knee(side)))
                .chain(hung(Self::Shoe, Joint::Ankle(side)))
        });
        let on_head = !looks.helmet;
        [
            (Self::Hips, Joint::Hips),
            (Self::Chest, Joint::Chest),
            (Self::Head, Joint::Neck),
            (hair, Joint::Neck),
        ]
        .into_iter()
        .chain(limbs)
        .chain((looks.cap && on_head).then_some((Self::Cap, Joint::Neck)))
        .chain((looks.shades && on_head).then_some((Self::Shades, Joint::Neck)))
        .chain((looks.beard && on_head).then_some((Self::Beard, Joint::Neck)))
        .chain(looks.guitar.then_some((Self::Guitar, Joint::Chest)))
        .chain(looks.phone.then_some((Self::Phone, Joint::Chest)))
        .chain(looks.paddle.then_some((Self::Paddle, Joint::Paddle)))
        .chain(
            looks
                .costume
                .map(|costume| (Self::Worn(costume), Joint::Chest)),
        )
        .chain(
            looks
                .is_under_umbrella
                .then_some((Self::Umbrella, Joint::Chest)),
        )
    }

    /// What a limb is made of in somebody's clothes.
    fn worn_as(self, looks: Looks) -> impl Iterator<Item = Self> {
        let (first, second) = match self {
            Self::Forearm if looks.long_sleeves => (Self::Sleeve, Some(Self::Hand)),
            Self::Thigh if looks.shorts => (Self::ShortLeg, Some(Self::Knee)),
            Self::Shin if looks.shorts => (Self::BareShin, None),
            other => (other, None),
        };
        std::iter::once(first).chain(second)
    }

    /// The part itself, white where the material colours it.
    pub(crate) fn mesh(self) -> MeshData {
        let mut mesh = MeshData::default();
        match self {
            Self::Hips => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.1, 0.0, 0.15, 0.1),
                    (0.0, 0.006, 0.168, 0.118),
                    (-0.06, 0.01, 0.158, 0.114),
                    (-0.1, 0.004, 0.09, 0.075),
                    (-0.115, 0.0, 0.04, 0.045),
                ],
                WHITE,
                |_| PLAIN,
            ),
            Self::Chest => {
                push_form(&mut mesh, (24, 3), &TRUNK, WHITE, shirt_folds);
            }
            Self::Head => {
                push_tube(
                    &mut mesh,
                    &[
                        (0.13, 0.0, 0.05, 0.055),
                        (0.03, 0.008, 0.053, 0.056),
                        (-0.03, 0.012, 0.07, 0.066),
                    ],
                    [0.9, 0.9, 0.9, 1.0],
                );
                push_face(&mut mesh);
            }
            Self::Helmet => push_helmet(&mut mesh),
            Self::Hair => push_hair(&mut mesh),
            Self::LongHair => {
                push_hair(&mut mesh);
                push_tube(
                    &mut mesh,
                    &[
                        (0.2, 0.03, 0.08, 0.075),
                        (0.1, 0.048, 0.086, 0.052),
                        (0.0, 0.07, 0.084, 0.04),
                        (-0.09, 0.084, 0.05, 0.022),
                    ],
                    WHITE,
                );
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
            Self::Sleeve => push_form(
                &mut mesh,
                CLOTH_FINE,
                &[
                    (0.05, 0.0, 0.043, 0.046),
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
            Self::Hand => {
                let wrist = [(-0.2, 0.0, 0.024, 0.027), (-0.26, 0.0, 0.021, 0.026)];
                push_tube(&mut mesh, &wrist, WHITE);
                push_hand(&mut mesh);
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
            Self::Cap => push_cap(&mut mesh),
            Self::Shades => push_shades(&mut mesh),
            Self::Beard => push_beard(&mut mesh),
            Self::Forearm => {
                push_tube(
                    &mut mesh,
                    &[
                        (0.05, 0.0, 0.037, 0.039),
                        (0.0, 0.0, 0.038, 0.041),
                        (-0.08, 0.0, 0.037, 0.039),
                        (-0.23, 0.0, 0.025, 0.028),
                    ],
                    WHITE,
                );
                push_hand(&mut mesh);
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
            Self::Shoe => push_shoe(&mut mesh),
            Self::Guitar => push_guitar(&mut mesh),
            Self::Phone => push_phone(&mut mesh),
            Self::Umbrella => push_umbrella(&mut mesh),
            Self::Paddle => push_paddle(&mut mesh),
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
        mesh
    }
}

/// How many corners the rings of clothes have, and how many rings from each to the next.
const CLOTH_FINE: (usize, usize) = (16, 3);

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

/// Folds round a limb where it bends, deepest at the first height and gone at the second, both
/// in metres, and so many metres deep.
fn creases(place: Place, (from_m, to_m): (f32, f32), deep_m: f32) -> Own {
    let share = 1.0 - place.between(from_m, to_m);
    // They run a little aslant, and are not as deep all the way round.
    let turn = place.up_m * 190.0 + place.right * 1.7 + (place.turned_rad() * 2.0).sin();
    let fold = turn.sin() * (0.65 + 0.35 * place.behind) * share;
    (fold * deep_m, 1.0 + fold * 0.13)
}

/// Folds that hang down from the first height, where they begin, to the second, both in metres,
/// and are so many metres deep there.
fn hanging(place: Place, (from_m, to_m): (f32, f32), deep_m: f32) -> Own {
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

/// The folds and the hem of a short sleeve.
fn sleeve_folds(place: Place) -> Own {
    let (out_m, bright) = hanging(place, (-0.06, -0.24), 0.0035);
    let (at_elbow, by_elbow) = creases(place, (-0.24, -0.1), 0.0016);
    let hem = if place.up_m < -0.225 { 0.88 } else { 1.0 };
    (out_m + at_elbow, bright * by_elbow * hem)
}

/// The middle of a hand and half its size, from the elbow, in metres.
const HAND: Vec3 = Vec3::new(0.0, -0.31, -0.006);

/// The middle of the skull and half its size, from the neck, in metres.
const SKULL: Vec3 = Vec3::new(0.0, 0.18, 0.0);
const SKULL_M: Vec3 = Vec3::new(0.075, 0.105, 0.096);
/// How much the hair stands out from the skull, and lies under the skin where
/// the face is.
const HAIR_OUT: f32 = 1.09;
const HAIR_UNDER: f32 = 0.9;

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

/// How much a helmet stands out from the skull.
const HELMET_OUT: f32 = 1.3;

fn push_helmet(mesh: &mut MeshData) {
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

/// Where each finger begins ahead of the middle of the hand, how long it is and how thick, from
/// the first to the last, in metres.
const FINGERS_M: [(f32, f32, f32); 4] = [
    (-0.03, 0.074, 0.0092),
    (-0.0105, 0.084, 0.0095),
    (0.009, 0.078, 0.009),
    (0.0265, 0.06, 0.008),
];
/// How high over the middle of the hand the fingers begin, in metres.
const KNUCKLES_M: f32 = -0.004;

/// A palm with four fingers, and the thumb ahead of it.
fn push_hand(mesh: &mut MeshData) {
    let knuckles_m = HAND.y + KNUCKLES_M;
    push_form(
        mesh,
        (10, 2),
        &[
            (HAND.y + 0.075, HAND.z + 0.004, 0.02, 0.025),
            (HAND.y + 0.045, HAND.z, 0.0195, 0.034),
            (HAND.y + 0.015, HAND.z, 0.017, 0.0405),
            (knuckles_m - 0.004, HAND.z, 0.0135, 0.039),
        ],
        WHITE,
        |_| PLAIN,
    );
    for (ahead_m, long_m, thick_m) in FINGERS_M {
        let ring = |share: f32, thick: f32| {
            // They are a little closer together at their tips.
            let back_m = HAND.z + ahead_m * (1.0 - 0.12 * share);
            let thick_m = thick_m * thick;
            (knuckles_m - long_m * share, back_m, thick_m, thick_m)
        };
        push_form(
            mesh,
            (6, 1),
            &[
                ring(-0.1, 0.9),
                ring(0.2, 1.0),
                ring(0.5, 0.94),
                ring(0.8, 0.86),
                ring(1.0, 0.55),
            ],
            WHITE,
            |_| PLAIN,
        );
    }
    let thumb = HAND + Vec3::new(0.0, 0.016, -0.041);
    push_blob(mesh, thumb, Vec3::new(0.0105, 0.04, 0.0125), WHITE, |_| 1.0);
}

/// The skull and the jaw from the crown to the chin, as the rings of a tube: height, how far
/// behind the neck, half the width and half the depth, in metres.
const FACE: [(f32, f32, f32, f32); 13] = [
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

/// How much a cap stands out from the skull: over the hair.
const CAP_OUT: f32 = 1.15;
/// The glass and the frame of dark glasses.
const SHADE: [f32; 4] = [0.012, 0.012, 0.016, 1.0];

/// A cap with its peak ahead.
fn push_cap(mesh: &mut MeshData) {
    push_blob_of(
        mesh,
        (HEAD_SIDES, HEAD_LAYERS),
        (SKULL, SKULL_M),
        WHITE,
        |way| {
            if way.y > 0.42 { CAP_OUT } else { HAIR_UNDER }
        },
    );
    let peak = SKULL + Vec3::new(0.0, 0.05, -0.122);
    push_blob(mesh, peak, Vec3::new(0.068, 0.007, 0.075), WHITE, |_| 1.0);
}

fn push_shades(mesh: &mut MeshData) {
    for side in [-1.0, 1.0] {
        let glass = Vec3::new(side * 0.031, 0.175, -0.08);
        push_blob(mesh, glass, Vec3::new(0.028, 0.02, 0.024), SHADE, |_| 1.0);
        let arm = Vec3::new(side * 0.068, 0.182, -0.035);
        push_blob(mesh, arm, Vec3::new(0.008, 0.004, 0.055), SHADE, |_| 1.0);
    }
    let bridge = Vec3::new(0.0, 0.181, -0.098);
    push_blob(mesh, bridge, Vec3::new(0.013, 0.004, 0.005), SHADE, |_| 1.0);
}

/// How many corners the rings of a head have, and how many rings from each to the next.
const FACE_FINE: (usize, usize) = (44, 4);
/// How much closer together the corners are in the middle of the face, as a share.
const FACE_CLOSER: f32 = 0.35;
/// The eyes: how far out from the middle, and how high, in metres.
const EYES_M: (f32, f32) = (0.031, 0.177);
/// How big the ball of an eye is, from its middle, in metres.
const EYE_M: f32 = 0.0128;
/// How fine its lids are, and how bright their lashes are, as a share of the skin.
const LID_FINE: (usize, usize) = (24, 24);
const LASHES: f32 = 0.25;

/// A hill as high as one in its middle that falls off by so much across and up, all in metres.
fn hill(at: (f32, f32), middle: (f32, f32), falls: (f32, f32)) -> f32 {
    let (across, up) = ((at.0 - middle.0) / falls.0, (at.1 - middle.1) / falls.1);
    (-across * across - up * up).exp()
}

/// How far the features stand out at a place on the front of the face, in metres, how red it is
/// there, from 0 to 1, and how bright.
fn features(right_m: f32, up_m: f32) -> (f32, f32, f32) {
    // Both halves are alike.
    let at = (right_m.abs(), up_m);
    let down = ((0.194 - up_m) / 0.054).clamp(0.0, 1.0);
    let ends = eased((up_m - 0.135) / 0.008) * eased((0.204 - up_m) / 0.012);
    let bridge = hill((at.0, 0.0), (0.0, 0.0), (0.0065 + 0.0035 * down, 1.0));
    let nose = (0.004 + 0.0155 * down) * bridge * ends;
    let wings = 0.007 * hill(at, (0.0105, 0.1445), (0.0055, 0.006));
    let socket = -0.006 * hill(at, EYES_M, (0.017, 0.011));
    let over_eyes = 0.0035 * hill(at, (0.028, 0.197), (0.02, 0.007));
    let cheek = 0.003 * hill(at, (0.042, 0.148), (0.017, 0.016));
    let across = 1.0 - eased((at.0 - 0.008) / 0.017);
    // The corners of the mouth are a little higher.
    let up_m = up_m - 5.0 * at.0 * at.0;
    let upper = hill((0.0, up_m), (0.0, 0.1185), (1.0, 0.0036)) * across;
    let lower = hill((0.0, up_m), (0.0, 0.1085), (1.0, 0.0042)) * across;
    let shut = hill((at.0, up_m), (0.0, 0.1135), (0.021, 0.0019));
    let chin = 0.005 * hill(at, (0.0, 0.082), (0.017, 0.011));
    let under_lip = -0.0025 * hill(at, (0.0, 0.0985), (0.018, 0.005));
    let mouth = 0.0036 * upper + 0.0044 * lower - 0.0034 * shut;
    let out_m = nose + wings + socket + over_eyes + cheek + mouth + chin + under_lip;
    (out_m, (upper + lower).min(1.0), 1.0 - 0.55 * shut)
}

/// The skull with its nose, mouth and chin, the eyes between their lids, the brows and the ears.
fn push_face(mesh: &mut MeshData) {
    // The corners are closest together in the middle of the face.
    let turned = |corner: usize| {
        let way = corner as f32 / FACE_FINE.0 as f32 * 2.0 - 1.0;
        -PI * 0.5 + PI * way * (FACE_CLOSER + (1.0 - FACE_CLOSER) * way * way)
    };
    push_form_of(mesh, FACE_FINE, &FACE, turned, |at, place| {
        let front = eased((-place.behind - 0.2) * 2.5);
        let (out_m, red, bright) = features(at.x, at.y);
        let bright = 1.0 + (bright - 1.0) * front;
        let mut color = [bright, bright, bright, 1.0];
        for (channel, lip) in color.iter_mut().zip(LIPS) {
            *channel *= 1.0 + (lip - 1.0) * red * front;
        }
        (at - Vec3::Z * out_m * front, color)
    });
    for side in [-1.0, 1.0] {
        push_eye(mesh, side);
        push_brow(mesh, side);
        let ear = Vec3::new(side * 0.076, 0.157, 0.008);
        push_blob(mesh, ear, Vec3::new(0.009, 0.03, 0.018), WHITE, |_| 1.0);
        let inner = Vec3::new(side * 0.0795, 0.16, 0.003);
        push_blob(mesh, inner, Vec3::new(0.006, 0.017, 0.009), IN_EAR, |_| 1.0);
    }
}

/// An eye between its lids, to the right (1) or the left (-1).
fn push_eye(mesh: &mut MeshData, side: f32) {
    let eye = Vec3::new(side * EYES_M.0, EYES_M.1, -0.0697);
    let ball = Vec3::new(EYE_M, EYE_M, EYE_M);
    push_blob(mesh, eye, ball, EYE_WHITE, |_| 1.0);
    let ahead = eye - Vec3::Z * (EYE_M - 0.0006);
    let iris = Vec3::new(0.0052, 0.0052, 0.0012);
    push_blob(mesh, ahead, iris, IRIS, |_| 1.0);
    push_blob(mesh, ahead, Vec3::new(0.0027, 0.0027, 0.0016), EYE, |_| 1.0);
    let first_vertex = mesh.positions.len();
    // How far a place is past the edge of the lid that it is on: they meet in the corners.
    let past = |way: Vec3| {
        let open = (1.0 - way.x * way.x * 1.25).max(0.0);
        (way.y - 0.4 * open).max(-0.36 * open - way.y)
    };
    push_blob_of(mesh, LID_FINE, (eye, ball), LID, |way| {
        0.86 + 0.25 * eased(past(way) / 0.12 + 0.5)
    });
    // The lashes of the upper one.
    shade(mesh, first_vertex, |at| {
        let way = (at - eye).normalize_or(Vec3::Y);
        let edge = if way.y > 0.0 {
            eased((0.2 - past(way)) / 0.12)
        } else {
            0.0
        };
        1.0 + (LASHES - 1.0) * edge
    });
}

/// A brow over an eye, thinner towards its outer end, bent round the forehead.
fn push_brow(mesh: &mut MeshData, side: f32) {
    let first_vertex = mesh.positions.len();
    let middle = Vec3::new(side * 0.031, 0.1955, -0.0905);
    let size = Vec3::new(0.0185, 0.0034, 0.005);
    push_blob(mesh, middle, size, BROW, |_| 1.0);
    for position in mesh.positions.iter_mut().skip(first_vertex) {
        let out = (position[0] * side - middle.x * side) / size.x;
        position[1] = middle.y + (position[1] - middle.y) * (1.0 - 0.35 * out) - 0.003 * out * out;
        position[2] += 0.0075 * out + 0.0025 * out * out;
    }
}

/// A beard round the jaw that leaves the mouth free.
fn push_beard(mesh: &mut MeshData) {
    let (first_vertex, first_index) = (mesh.positions.len(), mesh.indices.len());
    let jaw = Vec3::new(0.0, 0.108, -0.024);
    let size = Vec3::new(0.062, 0.057, 0.074);
    push_blob_of(mesh, HAIR_FINE, (jaw, size), WHITE, |way| {
        // It runs up before the ears, and round the mouth.
        let ends = 0.78 - 0.75 * eased((-way.z - 0.1) / 0.6);
        let cheek = eased((ends - way.y) / 0.2);
        let mouth = hill((way.x, way.y), (0.0, 0.1), (0.42, 0.2)) * eased(-way.z * 4.0);
        let grows = cheek * eased(1.3 - mouth * 1.6);
        HAIR_UNDER * 0.9 + (1.07 + strand(way) * 0.015 - HAIR_UNDER * 0.9) * grows
    });
    smooth(mesh, first_vertex, first_index);
    shade(mesh, first_vertex, |at| {
        1.0 + 0.3 * strand((at - jaw).normalize_or(Vec3::Y))
    });
}

/// How low hair grows by how far round the head it is from the brow, in radians, as the height
/// from the middle of the skull from -1 to 1: over the forehead, ahead of the ear, round it and
/// down to the nape.
const HAIR_ENDS: [(f32, f32); 8] = [
    (0.0, 0.5),
    (0.75, 0.52),
    (1.05, 0.3),
    (1.22, -0.2),
    (1.42, -0.16),
    (1.6, 0.12),
    (1.95, -0.12),
    (2.3, -0.62),
];

/// How low hair grows on one side of the head.
fn hair_ends(way: Vec3) -> f32 {
    let round = way.x.abs().atan2(-way.z);
    let after = HAIR_ENDS.iter().position(|end| end.0 > round);
    let Some(after) = after.filter(|after| *after > 0) else {
        let end = if round < 0.1 {
            HAIR_ENDS.first()
        } else {
            HAIR_ENDS.last()
        };
        return end.map_or(0.0, |end| end.1);
    };
    let (from, to) = (HAIR_ENDS[after - 1], HAIR_ENDS[after]);
    from.1 + (to.1 - from.1) * eased((round - from.0) / (to.0 - from.0))
}

fn push_hair(mesh: &mut MeshData) {
    let (first_vertex, first_index) = (mesh.positions.len(), mesh.indices.len());
    push_blob_of(mesh, HAIR_FINE, (SKULL, SKULL_M), WHITE, |way| {
        let grows = eased((way.y - hair_ends(way) - strand(way) * 0.03) / 0.2 + 0.5);
        HAIR_UNDER + (HAIR_OUT + strand(way) * 0.022 - HAIR_UNDER) * grows
    });
    smooth(mesh, first_vertex, first_index);
    shade(mesh, first_vertex, |at| {
        1.05 + 0.4 * strand((at - SKULL).normalize_or(Vec3::Y))
    });
}

/// How a lock of hair lies that goes one way from the middle of the skull, from -1 to 1: they
/// all run back and down from the crown.
fn strand(way: Vec3) -> f32 {
    let turned = way.x.atan2(way.z + 0.2);
    let lies = way.y * 2.1;
    (turned * 13.0 + lies).sin() * 0.6 + (turned * 29.0 - lies * 1.7).sin() * 0.4
}

/// A shoe under an ankle, on a flat sole.
fn push_shoe(mesh: &mut MeshData) {
    let sole_m = -ANKLE_M + SOLE_M;
    push_form(
        mesh,
        (16, 2),
        &[
            (0.03, 0.004, 0.036, 0.042),
            (0.005, 0.002, 0.042, 0.054),
            (-0.012, -0.03, 0.045, 0.09),
            (-0.03, -0.05, 0.047, 0.125),
            (sole_m, -0.055, 0.049, 0.137),
        ],
        WHITE,
        |place| {
            // The laces, over the instep.
            let is_laced = place.behind < -0.8 && (-0.035..0.0).contains(&place.up_m);
            (0.0, if is_laced { 1.7 } else { 1.0 })
        },
    );
    push_form(
        mesh,
        (16, 1),
        &[
            (sole_m + 0.002, -0.055, 0.053, 0.143),
            (sole_m - 0.004, -0.055, 0.054, 0.145),
            (-ANKLE_M, -0.055, 0.052, 0.142),
        ],
        SOLE,
        |_| PLAIN,
    );
    for position in &mut mesh.positions {
        position[1] = position[1].max(-ANKLE_M);
    }
}

/// How many corners the rings of a part have, and how many rings a blob has
/// from top to bottom.
const SIDES: usize = 10;
const LAYERS: usize = 7;
/// The same of hair.
const HAIR_FINE: (usize, usize) = (44, 24);
/// The same of a head and what is worn close round it, which is looked at most.
const HEAD_SIDES: usize = 16;
const HEAD_LAYERS: usize = 12;

/// Adds a tube round the Y axis through rings from the top down, each its
/// height, how far behind the axis its middle is, and half its width and its
/// depth, in metres. Both ends are closed and all of it is smooth.
fn push_tube(mesh: &mut MeshData, rings: &[(f32, f32, f32, f32)], color: [f32; 4]) {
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
fn push_blob(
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
fn push_blob_of(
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
        let normal = turned.rotate(Vec3::new(normal[0], normal[1], normal[2]));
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
    let looks = looks.dressed_in(shirt);
    let scale = height_m / MADE_FOR_M;
    let frames = Frames::of(pose);
    let mut low = f32::MAX;
    for (part, joint) in Part::all(looks) {
        let part_begins = mesh.positions.len();
        let (from, turned) = frames.at(joint);
        let from = from * scale + Vec3::new(0.0, floor, 0.0);
        let color = looks.color(part.cloth(), shirt);
        add(
            mesh,
            &fineness.of(part),
            (from, turned),
            Vec3::splat(scale),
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
fn squared(way: Vec3) -> f32 {
    let widest = way.x.abs().max(way.y.abs()).max(way.z.abs()).max(1e-3);
    1.0 + (1.0 / widest - 1.0) * 0.55
}

/// A limb by itself, its joint `length_m` over the next one and the middle of
/// the two at the origin. A shin has its shoe.
pub(crate) fn limb_mesh(part: Part, length_m: f32, looks: Looks, shirt: [f32; 4]) -> MeshData {
    let made_m = match part {
        Part::UpperArm => UPPER_ARM_M,
        Part::Forearm => FOREARM_M - PALM_M,
        Part::Thigh => THIGH_M,
        _ => SHIN_M + ANKLE_M,
    };
    let scale = length_m / made_m;
    let from = Vec3::new(0.0, length_m * 0.5, 0.0);
    let mut mesh = MeshData::default();
    let mut hang = |part: Part, at: Vec3| {
        let color = looks.color(part.cloth(), shirt);
        let at = (at, Quat::IDENTITY);
        add(&mut mesh, &part.mesh(), at, Vec3::splat(scale), color);
    };
    for part in part.worn_as(looks.dressed_in(shirt)) {
        hang(part, from);
    }
    if part == Part::Shin {
        hang(Part::Shoe, from - Vec3::new(0.0, SHIN_M * scale, 0.0));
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
    for part in [Part::Head, Part::Hair] {
        let color = looks.color(part.cloth(), shirt);
        let mut own = part.mesh();
        // Without the neck, which stays on the trunk.
        for position in &mut own.positions {
            position[1] = position[1].max(low);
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
            (Part::Forearm, 0.19),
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
                Part::Hair,
                Part::LongHair,
                Part::Forearm,
                Part::Sleeve,
                Part::Hand,
                Part::Thigh,
                Part::Shin,
                Part::ShortLeg,
                Part::Knee,
                Part::BareShin,
                Part::Cap,
                Part::Shades,
                Part::Beard,
            ]
            .map(|part| (part, Joint::Neck)),
        )
        .chain(Costume::ALL.map(|costume| (Part::Worn(costume), Joint::Chest)))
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
            assert!(volume > 1e-4, "{part:?} encloses {volume}");
        }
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
        let trousers = Looks::of(3).color(Cloth::Trousers, blue);
        assert!(trousers[2] > trousers[0] && trousers[2] < 0.15);
        let wears = |shirt, part| {
            let who = (0..60).map(|id| Looks::of(id).dressed_in(shirt));
            who.filter(|looks| Part::all(*looks).any(|(worn, _)| worn == part))
                .count()
        };
        for part in [Part::ShortLeg, Part::Sleeve, Part::Cap] {
            assert!((3..40).contains(&wears([0.7, 0.2, 0.2, 1.0], part)));
            assert_eq!(wears(blue, part), 0, "{part:?} with a uniform");
        }
    }
}
