//! The kinds of tree that grow in towns here, and how each looks through the year.
//!
//! Whoever writes a tile gives each tree a species, or no more than its general shape where that
//! is all there is to know. What a species looks like is a row of one table here: how it grows,
//! its colours, when it flowers, and when it sheds its leaf. A new species is a new row.

use crate::tile::TreeKind;
use ow_math::lerp;
use ow_math::season::{during, shedding};

/// What a tree is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum TreeSpecies {
    /// Something with leaves and a rounded crown; more is not known.
    #[default]
    Broadleaf,
    /// Some conifer.
    Conifer,
    /// Some palm.
    Palm,
    /// Mexican fan palm: the very tall and thin one of the avenues.
    FanPalm,
    /// Canary Island date palm: a stout trunk under a great round head.
    DatePalm,
    /// Queen palm: slender, with long soft fronds.
    QueenPalm,
    /// Indian laurel fig: a dense dark dome on a grey trunk.
    LaurelFig,
    /// Southern magnolia: dark and upright, with great white flowers.
    Magnolia,
    /// Jacaranda: violet all over at the end of spring.
    Jacaranda,
    /// Coral tree: red flowers on bare limbs in winter.
    CoralTree,
    /// Lemon bottlebrush, small and red with flower.
    Bottlebrush,
    /// Red-flowering gum: a round crown, red in summer.
    FloweringGum,
    /// Blue gum: very tall, open and pale.
    BlueGum,
    /// Sweetgum: a narrow crown, red in late autumn.
    Sweetgum,
    /// Camphor tree: a wide, light green dome.
    Camphor,
    /// Western sycamore: pale bark, and bare in winter.
    Sycamore,
    /// Canary Island pine: a tall narrow column.
    CanaryPine,
    /// Deodar cedar: wide, silvery and drooping.
    Deodar,
    /// Yew pine: small, dark and upright.
    YewPine,
    /// Moreton Bay fig: a giant with a trunk like a wall.
    MoretonFig,
    /// Purple orchid tree: small, pink in winter and spring.
    OrchidTree,
    /// Olive: small, grey and open.
    Olive,
    /// Italian cypress: a dark pencil.
    Cypress,
    /// An orange or a lemon tree in a garden, in fruit in winter.
    Citrus,
    /// Coast live oak: a wide, dark dome, native here.
    LiveOak,
}

/// How a crown is built up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Habit {
    /// Rounded, from a third of the way up.
    Round,
    /// A closed dome.
    Dome,
    /// Wide and flat over bare limbs.
    Umbrella,
    /// Higher than wide, and narrow at the top.
    Upright,
    /// A pencil from the ground up.
    Column,
    /// Boughs round a straight trunk, from a share of its height up. They hang so many metres
    /// for each metre out, the lowest and the highest.
    Boughs(f64, (f64, f64)),
    /// So many fronds on top of a bare trunk, each so wide as a share of its length, and
    /// whether the dead ones stay on under them.
    Fronds(usize, f64, bool),
}

/// Leaf that is shed once a year: the colour it turns, and the days it starts to turn, is all
/// down and is back in full.
type Shed = ([u8; 3], f64, f64, f64);

/// Flower or fruit: its colour, the days the spell begins and ends, how much of the crown it
/// covers at its height, and how much of it lies about under the tree then, both 0 to 1.
type Bloom = ([u8; 3], f64, f64, f64, f64);

/// What a species looks like.
#[derive(Debug)]
struct Row {
    name: &'static str,
    habit: Habit,
    /// The colours its leaf may have, as sRGB; one tree has one of them.
    leaves: &'static [[u8; 3]],
    bark: [u8; 3],
    /// How thick the trunk is against that of other trees as high.
    stout: f64,
    sheds: Option<Shed>,
    blooms: Option<Bloom>,
    /// The least height and how much higher the highest is, and the same for the radius of the
    /// crown, in metres, of one planted in a town.
    height_m: (f64, f64),
    crown_m: (f64, f64),
    /// How far apart they are planted along a street, in metres.
    every_m: f64,
}

const BROWN: [u8; 3] = [92, 72, 54];
const GREY: [u8; 3] = [128, 122, 114];
const PALM: [u8; 3] = [122, 104, 84];

/// What the others differ from.
const PLAIN: Row = Row {
    name: "tree",
    habit: Habit::Round,
    leaves: &[
        [66, 98, 46],
        [84, 110, 52],
        [52, 84, 48],
        [96, 108, 62],
        [74, 92, 40],
    ],
    bark: BROWN,
    stout: 1.0,
    sheds: None,
    blooms: None,
    height_m: (6.5, 3.0),
    crown_m: (2.0, 0.9),
    every_m: 10.5,
};
const FRONDS: &[[u8; 3]] = &[[82, 112, 54], [70, 104, 52]];

const CONIFER: Row = Row {
    name: "conifer",
    habit: Habit::Boughs(0.17, (0.45, 1.5)),
    leaves: &[[42, 74, 48], [52, 78, 44]],
    height_m: (9.0, 8.0),
    crown_m: (2.0, 1.2),
    ..PLAIN
};
const SOME_PALM: Row = Row {
    name: "palm",
    habit: Habit::Fronds(12, 0.21, true),
    leaves: FRONDS,
    bark: PALM,
    height_m: (12.0, 9.0),
    crown_m: (1.8, 0.4),
    every_m: 13.0,
    ..PLAIN
};
const FAN_PALM: Row = Row {
    name: "Mexican fan palm",
    habit: Habit::Fronds(14, 0.34, true),
    stout: 0.62,
    height_m: (14.0, 10.0),
    crown_m: (1.6, 0.5),
    ..SOME_PALM
};
const DATE_PALM: Row = Row {
    name: "Canary Island date palm",
    habit: Habit::Fronds(20, 0.15, false),
    leaves: &[[72, 100, 54], [80, 106, 60]],
    stout: 1.7,
    height_m: (9.0, 5.0),
    crown_m: (3.5, 1.0),
    every_m: 14.0,
    ..SOME_PALM
};
const QUEEN_PALM: Row = Row {
    name: "queen palm",
    habit: Habit::Fronds(13, 0.24, false),
    leaves: &[[88, 122, 58], [80, 114, 52]],
    bark: GREY,
    stout: 0.8,
    height_m: (8.0, 4.0),
    crown_m: (2.3, 0.6),
    every_m: 10.0,
    ..SOME_PALM
};
const LAUREL_FIG: Row = Row {
    name: "Indian laurel fig",
    habit: Habit::Dome,
    leaves: &[[50, 82, 40], [58, 90, 44]],
    bark: [146, 140, 132],
    stout: 1.7,
    height_m: (8.0, 4.0),
    crown_m: (3.2, 1.2),
    every_m: 11.0,
    ..PLAIN
};
const MAGNOLIA: Row = Row {
    name: "southern magnolia",
    habit: Habit::Upright,
    leaves: &[[46, 76, 40], [56, 84, 42]],
    bark: GREY,
    stout: 1.1,
    blooms: Some(([246, 240, 222], 125.0, 235.0, 0.16, 0.08)),
    height_m: (7.0, 4.0),
    crown_m: (2.4, 0.9),
    ..PLAIN
};
const JACARANDA: Row = Row {
    name: "jacaranda",
    habit: Habit::Umbrella,
    leaves: &[[94, 126, 62], [86, 118, 58]],
    bark: GREY,
    stout: 1.1,
    sheds: Some(([176, 160, 70], 30.0, 90.0, 180.0)),
    blooms: Some(([164, 142, 214], 125.0, 190.0, 0.95, 1.0)),
    height_m: (7.0, 4.0),
    crown_m: (3.0, 1.1),
    every_m: 11.0,
};
const CORAL_TREE: Row = Row {
    name: "coral tree",
    habit: Habit::Umbrella,
    leaves: &[[92, 128, 58], [102, 136, 62]],
    bark: [150, 138, 120],
    stout: 1.9,
    sheds: Some(([170, 158, 70], 300.0, 352.0, 125.0)),
    blooms: Some(([218, 60, 34], 335.0, 115.0, 0.42, 0.4)),
    height_m: (7.0, 3.0),
    crown_m: (3.8, 1.2),
    every_m: 14.0,
};
const BOTTLEBRUSH: Row = Row {
    name: "lemon bottlebrush",
    leaves: &[[96, 112, 66], [88, 106, 62]],
    blooms: Some(([198, 34, 46], 70.0, 260.0, 0.45, 0.3)),
    height_m: (4.0, 2.0),
    crown_m: (1.5, 0.6),
    every_m: 9.0,
    ..PLAIN
};
const FLOWERING_GUM: Row = Row {
    name: "red-flowering gum",
    habit: Habit::Dome,
    leaves: &[[62, 92, 48], [70, 98, 52]],
    stout: 1.4,
    blooms: Some(([224, 62, 44], 175.0, 265.0, 0.6, 0.45)),
    height_m: (6.0, 3.5),
    crown_m: (2.5, 1.0),
    every_m: 11.0,
    ..PLAIN
};
const BLUE_GUM: Row = Row {
    name: "blue gum",
    habit: Habit::Upright,
    leaves: &[[104, 122, 86], [96, 116, 88], [112, 124, 80]],
    bark: [186, 172, 150],
    stout: 0.9,
    height_m: (16.0, 11.0),
    crown_m: (3.2, 1.5),
    every_m: 14.0,
    ..PLAIN
};
const SWEETGUM: Row = Row {
    name: "sweetgum",
    habit: Habit::Upright,
    leaves: &[[92, 128, 56], [84, 120, 52]],
    bark: GREY,
    sheds: Some(([168, 46, 34], 305.0, 15.0, 85.0)),
    height_m: (9.0, 5.0),
    crown_m: (1.9, 0.8),
    every_m: 10.0,
    ..PLAIN
};
const CAMPHOR: Row = Row {
    name: "camphor tree",
    habit: Habit::Dome,
    leaves: &[[104, 134, 58], [94, 126, 54]],
    bark: [98, 86, 72],
    stout: 1.5,
    height_m: (8.0, 3.5),
    crown_m: (3.3, 1.2),
    every_m: 12.0,
    ..PLAIN
};
const SYCAMORE: Row = Row {
    name: "western sycamore",
    leaves: &[[112, 138, 64], [104, 130, 60]],
    bark: [198, 188, 170],
    stout: 1.2,
    sheds: Some(([168, 122, 62], 300.0, 355.0, 90.0)),
    height_m: (9.0, 6.0),
    crown_m: (3.0, 1.3),
    every_m: 12.0,
    ..PLAIN
};
const CANARY_PINE: Row = Row {
    name: "Canary Island pine",
    habit: Habit::Boughs(0.3, (0.15, 1.0)),
    leaves: &[[70, 100, 58], [78, 106, 60]],
    bark: [112, 82, 62],
    stout: 0.9,
    height_m: (13.0, 8.0),
    crown_m: (1.8, 0.7),
    every_m: 11.0,
    ..PLAIN
};
const DEODAR: Row = Row {
    name: "deodar cedar",
    habit: Habit::Boughs(0.08, (0.55, 1.2)),
    leaves: &[[84, 112, 96], [76, 104, 84]],
    bark: GREY,
    height_m: (11.0, 6.0),
    crown_m: (2.9, 1.1),
    every_m: 13.0,
    ..PLAIN
};
const YEW_PINE: Row = Row {
    name: "yew pine",
    habit: Habit::Upright,
    leaves: &[[50, 80, 42], [58, 90, 46]],
    height_m: (5.0, 2.5),
    crown_m: (1.2, 0.5),
    every_m: 9.0,
    ..PLAIN
};
const MORETON_FIG: Row = Row {
    name: "Moreton Bay fig",
    habit: Habit::Dome,
    leaves: &[[52, 80, 42], [60, 86, 44]],
    bark: [138, 130, 120],
    stout: 2.6,
    height_m: (12.0, 5.0),
    crown_m: (5.8, 2.0),
    every_m: 20.0,
    ..PLAIN
};
const ORCHID_TREE: Row = Row {
    name: "purple orchid tree",
    leaves: &[[104, 132, 74], [96, 126, 70]],
    bark: GREY,
    sheds: Some(([178, 170, 84], 5.0, 45.0, 135.0)),
    blooms: Some(([212, 116, 182], 20.0, 125.0, 0.8, 0.6)),
    height_m: (5.0, 2.5),
    crown_m: (1.9, 0.7),
    every_m: 9.0,
    ..PLAIN
};
const OLIVE: Row = Row {
    name: "olive",
    leaves: &[[122, 134, 104], [112, 126, 96]],
    bark: GREY,
    stout: 1.6,
    height_m: (4.5, 2.5),
    crown_m: (1.9, 0.8),
    every_m: 9.0,
    ..PLAIN
};
const CYPRESS: Row = Row {
    name: "Italian cypress",
    habit: Habit::Column,
    leaves: &[[40, 66, 42], [46, 72, 44]],
    stout: 0.8,
    height_m: (7.0, 5.0),
    crown_m: (0.6, 0.25),
    every_m: 7.0,
    ..PLAIN
};
const CITRUS: Row = Row {
    name: "orange tree",
    habit: Habit::Dome,
    leaves: &[[60, 96, 40], [68, 104, 44]],
    blooms: Some(([244, 148, 24], 315.0, 135.0, 0.2, 0.0)),
    height_m: (2.8, 1.2),
    crown_m: (1.2, 0.5),
    every_m: 8.0,
    ..PLAIN
};
const LIVE_OAK: Row = Row {
    name: "coast live oak",
    habit: Habit::Dome,
    leaves: &[[62, 78, 44], [70, 84, 48]],
    bark: GREY,
    stout: 1.7,
    height_m: (7.0, 4.0),
    crown_m: (3.2, 1.5),
    every_m: 13.0,
    ..PLAIN
};

/// By how much less than this, of 1, two looks of a tree may differ and be the same.
const SEEN: f64 = 0.06;

/// How a tree of a species looks on a day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dress {
    /// How much its leaf has turned, 0 to 1, and to which colour, as sRGB.
    pub turned: (f64, [u8; 3]),
    /// How much of its leaf hangs, 0 to 1.
    pub leafiness: f64,
    /// How much of the crown is flower or fruit, 0 to 1, and its colour, as sRGB.
    pub blooming: (f64, [u8; 3]),
    /// How thickly petals or leaves lie under it, 0 to 1, and their colour, as sRGB.
    pub litter: (f64, [u8; 3]),
}

impl Dress {
    /// The colour of its leaf now, of one that is of `green` when fresh, as sRGB.
    pub(crate) fn leaf(&self, green: [u8; 3]) -> [u8; 3] {
        mix(green, self.turned.1, self.turned.0)
    }

    /// The colour of what is behind the outermost leaf, for leaf of `green` now, as sRGB.
    pub(crate) fn under_bloom(&self, green: [u8; 3]) -> [u8; 3] {
        mix(green, self.blooming.1, self.blooming.0 * 0.8)
    }

    /// How much of all the fruit that a tree of a species has at its best is ripe, 0 to 1.
    pub(crate) fn fruiting(&self, species: TreeSpecies) -> f64 {
        match species.row().blooms {
            Some((_, _, _, covers, _)) if species.bears_fruit() && covers > 0.0 => {
                (self.blooming.0 / covers).clamp(0.0, 1.0)
            }
            _ => 0.0,
        }
    }

    /// The colour of the whole crown from far off, as sRGB.
    pub(crate) fn crown(&self, green: [u8; 3], bark: [u8; 3]) -> [u8; 3] {
        let leafy = mix(bark, self.leaf(green), self.leafiness);
        mix(leafy, self.blooming.1, self.blooming.0)
    }

    /// How much of the crown is there at all, of leaf and of flower, 0 to 1.
    pub(crate) fn fullness(&self) -> f64 {
        self.leafiness.max(self.blooming.0)
    }
}

/// A colour part of the way from one to another.
fn mix(from: [u8; 3], to: [u8; 3], share: f64) -> [u8; 3] {
    let mut out = from;
    for (out, to) in out.iter_mut().zip(to) {
        *out = lerp(f64::from(*out), f64::from(to), share.clamp(0.0, 1.0)).round() as u8;
    }
    out
}

impl TreeSpecies {
    /// Every species, those of which only the general shape is known first.
    pub const ALL: [TreeSpecies; 25] = [
        TreeSpecies::Broadleaf,
        TreeSpecies::Conifer,
        TreeSpecies::Palm,
        TreeSpecies::FanPalm,
        TreeSpecies::DatePalm,
        TreeSpecies::QueenPalm,
        TreeSpecies::LaurelFig,
        TreeSpecies::Magnolia,
        TreeSpecies::Jacaranda,
        TreeSpecies::CoralTree,
        TreeSpecies::Bottlebrush,
        TreeSpecies::FloweringGum,
        TreeSpecies::BlueGum,
        TreeSpecies::Sweetgum,
        TreeSpecies::Camphor,
        TreeSpecies::Sycamore,
        TreeSpecies::CanaryPine,
        TreeSpecies::Deodar,
        TreeSpecies::YewPine,
        TreeSpecies::MoretonFig,
        TreeSpecies::OrchidTree,
        TreeSpecies::Olive,
        TreeSpecies::Cypress,
        TreeSpecies::Citrus,
        TreeSpecies::LiveOak,
    ];

    fn row(self) -> &'static Row {
        match self {
            Self::Broadleaf => &PLAIN,
            Self::Conifer => &CONIFER,
            Self::Palm => &SOME_PALM,
            Self::FanPalm => &FAN_PALM,
            Self::DatePalm => &DATE_PALM,
            Self::QueenPalm => &QUEEN_PALM,
            Self::LaurelFig => &LAUREL_FIG,
            Self::Magnolia => &MAGNOLIA,
            Self::Jacaranda => &JACARANDA,
            Self::CoralTree => &CORAL_TREE,
            Self::Bottlebrush => &BOTTLEBRUSH,
            Self::FloweringGum => &FLOWERING_GUM,
            Self::BlueGum => &BLUE_GUM,
            Self::Sweetgum => &SWEETGUM,
            Self::Camphor => &CAMPHOR,
            Self::Sycamore => &SYCAMORE,
            Self::CanaryPine => &CANARY_PINE,
            Self::Deodar => &DEODAR,
            Self::YewPine => &YEW_PINE,
            Self::MoretonFig => &MORETON_FIG,
            Self::OrchidTree => &ORCHID_TREE,
            Self::Olive => &OLIVE,
            Self::Cypress => &CYPRESS,
            Self::Citrus => &CITRUS,
            Self::LiveOak => &LIVE_OAK,
        }
    }

    /// Its common name.
    pub fn name(self) -> &'static str {
        self.row().name
    }

    /// The species a region file means by a word: its common name with hyphens, in small
    /// letters.
    pub fn named(word: &str) -> Option<Self> {
        let is_it = |species: &Self| {
            let name = species.name().chars();
            let name = name.map(|c| {
                if c == ' ' {
                    '-'
                } else {
                    c.to_ascii_lowercase()
                }
            });
            name.eq(word.chars())
        };
        Self::ALL.into_iter().find(is_it)
    }

    /// Its general shape.
    pub fn kind(self) -> TreeKind {
        match self.row().habit {
            Habit::Boughs(..) => TreeKind::Conifer,
            Habit::Fronds(..) => TreeKind::Palm,
            _ => TreeKind::Broadleaf,
        }
    }

    /// How its crown is built up.
    pub(crate) fn habit(self) -> Habit {
        self.row().habit
    }

    /// The colours its fresh leaf may have, as sRGB.
    pub(crate) fn leaves(self) -> &'static [[u8; 3]] {
        self.row().leaves
    }

    /// The colour of its bark, as sRGB.
    pub(crate) fn bark(self) -> [u8; 3] {
        self.row().bark
    }

    /// How thick its trunk is against that of other trees as high.
    pub(crate) fn stout(self) -> f64 {
        self.row().stout
    }

    /// How high a grown one is in a town, in metres, by a draw from 0 to 1.
    pub fn height_m(self, draw: f64) -> f64 {
        let (least, more) = self.row().height_m;
        least + more * draw
    }

    /// The radius of the crown of a grown one, in metres, by a draw from 0 to 1.
    pub fn crown_m(self, draw: f64) -> f64 {
        let (least, more) = self.row().crown_m;
        least + more * draw
    }

    /// How far apart they are planted along a street, in metres.
    pub fn every_m(self) -> f64 {
        self.row().every_m
    }

    /// Whether it looks the same on two days, to anybody who does not measure it.
    pub fn looks_alike(self, a: f64, b: f64) -> bool {
        let shares = |day: f64| {
            let dress = self.dress(day);
            [dress.turned.0, dress.leafiness, dress.blooming.0]
        };
        let pairs = shares(a).into_iter().zip(shares(b));
        pairs.into_iter().all(|(a, b)| (a - b).abs() < SEEN)
    }

    /// Whether it bears fruit that is ripe on a day, counted from the turn of the year.
    pub fn is_ripe(self, day_of_year: f64) -> bool {
        self.bears_fruit() && self.dress(day_of_year).blooming.0 > SEEN
    }

    /// Whether what its table calls its flowers is fruit, which hangs among the leaves.
    pub(crate) fn bears_fruit(self) -> bool {
        self == Self::Citrus
    }

    /// How it looks on a day, counted from the turn of the year.
    pub fn dress(self, day_of_year: f64) -> Dress {
        let row = self.row();
        let (turned, color, leafiness) = match row.sheds {
            Some((color, turns, bare, back)) => {
                let (turned, leafiness) = shedding(day_of_year, turns, bare, back);
                (turned, color, leafiness)
            }
            None => (0.0, [0; 3], 1.0),
        };
        let mut dress = Dress {
            turned: (turned, color),
            leafiness,
            blooming: (0.0, color),
            // What is down lies there while the rest still falls.
            litter: (turned * (1.0 - leafiness), color),
        };
        if let Some((color, starts, ends, covers, falls)) = row.blooms {
            let blooming = during(day_of_year, starts, ends);
            dress.blooming = (blooming * covers, color);
            if blooming * falls > dress.litter.0 {
                dress.litter = (blooming * falls, color);
            }
        }
        dress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oranges_are_ripe_from_winter_to_spring() {
        assert!(TreeSpecies::Citrus.is_ripe(10.0) && TreeSpecies::Citrus.is_ripe(80.0));
        assert!(!TreeSpecies::Citrus.is_ripe(220.0));
        assert!(!TreeSpecies::Jacaranda.is_ripe(150.0));
    }

    #[test]
    fn every_species_is_found_by_its_own_name_and_looks_sound_all_year() {
        for species in TreeSpecies::ALL {
            let word = species.name().to_lowercase().replace(' ', "-");
            assert_eq!(TreeSpecies::named(&word), Some(species), "{word}");
            assert!(species.crown_m(0.0) > 0.4 && species.height_m(0.0) > 2.0);
            assert!(species.every_m() > species.crown_m(1.0));
            for day in 0..366 {
                let dress = species.dress(f64::from(day));
                for share in [
                    dress.turned.0,
                    dress.leafiness,
                    dress.blooming.0,
                    dress.litter.0,
                ] {
                    assert!((0.0..=1.0).contains(&share), "{species:?} on day {day}");
                }
            }
        }
        assert_eq!(TreeSpecies::named("oak"), None);
    }

    #[test]
    fn jacarandas_are_violet_in_june_and_coral_trees_red_and_bare_in_january() {
        let june = TreeSpecies::Jacaranda.dress(157.0);
        assert!(june.blooming.0 > 0.9 && june.litter.0 > 0.9);
        assert_eq!(TreeSpecies::Jacaranda.dress(260.0).blooming.0, 0.0);
        let january = TreeSpecies::CoralTree.dress(20.0);
        assert!(january.leafiness < 0.05 && january.blooming.0 > 0.3);
        assert!(TreeSpecies::Sycamore.dress(20.0).fullness() < 0.05);
        assert!(TreeSpecies::LaurelFig.dress(20.0).fullness() > 0.99);
        let red = TreeSpecies::Sweetgum.dress(335.0).leaf([92, 128, 56]);
        assert!(red[0] > 2 * red[1], "{red:?}");
    }
}
