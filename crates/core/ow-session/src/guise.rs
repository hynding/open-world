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
    }
}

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
}

/// How many features there are.
const FEATURES: usize = 19;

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
    ];

    /// How many kinds of it there are.
    pub fn kinds(self) -> u8 {
        let of = |all: usize| all as u8;
        match self {
            Self::Frame => of(Frame::ALL.len()),
            Self::Girth => 5,
            Self::Height => of(HEIGHTS.len()),
            Self::Age => of(Age::ALL.len()),
            Self::Face => 6,
            Self::Skin => 7,
            Self::Eyes => 4,
            Self::Hair => of(Hair::ALL.len()),
            Self::HairColor => 10,
            Self::Beard => of(Beard::ALL.len()),
            Self::Glasses => of(Glasses::ALL.len()),
            Self::Hat => of(Hat::ALL.len()),
            Self::Top => of(Top::ALL.len()),
            Self::Print => of(Print::ALL.len()),
            Self::TopColor => 15,
            Self::Bottom => of(Bottom::ALL.len()),
            Self::BottomColor => 9,
            Self::Shoes => 6,
            Self::Bag => of(Bag::ALL.len()),
        }
    }

    /// The word for one kind of it, where it has one and is not just a number or a colour.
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
            _ => return None,
        })
    }
}

/// How one person looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Guise {
    of: [u8; FEATURES],
}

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
        Self { of }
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

    /// How tall they are, as a share of the usual height of a person.
    pub fn height_share(&self) -> f32 {
        let kind = usize::from(self.kind(Feature::Height));
        HEIGHTS.get(kind).copied().unwrap_or(1.0)
    }

    /// The same person as tall as most.
    pub fn of_usual_height(self) -> Self {
        self.with(Feature::Height, USUAL_HEIGHT)
    }

    /// The one number it is, never 0.
    pub fn number(&self) -> u64 {
        let every = Feature::ALL.iter().rev();
        1 + every.fold(0, |sum, feature| {
            sum * u64::from(feature.kinds()) + u64::from(self.kind(*feature))
        })
    }

    /// The guise a number stands for, if it does.
    pub fn numbered(number: u64) -> Option<Self> {
        let mut rest = number.checked_sub(1)?;
        let mut of = [0; FEATURES];
        for (own, feature) in of.iter_mut().zip(Feature::ALL) {
            let kinds = u64::from(feature.kinds());
            *own = (rest % kinds) as u8;
            rest /= kinds;
        }
        (rest == 0).then_some(Self { of })
    }

    pub(crate) fn write(own: Option<Self>, w: &mut ByteWriter) {
        w.varint(own.map_or(0, |guise| guise.number()));
    }

    pub(crate) fn read(r: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        match r.varint()? {
            0 => Ok(None),
            number => Self::numbered(number)
                .map(Some)
                .ok_or(WireError::UnknownTag(number as u8)),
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
            let ask = GuiseAsk { guise: Some(guise) };
            assert_eq!(GuiseAsk::decode(&ask.encode()), Ok(ask));
        }
        let all = Feature::ALL
            .iter()
            .map(|feature| f64::from(feature.kinds()));
        assert!(all.product::<f64>() < u64::MAX as f64 * 0.5);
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
    }
}
