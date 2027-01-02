//! The local styles that buildings are in.
//!
//! The map does not say how a building looks beyond its outline, its height and sometimes its
//! colours. Whoever writes a tile gives each building a style, and may give each
//! neighbourhood its own mix of them. What a style looks like is a row of one table here: which
//! picture its walls have, what its roof is covered with, how far that reaches out, what stands
//! before its door, and its paints. A new style is a new row.

use crate::covering::Covering;
use crate::facade::Front;
use crate::garden::Garden;

/// The way of building that a building looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Style {
    /// None that anybody would name, or not known.
    #[default]
    Plain,
    /// Spanish colonial revival: white stucco, arches, dark wood and roofs of clay tiles.
    Spanish,
    /// A craftsman bungalow: a low roof reaching far out, and a deep porch on heavy posts.
    Craftsman,
    /// A ranch house: long and low, with wide windows.
    Ranch,
    /// A cottage by the beach: painted shingles or boards, and white trim.
    Cottage,
    /// What is built like the old houses of the east coast: white boards and dark shutters.
    Traditional,
    /// Of today: flat roofs, plain boxes, much glass and some wood.
    Contemporary,
    /// Of the thirties: ribs, stepped tops and pale colours.
    Deco,
    /// Stucco boxes of flats from the fifties and sixties, with thin flat roofs.
    MidCentury,
}

/// What stands before the front door of a house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Porch {
    /// A flat roof on two thin posts.
    Small,
    /// Walls of stucco with an arch to go through, under clay tiles.
    Arched,
    /// A sloping roof along the wall on heavy posts, each on a pier of stone.
    Deep,
    /// A gable on two white columns.
    Gabled,
    /// A thin slab that hangs over the door.
    Slab,
}

/// What a building of a style looks like.
#[derive(Debug)]
pub(crate) struct Look {
    /// The fronts it has, the first on the share of buildings that follows and the second on
    /// the others.
    fronts: (Front, f64, Front),
    /// What its pitched roof is covered with.
    pub(crate) covering: Covering,
    /// How far its roof reaches out past its walls, and past the walls under a gable, in
    /// metres.
    pub(crate) eaves_m: (f64, f64),
    /// Whether the ends of its rafters show under the roof.
    pub(crate) has_rafters: bool,
    /// What stands before its door, and the share of houses that have that.
    pub(crate) porch: (Porch, f64),
    /// Whether there is an arch over its door.
    pub(crate) arched_door: bool,
    /// Paints of its front door, its garage, the frame of its door and its trim, and of its
    /// chimney, as sRGB.
    pub(crate) doors: &'static [[u8; 3]],
    pub(crate) garages: &'static [[u8; 3]],
    pub(crate) trim: [u8; 3],
    pub(crate) chimneys: &'static [[u8; 3]],
    /// Paints of its shutters, or none where it has no shutters.
    pub(crate) shutters: &'static [[u8; 3]],
}

const WHITE: [u8; 3] = [240, 238, 232];
const DARK_WOOD: [u8; 3] = [74, 50, 36];
const WARM_WOOD: [u8; 3] = [142, 96, 62];
const BLACK: [u8; 3] = [40, 40, 42];

const SPANISH: Look = Look {
    fronts: (Front::Arched, 1.0, Front::Arched),
    covering: Covering::Clay,
    eaves_m: (0.35, 0.12),
    has_rafters: true,
    porch: (Porch::Arched, 0.65),
    arched_door: true,
    doors: &[DARK_WOOD, [96, 62, 40], [44, 74, 84], [60, 44, 36]],
    garages: &[DARK_WOOD, [104, 72, 50], [122, 88, 62]],
    trim: [92, 66, 48],
    chimneys: &[[236, 230, 218], [226, 216, 196]],
    shutters: &[],
};
const CRAFTSMAN: Look = Look {
    fronts: (Front::Shingled, 0.5, Front::Boards),
    covering: Covering::Shingles,
    eaves_m: (0.8, 0.7),
    has_rafters: true,
    porch: (Porch::Deep, 0.9),
    arched_door: false,
    doors: &[WARM_WOOD, DARK_WOOD, [112, 40, 36], [44, 66, 52]],
    garages: &[WARM_WOOD, [222, 218, 208]],
    trim: [232, 224, 204],
    chimneys: &[[142, 84, 66], [128, 116, 104]],
    shutters: &[],
};
const RANCH: Look = Look {
    fronts: (Front::Wide, 0.7, Front::Boards),
    covering: Covering::Shingles,
    eaves_m: (0.75, 0.4),
    has_rafters: false,
    porch: (Porch::Small, 0.5),
    arched_door: false,
    doors: &[
        [186, 142, 58],
        [60, 118, 122],
        [178, 84, 48],
        WHITE,
        WARM_WOOD,
    ],
    garages: &[[222, 218, 208], [196, 188, 176], WHITE],
    trim: WHITE,
    chimneys: &[[142, 84, 66], [168, 152, 132]],
    shutters: &[],
};
const COTTAGE: Look = Look {
    fronts: (Front::Shingled, 0.65, Front::Boards),
    covering: Covering::Shingles,
    eaves_m: (0.35, 0.3),
    has_rafters: false,
    porch: (Porch::Small, 0.75),
    arched_door: false,
    doors: &[
        [58, 110, 138],
        [204, 92, 72],
        [226, 190, 88],
        [52, 86, 84],
        WHITE,
    ],
    garages: &[WHITE, [222, 218, 208]],
    trim: WHITE,
    chimneys: &[[142, 84, 66], [206, 198, 184]],
    shutters: &[],
};
const TRADITIONAL: Look = Look {
    fronts: (Front::Boards, 0.75, Front::Shingled),
    covering: Covering::Shingles,
    eaves_m: (0.4, 0.3),
    has_rafters: false,
    porch: (Porch::Gabled, 0.75),
    arched_door: false,
    doors: &[BLACK, [38, 58, 84], [112, 30, 34], [44, 66, 52]],
    garages: &[WHITE, [214, 212, 206]],
    trim: WHITE,
    chimneys: &[[142, 84, 66], [132, 70, 58]],
    shutters: &[[36, 40, 44], [38, 54, 74], [40, 62, 50]],
};
const CONTEMPORARY: Look = Look {
    fronts: (Front::Wide, 1.0, Front::Wide),
    covering: Covering::Shingles,
    eaves_m: (0.6, 0.6),
    has_rafters: false,
    porch: (Porch::Slab, 0.85),
    arched_door: false,
    doors: &[BLACK, WARM_WOOD, [226, 170, 62], [92, 66, 48]],
    garages: &[[70, 72, 74], WARM_WOOD, [198, 206, 208]],
    trim: BLACK,
    chimneys: &[[120, 118, 114]],
    shutters: &[],
};
const DECO: Look = Look {
    fronts: (Front::Deco, 1.0, Front::Deco),
    covering: Covering::Clay,
    eaves_m: (0.3, 0.3),
    has_rafters: false,
    porch: (Porch::Slab, 0.8),
    arched_door: false,
    doors: &[BLACK, [44, 84, 88]],
    garages: &[WHITE],
    trim: WHITE,
    chimneys: &[WHITE],
    shutters: &[],
};
const MID_CENTURY: Look = Look {
    fronts: (Front::Wide, 0.65, Front::Stucco),
    covering: Covering::Shingles,
    eaves_m: (0.7, 0.5),
    has_rafters: false,
    porch: (Porch::Slab, 0.7),
    arched_door: false,
    doors: &[[60, 118, 122], [186, 142, 58], [178, 84, 48], BLACK],
    garages: &[[196, 188, 176], [222, 218, 208]],
    trim: WHITE,
    chimneys: &[[168, 152, 132]],
    shutters: &[],
};

impl Style {
    /// All of them, in the order of their numbers in a tile.
    pub const ALL: [Self; 9] = [
        Self::Plain,
        Self::Spanish,
        Self::Craftsman,
        Self::Ranch,
        Self::Cottage,
        Self::Traditional,
        Self::Contemporary,
        Self::Deco,
        Self::MidCentury,
    ];

    /// The word for it, as a region file has it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Spanish => "spanish",
            Self::Craftsman => "craftsman",
            Self::Ranch => "ranch",
            Self::Cottage => "cottage",
            Self::Traditional => "traditional",
            Self::Contemporary => "contemporary",
            Self::Deco => "deco",
            Self::MidCentury => "mid-century",
        }
    }

    /// The style with a name, if there is one.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.name() == name)
    }

    /// Its number in a tile.
    pub(crate) fn code(self) -> u8 {
        let number = Self::ALL.iter().position(|style| *style == self);
        number.unwrap_or_default() as u8
    }

    /// The style with a number.
    pub(crate) fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }

    /// The share of its houses that stand on stilts where a hill is steep enough.
    pub(crate) fn on_stilts(self) -> f64 {
        match self {
            Self::MidCentury | Self::Contemporary => 0.75,
            Self::Ranch => 0.5,
            Self::Plain | Self::Craftsman => 0.4,
            Self::Spanish | Self::Cottage | Self::Traditional | Self::Deco => 0.2,
        }
    }

    /// Whether what holds up a house in it is of steel and not of wood.
    pub(crate) fn is_modern(self) -> bool {
        matches!(self, Self::MidCentury | Self::Contemporary)
    }

    /// How often the front of a house in it has a garden of which sort.
    pub(crate) fn garden(self) -> Garden {
        let (hedge, shrubs, flowers, dry, climber) = match self {
            Self::Plain => (0.24, 0.32, 0.14, 0.1, 0.08),
            Self::Spanish => (0.16, 0.2, 0.18, 0.28, 0.42),
            Self::Craftsman => (0.08, 0.3, 0.4, 0.12, 0.06),
            Self::Ranch => (0.2, 0.36, 0.2, 0.14, 0.06),
            Self::Cottage => (0.12, 0.18, 0.52, 0.08, 0.16),
            Self::Traditional => (0.42, 0.18, 0.32, 0.02, 0.04),
            Self::Contemporary => (0.3, 0.06, 0.04, 0.5, 0.05),
            Self::Deco | Self::MidCentury => (0.24, 0.22, 0.12, 0.28, 0.14),
        };
        Garden {
            hedge,
            shrubs,
            flowers,
            dry,
            climber,
        }
    }

    /// What a building in it looks like. `None` for a plain one.
    pub(crate) fn look(self) -> Option<&'static Look> {
        match self {
            Self::Plain => None,
            Self::Spanish => Some(&SPANISH),
            Self::Craftsman => Some(&CRAFTSMAN),
            Self::Ranch => Some(&RANCH),
            Self::Cottage => Some(&COTTAGE),
            Self::Traditional => Some(&TRADITIONAL),
            Self::Contemporary => Some(&CONTEMPORARY),
            Self::Deco => Some(&DECO),
            Self::MidCentury => Some(&MID_CENTURY),
        }
    }
}

impl Look {
    /// The front of one of its buildings, by a number from 0 to 1.
    pub(crate) fn front(&self, draw: f64) -> Front {
        let (often, share, else_front) = self.fronts;
        if draw < share { often } else { else_front }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_style_is_found_by_its_name_and_its_number() {
        for style in Style::ALL {
            assert_eq!(Style::named(style.name()), Some(style));
            assert_eq!(Style::from_code(style.code()), Some(style));
            assert_eq!(style.look().is_none(), style == Style::Plain);
            let garden = style.garden();
            let all = garden.hedge + garden.shrubs + garden.flowers + garden.dry;
            assert!((0.5..=1.0).contains(&all), "{style:?} {all}");
        }
        assert_eq!(Style::named("gothic"), None);
        assert_eq!(Style::from_code(200), None);
    }

    #[test]
    fn every_look_has_paints_for_what_every_house_has() {
        for look in Style::ALL.iter().filter_map(|style| style.look()) {
            assert!(!look.doors.is_empty() && !look.garages.is_empty());
            assert!(!look.chimneys.is_empty());
            assert!((0.0..=1.0).contains(&look.porch.1));
            assert!((0.05..1.0).contains(&look.eaves_m.0));
        }
    }
}
