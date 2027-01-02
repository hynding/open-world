//! How one person looks: their build, their age, their face, their hair and what they wear.
//!
//! It is a handful of choices, each out of a few, and fits in one number. A client that is told
//! of nobody's makes one up from who they are, always the same.

use crate::lobby::{begin, open};
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first bytes of a [`GuiseAsk`].
pub const GUISE_ASK_MAGIC: [u8; 4] = *b"OWGS";

/// Defines a choice out of a few, with the words its kinds go by in files and menus.
macro_rules! kinds {
    ($(#[$about:meta])* $name:ident { $($(#[$one:meta])* $kind:ident = $word:literal,)+ }) => {
        $(#[$about])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $name {
            $($(#[$one])* $kind,)+
        }

        impl $name {
            /// All of them. New ones go at the end: their places are their numbers.
            pub const ALL: &'static [Self] = &[$(Self::$kind,)+];

            fn word(self) -> &'static str {
                match self {
                    $(Self::$kind => $word,)+
                }
            }

            fn numbered(number: u8) -> Self {
                Self::ALL.get(usize::from(number)).copied().unwrap_or(Self::ALL[0])
            }
        }
    };
}

kinds! {
    /// The frame a body is built on.
    Frame {
        /// Wide shoulders and narrow hips.
        Broad = "broad shoulders",
        /// Narrow shoulders and wide hips.
        Curved = "curved",
    }
}

kinds! {
    /// How old somebody looks.
    Age {
        /// Up to about 35.
        Young = "young",
        /// Up to about 60.
        Middle = "middle-aged",
        /// Over that.
        Old = "old",
    }
}

kinds! {
    /// How hair is cut and worn.
    Hair {
        /// Short all round.
        Short = "short",
        /// As short as clippers leave it.
        Cropped = "cropped",
        /// None.
        Bald = "bald",
        /// Gone from the brow and the crown.
        Receding = "receding",
        /// Longer on top and combed over to one side.
        Swept = "swept over",
        /// Short tight curls.
        Curls = "short curls",
        /// Curls that stand out all round.
        Full = "full curls",
        /// Down to the jaw.
        Bob = "to the jaw",
        /// Down to the shoulders and beyond.
        Long = "long",
        /// The same in waves.
        Wavy = "long waves",
        /// Tied up behind.
        Ponytail = "ponytail",
        /// Tied up in a knot.
        Bun = "in a bun",
        /// Two plaits that hang down before the shoulders.
        Plaits = "two plaits",
        /// Many thin ropes of it down to the shoulders.
        Locks = "locks",
        /// Tight curls cut level on top.
        FlatTop = "flat top",
        /// One plait down the back.
        Plait = "one plait",
        /// Two knots high at the sides.
        TwoBuns = "two buns",
        /// A standing crest from the brow to the nape.
        Crest = "mohawk",
    }
}

kinds! {
    /// What grows on a face.
    Beard {
        /// Nothing.
        Shaved = "none",
        /// A few days of it.
        Stubble = "stubble",
        /// Over the lip only.
        Moustache = "moustache",
        /// Round the mouth and on the chin.
        Goatee = "goatee",
        /// All of it.
        Full = "full beard",
        /// All of it, down to the chest.
        Long = "long beard",
        /// Down before the ears to the jaw.
        Sideburns = "sideburns",
        /// Over the lip, with long ends that turn up.
        Handlebar = "handlebar moustache",
    }
}

kinds! {
    /// What is worn before the eyes.
    Glasses {
        /// Nothing.
        Bare = "none",
        /// To see better with.
        Clear = "glasses",
        /// Against the sun.
        Dark = "sunglasses",
        /// Round ones in thin wire.
        Round = "round glasses",
        /// Dark ones as wide as the face.
        Large = "large sunglasses",
        /// Dark drops in a wire frame with a bar across.
        Aviators = "aviator glasses",
        /// Dark ones pushed up over the brow.
        PushedUp = "sunglasses pushed up",
    }
}

kinds! {
    /// What is worn on the head.
    Hat {
        /// Nothing.
        Bare = "none",
        /// A cap with a peak.
        Cap = "cap",
        /// A hat with a wide brim.
        Brimmed = "sun hat",
        /// A knitted one without any.
        Knitted = "knitted hat",
        /// Of felt, with a dented crown and a narrow brim.
        Felt = "felt hat",
        /// One with a wide brim that turns up at its sides.
        Cowboy = "cowboy hat",
        /// Of soft cloth, with a brim that hangs.
        Bucket = "bucket hat",
        /// A flat round one that hangs over to a side.
        Beret = "beret",
        /// A peak on a band, open above.
        Visor = "sun visor",
        /// A cap with its peak behind.
        CapTurned = "cap back to front",
        /// A band round the brow.
        Headband = "headband",
        /// A cloth tied behind.
        Bandana = "bandana",
        /// A flat one of wool with a short peak.
        FlatCap = "flat cap",
        /// A long cloth wound round the head.
        Turban = "turban",
        /// A cloth over the hair and round the neck.
        Headscarf = "headscarf",
    }
}

kinds! {
    /// What is worn on the trunk and the arms.
    Top {
        /// Short sleeves and a round neck.
        Tee = "T-shirt",
        /// The same with long sleeves.
        Sweater = "sweater",
        /// Buttons and a collar, with short sleeves.
        Shirt = "shirt",
        /// The same with long sleeves.
        LongShirt = "long-sleeved shirt",
        /// No sleeves.
        Vest = "sleeveless top",
        /// A hood and a pocket.
        Hoodie = "hoodie",
        /// Open over a pale shirt.
        Jacket = "jacket",
    }
}

kinds! {
    /// What is on the cloth of a top.
    Print {
        /// Nothing.
        Plain = "plain",
        /// Stripes across.
        Stripes = "stripes",
        /// One wide band.
        Band = "one band",
        /// A picture on the chest.
        Picture = "a picture",
        /// Lines both ways over one another.
        Check = "check",
        /// Pale dots.
        Dots = "dots",
        /// Flowers, each in one of three colours.
        Flowers = "flowers",
        /// Dark above and light below.
        Halves = "two colours",
    }
}

kinds! {
    /// What is worn on the legs.
    Bottom {
        /// Long trousers.
        Trousers = "trousers",
        /// Short ones.
        Shorts = "shorts",
        /// A skirt to the knee.
        Skirt = "skirt",
        /// A skirt that goes with the top as one dress.
        Dress = "dress",
    }
}

kinds! {
    /// What is carried on the back or at the side.
    Bag {
        /// Nothing.
        Bare = "none",
        /// On both shoulders.
        Backpack = "backpack",
        /// On a strap across the chest.
        Satchel = "shoulder bag",
        /// A wide flat one of cloth, on one shoulder.
        Tote = "cloth bag",
        /// On a belt round the hips.
        WaistBag = "waist bag",
        /// A small one of leather, on one shoulder.
        Handbag = "handbag",
        /// A mat in a roll across the back.
        RolledMat = "rolled mat",
        /// A camera on a strap round the neck.
        Camera = "camera",
        /// A large one for walks of days, with a mat under it.
        HikingPack = "hiking pack",
    }
}

kinds! {
    /// What is worn on the feet.
    Footwear {
        /// Cloth and rubber, for walking and running.
        Trainers = "trainers",
        /// Leather with a hard heel.
        Leather = "leather shoes",
        /// Up over the ankle, with a thick sole.
        Boots = "boots",
        /// A high thin heel.
        Heels = "high heels",
        /// A sole and a strap.
        Sandals = "sandals",
        /// Nothing.
        Bare = "none",
    }
}

kinds! {
    /// What is worn round the neck.
    Neckwear {
        /// Nothing.
        Bare = "none",
        /// A knitted scarf with one end over the chest.
        Scarf = "scarf",
        /// A long tie.
        Tie = "tie",
        /// A bow under the chin.
        BowTie = "bow tie",
        /// Large headphones, taken off the ears.
        Headphones = "headphones",
        /// A string of beads.
        Beads = "beads",
        /// A chain with something on it.
        Chain = "chain",
        /// A flat band with a card on it.
        Lanyard = "name badge",
    }
}

kinds! {
    /// What is worn round the wrists.
    Wristwear {
        /// Nothing.
        Bare = "none",
        /// A watch on the left one.
        Watch = "watch",
        /// Three rings of metal on the right one.
        Bangles = "bangles",
        /// Bands of towelling on both.
        Sweatbands = "sweatbands",
    }
}

/// A colour of a feature: the word it goes by, and its linear red, green and blue.
type Named = (&'static str, [f32; 3]);

const SKINS: [Named; 7] = [
    ("1", [0.78, 0.55, 0.42]),
    ("2", [0.7, 0.45, 0.32]),
    ("3", [0.6, 0.36, 0.23]),
    ("4", [0.46, 0.26, 0.155]),
    ("5", [0.32, 0.17, 0.1]),
    ("6", [0.2, 0.105, 0.065]),
    ("7", [0.13, 0.068, 0.045]),
];
const EYES: [Named; 4] = [
    ("brown", [0.07, 0.032, 0.016]),
    ("hazel", [0.16, 0.1, 0.035]),
    ("blue", [0.1, 0.2, 0.36]),
    ("green", [0.1, 0.17, 0.09]),
];
/// The dark ones first, then the others there are by nature, then the grey ones.
const HAIR_COLORS: [Named; 10] = [
    ("black", [0.012, 0.01, 0.01]),
    ("very dark brown", [0.025, 0.016, 0.012]),
    ("dark brown", [0.06, 0.033, 0.02]),
    ("brown", [0.13, 0.07, 0.035]),
    ("light brown", [0.22, 0.13, 0.06]),
    ("blond", [0.42, 0.28, 0.12]),
    ("red", [0.24, 0.07, 0.025]),
    ("grey", [0.28, 0.28, 0.28]),
    ("white", [0.62, 0.61, 0.59]),
    ("dyed", [0.45, 0.1, 0.24]),
];
const TOP_COLORS: [Named; 15] = [
    ("as it comes", [0.5, 0.5, 0.5]),
    ("white", [0.82, 0.82, 0.8]),
    ("cream", [0.72, 0.62, 0.44]),
    ("light grey", [0.42, 0.42, 0.43]),
    ("dark grey", [0.1, 0.1, 0.11]),
    ("black", [0.02, 0.02, 0.022]),
    ("navy", [0.025, 0.045, 0.14]),
    ("sky blue", [0.22, 0.42, 0.7]),
    ("teal", [0.03, 0.24, 0.25]),
    ("green", [0.07, 0.22, 0.09]),
    ("olive", [0.15, 0.15, 0.06]),
    ("yellow", [0.78, 0.55, 0.1]),
    ("orange", [0.72, 0.24, 0.05]),
    ("red", [0.55, 0.045, 0.05]),
    ("pink", [0.72, 0.3, 0.4]),
];
const BOTTOM_COLORS: [Named; 9] = [
    ("dark denim", [0.03, 0.05, 0.11]),
    ("denim", [0.07, 0.12, 0.23]),
    ("washed denim", [0.2, 0.29, 0.42]),
    ("black", [0.025, 0.025, 0.028]),
    ("khaki", [0.28, 0.21, 0.13]),
    ("stone", [0.5, 0.45, 0.36]),
    ("grey", [0.12, 0.12, 0.13]),
    ("olive", [0.09, 0.1, 0.06]),
    ("wine", [0.16, 0.025, 0.04]),
];
/// How many of them, from the first, are of denim.
const DENIMS: u8 = 3;
const SHOE_COLORS: [Named; 6] = [
    ("white", [0.68, 0.67, 0.64]),
    ("black", [0.03, 0.03, 0.032]),
    ("brown", [0.11, 0.06, 0.035]),
    ("grey", [0.3, 0.31, 0.33]),
    ("red", [0.4, 0.04, 0.04]),
    ("navy", [0.05, 0.08, 0.16]),
];

/// One of the choices a [`Guise`] is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    /// Which [`Frame`] they have.
    Frame,
    /// How heavy they are, from thin to stout.
    Girth,
    /// How tall they are.
    Height,
    /// Which [`Age`] they look.
    Age,
    /// Which of a few faces they have.
    Face,
    /// The colour of their skin, from the palest on.
    Skin,
    /// The colour of their eyes.
    Eyes,
    /// How they wear their [`Hair`].
    Hair,
    /// Its colour.
    HairColor,
    /// What [`Beard`] they have.
    Beard,
    /// What [`Glasses`] they wear.
    Glasses,
    /// What [`Hat`] they wear.
    Hat,
    /// What [`Top`] they wear.
    Top,
    /// What [`Print`] is on it.
    Print,
    /// The colour of it: 0 leaves it to whoever dresses them.
    TopColor,
    /// What [`Bottom`] they wear.
    Bottom,
    /// Its colour.
    BottomColor,
    /// The colour of their shoes.
    Shoes,
    /// What [`Bag`] they carry.
    Bag,
    /// What [`Footwear`] they have on.
    Footwear,
    /// What [`Neckwear`] they have on.
    Neckwear,
    /// What [`Wristwear`] they have on.
    Wristwear,
}

/// How many features there are.
const FEATURES: usize = 22;

/// The heights there are, as a share of the usual height of a person.
const HEIGHTS: [f32; 9] = [0.87, 0.895, 0.92, 0.945, 0.97, 0.985, 1.0, 1.025, 1.05];
/// The one of these that a person without a guise has.
const USUAL_HEIGHT: u8 = 6;

impl Feature {
    /// All of them. A new one goes at the end, or the numbers of guises mean others.
    pub const ALL: [Self; FEATURES] = [
        Self::Frame,
        Self::Girth,
        Self::Height,
        Self::Age,
        Self::Face,
        Self::Skin,
        Self::Eyes,
        Self::Hair,
        Self::HairColor,
        Self::Beard,
        Self::Glasses,
        Self::Hat,
        Self::Top,
        Self::Print,
        Self::TopColor,
        Self::Bottom,
        Self::BottomColor,
        Self::Shoes,
        Self::Bag,
        Self::Footwear,
        Self::Neckwear,
        Self::Wristwear,
    ];

    /// How many kinds of it there were when guises were first numbered, where there are more
    /// now. The later ones are told in a second row of digits after the first, so that the
    /// numbers of guises that were kept go on meaning the same.
    fn first_kinds(self) -> u8 {
        match self {
            Self::Hair => 12,
            Self::Beard => 5,
            Self::Glasses | Self::Bag => 3,
            Self::Hat | Self::Print => 4,
            other => other.kinds(),
        }
    }

    /// How many numbers the digit of it takes in the second row: 1 where it has none.
    fn later_rows(self) -> u8 {
        self.kinds().div_ceil(self.first_kinds())
    }

    /// How many kinds of it there are.
    pub fn kinds(self) -> u8 {
        let of = |all: usize| all as u8;
        match self {
            Self::Frame => of(Frame::ALL.len()),
            Self::Girth => 5,
            Self::Height => of(HEIGHTS.len()),
            Self::Age => of(Age::ALL.len()),
            Self::Face => 6,
            Self::Skin => of(SKINS.len()),
            Self::Eyes => of(EYES.len()),
            Self::Hair => of(Hair::ALL.len()),
            Self::HairColor => of(HAIR_COLORS.len()),
            Self::Beard => of(Beard::ALL.len()),
            Self::Glasses => of(Glasses::ALL.len()),
            Self::Hat => of(Hat::ALL.len()),
            Self::Top => of(Top::ALL.len()),
            Self::Print => of(Print::ALL.len()),
            Self::TopColor => of(TOP_COLORS.len()),
            Self::Bottom => of(Bottom::ALL.len()),
            Self::BottomColor => of(BOTTOM_COLORS.len()),
            Self::Shoes => of(SHOE_COLORS.len()),
            Self::Bag => of(Bag::ALL.len()),
            Self::Footwear => of(Footwear::ALL.len()),
            Self::Neckwear => of(Neckwear::ALL.len()),
            Self::Wristwear => of(Wristwear::ALL.len()),
        }
    }

    /// The colours it comes in, of one that is a colour.
    fn colors(self) -> &'static [Named] {
        match self {
            Self::Skin => &SKINS,
            Self::Eyes => &EYES,
            Self::HairColor => &HAIR_COLORS,
            Self::TopColor => &TOP_COLORS,
            Self::BottomColor => &BOTTOM_COLORS,
            Self::Shoes => &SHOE_COLORS,
            _ => &[],
        }
    }

    /// The word for one kind of it, where it is more than a number.
    pub fn word(self, kind: u8) -> Option<&'static str> {
        Some(match self {
            Self::Frame => Frame::numbered(kind).word(),
            Self::Girth => ["thin", "slim", "medium", "heavy", "stout"]
                .get(usize::from(kind))
                .copied()?,
            Self::Age => Age::numbered(kind).word(),
            Self::Hair => Hair::numbered(kind).word(),
            Self::Beard => Beard::numbered(kind).word(),
            Self::Glasses => Glasses::numbered(kind).word(),
            Self::Hat => Hat::numbered(kind).word(),
            Self::Top => Top::numbered(kind).word(),
            Self::Print => Print::numbered(kind).word(),
            Self::Bottom => Bottom::numbered(kind).word(),
            Self::Bag => Bag::numbered(kind).word(),
            Self::Footwear => Footwear::numbered(kind).word(),
            Self::Neckwear => Neckwear::numbered(kind).word(),
            Self::Wristwear => Wristwear::numbered(kind).word(),
            Self::Height | Self::Face | Self::Skin => return None,
            colored => colored.colors().get(usize::from(kind))?.0,
        })
    }
}

/// How one person looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Guise {
    of: [u8; FEATURES],
    /// The character of a mod that they look like instead.
    figure: Option<u8>,
}

/// The bit of a guise's number, as it is sent, that says a character follows. Every number of a
/// guise is below it.
const WITH_FIGURE: u64 = 1 << 63;

/// A stream of even picks out of a number.
struct Picks(u64);

impl Picks {
    fn of(number: u64) -> Self {
        Self(number)
    }

    /// One of so many. The number is stirred each time, or people met one after another would
    /// look alike.
    fn one_of(&mut self, many: u64) -> u8 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut stirred = self.0;
        stirred = (stirred ^ (stirred >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        stirred = (stirred ^ (stirred >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((stirred ^ (stirred >> 31)) % many) as u8
    }

    /// Whether something so many in a hundred have is so.
    fn percent(&mut self, share: u8) -> bool {
        self.one_of(100) < share
    }

    /// One out of a list in which what is common is there more than once.
    fn from<T: Copy>(&mut self, list: &[T], other: T) -> T {
        let index = self.one_of(list.len().max(1) as u64);
        list.get(usize::from(index)).copied().unwrap_or(other)
    }
}

/// The hair colours that are natural: how many are dark enough to go with every skin, and how
/// many there are before the grey ones.
const DARK_HAIRS: u64 = 3;
const NATURAL_HAIRS: u64 = 7;
/// The grey and the white among the hair colours.
const GREY: u8 = 7;
const WHITE: u8 = 8;
/// The skins from which on hair is dark, unless it is grey.
const DARK_HAIRED_FROM: u8 = 4;

impl Guise {
    /// Whether what is on the legs is of denim.
    pub fn is_in_denim(&self) -> bool {
        self.bottom() != Bottom::Dress && self.kind(Feature::BottomColor) < DENIMS
    }

    /// The guise that goes with a number: always the same, and spread as people are.
    pub fn invented(number: u64) -> Self {
        let mut picks = Picks::of(number);
        let frame = picks.from(Frame::ALL, Frame::Broad);
        let age = match picks.one_of(100) {
            0..48 => Age::Young,
            48..82 => Age::Middle,
            _ => Age::Old,
        };
        Self::invented_as(number, frame, age)
    }

    /// The same for somebody of whom the frame and the age are known.
    pub fn invented_as(number: u64, frame: Frame, age: Age) -> Self {
        use Hair as H;
        let mut picks = Picks::of(number ^ 0x6a09_e667_f3bc_c908);
        let is_curved = frame == Frame::Curved;
        let mut of = [0; FEATURES];
        let mut set = |feature: Feature, kind: u8| {
            if let Some(own) = of.get_mut(feature as usize) {
                *own = kind;
            }
        };
        set(Feature::Frame, frame as u8);
        set(Feature::Age, age as u8);
        let girths: &[u8] = match age {
            Age::Young => &[0, 1, 1, 1, 2, 2, 2, 3],
            Age::Middle => &[0, 1, 1, 2, 2, 2, 3, 3, 4],
            Age::Old => &[0, 1, 1, 2, 2, 2, 3, 4],
        };
        set(Feature::Girth, picks.from(girths, 2));
        // Two throws make the middle ones the most common.
        let tall = picks.one_of(4) + picks.one_of(4);
        let shorter = if is_curved { 0 } else { 2 } - i32::from(age == Age::Old);
        set(
            Feature::Height,
            (i32::from(tall) + shorter).clamp(0, HEIGHTS.len() as i32 - 1) as u8,
        );
        set(
            Feature::Face,
            picks.one_of(u64::from(Feature::Face.kinds())),
        );
        let skin = picks.one_of(u64::from(Feature::Skin.kinds()));
        set(Feature::Skin, skin);
        let is_dark = skin >= DARK_HAIRED_FROM;
        set(
            Feature::Eyes,
            if is_dark {
                0
            } else {
                picks.from(&[0, 0, 0, 1, 1, 2, 3], 0)
            },
        );
        let is_grey = match age {
            Age::Young => false,
            Age::Middle => picks.percent(15),
            Age::Old => picks.percent(85),
        };
        let hair_color = if is_grey {
            picks.from(&[GREY, GREY, WHITE], GREY)
        } else if age == Age::Young && picks.percent(4) {
            // Dyed.
            WHITE + 1
        } else {
            picks.one_of(if is_dark { DARK_HAIRS } else { NATURAL_HAIRS })
        };
        set(Feature::HairColor, hair_color);
        let cuts: &[H] = match (frame, age, is_dark) {
            (Frame::Broad, Age::Young, false) => &[
                H::Short,
                H::Short,
                H::Swept,
                H::Swept,
                H::Cropped,
                H::Curls,
                H::Wavy,
                H::Bun,
            ],
            (Frame::Broad, Age::Middle, false) => &[
                H::Short,
                H::Short,
                H::Swept,
                H::Cropped,
                H::Bald,
                H::Receding,
                H::Receding,
                H::Curls,
            ],
            (Frame::Broad, Age::Old, false) => {
                &[H::Short, H::Swept, H::Receding, H::Receding, H::Bald]
            }
            (Frame::Broad, Age::Young, true) => &[
                H::Cropped,
                H::Cropped,
                H::Curls,
                H::Curls,
                H::Short,
                H::Full,
            ],
            (Frame::Broad, _, true) => &[H::Cropped, H::Cropped, H::Curls, H::Bald, H::Receding],
            (Frame::Curved, Age::Old, false) => {
                &[H::Short, H::Curls, H::Bob, H::Bob, H::Bun, H::Swept]
            }
            (Frame::Curved, _, false) => &[
                H::Long,
                H::Long,
                H::Wavy,
                H::Wavy,
                H::Ponytail,
                H::Ponytail,
                H::Bob,
                H::Bun,
                H::Swept,
            ],
            (Frame::Curved, Age::Old, true) => &[H::Curls, H::Curls, H::Bun, H::Cropped],
            (Frame::Curved, _, true) => &[
                H::Full,
                H::Full,
                H::Curls,
                H::Bun,
                H::Ponytail,
                H::Wavy,
                H::Long,
                H::Bob,
            ],
        };
        set(Feature::Hair, picks.from(cuts, H::Short) as u8);
        if !is_curved {
            use Beard as B;
            let grows = [
                B::Shaved,
                B::Shaved,
                B::Shaved,
                B::Shaved,
                B::Stubble,
                B::Stubble,
                B::Moustache,
                B::Goatee,
                B::Full,
                B::Full,
            ];
            set(Feature::Beard, picks.from(&grows, B::Shaved) as u8);
        }
        let sees_badly = match age {
            Age::Young => 14,
            Age::Middle => 26,
            Age::Old => 50,
        };
        let glasses = if picks.percent(sees_badly) {
            Glasses::Clear
        } else if picks.percent(20) {
            Glasses::Dark
        } else {
            Glasses::Bare
        };
        set(Feature::Glasses, glasses as u8);
        let hats =
            [Hat::Bare; 9]
                .into_iter()
                .chain([Hat::Cap, Hat::Cap, Hat::Brimmed, Hat::Knitted]);
        let hats: Vec<Hat> = hats
            .filter(|hat| match hat {
                Hat::Knitted => age == Age::Young,
                Hat::Brimmed => age != Age::Young || is_curved,
                _ => true,
            })
            .collect();
        set(Feature::Hat, picks.from(&hats, Hat::Bare) as u8);
        use Top as T;
        let tops: &[T] = match (frame, age) {
            (Frame::Broad, Age::Young) => &[
                T::Tee,
                T::Tee,
                T::Tee,
                T::Hoodie,
                T::Hoodie,
                T::Shirt,
                T::Vest,
                T::Sweater,
                T::Jacket,
            ],
            (Frame::Broad, _) => &[
                T::Tee,
                T::Tee,
                T::Shirt,
                T::Shirt,
                T::LongShirt,
                T::LongShirt,
                T::Sweater,
                T::Jacket,
            ],
            (Frame::Curved, Age::Young) => &[
                T::Tee,
                T::Tee,
                T::Vest,
                T::Vest,
                T::Sweater,
                T::Hoodie,
                T::Jacket,
                T::Shirt,
            ],
            (Frame::Curved, _) => &[
                T::Tee,
                T::Shirt,
                T::LongShirt,
                T::Sweater,
                T::Sweater,
                T::Vest,
                T::Jacket,
            ],
        };
        let top = picks.from(tops, T::Tee);
        set(Feature::Top, top as u8);
        let has_print = matches!(top, T::Tee | T::Sweater | T::Hoodie) && picks.percent(45);
        if has_print {
            let prints = [Print::Stripes, Print::Band, Print::Picture];
            set(Feature::Print, picks.from(&prints, Print::Plain) as u8);
        }
        use Bottom as L;
        let bottoms: &[L] = match (frame, age) {
            (Frame::Broad, Age::Old) => &[L::Trousers, L::Trousers, L::Trousers, L::Shorts],
            (Frame::Broad, _) => &[L::Trousers, L::Trousers, L::Shorts],
            (Frame::Curved, Age::Young) => &[
                L::Trousers,
                L::Trousers,
                L::Trousers,
                L::Shorts,
                L::Shorts,
                L::Skirt,
                L::Dress,
            ],
            (Frame::Curved, _) => &[L::Trousers, L::Trousers, L::Trousers, L::Skirt, L::Dress],
        };
        let bottom = picks.from(bottoms, L::Trousers);
        set(Feature::Bottom, bottom as u8);
        if bottom == L::Dress {
            // A dress has no hood, no pocket and no buttons.
            let top = if picks.percent(50) { T::Vest } else { T::Tee };
            set(Feature::Top, top as u8);
            set(Feature::Print, Print::Plain as u8);
        }
        set(
            Feature::BottomColor,
            picks.one_of(u64::from(Feature::BottomColor.kinds())),
        );
        set(
            Feature::Shoes,
            picks.one_of(u64::from(Feature::Shoes.kinds())),
        );
        let bag = match picks.one_of(100) {
            0..14 => Bag::Backpack,
            14..26 => Bag::Satchel,
            _ => Bag::Bare,
        };
        set(Feature::Bag, bag as u8);
        use Footwear as F;
        let shoes: &[F] = match (bottom, age) {
            (L::Shorts, _) => &[
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Sandals,
                F::Sandals,
                F::Sandals,
                F::Sandals,
                F::Sandals,
                F::Bare,
            ],
            (L::Skirt | L::Dress, _) => &[
                F::Trainers,
                F::Trainers,
                F::Leather,
                F::Leather,
                F::Heels,
                F::Heels,
                F::Heels,
                F::Sandals,
                F::Sandals,
            ],
            (L::Trousers, Age::Young) => &[
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Leather,
                F::Boots,
                F::Boots,
                F::Sandals,
            ],
            (L::Trousers, _) => &[
                F::Trainers,
                F::Trainers,
                F::Trainers,
                F::Leather,
                F::Leather,
                F::Leather,
                F::Boots,
                F::Sandals,
            ],
        };
        set(Feature::Footwear, picks.from(shoes, F::Trainers) as u8);
        Self { of, figure: None }.adorned(number)
    }

    /// The same person with what they wear of the rarer things, by a number: picked apart from
    /// all else, so that whoever has none of them stays as they were.
    fn adorned(self, number: u64) -> Self {
        let mut picks = Picks::of(number ^ 0xbb67_ae85_84ca_a73b);
        let (frame, age) = (self.frame(), self.age());
        let (is_curved, is_young) = (frame == Frame::Curved, age == Age::Young);
        let is_dark = self.kind(Feature::Skin) >= DARK_HAIRED_FROM;
        let mut own = self;
        let mut set = |feature: Feature, kind: u8| own = own.with(feature, kind);

        use Hair as H;
        let cuts: &[H] = match (frame, age, is_dark) {
            (Frame::Curved, Age::Young, false) => &[H::Plaits, H::Plait, H::Plait, H::TwoBuns],
            (Frame::Curved, Age::Young, true) => {
                &[H::Locks, H::Locks, H::Plaits, H::TwoBuns, H::TwoBuns]
            }
            (Frame::Curved, _, false) => &[H::Plait],
            (Frame::Curved, _, true) => &[H::Locks, H::Plait],
            (Frame::Broad, Age::Young, false) => &[H::Crest],
            (Frame::Broad, Age::Young, true) => &[H::Locks, H::Locks, H::FlatTop, H::FlatTop],
            (Frame::Broad, _, true) => &[H::Locks],
            (Frame::Broad, _, false) => &[],
        };
        let changes_hair = match (frame, is_dark) {
            (_, true) => 28,
            (Frame::Curved, false) => 20,
            (Frame::Broad, false) => 4,
        };
        if picks.percent(changes_hair) {
            set(Feature::Hair, picks.from(cuts, self.hair()) as u8);
        }
        if !is_curved && picks.percent(9) {
            use Beard as B;
            let beards = [B::Long, B::Long, B::Sideburns, B::Sideburns, B::Handlebar];
            set(Feature::Beard, picks.from(&beards, B::Long) as u8);
        }
        let glasses: &[Glasses] = match self.glasses() {
            Glasses::Bare => &[Glasses::Bare],
            Glasses::Clear => &[Glasses::Clear, Glasses::Clear, Glasses::Round],
            _ => &[
                Glasses::Dark,
                Glasses::Aviators,
                Glasses::PushedUp,
                if is_curved {
                    Glasses::Large
                } else {
                    Glasses::Dark
                },
            ],
        };
        set(Feature::Glasses, picks.from(glasses, Glasses::Bare) as u8);

        // Most of the hats go to whoever had one, and a few more to others.
        use Hat as T;
        let hats: &[T] = match (self.hat(), frame, age) {
            (T::Bare, _, _) => &[T::Bare],
            (T::Cap, _, Age::Old) => &[T::Cap, T::Cap, T::FlatCap, T::FlatCap, T::Cowboy],
            (T::Cap, _, _) => &[T::Cap, T::Cap, T::Cap, T::CapTurned, T::Visor],
            (T::Knitted, _, _) => &[T::Knitted, T::Knitted, T::Bucket, T::Beret, T::Headband],
            (_, Frame::Broad, _) => &[T::Brimmed, T::Felt, T::Cowboy, T::Bucket],
            (_, Frame::Curved, _) => &[T::Brimmed, T::Brimmed, T::Beret, T::Felt, T::Visor],
        };
        set(Feature::Hat, picks.from(hats, T::Bare) as u8);
        match picks.one_of(100) {
            0 | 1 if is_curved => set(Feature::Hat, T::Headscarf as u8),
            0 if !is_young => set(Feature::Hat, T::Turban as u8),
            2 | 3 => set(Feature::Hat, T::Bandana as u8),
            _ => {}
        }

        let prints: &[Print] = match self.print() {
            Print::Plain if matches!(self.top(), Top::Shirt | Top::LongShirt) => &[
                Print::Plain,
                Print::Plain,
                Print::Plain,
                Print::Check,
                Print::Check,
                Print::Flowers,
            ],
            Print::Plain if self.bottom() == Bottom::Dress => {
                &[Print::Plain, Print::Plain, Print::Dots, Print::Flowers]
            }
            Print::Plain => &[Print::Plain],
            had => &[had, had, Print::Halves, Print::Dots],
        };
        set(Feature::Print, picks.from(prints, Print::Plain) as u8);

        let bag = match (self.bag(), picks.one_of(100)) {
            (Bag::Backpack, 0..8) => Bag::HikingPack,
            (Bag::Backpack, 8..18) => Bag::RolledMat,
            (Bag::Satchel, 0..35) if is_curved => Bag::Handbag,
            (Bag::Satchel, 35..60) => Bag::Tote,
            (Bag::Satchel, 60..75) => Bag::WaistBag,
            (Bag::Bare, 0..2) => Bag::Camera,
            (Bag::Bare, 2..9) if is_curved && !is_young => Bag::Handbag,
            (had, _) => had,
        };
        set(Feature::Bag, bag as u8);

        use Neckwear as N;
        let has_collar = matches!(self.top(), Top::LongShirt | Top::Jacket);
        let neck: &[N] = if has_collar && !is_curved {
            &[N::Tie, N::Tie, N::Tie, N::Lanyard, N::Lanyard, N::BowTie]
        } else if is_young {
            &[N::Headphones, N::Headphones, N::Chain, N::Scarf, N::Lanyard]
        } else if is_curved {
            &[N::Beads, N::Beads, N::Chain, N::Scarf, N::Lanyard]
        } else {
            &[N::Chain, N::Lanyard, N::Scarf]
        };
        if picks.percent(if has_collar { 45 } else { 16 }) {
            set(Feature::Neckwear, picks.from(neck, N::Bare) as u8);
        }
        use Wristwear as W;
        let wrist: &[W] = if is_young && self.bottom() == Bottom::Shorts {
            &[W::Bare, W::Bare, W::Bare, W::Watch, W::Sweatbands]
        } else if is_curved {
            &[W::Bare, W::Bare, W::Watch, W::Bangles]
        } else {
            &[W::Bare, W::Bare, W::Watch]
        };
        set(Feature::Wristwear, picks.from(wrist, W::Bare) as u8);
        own
    }

    /// Which kind of a feature it has.
    pub fn kind(&self, feature: Feature) -> u8 {
        self.of.get(feature as usize).copied().unwrap_or(0)
    }

    /// The same with another kind of a feature. One that there is not changes nothing.
    pub fn with(mut self, feature: Feature, kind: u8) -> Self {
        if kind < feature.kinds()
            && let Some(own) = self.of.get_mut(feature as usize)
        {
            *own = kind;
        }
        self
    }

    /// The character they look like, by its number among those that the mods of their world
    /// bring. Whoever cannot be shown it sees the rest of the guise.
    pub fn figure(&self) -> Option<u8> {
        self.figure
    }

    /// The same as a character, or as none.
    pub fn as_figure(self, figure: Option<u8>) -> Self {
        Self { figure, ..self }
    }

    /// The colour of a feature that is one, as linear red, green and blue.
    pub fn color(&self, feature: Feature) -> Option<[f32; 3]> {
        let named = feature.colors().get(usize::from(self.kind(feature)));
        named.map(|(_, color)| *color)
    }

    /// The colour of the top, unless that is left to whoever dresses them.
    pub fn top_color(&self) -> Option<[f32; 3]> {
        let is_left = self.kind(Feature::TopColor) == 0;
        self.color(Feature::TopColor).filter(|_| !is_left)
    }

    /// The same person in a top of a colour out of those there are, by a number.
    pub fn in_some_color(self, number: u64) -> Self {
        let kinds = u64::from(Feature::TopColor.kinds()) - 1;
        self.with(Feature::TopColor, 1 + (number % kinds) as u8)
    }

    /// The same person dressed for a run.
    pub fn for_a_run(self) -> Self {
        let cools = self.kind(Feature::Shoes).is_multiple_of(2);
        let hat = match self.hat() {
            Hat::Bare => Hat::Bare,
            own @ (Hat::Cap | Hat::Visor | Hat::Headband | Hat::Turban | Hat::Headscarf) => own,
            _ if cools => Hat::Headband,
            _ => Hat::Bare,
        };
        let glasses = match self.glasses() {
            Glasses::Large | Glasses::PushedUp => Glasses::Dark,
            own => own,
        };
        let wrist = match self.wristwear() {
            Wristwear::Bangles => Wristwear::Sweatbands,
            own => own,
        };
        self.with(Feature::Top, if cools { Top::Vest } else { Top::Tee } as u8)
            .with(Feature::Bottom, Bottom::Shorts as u8)
            .with(Feature::Print, Print::Plain as u8)
            .with(Feature::Bag, Bag::Bare as u8)
            .with(Feature::Hat, hat as u8)
            .with(Feature::Footwear, Footwear::Trainers as u8)
            .with(Feature::Glasses, glasses as u8)
            .with(Feature::Neckwear, Neckwear::Bare as u8)
            .with(Feature::Wristwear, wrist as u8)
            .with(Feature::Girth, self.kind(Feature::Girth).min(2))
    }

    /// The same person dressed for the beach.
    pub fn for_the_beach(self) -> Self {
        let top = match self.top() {
            Top::Vest => Top::Vest,
            _ => Top::Tee,
        };
        let hat = match self.hat() {
            Hat::Knitted | Hat::Beret | Hat::FlatCap | Hat::Felt => Hat::Bare,
            own => own,
        };
        let neck = match self.neckwear() {
            own @ (Neckwear::Beads | Neckwear::Chain) => own,
            _ => Neckwear::Bare,
        };
        let shoes = match self.footwear() {
            Footwear::Sandals => Footwear::Sandals,
            _ => Footwear::Bare,
        };
        self.with(Feature::Top, top as u8)
            .with(Feature::Bottom, Bottom::Shorts as u8)
            .with(Feature::Bag, Bag::Bare as u8)
            .with(Feature::Hat, hat as u8)
            .with(Feature::Neckwear, neck as u8)
            .with(Feature::Footwear, shoes as u8)
    }

    /// The same person in trousers, for what cannot be done in a skirt.
    pub fn in_trousers(self) -> Self {
        match self.bottom() {
            Bottom::Skirt | Bottom::Dress => self.with(Feature::Bottom, Bottom::Trousers as u8),
            _ => self,
        }
    }

    /// The frame.
    pub fn frame(&self) -> Frame {
        Frame::numbered(self.kind(Feature::Frame))
    }

    /// The age.
    pub fn age(&self) -> Age {
        Age::numbered(self.kind(Feature::Age))
    }

    /// The hair.
    pub fn hair(&self) -> Hair {
        Hair::numbered(self.kind(Feature::Hair))
    }

    /// The beard.
    pub fn beard(&self) -> Beard {
        Beard::numbered(self.kind(Feature::Beard))
    }

    /// The glasses.
    pub fn glasses(&self) -> Glasses {
        Glasses::numbered(self.kind(Feature::Glasses))
    }

    /// The hat.
    pub fn hat(&self) -> Hat {
        Hat::numbered(self.kind(Feature::Hat))
    }

    /// The top.
    pub fn top(&self) -> Top {
        Top::numbered(self.kind(Feature::Top))
    }

    /// What is on it.
    pub fn print(&self) -> Print {
        Print::numbered(self.kind(Feature::Print))
    }

    /// What is on the legs.
    pub fn bottom(&self) -> Bottom {
        Bottom::numbered(self.kind(Feature::Bottom))
    }

    /// The bag.
    pub fn bag(&self) -> Bag {
        Bag::numbered(self.kind(Feature::Bag))
    }

    /// What is on the feet.
    pub fn footwear(&self) -> Footwear {
        Footwear::numbered(self.kind(Feature::Footwear))
    }

    /// What is round the neck.
    pub fn neckwear(&self) -> Neckwear {
        Neckwear::numbered(self.kind(Feature::Neckwear))
    }

    /// What is round the wrists.
    pub fn wristwear(&self) -> Wristwear {
        Wristwear::numbered(self.kind(Feature::Wristwear))
    }

    /// How tall they are, as a share of the usual height of a person.
    pub fn height_share(&self) -> f32 {
        let kind = usize::from(self.kind(Feature::Height));
        HEIGHTS.get(kind).copied().unwrap_or(1.0)
    }

    /// The same person as tall as most.
    pub fn of_usual_height(self) -> Self {
        self.with(Feature::Height, USUAL_HEIGHT)
    }

    /// The one number it is but for its character, never 0.
    pub fn number(&self) -> u64 {
        let first = Feature::ALL.iter().map(|feature| {
            let kinds = feature.first_kinds();
            (kinds, self.kind(*feature) % kinds)
        });
        let later = Feature::ALL.iter().map(|feature| {
            let row = self.kind(*feature) / feature.first_kinds();
            (feature.later_rows(), row)
        });
        let digits = later.rev().chain(first.rev());
        1 + digits.fold(0, |sum, (many, digit)| {
            sum * u64::from(many) + u64::from(digit)
        })
    }

    /// The guise a number stands for, if it does.
    pub fn numbered(number: u64) -> Option<Self> {
        let mut rest = number.checked_sub(1)?;
        let mut digit = |many: u8| {
            let digit = (rest % u64::from(many)) as u8;
            rest /= u64::from(many);
            digit
        };
        let mut of = Feature::ALL.map(|feature| digit(feature.first_kinds()));
        for (own, feature) in of.iter_mut().zip(Feature::ALL) {
            *own += digit(feature.later_rows()) * feature.first_kinds();
        }
        let is_known = rest == 0
            && of
                .iter()
                .zip(Feature::ALL)
                .all(|(own, feature)| *own < feature.kinds());
        is_known.then_some(Self { of, figure: None })
    }

    pub(crate) fn write(own: Option<Self>, w: &mut ByteWriter) {
        let figure = own.and_then(|guise| guise.figure);
        let number = own.map_or(0, |guise| guise.number());
        w.varint(number | figure.map_or(0, |_| WITH_FIGURE));
        if let Some(figure) = figure {
            w.u8(figure);
        }
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        match r.varint()? {
            0 => Ok(None),
            number => {
                let guise = Self::numbered(number & !WITH_FIGURE);
                let guise = guise.ok_or(WireError::UnknownTag(number as u8))?;
                let figure = (number & WITH_FIGURE != 0).then(|| r.u8()).transpose()?;
                Ok(Some(guise.as_figure(figure)))
            }
        }
    }
}

/// What a player tells the server of how they want to look, when they join and whenever they
/// change it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuiseAsk {
    /// How. With none they look as whoever they are does.
    pub guise: Option<Guise>,
}

impl GuiseAsk {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(GUISE_ASK_MAGIC);
        Guise::write(self.guise, &mut w);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, GUISE_ASK_MAGIC)?;
        Ok(Self {
            guise: Guise::read(&mut r)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_guise_is_one_number_and_comes_back_from_it() {
        for seed in 0..2_000 {
            let guise = Guise::invented(seed);
            assert_eq!(Guise::numbered(guise.number()), Some(guise));
            for feature in Feature::ALL {
                assert!(guise.kind(feature) < feature.kinds(), "{feature:?}");
            }
            for figure in [None, Some(0), Some(255)] {
                let guise = Some(guise.as_figure(figure));
                let ask = GuiseAsk { guise };
                assert_eq!(GuiseAsk::decode(&ask.encode()), Ok(ask));
            }
        }
        let all = Feature::ALL
            .iter()
            .map(|feature| f64::from(feature.first_kinds()) * f64::from(feature.later_rows()));
        assert!(all.product::<f64>() < WITH_FIGURE as f64);
        assert_eq!(Guise::numbered(0), None);
        assert_eq!(Guise::numbered(u64::MAX), None);
        let ask = GuiseAsk { guise: None };
        assert_eq!(GuiseAsk::decode(&ask.encode()), Ok(ask));
        for (place, feature) in Feature::ALL.into_iter().enumerate() {
            assert_eq!(place, feature as usize);
        }
    }

    #[test]
    fn people_differ_and_are_dressed_as_people_are() {
        let people: Vec<Guise> = (0..3_000).map(Guise::invented).collect();
        let seen: BTreeSet<u64> = people.iter().map(Guise::number).collect();
        assert!(seen.len() > 2_990, "{}", seen.len());
        for feature in Feature::ALL {
            let kinds: BTreeSet<u8> = people.iter().map(|who| who.kind(feature)).collect();
            // The colour of a top is left to whoever dresses them.
            let there_are = if feature == Feature::TopColor {
                1
            } else {
                usize::from(feature.kinds())
            };
            assert_eq!(kinds.len(), there_are, "{feature:?}");
        }
        for who in &people {
            if who.frame() == Frame::Curved {
                assert_eq!(who.beard(), Beard::Shaved);
            }
            if who.age() == Age::Young {
                let color = who.kind(Feature::HairColor);
                assert!(color != GREY && color != WHITE);
            }
            if who.bottom() == Bottom::Dress {
                assert!(matches!(who.top(), Top::Vest | Top::Tee));
            }
        }
        let share = |is: fn(&Guise) -> bool| {
            people.iter().filter(|who| is(who)).count() as f64 / people.len() as f64
        };
        assert!((0.45..0.55).contains(&share(|who| who.frame() == Frame::Curved)));
        assert!((0.1..0.25).contains(&share(|who| who.age() == Age::Old)));
        let old = Guise::invented_as(5, Frame::Broad, Age::Old);
        assert_eq!((old.frame(), old.age()), (Frame::Broad, Age::Old));
    }

    #[test]
    fn a_change_of_one_thing_leaves_the_rest() {
        let was = Guise::invented(12);
        let hat = was.with(Feature::Hat, Hat::Brimmed as u8);
        assert_eq!(hat.hat(), Hat::Brimmed);
        assert_eq!(hat.with(Feature::Hat, was.kind(Feature::Hat)), was);
        assert_eq!(was.with(Feature::Hat, 200), was);
        assert!((was.of_usual_height().height_share() - 1.0).abs() < 1e-6);
        assert_eq!(Feature::Hair.word(8), Some("long"));
        assert_eq!(Feature::Skin.word(2), None);
        assert_eq!(Feature::TopColor.word(6), Some("navy"));
        assert_eq!(was.top_color(), None);
        assert!(was.in_some_color(5).top_color().is_some());
        let runs = was.for_a_run();
        assert_eq!((runs.bottom(), runs.bag()), (Bottom::Shorts, Bag::Bare));
        assert_eq!(runs.footwear(), Footwear::Trainers);
    }

    #[test]
    fn numbers_that_were_kept_still_mean_the_same() {
        // How many kinds there were of each feature, in order, with the shoes and without.
        let before = [
            2, 5, 9, 3, 6, 7, 4, 12, 10, 5, 3, 4, 7, 4, 15, 4, 9, 6, 3, 6_u8,
        ];
        for features in [before.len(), before.len() - 1] {
            for seed in 0..500_u64 {
                let mut was = Guise::invented(0);
                for feature in Feature::ALL {
                    was = was.with(feature, 0);
                }
                let mut picks = Picks::of(seed);
                let mut digits = Vec::new();
                for (feature, kinds) in Feature::ALL.into_iter().zip(before).take(features) {
                    let kind = picks.one_of(u64::from(kinds));
                    was = was.with(feature, kind);
                    digits.push((kinds, kind));
                }
                let number = 1 + digits.iter().rev().fold(0, |sum, (kinds, kind)| {
                    sum * u64::from(*kinds) + u64::from(*kind)
                });
                assert_eq!(Guise::numbered(number), Some(was));
                assert_eq!(was.number(), number);
            }
        }
    }

    #[test]
    fn what_is_rare_is_rare_and_goes_with_who_wears_it() {
        let people: Vec<Guise> = (0..4_000).map(Guise::invented).collect();
        let count = |is: &dyn Fn(&Guise) -> bool| people.iter().filter(|who| is(who)).count();
        let bare = count(&|who| who.hat() == Hat::Bare);
        assert!((2_400..3_200).contains(&bare), "{bare} without a hat");
        let neck = count(&|who| who.neckwear() != Neckwear::Bare);
        assert!(
            (500..1_200).contains(&neck),
            "{neck} with something round it"
        );
        for who in &people {
            if matches!(who.neckwear(), Neckwear::Tie | Neckwear::BowTie) {
                assert!(matches!(who.top(), Top::LongShirt | Top::Jacket));
            }
            let runs = who.for_a_run();
            assert_eq!(runs.neckwear(), Neckwear::Bare);
            assert!(!matches!(runs.hat(), Hat::Cowboy | Hat::Felt | Hat::Beret));
            assert_eq!(who.for_the_beach().bag(), Bag::Bare);
        }
    }
}
