//! What stands in the rooms of a house somebody lives in.
//!
//! The map knows nothing of it, so it is ours: a bed, a wardrobe, a kitchen
//! counter, a table, a sofa and a bookcase, each with its back to a wall with room for it, the
//! same for everybody who holds the same tile. They are solid.

use crate::home::holes_on;
use crate::mesh::{BuiltMesh, Hole, Site, linear};
use crate::on_tops::on_top_of;
use ow_math::polygon::holds_point;
use ow_math::{SeededRng, hypot};
use ow_props::Prop;

/// A place in metres east and north of a building's first corner.
type Plan = (f64, f64);

/// A box that is a part of a piece of furniture. Seen by whoever stands before it with its
/// wall behind it, it goes from right to left, from its back towards them, and up from the
/// floor, all in metres from the piece's right end at its back.
struct Part {
    across_m: (f64, f64),
    out_m: (f64, f64),
    up_m: (f64, f64),
    /// Its colour, as sRGB.
    color: [u8; 3],
}

/// A piece of furniture.
struct Piece {
    /// Along the wall and out from it, in metres. All its parts are within.
    size_m: (f64, f64),
    /// How far its back is from the inside of the wall, in metres.
    off_wall_m: f64,
    /// What it is to whoever walks into it.
    parts: &'static [Part],
    /// How it looks, with its main colour as sRGB.
    model: (Prop, [u8; 3]),
    /// How else it looks in some homes. These are as large.
    others: &'static [(Prop, [u8; 3])],
}

const fn part(across_m: (f64, f64), out_m: (f64, f64), up_m: (f64, f64), color: [u8; 3]) -> Part {
    Part {
        across_m,
        out_m,
        up_m,
        color,
    }
}

const PLASTER: [u8; 3] = [222, 218, 210];
const PINE: [u8; 3] = [166, 120, 74];
const WALNUT: [u8; 3] = [118, 84, 56];
const DARK_WALNUT: [u8; 3] = [84, 58, 40];
const LINEN: [u8; 3] = [232, 228, 218];
const BLANKET: [u8; 3] = [104, 138, 164];
const CUPBOARD: [u8; 3] = [214, 210, 200];
const STONE: [u8; 3] = [92, 90, 88];
const STEEL: [u8; 3] = [168, 172, 176];
const BLACK: [u8; 3] = [34, 34, 36];
const SOFA: [u8; 3] = [112, 118, 96];
const CUSHION: [u8; 3] = [136, 142, 116];

/// A bed, its head to the wall.
const BED: [Part; 7] = [
    part((0.0, 1.5), (0.0, 0.06), (0.0, 1.0), WALNUT),
    part((0.0, 1.5), (0.06, 2.0), (0.0, 0.26), WALNUT),
    part((0.04, 1.46), (0.06, 1.96), (0.26, 0.46), LINEN),
    part((0.02, 1.48), (0.62, 1.98), (0.28, 0.52), BLANKET),
    part((0.02, 1.48), (0.62, 0.86), (0.52, 0.55), LINEN),
    part((0.12, 0.7), (0.12, 0.5), (0.46, 0.58), LINEN),
    part((0.8, 1.38), (0.12, 0.5), (0.46, 0.58), LINEN),
];
/// A wardrobe with two doors.
const WARDROBE: [Part; 5] = [
    part((0.0, 1.6), (0.0, 0.56), (0.0, 2.0), DARK_WALNUT),
    part((0.03, 0.79), (0.56, 0.59), (0.1, 1.96), WALNUT),
    part((0.81, 1.57), (0.56, 0.59), (0.1, 1.96), WALNUT),
    part((0.72, 0.75), (0.59, 0.6), (0.95, 1.15), STEEL),
    part((0.85, 0.88), (0.59, 0.6), (0.95, 1.15), STEEL),
];
/// A kitchen counter with a hob and a sink, and cupboards over it.
const KITCHEN: [Part; 12] = [
    part((0.0, 2.4), (0.0, 0.54), (0.0, 0.86), WALNUT),
    part((0.0, 2.4), (0.0, 0.6), (0.86, 0.9), STONE),
    part((0.02, 0.59), (0.54, 0.57), (0.1, 0.84), CUPBOARD),
    part((0.61, 1.19), (0.54, 0.57), (0.1, 0.84), CUPBOARD),
    part((1.21, 1.79), (0.54, 0.57), (0.1, 0.84), STEEL),
    part((1.81, 2.38), (0.54, 0.57), (0.1, 0.84), CUPBOARD),
    part((1.24, 1.76), (0.08, 0.52), (0.9, 0.91), BLACK),
    part((0.3, 0.86), (0.12, 0.5), (0.9, 0.905), STEEL),
    part((0.56, 0.59), (0.05, 0.08), (0.9, 1.15), STEEL),
    part((0.56, 0.59), (0.08, 0.24), (1.12, 1.15), STEEL),
    part((0.0, 1.19), (0.0, 0.32), (1.45, 2.1), CUPBOARD),
    part((1.8, 2.4), (0.0, 0.32), (1.45, 2.1), CUPBOARD),
];
/// A small bathroom of its own walls: those, a shower with its screen, a basin and a toilet.
const BATHROOM: [Part; 12] = [
    part((0.0, 0.08), (0.0, 1.9), (0.0, 2.15), PLASTER),
    part((2.22, 2.3), (0.0, 1.9), (0.0, 2.15), PLASTER),
    part((0.08, 0.3), (1.82, 1.9), (0.0, 2.15), PLASTER),
    part((1.1, 2.22), (1.82, 1.9), (0.0, 2.15), PLASTER),
    part((0.3, 1.1), (1.82, 1.9), (2.0, 2.15), PLASTER),
    part((0.0, 2.3), (0.0, 1.9), (2.15, 2.2), PLASTER),
    part((0.21, 0.59), (0.01, 0.2), (0.0, 0.81), CUPBOARD),
    part((0.21, 0.59), (0.2, 0.63), (0.0, 0.43), CUPBOARD),
    part((0.72, 1.27), (0.01, 0.41), (0.72, 0.84), CUPBOARD),
    part((0.9, 1.1), (0.07, 0.27), (0.0, 0.72), CUPBOARD),
    part((1.42, 2.22), (0.0, 0.81), (0.0, 0.09), CUPBOARD),
    part((1.39, 1.41), (0.0, 0.81), (0.08, 1.92), STEEL),
];
/// A table with a bowl on it.
const TABLE: [Part; 6] = [
    part((0.0, 1.4), (0.0, 0.8), (0.71, 0.75), PINE),
    part((0.05, 0.11), (0.05, 0.11), (0.0, 0.71), PINE),
    part((1.29, 1.35), (0.05, 0.11), (0.0, 0.71), PINE),
    part((1.29, 1.35), (0.69, 0.75), (0.0, 0.71), PINE),
    part((0.05, 0.11), (0.69, 0.75), (0.0, 0.71), PINE),
    part((0.58, 0.82), (0.28, 0.52), (0.75, 0.83), BLANKET),
];
/// A sofa.
const COUCH: [Part; 6] = [
    part((0.0, 1.9), (0.0, 0.22), (0.08, 0.82), SOFA),
    part((0.0, 1.9), (0.22, 0.85), (0.08, 0.28), SOFA),
    part((0.0, 0.18), (0.22, 0.85), (0.28, 0.6), SOFA),
    part((1.72, 1.9), (0.22, 0.85), (0.28, 0.6), SOFA),
    part((0.2, 0.94), (0.22, 0.84), (0.28, 0.44), CUSHION),
    part((0.96, 1.7), (0.22, 0.84), (0.28, 0.44), CUSHION),
];
/// A bookcase with some books in it.
const BOOKCASE: [Part; 14] = [
    part((0.0, 1.0), (0.0, 0.03), (0.0, 1.8), DARK_WALNUT),
    part((0.0, 0.03), (0.03, 0.3), (0.0, 1.8), WALNUT),
    part((0.97, 1.0), (0.03, 0.3), (0.0, 1.8), WALNUT),
    part((0.03, 0.97), (0.03, 0.3), (0.0, 0.08), WALNUT),
    part((0.03, 0.97), (0.03, 0.29), (0.48, 0.51), WALNUT),
    part((0.03, 0.97), (0.03, 0.29), (0.91, 0.94), WALNUT),
    part((0.03, 0.97), (0.03, 0.29), (1.34, 1.37), WALNUT),
    part((0.03, 0.97), (0.03, 0.3), (1.77, 1.8), WALNUT),
    part((0.06, 0.4), (0.05, 0.25), (0.51, 0.8), [142, 52, 46]),
    part((0.4, 0.7), (0.05, 0.22), (0.51, 0.76), [44, 78, 112]),
    part((0.3, 0.8), (0.05, 0.24), (0.94, 1.2), [58, 104, 82]),
    part((0.8, 0.95), (0.05, 0.2), (0.94, 1.24), [206, 166, 72]),
    part((0.06, 0.34), (0.05, 0.23), (1.37, 1.63), [222, 214, 196]),
    part((0.55, 0.85), (0.05, 0.28), (0.08, 0.36), [120, 92, 66]),
];

/// Which storey of a home a room is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Story {
    /// The only one.
    All,
    /// The one with the front door, with others over it.
    Ground,
    /// One over that.
    Upper,
}

impl Story {
    /// What stands there, the first the farthest from the door.
    fn pieces(self) -> impl Iterator<Item = &'static Piece> {
        let numbers: &[usize] = match self {
            Self::All => &[0, 2, 6, 1, 3, 4, 5],
            Self::Ground => &[2, 3, 4, 5],
            Self::Upper => &[0, 6, 1, 5],
        };
        numbers.iter().filter_map(|number| PIECES.get(*number))
    }

    /// What stands there besides, the first of them chosen by the home's own number.
    fn more(self, seed: u64) -> impl Iterator<Item = &'static Piece> {
        let more: &'static [Piece] = match self {
            Self::All | Self::Ground => &MORE_BELOW,
            Self::Upper => &MORE_ABOVE,
        };
        let rarer: &'static [Piece] = match self {
            Self::All | Self::Ground => &RARER_BELOW,
            Self::Upper => &RARER_ABOVE,
        };
        let mut rng = SeededRng::new(seed);
        let (from, rarer_from) = (rng.index(more.len()), rng.index(rarer.len()));
        // By turns one that most homes have and one that few do.
        let count = more.len().max(rarer.len());
        let mut others = rarer.iter().cycle().skip(rarer_from).take(rarer.len());
        let mut usual = more.iter().cycle().skip(from).take(more.len());
        (0..count).flat_map(move |_| [usual.next(), others.next()].into_iter().flatten())
    }
}

/// What a home has, the first the farthest from its door.
const PIECES: [Piece; 7] = [
    Piece {
        size_m: (1.5, 2.0),
        off_wall_m: 0.02,
        parts: &BED,
        model: (Prop::Bed, BLANKET),
        others: &[
            (Prop::SoftBed, [150, 142, 132]),
            (Prop::BrassBed, [156, 82, 74]),
            (Prop::Bed, [122, 142, 112]),
            (Prop::SoftBed, [82, 98, 122]),
            (Prop::BrassBed, [96, 118, 156]),
            (Prop::SlatBed, [66, 104, 132]),
            (Prop::SlatBed, [176, 132, 92]),
        ],
    },
    Piece {
        size_m: (1.6, 0.6),
        off_wall_m: 0.02,
        parts: &WARDROBE,
        model: (Prop::Wardrobe, WALNUT),
        others: &[
            (Prop::Wardrobe, PINE),
            (Prop::Wardrobe, CUPBOARD),
            (Prop::MirrorWardrobe, [226, 222, 214]),
            (Prop::MirrorWardrobe, WALNUT),
        ],
    },
    Piece {
        size_m: (2.4, 0.6),
        off_wall_m: 0.02,
        parts: &KITCHEN,
        model: (Prop::Kitchen, CUPBOARD),
        others: &[
            (Prop::Kitchen, [112, 134, 122]),
            (Prop::Kitchen, PINE),
            (Prop::Kitchen, [88, 104, 124]),
            (Prop::FarmKitchen, [96, 122, 106]),
            (Prop::FarmKitchen, [212, 204, 188]),
        ],
    },
    Piece {
        size_m: (1.4, 0.8),
        off_wall_m: 1.0,
        parts: &TABLE,
        model: (Prop::DiningTable, PINE),
        others: &[
            (Prop::RoundTable, WALNUT),
            (Prop::DiningTable, WALNUT),
            (Prop::RoundTable, [214, 206, 192]),
            (Prop::GlassTable, STEEL),
            (Prop::BenchTable, PINE),
            (Prop::BenchTable, WALNUT),
        ],
    },
    Piece {
        size_m: (1.9, 0.85),
        off_wall_m: 0.05,
        parts: &COUCH,
        model: (Prop::Couch, SOFA),
        others: &[
            (Prop::LeatherSofa, [118, 70, 44]),
            (Prop::SlimSofa, [84, 110, 130]),
            (Prop::Couch, [146, 92, 74]),
            (Prop::SlimSofa, [176, 146, 84]),
            (Prop::LeatherSofa, [58, 50, 48]),
            (Prop::ButtonSofa, [62, 118, 112]),
            (Prop::WickerSofa, [204, 196, 180]),
            (Prop::ButtonSofa, [142, 62, 70]),
        ],
    },
    Piece {
        size_m: (1.0, 0.3),
        off_wall_m: 0.02,
        parts: &BOOKCASE,
        model: (Prop::Bookcase, WALNUT),
        others: &[
            (Prop::OpenShelves, PINE),
            (Prop::Bookcase, [206, 198, 184]),
            (Prop::OpenShelves, DARK_WALNUT),
            (Prop::ChinaCabinet, WALNUT),
            (Prop::ChinaCabinet, [214, 206, 192]),
        ],
    },
    Piece {
        size_m: (2.3, 1.9),
        off_wall_m: 0.0,
        parts: &BATHROOM,
        model: (Prop::Bathroom, PLASTER),
        others: &[],
    },
];

/// A piece that is one box to whoever walks into it.
const fn boxed(
    prop: Prop,
    size_m: (f64, f64),
    parts: &'static [Part],
    others: &'static [(Prop, [u8; 3])],
) -> Piece {
    let color = match parts {
        [first, ..] => first.color,
        [] => WALNUT,
    };
    Piece {
        size_m,
        off_wall_m: 0.03,
        parts,
        model: (prop, color),
        others,
    }
}

const TELEVISION: [Part; 2] = [
    part((0.0, 1.5), (0.0, 0.42), (0.0, 0.47), WALNUT),
    part((0.15, 1.35), (0.15, 0.3), (0.47, 1.16), BLACK),
];
const HEARTH: [Part; 1] = [part((0.0, 1.5), (0.0, 0.4), (0.0, 1.22), CUPBOARD)];
const FRIDGE: [Part; 1] = [part((0.0, 0.75), (0.0, 0.72), (0.0, 1.78), CUPBOARD)];
const WASHER: [Part; 1] = [part((0.0, 0.6), (0.0, 0.6), (0.0, 0.85), CUPBOARD)];
const EASY_CHAIR: [Part; 2] = [
    part((0.0, 0.76), (0.0, 0.3), (0.0, 1.15), SOFA),
    part((0.0, 0.76), (0.3, 0.75), (0.0, 0.45), SOFA),
];
const DRAWERS: [Part; 1] = [part((0.0, 1.05), (0.0, 0.48), (0.0, 0.94), WALNUT)];
const DESK: [Part; 2] = [
    part((0.0, 1.2), (0.0, 0.5), (0.0, 0.76), WALNUT),
    part((0.35, 0.85), (0.5, 0.84), (0.0, 0.45), PINE),
];
const LAMP: [Part; 2] = [
    part((0.08, 0.32), (0.08, 0.32), (0.0, 1.2), [196, 164, 112]),
    part((0.0, 0.4), (0.0, 0.4), (1.2, 1.55), [196, 164, 112]),
];
const TUB: [Part; 1] = [part((0.2, 0.5), (0.2, 0.5), (0.0, 0.9), [152, 96, 70])];
const LAUNDRY: [Part; 1] = [part((0.0, 0.42), (0.0, 0.5), (0.0, 0.5), PINE)];

/// What there is besides where there is still room for it: below, and upstairs.
const MORE_BELOW: [Piece; 7] = [
    boxed(
        Prop::TelevisionStand,
        (1.5, 0.42),
        &TELEVISION,
        &[
            (Prop::TelevisionStand, PINE),
            (Prop::TelevisionStand, BLACK),
        ],
    ),
    boxed(
        Prop::Refrigerator,
        (0.75, 0.72),
        &FRIDGE,
        &[
            (Prop::Refrigerator, STEEL),
            (Prop::Refrigerator, [142, 178, 172]),
        ],
    ),
    boxed(
        Prop::WingChair,
        (0.76, 0.75),
        &EASY_CHAIR,
        &[
            (Prop::WingChair, [150, 72, 58]),
            (Prop::WingChair, [186, 158, 104]),
        ],
    ),
    boxed(
        Prop::Fireplace,
        (1.5, 0.4),
        &HEARTH,
        &[
            (Prop::Fireplace, [150, 84, 66]),
            (Prop::Fireplace, [156, 150, 140]),
        ],
    ),
    boxed(
        Prop::FloorLamp,
        (0.4, 0.4),
        &LAMP,
        &[
            (Prop::FloorLamp, [186, 92, 72]),
            (Prop::FloorLamp, [222, 214, 196]),
        ],
    ),
    boxed(
        Prop::Fern,
        (0.7, 0.7),
        &TUB,
        &[
            (Prop::PottedPlant, [68, 118, 62]),
            (Prop::Fern, [206, 200, 188]),
        ],
    ),
    boxed(Prop::WashingMachine, (0.6, 0.61), &WASHER, &[]),
];
const MORE_ABOVE: [Piece; 6] = [
    boxed(
        Prop::ChestOfDrawers,
        (1.05, 0.49),
        &DRAWERS,
        &[
            (Prop::ChestOfDrawers, CUPBOARD),
            (Prop::ChestOfDrawers, PINE),
        ],
    ),
    boxed(
        Prop::WritingDesk,
        (1.2, 0.84),
        &DESK,
        &[(Prop::WritingDesk, PINE), (Prop::WritingDesk, CUPBOARD)],
    ),
    boxed(
        Prop::WingChair,
        (0.76, 0.75),
        &EASY_CHAIR,
        &[(Prop::WingChair, [96, 114, 146])],
    ),
    boxed(
        Prop::FloorLamp,
        (0.4, 0.4),
        &LAMP,
        &[(Prop::FloorLamp, [222, 214, 196])],
    ),
    boxed(Prop::LaundryBasket, (0.42, 0.5), &LAUNDRY, &[]),
    boxed(
        Prop::Fern,
        (0.7, 0.7),
        &TUB,
        &[(Prop::Fern, [206, 200, 188])],
    ),
];
const BUFFET: [Part; 1] = [part((0.0, 1.5), (0.0, 0.44), (0.0, 0.9), WALNUT)];
const BAR: [Part; 1] = [part((0.0, 0.75), (0.0, 0.45), (0.0, 0.85), [184, 156, 92])];
const TALL_CLOCK: [Part; 1] = [part((0.0, 0.5), (0.0, 0.3), (0.0, 2.05), DARK_WALNUT)];
const STOVE: [Part; 1] = [part((0.0, 0.58), (0.0, 0.48), (0.0, 1.9), BLACK)];
const COOKER: [Part; 1] = [part((0.0, 0.6), (0.0, 0.63), (0.0, 0.92), CUPBOARD)];
const DRYER: [Part; 1] = [part((0.0, 0.6), (0.0, 0.63), (0.0, 0.86), CUPBOARD)];
const FOR_CATS: [Part; 1] = [part(
    (0.05, 0.62),
    (0.03, 0.48),
    (0.0, 1.35),
    [186, 170, 146],
)];
const LONG_CHAIR: [Part; 2] = [
    part((0.0, 0.91), (0.0, 0.45), (0.0, 1.05), [126, 92, 68]),
    part((0.0, 0.91), (0.45, 1.24), (0.0, 0.5), [126, 92, 68]),
];
const SOFT_SEAT: [Part; 1] = [part((0.05, 0.76), (0.05, 0.76), (0.0, 0.5), [182, 92, 62])];
const SHOES: [Part; 1] = [part((0.0, 0.86), (0.0, 0.32), (0.0, 0.55), PINE)];
const TALL_CHAIR: [Part; 1] = [part((0.0, 0.5), (0.0, 0.58), (0.0, 1.0), CUPBOARD)];
const TALL_PLANT: [Part; 1] = [part((0.2, 0.5), (0.15, 0.45), (0.0, 1.3), [178, 124, 88])];
const CAGE: [Part; 1] = [part(
    (0.02, 0.38),
    (0.02, 0.38),
    (0.0, 1.45),
    [184, 156, 92],
)];
const FAN: [Part; 1] = [part((0.02, 0.42), (0.02, 0.38), (0.0, 1.2), CUPBOARD)];
const DRESSER: [Part; 1] = [part((0.0, 1.0), (0.0, 0.42), (0.0, 1.4), CUPBOARD)];
const SEWING: [Part; 1] = [part((0.0, 0.9), (0.0, 0.43), (0.0, 0.8), WALNUT)];
const IRONING: [Part; 1] = [part((0.0, 1.26), (0.0, 0.34), (0.0, 0.95), [88, 122, 156])];
const CHEST: [Part; 1] = [part((0.0, 0.76), (0.0, 0.48), (0.0, 0.5), [88, 148, 176])];
const DOLLS: [Part; 1] = [part((0.0, 0.74), (0.0, 0.36), (0.0, 0.8), [208, 164, 172])];
const HORSE: [Part; 1] = [part((0.0, 0.3), (0.0, 0.9), (0.0, 0.8), [198, 172, 134])];
const ON_A_STAND: [Part; 1] = [part((0.0, 0.32), (0.0, 0.31), (0.0, 0.95), [172, 52, 46])];
const SCREENS: [Part; 1] = [part((0.0, 1.76), (0.0, 0.18), (0.0, 1.76), [196, 176, 146])];
const SMALL_TABLES: [Part; 1] = [part((0.0, 1.1), (0.0, 0.72), (0.0, 0.6), WALNUT)];
const BIG_FIDDLE: [Part; 1] = [part((0.0, 0.5), (0.0, 0.45), (0.0, 1.4), [150, 84, 42])];
const HARP: [Part; 1] = [part((0.0, 0.36), (0.0, 0.9), (0.0, 1.6), [196, 160, 80])];
const WINES: [Part; 1] = [part((0.0, 0.6), (0.0, 0.6), (0.0, 1.2), [46, 46, 50])];
const CUSHIONS: [Part; 1] = [part((0.0, 1.1), (0.0, 1.1), (0.0, 0.4), [150, 124, 170])];
const TOY_COOKER: [Part; 1] = [part((0.0, 0.74), (0.0, 0.34), (0.0, 1.0), [196, 124, 140])];
const TIPI: [Part; 1] = [part((0.0, 1.0), (0.0, 1.0), (0.0, 1.5), [226, 220, 206])];
const CHANGING: [Part; 1] = [part((0.0, 0.88), (0.0, 0.5), (0.0, 0.95), [222, 218, 210])];
const PEN: [Part; 1] = [part((0.0, 1.15), (0.0, 1.15), (0.0, 0.65), PINE)];
const PLAYER_SEAT: [Part; 1] = [part((0.0, 0.7), (0.0, 0.7), (0.0, 1.3), [192, 48, 48])];
const TWO_SEATS: [Part; 1] = [part((0.0, 1.14), (0.0, 0.5), (0.0, 0.6), WALNUT)];
const BOTTLES: [Part; 1] = [part((0.0, 1.0), (0.0, 0.42), (0.0, 1.5), DARK_WALNUT)];
const LEANS: [Part; 1] = [part((0.0, 0.74), (0.0, 0.5), (0.0, 1.85), WALNUT)];
const CUBES: [Part; 1] = [part((0.0, 1.5), (0.0, 0.36), (0.0, 1.45), CUPBOARD)];
const LONG_SEAT: [Part; 1] = [part((0.0, 0.66), (0.0, 1.7), (0.0, 0.55), [116, 64, 84])];
const HANGS: [Part; 1] = [part((0.05, 0.95), (0.05, 1.0), (0.0, 1.9), [188, 156, 112])];
const LOW_TABLE: [Part; 1] = [part((0.0, 1.3), (0.0, 0.88), (0.0, 0.52), PINE)];
const CRATE: [Part; 1] = [part((0.0, 0.7), (0.0, 1.0), (0.0, 0.7), BLACK)];
const TRAY: [Part; 1] = [part((0.0, 0.6), (0.0, 0.7), (0.0, 0.42), CUPBOARD)];
const GAME: [Part; 1] = [part((0.0, 0.7), (0.0, 1.36), (0.0, 1.5), [162, 48, 54])];
const ROUND_TABLE: [Part; 1] = [part((0.1, 1.38), (0.1, 1.38), (0.0, 0.8), [44, 122, 84])];
const JIGSAW: [Part; 1] = [part((0.0, 1.2), (0.0, 0.84), (0.0, 0.76), WALNUT)];
const RAILWAY: [Part; 1] = [part((0.0, 1.9), (0.0, 1.1), (0.0, 0.85), [96, 128, 72])];
const LOW_BENCH: [Part; 1] = [part((0.0, 1.0), (0.0, 0.34), (0.0, 0.5), WALNUT)];
const DRYING: [Part; 1] = [part((0.0, 1.02), (0.0, 0.7), (0.0, 0.96), CUPBOARD)];
const BICYCLE: [Part; 1] = [part((0.1, 0.4), (0.0, 0.84), (0.2, 2.2), [184, 56, 48])];
const SPORTS: [Part; 1] = [part((0.0, 1.14), (0.0, 0.42), (0.0, 1.8), BLACK)];
const COUCH_BED: [Part; 1] = [part((0.0, 2.0), (0.0, 1.0), (0.0, 0.55), WALNUT)];
const BATH: [Part; 1] = [part((0.0, 0.84), (0.0, 0.48), (0.0, 0.9), [138, 186, 202])];
const BOUNCER: [Part; 1] = [part((0.0, 0.44), (0.0, 0.66), (0.0, 0.5), [204, 214, 190])];
const ARCH: [Part; 1] = [part((0.0, 1.0), (0.0, 1.0), (0.0, 0.5), [212, 200, 172])];
const THEATRE: [Part; 1] = [part((0.0, 1.0), (0.0, 0.54), (0.0, 1.65), [196, 62, 54])];
const BALLS: [Part; 1] = [part((0.0, 1.4), (0.0, 1.2), (0.0, 0.35), [146, 200, 228])];
const SMALL_CAGE: [Part; 1] = [part((0.0, 0.6), (0.0, 0.36), (0.0, 0.46), [120, 168, 208])];
const RACER: [Part; 1] = [part((0.0, 1.0), (0.0, 1.6), (0.0, 1.1), BLACK)];
const HIGH_DESK: [Part; 1] = [part((0.0, 1.4), (0.0, 0.68), (0.0, 1.1), WALNUT)];

const CURVED_SOFA: [Part; 1] = [part((0.0, 2.94), (0.0, 1.28), (0.0, 0.74), [86, 118, 108])];
const VELVET_ARMCHAIR: [Part; 1] = [part((0.0, 0.84), (0.0, 0.78), (0.0, 1.01), [40, 86, 84])];
const WINDOW_SEAT: [Part; 1] = [part((0.0, 1.59), (0.0, 0.49), (0.0, 0.84), CUPBOARD)];
const BENCH_WITH_BASKETS: [Part; 1] = [part((0.0, 1.09), (0.0, 0.37), (0.0, 0.52), PINE)];
const TRIPOD_LAMP: [Part; 1] = [part((0.0, 0.54), (0.0, 0.54), (0.0, 1.45), WALNUT)];
const PAPER_GLOBE_LAMP: [Part; 1] = [part((0.0, 0.32), (0.0, 0.32), (0.0, 1.22), BLACK)];
const BRANCH_COAT_STAND: [Part; 1] = [part((0.0, 0.51), (0.0, 0.51), (0.0, 1.78), PINE)];
const THREE_TIER_PLANT_STAND: [Part; 1] = [part((0.0, 0.93), (0.0, 0.36), (0.0, 1.27), BLACK)];
const TALL_THIN_SHELF: [Part; 1] = [part((0.0, 0.42), (0.0, 0.27), (0.0, 1.79), WALNUT)];
const CAT_ON_A_CUSHION: [Part; 1] = [part((0.0, 0.82), (0.0, 0.66), (0.0, 0.12), [122, 98, 126])];
const ROBOT_VACUUM_DOCK: [Part; 1] = [part((0.0, 0.35), (0.0, 0.46), (0.0, 0.13), BLACK)];
const GUITAR_ON_STAND: [Part; 1] = [part((0.0, 0.79), (0.0, 0.41), (0.0, 1.11), [176, 108, 52])];
const YOGA_CORNER: [Part; 1] = [part((0.0, 1.16), (0.0, 0.76), (0.0, 0.60), [120, 98, 150])];
const HOME_OFFICE_PRINTER_STAND: [Part; 1] = [part((0.0, 0.69), (0.0, 0.56), (0.0, 0.94), WALNUT)];
const TOY_SHELF: [Part; 1] = [part((0.0, 1.22), (0.0, 0.33), (0.0, 0.99), PINE)];

const TALL_CUPBOARD_OF_BOOKS: [Part; 1] =
    [part((0.0, 1.5), (0.0, 0.606), (0.0, 2.1), [173, 139, 105])];
const CORNER_FOR_A_RECORD_PLAYER: [Part; 1] =
    [part((0.0, 1.2), (0.0, 0.38), (0.0, 0.91), [188, 149, 111])];
const TABLE_FOR_A_PUZZLE: [Part; 1] = [part((0.0, 0.8), (0.0, 0.8), (0.0, 0.571), [177, 149, 118])];
const CABINET_OF_CURIOSITIES: [Part; 1] =
    [part((0.0, 0.86), (0.0, 0.4), (0.0, 1.76), [149, 118, 89])];
const BATH_OF_PLANTS: [Part; 1] = [part((0.0, 1.13), (0.0, 0.3), (0.0, 1.03), [206, 203, 194])];
const KITCHEN_CART: [Part; 1] = [part(
    (0.0, 0.89),
    (0.0, 0.48),
    (0.0, 0.989),
    [188, 158, 124],
)];
const SOFA_FOR_A_DOG: [Part; 1] = [part((0.0, 0.88), (0.0, 0.58), (0.0, 0.39), [188, 149, 118])];
const PAINTING_BY_THE_WINDOW: [Part; 1] =
    [part((0.0, 1.1), (0.0, 0.599), (0.0, 1.61), [177, 144, 105])];
const HOUSE_OF_BLANKETS: [Part; 1] = [part((0.0, 1.76), (0.0, 1.0), (0.0, 0.93), [188, 124, 134])];
const SMALL_DESK_WITH_CRAYONS: [Part; 1] =
    [part((0.0, 1.49), (0.0, 0.54), (0.0, 0.661), [236, 206, 97])];
const BASKET_OF_SOFT_TOYS: [Part; 1] = [part(
    (0.0, 0.54),
    (0.0, 0.54),
    (0.0, 0.695),
    [197, 162, 118],
)];
const CHEST_AT_THE_FOOT_OF_A_BED: [Part; 1] =
    [part((0.0, 1.1), (0.0, 0.451), (0.0, 0.62), [162, 124, 89])];
const CHAIR_HEAPED_WITH_CLOTHES: [Part; 1] =
    [part((0.0, 0.44), (0.0, 0.51), (0.0, 0.57), [173, 139, 105])];
const FOLDING_TABLE_WITH_A_MACHINE: [Part; 1] =
    [part((0.0, 1.2), (0.0, 0.57), (0.0, 1.12), [236, 236, 236])];
const LADDER_WITH_TOWELS: [Part; 1] = [part(
    (0.0, 0.478),
    (0.0, 0.378),
    (0.0, 1.71),
    [197, 170, 134],
)];
const BED_LIKE_A_CAR: [Part; 1] = [part((0.0, 1.07), (0.0, 1.96), (0.0, 0.5), [212, 56, 48])];
const SHELF_OF_SMALL_DOLLS: [Part; 1] =
    [part((0.0, 1.0), (0.0, 0.26), (0.0, 0.9), [229, 173, 188])];
const LADDER_OF_GROWING: [Part; 1] = [part(
    (0.0, 0.28),
    (0.0, 0.064),
    (0.0, 1.73),
    [236, 218, 170],
)];
const CLIMBING_WALL_FOR_A_ROOM: [Part; 1] =
    [part((0.0, 1.3), (0.0, 0.725), (0.0, 2.0), [212, 181, 139])];

/// What only some homes have besides, below and upstairs.
const RARER_BELOW: [Piece; 62] = [
    boxed(
        Prop::Sideboard,
        (1.5, 0.44),
        &BUFFET,
        &[(Prop::Sideboard, [208, 198, 180])],
    ),
    boxed(Prop::GrandfatherClock, (0.5, 0.31), &TALL_CLOCK, &[]),
    boxed(
        Prop::CatTree,
        (0.67, 0.51),
        &FOR_CATS,
        &[(Prop::CatTree, [120, 132, 146])],
    ),
    boxed(
        Prop::BarCart,
        (0.75, 0.45),
        &BAR,
        &[(Prop::BarCart, [128, 132, 138])],
    ),
    boxed(
        Prop::RubberPlant,
        (0.72, 0.62),
        &TALL_PLANT,
        &[
            (Prop::SnakePlant, [218, 212, 200]),
            (Prop::RubberPlant, [72, 92, 110]),
        ],
    ),
    boxed(Prop::WoodStove, (0.58, 0.48), &STOVE, &[]),
    boxed(
        Prop::Recliner,
        (0.91, 1.24),
        &LONG_CHAIR,
        &[(Prop::Recliner, [70, 82, 96])],
    ),
    boxed(
        Prop::Cooker,
        (0.6, 0.635),
        &COOKER,
        &[(Prop::Cooker, [52, 54, 58]), (Prop::Cooker, [168, 58, 50])],
    ),
    boxed(Prop::BirdCage, (0.4, 0.4), &CAGE, &[]),
    boxed(
        Prop::ShoeRack,
        (0.86, 0.32),
        &SHOES,
        &[(Prop::ShoeRack, [118, 84, 56])],
    ),
    boxed(
        Prop::Beanbag,
        (0.81, 0.81),
        &SOFT_SEAT,
        &[(Prop::Beanbag, [74, 112, 128])],
    ),
    boxed(Prop::TumbleDryer, (0.6, 0.633), &DRYER, &[]),
    boxed(Prop::HighChair, (0.51, 0.59), &TALL_CHAIR, &[]),
    boxed(Prop::ElectricFan, (0.44, 0.4), &FAN, &[]),
    boxed(
        Prop::RoomDivider,
        (1.76, 0.2),
        &SCREENS,
        &[(Prop::RoomDivider, [122, 78, 52])],
    ),
    boxed(Prop::NestedTables, (1.14, 0.76), &SMALL_TABLES, &[]),
    boxed(Prop::Cello, (0.5, 0.47), &BIG_FIDDLE, &[]),
    boxed(Prop::Harp, (0.36, 0.94), &HARP, &[]),
    boxed(Prop::WineFridge, (0.6, 0.62), &WINES, &[]),
    boxed(
        Prop::ReadingNook,
        (1.24, 1.24),
        &CUSHIONS,
        &[(Prop::ReadingNook, [88, 132, 128])],
    ),
    boxed(
        Prop::BlanketBox,
        (1.14, 0.55),
        &TWO_SEATS,
        &[(Prop::BlanketBox, [214, 206, 192])],
    ),
    boxed(
        Prop::DrinksCabinet,
        (1.0, 0.47),
        &BOTTLES,
        &[(Prop::DrinksCabinet, [118, 84, 56])],
    ),
    boxed(
        Prop::LadderShelf,
        (0.74, 0.58),
        &LEANS,
        &[(Prop::LadderShelf, [52, 54, 58])],
    ),
    boxed(
        Prop::CubeShelves,
        (1.5, 0.38),
        &CUBES,
        &[(Prop::CubeShelves, [166, 120, 74])],
    ),
    boxed(
        Prop::ChaiseLongue,
        (0.66, 1.76),
        &LONG_SEAT,
        &[(Prop::ChaiseLongue, [62, 92, 106])],
    ),
    boxed(Prop::HangingChair, (1.0, 1.08), &HANGS, &[]),
    boxed(Prop::TrainTable, (1.3, 0.9), &LOW_TABLE, &[]),
    boxed(Prop::DogCrate, (0.7, 1.02), &CRATE, &[]),
    boxed(
        Prop::CatLitterBox,
        (0.61, 0.72),
        &TRAY,
        &[(Prop::CatLitterBox, [120, 168, 208])],
    ),
    boxed(
        Prop::PinballMachine,
        (0.7, 1.38),
        &GAME,
        &[(Prop::PinballMachine, [52, 84, 148])],
    ),
    boxed(Prop::PokerTable, (1.48, 1.48), &ROUND_TABLE, &[]),
    boxed(Prop::JigsawTable, (1.2, 0.85), &JIGSAW, &[]),
    boxed(Prop::ModelRailway, (1.9, 1.1), &RAILWAY, &[]),
    boxed(
        Prop::ShoeBench,
        (1.0, 0.36),
        &LOW_BENCH,
        &[(Prop::ShoeBench, [214, 206, 192])],
    ),
    boxed(Prop::ClothesAirer, (1.02, 0.72), &DRYING, &[]),
    boxed(
        Prop::BicycleHook,
        (0.5, 0.88),
        &BICYCLE,
        &[(Prop::BicycleHook, [62, 118, 168])],
    ),
    boxed(Prop::SportsRack, (1.14, 0.44), &SPORTS, &[]),
    boxed(
        Prop::CurvedSofa,
        (2.95, 1.29),
        &CURVED_SOFA,
        &[(Prop::CurvedSofa, [186, 158, 128])],
    ),
    boxed(
        Prop::VelvetArmchair,
        (0.85, 0.79),
        &VELVET_ARMCHAIR,
        &[
            (Prop::VelvetArmchair, [150, 62, 78]),
            (Prop::VelvetArmchair, [196, 150, 62]),
        ],
    ),
    boxed(
        Prop::WindowSeat,
        (1.60, 0.50),
        &WINDOW_SEAT,
        &[(Prop::WindowSeat, PINE)],
    ),
    boxed(
        Prop::BenchWithBaskets,
        (1.10, 0.38),
        &BENCH_WITH_BASKETS,
        &[(Prop::BenchWithBaskets, CUPBOARD)],
    ),
    boxed(
        Prop::TripodLamp,
        (0.55, 0.55),
        &TRIPOD_LAMP,
        &[(Prop::TripodLamp, [222, 214, 196])],
    ),
    boxed(Prop::PaperGlobeLamp, (0.33, 0.33), &PAPER_GLOBE_LAMP, &[]),
    boxed(
        Prop::BranchCoatStand,
        (0.52, 0.52),
        &BRANCH_COAT_STAND,
        &[(Prop::BranchCoatStand, WALNUT)],
    ),
    boxed(
        Prop::ThreeTierPlantStand,
        (0.94, 0.37),
        &THREE_TIER_PLANT_STAND,
        &[(Prop::ThreeTierPlantStand, PINE)],
    ),
    boxed(
        Prop::TallThinShelf,
        (0.43, 0.28),
        &TALL_THIN_SHELF,
        &[(Prop::TallThinShelf, CUPBOARD)],
    ),
    boxed(
        Prop::CatOnACushion,
        (0.83, 0.67),
        &CAT_ON_A_CUSHION,
        &[(Prop::CatOnACushion, [88, 116, 128])],
    ),
    boxed(
        Prop::RobotVacuumDock,
        (0.36, 0.47),
        &ROBOT_VACUUM_DOCK,
        &[(Prop::RobotVacuumDock, CUPBOARD)],
    ),
    boxed(
        Prop::GuitarOnStand,
        (0.80, 0.42),
        &GUITAR_ON_STAND,
        &[(Prop::GuitarOnStand, [44, 44, 48])],
    ),
    boxed(
        Prop::YogaCorner,
        (1.17, 0.77),
        &YOGA_CORNER,
        &[(Prop::YogaCorner, [72, 132, 124])],
    ),
    boxed(
        Prop::HomeOfficePrinterStand,
        (0.70, 0.57),
        &HOME_OFFICE_PRINTER_STAND,
        &[(Prop::HomeOfficePrinterStand, PINE)],
    ),
    boxed(
        Prop::TallCupboardOfBooks,
        (1.5, 0.606),
        &TALL_CUPBOARD_OF_BOOKS,
        &[],
    ),
    boxed(
        Prop::CornerForARecordPlayer,
        (1.2, 0.38),
        &CORNER_FOR_A_RECORD_PLAYER,
        &[],
    ),
    boxed(Prop::TableForAPuzzle, (0.8, 0.8), &TABLE_FOR_A_PUZZLE, &[]),
    boxed(
        Prop::CabinetOfCuriosities,
        (0.86, 0.4),
        &CABINET_OF_CURIOSITIES,
        &[],
    ),
    boxed(Prop::BathOfPlants, (1.13, 0.3), &BATH_OF_PLANTS, &[]),
    boxed(Prop::KitchenCart, (0.89, 0.48), &KITCHEN_CART, &[]),
    boxed(Prop::SofaForADog, (0.88, 0.58), &SOFA_FOR_A_DOG, &[]),
    boxed(
        Prop::PaintingByTheWindow,
        (1.1, 0.599),
        &PAINTING_BY_THE_WINDOW,
        &[],
    ),
    boxed(Prop::HouseOfBlankets, (1.76, 1.0), &HOUSE_OF_BLANKETS, &[]),
    boxed(
        Prop::SmallDeskWithCrayons,
        (1.49, 0.54),
        &SMALL_DESK_WITH_CRAYONS,
        &[],
    ),
    boxed(
        Prop::BasketOfSoftToys,
        (0.54, 0.54),
        &BASKET_OF_SOFT_TOYS,
        &[],
    ),
];
const RARER_ABOVE: [Piece; 50] = [
    boxed(
        Prop::DressingTable,
        (1.0, 0.65),
        &DRESSER,
        &[(Prop::DressingTable, [166, 120, 74])],
    ),
    boxed(
        Prop::ToyChest,
        (0.76, 0.5),
        &CHEST,
        &[(Prop::ToyChest, [196, 92, 78])],
    ),
    boxed(
        Prop::SnakePlant,
        (0.39, 0.39),
        &CAGE,
        &[(Prop::SnakePlant, [96, 118, 128])],
    ),
    boxed(Prop::IroningBoard, (1.27, 0.35), &IRONING, &[]),
    boxed(
        Prop::ElectricGuitar,
        (0.32, 0.315),
        &ON_A_STAND,
        &[
            (Prop::ElectricGuitar, [52, 92, 148]),
            (Prop::ElectricGuitar, [222, 170, 82]),
        ],
    ),
    boxed(Prop::DollHouse, (0.74, 0.36), &DOLLS, &[]),
    boxed(Prop::SewingTable, (0.9, 0.43), &SEWING, &[]),
    boxed(Prop::RockingHorse, (0.31, 0.91), &HORSE, &[]),
    boxed(
        Prop::Beanbag,
        (0.81, 0.81),
        &SOFT_SEAT,
        &[(Prop::Beanbag, [142, 108, 152])],
    ),
    boxed(Prop::ElectricFan, (0.44, 0.4), &FAN, &[]),
    boxed(Prop::ToyKitchen, (0.74, 0.36), &TOY_COOKER, &[]),
    boxed(
        Prop::PlayTipi,
        (1.23, 1.23),
        &TIPI,
        &[(Prop::PlayTipi, [206, 150, 120])],
    ),
    boxed(Prop::ChangingTable, (0.88, 0.52), &CHANGING, &[]),
    boxed(Prop::Playpen, (1.19, 1.19), &PEN, &[]),
    boxed(
        Prop::GamingChair,
        (0.71, 0.73),
        &PLAYER_SEAT,
        &[(Prop::GamingChair, [52, 92, 168])],
    ),
    boxed(Prop::StandingDesk, (1.4, 0.7), &HIGH_DESK, &[]),
    boxed(
        Prop::DayBed,
        (2.02, 1.03),
        &COUCH_BED,
        &[(Prop::DayBed, [222, 218, 210])],
    ),
    boxed(Prop::BabyBath, (0.86, 0.5), &BATH, &[]),
    boxed(Prop::BabyBouncer, (0.46, 0.69), &BOUNCER, &[]),
    boxed(Prop::BabyPlayArch, (1.0, 1.0), &ARCH, &[]),
    boxed(
        Prop::PuppetTheatre,
        (1.03, 0.56),
        &THEATRE,
        &[(Prop::PuppetTheatre, [62, 92, 156])],
    ),
    boxed(Prop::BallPit, (1.43, 1.22), &BALLS, &[]),
    boxed(
        Prop::HamsterCage,
        (0.6, 0.36),
        &SMALL_CAGE,
        &[(Prop::HamsterCage, [206, 120, 130])],
    ),
    boxed(Prop::RacingSeat, (1.0, 1.63), &RACER, &[]),
    boxed(Prop::BlanketBox, (1.14, 0.55), &TWO_SEATS, &[]),
    boxed(Prop::LadderShelf, (0.74, 0.58), &LEANS, &[]),
    boxed(Prop::ClothesAirer, (1.02, 0.72), &DRYING, &[]),
    boxed(Prop::CubeShelves, (1.5, 0.38), &CUBES, &[]),
    boxed(
        Prop::VelvetArmchair,
        (0.85, 0.79),
        &VELVET_ARMCHAIR,
        &[(Prop::VelvetArmchair, [40, 86, 84])],
    ),
    boxed(
        Prop::WindowSeat,
        (1.60, 0.50),
        &WINDOW_SEAT,
        &[(Prop::WindowSeat, CUPBOARD)],
    ),
    boxed(
        Prop::TripodLamp,
        (0.55, 0.55),
        &TRIPOD_LAMP,
        &[(Prop::TripodLamp, WALNUT)],
    ),
    boxed(Prop::PaperGlobeLamp, (0.33, 0.33), &PAPER_GLOBE_LAMP, &[]),
    boxed(
        Prop::ToyShelf,
        (1.23, 0.34),
        &TOY_SHELF,
        &[(Prop::ToyShelf, CUPBOARD)],
    ),
    boxed(
        Prop::GuitarOnStand,
        (0.80, 0.42),
        &GUITAR_ON_STAND,
        &[(Prop::GuitarOnStand, [176, 108, 52])],
    ),
    boxed(
        Prop::YogaCorner,
        (1.17, 0.77),
        &YOGA_CORNER,
        &[(Prop::YogaCorner, [120, 98, 150])],
    ),
    boxed(
        Prop::TallThinShelf,
        (0.43, 0.28),
        &TALL_THIN_SHELF,
        &[(Prop::TallThinShelf, WALNUT)],
    ),
    boxed(
        Prop::CatOnACushion,
        (0.83, 0.67),
        &CAT_ON_A_CUSHION,
        &[(Prop::CatOnACushion, [122, 98, 126])],
    ),
    boxed(
        Prop::HomeOfficePrinterStand,
        (0.70, 0.57),
        &HOME_OFFICE_PRINTER_STAND,
        &[(Prop::HomeOfficePrinterStand, WALNUT)],
    ),
    boxed(
        Prop::ChestAtTheFootOfABed,
        (1.1, 0.451),
        &CHEST_AT_THE_FOOT_OF_A_BED,
        &[],
    ),
    boxed(
        Prop::ChairHeapedWithClothes,
        (0.44, 0.51),
        &CHAIR_HEAPED_WITH_CLOTHES,
        &[],
    ),
    boxed(
        Prop::FoldingTableWithAMachine,
        (1.2, 0.57),
        &FOLDING_TABLE_WITH_A_MACHINE,
        &[],
    ),
    boxed(
        Prop::LadderWithTowels,
        (0.478, 0.378),
        &LADDER_WITH_TOWELS,
        &[],
    ),
    boxed(Prop::BedLikeACar, (1.07, 1.96), &BED_LIKE_A_CAR, &[]),
    boxed(
        Prop::ShelfOfSmallDolls,
        (1.0, 0.26),
        &SHELF_OF_SMALL_DOLLS,
        &[],
    ),
    boxed(
        Prop::LadderOfGrowing,
        (0.28, 0.064),
        &LADDER_OF_GROWING,
        &[],
    ),
    boxed(
        Prop::ClimbingWallForARoom,
        (1.3, 0.725),
        &CLIMBING_WALL_FOR_A_ROOM,
        &[],
    ),
    boxed(Prop::HouseOfBlankets, (1.76, 1.0), &HOUSE_OF_BLANKETS, &[]),
    boxed(
        Prop::SmallDeskWithCrayons,
        (1.49, 0.54),
        &SMALL_DESK_WITH_CRAYONS,
        &[],
    ),
    boxed(
        Prop::BasketOfSoftToys,
        (0.54, 0.54),
        &BASKET_OF_SOFT_TOYS,
        &[],
    ),
    boxed(
        Prop::CabinetOfCuriosities,
        (0.86, 0.4),
        &CABINET_OF_CURIOSITIES,
        &[],
    ),
];
/// The room between the least circles round one of those and round anything else, in metres:
/// enough to walk through.
const APART_MORE_M: f64 = 0.6;
/// How far from the middle of the door the nearest point of anything is, in
/// metres, so that nobody walks into it as they come in.
const CLEAR_OF_DOOR_M: f64 = 1.8;
/// The least room between one thing and another, and from a thing to a wall it
/// does not stand against, in metres.
const APART_M: f64 = 0.7;
/// How near a wall a corner may be, in metres.
const CLEAR_OF_WALL_M: f64 = 0.01;
/// The least length of wall with a place for something, in metres.
const LEAST_WALL_M: f64 = 1.8;
/// How far out from a sofa the middle of a rug is, as a share of half its depth.
const RUG_OUT: f64 = 0.8;
/// How many things hang in one storey, how far apart, how much room is round each, how far they
/// keep from the middle of a door, and how high up they begin, in metres.
const PICTURES: usize = 4;
const PICTURE_EVERY_M: f64 = 1.9;
const PICTURE_ROOM_M: f64 = 0.08;
const PICTURE_FROM_DOOR_M: f64 = 0.8;
const PICTURE_FOOT_M: f64 = 1.18;
/// How high over the floor nothing that hangs reaches, in metres.
const PICTURE_TOP_M: f64 = 1.95;
/// Where the number of a home begins, and what mixes its corners into it.
const SEED: u64 = 0x40_3E5;
const MIX: u64 = 0x9E37_79B9_7F4A_7C15;
/// How many places along a wall are tried.
const PLACES: usize = 5;

/// A piece and where it stands.
type Stood = (&'static Piece, Standing);
/// Where a piece stands: its corners, counter-clockwise from above.
pub(crate) type Standing = [Plan; 4];

fn apart(a: Plan, b: Plan) -> f64 {
    hypot(a.0 - b.0, a.1 - b.1)
}

/// The middle of a piece and how far its corners are from it.
fn round(corners: &Standing) -> (Plan, f64) {
    let middle = (
        f64::midpoint(corners[0].0, corners[2].0),
        f64::midpoint(corners[0].1, corners[2].1),
    );
    (middle, apart(middle, corners[0]))
}

/// Whether two pieces of floor with four corners each touch: there is no side of either with all
/// of the other beyond it.
pub(crate) fn touch(a: &Standing, b: &Standing) -> bool {
    let is_beyond = |of: &Standing, other: &Standing| {
        (0..of.len()).any(|side| {
            let (from, to) = (of[side], of[(side + 1) % of.len()]);
            let out = (to.1 - from.1, from.0 - to.0);
            let over = |at: &Plan| (at.0 - from.0) * out.0 + (at.1 - from.1) * out.1;
            // The corners of either may run either way round.
            let own = over(&of[(side + 2) % of.len()]);
            other.iter().all(|at| over(at) * own <= 0.0)
        })
    };
    !is_beyond(a, b) && !is_beyond(b, a)
}

/// A number that is a home's own, from the way its walls run.
pub(crate) fn seed_of(corners: &[Plan]) -> u64 {
    corners.iter().fold(SEED, |seed, (east, north)| {
        let millimetres = |along_m: &f64| (along_m * 1_000.0).round() as i64 as u64;
        let mixed = (seed ^ millimetres(east)).wrapping_mul(MIX);
        (mixed ^ millimetres(north))
            .wrapping_mul(MIX)
            .rotate_left(23)
    })
}

/// Where the pieces stand in a room whose walls' insides are `thick_m` in
/// from `corners`, which run counter-clockwise, with the middle of its door at
/// `door` and nothing on what is `taken`.
fn places(
    (corners, door, taken): (&[Plan], Plan, &[Standing]),
    story: Story,
    thick_m: f64,
) -> Vec<Stood> {
    let mut walls: Vec<(Plan, Plan, f64)> = corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .filter_map(|(from, to)| {
            let length_m = apart(*from, *to);
            let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
            (length_m >= LEAST_WALL_M).then_some((*from, along, length_m))
        })
        .collect();
    let middle = |(from, along, length_m): &(Plan, Plan, f64)| {
        let half = length_m / 2.0;
        (from.0 + along.0 * half, from.1 + along.1 * half)
    };
    walls.sort_by(|a, b| apart(middle(b), door).total_cmp(&apart(middle(a), door)));
    let mut stand: Vec<Stood> = Vec::new();
    let own = story.pieces().map(|piece| (piece, APART_M / 2.0));
    let more = story.more(seed_of(corners));
    for (piece, apart_m) in own.chain(more.map(|piece| (piece, APART_MORE_M))) {
        let (wide, deep) = piece.size_m;
        let back = thick_m + piece.off_wall_m;
        let found = walls.iter().find_map(|(from, along, length_m)| {
            let inward = (-along.1, along.0);
            let least = thick_m + wide / 2.0 + CLEAR_OF_WALL_M;
            let room = length_m - 2.0 * least;
            if room < 0.0 {
                return None;
            }
            (0..PLACES).find_map(|place| {
                let at = least + room * place as f64 / (PLACES - 1) as f64;
                let corner = |aside: f64, out: f64| {
                    (
                        from.0 + along.0 * (at + aside) + inward.0 * out,
                        from.1 + along.1 * (at + aside) + inward.1 * out,
                    )
                };
                let half = wide / 2.0;
                let corners_of = [
                    corner(-half, back),
                    corner(half, back),
                    corner(half, back + deep),
                    corner(-half, back + deep),
                ];
                let (middle, reach) = round(&corners_of);
                // There is room to walk past the front of it.
                let front = [
                    corner(-half, back + deep + APART_M),
                    corner(half, back + deep + APART_M),
                ];
                let fits = corners_of
                    .iter()
                    .chain(&front)
                    .all(|corner| holds_point(corners, *corner));
                let clear = apart(middle, door) > CLEAR_OF_DOOR_M + reach
                    && !taken.iter().any(|taken| touch(taken, &corners_of))
                    && stand.iter().all(|(_, other)| {
                        let (there, far) = round(other);
                        apart(middle, there) > reach + far + apart_m
                    });
                (fits && clear).then_some(corners_of)
            })
        });
        stand.extend(found.map(|corners| (piece, corners)));
    }
    stand
}

/// The same by what each piece is, with how wide and how deep it is, in metres.
pub(crate) fn standing(
    room: (&[Plan], Plan, &[Standing]),
    story: Story,
    thick_m: f64,
) -> impl Iterator<Item = (Prop, Plan, Standing)> {
    let stand = places(room, story, thick_m).into_iter();
    stand.map(|(piece, corners)| (piece.model.0, piece.size_m, corners))
}

/// What a room is drawn with for whoever sees it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seen<'a> {
    /// The holes in the insides of the walls, each with a place on its wall and one metre along
    /// that.
    pub(crate) holes: &'a [(Plan, Plan, Hole)],
    /// Whether there are rugs and pictures.
    pub(crate) is_finished: bool,
}

/// Adds the furniture of a room of a home to its building's mesh. The room has these corners, the
/// place people come in by, and floor that is taken. Its floor is `floor_m` above the building's
/// base. It is drawn with models where it is `seen`, and is boxes to what is stopped by it.
pub(crate) fn furnish(
    mesh: &mut BuiltMesh,
    site: &Site,
    room: (&[Plan], Plan, &[Standing]),
    story: Story,
    (floor_m, thick_m): (f64, f64),
    seen: Option<Seen<'_>>,
) {
    let stand = places(room, story, thick_m);
    let mut rng = SeededRng::new(seed_of(room.0) ^ story as u64);
    if let Some(seen) = seen.filter(|seen| seen.is_finished) {
        let looks = Looks {
            site,
            floor_m,
            thick_m,
        };
        looks.lay_rug(mesh, room, &stand, &mut rng);
        looks.hang_pictures(mesh, room, (&stand, seen.holes), &mut rng);
    }
    for (piece, [back_at, end, _, front]) in stand {
        let (wide, deep) = piece.size_m;
        let along = ((end.0 - back_at.0) / wide, (end.1 - back_at.1) / wide);
        let into = ((front.0 - back_at.0) / deep, (front.1 - back_at.1) / deep);
        if seen.is_some() {
            let looks = piece.others.len() + 1;
            let other = piece.others.get(rng.index(looks));
            let (model, color) = other.copied().unwrap_or(piece.model);
            // From the middle of its foot to the right of whoever stands before it is the way
            // along the wall, and the way back is the way to the wall.
            let place = |[right, up, back]: [f32; 3]| {
                let across = f64::from(right) + wide * 0.5;
                let out = deep * 0.5 - f64::from(back);
                site.world(
                    back_at.0 + along.0 * across + into.0 * out,
                    back_at.1 + along.1 * across + into.1 * out,
                    floor_m + f64::from(up),
                )
            };
            mesh.model(&model.solid(linear(color, 1.0)), &place);
            if seen.is_some_and(|seen| seen.is_finished) {
                for (thing, color, [right, up, back]) in on_top_of(model, &mut rng) {
                    let solid = thing.solid(linear(color, 1.0));
                    mesh.model(&solid, &|[x, y, z]| place([right + x, up + y, back + z]));
                }
            }
            continue;
        }
        for part in piece.parts {
            let color = linear(part.color, 1.0);
            let (low, high) = (floor_m + part.up_m.0, floor_m + part.up_m.1);
            let foot = [
                (part.across_m.0, part.out_m.0),
                (part.across_m.1, part.out_m.0),
                (part.across_m.1, part.out_m.1),
                (part.across_m.0, part.out_m.1),
            ];
            let at = |index: usize, up: f64| {
                let (across, out) = foot[index % foot.len()];
                site.world(
                    back_at.0 + along.0 * across + into.0 * out,
                    back_at.1 + along.1 * across + into.1 * out,
                    up,
                )
            };
            for side in 0..foot.len() {
                mesh.quad(
                    [
                        at(side, low),
                        at(side + 1, low),
                        at(side + 1, high),
                        at(side, high),
                    ],
                    color,
                );
            }
            mesh.quad([at(0, high), at(1, high), at(2, high), at(3, high)], color);
            // Some hang over the floor and are seen from below.
            if part.up_m.0 > 1.0 {
                mesh.quad([at(3, low), at(2, low), at(1, low), at(0, low)], color);
            }
        }
    }
}

/// A room as it is seen.
struct Looks<'a> {
    site: &'a Site,
    floor_m: f64,
    thick_m: f64,
}

impl Looks<'_> {
    /// Adds a model with the middle of its foot at a place on the floor, its front one way.
    fn put(&self, mesh: &mut BuiltMesh, (prop, color): (Prop, [u8; 3]), at: Plan, front: Plan) {
        mesh.model(&prop.solid(linear(color, 1.0)), &|[right, up, back]| {
            let (right, back) = (f64::from(right), f64::from(back));
            self.site.world(
                at.0 + front.1 * right - front.0 * back,
                at.1 - front.0 * right - front.1 * back,
                self.floor_m + f64::from(up),
            )
        });
    }

    /// Lays a rug before the sofa where nothing stands on its edge.
    fn lay_rug(
        &self,
        mesh: &mut BuiltMesh,
        (corners, _, taken): (&[Plan], Plan, &[Standing]),
        stand: &[Stood],
        rng: &mut SeededRng,
    ) {
        const RUGS: [(Prop, [u8; 3]); 5] = [
            (Prop::Rug, [142, 58, 50]),
            (Prop::RoundRug, [88, 116, 128]),
            (Prop::Rug, [62, 82, 110]),
            (Prop::RoundRug, [184, 142, 92]),
            (Prop::Rug, [122, 126, 92]),
        ];
        let rug = RUGS[rng.index(RUGS.len())];
        let is_sofa = |piece: &Piece| piece.model.0 == Prop::Couch;
        let Some((_, sofa)) = stand.iter().find(|(piece, _)| is_sofa(piece)) else {
            return;
        };
        let (middle, _) = round(sofa);
        let deep_m = apart(sofa[0], sofa[3]);
        let front = (
            (sofa[3].0 - sofa[0].0) / deep_m,
            (sofa[3].1 - sofa[0].1) / deep_m,
        );
        let size = rug.0.size_m();
        let half = (f64::from(size.x) * 0.5, f64::from(size.z) * 0.5);
        let out_m = deep_m * 0.5 + half.1 * RUG_OUT;
        let at = (middle.0 + front.0 * out_m, middle.1 + front.1 * out_m);
        let ring: Standing =
            [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(right, ahead): Plan| {
                let (right, ahead) = (right * half.0, ahead * half.1);
                (
                    at.0 + front.1 * right + front.0 * ahead,
                    at.1 - front.0 * right + front.1 * ahead,
                )
            });
        let others = stand.iter().filter(|(piece, _)| !is_sofa(piece));
        let mut on_floor = others.map(|(_, ring)| ring).chain(taken);
        if ring.iter().all(|corner| holds_point(corners, *corner))
            && !on_floor.any(|other| touch(other, &ring))
        {
            self.put(mesh, rug, at, front);
        }
    }

    /// Hangs pictures and a mirror on the walls, clear of windows, of what is high, of stairs
    /// and of the door.
    fn hang_pictures(
        &self,
        mesh: &mut BuiltMesh,
        (corners, door, taken): (&[Plan], Plan, &[Standing]),
        (stand, holes): (&[Stood], &[(Plan, Plan, Hole)]),
        rng: &mut SeededRng,
    ) {
        const HUNG: [(Prop, [u8; 3]); 23] = [
            (Prop::PierPicture, [214, 122, 84]),
            (Prop::Portrait, [92, 108, 84]),
            (Prop::ShapesPicture, [196, 78, 60]),
            (Prop::RoundMirror, WALNUT),
            (Prop::PierPicture, [96, 134, 168]),
            (Prop::ShapesPicture, [62, 108, 122]),
            (Prop::WallShelf, PINE),
            (Prop::ThreePictures, BLACK),
            (Prop::SunMirror, [206, 172, 98]),
            (Prop::SurfPoster, [66, 158, 188]),
            (Prop::CuckooClock, WALNUT),
            (Prop::Tapestry, [186, 98, 70]),
            (Prop::KeyRack, PINE),
            (Prop::ThreePictures, WALNUT),
            (Prop::Calendar, [188, 66, 58]),
            (Prop::Dartboard, DARK_WALNUT),
            (Prop::ButterflyCase, WALNUT),
            (Prop::ShelfOfPlantsHanging, PINE),
            (Prop::GalleryOfHats, WALNUT),
            (Prop::NeonWave, [96, 196, 220]),
            (Prop::GalleryOfSmallPlates, [226, 188, 89]),
            (Prop::WineAndGlassesOnAWall, [149, 118, 89]),
            (Prop::WallOfDrawings, [188, 153, 118]),
        ];
        let high = stand
            .iter()
            .filter(|(piece, _)| piece.parts.iter().any(|part| part.up_m.1 > PICTURE_FOOT_M))
            .map(|(_, ring)| ring);
        let in_the_way: Vec<&Standing> = high.chain(taken).collect();
        let first = rng.index(HUNG.len());
        let mut hung = 0;
        for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
            let length_m = apart(*from, *to);
            let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
            let inward = (-along.1, along.0);
            let there = holes_on(holes, *from, along);
            let count = (length_m / PICTURE_EVERY_M).floor() as u32;
            for number in 0..count {
                if hung == PICTURES {
                    return;
                }
                let picture = HUNG[(first + hung) % HUNG.len()];
                let size = picture.0.size_m();
                let half_m = f64::from(size.x) * 0.5 + PICTURE_ROOM_M;
                let along_m = length_m * (f64::from(number) + 0.5) / f64::from(count);
                let place = |aside_m: f64, out_m: f64| {
                    let (along_m, out_m) = (along_m + aside_m, out_m + self.thick_m);
                    (
                        from.0 + along.0 * along_m + inward.0 * out_m,
                        from.1 + along.1 * along_m + inward.1 * out_m,
                    )
                };
                let ring = [
                    place(-half_m, 0.0),
                    place(half_m, 0.0),
                    place(half_m, PICTURE_ROOM_M),
                    place(-half_m, PICTURE_ROOM_M),
                ];
                let middle = place(0.0, 0.0);
                let is_before_hole = there.iter().any(|(start, end, low, high)| {
                    let up_m = (self.floor_m + PICTURE_FOOT_M, self.floor_m + PICTURE_TOP_M);
                    start - along_m < half_m
                        && along_m - end < half_m
                        && *low < up_m.1
                        && *high > up_m.0
                });
                if is_before_hole
                    || length_m < 2.0 * (half_m + self.thick_m)
                    || apart(middle, door) < half_m + PICTURE_FROM_DOOR_M
                    || in_the_way.iter().any(|other| touch(other, &ring))
                {
                    continue;
                }
                let at = place(0.0, f64::from(size.z) * 0.5 + CLEAR_OF_WALL_M);
                self.put(mesh, picture, at, inward);
                hung += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every_piece() -> impl Iterator<Item = &'static Piece> {
        let more = MORE_BELOW.iter().chain(&MORE_ABOVE);
        let rarer = RARER_BELOW.iter().chain(&RARER_ABOVE);
        PIECES.iter().chain(more).chain(rarer)
    }

    #[test]
    fn every_part_is_within_its_piece_and_has_a_size() {
        for piece in every_piece() {
            for part in piece.parts {
                for ((from, to), most) in [
                    (part.across_m, piece.size_m.0),
                    (part.out_m, piece.size_m.1),
                    (part.up_m, 2.2),
                ] {
                    assert!(from >= 0.0 && from < to && to <= most, "{from} to {to}");
                }
            }
        }
    }

    #[test]
    fn a_piece_looks_as_large_as_it_is_to_walk_into() {
        for piece in every_piece() {
            for (other, _) in piece.others {
                let (size, own) = (other.size_m(), piece.model.0.size_m());
                let most = if piece.parts.len() == 1 { 0.6 } else { 0.2 };
                let off = (size - own).abs();
                assert!(off.x.max(off.y).max(off.z) < most, "{other:?}");
            }
            let size = piece.model.0.size_m();
            let high_m = piece.parts.iter().map(|part| part.up_m.1);
            let high_m = high_m.fold(0.0, f64::max);
            // What stands on top of the later ones stops nobody.
            let on_top_m = if piece.off_wall_m == 0.03 { 0.45 } else { 0.1 };
            let high = f64::from(size.y);
            assert!((high - high_m).abs() < on_top_m, "{high} for {high_m} m");
            let (wide, deep) = piece.size_m;
            for (is, says) in [(size.x, wide), (size.z, deep)] {
                assert!(
                    (f64::from(is) - says).abs() < 0.1,
                    "{:?}: {is} for {says}",
                    piece.model
                );
            }
        }
    }

    #[test]
    fn a_room_is_seen_with_models_and_walked_into_as_boxes() {
        let site = Site::at(crate::tile::GeoPoint::new(-118.4986, 34.0086), 12.0);
        let room = [(0.0, 0.0), (12.0, 0.0), (12.0, 9.0), (0.0, 9.0)];
        let furnished = |sees: Option<Seen<'_>>| {
            let mut mesh = BuiltMesh::new(&crate::lights::tests::street());
            let room: (&[Plan], Plan, &[Standing]) = (&room, (4.0, 0.0), &[]);
            furnish(&mut mesh, &site, room, Story::All, (0.2, 0.12), sees);
            let (mut low, mut high) = ([f64::MAX; 3], [f64::MIN; 3]);
            let origin = site.world(0.0, 0.0, 0.0);
            let ways = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];
            for position in &mesh.positions {
                let at = mesh.center + ow_math::Vec3::from_array(*position).as_dvec3() - origin;
                for (axis, (east, north, up)) in ways.into_iter().enumerate() {
                    let along = at.dot(site.world(east, north, up) - origin);
                    low[axis] = low[axis].min(along);
                    high[axis] = high[axis].max(along);
                }
            }
            (mesh.triangle_count(), low, high)
        };
        let (boxes, seen) = (
            furnished(None),
            furnished(Some(Seen {
                holes: &[],
                is_finished: false,
            })),
        );
        assert!(
            boxes.0 < 900 && seen.0 > 5_000,
            "{} and {}",
            boxes.0,
            seen.0
        );
        for axis in 0..3 {
            assert!(
                (boxes.1[axis] - seen.1[axis]).abs() < 1.0,
                "{boxes:?} {seen:?}"
            );
            assert!(
                (boxes.2[axis] - seen.2[axis]).abs() < 1.0,
                "{boxes:?} {seen:?}"
            );
        }
    }

    #[test]
    fn a_house_is_furnished_and_the_way_in_is_clear() {
        let room = [(0.0, 0.0), (12.0, 0.0), (12.0, 9.0), (0.0, 9.0)];
        let door = (4.0, 0.0);
        let stand = places((&room, door, &[]), Story::All, 0.12);
        assert!(stand.len() >= PIECES.len() + 2, "{}", stand.len());
        for (_, corners) in &stand {
            assert!(corners.iter().all(|corner| holds_point(&room, *corner)));
            assert!(
                corners
                    .iter()
                    .all(|corner| apart(*corner, door) > CLEAR_OF_DOOR_M)
            );
        }
        // An L-shaped one keeps to its own rooms, and a cupboard stays empty.
        let bent = [
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 4.0),
            (4.0, 4.0),
            (4.0, 10.0),
            (0.0, 10.0),
        ];
        let stand = places((&bent, (8.0, 0.0), &[]), Story::All, 0.12);
        assert!(!stand.is_empty());
        for (_, corners) in &stand {
            assert!(corners.iter().all(|corner| holds_point(&bent, *corner)));
        }
        let cupboard = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
        assert!(places((&cupboard, (1.0, 0.0), &[]), Story::All, 0.12).is_empty());
    }
}
