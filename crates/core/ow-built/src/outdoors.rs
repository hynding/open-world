//! What stands outdoors away from the streets: in yards, in parks and on building sites.
//!
//! Each kind is one row of a table: what people call it, what it weighs, its main colour, the
//! model it is drawn with from near by, and the few boxes it is from afar. What is low and small
//! has no boxes, for it cannot be made out from there.

use crate::fittings::Block;
use ow_math::SeededRng;
use ow_props::Prop;

const IRON: [u8; 3] = [58, 62, 64];
const GREEN: [u8; 3] = [56, 92, 62];
const YELLOW: [u8; 3] = [222, 176, 48];
const BRICK: [u8; 3] = [150, 96, 76];
const GLASS: [u8; 3] = [160, 184, 188];
const LEAF: [u8; 3] = [82, 116, 58];
const CLAY: [u8; 3] = [198, 170, 142];
const WHITE: [u8; 3] = [236, 236, 234];
const TIMBER: [u8; 3] = [164, 128, 88];
const CRUST: [u8; 3] = [170, 132, 82];
const STONE: [u8; 3] = [186, 180, 166];

/// The code in a tile's file of the first of them, past those of what stands along streets.
pub(crate) const FIRST_CODE: u8 = 33;

macro_rules! outdoors {
    ($($(#[$doc:meta])* $kind:ident = $code:literal, $name:literal, $kg:literal, $color:expr, [$($block:expr),*];)*) => {
        /// The kinds of thing that stand outdoors away from the streets.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum OutdoorKind {
            $($(#[$doc])* $kind,)*
        }

        impl OutdoorKind {
            /// Every kind there is, in the order of their codes. New ones go at the end.
            pub const ALL: &'static [Self] = &[$(Self::$kind,)*];

            /// Its number among them, which the files of tiles know it by.
            pub(crate) fn code(self) -> u8 {
                match self { $(Self::$kind => $code,)* }
            }

            /// What people call it, in a few words of plain English.
            pub fn name(self) -> &'static str {
                match self { $(Self::$kind => $name,)* }
            }

            /// Roughly what it weighs, in kilograms.
            pub fn mass_kg(self) -> f64 {
                match self { $(Self::$kind => $kg,)* }
            }

            /// The colour most of it is, as sRGB.
            pub fn color(self) -> [u8; 3] {
                match self { $(Self::$kind => $color,)* }
            }

            /// The model it is drawn with from near by.
            pub fn model(self) -> Prop {
                match self { $(Self::$kind => Prop::$kind,)* }
            }

            /// The boxes it is from afar, if it can be made out from there.
            pub(crate) fn blocks(self) -> &'static [Block] {
                match self { $(Self::$kind => &[$($block),*],)* }
            }
        }
    };
}

outdoors! {
    /// A garden table with four chairs.
    PatioSet = 0, "garden table", 70.0, [89, 149, 153], [((0.00, 0.00, 0.70), (1.1, 1.1, 0.06), [89, 149, 153]), ((0.00, 0.00, 0.45), (2.2, 0.42, 0.06), [89, 149, 153]), ((0.00, 0.00, 0.45), (0.42, 2.2, 0.06), [89, 149, 153])];
    /// A trampoline with a net.
    Trampoline = 1, "trampoline", 95.0, [63, 137, 196], [((0.00, 0.00, 0.72), (2.6, 2.6, 0.08), [63, 137, 196]), ((-1.20, -1.20, 1.20), (0.06, 0.06, 2.60), IRON), ((1.20, -1.20, 1.20), (0.06, 0.06, 2.60), IRON), ((-1.20, 1.20, 1.20), (0.06, 0.06, 2.60), IRON), ((1.20, 1.20, 1.20), (0.06, 0.06, 2.60), IRON)];
    /// A play tower with a slide.
    PlayTower = 2, "play tower", 180.0, [188, 149, 105], [((-0.50, 0.00, 1.35), (1.1, 1.1, 0.6), [188, 149, 105]), ((-0.50, 0.00, 2.55), (1.3, 1.3, 0.5), GREEN), ((0.85, 0.00, 0.60), (0.5, 1.5, 0.12), YELLOW), ((-1.00, -0.50, 1.10), (0.09, 0.09, 2.40), IRON), ((0.00, -0.50, 1.10), (0.09, 0.09, 2.40), IRON), ((-1.00, 0.50, 1.10), (0.09, 0.09, 2.40), IRON), ((0.00, 0.50, 1.10), (0.09, 0.09, 2.40), IRON)];
    /// A hot tub.
    HotTub = 3, "hot tub", 380.0, [149, 115, 80], [((0.00, 0.00, 0.40), (1.8, 1.8, 1.05), [149, 115, 80])];
    /// A garden shed.
    GardenShed = 4, "garden shed", 260.0, [149, 162, 149], [((0.00, 0.00, 0.95), (2.1, 1.7, 2.1), [149, 162, 149]), ((0.00, 0.00, 2.25), (2.4, 1.95, 0.5), IRON)];
    /// A small greenhouse.
    Greenhouse = 5, "greenhouse", 210.0, [225, 226, 223], [((0.00, 0.00, 0.05), (1.9, 2.5, 0.4), BRICK), ((0.00, 0.00, 0.95), (1.8, 2.4, 1.45), GLASS), ((0.00, 0.00, 1.95), (1.0, 2.4, 0.5), GLASS)];
    /// A raised bed with vegetables.
    RaisedBed = 6, "vegetable bed", 240.0, [184, 149, 108], [((0.00, 0.00, 0.15), (1.7, 0.95, 0.6), [184, 149, 108]), ((0.00, 0.00, 0.60), (1.4, 0.7, 0.5), LEAF)];
    /// A clothes line with washing.
    ClothesLine = 7, "clothes line", 18.0, [170, 173, 177], [];
    /// A hammock on its frame.
    Hammock = 8, "hammock", 30.0, [218, 137, 80], [];
    /// A large parasol on an arm.
    TiltedParasol = 9, "garden parasol", 85.0, [89, 153, 149], [((0.00, -0.35, 2.35), (2.5, 2.5, 0.35), [89, 153, 149]), ((0.00, 1.17, 1.20), (0.1, 0.1, 2.6), IRON)];
    /// A woven garden sofa and table.
    GardenSofa = 10, "garden sofa", 60.0, [149, 124, 101], [((-0.40, 0.00, 0.20), (1.9, 0.75, 0.5), [149, 124, 101]), ((-0.73, 0.00, 0.50), (1.9, 0.12, 0.5), [149, 124, 101])];
    /// An oven of brick for a garden.
    BrickOven = 11, "garden oven", 420.0, [179, 115, 85], [((0.00, 0.00, 0.40), (1.14, 1.1, 1.05), [179, 115, 85]), ((-0.06, 0.00, 1.20), (0.9, 0.9, 0.5), CLAY)];
    /// A round grill on legs.
    KettleGrill = 12, "garden grill", 22.0, [170, 48, 48], [];
    /// A wide wooden garden chair.
    LawnChair = 13, "lawn chair", 16.0, [218, 97, 69], [];
    /// A dog's house.
    DogHouse = 14, "dog house", 45.0, [196, 80, 63], [];
    /// A house for hens with a run.
    HenHouse = 15, "hen house", 70.0, [188, 97, 69], [((0.00, 0.40, 0.80), (1.05, 0.85, 0.75), [188, 97, 69]), ((0.00, 0.40, 1.33), (1.2, 1.05, 0.3), IRON)];
    /// A rabbit hutch.
    RabbitHutch = 16, "rabbit hutch", 32.0, [184, 149, 108], [];
    /// A store for firewood.
    LogStore = 17, "log store", 240.0, [179, 144, 105], [((0.00, 0.00, 0.70), (1.6, 0.6, 1.55), [179, 144, 105])];
    /// A barrel for rain water.
    RainBarrel = 18, "rain barrel", 110.0, [149, 118, 85], [];
    /// A sandpit.
    Sandpit = 19, "sandpit", 300.0, [188, 153, 111], [];
    /// A paddling pool.
    PaddlingPool = 20, "paddling pool", 350.0, [89, 179, 218], [];
    /// A pergola with a vine.
    GardenPergola = 21, "pergola", 160.0, [188, 153, 115], [((0.00, 0.00, 2.50), (3.0, 2.6, 0.25), LEAF), ((-1.00, -1.25, 1.12), (0.12, 0.12, 2.45), [188, 153, 115]), ((1.00, -1.25, 1.12), (0.12, 0.12, 2.45), [188, 153, 115]), ((-1.00, 1.25, 1.12), (0.12, 0.12, 2.45), [188, 153, 115]), ((1.00, 1.25, 1.12), (0.12, 0.12, 2.45), [188, 153, 115])];
    /// A fountain with three bowls.
    StoneFountain = 22, "garden fountain", 650.0, [196, 191, 181], [((0.00, 0.00, 0.20), (1.5, 1.5, 0.6), [196, 191, 181]), ((0.00, 0.00, 0.85), (0.7, 0.7, 1.3), [196, 191, 181])];
    /// A swing seat on a frame.
    PorchSwing = 23, "garden swing", 65.0, [229, 229, 225], [((-0.10, 0.00, 0.50), (1.4, 0.6, 0.1), [229, 229, 225]), ((0.00, 0.00, 1.90), (2.0, 0.09, 0.09), [229, 229, 225]), ((-0.45, -0.95, 0.90), (0.08, 0.08, 2.00), [229, 229, 225]), ((0.45, -0.95, 0.90), (0.08, 0.08, 2.00), [229, 229, 225]), ((-0.45, 0.95, 0.90), (0.08, 0.08, 2.00), [229, 229, 225]), ((0.45, 0.95, 0.90), (0.08, 0.08, 2.00), [229, 229, 225])];
    /// A scarecrow.
    Scarecrow = 24, "scarecrow", 12.0, [188, 97, 69], [];
    /// Three bins on wheels.
    WheeledBins = 25, "wheeled bins", 45.0, [63, 105, 149], [];
    /// A table to feed birds.
    BirdFeeder = 26, "bird table", 12.0, [149, 111, 75], [];
    /// Three plastic flamingos.
    Flamingos = 27, "plastic flamingos", 3.0, [231, 124, 137], [];
    /// A stone urn with flowers.
    GardenUrn = 28, "stone urn", 90.0, [196, 191, 181], [];
    /// A lion of stone.
    StoneLion = 29, "stone lion", 260.0, [197, 192, 182], [];
    /// A bush cut in three balls.
    Topiary = 30, "clipped bush", 60.0, [75, 124, 63], [];
    /// A sign that a house is for sale.
    HouseForSaleSign = 31, "for sale sign", 14.0, [203, 63, 63], [];
    /// A sundial.
    Sundial = 32, "sundial", 70.0, [188, 184, 175], [];
    /// A child's bicycle on its stand.
    ChildBike = 33, "child's bicycle", 9.0, [89, 188, 149], [];
    /// A basketball hoop on wheels.
    BasketballHoop = 34, "basketball hoop", 80.0, [225, 124, 48], [((-0.35, 0.00, 1.35), (0.12, 0.12, 2.9), IRON), ((0.28, 0.00, 3.20), (1.2, 0.06, 0.8), WHITE), ((-0.45, 0.00, 0.05), (0.75, 1.0, 0.3), IRON)];
    /// An agave.
    Agave = 35, "agave plant", 40.0, [124, 153, 134], [];
    /// A prickly pear.
    PricklyPear = 36, "prickly pear", 35.0, [111, 149, 89], [];
    /// A rose bush.
    RoseBush = 37, "rose bush", 20.0, [203, 39, 63], [];
    /// A scaffold tower.
    Scaffold = 38, "scaffold", 220.0, [179, 181, 184], [((-0.50, -1.00, 1.75), (0.06, 0.06, 3.70), [179, 181, 184]), ((0.50, -1.00, 1.75), (0.06, 0.06, 3.70), [179, 181, 184]), ((-0.50, 1.00, 1.75), (0.06, 0.06, 3.70), [179, 181, 184]), ((0.50, 1.00, 1.75), (0.06, 0.06, 3.70), [179, 181, 184]), ((0.00, 0.00, 1.80), (2.1, 1.1, 0.06), TIMBER), ((0.00, 0.00, 2.60), (2.1, 0.6, 0.06), TIMBER)];
    /// A cabin for the builders.
    SiteCabin = 39, "builders' cabin", 1900.0, [89, 144, 188], [((0.00, 0.00, 1.35), (4.9, 2.4, 2.8), [89, 144, 188])];
    /// An open container for rubble.
    WasteSkip = 40, "rubble container", 900.0, [218, 173, 48], [((0.00, 0.00, 0.60), (3.0, 1.6, 1.5), [218, 173, 48])];
    /// A small digger.
    MiniDigger = 41, "small digger", 1500.0, [231, 179, 48], [((0.00, 0.00, 0.15), (1.4, 1.6, 0.6), IRON), ((-0.40, -0.10, 1.25), (1.1, 1.0, 1.75), [231, 179, 48]), ((1.10, 0.42, 1.30), (0.15, 1.5, 0.2), [231, 179, 48])];
    /// Long pipes, stacked.
    PipeStack = 42, "stack of pipes", 700.0, [179, 124, 89], [((0.00, 0.00, 0.35), (2.9, 1.2, 0.9), [179, 124, 89])];
    /// A stack of timber.
    TimberStack = 43, "stack of timber", 600.0, [196, 162, 118], [((0.00, 0.00, 0.25), (2.9, 1.1, 0.85), [196, 162, 118])];
    /// A heap of sand with a shovel.
    SandHeap = 44, "heap of sand", 2500.0, [206, 184, 149], [((0.00, 0.00, 0.05), (1.7, 1.7, 0.5), [206, 184, 149]), ((0.00, 0.00, 0.45), (1.1, 1.1, 0.5), [206, 184, 149]), ((0.00, 0.00, 1.00), (0.5, 0.5, 0.8), [206, 184, 149])];
    /// Bags of cement on a pallet.
    CementBags = 45, "bags of cement", 800.0, [173, 173, 170], [];
    /// A cement mixer.
    CementMixer = 46, "cement mixer", 70.0, [225, 160, 48], [];
    /// A stack of bricks.
    BrickStack = 47, "stack of bricks", 900.0, [179, 111, 85], [];
    /// A portable toilet.
    PortableToilet = 48, "portable toilet", 95.0, [89, 149, 188], [((0.00, 0.00, 1.15), (1.1, 1.1, 2.6), [89, 149, 188])];
    /// A light tower.
    LightTower = 49, "light tower", 700.0, [225, 188, 48], [((0.00, 0.00, 0.40), (1.6, 2.0, 0.9), [225, 188, 48]), ((0.00, 0.00, 2.45), (0.12, 0.12, 5.1), IRON)];
    /// A sign with the rules of a site.
    SiteSign = 50, "building site sign", 30.0, [211, 173, 48], [];
    /// A round bed of flowers.
    FlowerBed = 51, "flower bed", 400.0, [225, 108, 149], [];
    /// A chess table with seats.
    StoneChessTable = 52, "chess table", 380.0, [196, 192, 188], [];
    /// A signpost for walkers.
    TrailSigns = 53, "signpost", 45.0, [188, 155, 115], [];
    /// A stone with a map of a park.
    ParkMapStone = 54, "park map", 500.0, [188, 184, 179], [];
    /// A round seat under a small roof.
    ShelterSeat = 55, "round seat", 300.0, [196, 162, 118], [((0.00, 0.00, 2.60), (2.6, 2.6, 0.55), CRUST), ((0.00, 0.00, 1.15), (0.22, 0.22, 2.5), [196, 162, 118]), ((0.00, 0.00, 0.45), (1.5, 1.5, 0.1), [196, 162, 118])];
    /// A statue on a column.
    HeroStatue = 56, "statue", 2200.0, [149, 124, 89], [((0.00, 0.00, 1.50), (1.1, 1.1, 3.3), STONE), ((0.00, 0.00, 4.10), (0.6, 0.5, 1.8), [149, 124, 89])];
    /// A statue of a horse.
    HorseStatue = 57, "horse statue", 2600.0, [101, 134, 118], [((0.00, 0.00, 0.70), (1.2, 2.2, 1.7), STONE), ((0.00, 0.00, 2.70), (0.5, 1.8, 1.6), [101, 134, 118])];
    /// A sculpture of a ball cut open.
    SphereSculpture = 58, "sculpture", 800.0, [203, 63, 48], [((0.00, 0.00, 1.40), (1.7, 1.7, 1.8), [203, 63, 48])];
    /// A large rock.
    FieldStone = 59, "large rock", 2400.0, [162, 158, 151], [];
    /// A group of rocks.
    RockGroup = 60, "group of rocks", 1300.0, [173, 162, 144], [];
    /// A fallen log.
    FallenLog = 61, "fallen log", 350.0, [124, 101, 80], [];
    /// A tall advertising screen.
    AdvertTotem = 62, "advertising screen", 240.0, [48, 53, 56], [((0.00, 0.00, 1.20), (1.1, 0.3, 2.8), [48, 53, 56])];
    /// Two bicycles in a dock to borrow.
    BikeShare = 63, "borrowed bicycles", 160.0, [63, 149, 196], [];
}

/// The colours that some things come in besides their own, as sRGB.
const BIKES: &[[u8; 3]] = &[
    [196, 52, 60],
    [226, 120, 166],
    [70, 150, 84],
    [238, 170, 40],
];
const ROSES: &[[u8; 3]] = &[[238, 228, 210], [236, 150, 170], [240, 190, 90]];
const CLOTHS: &[[u8; 3]] = &[[52, 120, 150], [92, 128, 70], [206, 160, 60]];
const SHEDS: &[[u8; 3]] = &[[150, 112, 76], [112, 132, 140], [134, 62, 48]];

impl OutdoorKind {
    /// How long it is from left to right, how deep the way it faces and how high, in metres.
    pub fn size_m(self) -> (f64, f64, f64) {
        let size = self.model().size_m().as_dvec3();
        (size.x, size.z, size.y)
    }

    /// The main colour of the one with this number in its tile, as sRGB.
    pub(crate) fn color_of(self, number: u32) -> [u8; 3] {
        let others = match self {
            Self::ChildBike => BIKES,
            Self::RoseBush => ROSES,
            Self::Hammock | Self::PaddlingPool => CLOTHS,
            Self::DogHouse | Self::RabbitHutch => SHEDS,
            _ => return self.color(),
        };
        // One more than there are, for its own.
        let drawn = SeededRng::new(u64::from(number)).index(others.len() + 1);
        others.get(drawn).copied().unwrap_or(self.color())
    }

    /// The kind with this number among them.
    pub(crate) fn from_code(code: u8) -> Option<Self> {
        Self::ALL.get(usize::from(code)).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_is_known_by_its_code_and_has_a_name_of_its_own() {
        for (at, kind) in OutdoorKind::ALL.iter().enumerate() {
            assert_eq!(usize::from(kind.code()), at, "{kind:?}");
            assert_eq!(OutdoorKind::from_code(kind.code()), Some(*kind));
            let same = OutdoorKind::ALL
                .iter()
                .filter(|other| other.name() == kind.name());
            assert_eq!(same.count(), 1, "{kind:?}");
            assert!(kind.mass_kg() > 0.0);
        }
        assert!(usize::from(FIRST_CODE) + OutdoorKind::ALL.len() <= usize::from(u8::MAX));
    }

    #[test]
    fn the_boxes_from_afar_fill_the_room_the_model_takes() {
        // What sticks out a little, as the spout of a pump, has no box.
        const MAY_LACK_M: [f64; 3] = [0.45, 0.55, 0.35];
        let drawn = OutdoorKind::ALL.iter();
        let wrong: Vec<String> = drawn
            .filter(|kind| !kind.blocks().is_empty())
            .filter_map(|kind| {
                let (long, deep, high) = kind.size_m();
                let reach =
                    |of: fn(&Block) -> f64| kind.blocks().iter().map(of).fold(0.0, f64::max);
                let boxes = [
                    reach(|b| b.0.1.abs() + b.1.0 * 0.5),
                    reach(|b| b.0.0.abs() + b.1.1 * 0.5),
                    reach(|b| b.0.2 + b.1.2 * 0.5),
                ];
                let model = [long * 0.5, deep * 0.5, high];
                let fits = (0..3).all(|way| (boxes[way] - model[way]).abs() < MAY_LACK_M[way]);
                (!fits).then(|| format!("{kind:?}: {boxes:.2?} for {model:.2?}"))
            })
            .collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
