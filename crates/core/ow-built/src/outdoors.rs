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
pub(crate) const FIRST_CODE: u16 = 33;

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
            pub(crate) fn code(self) -> u16 {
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
    /// A small crane on a quay.
    QuayCrane = 64, "quay crane", 1900.0, [229, 181, 56], [((0.00, 0.00, 2.00), (0.4, 0.4, 4.2), [229, 181, 56]), ((0.10, 0.00, 3.70), (0.3, 3.2, 0.3), [229, 181, 56]), ((0.00, 0.00, 0.05), (1.2, 1.2, 0.3), IRON)];
    /// A hoist that lifts boats out of the water.
    BoatHoist = 65, "boat hoist", 5200.0, [69, 134, 188], [((-2.10, -2.10, 2.05), (0.3, 0.3, 4.3), [69, 134, 188]), ((2.10, -2.10, 2.05), (0.3, 0.3, 4.3), [69, 134, 188]), ((-2.10, 2.10, 2.05), (0.3, 0.3, 4.3), [69, 134, 188]), ((2.10, 2.10, 2.05), (0.3, 0.3, 4.3), [69, 134, 188]), ((0.00, -2.10, 4.10), (0.35, 4.4, 0.35), [69, 134, 188]), ((0.00, 2.10, 4.10), (0.35, 4.4, 0.35), [69, 134, 188])];
    /// A stack of lobster traps.
    LobsterTrapStack = 66, "stack of lobster traps", 90.0, [196, 173, 97], [((0.00, 0.00, 0.58), (1.09, 0.82, 1.35), [196, 173, 97])];
    /// A heap of net floats.
    BuoyHeap = 67, "heap of buoys", 40.0, [221, 97, 48], [];
    /// A large ship's propeller.
    GiantPropeller = 68, "ship propeller", 3100.0, [188, 153, 85], [((0.00, 0.00, 1.10), (1.5, 0.35, 2.3), [188, 153, 85])];
    /// A heap of anchor chain.
    ChainHeap = 69, "heap of chain", 600.0, [85, 69, 63], [];
    /// A small harbor light.
    HarborLight = 70, "harbor light", 5200.0, [221, 221, 218], [((0.00, 0.00, 0.20), (2.3, 2.3, 0.6), STONE), ((0.00, 0.00, 2.20), (1.3, 1.3, 4.0), [221, 221, 218]), ((0.00, 0.00, 4.90), (1.1, 1.1, 1.5), IRON)];
    /// A hut that sells boat trips.
    TicketHut = 71, "ticket hut", 900.0, [85, 153, 173], [((0.00, 0.00, 1.10), (2.4, 1.9, 2.4), [85, 153, 173]), ((0.00, 0.00, 2.50), (2.7, 2.2, 0.4), IRON)];
    /// Nets hung up to dry.
    NetRack = 72, "rack of nets", 70.0, [63, 139, 129], [((0.00, 0.00, 1.00), (2.9, 0.1, 1.8), [63, 139, 129])];
    /// Sails rolled up on a rack.
    SailRack = 73, "rack of sails", 80.0, [231, 231, 226], [((0.00, 0.00, 0.60), (2.5, 0.5, 1.4), [231, 231, 226])];
    /// A board with the tides.
    TideBoard = 74, "tide board", 70.0, [231, 231, 227], [((0.00, 0.00, 1.50), (1.5, 0.12, 1.6), [231, 231, 227]), ((0.00, -0.60, 0.45), (0.09, 0.09, 1.1), IRON), ((0.00, 0.60, 0.45), (0.09, 0.09, 1.1), IRON)];
    /// Baskets of oysters.
    OysterBaskets = 75, "oyster baskets", 60.0, [173, 144, 97], [];
    /// A barrel full of ropes.
    RopeBarrel = 76, "barrel of rope", 45.0, [149, 115, 80], [];
    /// A stone with an iron ring.
    MooringRingStone = 77, "mooring stone", 900.0, [188, 184, 177], [];
    /// A bell on a frame.
    HarborBell = 78, "harbor bell", 350.0, [188, 155, 85], [((0.00, 0.00, 0.10), (1.3, 0.7, 0.4), STONE), ((0.00, 0.00, 1.30), (0.9, 0.5, 1.4), [188, 155, 85])];
    /// Fish hung up to dry.
    FishDryingRack = 79, "rack of drying fish", 30.0, [184, 149, 105], [((0.00, 0.00, 1.20), (1.9, 0.4, 0.9), [184, 149, 105])];
    /// A mast with signal flags.
    SignalMast = 80, "signal mast", 450.0, [231, 231, 229], [((0.00, 0.00, 2.84), (0.16, 0.16, 5.88), [231, 231, 229]), ((0.00, 0.00, 4.50), (2.9, 0.09, 0.09), [231, 231, 229])];
    /// A rack of kayaks.
    KayakRack = 81, "rack of kayaks", 160.0, [188, 153, 108], [((0.00, 0.00, 1.00), (1.0, 2.9, 1.8), [188, 153, 108])];
    /// A boat on stands under a cover.
    BoatOnStands = 82, "boat on stands", 1900.0, [63, 89, 129], [((0.00, 0.00, 1.35), (2.2, 4.8, 1.3), [63, 89, 129]), ((0.00, 0.00, 0.35), (1.2, 3.0, 0.9), IRON)];
    /// A boat trailer.
    DinghyTrailer = 83, "dinghy on a trailer", 260.0, [196, 197, 200], [((0.00, 0.00, 0.65), (1.4, 3.2, 0.7), [196, 197, 200])];
    /// A rack of paddles and life vests.
    PaddleRack = 84, "rack of paddles", 50.0, [179, 144, 101], [((0.00, 0.00, 0.90), (1.5, 0.35, 1.9), [179, 144, 101])];
    /// A small sailing boat.
    SailingDinghy = 85, "sailing dinghy", 95.0, [234, 231, 223], [((0.00, 0.00, 0.25), (1.2, 3.5, 0.6), [234, 231, 223]), ((0.30, 0.00, 2.40), (0.08, 0.08, 4.5), IRON)];
    /// An anchor.
    ShipAnchor = 86, "ship anchor", 500.0, [69, 75, 80], [];
    /// A rack of surfboards.
    SurfboardRack = 87, "rack of surfboards", 90.0, [188, 153, 108], [((0.00, 0.00, 1.15), (2.2, 0.5, 2.5), [188, 153, 108])];
    /// A rescue board on a stand.
    RescueBoard = 88, "rescue board", 18.0, [225, 69, 48], [];
    /// Flags that tell of the surf.
    WarningFlags = 89, "warning flag", 25.0, [229, 69, 48], [((0.00, 0.00, 1.64), (0.07, 0.07, 3.48), IRON), ((0.00, 0.30, 3.00), (0.55, 0.05, 0.7), [229, 69, 48])];
    /// A tap to wash sand off feet.
    FootWash = 90, "foot wash", 260.0, [200, 196, 188], [];
    /// Two huts to change in.
    ChangingHut = 91, "changing hut", 450.0, [89, 170, 188], [((0.00, 0.00, 1.10), (2.8, 1.4, 2.4), [89, 170, 188]), ((0.00, 0.00, 2.35), (2.9, 1.5, 0.3), WHITE)];
    /// A wagon with things for the beach.
    BeachWagon = 92, "beach wagon", 20.0, [89, 160, 124], [];
    /// Wetsuits hung up to dry.
    WetsuitRail = 93, "rail of wetsuits", 45.0, [149, 153, 158], [((0.00, 0.00, 1.10), (1.8, 0.3, 1.4), IRON)];
    /// A ring of concrete for a beach fire.
    BeachFireRing = 94, "fire ring", 600.0, [188, 182, 173], [];
    /// A snack bar on the beach.
    BeachSnackBar = 95, "snack bar", 1500.0, [89, 179, 184], [((0.00, 0.00, 1.10), (3.2, 2.2, 2.4), [89, 179, 184]), ((0.00, 0.00, 2.80), (3.4, 2.8, 0.7), CRUST)];
    /// A fence that holds the sand.
    SandFence = 96, "sand fence", 40.0, [188, 162, 124], [((0.00, 0.00, 0.55), (2.9, 0.05, 1.2), [188, 162, 124])];
    /// A mat to walk over the sand on.
    BoardwalkMat = 97, "boardwalk mat", 60.0, [89, 137, 188], [];
    /// A tractor that cleans the sand.
    BeachTractor = 98, "beach tractor", 3200.0, [218, 179, 48], [((-0.60, 0.00, 1.30), (1.7, 2.0, 2.3), [218, 179, 48]), ((0.90, 0.00, 0.75), (1.0, 2.0, 1.1), [218, 179, 48])];
    /// Painted drums for litter.
    BeachBins = 99, "beach bins", 70.0, [63, 149, 173], [((0.00, 0.00, 0.62), (1.24, 0.51, 1.45), [63, 149, 173])];
    /// A first aid hut.
    FirstAidHut = 100, "first aid hut", 800.0, [231, 231, 229], [((0.00, 0.00, 1.10), (2.1, 1.8, 2.4), [231, 231, 229]), ((0.00, 0.00, 2.50), (2.3, 2.0, 0.5), IRON)];
    /// Lockers for swimmers.
    BeachLockerWall = 101, "beach lockers", 300.0, [89, 170, 179], [((0.00, 0.00, 0.84), (1.9, 0.65, 1.89), [89, 170, 179])];
    /// Two loungers under a parasol.
    LoungerPair = 102, "pair of loungers", 50.0, [63, 153, 170], [((0.00, 0.00, 2.30), (2.2, 2.2, 0.35), [63, 153, 170]), ((0.00, 0.00, 1.20), (0.06, 0.06, 2.4), WHITE), ((0.00, 0.00, 0.30), (2.2, 1.9, 0.12), WHITE)];
    /// A cabana with curtains.
    BeachCabana = 103, "beach cabana", 90.0, [231, 229, 221], [((0.00, 0.00, 2.45), (2.1, 1.9, 0.5), [231, 229, 221]), ((0.00, 0.00, 0.30), (1.5, 1.4, 0.5), WHITE), ((-0.85, -0.95, 1.05), (0.08, 0.08, 2.3), WHITE), ((0.85, -0.95, 1.05), (0.08, 0.08, 2.3), WHITE), ((-0.85, 0.95, 1.05), (0.08, 0.08, 2.3), WHITE), ((0.85, 0.95, 1.05), (0.08, 0.08, 2.3), WHITE)];
    /// A parasol of straw.
    StrawParasol = 104, "straw parasol", 60.0, [188, 158, 101], [((0.00, 0.00, 2.30), (2.5, 2.5, 0.4), [188, 158, 101]), ((0.00, 0.00, 2.60), (1.2, 1.2, 0.4), [188, 158, 101]), ((0.00, 0.00, 1.10), (0.1, 0.1, 2.4), TIMBER)];
    /// A wicker beach chair with a hood.
    HoodedBeachChair = 105, "hooded beach chair", 60.0, [63, 124, 179], [((0.00, 0.00, 0.76), (1.19, 1.04, 1.71), [63, 124, 179])];
    /// A low beach chair.
    LowBeachChair = 106, "beach chair", 4.0, [221, 149, 63], [];
    /// A towel with a bag and a book.
    TowelAndBag = 107, "towel and bag", 3.0, [63, 158, 170], [];
    /// A sail for shade on poles.
    SunShelter = 108, "sun shelter", 12.0, [225, 196, 80], [((0.00, 0.00, 2.00), (4.4, 3.4, 0.12), [225, 196, 80]), ((-1.50, -1.90, 0.90), (0.05, 0.05, 2.0), IRON), ((1.50, -1.90, 0.90), (0.05, 0.05, 2.0), IRON), ((-1.50, 1.90, 0.90), (0.05, 0.05, 2.0), IRON), ((1.50, 1.90, 0.90), (0.05, 0.05, 2.0), IRON)];
    /// A great castle of sand.
    SandCastleLarge = 109, "large sand castle", 900.0, [188, 162, 124], [((0.00, 0.00, 0.30), (1.7, 1.7, 0.9), [188, 162, 124]), ((0.00, 0.00, 1.15), (0.7, 0.7, 1.2), [188, 162, 124])];
    /// Two dolphins of sand.
    SandDolphins = 110, "dolphins of sand", 500.0, [191, 168, 132], [];
    /// Boards to throw bean bags at.
    BeanBagBoards = 111, "bean bag game", 14.0, [63, 118, 173], [];
    /// A small round net to bounce a ball on.
    BounceNet = 112, "bounce net game", 5.0, [231, 196, 48], [];
    /// A goal for beach soccer.
    BeachGoal = 113, "beach goal", 20.0, [231, 231, 229], [];
    /// Pegs to throw rings at.
    RingToss = 114, "ring toss game", 6.0, [203, 89, 63], [];
    /// Rings to swing along.
    HangingRings = 115, "hanging rings", 260.0, [63, 129, 179], [((0.00, 0.00, 3.15), (4.0, 0.1, 0.12), [63, 129, 179]), ((-0.60, -1.90, 1.50), (0.09, 0.09, 3.2), IRON), ((0.60, -1.90, 1.50), (0.09, 0.09, 3.2), IRON), ((-0.60, 1.90, 1.50), (0.09, 0.09, 3.2), IRON), ((0.60, 1.90, 1.50), (0.09, 0.09, 3.2), IRON)];
    /// Parallel bars.
    ParallelBars = 116, "parallel bars", 90.0, [63, 129, 179], [];
    /// Three bars to pull up on.
    HighBars = 117, "pull-up bars", 140.0, [63, 129, 179], [((0.00, -1.75, 1.15), (0.1, 0.1, 2.5), [63, 129, 179]), ((0.00, 0.00, 1.15), (0.1, 0.1, 2.5), [63, 129, 179]), ((0.00, 1.75, 1.15), (0.1, 0.1, 2.5), [63, 129, 179])];
    /// Ropes to climb.
    ClimbingRopeFrame = 118, "climbing ropes", 230.0, [179, 144, 101], [((0.00, 0.00, 3.30), (2.6, 0.1, 0.12), [179, 144, 101]), ((-0.60, -1.20, 1.55), (0.09, 0.09, 3.3), IRON), ((0.60, -1.20, 1.55), (0.09, 0.09, 3.3), IRON), ((-0.60, 1.20, 1.55), (0.09, 0.09, 3.3), IRON), ((0.60, 1.20, 1.55), (0.09, 0.09, 3.3), IRON)];
    /// A low beam to walk along.
    BalanceBeam = 119, "balance beam", 80.0, [188, 155, 115], [];
    /// A bench to do sit-ups on.
    SitUpBench = 120, "sit-up bench", 45.0, [63, 149, 124], [];
    /// Posts to step from one to the next.
    StepPosts = 121, "stepping posts", 160.0, [179, 144, 101], [];
    /// A rowing machine outdoors.
    OutdoorRower = 122, "rowing machine", 90.0, [218, 173, 48], [];
    /// A post with wheels to stretch arms.
    StretchPost = 123, "stretching post", 70.0, [89, 149, 179], [((0.00, 0.00, 1.10), (1.5, 0.1, 1.4), [89, 149, 179])];
    /// Grass on a small dune.
    DuneGrass = 124, "dune grass", 15.0, [166, 173, 111], [];
    /// Ice plant in flower.
    IcePlant = 125, "ice plant", 12.0, [225, 97, 173], [];
    /// Leaping dolphins in bronze.
    DolphinStatue = 126, "dolphin statue", 900.0, [105, 142, 149], [((0.00, 0.00, 0.24), (1.4, 1.6, 0.8800000000000001), STONE), ((0.00, 0.00, 1.47), (1.02, 0.85, 1.58), [105, 142, 149])];
    /// A sea lion in bronze.
    SeaLionStatue = 127, "sea lion statue", 1500.0, [101, 105, 111], [((0.00, 0.00, 0.22), (1.38, 1.6, 0.8400000000000001), STONE), ((0.00, 0.00, 1.23), (0.83, 0.93, 1.19), [101, 105, 111])];
    /// A pelican in bronze.
    PelicanStatue = 128, "pelican statue", 500.0, [149, 124, 89], [((0.00, 0.00, 0.32), (0.9, 1.27, 1.04), STONE), ((0.00, 0.00, 1.47), (0.54, 0.64, 1.26), [149, 124, 89])];
    /// A bear in bronze.
    BearStatue = 129, "bear statue", 1900.0, [129, 101, 75], [((0.00, 0.00, 0.13), (1.4, 1.6, 0.6699999999999999), STONE), ((0.00, 0.00, 1.17), (0.84, 1.27, 1.4), [129, 101, 75])];
    /// An eagle on a column.
    EagleStatue = 130, "eagle statue", 900.0, [160, 137, 89], [((0.00, 0.00, 0.72), (1.4, 1.11, 1.8399999999999999), STONE), ((0.00, 0.00, 2.46), (1.34, 0.56, 1.63), [160, 137, 89])];
    /// A stag in bronze.
    DeerStatue = 131, "deer statue", 800.0, [111, 134, 124], [((0.00, 0.00, 0.18), (1.1, 1.6, 0.76), STONE), ((0.00, 0.00, 1.69), (0.66, 0.95, 2.25), [111, 134, 124])];
    /// An elephant of stone.
    ElephantStatue = 132, "elephant statue", 2600.0, [173, 173, 170], [((0.00, 0.00, 0.05), (1.33, 1.6, 0.51), STONE), ((0.00, 0.00, 1.18), (0.8, 1.27, 1.74), [173, 173, 170])];
    /// A great tortoise in bronze.
    TortoiseStatue = 133, "tortoise statue", 900.0, [118, 139, 118], [((0.00, 0.00, 0.02), (1.11, 1.6, 0.45), STONE), ((0.00, 0.00, 0.54), (0.67, 0.84, 0.58), [118, 139, 118])];
    /// An owl carved from a trunk.
    OwlPost = 134, "carved owl", 220.0, [170, 137, 93], [((0.00, 0.00, 0.44), (0.71, 0.71, 1.27), STONE), ((0.00, 0.00, 1.51), (0.43, 0.36, 0.88), [170, 137, 93])];
    /// A statue of a surfer.
    SurferStatue = 135, "surfer statue", 1100.0, [124, 142, 129], [((0.00, 0.00, 0.22), (1.4, 1.3, 0.8400000000000001), STONE), ((0.00, 0.00, 1.60), (1.37, 0.65, 1.92), [124, 142, 129])];
    /// A statue of a fisherman.
    FishermanStatue = 136, "fisherman statue", 1300.0, [144, 124, 89], [((0.00, 0.00, 0.56), (1.3, 1.6, 1.52), STONE), ((0.00, 0.00, 2.31), (0.78, 0.81, 1.99), [144, 124, 89])];
    /// A bench with somebody reading, in bronze.
    ReadingStatue = 137, "statue of a reader", 900.0, [149, 124, 89], [((0.00, 0.00, 0.15), (1.4, 1.0, 0.71), STONE), ((0.00, 0.00, 0.98), (1.14, 0.5, 0.94), [149, 124, 89])];
    /// A statue of a dancer.
    DancerStatue = 138, "dancer statue", 700.0, [97, 124, 115], [((0.00, 0.00, 0.43), (1.29, 1.35, 1.25), STONE), ((0.00, 0.00, 2.02), (0.77, 0.68, 1.95), [97, 124, 115])];
    /// An angel of stone.
    AngelStatue = 139, "angel statue", 1500.0, [212, 209, 200], [((0.00, 0.00, 0.51), (1.4, 1.1, 1.42), STONE), ((0.00, 0.00, 2.13), (1.02, 0.55, 1.83), [212, 209, 200])];
    /// A statue of a sea captain.
    ExplorerStatue = 140, "explorer statue", 1600.0, [137, 124, 97], [((0.00, 0.00, 0.53), (1.3, 1.49, 1.46), STONE), ((0.00, 0.00, 2.21), (0.78, 0.74, 1.9), [137, 124, 97])];
    /// A statue of a guitar player.
    MusicianStatue = 141, "musician statue", 900.0, [149, 124, 85], [((0.00, 0.00, 0.12), (1.4, 1.5, 0.64), STONE), ((0.00, 0.00, 1.09), (0.92, 0.75, 1.31), [149, 124, 85])];
    /// A statue of a runner.
    RunnerStatue = 142, "runner statue", 800.0, [160, 142, 80], [((0.00, 0.00, 0.13), (1.4, 1.1, 0.66), STONE), ((0.00, 0.00, 1.39), (1.08, 0.55, 1.85), [160, 142, 80])];
    /// A sculpture of three sails.
    SailSculpture = 143, "sculpture of sails", 1400.0, [225, 226, 226], [((0.00, 0.00, 0.10), (2.0, 1.9, 0.4), STONE), ((0.00, 0.00, 2.50), (1.5, 0.3, 4.0), [225, 226, 226])];
    /// A sculpture of a wave.
    WaveSculpture = 144, "sculpture of waves", 1100.0, [63, 137, 170], [((0.00, 0.00, 0.60), (2.3, 0.8, 1.4), [63, 137, 170])];
    /// A leaning arch of steel.
    ArchSculpture = 145, "sculpture of an arch", 2400.0, [203, 89, 48], [((0.00, -1.35, 1.40), (0.5, 0.6, 2.9), [203, 89, 48]), ((0.00, 1.35, 1.40), (0.5, 0.6, 2.9), [203, 89, 48]), ((0.00, 0.00, 2.95), (2.6, 0.6, 0.45), [203, 89, 48])];
    /// A sculpture of stacked cubes.
    CubeSculpture = 146, "sculpture of cubes", 1700.0, [63, 115, 188], [((0.00, 0.00, 0.50), (1.4, 1.4, 1.2), [63, 115, 188]), ((0.00, 0.00, 1.85), (1.0, 1.0, 1.5), [63, 115, 188])];
    /// A spiral of steel.
    SpiralSculpture = 147, "spiral sculpture", 700.0, [196, 166, 89], [((0.00, 0.00, 0.10), (1.7, 1.7, 0.4), STONE), ((0.00, 0.00, 1.90), (0.8, 0.8, 3.3), [196, 166, 89])];
    /// A knot of stone.
    KnotSculpture = 148, "sculpture of a knot", 900.0, [206, 203, 197], [((0.00, 0.00, 0.30), (1.3, 1.0, 0.8), STONE), ((0.00, 0.00, 1.50), (1.3, 0.6, 1.6), [206, 203, 197])];
    /// Great stones, one on another.
    BalancedStones = 149, "balanced stones", 2200.0, [188, 182, 173], [((0.00, 0.00, 0.40), (1.1, 0.9, 1.0), [188, 182, 173]), ((0.00, 0.00, 1.70), (0.5, 0.5, 1.7), [188, 182, 173])];
    /// A tall flower of steel.
    SteelFlower = 150, "steel flower", 350.0, [211, 97, 137], [((0.00, 0.00, 1.20), (0.1, 0.1, 2.6), IRON), ((0.00, 0.00, 2.75), (1.2, 0.8, 1.0), [211, 97, 137])];
    /// A wheel that turns in the wind.
    WindSpinner = 151, "wind spinner", 180.0, [218, 160, 80], [((0.00, 0.00, 1.00), (0.1, 0.1, 2.2), IRON), ((0.00, 0.00, 2.45), (1.5, 0.2, 1.5), [218, 160, 80])];
    /// A fountain with a dolphin.
    DolphinFountain = 152, "dolphin fountain", 2800.0, [206, 203, 196], [((0.00, 0.00, 0.15), (2.9, 2.9, 0.5), STONE), ((0.00, 0.00, 0.95), (0.9, 0.6, 1.1), [206, 203, 196])];
    /// Jets of water out of the ground.
    GroundJets = 153, "water jets", 600.0, [188, 184, 179], [];
    /// A fountain with a lion's head.
    WallFountain = 154, "wall fountain", 1500.0, [200, 188, 170], [((-0.30, 0.00, 1.05), (1.7, 0.35, 2.3), [200, 188, 170]), ((0.15, 0.00, 0.20), (1.5, 0.7, 0.6), [200, 188, 170])];
    /// A ball of stone that water turns.
    BallFountain = 155, "ball fountain", 1900.0, [89, 89, 93], [((0.00, 0.00, 0.10), (1.8, 1.8, 0.4), [89, 89, 93]), ((0.00, 0.00, 0.85), (0.9, 0.9, 1.1), [89, 89, 93])];
    /// A wall with names cut in it.
    MemorialWall = 156, "memorial wall", 4200.0, [80, 80, 85], [((0.00, 0.00, 0.95), (3.0, 0.5, 2.1), [80, 80, 85])];
    /// A round gate of stone.
    MoonGate = 157, "moon gate", 3900.0, [203, 199, 188], [((0.00, -1.20, 1.30), (0.6, 0.5, 2.8), [203, 199, 188]), ((0.00, 1.20, 1.30), (0.6, 0.5, 2.8), [203, 199, 188]), ((0.00, 0.00, 2.55), (2.0, 0.5, 0.45), [203, 199, 188])];
    /// A lantern of stone.
    StoneLantern = 158, "stone lantern", 420.0, [188, 186, 179], [((0.00, 0.00, 0.45), (0.35, 0.35, 1.1), [188, 186, 179]), ((0.00, 0.00, 1.30), (0.7, 0.6, 0.7), [188, 186, 179])];
    /// A winding bench in mosaic.
    MosaicBench = 159, "mosaic bench", 1400.0, [63, 149, 179], [((0.00, 0.00, 0.35), (3.2, 0.9, 0.9), [63, 149, 179])];
    /// An ice cream cart.
    IceCreamCart = 160, "ice cream cart", 140.0, [231, 179, 191], [((0.00, 0.00, 0.60), (1.2, 0.7, 0.8), [231, 179, 191]), ((-0.20, 0.00, 2.15), (1.8, 1.8, 0.3), [231, 179, 191]), ((-0.30, 0.00, 1.50), (0.05, 0.05, 1.2), WHITE)];
    /// A cart of fruit.
    FruitCart = 161, "fruit cart", 240.0, [89, 153, 97], [((0.00, 0.00, 0.45), (1.7, 0.9, 1.1), [89, 153, 97]), ((0.00, 0.00, 2.15), (1.9, 1.2, 0.3), [89, 153, 97]), ((0.00, -0.80, 0.95), (0.06, 0.06, 2.1), IRON), ((0.00, 0.80, 0.95), (0.06, 0.06, 2.1), IRON)];
    /// A coffee cart.
    CoffeeCart = 162, "coffee cart", 260.0, [89, 124, 118], [((0.00, 0.00, 0.45), (1.5, 0.75, 1.1), [89, 124, 118]), ((0.00, 0.00, 2.29), (1.7, 1.1, 0.3), [89, 124, 118]), ((0.00, -0.70, 1.02), (0.06, 0.06, 2.24), IRON), ((0.00, 0.70, 1.02), (0.06, 0.06, 2.24), IRON)];
    /// A pretzel cart.
    PretzelCart = 163, "pretzel cart", 150.0, [218, 173, 56], [((0.00, 0.00, 0.55), (1.2, 0.65, 0.8), [218, 173, 56]), ((0.00, 0.00, 1.75), (1.2, 0.7, 0.1), [218, 173, 56]), ((0.00, -0.50, 0.80), (0.05, 0.05, 1.8), IRON), ((0.00, 0.50, 0.80), (0.05, 0.05, 1.8), IRON)];
    /// A cart that presses oranges.
    JuiceCart = 164, "juice cart", 190.0, [231, 137, 39], [((0.00, 0.00, 0.50), (1.5, 0.7, 1.1), [231, 137, 39]), ((-0.30, 0.00, 2.05), (1.5, 0.06, 0.35), [231, 137, 39]), ((-0.30, -0.74, 1.00), (0.06, 0.06, 2.2), IRON), ((-0.30, 0.74, 1.00), (0.06, 0.06, 2.2), IRON)];
    /// A cart of roasted corn.
    CornCart = 165, "corn cart", 170.0, [218, 184, 48], [((0.00, 0.00, 0.70), (1.3, 0.7, 0.5), [218, 184, 48]), ((-0.30, 0.00, 2.10), (1.7, 1.7, 0.3), [218, 184, 48]), ((-0.30, 0.00, 1.40), (0.05, 0.05, 1.3), TIMBER)];
    /// A cotton candy cart.
    CottonCandyCart = 166, "cotton candy cart", 110.0, [229, 173, 196], [((0.00, 0.00, 0.65), (1.0, 0.65, 0.9), [229, 173, 196]), ((-0.10, 0.00, 2.00), (1.1, 0.9, 0.3), [229, 173, 196]), ((-0.30, -0.45, 0.90), (0.05, 0.05, 2.0), IRON), ((-0.30, 0.45, 0.90), (0.05, 0.05, 2.0), IRON)];
    /// A taco stand.
    TacoStand = 167, "taco stand", 280.0, [63, 153, 137], [((0.00, 0.00, 0.45), (1.9, 0.75, 1.1), [63, 153, 137]), ((0.00, 0.00, 2.35), (2.2, 1.4, 0.3), [63, 153, 137]), ((0.00, -0.90, 1.05), (0.06, 0.06, 2.3), IRON), ((0.00, 0.90, 1.05), (0.06, 0.06, 2.3), IRON)];
    /// A lemonade stand.
    LemonadeStand = 168, "lemonade stand", 60.0, [229, 203, 80], [((0.00, 0.00, 0.40), (1.35, 0.55, 1.0), [229, 203, 80]), ((0.00, 0.00, 1.95), (1.35, 0.06, 0.36), [229, 203, 80]), ((0.00, -0.60, 0.90), (0.07, 0.07, 2.0), TIMBER), ((0.00, 0.60, 0.90), (0.07, 0.07, 2.0), TIMBER)];
    /// A cart of souvenirs.
    SouvenirCart = 169, "souvenir cart", 210.0, [188, 89, 80], [((0.00, 0.00, 0.45), (1.5, 0.75, 1.1), [188, 89, 80]), ((0.00, 0.00, 2.20), (1.7, 1.1, 0.3), [188, 89, 80]), ((0.00, -0.70, 0.98), (0.06, 0.06, 2.15), IRON), ((0.00, 0.70, 0.98), (0.06, 0.06, 2.15), IRON)];
    /// A cart of hats and sunglasses.
    HatCart = 170, "hat cart", 130.0, [63, 137, 173], [((0.00, 0.00, 0.35), (1.3, 0.65, 0.9), [63, 137, 173]), ((-0.20, 0.00, 1.40), (1.3, 0.08, 1.2), WHITE), ((0.00, 0.00, 2.03), (1.4, 0.6, 0.07), [63, 137, 173])];
    /// A cart of old books.
    BookCart = 171, "book cart", 240.0, [137, 105, 69], [((0.00, 0.00, 0.50), (1.55, 0.7, 0.5), [137, 105, 69]), ((-0.17, 0.00, 1.10), (1.55, 0.35, 0.9), [137, 105, 69])];
    /// The stand of a portrait painter.
    PaintersStand = 172, "portrait stand", 25.0, [179, 144, 97], [];
    /// A stand of shirts.
    ShirtStand = 173, "shirt stand", 90.0, [231, 229, 221], [((0.00, 0.00, 0.45), (1.9, 0.9, 1.1), [231, 229, 221]), ((0.00, 0.00, 2.45), (2.2, 1.4, 0.3), [231, 229, 221]), ((0.00, -0.90, 1.10), (0.06, 0.06, 2.4), IRON), ((0.00, 0.90, 1.10), (0.06, 0.06, 2.4), IRON)];
    /// A stall of potted plants.
    PlantStall = 174, "plant stall", 140.0, [149, 118, 80], [((0.00, 0.00, 0.35), (1.7, 0.9, 0.9), [149, 118, 80]), ((-0.20, 0.00, 1.00), (1.7, 0.4, 0.5), LEAF)];
    /// A bike taxi.
    Pedicab = 175, "bike taxi", 90.0, [203, 89, 63], [];
    /// A bike that carries things.
    CargoBike = 176, "cargo bike", 45.0, [63, 149, 149], [];
    /// A small robot that brings things.
    DeliveryRobot = 177, "delivery robot", 35.0, [231, 231, 229], [];
    /// A curved bench.
    CurvedBench = 178, "curved bench", 190.0, [173, 142, 101], [];
    /// A bench that swings from a frame.
    SwingBench = 179, "swing bench", 130.0, [160, 124, 85], [((0.00, 0.00, 2.10), (2.1, 0.1, 0.1), IRON), ((0.00, 0.00, 0.50), (1.6, 0.5, 0.1), [160, 124, 85]), ((-0.40, -1.08, 1.00), (0.08, 0.08, 2.2), IRON), ((0.40, -1.08, 1.00), (0.08, 0.08, 2.2), IRON), ((-0.40, 1.08, 1.00), (0.08, 0.08, 2.2), IRON), ((0.40, 1.08, 1.00), (0.08, 0.08, 2.2), IRON)];
    /// A bench with arms of iron.
    IronBench = 180, "iron bench", 75.0, [48, 93, 75], [];
    /// A bench that charges phones.
    ChargingBench = 181, "charging bench", 320.0, [225, 225, 222], [];
    /// A ping-pong table of stone.
    StonePingPong = 182, "ping-pong table", 900.0, [63, 137, 124], [((0.00, 0.00, 0.70), (2.7, 1.5, 0.12), [63, 137, 124]), ((0.00, 0.00, 0.30), (1.6, 0.8, 0.7), STONE)];
    /// A painted piano for everyone.
    StreetPiano = 183, "street piano", 230.0, [225, 153, 63], [((-0.05, 0.00, 0.55), (1.45, 0.55, 1.3), [225, 153, 63])];
    /// Round seats of stone.
    StoneSeats = 184, "stone seats", 1100.0, [196, 188, 173], [];
    /// A bike pump for everyone.
    BikePump = 185, "bike pump", 25.0, [39, 129, 188], [];
    /// A palm in a large pot.
    PottedPalm = 186, "potted palm", 160.0, [196, 188, 173], [((0.00, 0.00, 0.25), (0.8, 0.8, 0.7), [196, 188, 173]), ((0.00, 0.00, 1.83), (1.6, 1.6, 0.67), LEAF)];
    /// An olive tree in a pot.
    PottedOlive = 187, "potted olive tree", 190.0, [184, 121, 85], [((0.00, 0.00, 0.23), (0.75, 0.75, 0.65), [184, 121, 85]), ((0.00, 0.00, 1.71), (1.0, 1.0, 0.82), LEAF)];
    /// An orange tree in a white tub.
    PottedOrangeTree = 188, "potted orange tree", 150.0, [231, 229, 221], [((0.00, 0.00, 0.23), (0.6, 0.6, 0.65), [231, 229, 221]), ((0.00, 0.00, 1.54), (0.9, 0.9, 0.88), LEAF)];
    /// A clipped box tree in a pot.
    ClippedBoxPot = 189, "clipped box tree", 80.0, [69, 75, 80], [((0.00, 0.00, 0.20), (0.45, 0.45, 0.6), [69, 75, 80]), ((0.00, 0.00, 1.10), (0.42, 0.42, 1.2), LEAF)];
    /// Bougainvillea in a pot.
    BougainvilleaPot = 190, "potted bougainvillea", 90.0, [184, 121, 85], [((0.00, 0.00, 0.20), (0.65, 0.65, 0.6), [184, 121, 85]), ((0.00, 0.00, 1.16), (0.7, 0.7, 1.22), [176, 52, 128])];
    /// Birds of paradise in a pot.
    ParadiseFlowerPot = 191, "bird of paradise", 95.0, [89, 134, 149], [((0.00, 0.00, 0.19), (0.65, 0.65, 0.58), [89, 134, 149]), ((0.00, 0.00, 1.05), (0.8, 0.8, 0.9), LEAF)];
    /// A trough of agaves.
    AgaveTrough = 192, "trough of agaves", 340.0, [166, 164, 160], [((0.00, 0.00, 0.20), (1.5, 0.5, 0.6), [166, 164, 160]), ((0.00, 0.00, 0.70), (1.3, 0.4, 0.4), LEAF)];
    /// A box of lavender.
    LavenderBox = 193, "box of lavender", 70.0, [155, 124, 89], [((0.00, 0.00, 0.15), (1.1, 0.42, 0.5), [155, 124, 89]), ((0.00, 0.00, 0.60), (1.0, 0.35, 0.45), [126, 110, 158])];
    /// A post with hanging flowers.
    HangingBaskets = 194, "flower post", 110.0, [48, 89, 69], [((0.00, 0.00, 1.50), (0.12, 0.12, 3.2), [48, 89, 69]), ((0.00, -0.55, 2.30), (0.45, 0.45, 0.4), LEAF), ((0.00, 0.55, 2.30), (0.45, 0.45, 0.4), LEAF)];
    /// A post with banners.
    BannerPost = 195, "banner post", 120.0, [56, 124, 170], [((0.00, 0.00, 2.08), (0.12, 0.12, 4.36), IRON), ((0.00, -0.39, 3.30), (0.58, 0.04, 1.4), [226, 138, 58]), ((0.00, 0.39, 3.30), (0.58, 0.04, 1.4), [56, 124, 170])];
    /// Posts with chains between them.
    ChainedPosts = 196, "posts with chains", 90.0, [63, 66, 69], [];
    /// A post that fills water bottles.
    WaterRefillPost = 197, "water bottle filler", 110.0, [56, 149, 179], [((0.00, 0.00, 0.60), (0.4, 0.3, 1.35), [56, 149, 179])];
    /// Three bins for sorting.
    SortingBins = 198, "sorting bins", 95.0, [97, 101, 105], [((0.00, 0.00, 0.45), (1.39, 0.43, 1.09), [97, 101, 105])];
    /// An arch that sprays cool mist.
    MistArch = 199, "mist arch", 70.0, [63, 153, 179], [((0.00, -1.10, 0.90), (0.1, 0.1, 2.0), [63, 153, 179]), ((0.00, 1.10, 0.90), (0.1, 0.1, 2.0), [63, 153, 179]), ((0.00, 0.00, 2.35), (1.6, 0.1, 0.12), [63, 153, 179])];
    /// A mirror on a post at a corner.
    CornerMirror = 200, "corner mirror", 30.0, [225, 124, 48], [((0.00, 0.00, 1.27), (0.07, 0.07, 2.74), IRON), ((0.05, 0.00, 2.35), (0.75, 0.12, 0.75), [225, 124, 48])];
    /// A sign that shows how fast you go.
    SpeedDisplay = 201, "speed display", 45.0, [229, 196, 48], [((0.00, 0.00, 1.50), (0.08, 0.08, 3.2), IRON), ((0.00, 0.00, 2.35), (0.75, 0.08, 1.0), [229, 196, 48])];
    /// A stand for parking cars for guests.
    ValetStand = 202, "valet stand", 60.0, [111, 63, 48], [((0.00, 0.00, 0.50), (0.62, 0.45, 1.2), [111, 63, 48]), ((0.00, 0.00, 2.15), (1.7, 1.7, 0.3), [168, 48, 62]), ((-0.20, 0.00, 1.60), (0.05, 0.05, 1.1), IRON)];
    /// A pillar that shows the way.
    WayPillar = 203, "street map pillar", 260.0, [48, 89, 118], [((0.00, 0.00, 1.07), (0.6, 0.25, 2.35), [48, 89, 118])];
    /// A sign where cabs wait.
    CabRankSign = 204, "cab rank sign", 35.0, [231, 196, 48], [((0.00, 0.00, 1.27), (0.07, 0.07, 2.75), IRON), ((0.00, 0.00, 2.35), (0.62, 0.06, 0.7), [231, 196, 48])];
    /// A metal rail for crowds.
    CrowdRail = 205, "crowd barrier", 20.0, [196, 199, 200], [];
    /// A plastic barrier filled with water.
    WaterBarrier = 206, "water-filled barrier", 60.0, [225, 105, 39], [((0.00, 0.00, 0.40), (1.5, 0.35, 1.0), [225, 105, 39])];
    /// Steel plates over a trench.
    RoadPlates = 207, "steel road plates", 900.0, [111, 108, 105], [];
    /// A guard round an open manhole.
    HoleGuard = 208, "manhole guard", 25.0, [225, 179, 48], [];
    /// A striped drum for the road.
    TrafficDrum = 209, "traffic drum", 18.0, [229, 111, 39], [];
    /// A sign for a way round.
    DetourSign = 210, "detour sign", 14.0, [231, 137, 39], [];
    /// A sign for works ahead.
    RoadworksSign = 211, "roadworks sign", 16.0, [231, 137, 39], [((0.00, 0.00, 1.45), (1.0, 0.05, 1.0), [231, 137, 39]), ((0.00, 0.00, 0.90), (0.06, 0.06, 2.0), IRON)];
    /// A traffic light on wheels.
    RoadLightTrailer = 212, "portable traffic light", 280.0, [229, 188, 48], [((0.00, 0.00, 0.35), (1.0, 0.9, 0.7), [229, 188, 48]), ((-0.10, 0.00, 1.60), (0.1, 0.1, 2.0), [229, 188, 48]), ((0.00, 0.00, 2.50), (0.34, 0.24, 0.95), IRON)];
    /// A pile of traffic cones.
    ConePile = 213, "pile of cones", 15.0, [225, 105, 39], [];
    /// A sign for people crossing.
    WalkersAheadSign = 214, "pedestrian sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A school crossing sign.
    SchoolSign = 215, "school sign", 22.0, [196, 225, 39], [((0.00, 0.00, 1.27), (0.07, 0.07, 2.75), IRON), ((0.00, 0.00, 2.40), (0.74, 0.05, 0.7), [196, 225, 39])];
    /// A sign for a winding road.
    BendsSign = 216, "winding road sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A steep hill sign.
    SteepHillSign = 217, "steep hill sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A sign for deer on the road.
    DeerSign = 218, "deer sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A slippery road sign.
    SlipperySign = 219, "slippery road sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A dead end sign.
    DeadEndSign = 220, "dead end sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A speed bump sign.
    BumpAheadSign = 221, "speed bump sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A sign for traffic lights ahead.
    LightsAheadSign = 222, "traffic light ahead sign", 24.0, [237, 188, 25], [((0.00, 0.00, 1.34), (0.07, 0.07, 2.88), IRON), ((0.00, 0.00, 2.38), (1.0, 0.05, 1.0), [237, 188, 25])];
    /// A sign for street cleaning days.
    StreetCleaningSign = 223, "street cleaning sign", 16.0, [196, 48, 39], [((0.00, 0.00, 1.11), (0.07, 0.07, 2.43), IRON), ((0.00, 0.00, 2.21), (0.25, 0.05, 0.45), [196, 48, 39])];
    /// A sign for disabled parking.
    DisabledParkingSign = 224, "disabled parking sign", 16.0, [48, 105, 188], [((0.00, 0.00, 0.96), (0.07, 0.07, 2.13), IRON), ((0.00, 0.00, 1.90), (0.25, 0.05, 0.45), [48, 105, 188])];
    /// A parking sign.
    ParkingPlaceSign = 225, "car park sign", 20.0, [48, 105, 188], [((0.00, 0.00, 1.22), (0.07, 0.07, 2.65), IRON), ((0.00, 0.00, 2.35), (0.55, 0.05, 0.6), [48, 105, 188])];
    /// A hospital sign.
    HospitalSign = 226, "hospital sign", 20.0, [48, 105, 188], [((0.00, 0.00, 1.22), (0.07, 0.07, 2.65), IRON), ((0.00, 0.00, 2.35), (0.55, 0.05, 0.6), [48, 105, 188])];
    /// A bike route sign.
    BikeRouteSign = 227, "bike route sign", 18.0, [39, 137, 89], [((0.00, 0.00, 1.16), (0.07, 0.07, 2.53), IRON), ((0.00, 0.00, 2.28), (0.55, 0.05, 0.5), [39, 137, 89])];
    /// A keep right sign.
    KeepRightSign = 228, "keep right sign", 20.0, [234, 234, 231], [((0.00, 0.00, 1.24), (0.07, 0.07, 2.68), IRON), ((0.00, 0.00, 2.31), (0.55, 0.05, 0.75), [234, 234, 231])];
    /// A no U-turn sign.
    NoUTurnSign = 229, "no u-turn sign", 20.0, [196, 48, 39], [((0.00, 0.00, 1.22), (0.07, 0.07, 2.65), IRON), ((0.00, 0.00, 2.35), (0.55, 0.05, 0.6), [196, 48, 39])];
    /// Two street name signs.
    StreetNameSign = 230, "street name sign", 26.0, [39, 137, 89], [((0.00, 0.00, 1.43), (0.07, 0.07, 3.06), IRON), ((0.00, 0.00, 2.91), (0.8, 0.05, 0.3), [39, 137, 89])];
    /// A carved sign to the beach.
    BeachWaySign = 231, "sign to the beach", 60.0, [80, 149, 158], [((0.00, 0.00, 1.40), (1.3, 0.1, 0.9), [80, 149, 158]), ((0.00, 0.00, 0.55), (0.12, 0.12, 1.3), TIMBER)];
    /// A sign for a scenic view.
    ViewpointSign = 232, "viewpoint sign", 55.0, [149, 111, 80], [((0.00, 0.00, 1.55), (1.15, 0.1, 0.85), [149, 111, 80]), ((0.00, -0.45, 0.55), (0.12, 0.12, 1.3), TIMBER), ((0.00, 0.45, 0.55), (0.12, 0.12, 1.3), TIMBER)];
    /// A flashing light at a crossing.
    FlashingBeacon = 233, "flashing crossing sign", 70.0, [237, 188, 25], [((0.00, 0.00, 1.52), (0.09, 0.09, 3.24), IRON), ((0.00, 0.00, 2.30), (0.95, 0.1, 1.0), [237, 188, 25])];
    /// A street lamp with five globes.
    GlobeStreetLamp = 234, "lamp with globes", 120.0, [63, 75, 69], [((0.00, 0.00, 1.60), (0.12, 0.12, 3.41), IRON), ((0.00, 0.00, 3.10), (1.1, 0.3, 0.5), WHITE)];
    /// A street lamp with its own solar panel.
    SolarStreetLamp = 235, "solar street lamp", 110.0, [188, 191, 196], [((0.00, 0.00, 2.19), (0.12, 0.12, 4.57), IRON), ((-0.10, 0.00, 4.35), (0.9, 0.9, 0.1), [188, 191, 196])];
    /// A low light beside a path.
    PathLight = 236, "path light", 7.0, [80, 80, 85], [];
    /// A bench with an advertisement.
    BusBench = 237, "bench with an advertisement", 90.0, [63, 124, 170], [((0.15, 0.00, 0.55), (1.8, 0.12, 0.75), [63, 124, 170])];
    /// A heavy planter that keeps cars out.
    PlanterBarrier = 238, "planter barrier", 1300.0, [188, 186, 181], [((0.00, 0.00, 0.30), (2.0, 0.95, 0.75), [188, 186, 181]), ((0.00, 0.00, 0.95), (1.7, 0.7, 0.6), LEAF)];
    /// A cabinet with telephone lines.
    TelephoneCabinet = 239, "telephone cabinet", 160.0, [160, 170, 155], [((0.00, 0.00, 0.62), (1.0, 0.4, 1.45), [160, 170, 155])];
    /// A transformer on the ground.
    GroundTransformer = 240, "transformer", 1100.0, [75, 124, 93], [((0.00, 0.00, 0.48), (1.3, 1.2, 1.17), [75, 124, 93])];
    /// A post that marks a buried pipe.
    PipelineMarker = 241, "pipeline marker", 6.0, [237, 188, 25], [];
    /// Water pipes with valves.
    WaterValves = 242, "water valves", 180.0, [48, 105, 188], [];
    /// A mast for mobile phones.
    PhoneMast = 243, "phone mast", 1500.0, [188, 191, 196], [((0.00, 0.00, 5.55), (0.3, 0.3, 11.3), IRON), ((0.00, 0.00, 10.30), (1.9, 1.7, 1.9), [188, 191, 196])];
    /// An azalea in full flower.
    AzaleaBush = 244, "azalea", 18.0, [225, 97, 149], [];
    /// A lantana bush.
    LantanaBush = 245, "lantana", 16.0, [231, 162, 48], [];
    /// A rosemary bush.
    RosemaryBush = 246, "rosemary", 9.0, [124, 129, 196], [];
    /// A sagebrush of the hills.
    SageBrush = 247, "sagebrush", 12.0, [144, 155, 139], [];
    /// Tufts of blue grass.
    BlueFescue = 248, "blue fescue", 4.0, [129, 158, 162], [];
    /// A large aloe in flower.
    AloePlant = 249, "aloe", 15.0, [124, 162, 124], [];
    /// A sago palm.
    SagoPalm = 250, "sago palm", 60.0, [75, 134, 56], [];
    /// Irises.
    IrisBed = 251, "bed of irises", 12.0, [124, 89, 188], [];
    /// Blue African lilies.
    AfricanLilies = 252, "African lilies", 10.0, [105, 124, 203], [];
    /// Golden poppies.
    GoldenPoppies = 253, "golden poppies", 5.0, [243, 149, 25], [];
    /// Daffodils.
    Daffodils = 254, "bed of daffodils", 6.0, [243, 206, 48], [];
    /// Marigolds.
    Marigolds = 255, "bed of marigolds", 7.0, [243, 153, 25], [];
    /// Red geraniums.
    GeraniumBed = 256, "bed of geraniums", 9.0, [225, 48, 56], [];
    /// Large dahlias.
    Dahlias = 257, "bed of dahlias", 10.0, [203, 48, 97], [];
    /// Foxgloves.
    Foxgloves = 258, "bed of foxgloves", 8.0, [203, 111, 170], [];
    /// A hibiscus bush.
    HibiscusBush = 259, "hibiscus", 30.0, [218, 56, 69], [((0.00, 0.00, 0.60), (0.93, 0.9, 1.14), LEAF)];
    /// An oleander bush.
    OleanderBush = 260, "oleander", 60.0, [225, 124, 162], [((0.00, 0.00, 1.14), (1.31, 1.38, 2.16), LEAF)];
    /// A camellia bush.
    CamelliaBush = 261, "camellia", 45.0, [229, 149, 170], [((0.00, 0.00, 0.94), (0.86, 0.89, 1.78), LEAF)];
    /// A manzanita with red branches.
    ManzanitaBush = 262, "manzanita", 50.0, [160, 75, 48], [((0.00, 0.00, 0.86), (1.48, 1.38, 1.63), LEAF)];
    /// A butterfly bush.
    ButterflyBush = 263, "butterfly bush", 40.0, [134, 89, 179], [((0.00, 0.00, 0.88), (1.38, 1.22, 1.66), LEAF)];
    /// A plant with huge leaves.
    ElephantEars = 264, "elephant ears", 25.0, [69, 144, 69], [((0.00, 0.00, 0.69), (1.43, 1.32, 1.31), LEAF)];
    /// A clump of birds of paradise.
    ParadiseClump = 265, "clump of birds of paradise", 40.0, [237, 144, 39], [((0.00, 0.00, 0.90), (1.07, 1.08, 1.71), LEAF)];
    /// Tall hollyhocks.
    Hollyhocks = 266, "hollyhocks", 8.0, [218, 89, 137], [((0.00, 0.00, 0.99), (0.96, 0.58, 1.89), LEAF)];
    /// A clump of bamboo.
    BambooClump = 267, "bamboo", 45.0, [137, 170, 69], [((0.00, 0.00, 1.60), (1.45, 1.52, 3.05), LEAF)];
    /// A yucca in flower.
    SpanishYucca = 268, "yucca", 70.0, [111, 144, 111], [((0.00, 0.00, 1.04), (1.05, 1.09, 1.98), LEAF)];
    /// A clipped hedge.
    ClippedHedge = 269, "clipped hedge", 90.0, [69, 124, 63], [((0.00, 0.00, 0.47), (2.11, 0.66, 1.15), LEAF)];
    /// A hedge in flower.
    FloweringHedge = 270, "flowering hedge", 90.0, [225, 89, 149], [((0.00, 0.00, 0.59), (2.14, 0.73, 1.39), LEAF)];
    /// Roses on a lattice.
    ClimbingRoses = 271, "climbing roses", 25.0, [225, 89, 111], [((0.00, 0.00, 1.00), (1.3, 0.12, 1.9), LEAF)];
    /// An arch cut out of a hedge.
    HedgeArch = 272, "hedge arch", 190.0, [69, 124, 63], [((0.00, -0.95, 1.00), (0.6, 0.7, 2.2), LEAF), ((0.00, 0.95, 1.00), (0.6, 0.7, 2.2), LEAF), ((0.00, 0.00, 2.40), (2.5, 0.7, 0.8), LEAF)];
    /// A bush cut in a spiral.
    SpiralTopiary = 273, "spiral topiary", 70.0, [69, 124, 63], [((0.00, 0.00, 1.00), (0.45, 0.45, 2.0), LEAF)];
    /// A bush cut in a cone.
    ConeTopiary = 274, "cone topiary", 70.0, [69, 124, 63], [((0.00, 0.00, 0.70), (0.55, 0.55, 1.2), LEAF), ((0.00, 0.00, 1.45), (0.25, 0.25, 0.7), LEAF)];
    /// A bush cut like a rabbit.
    RabbitTopiary = 275, "rabbit topiary", 90.0, [69, 124, 63], [((0.00, 0.00, 0.70), (0.7, 1.1, 1.3), LEAF), ((0.30, 0.00, 1.50), (0.35, 0.4, 0.9), LEAF)];
    /// Tomatoes in wire cages.
    TomatoPlants = 276, "tomato plants", 20.0, [218, 63, 39], [((0.00, 0.00, 0.55), (1.5, 0.35, 1.0), LEAF)];
    /// A row of grape vines.
    GrapeVines = 277, "grape vines", 60.0, [97, 39, 97], [((0.00, 0.00, 1.00), (2.2, 0.3, 1.0), LEAF)];
    /// Beans on poles.
    BeanPoles = 278, "bean poles", 12.0, [80, 149, 63], [((0.00, 0.00, 0.90), (0.6, 0.6, 1.9), LEAF)];
    /// Pumpkins on their vines.
    PumpkinPatch = 279, "pumpkin patch", 45.0, [237, 137, 39], [];
    /// Rows of lettuce.
    LettuceRows = 280, "rows of lettuce", 15.0, [124, 179, 80], [];
    /// A spiral bed of herbs.
    HerbSpiral = 281, "herb spiral", 420.0, [188, 182, 170], [((0.00, 0.00, 0.35), (1.5, 1.5, 0.8), [188, 182, 170])];
    /// Strawberries in stacked pots.
    StrawberryTower = 282, "strawberry tower", 60.0, [184, 121, 85], [((0.00, 0.00, 0.60), (0.6, 0.6, 1.2), [184, 121, 85])];
    /// An outdoor unit for cooling.
    CoolingUnit = 283, "cooling unit", 110.0, [206, 203, 196], [((0.00, 0.00, 0.35), (0.85, 0.91, 0.9), [206, 203, 196])];
    /// A large propane tank.
    PropaneTank = 284, "propane tank", 240.0, [231, 231, 229], [((0.00, 0.00, 0.75), (2.1, 0.9, 0.95), [231, 231, 229])];
    /// A generator for power cuts.
    StandbyGenerator = 285, "standby generator", 260.0, [218, 215, 203], [((0.00, 0.00, 0.34), (1.3, 0.75, 0.88), [218, 215, 203])];
    /// A pump and a filter for a pool.
    PoolPump = 286, "pool pump", 60.0, [63, 69, 75], [((0.00, -0.42, 0.50), (0.55, 0.55, 1.0), [63, 69, 75]), ((0.00, 0.35, 0.30), (0.8, 0.3, 0.5), IRON)];
    /// A battery for a house with solar panels.
    HomeBattery = 287, "home battery", 140.0, [231, 231, 231], [((0.00, 0.00, 0.65), (1.06, 0.16, 1.5), [231, 231, 231])];
    /// A mailbox on a post.
    CurbMailbox = 288, "mailbox on a post", 14.0, [63, 69, 75], [((0.00, 0.00, 1.10), (0.2, 0.5, 0.25), [63, 69, 75]), ((0.00, 0.00, 0.50), (0.1, 0.1, 1.1), TIMBER)];
    /// A mailbox in a brick pillar.
    BrickMailbox = 289, "brick mailbox", 620.0, [162, 97, 75], [((0.00, 0.00, 0.55), (0.62, 0.62, 1.3), [162, 97, 75]), ((0.00, 0.00, 1.25), (0.74, 0.74, 0.25), STONE)];
    /// A stone with the number of the house.
    NumberStone = 290, "number stone", 190.0, [179, 173, 164], [];
    /// A lantern on a post by the path.
    PorchLanternPost = 291, "garden lantern", 28.0, [48, 53, 56], [((0.00, 0.00, 1.02), (0.08, 0.08, 2.24), [48, 53, 56]), ((0.00, 0.00, 1.95), (0.22, 0.22, 0.35), YELLOW)];
    /// A white bench with slats.
    PorchBench = 292, "porch bench", 26.0, [229, 229, 225], [((0.00, 0.00, 0.43), (1.4, 0.5, 0.07), [229, 229, 225]), ((-0.25, 0.00, 0.70), (1.4, 0.05, 0.5), [229, 229, 225])];
    /// A box for parcels by the door.
    ParcelDropBox = 293, "parcel box", 40.0, [89, 97, 108], [((0.00, 0.00, 0.42), (0.45, 0.4, 1.03), [89, 97, 108])];
    /// Flowers in crates by a door.
    MilkCratePlanter = 294, "flowers in crates", 18.0, [218, 97, 63], [];
    /// A tall board that says welcome.
    WelcomePlank = 295, "welcome board", 6.0, [191, 158, 115], [];
    /// A gazebo with six posts.
    GardenGazebo = 296, "gazebo", 900.0, [231, 231, 227], [((0.00, 0.00, 0.05), (3.2, 3.0, 0.3), [231, 231, 227]), ((0.00, 0.00, 2.75), (3.6, 3.2, 0.7), IRON), ((0.00, 0.00, 3.50), (1.2, 1.2, 1.2), IRON), ((-0.80, -1.40, 1.15), (0.1, 0.1, 2.5), IRON), ((0.80, -1.40, 1.15), (0.1, 0.1, 2.5), IRON), ((-0.80, 1.40, 1.15), (0.1, 0.1, 2.5), IRON), ((0.80, 1.40, 1.15), (0.1, 0.1, 2.5), IRON)];
    /// A tree house with a ladder.
    TreeHouse = 297, "tree house", 1600.0, [166, 129, 93], [((0.00, 0.00, 1.00), (0.55, 0.55, 2.2), TIMBER), ((0.10, 0.00, 2.50), (1.8, 1.7, 1.3), [166, 129, 93]), ((0.00, 0.00, 4.30), (3.7, 3.6, 2.2), LEAF)];
    /// A bench for potting plants.
    PottingBench = 298, "potting bench", 45.0, [170, 137, 101], [((0.00, 0.00, 0.93), (1.35, 0.6, 0.08), [170, 137, 101]), ((-0.25, 0.00, 1.25), (1.3, 0.06, 0.65), [170, 137, 101]), ((-0.25, -0.60, 0.40), (0.07, 0.07, 1.0), TIMBER), ((0.25, -0.60, 0.40), (0.07, 0.07, 1.0), TIMBER), ((-0.25, 0.60, 0.40), (0.07, 0.07, 1.0), TIMBER), ((0.25, 0.60, 0.40), (0.07, 0.07, 1.0), TIMBER)];
    /// A pond with koi.
    KoiPond = 299, "koi pond", 900.0, [173, 170, 162], [];
    /// A kitchen for a garden.
    OutdoorKitchen = 300, "outdoor kitchen", 820.0, [179, 173, 164], [((0.00, 0.00, 0.40), (2.4, 0.7, 1.0), [179, 173, 164]), ((0.00, -0.45, 1.10), (0.85, 0.55, 0.45), IRON)];
    /// A shower in the open.
    OutdoorShower = 301, "outdoor shower", 90.0, [170, 137, 101], [((-0.48, 0.00, 1.15), (1.15, 0.06, 2.3), [170, 137, 101]), ((0.00, 0.00, 0.05), (1.1, 0.9, 0.1), [170, 137, 101])];
    /// A house for hens with a ramp.
    RaisedHenHouse = 302, "raised hen house", 120.0, [188, 80, 63], [((0.00, 0.00, 0.85), (1.2, 0.95, 0.8), [188, 80, 63]), ((0.00, 0.00, 1.40), (1.45, 1.15, 0.4), IRON), ((-0.38, -0.50, 0.20), (0.07, 0.07, 0.6), TIMBER), ((0.38, -0.50, 0.20), (0.07, 0.07, 0.6), TIMBER), ((-0.38, 0.50, 0.20), (0.07, 0.07, 0.6), TIMBER), ((0.38, 0.50, 0.20), (0.07, 0.07, 0.6), TIMBER)];
    /// A large smoker for meat.
    BarrelSmoker = 303, "barrel smoker", 210.0, [48, 48, 51], [((0.00, -0.10, 0.95), (1.5, 0.7, 0.7), [48, 48, 51]), ((-0.10, -0.75, 1.60), (0.16, 0.16, 1.0), [48, 48, 51])];
    /// A tub of ice and bottles.
    DrinksTub = 304, "tub of drinks", 35.0, [188, 191, 194], [];
    /// Coloured lights between two poles.
    PartyLights = 305, "party lights", 50.0, [179, 144, 105], [((0.00, -2.00, 1.20), (0.05, 0.05, 2.6), TIMBER), ((0.00, 2.00, 1.20), (0.05, 0.05, 2.6), TIMBER)];
    /// A table set for a birthday.
    BirthdayTable = 306, "birthday table", 55.0, [124, 179, 218], [((0.00, 0.00, 0.33), (1.75, 0.82, 0.85), [124, 179, 218]), ((0.00, 0.00, 0.90), (0.35, 0.35, 0.3), WHITE)];
    /// A castle to jump in.
    BounceCastle = 307, "bounce castle", 240.0, [218, 63, 63], [((0.00, 0.00, 0.20), (3.6, 3.5, 0.6), YELLOW), ((-1.50, 0.00, 1.00), (3.2, 0.3, 1.4), [218, 63, 63]), ((-1.50, -1.60, 1.35), (0.6, 0.6, 2.9), [218, 63, 63]), ((-1.50, 1.60, 1.35), (0.6, 0.6, 2.9), [218, 63, 63]), ((1.50, -1.60, 1.35), (0.6, 0.6, 2.9), [218, 63, 63]), ((1.50, 1.60, 1.35), (0.6, 0.6, 2.9), [218, 63, 63])];
    /// A large tent for a party.
    PartyMarquee = 308, "party tent", 380.0, [225, 225, 222], [((0.00, 0.00, 2.50), (4.9, 5.9, 0.9), [225, 225, 222]), ((0.00, 0.00, 3.25), (2.4, 3.4, 0.8), [225, 225, 222]), ((-2.90, -2.40, 1.05), (0.08, 0.08, 2.3), IRON), ((2.90, -2.40, 1.05), (0.08, 0.08, 2.3), IRON), ((-2.90, 2.40, 1.05), (0.08, 0.08, 2.3), IRON), ((2.90, 2.40, 1.05), (0.08, 0.08, 2.3), IRON)];
    /// An arch of balloons.
    BalloonArch = 309, "balloon arch", 9.0, [231, 124, 170], [((0.00, -1.35, 0.90), (0.35, 0.35, 1.8), [231, 124, 170]), ((0.00, 1.35, 0.90), (0.35, 0.35, 1.8), [231, 124, 170]), ((0.00, 0.00, 2.10), (2.0, 0.35, 0.4), [231, 124, 170])];
    /// A high chair for a tennis umpire.
    UmpireChair = 310, "umpire chair", 55.0, [63, 124, 101], [((0.00, 0.00, 1.57), (0.6, 0.55, 0.1), TIMBER), ((0.00, 0.00, 2.98), (0.95, 0.9, 0.2), WHITE), ((-0.40, -0.40, 0.70), (0.06, 0.06, 1.6), IRON), ((0.40, -0.40, 0.70), (0.06, 0.06, 1.6), IRON), ((-0.40, 0.40, 0.70), (0.06, 0.06, 1.6), IRON), ((0.40, 0.40, 0.70), (0.06, 0.06, 1.6), IRON)];
    /// Rows of benches for watching.
    Grandstand = 311, "bleachers", 900.0, [196, 199, 200], [((1.00, 0.00, 0.30), (4.4, 0.6, 0.5), [196, 199, 200]), ((0.40, 0.00, 0.55), (4.4, 0.6, 0.9), [196, 199, 200]), ((-0.25, 0.00, 0.85), (4.4, 0.6, 1.5), [196, 199, 200]), ((-0.90, 0.00, 1.10), (4.4, 0.6, 1.9), [196, 199, 200]), ((-1.50, 0.00, 2.20), (4.4, 0.05, 0.5), [196, 199, 200])];
    /// A scoreboard for a ball field.
    BallScoreboard = 312, "scoreboard", 420.0, [48, 97, 80], [((0.00, 0.00, 3.00), (3.4, 0.22, 1.7), [48, 97, 80]), ((0.00, -1.10, 1.05), (0.14, 0.14, 2.3), IRON), ((0.00, 1.10, 1.05), (0.14, 0.14, 2.3), IRON)];
    /// A shelter with a bench for a team.
    TeamShelter = 313, "team shelter", 210.0, [63, 124, 188], [((-0.45, 0.00, 1.00), (3.0, 0.06, 1.9), GLASS), ((0.00, 0.00, 2.05), (3.0, 1.1, 0.12), [63, 124, 188]), ((-0.20, 0.00, 0.50), (2.9, 0.45, 0.3), [63, 124, 188])];
    /// A machine that throws baseballs.
    PitchingMachine = 314, "pitching machine", 80.0, [63, 124, 188], [((0.00, 0.00, 0.95), (0.45, 0.5, 0.6), [63, 124, 188]), ((-0.60, 0.00, 1.50), (0.45, 0.45, 0.35), [63, 124, 188]), ((0.00, 0.00, 0.35), (0.06, 0.06, 0.9), IRON)];
    /// A washer for golf balls.
    BallWasher = 315, "golf ball washer", 20.0, [188, 48, 39], [];
    /// Two hurdles on a track.
    TrackHurdle = 316, "pair of hurdles", 22.0, [225, 225, 225], [((0.00, 0.00, 1.00), (2.5, 0.05, 0.12), WHITE), ((0.00, -1.20, 0.45), (0.05, 0.05, 1.1), WHITE), ((0.00, 0.00, 0.45), (0.05, 0.05, 1.1), WHITE), ((0.00, 1.20, 0.45), (0.05, 0.05, 1.1), WHITE)];
    /// A bar and a mat for the high jump.
    HighJump = 317, "high jump mat", 190.0, [48, 97, 170], [((-0.50, 0.00, 0.30), (3.2, 1.7, 0.75), [48, 97, 170]), ((0.30, 0.00, 1.52), (3.6, 0.05, 0.05), WHITE), ((0.30, -1.80, 0.95), (0.06, 0.06, 2.1), IRON), ((0.30, 1.80, 0.95), (0.06, 0.06, 2.1), IRON)];
    /// A target for archery with arrows.
    ArcheryTarget = 318, "archery target", 35.0, [206, 179, 124], [((0.10, 0.00, 1.00), (1.2, 0.2, 1.25), [206, 179, 124]), ((0.00, -0.40, 0.20), (0.06, 0.06, 0.6), TIMBER), ((0.00, 0.40, 0.20), (0.06, 0.06, 0.6), TIMBER), ((-0.50, 0.00, 0.60), (0.06, 0.5, 1.2), TIMBER)];
    /// A low rail for tricks.
    GrindRail = 319, "grind rail", 70.0, [218, 188, 39], [];
    /// A small ramp for jumping.
    KickerRamp = 320, "jump ramp", 60.0, [179, 144, 105], [];
    /// Mounds of earth for bicycles.
    BikePumpTrack = 321, "dirt humps for bikes", 4000.0, [149, 121, 89], [];
    /// A slide that winds down.
    SpiralSlide = 322, "spiral slide", 420.0, [39, 149, 188], [((0.00, 0.50, 1.20), (1.1, 1.1, 2.4), [39, 149, 188]), ((0.00, -0.55, 1.00), (1.1, 1.1, 0.3), YELLOW), ((0.00, -0.55, 3.10), (1.3, 1.3, 0.6), [190, 40, 36]), ((-0.40, -1.00, 1.35), (0.07, 0.07, 2.9), IRON), ((0.40, -1.00, 1.35), (0.07, 0.07, 2.9), IRON), ((-0.40, -0.10, 1.35), (0.07, 0.07, 2.9), IRON), ((0.40, -0.10, 1.35), (0.07, 0.07, 2.9), IRON)];
    /// A pyramid of ropes to climb.
    RopePyramid = 323, "rope pyramid", 380.0, [203, 48, 48], [((0.00, 0.00, 1.61), (0.12, 0.12, 3.43), IRON), ((0.00, 0.00, 0.90), (1.9, 1.9, 0.06), [203, 48, 48]), ((0.00, 0.00, 0.35), (2.8, 3.0, 0.05), [203, 48, 48])];
    /// A roundabout children push round.
    SpinningRoundabout = 324, "roundabout for children", 230.0, [218, 63, 56], [((0.00, 0.00, 0.10), (2.1, 2.1, 0.3), [218, 63, 56]), ((0.00, 0.00, 0.85), (1.6, 0.06, 0.06), [46, 92, 168])];
    /// A dome of bars to climb.
    ClimbingDome = 325, "climbing dome", 140.0, [48, 149, 97], [((0.00, 0.00, 0.35), (2.9, 2.9, 0.05), [48, 149, 97]), ((0.00, 0.00, 0.90), (2.2, 2.2, 0.05), [48, 149, 97]), ((0.00, 0.00, 1.50), (0.9, 0.9, 0.1), [48, 149, 97])];
    /// A tunnel to crawl through.
    CrawlTunnel = 326, "crawl tunnel", 90.0, [225, 160, 39], [((0.00, 0.00, 0.45), (2.4, 1.0, 1.1), [225, 160, 39])];
    /// Bars to swing along by the hands.
    MonkeyBars = 327, "monkey bars", 190.0, [63, 124, 203], [((0.00, 0.00, 2.15), (3.0, 0.85, 0.07), [63, 124, 203]), ((-0.40, -1.50, 1.05), (0.08, 0.08, 2.3), IRON), ((0.40, -1.50, 1.05), (0.08, 0.08, 2.3), IRON), ((-0.40, 1.50, 1.05), (0.08, 0.08, 2.3), IRON), ((0.40, 1.50, 1.05), (0.08, 0.08, 2.3), IRON)];
    /// A tire that hangs from a frame.
    HangingTire = 328, "tire swing", 130.0, [39, 39, 41], [((0.00, 0.00, 2.55), (3.1, 0.14, 0.14), TIMBER), ((-0.50, -1.45, 1.20), (0.12, 0.12, 2.5), TIMBER), ((-0.50, 1.45, 1.20), (0.12, 0.12, 2.5), TIMBER), ((0.50, -1.45, 1.20), (0.12, 0.12, 2.5), TIMBER), ((0.50, 1.45, 1.20), (0.12, 0.12, 2.5), TIMBER)];
    /// A panel with games for small children.
    GamePanel = 329, "play panel", 60.0, [203, 179, 39], [((0.00, 0.00, 0.75), (1.45, 0.1, 1.0), [203, 179, 39]), ((0.00, -0.72, 0.55), (0.1, 0.1, 1.3), GREEN), ((0.00, 0.72, 0.55), (0.1, 0.1, 1.3), GREEN)];
    /// A digger to sit on in the sand.
    SandDigger = 330, "sand digger", 35.0, [218, 184, 39], [];
    /// A board with a map of the trails.
    TrailMapBoard = 331, "trail map", 140.0, [137, 105, 75], [((0.00, 0.00, 1.35), (1.8, 0.1, 1.25), [137, 105, 75]), ((0.00, 0.00, 2.35), (2.4, 1.1, 0.45), [137, 105, 75]), ((0.00, -0.95, 1.05), (0.15, 0.15, 2.3), IRON), ((0.00, 0.95, 1.05), (0.15, 0.15, 2.3), IRON)];
    /// A bin that animals cannot open.
    BearProofBin = 332, "bear-proof bin", 150.0, [89, 75, 56], [((0.00, 0.00, 0.57), (0.85, 0.85, 1.34), [89, 75, 56])];
    /// A small toilet building at a trail.
    TrailToilet = 333, "trail toilet", 2600.0, [179, 155, 129], [((0.00, 0.00, 1.15), (1.9, 2.1, 2.5), [179, 155, 129]), ((0.00, 0.00, 2.65), (2.2, 2.4, 0.6), GREEN), ((-1.10, -0.60, 1.75), (0.2, 0.2, 3.6), IRON)];
    /// An iron grill on a post.
    CampGrill = 334, "camp grill", 45.0, [48, 48, 51], [];
    /// A rail for tying horses.
    HitchingRail = 335, "hitching rail", 80.0, [149, 118, 89], [((0.00, 0.00, 1.03), (2.85, 0.12, 0.13), [149, 118, 89]), ((0.00, -1.10, 0.45), (0.15, 0.15, 1.1), IRON), ((0.00, 1.10, 0.45), (0.15, 0.15, 1.1), IRON)];
    /// A board that shows the danger of fire.
    FireDangerBoard = 336, "fire danger board", 70.0, [144, 115, 85], [((0.00, 0.00, 1.35), (1.85, 0.08, 1.3), [144, 115, 85]), ((0.00, -0.70, 0.35), (0.12, 0.12, 0.9), IRON), ((0.00, 0.70, 0.35), (0.12, 0.12, 0.9), IRON)];
    /// A pitched tent with packs beside it.
    PackedTentSite = 337, "pitched tent", 14.0, [63, 124, 97], [((0.00, -0.20, 0.30), (1.9, 2.2, 0.7), [63, 124, 97]), ((0.00, -0.20, 0.90), (0.9, 2.2, 0.65), [63, 124, 97])];
    /// A log cut to sit on.
    FallenLogSeat = 338, "log seat", 260.0, [139, 115, 89], [];
    /// A trough of water for horses.
    WaterTrough = 339, "water trough", 240.0, [188, 191, 194], [((0.00, 0.00, 0.25), (1.8, 0.66, 0.65), [188, 191, 194]), ((-0.15, -0.85, 0.75), (0.06, 0.06, 0.45), IRON)];
    /// A rack full of hay.
    HayRack = 340, "hay rack", 120.0, [75, 124, 97], [((0.00, 0.00, 1.00), (1.55, 0.6, 0.9), CRUST), ((-0.35, -0.80, 0.60), (0.06, 0.06, 1.4), IRON), ((0.35, -0.80, 0.60), (0.06, 0.06, 1.4), IRON), ((-0.35, 0.80, 0.60), (0.06, 0.06, 1.4), IRON), ((0.35, 0.80, 0.60), (0.06, 0.06, 1.4), IRON)];
    /// A saddle on a stand.
    SaddleStand = 341, "saddle on a stand", 32.0, [149, 101, 63], [((0.00, 0.00, 0.85), (0.6, 0.75, 0.6), [149, 101, 63]), ((0.00, 0.00, 0.35), (0.4, 0.6, 0.8), TIMBER)];
    /// Steps for getting on a horse.
    MountingBlock = 342, "mounting block", 45.0, [188, 170, 139], [];
    /// A fence for horses to jump.
    ShowJump = 343, "show jump", 95.0, [218, 63, 63], [((0.00, 0.00, 1.00), (3.0, 0.1, 0.1), WHITE), ((0.00, 0.00, 0.65), (3.0, 0.1, 0.1), [218, 63, 63]), ((0.00, -1.75, 0.70), (0.6, 0.6, 1.5), WHITE), ((0.00, 1.75, 0.70), (0.6, 0.6, 1.5), WHITE)];
    /// A large round bale of hay.
    RoundHayBale = 344, "round hay bale", 310.0, [200, 179, 115], [((0.00, 0.00, 0.70), (1.2, 1.3, 1.5), [200, 179, 115])];
    /// A post with a hose for washing horses.
    HorseWashPost = 345, "horse wash", 650.0, [149, 153, 158], [((0.00, 0.00, 0.00), (2.2, 1.9, 0.12), STONE), ((-0.80, 0.00, 1.25), (1.9, 0.07, 0.07), [149, 153, 158]), ((-0.80, -0.95, 0.57), (0.09, 0.09, 1.35), IRON), ((-0.80, 0.95, 0.57), (0.09, 0.09, 1.35), IRON), ((-0.50, -0.30, 2.35), (0.05, 1.0, 0.06), [149, 153, 158])];
    /// A cart with a fork for the stable.
    ManureCart = 346, "stable cart", 60.0, [63, 111, 89], [((0.00, 0.00, 0.60), (0.9, 1.0, 0.7), [63, 111, 89]), ((-0.20, -0.15, 1.20), (0.04, 0.04, 1.1), TIMBER)];
    /// A windmill that pumps water.
    FarmWindmill = 347, "farm windmill", 1300.0, [188, 191, 192], [((0.00, 0.00, 2.90), (0.9, 0.9, 6.0), [188, 191, 192]), ((0.40, 0.00, 6.50), (2.2, 0.1, 2.3), [188, 191, 192]), ((-1.00, 0.00, 6.50), (0.05, 1.1, 0.5), [188, 191, 192])];
    /// An old farm tractor.
    FarmTractor = 348, "farm tractor", 2100.0, [196, 48, 39], [((0.55, 0.00, 1.00), (0.55, 1.6, 0.7), [196, 48, 39]), ((-0.60, 0.00, 0.75), (1.7, 1.4, 1.6), IRON), ((0.60, -0.15, 1.60), (0.08, 0.08, 0.8), IRON)];
    /// A wagon loaded with bales.
    HayWagon = 349, "hay wagon", 1900.0, [170, 134, 97], [((0.00, 0.00, 1.35), (1.6, 3.3, 1.3), CRUST), ((0.00, 0.00, 0.45), (1.6, 2.8, 0.6), [170, 134, 97])];
    /// Three old milk churns.
    MilkChurns = 350, "milk churns", 50.0, [203, 206, 209], [];
    /// A small silo for grain.
    GrainSilo = 351, "grain silo", 1400.0, [200, 203, 206], [((0.00, 0.00, 2.80), (1.9, 1.9, 3.2), [200, 203, 206]), ((0.00, 0.00, 4.40), (0.9, 0.9, 0.8), [200, 203, 206]), ((-0.85, -0.85, 0.75), (0.1, 0.1, 1.7), IRON), ((0.85, -0.85, 0.75), (0.1, 0.1, 1.7), IRON), ((-0.85, 0.85, 0.75), (0.1, 0.1, 1.7), IRON), ((0.85, 0.85, 0.75), (0.1, 0.1, 1.7), IRON)];
    /// An old plow.
    OldPlow = 352, "old plow", 70.0, [149, 89, 56], [];
    /// Farm tools leaning on a rack.
    FarmToolRack = 353, "rack of farm tools", 40.0, [166, 132, 97], [((0.00, 0.00, 0.90), (1.6, 0.1, 1.7), [166, 132, 97])];
    /// A market stall with fruit.
    FruitStand = 354, "fruit stand", 240.0, [89, 153, 97], [((0.00, 0.00, 0.45), (2.4, 1.0, 1.1), [89, 153, 97]), ((0.00, 0.00, 2.30), (2.6, 1.4, 0.3), WHITE), ((0.00, -1.15, 1.03), (0.06, 0.06, 2.25), IRON), ((0.00, 1.15, 1.03), (0.06, 0.06, 2.25), IRON)];
    /// A market stall with vegetables.
    VegetableStand = 355, "vegetable stand", 240.0, [196, 170, 63], [((0.00, 0.00, 0.45), (2.4, 1.0, 1.1), [196, 170, 63]), ((0.00, 0.00, 2.30), (2.6, 1.4, 0.3), WHITE), ((0.00, -1.15, 1.03), (0.06, 0.06, 2.25), IRON), ((0.00, 1.15, 1.03), (0.06, 0.06, 2.25), IRON)];
    /// A market stall with flowers.
    CutFlowerStall = 356, "cut flower stall", 90.0, [188, 89, 137], [((0.00, 0.00, 0.35), (2.0, 1.0, 0.8), LEAF), ((-0.50, 0.00, 1.95), (2.0, 0.04, 0.35), [188, 89, 137]), ((-0.50, -1.00, 0.85), (0.05, 0.05, 1.9), IRON), ((-0.50, 1.00, 0.85), (0.05, 0.05, 1.9), IRON)];
    /// A table with jars of honey.
    HoneyStand = 357, "honey stand", 70.0, [206, 170, 69], [((0.00, 0.00, 0.35), (1.5, 0.7, 0.85), [206, 170, 69]), ((0.00, -0.35, 0.95), (0.3, 0.3, 0.35), CRUST)];
    /// A table with bread and pastry.
    BreadStand = 358, "bread stand", 70.0, [188, 149, 105], [((0.00, 0.00, 0.40), (1.7, 0.75, 0.95), WHITE)];
    /// A pile of pumpkins.
    PumpkinPile = 359, "pile of pumpkins", 220.0, [225, 144, 39], [];
    /// A table with a scale and a till.
    MarketScale = 360, "market scale", 55.0, [188, 48, 39], [((0.00, 0.00, 0.45), (1.1, 0.65, 1.0), [188, 48, 39])];
    /// A white tent for a market.
    MarketCanopy = 361, "market tent", 60.0, [218, 218, 215], [((0.00, 0.00, 2.50), (3.0, 3.0, 0.7), [218, 218, 215]), ((-1.45, -1.45, 1.05), (0.07, 0.07, 2.3), IRON), ((1.45, -1.45, 1.05), (0.07, 0.07, 2.3), IRON), ((-1.45, 1.45, 1.05), (0.07, 0.07, 2.3), IRON), ((1.45, 1.45, 1.05), (0.07, 0.07, 2.3), IRON)];
    /// A table with trays of eggs.
    EggStand = 362, "egg stand", 50.0, [153, 124, 89], [((0.00, 0.00, 0.75), (1.2, 0.6, 0.12), [153, 124, 89]), ((0.00, -0.40, 1.05), (0.3, 0.05, 0.25), IRON)];
    /// A cart that sells cotton candy.
    SpunSugarCart = 363, "spun sugar cart", 95.0, [237, 160, 188], [((0.00, 0.00, 0.60), (1.1, 0.62, 0.7), [237, 160, 188]), ((0.00, 0.00, 2.00), (1.25, 0.75, 0.3), WHITE), ((0.00, -0.50, 0.90), (0.05, 0.05, 2.0), IRON), ((0.00, 0.50, 0.90), (0.05, 0.05, 2.0), IRON)];
    /// A booth that takes pictures.
    PhotoBooth = 364, "photo booth", 320.0, [63, 63, 69], [((0.00, 0.00, 1.05), (1.6, 0.75, 2.31), [63, 63, 69])];
    /// A small stage with lights.
    PartyStage = 365, "small stage", 1900.0, [63, 63, 66], [((0.00, 0.00, 0.30), (4.0, 2.8, 1.0), [63, 63, 66]), ((-1.30, 0.00, 2.10), (3.7, 0.08, 2.8), [63, 63, 66]), ((0.00, 0.00, 3.35), (3.9, 2.6, 0.15), [63, 63, 66]), ((-0.90, 2.30, 0.20), (0.5, 0.9, 0.5), IRON)];
    /// A red rope between brass posts.
    VelvetRopeLine = 366, "rope barrier", 45.0, [179, 39, 63], [];
    /// A red carpet with a welcome mat.
    RedCarpet = 367, "red carpet", 30.0, [179, 39, 56], [];
    /// Small flags on a line.
    FlagBunting = 368, "bunting", 45.0, [63, 124, 196], [((0.00, -2.00, 1.15), (0.05, 0.05, 2.5), TIMBER), ((0.00, 2.00, 1.15), (0.05, 0.05, 2.5), TIMBER)];
    /// A box on a dock.
    DockBox = 369, "dock box", 45.0, [221, 221, 218], [((0.00, 0.00, 0.27), (1.18, 0.63, 0.74), [221, 221, 218])];
    /// Steps for a boat.
    DockSteps = 370, "dock steps", 30.0, [218, 218, 215], [];
    /// A post with a hose.
    WaterHosePost = 371, "hose post", 25.0, [89, 137, 170], [];
    /// A post with power for boats.
    ShorePowerPost = 372, "shore power post", 30.0, [218, 221, 221], [];
    /// A post with a life ring.
    LifeRingPost = 373, "life ring post", 25.0, [225, 223, 218], [];
    /// Fenders of a boat.
    BoatFenders = 374, "boat fenders", 8.0, [225, 225, 221], [];
    /// A cart for a dock.
    DockCart = 375, "dock cart", 22.0, [89, 137, 170], [];
    /// A pot for crabs.
    CrabPot = 376, "crab pot", 12.0, [137, 124, 89], [];
    /// Crates for fish.
    FishCrates = 377, "fish crates", 16.0, [89, 149, 179], [];
    /// A heap of nets.
    NetHeap = 378, "heap of nets", 35.0, [63, 137, 124], [];
    /// A coil of rope.
    RopeMat = 379, "coil of rope", 9.0, [196, 179, 144], [];
    /// A table for cleaning fish.
    FishCleaningTable = 380, "fish cleaning table", 55.0, [188, 191, 192], [((0.00, 0.00, 0.59), (1.5, 0.62, 1.38), [188, 191, 192])];
    /// A tank for bait.
    BaitTank = 381, "bait tank", 110.0, [89, 149, 170], [((0.00, 0.00, 0.53), (1.2, 1.1, 1.26), [89, 149, 170])];
    /// A cleat.
    DockCleat = 382, "dock cleat", 6.0, [149, 151, 153], [];
    /// A heap of bin bags.
    TrashBagHeap = 383, "trash bag heap", 35.0, [39, 39, 44], [];
    /// A burst bin bag.
    BurstTrashBag = 384, "burst trash bag", 9.0, [39, 39, 44], [];
    /// A heap of flat cardboard boxes.
    CardboardHeap = 385, "heap of cardboard", 14.0, [173, 144, 108], [];
    /// A pressed bale of cardboard.
    CardboardBale = 386, "bale of cardboard", 310.0, [173, 144, 108], [((0.00, 0.00, 0.52), (1.36, 1.0, 1.24), [173, 144, 108])];
    /// A wheeled bin that fell over.
    TippedBin = 387, "tipped bin", 16.0, [69, 129, 89], [];
    /// Cups and paper on the ground.
    ScatteredLitter = 388, "litter", 2.0, [196, 48, 39], [];
    /// Crates of empty bottles.
    EmptyBottles = 389, "empty bottles", 4.0, [63, 124, 69], [];
    /// Paper bags of garden waste.
    YardWasteBags = 390, "bags of leaves", 28.0, [170, 142, 105], [];
    /// A heap of swept leaves.
    SweptLeaves = 391, "heap of leaves", 5.0, [160, 105, 48], [];
    /// A bin for old cooking oil.
    GreaseBin = 392, "grease bin", 190.0, [80, 89, 89], [((0.00, 0.00, 0.44), (1.04, 0.94, 1.08), [80, 89, 89])];
    /// Stacks of milk crates.
    MilkCrateStack = 393, "milk crates", 14.0, [56, 105, 173], [];
    /// A tall stack of bread trays.
    BreadTrayStack = 394, "bread trays", 22.0, [188, 149, 89], [((0.00, 0.00, 0.66), (0.62, 0.5, 1.52), YELLOW)];
    /// A cage on wheels with goods.
    RollCage = 395, "roll cage", 48.0, [173, 175, 179], [((0.00, 0.00, 0.76), (0.7, 0.6, 1.71), IRON)];
    /// A stack of beer kegs.
    KegStack = 396, "beer kegs", 75.0, [188, 189, 192], [((0.00, 0.00, 0.49), (1.22, 0.33, 1.18), [188, 189, 192])];
    /// A cage of gas bottles.
    BottledGasCage = 397, "cage of gas bottles", 210.0, [196, 48, 39], [((0.00, 0.00, 0.79), (1.4, 0.68, 1.77), IRON)];
    /// A mop in a bucket on wheels.
    MopBucket = 398, "mop and bucket", 9.0, [225, 188, 48], [];
    /// Electric meters on a wall.
    ElectricMeters = 399, "electric meters", 90.0, [188, 191, 192], [((0.00, 0.00, 1.30), (1.4, 0.2, 1.6), [188, 191, 192])];
    /// Kitchen vents with pipes.
    WallVents = 400, "vents of a kitchen", 45.0, [181, 182, 184], [((0.00, 0.00, 1.60), (0.9, 0.45, 0.9), [181, 182, 184])];
    /// An old sofa with a note.
    CurbSofa = 401, "abandoned sofa", 42.0, [149, 129, 97], [((0.00, 0.00, 0.30), (1.8, 0.8, 0.5), [149, 129, 97]), ((-0.35, 0.00, 0.60), (1.8, 0.15, 0.4), [149, 129, 97])];
    /// A mattress against a wall.
    OldMattress = 402, "old mattress", 22.0, [218, 212, 200], [((0.00, 0.00, 0.65), (1.8, 0.25, 1.4), [218, 212, 200])];
    /// An old heavy television.
    OldTelevision = 403, "old television", 19.0, [63, 63, 66], [];
    /// An old fridge without its door.
    OldFridge = 404, "old fridge", 62.0, [221, 218, 203], [((0.00, 0.00, 0.75), (0.7, 0.6, 1.7), [221, 218, 203])];
    /// A box of things to take.
    FreeStuffBox = 405, "box of free things", 6.0, [173, 144, 108], [];
    /// A chair with a broken leg.
    BrokenChair = 406, "broken chair", 5.0, [179, 137, 89], [];
    /// A rolled old carpet.
    RolledCarpet = 407, "rolled carpet", 17.0, [170, 69, 63], [];
    /// Boxes for moving house.
    MovingBoxes = 408, "moving boxes", 32.0, [179, 149, 111], [];
    /// An old toilet left outside.
    OldToilet = 409, "old toilet", 30.0, [229, 229, 226], [];
    /// A place to leave shopping carts.
    CartReturn = 410, "cart return", 170.0, [63, 124, 179], [((0.00, 0.00, 0.60), (1.9, 3.7, 0.1), IRON), ((0.00, 0.00, 2.45), (1.8, 0.9, 0.25), [63, 124, 179])];
    /// A row of shopping carts.
    RowOfCarts = 411, "row of carts", 90.0, [196, 48, 39], [((0.00, 0.00, 0.42), (0.46, 1.29, 1.04), IRON)];
    /// A booth where one pays to park.
    LotPayBooth = 412, "pay booth", 420.0, [225, 221, 206], [((0.00, 0.00, 1.07), (2.12, 1.58, 2.35), [225, 221, 206])];
    /// A tall lamp of a car park.
    LotLamp = 413, "car park lamp", 260.0, [89, 93, 97], [((0.00, 0.00, 3.58), (0.16, 0.16, 7.37), IRON), ((0.00, 0.00, 7.10), (2.5, 2.5, 0.3), IRON)];
    /// A large sign of a car park.
    LotEntranceSign = 414, "parking sign", 180.0, [56, 111, 179], [((0.00, 0.00, 3.20), (1.1, 0.25, 1.3), [56, 111, 179]), ((0.00, 0.00, 1.30), (0.2, 0.2, 2.8), IRON)];
    /// A rail for parking motorbikes.
    MotorbikeStand = 415, "parked motorbikes", 380.0, [173, 175, 179], [((0.00, 0.00, 0.50), (2.8, 0.5, 0.9), IRON)];
    /// A planted island of a car park.
    ParkingIsland = 416, "parking island", 1900.0, [188, 186, 181], [((0.00, 0.00, 0.05), (1.4, 3.1, 0.3), STONE), ((0.00, 0.00, 0.50), (0.9, 2.2, 0.6), LEAF)];
    /// A post that gives parking tickets.
    TicketBarrierPost = 417, "ticket post", 60.0, [231, 184, 39], [((0.00, 0.00, 0.65), (0.5, 0.5, 1.4), [231, 184, 39])];
    /// A yellow rail that stops cars.
    BumperRail = 418, "bumper rail", 45.0, [231, 184, 39], [];
    /// A tall sign with fuel prices.
    FuelPriceSign = 419, "fuel prices", 520.0, [196, 48, 39], [((0.00, 0.00, 3.60), (1.8, 0.4, 3.1), [196, 48, 39]), ((0.00, -0.60, 1.00), (0.15, 0.2, 2.2), IRON), ((0.00, 0.60, 1.00), (0.15, 0.2, 2.2), IRON)];
    /// A machine for air and water.
    AirAndWaterPost = 420, "air and water", 95.0, [56, 111, 179], [((0.00, 0.00, 0.75), (0.55, 0.5, 1.6), [56, 111, 179])];
    /// A bucket and wipers for car windows.
    WindowWashStand = 421, "window washing stand", 16.0, [196, 48, 39], [];
    /// A large box that sells ice.
    IceBoxOutside = 422, "ice box", 230.0, [229, 231, 234], [((0.00, 0.00, 0.98), (1.64, 0.73, 2.17), WHITE)];
    /// A vacuum cleaner for cars.
    CarVacuum = 423, "vacuum for cars", 120.0, [225, 188, 48], [((0.00, 0.00, 0.60), (0.75, 0.75, 1.3), [225, 188, 48]), ((0.00, 0.20, 1.70), (0.5, 0.1, 0.8), IRON)];
    /// Brushes of a car wash.
    CarWashArch = 424, "car wash arch", 900.0, [48, 124, 188], [((0.00, -1.75, 1.45), (0.25, 0.6, 3.1), IRON), ((0.00, 1.75, 1.45), (0.25, 0.6, 3.1), IRON), ((0.00, 0.00, 2.95), (3.75, 0.7, 0.5), [48, 124, 188])];
    /// A stand with motor oil.
    OilCanShelf = 425, "shelf of oil cans", 55.0, [196, 48, 39], [((0.00, 0.00, 0.76), (0.94, 0.36, 1.72), [196, 48, 39])];
    /// Bundles of firewood for sale.
    FirewoodStand = 426, "bundles of firewood", 160.0, [179, 149, 108], [((0.00, 0.00, 0.66), (1.19, 0.44, 1.51), CRUST)];
    /// A car under a cover.
    CoveredCar = 427, "covered car", 1300.0, [160, 166, 173], [((0.00, 0.00, 0.40), (1.75, 4.3, 1.0), [160, 166, 173]), ((-0.30, 0.00, 1.10), (1.4, 2.2, 0.65), [160, 166, 173])];
    /// A motorbike under a cover.
    CoveredMotorbike = 428, "covered motorbike", 210.0, [97, 105, 115], [((0.00, 0.00, 0.55), (0.7, 2.0, 1.1), [97, 105, 115])];
    /// An old car up on stands.
    CarOnStands = 429, "car without wheels", 980.0, [149, 69, 48], [((0.00, 0.00, 0.60), (1.7, 4.2, 0.8), [149, 69, 48]), ((-0.20, 0.00, 1.20), (1.4, 1.9, 0.5), [149, 69, 48])];
    /// A roof box for a car.
    RoofBoxAndRacks = 430, "roof box", 38.0, [63, 66, 69], [];
    /// A pedal car for children.
    PedalGoKart = 431, "pedal car", 14.0, [196, 48, 39], [];
    /// A container for moving house.
    MovingContainer = 432, "moving container", 780.0, [229, 229, 226], [((0.00, 0.00, 1.08), (2.27, 3.61, 2.37), [229, 229, 226])];
    /// A caravan.
    Caravan = 433, "caravan", 1350.0, [231, 230, 223], [((0.00, 0.00, 1.40), (2.3, 4.2, 2.3), [231, 230, 223]), ((2.20, 0.00, 0.50), (0.5, 1.0, 0.3), IRON)];
    /// A small rounded camper.
    TeardropCamper = 434, "small camper", 540.0, [89, 160, 162], [((-0.20, 0.00, 0.90), (1.7, 2.9, 1.5), [89, 160, 162])];
    /// A speedboat on a trailer.
    BoatOnTrailer = 435, "boat on a trailer", 720.0, [234, 234, 231], [((0.00, 0.00, 0.90), (2.1, 5.2, 0.9), [234, 234, 231]), ((-0.30, 0.00, 1.50), (1.2, 1.4, 0.6), GLASS)];
    /// An open trailer with a mower.
    UtilityTrailer = 436, "open trailer", 240.0, [69, 72, 75], [((-0.30, 0.00, 0.80), (1.9, 2.9, 0.9), [69, 72, 75]), ((1.50, 0.00, 0.50), (0.1, 0.9, 0.1), IRON)];
    /// A yellow phone by the freeway.
    FreewayCallBox = 437, "emergency call box", 85.0, [237, 196, 39], [((0.00, 0.00, 1.38), (0.1, 0.1, 2.95), IRON), ((0.00, 0.00, 1.40), (0.35, 0.3, 0.6), [237, 196, 39])];
    /// Barrels that soften a crash.
    CrashBarrels = 438, "crash barrels", 1800.0, [237, 191, 39], [((0.00, 0.00, 0.40), (1.7, 3.7, 1.1), [237, 191, 39])];
    /// A board with messages for drivers.
    MessageBoard = 439, "message board", 640.0, [69, 72, 75], [((0.00, 0.00, 2.60), (2.5, 0.2, 1.4), IRON), ((0.00, 0.00, 0.60), (1.2, 1.7, 0.6), [69, 72, 75])];
    /// The end of a guard rail.
    GuardRailEnd = 440, "end of a guard rail", 140.0, [188, 189, 192], [((0.00, 0.00, 0.65), (3.5, 0.1, 0.4), [188, 189, 192])];
    /// Posts with reflectors.
    ReflectorPosts = 441, "reflector posts", 9.0, [234, 234, 231], [];
    /// A post with a mile number.
    MilePost = 442, "mile post", 12.0, [48, 144, 97], [];
    /// Strips of a burst tyre.
    ShreddedTyre = 443, "shredded tyre", 11.0, [48, 48, 53], [];
    /// A freeway exit sign.
    ExitGoreSign = 444, "exit sign", 70.0, [48, 144, 97], [((0.00, 0.00, 1.70), (1.5, 0.08, 1.3), [48, 144, 97]), ((0.00, -0.50, 0.55), (0.08, 0.08, 1.3), IRON), ((0.00, 0.50, 0.55), (0.08, 0.08, 1.3), IRON)];
    /// A storm drain at the curb.
    DrainGrilleAndCurb = 445, "drain grille", 130.0, [188, 186, 181], [];
    /// A film camera on a tripod.
    FilmCamera = 446, "film camera", 24.0, [63, 63, 66], [((0.00, 0.00, 1.35), (0.3, 0.7, 0.5), [63, 63, 66]), ((0.00, 0.00, 0.50), (0.4, 0.4, 1.2), IRON)];
    /// A camera cart on rails.
    CameraDolly = 447, "camera dolly", 160.0, [69, 72, 75], [((0.00, 0.00, 0.20), (0.8, 2.6, 0.1), [69, 72, 75]), ((0.00, 0.00, 0.80), (0.4, 0.5, 1.1), [69, 72, 75])];
    /// A crane with a film camera.
    CameraCrane = 448, "camera crane", 420.0, [196, 48, 39], [((-0.60, 0.00, 0.70), (0.9, 1.0, 1.6), [196, 48, 39]), ((0.30, 0.00, 1.90), (0.25, 4.6, 0.25), [196, 48, 39]), ((1.90, 0.00, 2.30), (0.3, 0.4, 0.4), IRON)];
    /// A strong light on a stand.
    FilmLight = 449, "film lamp", 19.0, [218, 144, 39], [((0.00, 0.00, 1.95), (0.6, 0.5, 0.7), [218, 144, 39]), ((0.00, 0.00, 1.11), (0.05, 0.05, 2.43), IRON)];
    /// A large soft light.
    SoftLight = 450, "soft light", 22.0, [63, 63, 66], [((0.00, 0.00, 2.10), (1.5, 0.5, 1.4), WHITE), ((0.00, 0.00, 0.70), (0.1, 0.1, 1.5), IRON)];
    /// A white board that throws back light.
    BounceBoard = 451, "bounce board", 17.0, [234, 234, 231], [((0.00, 0.00, 1.30), (2.0, 0.1, 1.2), WHITE), ((0.00, -0.95, 0.55), (0.05, 0.05, 1.3), IRON), ((0.00, 0.95, 0.55), (0.05, 0.05, 1.3), IRON)];
    /// A cart for recording sound.
    SoundCart = 452, "sound cart", 65.0, [80, 82, 89], [((0.00, 0.00, 0.60), (0.65, 0.6, 1.2), [80, 82, 89]), ((0.00, 0.20, 1.70), (0.05, 0.05, 1.0), IRON)];
    /// A tent with screens for the director.
    MonitorTent = 453, "monitor tent", 45.0, [63, 66, 69], [((0.00, 0.00, 2.25), (3.1, 3.1, 0.5), [63, 66, 69]), ((-1.00, -1.10, 1.00), (0.06, 0.06, 2.2), IRON), ((1.00, -1.10, 1.00), (0.06, 0.06, 2.2), IRON), ((-1.00, 1.10, 1.00), (0.06, 0.06, 2.2), IRON), ((1.00, 1.10, 1.00), (0.06, 0.06, 2.2), IRON)];
    /// A large generator for a film set.
    FilmGenerator = 454, "film generator", 1500.0, [231, 231, 229], [((-0.40, 0.00, 1.10), (1.7, 2.9, 1.6), [231, 231, 229])];
    /// A folding director's chair.
    DirectorsChair = 455, "director's chair", 6.0, [48, 63, 105], [];
    /// A clapperboard on a case.
    Clapperboard = 456, "clapperboard", 12.0, [39, 39, 41], [];
    /// A mirror with bulbs for make-up.
    MakeupStation = 457, "makeup table", 48.0, [63, 63, 66], [((-0.20, 0.00, 0.40), (1.0, 0.5, 0.8), [63, 63, 66]), ((-0.30, 0.00, 1.20), (1.0, 0.1, 1.0), [63, 63, 66])];
    /// A rail of costumes.
    CostumeRail = 458, "rail of costumes", 44.0, [149, 63, 124], [((0.00, 0.00, 1.00), (1.7, 0.4, 1.1), [149, 63, 124]), ((0.00, 0.00, 1.70), (1.9, 0.05, 0.05), IRON)];
    /// A table of food for a film crew.
    CrewFoodTable = 459, "table of food", 70.0, [231, 231, 229], [((0.00, 0.00, 0.48), (2.1, 0.71, 1.17), [231, 231, 229])];
    /// A trailer with a star on its door.
    StarTrailer = 460, "trailer of a film star", 3900.0, [234, 234, 231], [((0.00, 0.00, 1.70), (2.5, 5.4, 2.7), [234, 234, 231])];
    /// A large fan that makes wind.
    WindMachine = 461, "wind machine", 130.0, [188, 189, 192], [((0.00, 0.00, 1.05), (1.1, 0.3, 1.2), [188, 189, 192]), ((0.00, 0.00, 0.20), (1.2, 0.7, 0.2), IRON)];
    /// The front of a house with nothing behind.
    FalseFront = 462, "front without a house", 230.0, [206, 188, 158], [((0.50, 0.00, 1.50), (3.2, 0.2, 3.1), [206, 188, 158]), ((-0.30, 0.00, 0.20), (3.0, 0.9, 0.2), TIMBER)];
    /// A frame of lights for a stage.
    StageTruss = 463, "stage truss", 260.0, [196, 197, 200], [((0.00, 0.00, 3.30), (5.0, 0.4, 0.4), IRON), ((0.00, -2.30, 1.60), (0.35, 0.35, 3.4), IRON), ((0.00, 2.30, 1.60), (0.35, 0.35, 3.4), IRON)];
    /// A lectern with many microphones.
    PressMicrophones = 464, "press microphones", 28.0, [144, 105, 69], [((0.00, 0.00, 0.60), (0.68, 0.45, 1.41), [144, 105, 69])];
    /// Buckets to drum on in the street.
    BucketDrums = 465, "bucket drums", 7.0, [231, 231, 229], [];
    /// A drum with cymbals and a horn.
    OneManBand = 466, "one man band", 19.0, [188, 48, 39], [];
    /// A picture in chalk on the ground.
    ChalkDrawing = 467, "chalk drawing", 1.0, [124, 170, 225], [];
    /// A backdrop for photographs.
    PhotoLightAndBackdrop = 468, "photo backdrop", 31.0, [211, 179, 149], [((-0.30, 0.00, 1.20), (1.7, 0.1, 2.1), [211, 179, 149]), ((0.00, -1.10, 1.00), (0.2, 0.3, 2.0), IRON)];
    /// A table with a top hat and cards.
    MagiciansTable = 469, "magician's table", 14.0, [108, 48, 137], [((0.00, 0.00, 0.75), (0.7, 0.45, 0.45), [108, 48, 137])];
    /// A screen for films outdoors.
    OutdoorFilmScreen = 470, "film screen", 190.0, [234, 234, 231], [((0.00, 0.00, 2.10), (5.3, 0.15, 3.2), WHITE), ((0.00, -2.50, 0.30), (0.3, 1.4, 0.7), IRON), ((0.00, 2.50, 0.30), (0.3, 1.4, 0.7), IRON), ((0.00, -2.20, 0.45), (0.15, 0.15, 1.1), IRON), ((0.00, 2.20, 0.45), (0.15, 0.15, 1.1), IRON)];
    /// A row of folding chairs.
    RowOfFoldingChairs = 471, "row of folding chairs", 21.0, [234, 234, 231], [((0.00, 0.00, 0.45), (2.4, 0.4, 0.08), [234, 234, 231]), ((-0.18, 0.00, 0.70), (2.4, 0.05, 0.35), [234, 234, 231])];
    /// A basket with chains to throw discs at.
    DiscBasket = 472, "disc basket", 42.0, [231, 188, 48], [((0.00, 0.00, 0.71), (0.06, 0.06, 1.63), IRON), ((0.00, 0.00, 1.35), (0.6, 0.6, 0.15), YELLOW), ((0.00, 0.00, 0.68), (0.65, 0.65, 0.2), [231, 188, 48])];
    /// A lane of sand with balls to roll.
    BocceLane = 473, "bocce lane", 2400.0, [179, 149, 105], [];
    /// A pit with a stake to throw horseshoes at.
    HorseshoeStakes = 474, "horseshoe pit", 900.0, [149, 124, 89], [((0.00, 0.00, 0.05), (1.2, 1.3, 0.3), TIMBER), ((-0.65, 0.00, 0.30), (1.2, 0.08, 0.6), TIMBER)];
    /// Hoops, mallets and balls for croquet.
    CroquetSet = 475, "croquet set", 8.0, [203, 162, 111], [];
    /// A net with rackets for badminton.
    BadmintonNet = 476, "badminton net", 24.0, [237, 235, 225], [((0.00, 0.00, 1.15), (4.9, 0.04, 0.7), WHITE), ((0.00, -2.50, 0.02), (0.05, 1.1, 0.08), IRON), ((0.00, 2.50, 0.02), (0.05, 1.1, 0.08), IRON), ((0.00, -2.50, 0.70), (0.05, 0.05, 1.6), IRON), ((0.00, 2.50, 0.70), (0.05, 0.05, 1.6), IRON)];
    /// A tower of large wooden blocks.
    GiantTumblingTower = 477, "giant wooden tower", 58.0, [203, 166, 118], [((0.00, 0.00, 0.60), (0.45, 0.45, 1.3), [203, 166, 118])];
    /// A tall game of four in a row.
    FourInARow = 478, "giant four in a row", 34.0, [63, 111, 188], [((0.00, 0.00, 0.70), (1.25, 0.12, 1.2), [63, 111, 188])];
    /// A ball on a rope round a pole.
    TetherballPole = 479, "tetherball pole", 75.0, [237, 196, 48], [((0.00, 0.00, 1.38), (0.07, 0.07, 2.95), IRON)];
    /// Two balls on a string to throw at a ladder.
    LadderToss = 480, "ladder toss", 6.0, [236, 236, 236], [];
    /// A bar for dogs to jump over.
    DogHurdle = 481, "dog hurdle", 12.0, [236, 234, 229], [];
    /// A long tunnel for dogs to run through.
    DogTunnel = 482, "dog tunnel", 15.0, [69, 124, 203], [((0.00, 0.00, 0.30), (0.7, 3.3, 0.65), [69, 124, 203])];
    /// Two ramps leaning together for dogs.
    DogAFrame = 483, "ramp for dogs", 95.0, [218, 196, 63], [((-0.70, 0.00, 0.50), (0.9, 1.3, 0.9), [218, 196, 63]), ((0.70, 0.00, 0.50), (0.9, 1.3, 0.9), [218, 196, 63]), ((0.00, 0.00, 1.20), (0.9, 0.9, 0.5), [218, 196, 63])];
    /// A row of poles for dogs to weave through.
    DogWeavePoles = 484, "weave poles for dogs", 26.0, [236, 236, 236], [];
    /// A tyre in a frame for dogs to leap through.
    DogTyreJump = 485, "dog tyre jump", 24.0, [203, 162, 111], [((0.00, 0.00, 1.50), (1.5, 0.08, 0.1), TIMBER), ((0.00, -0.70, 0.65), (0.08, 0.08, 1.5), IRON), ((0.00, 0.70, 0.65), (0.08, 0.08, 1.5), IRON)];
    /// A raised plank for dogs to walk along.
    DogWalkPlank = 486, "walkway for dogs", 88.0, [63, 111, 179], [((0.00, 0.00, 0.90), (0.35, 1.7, 0.1), [63, 111, 179]), ((0.00, 0.00, 0.50), (0.35, 4.0, 0.1), [63, 111, 179])];
    /// A plank that tips under a dog.
    DogSeesaw = 487, "dog seesaw", 46.0, [225, 188, 56], [((0.00, 0.00, 0.45), (0.35, 1.4, 0.15), [225, 188, 56]), ((1.10, 0.00, 0.25), (0.35, 1.1, 0.3), [225, 188, 56]), ((-1.10, 0.00, 0.75), (0.35, 1.1, 0.3), [225, 188, 56])];
    /// A tap with a bowl at the height of a dog.
    DogDrinkingPost = 488, "drinking fountain for dogs", 180.0, [63, 149, 124], [((0.00, 0.00, 0.55), (0.35, 0.4, 1.2), [63, 149, 124])];
    /// A roof on posts over a picnic table.
    PicnicShelter = 489, "picnic shelter", 2900.0, [144, 89, 63], [((0.00, 0.00, 2.60), (5.0, 3.9, 0.4), [144, 89, 63]), ((0.00, 0.00, 3.10), (4.9, 1.9, 0.6), [144, 89, 63]), ((0.00, 0.00, 0.75), (2.2, 0.8, 0.1), TIMBER), ((-1.45, -1.90, 1.15), (0.16, 0.16, 2.5), IRON), ((1.45, -1.90, 1.15), (0.16, 0.16, 2.5), IRON), ((-1.45, 1.90, 1.15), (0.16, 0.16, 2.5), IRON), ((1.45, 1.90, 1.15), (0.16, 0.16, 2.5), IRON)];
    /// A small house with toilets in a park.
    ParkToilets = 490, "park toilets", 26000.0, [188, 162, 124], [((0.00, 0.00, 1.25), (4.0, 2.5, 2.7), [188, 162, 124]), ((0.00, 0.00, 2.75), (4.7, 3.3, 0.3), IRON)];
    /// A wooden hut where a ranger sits.
    RangerBooth = 491, "ranger's booth", 1500.0, [134, 97, 63], [((0.00, 0.00, 0.60), (2.0, 2.0, 1.2), [134, 97, 63]), ((0.00, 0.00, 1.70), (1.9, 1.9, 1.1), GLASS), ((0.00, 0.00, 2.70), (3.4, 3.4, 0.7), GREEN)];
    /// A blanket with food laid on the grass.
    PicnicBlanket = 492, "picnic blanket", 7.0, [203, 63, 56], [];
    /// A grill built of stones.
    StoneGrill = 493, "stone grill", 420.0, [173, 162, 144], [((0.00, 0.00, 0.30), (1.2, 0.8, 0.6), [173, 162, 144])];
    /// A bin for hot coals.
    HotCoalBin = 494, "bin for hot coals", 90.0, [188, 63, 48], [((0.00, 0.00, 0.40), (0.8, 0.8, 0.8), [188, 63, 48])];
    /// A steel box that keeps food from animals.
    FoodStorageLocker = 495, "bear-proof food locker", 150.0, [111, 89, 63], [((0.00, 0.00, 0.44), (1.26, 0.68, 1.08), [111, 89, 63])];
    /// A wooden screen with slots to watch birds from.
    BirdBlind = 496, "hide for watching birds", 190.0, [160, 134, 97], [((0.00, 0.00, 1.10), (3.0, 0.15, 2.3), [160, 134, 97]), ((-0.20, 0.00, 2.25), (3.0, 0.8, 0.1), [160, 134, 97])];
    /// Dry palm leaves blown down.
    FallenPalmFronds = 497, "fallen palm fronds", 9.0, [149, 124, 80], [];
    /// Strips of bark under a eucalyptus.
    EucalyptusBark = 498, "eucalyptus bark", 4.0, [173, 144, 115], [];
    /// A hollow log an animal might live in.
    HollowLog = 499, "hollow log", 310.0, [115, 89, 66], [((0.00, 0.00, 0.33), (1.9, 0.6, 0.7), [115, 89, 66])];
    /// A dead tree with holes and bare branches.
    DeadTree = 500, "dead tree", 900.0, [149, 139, 126], [((0.00, 0.00, 2.20), (0.5, 0.5, 4.5), [149, 139, 126]), ((0.00, 0.00, 3.10), (2.0, 0.6, 0.5), [149, 139, 126])];
    /// A tree blown over with its roots in the air.
    UprootedTree = 501, "uprooted tree", 1600.0, [111, 89, 69], [((0.00, 1.50, 0.50), (3.2, 0.5, 0.5), [111, 89, 69]), ((0.00, -2.30, 0.90), (0.6, 1.7, 1.7), [111, 89, 69]), ((0.00, 2.00, 1.10), (1.6, 1.9, 1.6), LEAF)];
    /// A rotting log with mushrooms on it.
    MushroomLog = 502, "mushroom log", 60.0, [124, 97, 72], [];
    /// Pine cones and needles on the ground.
    PineCones = 503, "pine cones", 1.0, [137, 101, 69], [];
    /// Round stones along a dry creek.
    DryCreekStones = 504, "dry creek stones", 480.0, [179, 173, 164], [];
    /// Tall thistles in flower.
    ThistlePatch = 505, "thistles", 2.0, [160, 89, 173], [];
    /// A small house for bees and beetles.
    InsectHotel = 506, "insect hotel", 38.0, [170, 129, 85], [((0.00, 0.00, 0.80), (1.0, 0.3, 1.4), [170, 129, 85])];
    /// A narrow box for bats high on a pole.
    BatHouse = 507, "bat house", 45.0, [105, 75, 53], [((0.00, 0.00, 1.74), (0.09, 0.09, 3.69), TIMBER), ((0.00, 0.00, 3.25), (0.5, 0.2, 0.8), [105, 75, 53])];
    /// A grey paper nest on a branch.
    WaspNest = 508, "branch with a wasp nest", 28.0, [179, 170, 155], [((0.00, 0.00, 1.09), (0.1, 0.1, 2.38), TIMBER), ((0.00, 0.00, 1.90), (1.2, 0.4, 0.7), LEAF)];
    /// A large web between two posts.
    SpiderWeb = 509, "spider's web", 6.0, [236, 236, 239], [];
    /// A trunk where woodpeckers keep acorns.
    AcornTree = 510, "acorn tree", 420.0, [144, 124, 105], [((0.00, 0.00, 1.20), (0.5, 0.5, 2.6), [144, 124, 105])];
    /// A heap of sticks where a wood rat lives.
    PackRatNest = 511, "wood rat's nest", 35.0, [149, 126, 101], [((0.00, 0.00, 0.35), (1.2, 1.2, 0.8), [149, 126, 101])];
    /// A red feeder with two small birds.
    HummingbirdFeeder = 512, "hummingbird feeder", 4.0, [225, 48, 48], [];
    /// Mud nests of swallows under a beam.
    SwallowNests = 513, "swallows' nests", 900.0, [149, 124, 97], [((0.00, 0.00, 2.42), (1.7, 0.7, 0.3), STONE), ((-0.20, 0.00, 1.10), (0.4, 0.2, 2.4), STONE)];
    /// A large transformer of a substation.
    SubstationTransformer = 514, "substation transformer", 6500.0, [124, 135, 139], [((0.00, 0.00, 1.10), (1.9, 1.5, 2.0), [124, 135, 139]), ((-0.36, 0.00, 2.45), (1.2, 0.4, 0.4), [124, 135, 139]), ((0.00, 0.00, 0.10), (2.6, 2.0, 0.25), STONE)];
    /// A steel frame that power lines come down to.
    SubstationGantry = 515, "substation frame", 900.0, [170, 174, 177], [((0.00, -2.00, 2.90), (0.4, 0.4, 5.8), [170, 174, 177]), ((0.00, 2.00, 2.90), (0.4, 0.4, 5.8), [170, 174, 177]), ((0.00, 0.00, 5.45), (4.4, 0.4, 0.35), [170, 174, 177]), ((0.00, 0.00, 5.85), (2.6, 0.2, 0.5), STONE), ((0.00, 0.00, 1.90), (3.0, 0.2, 0.2), IRON)];
    /// A row of cabinets with switches.
    SwitchCabinets = 516, "switch cabinets", 1400.0, [172, 178, 170], [((0.00, 0.00, 0.95), (2.4, 0.84, 1.95), [172, 178, 170])];
    /// A small brick house with water pumps.
    PumpHouse = 517, "pump house", 9000.0, BRICK, [((-0.20, 0.00, 1.25), (2.8, 2.1, 2.5), BRICK), ((-0.20, 0.00, 2.58), (3.1, 2.4, 0.25), IRON), ((1.10, 0.70, 0.50), (0.9, 0.2, 0.2), [48, 105, 188])];
    /// A rope and a stand for the list.
    DoorRopeAndStand = 518, "rope at a door", 34.0, [188, 39, 48], [((0.00, -0.40, 0.55), (1.9, 0.05, 0.9), IRON), ((0.00, 0.70, 0.55), (0.45, 0.4, 1.2), [188, 39, 48])];
    /// A tall heater with a flame in glass.
    FlameHeater = 519, "tall flame heater", 31.0, [188, 189, 191], [((0.00, 0.00, 1.05), (0.36, 0.36, 2.3), IRON)];
    /// A half barrel to smoke by.
    StandingAshtrayBarrel = 520, "barrel for ash", 26.0, [149, 111, 75], [((0.00, 0.00, 0.15), (0.6, 0.58, 0.5), [149, 111, 75])];
    /// A chalkboard that says what is on tonight.
    BarChalkboard = 521, "board of a bar", 9.0, [48, 53, 53], [((0.00, 0.00, 0.45), (0.6, 0.42, 1.1), [48, 53, 53])];
    /// A large arrow with bulbs along its edge.
    BulbArrowSign = 522, "arrow of bulbs", 28.0, [188, 56, 48], [((0.00, 0.00, 1.59), (1.31, 0.4, 0.5), [188, 56, 48]), ((0.00, -0.50, 0.55), (0.06, 0.06, 1.3), IRON), ((0.00, 0.50, 0.55), (0.06, 0.06, 1.3), IRON)];
    /// Two half barrels with palms.
    BarrelPlanterPair = 523, "plants in barrels", 62.0, [149, 111, 75], [];
    /// Beer kegs with cushions to sit on.
    KegSeats = 524, "seats made of kegs", 27.0, [196, 197, 200], [];
    /// Two posts with a string of bulbs.
    StringLightPosts = 525, "lights on two posts", 58.0, [105, 80, 63], [((0.00, -2.00, 1.05), (0.07, 0.07, 2.3), TIMBER), ((0.00, 2.00, 1.05), (0.07, 0.07, 2.3), TIMBER)];
    /// Crates of empty bottles by the bar.
    CrateOfEmpties = 526, "crates of empties", 24.0, [63, 118, 85], [((0.00, 0.00, 0.31), (0.32, 0.22, 0.82), [63, 118, 85])];
    /// A high round table with two stools.
    HighBarTable = 527, "tall table with stools", 38.0, [118, 89, 69], [((0.00, 0.00, 0.49), (0.1, 0.1, 1.19), IRON), ((0.00, 0.00, 1.16), (0.66, -0.22, 0.06), [118, 89, 69])];
    /// A barrel with a round top to stand at.
    BarrelTable = 528, "barrel table", 54.0, [158, 118, 80], [((0.00, 0.00, 0.46), (0.72, 0.72, 1.13), [158, 118, 80])];
    /// A pallet stacked with boxes.
    PalletOfBoxes = 529, "pallet of boxes", 260.0, [188, 153, 115], [((0.00, 0.00, 0.59), (1.01, 0.92, 1.39), [188, 153, 115])];
    /// A pallet of drinks in crates.
    PalletOfDrinks = 530, "pallet of drinks", 520.0, [188, 56, 56], [((0.00, 0.00, 0.39), (1.0, 0.92, 0.97), [188, 56, 56])];
    /// A jack that lifts pallets.
    PalletJack = 531, "pallet jack", 72.0, [225, 149, 39], [((0.60, 0.00, 0.65), (0.4, 0.1, 1.3), IRON), ((0.00, 0.00, 0.10), (0.55, 1.4, 0.2), [225, 149, 39])];
    /// A hand truck stacked with crates.
    LoadedHandTruck = 532, "loaded hand truck", 64.0, [188, 48, 48], [((0.00, 0.00, 0.56), (0.42, 0.44, 1.31), CRUST)];
    /// A heap of parcels of every size.
    ParcelHeap = 533, "heap of parcels", 48.0, [184, 151, 115], [];
    /// Buckets of cut flowers just brought.
    CratesOfFlowers = 534, "buckets of cut flowers", 31.0, [97, 149, 124], [];
    /// Boxes of fish on ice.
    FishOnIce = 535, "boxes of fish", 55.0, [231, 236, 239], [];
    /// Crates of vegetables just brought.
    StackOfVegetableCrates = 536, "crates of vegetables", 66.0, [188, 155, 115], [((0.00, 0.00, 0.32), (1.13, 0.3, 0.85), [188, 155, 115])];
    /// A tall rack of trays of bread.
    RackOfWarmBread = 537, "rack of bread", 52.0, [196, 197, 200], [((0.00, 0.00, 0.74), (0.5, 0.6, 1.69), IRON)];
    /// A low dock with a ramp for goods.
    LoadingRamp = 538, "loading ramp", 3900.0, [188, 188, 184], [((0.88, -0.90, 1.30), (1.8, 0.06, 1.1), IRON), ((0.00, -0.90, 0.35), (1.8, 1.8, 0.9), [188, 188, 184]), ((0.00, 1.00, 0.10), (1.9, 1.8, 0.5), [188, 188, 184])];
    /// A stack of empty pallets.
    StackOfPallets = 539, "stack of pallets", 190.0, [181, 149, 108], [((0.00, 0.00, 0.54), (1.09, 0.96, 1.28), [181, 149, 108])];
    /// A pallet of goods wrapped in film.
    WrappedPallet = 540, "wrapped pallet", 480.0, [188, 197, 203], [((0.00, 0.00, 0.70), (1.0, 0.9, 1.59), WHITE)];
    /// Two gas bottles on a trolley for welding.
    GasBottleTrolley = 541, "gas bottles on a trolley", 118.0, [188, 63, 56], [((0.00, 0.00, 0.67), (0.55, 0.28, 1.54), [188, 63, 56])];
    /// A cage on wheels full of white linen.
    LinenCage = 542, "cage of linen", 58.0, [218, 219, 222], [((0.00, 0.00, 0.66), (0.71, 0.58, 1.51), WHITE)];
    /// A rack of large water bottles.
    WaterJugRack = 543, "rack of water bottles", 290.0, [149, 188, 212], [((0.00, 0.00, 0.60), (1.18, 0.42, 1.4), [149, 188, 212])];
    /// Sacks of flour and rice on a pallet.
    StackOfSacks = 544, "stack of sacks", 620.0, [203, 188, 158], [((0.00, 0.00, 0.32), (1.0, 0.8, 0.83), [203, 188, 158])];
    /// A belt of rollers that boxes slide on.
    RollerConveyor = 545, "roller conveyor", 94.0, [111, 124, 144], [((0.00, 0.00, 0.65), (0.6, 2.5, 0.15), IRON)];
    /// A large air conditioner for a roof.
    RoofAirUnit = 546, "large air conditioner", 820.0, [212, 214, 212], [((0.00, 0.00, 0.63), (2.43, 1.34, 1.46), [212, 214, 212])];
    /// A bent duct that runs over a roof.
    RoofDuctRun = 547, "air duct on a roof", 210.0, [221, 222, 223], [((-0.20, 0.00, 0.45), (2.9, 0.6, 0.55), [221, 222, 223]), ((0.60, 1.20, 0.45), (0.6, 1.0, 0.55), [221, 222, 223])];
    /// A row of pipes and turning vents.
    RowOfRoofVents = 548, "vents of a roof", 60.0, [212, 212, 209], [((0.00, 0.00, 0.30), (1.9, 0.25, 0.7), [212, 212, 209])];
    /// A tower that cools water for a building.
    RoofCoolingTower = 549, "cooling tower", 1900.0, [188, 197, 197], [((0.00, 0.00, 1.30), (2.23, 1.92, 2.8), [188, 197, 197])];
    /// A fan that blows out the air of a kitchen.
    KitchenExhaustFan = 550, "fan of a kitchen", 74.0, [203, 203, 203], [((0.00, 0.00, 0.38), (0.93, 0.72, 0.95), [203, 203, 203])];
    /// Pipes on low stands across a roof.
    RoofPipes = 551, "pipes on a roof", 160.0, [196, 149, 97], [((0.00, 0.00, 0.10), (3.1, 0.7, 0.2), [196, 149, 97])];
    /// A mast of antennas with a red lamp.
    RoofAntennaMast = 552, "mast of antennas", 240.0, [206, 208, 211], [((0.00, 0.00, 3.31), (0.35, 0.35, 6.83), IRON)];
    /// Satellite dishes side by side.
    RoofDishCluster = 553, "dishes on a roof", 150.0, [229, 229, 226], [((0.00, 0.00, 0.76), (2.17, 0.41, 1.71), WHITE)];
    /// Four heat pumps in a row.
    HeatPumpRow = 554, "row of heat pumps", 260.0, [231, 231, 229], [((0.00, 0.00, 0.34), (3.73, 0.37, 0.89), [231, 231, 229])];
    /// A skylight like a small pyramid.
    PyramidSkylight = 555, "pyramid skylight", 170.0, [206, 209, 212], [((0.00, 0.00, 0.10), (2.1, 2.1, 0.4), [206, 209, 212]), ((0.00, 0.00, 0.65), (1.1, 1.1, 1.1), GLASS)];
    /// A long roof window with two slopes.
    LongSkylight = 556, "long skylight", 210.0, [200, 203, 206], [((0.00, 0.00, 0.10), (3.2, 1.3, 0.4), [200, 203, 206]), ((0.00, 0.00, 0.45), (3.1, 0.7, 0.5), GLASS)];
    /// Glass tubes that heat water in the sun.
    SunTubeHeater = 557, "sun tube heater", 120.0, [69, 63, 89], [((0.00, 0.00, 0.35), (1.9, 1.3, 0.6), [69, 63, 89]), ((-0.80, 0.00, 1.20), (1.9, 0.4, 0.4), WHITE)];
    /// A small house for the motor of a lift.
    LiftMotorHouse = 558, "lift motor house", 5200.0, [212, 206, 197], [((0.00, 0.00, 1.06), (2.5, 2.3, 2.32), [212, 206, 197])];
    /// A white dome that lets smoke out.
    SmokeVentDome = 559, "smoke vent", 90.0, [231, 236, 239], [((0.00, 0.00, 0.18), (1.26, 1.28, 0.55), [231, 236, 239])];
    /// A hatch with the top of a ladder.
    RoofHatchAndLadder = 560, "roof hatch", 96.0, [188, 191, 194], [((-0.45, 0.00, 0.90), (1.0, 0.08, 0.8), [188, 191, 194]), ((0.00, 0.00, 0.10), (1.1, 1.0, 0.4), [188, 191, 194])];
    /// An arm that lowers window cleaners.
    WindowCleanersArm = 561, "window cleaners' arm", 1400.0, [218, 153, 48], [((-0.90, 0.00, 0.10), (1.2, 0.7, 0.4), STONE), ((-0.90, 0.00, 0.90), (0.3, 0.3, 1.4), [218, 153, 48]), ((0.20, 0.00, 1.75), (0.2, 2.5, 0.2), [218, 153, 48])];
    /// A black water tank on a frame.
    RoofWaterDrum = 562, "black water tank", 640.0, [75, 80, 85], [((0.00, 0.00, 0.35), (1.0, 1.0, 0.9), TIMBER), ((0.00, 0.00, 1.30), (1.0, 1.0, 1.2), [75, 80, 85])];
    /// Beds of vegetables for a roof.
    RoofGardenBeds = 563, "beds of a roof garden", 640.0, [162, 129, 97], [((0.00, -0.85, 0.60), (1.2, 0.6, 0.6), GREEN), ((0.00, 0.85, 0.60), (1.2, 0.6, 0.6), GREEN), ((0.00, -0.85, 0.15), (1.4, 0.8, 0.5), TIMBER), ((0.00, 0.85, 0.15), (1.4, 0.8, 0.5), TIMBER)];
    /// Low seats and a table for a roof.
    RoofLounge = 564, "lounge on a roof", 130.0, [188, 162, 129], [((-0.75, 0.00, 0.25), (1.7, 0.8, 0.6), WHITE), ((0.20, -1.15, 0.25), (0.8, 1.7, 0.6), WHITE), ((0.35, 0.10, 0.10), (0.9, 0.6, 0.4), [188, 162, 129])];
    /// A cloth stretched over a roof for shade.
    RoofSunSail = 565, "sun sail", 190.0, [234, 226, 206], [((0.00, 0.00, 2.25), (2.9, 2.3, 0.1), [234, 226, 206]), ((-1.30, -1.60, 1.00), (0.07, 0.07, 2.2), IRON), ((1.30, -1.60, 1.00), (0.07, 0.07, 2.2), IRON), ((-1.30, 1.60, 1.00), (0.07, 0.07, 2.2), IRON), ((1.30, 1.60, 1.00), (0.07, 0.07, 2.2), IRON)];
    /// A house for racing pigeons.
    PigeonLoft = 566, "pigeon loft", 310.0, [173, 188, 181], [((0.00, 0.00, 1.10), (2.2, 1.3, 1.6), [173, 188, 181])];
    /// A wooden deck with mats.
    RoofYogaDeck = 567, "wooden deck", 170.0, [184, 153, 118], [((-1.00, -1.30, 0.55), (0.3, 0.3, 1.0), GREEN), ((0.00, 0.00, 0.00), (3.0, 2.4, 0.2), [184, 153, 118])];
    /// A small bar with a straw roof.
    RoofBarHut = 568, "bar with a straw roof", 340.0, [188, 158, 111], [((0.50, 0.00, 0.45), (1.9, 0.4, 1.1), [188, 158, 111]), ((0.00, 0.00, 2.40), (2.3, 2.3, 0.6), CRUST), ((-0.55, -0.95, 1.00), (0.09, 0.09, 2.2), TIMBER), ((0.55, -0.95, 1.00), (0.09, 0.09, 2.2), TIMBER), ((-0.55, 0.95, 1.00), (0.09, 0.09, 2.2), TIMBER), ((0.55, 0.95, 1.00), (0.09, 0.09, 2.2), TIMBER)];
    /// Washing on lines over a roof.
    RoofWashing = 569, "washing on a roof", 46.0, [188, 189, 192], [((0.00, -1.50, 0.90), (0.06, 0.06, 2.0), IRON), ((0.00, 1.50, 0.90), (0.06, 0.06, 2.0), IRON)];
    /// Three bee hives on a roof.
    RoofBeehives = 570, "hives on a roof", 96.0, [236, 229, 203], [((0.00, 0.00, 0.35), (1.9, 0.45, 0.9), [236, 229, 203])];
    /// Two wedges that hold an aeroplane's wheel.
    WheelChocks = 571, "wheel chocks", 7.0, [231, 203, 63], [];
    /// Steps on wheels up to an aeroplane.
    AircraftStairs = 572, "aircraft stairs", 680.0, [237, 239, 241], [((-1.70, 0.50, 3.00), (0.06, 1.0, 1.0), IRON), ((-1.70, -0.50, 3.00), (0.06, 1.0, 1.0), IRON), ((-0.90, 0.00, 0.35), (1.2, 2.2, 0.7), [237, 239, 241]), ((0.30, 0.00, 1.20), (1.1, 2.6, 0.25), [237, 239, 241]), ((-1.70, 0.00, 2.40), (1.2, 1.0, 0.15), [237, 239, 241])];
    /// A small tanker of fuel for aeroplanes.
    FuelBowser = 573, "small fuel tanker", 1700.0, [239, 203, 63], [((0.00, 0.00, 1.10), (1.4, 3.2, 1.3), [239, 203, 63]), ((0.00, 0.00, 0.40), (1.5, 3.4, 0.3), IRON)];
    /// A cart full of suitcases.
    LoadedBaggageCart = 574, "baggage cart", 420.0, [149, 162, 177], [((0.00, 0.00, 0.90), (1.4, 2.4, 1.2), [149, 162, 177]), ((0.00, 0.00, 1.75), (1.5, 2.5, 0.1), [149, 162, 177])];
    /// A small tractor that pulls baggage carts.
    BaggageTug = 575, "baggage tug", 1900.0, [243, 241, 231], [((0.00, 0.00, 0.50), (1.3, 2.6, 0.7), [243, 241, 231]), ((-0.50, 0.00, 1.80), (1.35, 1.4, 0.15), [243, 241, 231])];
    /// A cart that gives an aeroplane power.
    GroundPowerCart = 576, "power cart of an airfield", 980.0, [111, 155, 197], [((0.00, 0.00, 0.80), (1.1, 1.9, 1.1), [111, 155, 197])];
    /// A long bar that pushes aeroplanes.
    TowBar = 577, "tow bar", 48.0, [239, 124, 63], [((0.00, 0.00, 0.25), (0.1, 3.6, 0.1), [239, 124, 63])];
    /// A small aeroplane tied to the ground.
    AeroplaneTiedDown = 578, "small aeroplane", 640.0, [247, 248, 249], [((0.00, 0.00, 1.20), (1.0, 3.4, 1.0), [247, 248, 249]), ((-2.00, 0.00, 1.25), (0.4, 1.6, 0.4), [247, 248, 249]), ((-2.30, 0.00, 1.90), (0.1, 0.7, 1.0), [247, 248, 249]), ((0.50, 0.00, 1.80), (9.4, 1.3, 0.15), [247, 248, 249]), ((-2.30, 0.00, 1.25), (3.0, 0.8, 0.1), [247, 248, 249])];
    /// A jet engine on a stand.
    JetEngineOnStand = 579, "jet engine", 2400.0, [221, 222, 225], [((0.00, 0.00, 1.30), (1.5, 2.9, 1.5), [221, 222, 225]), ((0.00, 0.00, 0.25), (1.3, 2.6, 0.2), YELLOW)];
    /// A propeller on a wooden stand.
    PropellerOnAStand = 580, "propeller", 96.0, [89, 89, 93], [((0.00, 0.00, 0.85), (0.15, 0.2, 1.9), IRON), ((0.00, 0.00, 1.20), (1.8, 0.1, 0.18), [89, 89, 93]), ((0.00, 0.00, 0.00), (1.1, 0.7, 0.2), TIMBER)];
    /// A work platform on wheels for mechanics.
    MaintenanceSteps = 581, "maintenance steps", 210.0, [239, 203, 63], [((-1.00, 0.00, 2.30), (1.5, 0.05, 0.9), IRON), ((-0.50, 0.00, 1.75), (1.6, 1.1, 0.15), IRON), ((0.70, 0.00, 0.90), (0.9, 1.1, 0.2), IRON)];
    /// A large extinguisher on wheels.
    FireBottleOnWheels = 582, "fire bottle on wheels", 88.0, [196, 63, 56], [((0.00, 0.00, 0.69), (0.44, 0.48, 1.58), [196, 63, 56])];
    /// A bench and a board where pilots wait.
    PilotsBench = 583, "pilots' bench", 64.0, [188, 155, 124], [((0.10, 0.00, 0.35), (1.9, 0.4, 0.2), [188, 155, 124]), ((-0.25, 0.00, 1.70), (1.9, 0.05, 1.0), [188, 155, 124])];
    /// A cloth tube that shows the wind.
    AirfieldWindsock = 584, "windsock", 75.0, [249, 160, 48], [((0.00, 0.75, 4.90), (1.2, 0.4, 0.4), [249, 160, 48]), ((0.00, 0.00, 2.51), (0.1, 0.1, 5.22), IRON)];
    /// A white arrow that tells pilots the wind.
    WindTeeAndCircle = 585, "wind tee", 190.0, [246, 247, 248], [((2.10, 0.00, 0.05), (1.6, 0.2, 0.1), WHITE), ((-2.10, 0.00, 0.05), (1.6, 0.2, 0.1), WHITE), ((0.00, 2.15, 0.05), (0.2, 1.6, 0.1), WHITE), ((0.00, -2.15, 0.05), (0.2, 1.6, 0.1), WHITE), ((-0.20, 0.00, 0.75), (0.5, 3.4, 0.2), [246, 247, 248])];
    /// A lit sign for taxiways.
    TaxiwaySign = 586, "taxiway sign", 92.0, [249, 221, 48], [((0.00, 0.00, 0.50), (2.0, 0.25, 0.7), [249, 221, 48])];
    /// A row of small lights by a runway.
    RunwayEdgeLights = 587, "runway lights", 22.0, [124, 129, 134], [];
    /// Floodlights on a trailer for the apron.
    ApronFloodlights = 588, "floodlights on a trailer", 740.0, [188, 191, 194], [((1.10, 0.00, 0.40), (0.1, 0.5, 0.1), IRON), ((0.00, 0.00, 0.60), (1.1, 1.6, 0.8), YELLOW), ((-0.40, 0.00, 2.40), (0.12, 0.12, 3.4), [188, 191, 194]), ((-0.40, 0.00, 4.50), (1.5, 0.2, 0.7), [188, 191, 194])];
    /// A turning radar on a tower.
    AirfieldRadar = 589, "turning radar", 2600.0, [243, 149, 63], [((-0.85, -0.85, 1.95), (0.12, 0.12, 4.1), IRON), ((0.85, -0.85, 1.95), (0.12, 0.12, 4.1), IRON), ((-0.85, 0.85, 1.95), (0.12, 0.12, 4.1), IRON), ((0.85, 0.85, 1.95), (0.12, 0.12, 4.1), IRON), ((0.00, 0.00, 4.00), (1.8, 1.8, 0.15), [243, 149, 63]), ((0.20, 0.00, 5.50), (2.9, 0.3, 1.1), [243, 149, 63])];
    /// A small house of stone for a family's dead.
    Mausoleum = 590, "mausoleum", 42000.0, [212, 209, 203], [((-0.10, 0.00, 3.55), (2.0, 3.0, 0.6), [212, 209, 203]), ((-0.30, 0.00, 1.40), (2.8, 2.7, 3.0), [212, 209, 203]), ((-0.10, 0.00, 3.10), (3.3, 3.3, 0.5), [212, 209, 203]), ((0.00, 0.00, 0.00), (3.4, 3.6, 0.3), [212, 209, 203])];
    /// A grave with an angel.
    PrayingAngelGrave = 591, "grave with an angel", 780.0, [229, 227, 223], [((0.00, 0.00, 0.30), (0.8, 0.6, 0.8), [229, 227, 223]), ((0.00, 0.00, 1.10), (0.4, 0.4, 1.2), [229, 227, 223])];
    /// A wide polished stone with flowers.
    FamilyGrave = 592, "family grave", 1300.0, [124, 124, 129], [((-0.20, 0.00, 0.55), (2.0, 0.3, 1.4), [124, 124, 129])];
    /// An old cross with a ring.
    CelticCross = 593, "celtic cross", 690.0, [191, 194, 188], [((0.00, 0.00, 0.15), (0.85, 0.55, 0.5), [191, 194, 188]), ((0.00, 0.00, 1.20), (0.25, 0.17, 1.9), [191, 194, 188]), ((0.00, 0.00, 1.50), (0.9, 0.17, 0.3), [191, 194, 188])];
    /// A small stone with fresh flowers.
    GraveWithFlowers = 594, "grave with fresh flowers", 240.0, [221, 218, 212], [((-0.30, 0.00, 0.45), (0.7, 0.14, 1.2), [221, 218, 212])];
    /// A stone bench with a name on it.
    MemorialBench = 595, "memorial bench", 420.0, [203, 200, 196], [((0.00, 0.00, 0.20), (1.6, 0.5, 0.6), [203, 200, 196])];
    /// An iron arch over the way in.
    CemeteryGateway = 596, "gateway of a cemetery", 5200.0, [105, 105, 108], [((0.00, -1.90, 1.20), (0.6, 0.6, 2.7), [105, 105, 108]), ((0.00, 1.90, 1.20), (0.6, 0.6, 2.7), [105, 105, 108]), ((0.00, 0.00, 3.00), (3.2, 0.1, 0.3), IRON)];
    /// A wall with small doors for ashes.
    WallOfUrns = 597, "wall of urns", 5400.0, [218, 215, 209], [((0.00, 0.00, 1.07), (2.9, 0.6, 2.34), [218, 215, 209])];
    /// Three lanterns with candles on a stone.
    GraveLanterns = 598, "grave lanterns", 46.0, [89, 89, 89], [];
    /// A long table where a school eats outside.
    LongLunchTable = 599, "long lunch table", 98.0, [97, 144, 188], [((0.00, 0.00, 0.65), (2.6, 0.75, 0.15), [97, 144, 188]), ((0.00, 0.00, 0.35), (2.6, 1.7, 0.1), [97, 144, 188])];
    /// A classroom in a wooden hut.
    PortableClassroom = 600, "portable classroom", 9800.0, [221, 215, 197], [((-0.50, 0.00, 1.50), (7.2, 4.7, 2.9), [221, 215, 197]), ((-0.40, 0.00, 2.85), (7.6, 5.4, 0.2), [221, 215, 197])];
    /// A cage where pupils lock their bicycles.
    BikeCage = 601, "cage for bicycles", 520.0, [160, 170, 173], [((0.00, 0.00, 2.10), (4.1, 2.3, 0.15), [160, 170, 173]), ((-1.00, -1.90, 1.00), (0.08, 0.08, 2.2), IRON), ((1.00, -1.90, 1.00), (0.08, 0.08, 2.2), IRON), ((-1.00, 1.90, 1.00), (0.08, 0.08, 2.2), IRON), ((1.00, 1.90, 1.00), (0.08, 0.08, 2.2), IRON)];
    /// Squares painted for hopping.
    HopscotchSquares = 602, "painted squares", 1.0, [249, 247, 243], [];
    /// A tall wall for throwing a ball against.
    HandballWall = 603, "handball wall", 7600.0, [234, 229, 215], [((0.70, 0.00, 0.00), (4.5, 2.0, 0.04), STONE), ((-0.30, 0.00, 1.80), (4.6, 0.3, 3.8), [234, 229, 215])];
    /// A school bell on a post.
    YardSchoolBell = 604, "bell of a school", 140.0, [206, 173, 89], [((0.00, 0.00, 2.00), (0.9, 0.12, 0.2), TIMBER), ((0.00, -0.32, 0.95), (0.1, 0.1, 2.1), TIMBER), ((0.00, 0.32, 0.95), (0.1, 0.1, 2.1), TIMBER)];
    /// A bed of plants with names made by a class.
    ClassGarden = 605, "garden of a class", 820.0, [184, 149, 115], [((0.00, 0.00, 0.40), (2.1, 1.0, 0.4), GREEN), ((0.00, 0.00, 0.05), (2.4, 1.25, 0.4), [184, 149, 115])];
    /// A sign with letters in front of a school.
    SchoolMarquee = 606, "sign of a school", 2300.0, [188, 111, 89], [((0.00, 0.00, 0.90), (2.9, 0.4, 2.0), [188, 111, 89])];
    /// Stumps of wood to step along.
    BalanceStumps = 607, "stumps to walk on", 110.0, [188, 158, 124], [];
    /// A tall white tank of oxygen.
    OxygenTank = 608, "oxygen tank", 9800.0, [247, 248, 249], [((0.00, 0.00, 3.00), (1.8, 1.8, 5.2), [247, 248, 249]), ((0.00, 0.00, 0.00), (3.0, 2.4, 0.4), STONE)];
    /// A lit red sign that shows the emergency door.
    EmergencySign = 609, "emergency sign", 620.0, [225, 63, 63], [((0.00, 0.00, 1.55), (2.5, 0.3, 0.9), [225, 63, 63]), ((0.00, 0.00, 0.70), (2.1, 0.15, 0.8), WHITE)];
    /// Wheelchairs waiting in a row.
    RowOfWheelchairs = 610, "waiting wheelchairs", 36.0, [89, 124, 166], [((-0.20, 0.00, 0.75), (1.4, 0.06, 0.45), [89, 124, 166]), ((0.00, 0.00, 0.40), (1.5, 0.5, 0.3), [89, 124, 166])];
    /// A sign that keeps a place for ambulances.
    AmbulanceOnlySign = 611, "ambulance sign", 22.0, [225, 63, 63], [((0.00, 0.00, 1.05), (0.06, 0.06, 2.3), IRON), ((0.00, 0.00, 1.90), (0.6, 0.03, 0.8), WHITE)];
    /// A roof over the way to a hospital's door.
    HospitalCanopy = 612, "canopy of a hospital", 2300.0, [234, 236, 237], [((0.00, 0.00, 2.85), (3.8, 3.4, 0.3), [234, 236, 237]), ((-1.30, -1.50, 1.35), (0.16, 0.16, 2.9), IRON), ((1.30, -1.50, 1.35), (0.16, 0.16, 2.9), IRON), ((-1.30, 1.50, 1.35), (0.16, 0.16, 2.9), IRON), ((1.30, 1.50, 1.35), (0.16, 0.16, 2.9), IRON)];
    /// Red bins for waste of the sick.
    RedWasteBins = 613, "red waste bins", 54.0, [218, 63, 56], [((0.00, 0.00, 0.37), (1.92, 0.68, 0.94), [218, 63, 56])];
    /// A sign that asks people not to smoke.
    SmokeFreeSign = 614, "no smoking sign", 14.0, [249, 249, 248], [((0.00, 0.00, 0.85), (0.05, 0.05, 1.9), IRON), ((0.00, 0.00, 1.50), (0.46, 0.03, 0.6), [249, 249, 248])];
    /// Flowers and balloons for somebody ill.
    FlowersAndBalloons = 615, "balloons and flowers", 2.0, [237, 89, 124], [];
    /// A bowl of water for passing dogs.
    DogWaterBowl = 616, "water for dogs", 4.0, [124, 179, 206], [];
    /// A board with today's offers.
    SaleChalkboard = 617, "board of offers", 11.0, [179, 144, 105], [((0.00, 0.00, 0.42), (0.54, 0.37, 1.03), [179, 144, 105])];
    /// A rail of cheap clothes on the pavement.
    SaleRail = 618, "rail of cheap clothes", 31.0, [221, 218, 215], [((0.00, 0.00, 1.05), (1.5, 0.4, 0.9), [221, 218, 215]), ((0.00, 0.00, 1.50), (1.7, 0.05, 0.1), IRON)];
    /// A wire bin full of bargains.
    BargainBin = 619, "bin of bargains", 29.0, [221, 63, 56], [((-0.30, 0.00, 1.40), (0.5, 0.04, 0.4), [221, 63, 56]), ((0.00, 0.00, 0.55), (1.0, 0.7, 0.6), [221, 63, 56])];
    /// Steps full of small plants for sale.
    PlantsForSale = 620, "plants for sale", 62.0, [179, 149, 118], [((0.00, 0.00, 0.85), (1.4, 0.7, 0.5), GREEN), ((0.00, 0.00, 0.35), (1.5, 0.8, 0.7), [179, 149, 118])];
    /// Bouquets in buckets on a stand.
    BucketsOfBouquets = 621, "buckets of bouquets", 44.0, [160, 166, 170], [((0.00, 0.00, 0.30), (1.3, 0.75, 0.7), [160, 166, 170])];
    /// A painted bench between two pots.
    ShopBenchAndPots = 622, "bench between pots", 88.0, [124, 173, 177], [((0.00, 1.00, 0.35), (0.35, 0.35, 0.7), [124, 173, 177]), ((0.00, -1.00, 0.35), (0.35, 0.35, 0.7), [124, 173, 177]), ((0.00, 0.00, 0.35), (1.3, 0.45, 0.15), [124, 173, 177]), ((-0.20, 0.00, 0.75), (1.3, 0.05, 0.3), [124, 173, 177])];
    /// A tall flag that says a shop is open.
    FeatherFlag = 623, "feather flag", 14.0, [237, 89, 80], [((0.00, 0.00, 1.43), (0.05, 0.05, 3.07), IRON), ((0.00, 0.30, 1.80), (0.6, 0.03, 2.0), [237, 89, 80])];
    /// A basket of bread by a baker's door.
    BasketOfLoaves = 624, "basket of bread", 8.0, [203, 173, 124], [];
    /// A torn bag with its shopping on the ground.
    SpilledGroceries = 625, "spilled groceries", 6.0, [206, 173, 134], [];
    /// Broken glass on the ground.
    BrokenGlass = 626, "broken glass", 1.0, [188, 206, 203], [];
    /// An ice cream that fell on the ground.
    DroppedIceCream = 627, "dropped ice cream", 1.0, [250, 231, 236], [];
    /// One shoe that somebody lost.
    LostShoe = 628, "lost shoe", 1.0, [124, 160, 203], [];
    /// Cans that cars have run over.
    FlattenedCans = 629, "flattened cans", 1.0, [225, 89, 80], [];
    /// Sheets of newspaper blown about.
    OldNewspapersBlown = 630, "blown newspapers", 1.0, [236, 234, 229], [];
    /// A lost glove put on a small post.
    LostGloveOnPost = 631, "glove on a post", 9.0, [218, 124, 108], [];
    /// Yellow tape between two cones.
    PoliceTape = 632, "police tape", 6.0, [249, 231, 63], [];
    /// An umbrella the wind has broken.
    LostUmbrella = 633, "broken umbrella", 1.0, [89, 97, 149], [];
    /// A table of old things for sale at a home.
    YardSaleTable = 634, "table of old things", 46.0, [239, 239, 236], [((0.00, 0.00, 0.85), (1.5, 0.5, 0.4), WHITE), ((0.00, 0.00, 0.65), (1.8, 0.75, 0.15), [239, 239, 236])];
    /// A hand written sign for a yard sale.
    YardSaleSign = 635, "yard sale sign", 4.0, [249, 237, 89], [((0.00, 0.00, 0.80), (0.7, 0.03, 0.5), [249, 237, 89])];
    /// A poster of a lost cat on a board.
    LostCatPoster = 636, "lost cat poster", 3.0, [247, 246, 241], [((0.00, 0.00, 1.00), (0.5, 0.04, 0.6), [247, 246, 241])];
    /// Hire scooters that have fallen over.
    FallenScooters = 637, "fallen scooters", 34.0, [124, 203, 149], [];
    /// A bicycle locked to a post.
    BikeLockedToPost = 638, "locked bicycle", 26.0, [225, 89, 89], [];
    /// A white bicycle that remembers a rider.
    WhiteGhostBike = 639, "white bicycle", 15.0, [249, 249, 248], [];
    /// A small cross with flowers and candles.
    RoadsideMemorial = 640, "roadside memorial", 12.0, [248, 248, 246], [];
    /// A ladder with pots of paint left out.
    LadderAndPaintByWall = 641, "ladder and paint", 19.0, [221, 223, 225], [];
    /// A lamp, boxes and a chair left at the kerb.
    PileOfMoveOutStuff = 642, "things of somebody who moved", 37.0, [179, 149, 118], [];
    /// Towels rolled in a basket by the pool.
    RolledPoolTowels = 643, "towels by a pool", 8.0, [137, 196, 218], [];
    /// A net and a brush for a pool on a wall rack.
    PoolNetOnHooks = 644, "net of a pool", 14.0, [231, 234, 236], [((0.00, 0.00, 0.90), (2.9, 0.05, 0.06), [231, 234, 236]), ((0.00, 0.00, 0.90), (1.7, 0.1, 0.3), TIMBER)];
    /// A large blown up flamingo.
    InflatableFlamingo = 645, "inflatable flamingo", 2.0, [249, 170, 196], [];
    /// Foam noodles and a swim ring.
    RingAndNoodles = 646, "swim ring and noodles", 7.0, [249, 188, 89], [];
    /// A board with the rules of a pool.
    PoolRulesBoard = 647, "rules of a pool", 19.0, [124, 179, 218], [((0.00, 0.00, 1.15), (0.9, 0.05, 0.9), [124, 179, 218])];
    /// A round bed with a roof by a pool.
    OutdoorDaybed = 648, "round garden bed", 96.0, [188, 162, 129], [((0.00, 0.00, 1.45), (1.8, 1.7, 0.15), [188, 162, 129]), ((0.00, 0.00, 0.20), (1.8, 1.8, 0.5), [188, 162, 129])];
    /// A small table with cold drinks and a hat.
    SideTableWithDrinks = 649, "table with cold drinks", 9.0, [247, 247, 246], [];
    /// A wall of wire cages full of rock.
    CagesOfRock = 650, "cages of rock", 9000.0, [177, 172, 162], [((0.07, 0.00, 0.81), (2.86, 0.65, 1.62), [177, 172, 162])];
    /// A wall of crossed beams that holds a slope.
    TimberCribWall = 651, "timber crib wall", 7800.0, [149, 124, 93], [((0.12, 0.04, 0.61), (2.82, 0.87, 1.23), [126, 103, 77]), ((-0.09, 0.01, 1.54), (2.72, 0.86, 0.61), [117, 109, 75])];
    /// A net of steel that catches falling rocks.
    RockFallNet = 652, "rock fall net", 900.0, [188, 189, 192], [((0.22, 0.00, 0.65), (4.17, 0.75, 1.31), [188, 189, 192]), ((0.55, 0.00, 1.96), (3.88, 0.13, 1.31), [188, 189, 192])];
    /// Three white posts at the edge of a road.
    WhiteRoadPosts = 653, "white road posts", 24.0, [236, 235, 229], [((0.00, 0.00, 0.48), (2.78, 0.18, 0.95), [236, 235, 229])];
    /// A sign that warns of falling rocks.
    FallingRocksSign = 654, "falling rocks sign", 26.0, [243, 196, 39], [((-0.03, 0.00, 0.29), (0.10, 0.10, 0.58), [142, 144, 148]), ((-0.04, 0.00, 1.15), (0.05, 0.05, 1.15), [173, 175, 179]), ((-0.02, 0.00, 2.30), (0.62, 0.06, 1.15), [168, 141, 79])];
    /// Sandbags that lead rain past a house.
    SandbagChannel = 655, "sandbag channel", 780.0, [188, 170, 134], [];
    /// A slope under a blue sheet and sandbags.
    CoveredSlope = 656, "covered slope", 260.0, [48, 97, 149], [((-0.04, 0.00, 0.23), (3.20, 2.92, 0.47), [48, 97, 149]), ((-0.50, 0.00, 0.70), (3.20, 2.00, 0.47), [48, 97, 149]), ((-1.02, 0.00, 1.17), (3.20, 0.97, 0.47), [48, 97, 149])];
    /// A ribbed pipe that brings water down.
    PipeDownASlope = 657, "pipe down a slope", 420.0, [89, 89, 93], [((0.70, 0.00, 0.28), (0.99, 2.39, 0.55), [147, 145, 149]), ((0.23, 0.00, 0.83), (0.54, 1.53, 0.55), [89, 89, 93]), ((-0.71, 0.00, 1.38), (0.53, 1.46, 0.55), [89, 89, 93]), ((-1.40, 0.00, 1.93), (0.50, 0.96, 0.55), [89, 89, 93])];
    /// Steps cut into a slope, held by logs.
    UphillStepsOfLogs = 658, "uphill steps of logs", 640.0, [144, 118, 89], [((-0.06, 0.00, 0.53), (1.30, 2.55, 1.07), [112, 89, 67]), ((0.68, 0.00, 1.33), (1.07, 0.27, 0.53), [144, 118, 89]), ((-1.06, 0.00, 1.33), (1.69, 0.58, 0.53), [144, 118, 89]), ((-0.51, -0.85, 1.87), (0.05, 0.55, 0.53), [144, 118, 89]), ((-0.51, 0.85, 1.87), (0.05, 0.55, 0.53), [144, 118, 89])];
    /// A large green tank of water on a hill.
    TankOnAHill = 659, "tank on a hill", 62000.0, [158, 173, 158], [((0.05, 0.00, 0.36), (5.28, 5.37, 0.72), [158, 173, 158]), ((0.00, 0.00, 2.15), (5.71, 5.72, 2.87), [158, 173, 158]), ((0.05, 0.00, 3.94), (5.15, 5.25, 0.72), [158, 173, 158])];
    /// A high hut to watch for fires from.
    FireLookout = 660, "fire lookout", 9400.0, [188, 162, 129], [((-0.42, 0.24, 0.75), (3.42, 3.77, 1.51), [188, 162, 129]), ((-0.04, 0.28, 2.26), (3.33, 2.84, 1.51), [188, 162, 129]), ((0.00, 0.35, 3.76), (3.20, 2.49, 1.51), [188, 162, 129]), ((0.00, 0.08, 5.27), (3.75, 3.60, 1.51), [188, 162, 129]), ((0.00, 0.00, 6.78), (4.60, 4.60, 1.51), [188, 162, 129]), ((0.00, 0.00, 8.43), (0.06, 0.06, 1.2), IRON)];
    /// A siren that warns a whole canyon.
    SirenOnAPole = 661, "siren on a pole", 680.0, [239, 218, 69], [((0.00, 0.00, 0.58), (0.27, 0.27, 1.15), [139, 115, 82]), ((0.08, 0.00, 1.73), (0.45, 0.44, 1.15), [154, 143, 133]), ((0.00, 0.00, 2.88), (0.27, 0.27, 1.15), [145, 126, 103]), ((0.22, -0.03, 4.61), (0.55, 0.72, 2.30), [129, 116, 107]), ((0.00, 0.00, 6.33), (1.17, 1.26, 1.15), [239, 218, 69])];
    /// A sign that shows the way out in a fire.
    WayOutInAFireSign = 662, "way out in a fire sign", 28.0, [63, 124, 188], [];
    /// A red box with spades and beaters.
    BoxOfFireTools = 663, "box of fire tools", 110.0, [196, 48, 39], [((0.00, 0.00, 0.34), (1.50, 0.55, 0.69), [170, 63, 61]), ((-0.01, 0.00, 1.03), (1.50, 0.56, 0.69), [196, 48, 39]), ((-0.01, 0.00, 1.72), (1.23, 0.25, 0.69), [167, 105, 96])];
    /// An open tank that helicopters fill up from.
    TankForHelicopters = 664, "tank for helicopters", 9000.0, [206, 124, 63], [((0.00, -0.77, 0.34), (4.68, 4.53, 0.68), [165, 129, 111]), ((0.00, -0.82, 1.02), (4.46, 4.41, 0.68), [167, 125, 103])];
    /// Dry bushes cut and heaped up.
    HeapOfCutBrush = 665, "heap of cut brush", 210.0, [137, 121, 89], [((-0.05, 0.03, 0.24), (1.68, 1.51, 0.48), [137, 121, 89]), ((-0.06, 0.14, 0.72), (1.08, 0.87, 0.48), [137, 121, 89])];
    /// A machine that turns branches into chips.
    WoodChipper = 666, "wood chipper", 1900.0, [231, 173, 48], [((-0.51, 0.00, 0.33), (1.44, 1.99, 0.65), [115, 106, 99]), ((0.12, 0.00, 0.98), (1.25, 2.36, 0.65), [194, 147, 56]), ((0.31, 0.00, 1.63), (1.27, 2.58, 0.65), [231, 173, 48]), ((-0.58, 0.00, 2.28), (0.28, 0.84, 0.65), [231, 173, 48])];
    /// A tall mast with aerials and a red lamp.
    RadioMast = 667, "radio mast", 2600.0, [203, 63, 48], [((0.00, -0.01, 0.97), (1.36, 1.36, 1.93), [196, 176, 171]), ((-0.09, -0.01, 2.90), (0.69, 0.61, 1.93), [218, 169, 166]), ((0.03, 0.04, 4.83), (1.24, 0.74, 1.93), [225, 201, 197]), ((0.02, 0.10, 6.77), (0.75, 0.62, 1.93), [222, 190, 187]), ((0.10, -0.01, 8.70), (0.85, 0.75, 1.93), [228, 215, 212]), ((-0.04, -0.01, 10.63), (0.20, 0.18, 1.93), [222, 128, 122])];
    /// A small hut with dishes and a fence.
    HutForAMast = 668, "hut for a mast", 7400.0, [196, 191, 181], [((0.01, 0.01, 0.30), (3.06, 2.48, 0.59), [196, 191, 181]), ((-0.28, 0.00, 1.19), (3.09, 1.93, 1.19), [196, 191, 181]), ((-0.18, 0.00, 2.08), (2.20, 1.75, 0.59), [196, 191, 181]), ((-0.02, 0.07, 2.97), (1.80, 0.42, 1.19), [223, 224, 222])];
    /// Instruments that measure the weather.
    WeatherStation = 669, "weather station", 130.0, [239, 240, 239], [((-0.09, -0.08, 0.31), (0.64, 0.62, 0.61), [208, 210, 210]), ((-0.05, 0.04, 0.92), (0.34, 0.39, 0.61), [200, 202, 203]), ((-0.04, 0.12, 1.53), (0.54, 0.42, 0.61), [193, 194, 196]), ((-0.05, 0.22, 2.14), (0.39, 0.18, 0.61), [218, 220, 220]), ((-0.11, 0.01, 2.75), (0.55, 0.16, 0.61), [140, 141, 145])];
    /// A nodding pump over an oil well.
    OilPump = 670, "oil pump", 9800.0, [69, 124, 155], [((-0.28, -0.07, 0.33), (1.60, 5.28, 0.66), [166, 167, 164]), ((-0.20, -0.07, 1.00), (1.79, 5.56, 0.66), [127, 135, 135]), ((0.17, -0.07, 1.66), (1.10, 4.67, 0.66), [69, 124, 155]), ((0.29, -0.07, 2.33), (0.98, 4.65, 0.66), [128, 143, 144]), ((0.19, -0.07, 2.99), (0.45, 4.93, 0.66), [157, 155, 133]), ((0.57, -0.07, 3.66), (0.30, 3.98, 0.66), [153, 151, 131])];
    /// Valves on top of an oil well.
    WellHead = 671, "well head", 620.0, [188, 63, 48], [((-0.02, 0.00, 0.33), (1.27, 1.23, 0.65), [186, 165, 160]), ((0.07, 0.00, 0.98), (1.42, 0.46, 0.65), [178, 103, 100]), ((0.00, 0.00, 1.63), (0.31, 0.31, 0.65), [191, 121, 115])];
    /// A large solar panel that turns to the sun.
    SunFollowingPanels = 672, "sun following panels", 1300.0, [29, 44, 77], [((0.00, 0.00, 0.34), (0.87, 0.87, 0.69), [185, 184, 180]), ((0.06, 0.00, 1.38), (0.30, 0.37, 1.38), [139, 141, 144]), ((0.82, 0.01, 1.72), (3.60, 0.27, 0.69), [181, 182, 184]), ((0.27, 0.00, 2.41), (3.63, 0.76, 0.69), [178, 179, 181]), ((-0.55, 0.00, 3.10), (3.63, 0.76, 0.69), [179, 180, 182])];
    /// A wind turbine for one house.
    SmallWindTurbine = 673, "small wind turbine", 740.0, [241, 242, 243], [((0.58, 0.00, 0.61), (0.78, 0.78, 1.21), [208, 208, 205]), ((0.58, 0.00, 3.03), (0.22, 0.22, 3.64), [241, 242, 243]), ((0.73, 0.02, 5.46), (0.20, 0.48, 1.21), [241, 242, 243]), ((0.00, 0.00, 6.67), (2.59, 2.00, 1.21), [231, 215, 216])];
    /// A heap of stones with a mark of the height.
    StoneOfTheSummit = 674, "stone of the summit", 560.0, [188, 186, 181], [((0.01, 0.00, 0.26), (1.27, 1.26, 0.53), [188, 186, 181]), ((-0.04, 0.00, 0.79), (0.69, 0.58, 0.53), [188, 186, 181]), ((-0.10, 0.04, 1.32), (0.31, 0.32, 0.53), [188, 186, 181])];
    /// A small round house to watch the stars from.
    DomeForStars = 675, "dome for stars", 3400.0, [236, 237, 236], [((-0.05, 0.00, 1.40), (3.59, 3.69, 2.80), [236, 237, 236]), ((-0.02, 0.00, 3.15), (3.30, 3.46, 0.70), [236, 237, 236]), ((0.34, 0.00, 3.85), (2.15, 3.03, 0.70), [209, 211, 210])];
    /// A flat rock with holes worn by grinding acorns.
    StoneWithGrindingHoles = 676, "stone with grinding holes", 3800.0, [181, 173, 162], [((0.00, 0.00, 0.19), (2.47, 2.30, 0.38), [181, 173, 162]), ((0.00, 0.00, 0.57), (2.15, 2.05, 0.38), [181, 173, 162])];
    /// A trickle of water that falls over rocks.
    WaterOverRocks = 677, "water over rocks", 5200.0, [149, 147, 142], [((0.13, 0.05, 0.33), (2.98, 2.66, 0.67), [149, 147, 142]), ((-0.63, 0.00, 1.00), (3.34, 2.02, 0.67), [149, 147, 142]), ((-0.69, -0.06, 1.67), (2.78, 1.61, 0.67), [149, 147, 142]), ((-0.74, 0.16, 2.34), (1.02, 1.42, 0.67), [149, 147, 142])];
    /// A sign that says to look out for snakes.
    SnakeWarningSign = 678, "snake warning sign", 21.0, [237, 203, 48], [];
    /// A sign that says what to do about big cats.
    BigCatSign = 679, "big cat sign", 24.0, [231, 229, 218], [((-0.06, -0.42, 0.32), (0.10, 0.10, 0.64), [152, 125, 90]), ((-0.06, 0.42, 0.32), (0.10, 0.10, 0.64), [152, 125, 90]), ((-0.04, 0.00, 0.96), (0.93, 0.13, 0.64), [196, 188, 174]), ((-0.05, 0.01, 1.61), (0.95, 0.26, 0.64), [192, 173, 144])];
    /// A hole in a bank where coyotes live.
    CoyoteDen = 680, "coyote den", 2400.0, [162, 137, 105], [((-0.03, 0.02, 0.27), (2.17, 2.65, 0.53), [162, 137, 105]), ((-0.08, 0.14, 0.80), (1.78, 1.92, 0.53), [162, 137, 105])];
    /// A bleached skull with antlers on a stone.
    BleachedSkull = 681, "bleached skull", 3.0, [234, 227, 212], [((-0.04, 0.00, 0.31), (0.69, 0.56, 0.61), [180, 178, 171]), ((-0.06, 0.00, 0.92), (0.37, 0.06, 0.61), [212, 206, 192])];
    /// A black tree that a fire left.
    BurntTree = 682, "burnt tree", 820.0, [41, 39, 39], [((0.19, 0.04, 0.33), (1.41, 1.41, 0.65), [125, 125, 120]), ((0.20, 0.04, 0.98), (0.34, 0.36, 0.65), [41, 39, 39]), ((-0.23, 0.09, 1.63), (0.39, 1.12, 0.65), [41, 39, 39]), ((0.40, -0.01, 2.28), (1.13, 0.68, 0.65), [41, 39, 39]), ((0.22, -0.10, 2.93), (0.72, 0.49, 0.65), [41, 39, 39]), ((0.48, -0.08, 3.58), (0.21, 0.38, 0.65), [41, 39, 39])];
    /// A bent tree with a swing on a rope.
    RopeSwingTree = 683, "rope swing tree", 2900.0, [155, 139, 115], [((0.38, -1.18, 0.37), (0.20, 0.08, 0.74), [155, 139, 115]), ((-0.16, 0.98, 0.74), (0.38, 0.37, 1.47), [155, 139, 115]), ((0.37, -1.15, 1.10), (0.25, 0.09, 0.74), [197, 178, 150]), ((0.28, -1.18, 1.84), (0.05, 0.05, 0.74), [204, 195, 176]), ((-0.07, 0.77, 1.84), (0.45, 0.39, 0.74), [155, 139, 115]), ((0.00, -0.11, 2.58), (1.42, 0.26, 0.74), [155, 139, 115]), ((0.02, -0.22, 3.31), (2.97, 1.07, 0.74), [113, 128, 88]), ((-0.06, 0.12, 4.05), (3.62, 1.33, 0.74), [66, 118, 60])];
    /// A fallen oak that one can walk over a stream on.
    FallenOakOverAStream = 684, "fallen oak over a stream", 3600.0, [134, 118, 93], [((-0.03, -0.73, 0.27), (3.09, 2.48, 0.55), [119, 131, 130]), ((-0.14, -0.28, 0.82), (4.21, 0.79, 0.55), [134, 118, 93]), ((-0.09, 1.85, 1.36), (1.31, 2.20, 0.55), [66, 105, 56])];
    /// Tall yellow mustard in flower.
    WildMustard = 685, "wild mustard", 4.0, [237, 211, 39], [((0.04, 0.11, 0.25), (0.85, 0.98, 0.50), [77, 137, 70]), ((-0.02, -0.16, 0.75), (0.54, 0.73, 0.50), [168, 184, 73]), ((0.06, 0.31, 1.24), (0.66, 1.31, 0.50), [237, 211, 39])];
    /// Blue lupins in a patch.
    BlueLupins = 686, "blue lupins", 3.0, [97, 89, 188], [((0.01, 0.00, 0.20), (1.05, 1.08, 0.41), [105, 127, 126]), ((-0.03, 0.00, 0.61), (1.04, 1.01, 0.41), [97, 89, 188])];
    /// A bush of orange monkey flowers.
    StickyMonkeyFlowers = 687, "sticky monkey flowers", 9.0, [237, 153, 63], [((0.02, 0.00, 0.39), (0.76, 0.78, 0.78), [96, 126, 63])];
    /// A toyon bush heavy with red berries.
    ToyonWithBerries = 688, "toyon with berries", 120.0, [203, 56, 39], [((0.00, 0.00, 0.27), (0.14, 0.14, 0.53), [101, 80, 60]), ((-0.07, -0.03, 0.80), (1.05, 1.01, 0.53), [74, 110, 59]), ((-0.01, -0.01, 1.33), (1.32, 1.25, 0.53), [77, 119, 61]), ((0.04, -0.04, 1.86), (1.18, 0.98, 0.53), [85, 115, 59])];
    /// Buckwheat with round heads of dry flowers.
    WildBuckwheat = 689, "wild buckwheat", 6.0, [221, 188, 170], [((0.06, -0.04, 0.19), (0.65, 0.68, 0.37), [133, 135, 107]), ((0.02, -0.02, 0.56), (0.56, 0.57, 0.37), [221, 188, 170])];
    /// A grey green bush of the dry hills.
    CoyoteBrush = 690, "coyote brush", 60.0, [129, 144, 101], [((-0.05, -0.01, 0.64), (1.21, 1.12, 1.28), [129, 144, 101])];
    /// Tall golden grass of summer.
    TallDryGrass = 691, "tall dry grass", 3.0, [206, 181, 124], [((0.00, 0.01, 0.29), (1.24, 1.25, 0.59), [206, 181, 124]), ((0.02, 0.04, 0.88), (0.68, 0.54, 0.59), [206, 181, 124])];
    /// A vine with spiny fruit that climbs a dead bush.
    WildCucumberVine = 692, "wild cucumber vine", 5.0, [111, 153, 80], [((0.00, 0.04, 0.30), (1.31, 1.38, 0.60), [111, 153, 80]), ((-0.07, 0.03, 0.90), (1.02, 0.97, 0.60), [111, 153, 80])];
    /// A young oak in a guard tube.
    OakSeedlingInATube = 693, "oak seedling in a tube", 4.0, [124, 162, 97], [((0.00, 0.00, 0.31), (0.63, 0.63, 0.62), [131, 127, 121]), ((0.00, 0.02, 0.92), (0.27, 0.25, 0.62), [124, 162, 97])];
    /// A narrow bridge of logs with a rail.
    BridgeOfLogs = 694, "bridge of logs", 980.0, [158, 129, 97], [((0.00, 0.00, 0.25), (1.14, 3.91, 0.50), [158, 129, 97]), ((0.00, -0.58, 1.00), (0.09, 3.64, 1.00), [158, 129, 97]), ((0.00, 0.58, 1.00), (0.09, 3.64, 1.00), [158, 129, 97])];
    /// A box on a post with a book to sign.
    BoxWithAVisitorsBook = 695, "box with a visitors book", 19.0, [170, 142, 108], [((0.00, 0.00, 0.27), (0.12, 0.12, 0.54), [170, 142, 108]), ((0.00, 0.00, 0.81), (0.49, 0.36, 0.54), [170, 142, 108]), ((-0.01, 0.00, 1.36), (0.50, 0.37, 0.54), [191, 170, 146])];
    /// A large pair of glasses to look at the view with.
    LookerForACoin = 696, "looker for a coin", 95.0, [89, 129, 149], [((0.00, 0.00, 0.27), (0.47, 0.47, 0.54), [156, 165, 168]), ((0.00, 0.00, 0.80), (0.20, 0.20, 0.54), [89, 129, 149]), ((0.06, 0.01, 1.34), (0.36, 0.57, 0.54), [124, 145, 158])];
    /// Steps of rough stone up a bank.
    StepsOfRoughStone = 697, "steps of rough stone", 1900.0, [188, 181, 170], [((-0.06, -0.01, 0.34), (1.77, 1.89, 0.68), [188, 181, 170]), ((-0.54, 0.00, 1.01), (1.95, 1.00, 0.68), [188, 181, 170])];
    /// A great boulder with chalk marks and a mat.
    BoulderWithChalkMarks = 698, "boulder with chalk marks", 14000.0, [188, 170, 149], [((0.20, 0.06, 0.30), (2.63, 2.84, 0.61), [155, 147, 157]), ((-0.67, -0.13, 0.91), (2.62, 1.88, 0.61), [188, 170, 149]), ((-0.61, -0.27, 1.51), (2.50, 1.87, 0.61), [188, 170, 149]), ((-0.60, -0.24, 2.12), (1.92, 1.44, 0.61), [188, 170, 149])];
    /// A ramp of boards for mountain bikes.
    JumpForMountainBikes = 699, "jump for mountain bikes", 330.0, [166, 139, 108], [((0.03, 0.01, 0.23), (1.25, 4.20, 0.46), [142, 118, 91]), ((-0.67, 0.01, 0.69), (1.19, 2.54, 0.46), [142, 118, 91])];
    /// A steel gate across a fire road.
    CanyonGate = 700, "canyon gate", 240.0, [118, 124, 124], [((0.00, 0.00, 0.68), (4.25, 0.18, 1.35), [171, 156, 115])];
    /// Flat stones to rest on round a cold fire.
    RestingStones = 701, "resting stones", 1100.0, [197, 188, 173], [];
    /// A bronze model of the hills on a stone.
    MapCastInBronze = 702, "map cast in bronze", 740.0, [170, 134, 80], [((0.00, 0.00, 0.25), (0.90, 0.70, 0.50), [170, 168, 163]), ((0.00, 0.00, 0.75), (1.09, 0.79, 0.50), [170, 134, 80])];
    /// A low fountain of tiles in the form of a star.
    TiledStarFountain = 703, "tiled star fountain", 2300.0, [56, 111, 173], [((0.00, 0.00, 0.34), (1.50, 1.51, 0.67), [158, 168, 178]), ((0.00, 0.00, 1.01), (0.71, 0.71, 0.67), [111, 150, 187])];
    /// A bench of plaster and painted tiles.
    TiledBench = 704, "tiled bench", 980.0, [225, 188, 89], [((-0.05, -0.01, 0.48), (1.86, 0.61, 0.97), [226, 214, 189]), ((-0.35, 0.00, 1.21), (1.24, 0.17, 0.48), [218, 212, 200])];
    /// A great clay jar with a plant that hangs over.
    GreatOilJar = 705, "great oil jar", 140.0, [188, 129, 89], [((0.00, 0.00, 0.48), (0.75, 0.75, 0.95), [188, 129, 89]), ((-0.02, 0.00, 1.19), (1.07, 1.03, 0.48), [188, 129, 89])];
    /// Pots of flowers on three steps.
    FlowerPotsOnStairs = 706, "flower pots on stairs", 190.0, [188, 124, 85], [((0.00, 0.00, 0.30), (1.58, 1.02, 0.60), [219, 210, 194]), ((-0.20, 0.05, 0.90), (1.42, 0.61, 0.60), [173, 163, 150])];
    /// A tree of iron with candles in glasses.
    IronCandleTree = 707, "iron candle tree", 34.0, [63, 63, 66], [((0.00, 0.00, 0.26), (0.45, 0.45, 0.53), [63, 63, 66]), ((0.00, 0.00, 1.05), (0.48, 0.48, 1.05), [119, 124, 122])];
    /// An arch of plaster under bougainvillea.
    ArchOfPaperFlowers = 708, "arch of paper flowers", 160.0, [206, 48, 137], [((-0.01, -0.86, 0.65), (0.36, 0.36, 1.31), [239, 229, 206]), ((0.05, 0.88, 0.33), (0.44, 0.48, 0.65), [191, 185, 162]), ((0.00, 0.89, 1.31), (0.47, 0.65, 1.31), [197, 152, 153]), ((0.08, -0.87, 1.63), (0.39, 0.53, 0.65), [231, 204, 193]), ((-0.02, -0.05, 2.29), (2.13, 0.50, 0.65), [214, 187, 176]), ((0.01, -0.11, 2.94), (1.47, 0.58, 0.65), [195, 138, 147])];
    /// An old well with a wheel and a bucket.
    WellWithAWheel = 709, "well with a wheel", 1400.0, [203, 188, 162], [((0.00, 0.00, 0.32), (1.37, 1.37, 0.63), [203, 188, 162]), ((0.00, 0.00, 0.95), (1.35, 1.33, 0.63), [159, 146, 126]), ((0.17, 0.00, 1.58), (0.65, 0.18, 0.63), [148, 138, 124]), ((0.00, 0.00, 2.21), (1.26, 0.07, 0.63), [85, 86, 88])];
    /// A long table laid under a roof of vines.
    LongTableUnderVines = 710, "long table under vines", 420.0, [179, 149, 111], [((0.01, 0.00, 0.69), (3.27, 2.27, 1.38), [179, 149, 111]), ((1.15, -1.65, 1.72), (0.10, 0.10, 0.69), [152, 126, 94]), ((-1.15, -1.65, 1.72), (0.10, 0.10, 0.69), [152, 126, 94]), ((1.15, 1.65, 1.72), (0.10, 0.10, 0.69), [152, 126, 94]), ((-1.15, 1.65, 1.72), (0.10, 0.10, 0.69), [152, 126, 94]), ((-0.04, -0.01, 2.41), (3.32, 2.48, 0.69), [120, 132, 85])];
    /// A lemon tree in a large blue pot.
    LemonInABluePot = 711, "lemon in a blue pot", 110.0, [48, 105, 173], [((0.00, 0.00, 0.27), (0.74, 0.74, 0.54), [98, 129, 181]), ((0.00, 0.00, 0.81), (0.74, 0.74, 0.54), [64, 84, 127]), ((0.00, 0.02, 1.63), (0.81, 0.81, 1.08), [94, 130, 64])];
    /// A large corner sofa with a low table.
    CornerSofaOutdoors = 712, "corner sofa outdoors", 120.0, [206, 203, 196], [((-0.09, -0.06, 0.21), (2.36, 1.93, 0.41), [185, 164, 139]), ((-0.11, -0.10, 0.62), (2.32, 1.88, 0.41), [191, 180, 169])];
    /// A low table with a fire in its middle.
    TableWithAFlame = 713, "table with a flame", 95.0, [149, 147, 142], [((0.00, 0.00, 0.21), (1.30, 0.75, 0.41), [149, 147, 142]), ((0.02, 0.01, 0.62), (1.29, 0.84, 0.41), [149, 147, 142])];
    /// A bench that goes right round a tree.
    BenchRoundATree = 714, "bench round a tree", 620.0, [188, 155, 118], [((0.00, 0.00, 0.36), (1.72, 1.72, 0.72), [188, 155, 118]), ((0.00, 0.00, 1.08), (1.09, 1.09, 0.72), [156, 129, 97]), ((0.00, 0.00, 1.80), (0.31, 0.31, 0.72), [114, 91, 69]), ((-0.05, -0.10, 2.52), (1.57, 1.72, 0.72), [80, 111, 62]), ((-0.05, -0.03, 3.24), (2.08, 2.11, 0.72), [68, 121, 62]), ((0.03, -0.06, 3.96), (1.82, 1.64, 0.72), [66, 119, 61])];
    /// Two rocking chairs and a small table.
    PairOfRockers = 715, "pair of rockers", 38.0, [221, 221, 215], [((-0.02, 0.00, 0.31), (1.83, 0.61, 0.62), [221, 221, 215]), ((-0.11, 0.00, 0.93), (1.87, 0.49, 0.62), [221, 221, 215])];
    /// A chair of cloth that hangs on a frame.
    HangingChairOnAFrame = 716, "hanging chair on a frame", 29.0, [229, 223, 212], [((-0.08, 0.00, 0.26), (0.58, 0.70, 0.53), [75, 77, 82]), ((-0.13, 0.00, 0.79), (0.78, 1.14, 0.53), [212, 200, 190]), ((-0.18, 0.00, 1.32), (0.82, 0.83, 0.53), [229, 223, 212]), ((-0.15, 0.11, 1.85), (0.31, 0.29, 0.53), [160, 150, 135])];
    /// A wide bed that hangs from a wooden frame.
    BedThatSwings = 717, "bed that swings", 140.0, [243, 241, 234], [((0.00, 0.00, 0.29), (2.28, 1.26, 0.59), [206, 186, 162]), ((0.00, 0.00, 0.88), (2.38, 1.32, 0.59), [206, 202, 195]), ((0.60, -1.09, 1.47), (0.24, 0.12, 0.59), [202, 190, 174]), ((-0.60, -1.09, 1.47), (0.24, 0.12, 0.59), [202, 190, 174]), ((0.60, 1.09, 1.47), (0.24, 0.12, 0.59), [202, 190, 174]), ((-0.60, 1.09, 1.47), (0.24, 0.12, 0.59), [202, 190, 174]), ((0.00, 0.01, 2.07), (2.40, 1.32, 0.59), [212, 203, 190])];
    /// A small iron table with two folding chairs.
    CafePair = 718, "cafe pair", 27.0, [63, 129, 111], [((0.00, 0.00, 0.49), (1.52, 0.40, 0.99), [63, 129, 111])];
    /// A round seat of stone round a fire bowl.
    SunkenSeats = 719, "sunken seats", 5200.0, [200, 196, 188], [((-0.08, 0.00, 0.20), (3.78, 3.26, 0.40), [200, 196, 188]), ((-0.10, 0.00, 0.60), (3.80, 3.28, 0.40), [200, 196, 188])];
    /// A wide net to lie on over a wooden frame.
    LoungeNetInAFrame = 720, "lounge net in a frame", 31.0, [231, 229, 218], [];
    /// A wall of slate that water runs down.
    WallOfRunningWater = 721, "wall of running water", 1900.0, [111, 115, 121], [((0.00, 0.02, 0.35), (1.39, 0.70, 0.70), [140, 148, 149]), ((-0.09, 0.02, 1.39), (1.14, 0.21, 1.39), [136, 143, 149])];
    /// Water that wells out of stacked slate.
    FountainOfStackedSlate = 722, "fountain of stacked slate", 540.0, [134, 132, 134], [((0.00, 0.00, 0.32), (1.09, 1.09, 0.65), [134, 132, 134]), ((-0.01, 0.00, 0.97), (0.45, 0.43, 0.65), [134, 132, 134])];
    /// A round tub of cold water with steps.
    SmallColdPool = 723, "small cold pool", 1400.0, [173, 142, 105], [((-0.01, 0.00, 0.24), (1.62, 2.05, 0.49), [173, 142, 105]), ((-0.11, 0.00, 0.73), (1.63, 1.86, 0.49), [173, 142, 105]), ((-0.09, 0.00, 1.22), (1.66, 1.91, 0.49), [173, 142, 105])];
    /// A slide of air and water for a yard.
    WaterSlideOfAir = 724, "water slide of air", 85.0, [63, 149, 218], [((-0.02, 0.00, 0.31), (2.15, 3.39, 0.63), [103, 141, 185]), ((-0.85, 0.00, 0.94), (2.23, 1.83, 0.63), [151, 145, 171]), ((-1.16, 0.00, 1.57), (2.23, 1.21, 0.63), [155, 148, 173]), ((-1.34, 0.00, 2.19), (2.22, 0.81, 0.63), [167, 150, 160]), ((-1.57, 0.00, 2.82), (2.08, 0.36, 0.63), [206, 125, 76])];
    /// Rings that spray water on a soft floor.
    GroundThatSprays = 725, "ground that sprays", 900.0, [188, 215, 221], [((0.00, 0.00, 0.25), (2.43, 2.43, 0.51), [169, 186, 188]), ((0.00, 0.00, 0.76), (1.46, 1.25, 0.51), [215, 199, 179]), ((0.00, 0.00, 1.27), (1.21, 0.90, 0.51), [226, 167, 111])];
    /// A bamboo that fills with water and tips over.
    BambooThatTips = 726, "bamboo that tips", 130.0, [196, 184, 124], [((-0.01, 0.00, 0.29), (1.02, 1.44, 0.58), [162, 164, 150]), ((-0.41, -0.03, 0.87), (0.09, 0.87, 0.58), [196, 184, 124])];
    /// A small pond with lilies and a stone frog.
    PondWithFrogs = 727, "pond with frogs", 1700.0, [75, 124, 124], [((-0.01, 0.01, 0.26), (2.13, 1.64, 0.51), [128, 150, 142]), ((-0.49, -0.97, 0.77), (0.18, 0.20, 0.51), [80, 100, 53])];
    /// A roller with the cover of a pool.
    RollerForAPoolCover = 728, "roller for a pool cover", 74.0, [89, 160, 203], [((0.13, 0.00, 0.21), (2.96, 0.69, 0.42), [89, 160, 203]), ((0.00, 0.04, 0.63), (2.63, 0.47, 0.42), [89, 160, 203])];
    /// The rails one climbs out of a pool by.
    LadderAndRailOfAPool = 729, "ladder and rail of a pool", 46.0, [206, 209, 212], [((-0.01, -0.04, 0.23), (1.65, 0.89, 0.46), [206, 209, 212]), ((0.10, 0.07, 0.69), (0.75, 0.36, 0.46), [206, 209, 212])];
    /// A barrow full of soil with a spade in it.
    BarrowOfSoil = 730, "barrow of soil", 92.0, [63, 153, 105], [];
    /// A drum on a frame that turns compost.
    BarrelThatTurnsCompost = 731, "barrel that turns compost", 68.0, [56, 111, 80], [((-0.01, 0.00, 0.62), (1.01, 0.60, 1.25), [108, 119, 109])];
    /// Clay pots stacked and tipped over.
    HeapOfClayPots = 732, "heap of clay pots", 54.0, [188, 124, 85], [((-0.03, -0.01, 0.32), (0.84, 0.60, 0.64), [188, 124, 85])];
    /// A small mower that mows by itself, in its dock.
    MowerThatMowsAlone = 733, "mower that mows alone", 13.0, [97, 101, 105], [];
    /// A heap of leaves with a rake in it.
    RakeInTheLeaves = 734, "rake in the leaves", 9.0, [188, 134, 63], [];
    /// A garden hose left in rings on the grass.
    HoseInAHeap = 735, "hose in a heap", 7.0, [63, 170, 97], [];
    /// Berry bushes under a net on hoops.
    BerriesUnderANet = 736, "berries under a net", 46.0, [188, 63, 56], [((-0.02, 0.00, 0.29), (1.41, 1.61, 0.58), [130, 139, 97]), ((0.00, 0.00, 0.87), (1.05, 1.81, 0.58), [165, 175, 159])];
    /// A sieve on legs over a heap of fine soil.
    SieveAndScreenedSoil = 737, "sieve and screened soil", 160.0, [179, 149, 111], [((0.08, 0.00, 0.26), (0.95, 1.12, 0.51), [117, 98, 78]), ((-0.08, 0.00, 0.77), (0.85, 0.81, 0.51), [179, 149, 111])];
    /// A block with an axe in it and split wood.
    BlockAndAxe = 738, "block and axe", 88.0, [170, 139, 101], [((-0.04, -0.04, 0.25), (1.08, 0.65, 0.50), [140, 114, 84]), ((-0.12, -0.48, 0.74), (0.14, 0.17, 0.50), [170, 139, 101])];
    /// A small wooden castle for children.
    CastleOfBoards = 739, "castle of boards", 340.0, [196, 166, 124], [((0.02, 0.00, 0.70), (2.15, 1.90, 1.40), [196, 166, 124]), ((0.70, -0.85, 1.75), (0.56, 0.56, 0.70), [142, 136, 147]), ((-0.70, -0.85, 1.75), (0.56, 0.56, 0.70), [143, 137, 148]), ((0.70, 0.85, 1.75), (0.56, 0.56, 0.70), [187, 120, 89]), ((-0.70, 0.85, 1.75), (0.56, 0.56, 0.70), [188, 121, 90]), ((0.70, -0.85, 2.45), (0.24, 0.24, 0.70), [107, 126, 168]), ((-0.70, -0.85, 2.45), (0.24, 0.24, 0.70), [107, 126, 168]), ((0.70, 0.85, 2.45), (0.24, 0.24, 0.70), [200, 89, 48]), ((-0.70, 0.85, 2.45), (0.24, 0.24, 0.70), [200, 89, 48])];
    /// A wire between two posts with a seat to ride on.
    WireToRideOn = 740, "wire to ride on", 260.0, [149, 124, 97], [((2.79, 0.00, 0.34), (0.76, 0.36, 0.68), [149, 124, 97]), ((-2.20, 0.00, 0.34), (0.90, 1.72, 0.68), [149, 124, 97]), ((0.00, 0.00, 1.02), (0.90, 5.88, 0.68), [149, 124, 97]), ((2.60, 0.00, 1.70), (0.25, 0.23, 0.68), [149, 124, 97]), ((-1.52, 0.00, 1.70), (0.12, 1.50, 0.68), [149, 124, 97]), ((0.00, 0.00, 2.38), (0.31, 5.41, 0.68), [149, 124, 97])];
    /// A strap between two posts to balance on.
    StrapToWalkOn = 741, "strap to walk on", 150.0, [231, 108, 56], [((0.00, 0.02, 0.25), (0.95, 4.39, 0.50), [99, 118, 168]), ((0.00, 0.00, 1.00), (0.26, 4.65, 1.00), [180, 137, 106])];
    /// A small kitchen for mud pies.
    KitchenForMud = 742, "kitchen for mud", 52.0, [173, 149, 124], [((-0.01, 0.00, 0.30), (1.20, 0.47, 0.60), [173, 149, 124]), ((-0.09, 0.02, 0.90), (1.15, 0.32, 0.60), [173, 149, 124])];
    /// A small green with a hole and a flag.
    GreenToPuttOn = 743, "green to putt on", 120.0, [63, 149, 75], [];
    /// A table with water, wheels and cups.
    TableForWaterPlay = 744, "table for water play", 41.0, [89, 179, 218], [((0.00, 0.00, 0.31), (1.00, 0.67, 0.62), [89, 179, 218]), ((-0.01, 0.01, 0.94), (0.71, 0.36, 0.62), [212, 164, 85])];
    /// Two small goals with a ball between them.
    RowOfLittleGoals = 745, "row of little goals", 18.0, [236, 236, 234], [((0.00, 0.00, 0.21), (1.23, 4.02, 0.41), [236, 236, 234]), ((1.61, 0.00, 0.62), (1.23, 0.28, 0.41), [236, 236, 234]), ((-1.62, 0.00, 0.62), (1.23, 0.28, 0.41), [236, 236, 234])];
    /// Poles under climbing beans with a way in.
    TentOfBeans = 746, "tent of beans", 12.0, [75, 149, 69], [((-0.01, 0.01, 0.28), (1.84, 1.68, 0.56), [75, 149, 69]), ((-0.04, 0.00, 0.83), (1.40, 1.28, 0.56), [119, 155, 85]), ((-0.05, 0.01, 1.39), (0.96, 0.88, 0.56), [75, 149, 69]), ((-0.07, 0.00, 1.94), (0.42, 0.40, 0.56), [142, 158, 98])];
    /// A playhouse with a porch and window boxes.
    PlayhouseWithAPorch = 747, "playhouse with a porch", 410.0, [149, 188, 196], [((0.17, 0.01, 0.33), (1.63, 1.94, 0.65), [175, 169, 154]), ((0.14, 0.01, 0.98), (1.62, 1.89, 0.65), [149, 188, 196]), ((0.17, -0.01, 1.64), (1.72, 1.93, 0.65), [186, 124, 123])];
    /// Chimes that hang from a tall iron hook.
    ChimesOnAHook = 748, "chimes on a hook", 7.0, [212, 215, 218], [];
    /// A ball of blue glass on a pillar.
    BallOfBlueGlass = 749, "ball of blue glass", 24.0, [56, 97, 188], [((-0.01, 0.01, 0.28), (0.58, 0.37, 0.57), [161, 167, 154]), ((0.00, 0.13, 0.86), (0.38, 0.38, 0.57), [120, 135, 187])];
    /// Bright pinwheels that turn in the wind.
    RowOfPinwheels = 750, "row of pinwheels", 1.0, [231, 69, 89], [];
    /// A bear cut out of a trunk with a saw.
    BearCutWithASaw = 751, "bear cut with a saw", 210.0, [149, 115, 80], [((0.05, 0.00, 0.65), (0.55, 0.59, 1.30), [149, 115, 80])];
    /// A tall rooster made of scrap metal.
    RoosterOfScrap = 752, "rooster of scrap", 36.0, [188, 105, 48], [((0.12, 0.00, 0.33), (0.28, 0.35, 0.66), [143, 90, 65]), ((-0.03, 0.00, 0.99), (0.28, 1.01, 0.66), [173, 120, 81])];
    /// An old wagon wheel among flowers.
    WheelOfAnOldWagon = 753, "wheel of an old wagon", 58.0, [173, 144, 108], [((0.01, 0.03, 0.30), (1.25, 0.30, 0.60), [125, 124, 86]), ((-0.13, 0.02, 0.90), (1.09, 0.13, 0.60), [173, 144, 108])];
    /// An old rowing boat planted with flowers.
    BoatFullOfFlowers = 754, "boat full of flowers", 290.0, [89, 149, 170], [((-0.12, -0.19, 0.21), (0.96, 2.37, 0.43), [120, 126, 123]), ((0.10, -0.20, 0.64), (0.70, 1.76, 0.43), [121, 139, 92])];
    /// An old bath on feet planted with flowers.
    BathFullOfFlowers = 755, "bath full of flowers", 240.0, [236, 236, 234], [((0.00, 0.00, 0.24), (0.68, 1.32, 0.48), [236, 236, 234]), ((-0.04, 0.01, 0.72), (0.69, 1.31, 0.48), [156, 157, 150])];
    /// An old painted bicycle with baskets of flowers.
    BicycleWithFlowers = 756, "bicycle with flowers", 21.0, [97, 188, 179], [((0.00, 0.01, 0.29), (0.05, 1.00, 0.58), [97, 188, 179]), ((-0.01, 0.00, 0.87), (0.33, 1.51, 0.58), [146, 141, 105])];
    /// A tall red gate of two posts and two beams.
    RedWoodenGate = 757, "red wooden gate", 520.0, [196, 63, 48], [((0.00, -1.30, 0.34), (0.42, 0.42, 0.67), [173, 118, 112]), ((0.00, 1.30, 0.34), (0.42, 0.42, 0.67), [173, 118, 112]), ((0.00, -1.30, 1.34), (0.27, 0.27, 1.34), [196, 63, 48]), ((0.00, 1.30, 1.34), (0.27, 0.27, 1.34), [196, 63, 48]), ((0.00, 0.00, 2.35), (2.87, 0.27, 0.67), [196, 63, 48]), ((0.00, 0.00, 3.02), (3.55, 0.26, 0.67), [154, 72, 67])];
    /// A red bridge bent like a bow.
    BridgeLikeABow = 758, "bridge like a bow", 360.0, [203, 75, 48], [((1.18, 0.00, 0.25), (1.30, 0.78, 0.50), [203, 75, 48]), ((-1.18, 0.00, 0.25), (1.30, 0.79, 0.50), [203, 75, 48]), ((0.10, 0.00, 0.75), (1.30, 2.71, 0.50), [203, 75, 48]), ((-0.06, -0.62, 1.26), (0.08, 2.29, 0.50), [203, 75, 48]), ((-0.06, 0.62, 1.26), (0.08, 2.29, 0.50), [203, 75, 48])];
    /// Gravel raked in lines round three stones.
    GardenOfRakedGravel = 759, "garden of raked gravel", 2900.0, [215, 212, 203], [((0.00, 0.00, 0.18), (3.10, 2.21, 0.36), [215, 212, 203]), ((-0.21, -0.82, 0.54), (0.55, 0.42, 0.36), [137, 135, 132]), ((0.30, 0.60, 0.54), (0.24, 0.17, 0.36), [137, 136, 132]), ((-0.40, 0.92, 0.54), (0.06, 0.06, 0.36), [136, 135, 131])];
    /// A small stone tower with five roofs.
    TowerOfStoneRoofs = 760, "tower of stone roofs", 860.0, [188, 188, 182], [((0.00, -0.02, 0.30), (0.80, 0.70, 0.60), [188, 188, 182]), ((0.00, -0.07, 1.20), (0.55, 0.55, 1.20), [188, 188, 182]), ((0.00, -0.07, 2.10), (0.20, 0.20, 0.60), [188, 188, 182])];
    /// A large calm face cut in stone.
    CalmStoneFace = 761, "calm stone face", 190.0, [184, 181, 173], [((0.01, 0.01, 0.28), (0.80, 0.61, 0.56), [155, 157, 145]), ((0.03, 0.05, 1.12), (0.70, 0.58, 1.12), [184, 181, 173])];
    /// Three round cushions of moss and ferns.
    BallsOfMoss = 762, "balls of moss", 70.0, [89, 134, 63], [];
    /// A small open house for tea.
    TeaHouse = 763, "tea house", 2600.0, [179, 155, 124], [((0.04, 0.02, 0.31), (2.92, 2.66, 0.61), [179, 155, 124]), ((0.00, 0.00, 1.22), (2.50, 2.11, 1.22), [215, 204, 182]), ((0.00, 0.00, 2.14), (3.97, 3.97, 0.61), [120, 117, 111]), ((0.00, 0.00, 2.75), (2.83, 2.83, 0.61), [75, 77, 82])];
    /// A round stone table with drum stools.
    SeatByAStoneTable = 764, "seat by a stone table", 310.0, [192, 188, 177], [((0.00, 0.00, 0.19), (2.06, 2.06, 0.38), [192, 188, 177]), ((0.00, 0.00, 0.57), (1.04, 1.04, 0.38), [192, 188, 177])];
    /// A young willow with boughs to the ground.
    CurtainOfWillow = 765, "curtain of willow", 1300.0, [124, 162, 80], [((-0.06, 0.28, 0.34), (2.50, 2.16, 0.67), [124, 162, 80]), ((-0.15, -0.03, 1.34), (3.15, 2.87, 1.34), [124, 162, 80]), ((-0.09, -0.20, 2.35), (2.58, 2.57, 0.67), [124, 162, 80]), ((-0.02, -0.07, 3.02), (2.00, 1.80, 0.67), [124, 162, 80])];
    /// A bed of gravel with cactus of three kinds.
    BedOfCactusAndGravel = 766, "bed of cactus and gravel", 900.0, [105, 149, 111], [((0.02, 0.01, 0.24), (1.96, 1.27, 0.49), [194, 179, 141]), ((-0.32, -0.19, 0.73), (1.22, 0.32, 0.49), [105, 149, 111]), ((-0.27, -0.48, 1.22), (0.32, 0.22, 0.49), [105, 149, 111])];
    /// A boulder with soft grasses round it.
    BoulderAndGrasses = 767, "boulder and grasses", 1500.0, [179, 170, 155], [((0.07, 0.04, 0.24), (1.60, 1.17, 0.47), [179, 170, 155]), ((0.06, 0.08, 0.71), (1.23, 0.98, 0.47), [179, 170, 155])];
    /// A sign on the grass that says to vote.
    SignThatSaysVote = 768, "sign that says vote", 9.0, [63, 108, 179], [];
    /// A sign that is proud of a graduate.
    SignForAGraduate = 769, "sign for a graduate", 5.0, [203, 179, 56], [((0.00, 0.00, 0.56), (0.62, 0.05, 1.13), [207, 196, 157]), ((-0.02, 0.00, 1.41), (0.59, 0.11, 0.56), [172, 133, 122])];
    /// A small sign that says the house has an alarm.
    SignOfAnAlarmFirm = 770, "sign of an alarm firm", 4.0, [188, 48, 48], [];
    /// Roses inside a low white fence.
    RosesInALittleFence = 771, "roses in a little fence", 45.0, [203, 48, 69], [((0.00, 0.00, 0.20), (1.18, 1.15, 0.40), [161, 159, 154]), ((-0.04, 0.00, 0.60), (0.80, 0.70, 0.40), [121, 105, 70])];
    /// Stones that children painted, in a row.
    PaintedStonesInARow = 772, "painted stones in a row", 12.0, [89, 170, 218], [];
    /// A plaster goose in a coat and bonnet.
    GooseInABonnet = 773, "goose in a bonnet", 11.0, [236, 235, 231], [];
    /// Three round planters, one on another.
    PlanterInThreeRounds = 774, "planter in three rounds", 380.0, [162, 134, 108], [((0.00, 0.00, 0.27), (1.24, 1.24, 0.54), [127, 111, 88]), ((0.00, 0.00, 0.81), (0.75, 0.74, 0.54), [122, 116, 85])];
    /// A small pen with a shed and two goats.
    PenWithGoats = 775, "pen with goats", 260.0, [231, 229, 218], [((0.00, 0.00, 0.57), (3.22, 2.43, 1.15), [169, 128, 101])];
    /// A low run with a hut and a tortoise.
    RunForATortoise = 776, "run for a tortoise", 120.0, [173, 149, 118], [((0.00, 0.00, 0.28), (1.90, 1.46, 0.55), [173, 149, 118])];
    /// A tall cage in a garden full of small birds.
    HouseOfBirds = 777, "house of birds", 210.0, [89, 139, 118], [((0.00, 0.00, 0.34), (1.66, 1.66, 0.68), [173, 177, 170]), ((0.00, 0.00, 1.02), (0.94, 0.80, 0.68), [123, 132, 99]), ((0.00, 0.00, 1.70), (1.12, 1.12, 0.68), [89, 139, 118]), ((0.00, 0.00, 2.38), (0.65, 0.65, 0.68), [89, 139, 118])];
    /// A small open stable with a pony.
    StallForAPony = 778, "stall for a pony", 620.0, [188, 124, 89], [((-0.09, 0.00, 0.55), (2.27, 1.79, 1.10), [198, 161, 127]), ((-0.07, 0.00, 1.38), (2.27, 1.83, 0.55), [188, 124, 89]), ((0.00, 0.02, 1.93), (2.37, 2.05, 0.55), [129, 112, 109])];
    /// A run of wire with shelves for cats.
    CatsInARun = 779, "cats in a run", 74.0, [188, 191, 188], [((0.00, 0.00, 0.31), (1.64, 1.04, 0.62), [188, 191, 188]), ((0.00, 0.00, 1.24), (1.63, 1.03, 1.24), [189, 156, 122])];
    /// A pond with a duck house on a raft.
    HutOnADuckPond = 780, "hut on a duck pond", 1500.0, [80, 129, 134], [((0.00, 0.00, 0.24), (2.86, 2.30, 0.49), [133, 148, 144]), ((-0.35, -0.15, 0.73), (1.69, 0.57, 0.49), [181, 128, 112])];
    /// Trays one on another where worms make soil.
    BoxOfWorms = 781, "box of worms", 34.0, [69, 144, 97], [((-0.02, -0.03, 0.44), (0.65, 0.58, 0.88), [69, 144, 97])];
    /// A small cart that a large dog pulls.
    HitchedDogCart = 782, "hitched dog cart", 32.0, [196, 97, 69], [((-0.19, 0.00, 0.21), (0.72, 1.71, 0.41), [196, 97, 69]), ((-0.11, 0.00, 0.62), (0.63, 1.90, 0.41), [196, 97, 69])];
    /// A doughnut as large as a car on a pole.
    GiantDoughnut = 783, "giant doughnut", 1900.0, [225, 124, 162], [((0.00, -0.60, 0.89), (0.23, 0.23, 1.78), [75, 77, 82]), ((0.00, 0.60, 0.89), (0.23, 0.23, 1.78), [75, 77, 82]), ((0.03, 0.00, 2.22), (1.99, 0.97, 0.89), [181, 119, 117]), ((0.04, 0.00, 3.56), (2.98, 1.01, 1.78), [206, 133, 129]), ((0.04, 0.00, 4.89), (2.43, 1.01, 0.89), [206, 130, 127])];
    /// A hot dog as long as a car on two legs.
    GiantHotDog = 784, "giant hot dog", 2100.0, [196, 89, 48], [((0.00, -1.10, 1.03), (0.25, 0.25, 2.06), [75, 77, 82]), ((0.00, 1.10, 1.03), (0.25, 0.25, 2.06), [75, 77, 82]), ((-0.18, 0.00, 2.41), (4.17, 1.17, 0.69), [188, 129, 72]), ((-0.23, 0.00, 3.10), (4.42, 0.90, 0.69), [196, 89, 48])];
    /// An ice cream taller than a door.
    GiantIceCream = 785, "giant ice cream", 760.0, [241, 218, 203], [((0.00, 0.00, 0.31), (0.85, 0.85, 0.62), [122, 99, 82]), ((0.00, 0.00, 0.94), (0.64, 0.64, 0.62), [178, 128, 71]), ((0.00, 0.00, 1.56), (1.06, 1.08, 0.62), [184, 132, 73]), ((0.00, 0.00, 2.19), (1.41, 1.42, 0.62), [221, 183, 152]), ((0.00, 0.00, 2.81), (1.09, 1.09, 0.62), [241, 218, 203]), ((0.00, 0.02, 3.44), (0.70, 0.67, 0.62), [241, 218, 203])];
    /// A sign of a bowling alley with a great pin.
    ArrowAndBowlingPin = 786, "arrow and bowling pin", 1700.0, [188, 48, 48], [((0.00, -0.70, 0.94), (0.20, 0.20, 1.88), [75, 77, 82]), ((0.00, 0.70, 0.94), (0.20, 0.20, 1.88), [75, 77, 82]), ((0.01, -0.03, 2.35), (2.07, 0.33, 0.94), [201, 183, 179]), ((0.00, 0.00, 3.28), (2.80, 0.37, 0.94), [187, 105, 91]), ((0.00, -0.02, 4.22), (2.47, 0.52, 0.94), [192, 161, 156]), ((0.00, -0.93, 5.16), (0.39, 0.34, 0.94), [221, 204, 202])];
    /// A tall sign of an old motel.
    MotelSign = 787, "motel sign", 2800.0, [39, 153, 162], [((0.00, -0.15, 0.58), (1.60, 0.60, 1.17), [170, 169, 165]), ((0.00, -0.07, 1.75), (1.46, 0.20, 1.17), [137, 138, 138]), ((0.00, 0.21, 2.92), (2.01, 0.30, 1.17), [193, 150, 147]), ((0.04, -0.18, 4.08), (2.15, 0.38, 1.17), [145, 144, 145]), ((0.06, -0.36, 5.25), (1.78, 0.33, 1.17), [127, 160, 158]), ((0.07, -0.70, 6.42), (1.10, 0.32, 1.17), [134, 170, 172])];
    /// A diner's sign with a boomerang and a star.
    SpaceAgeDinerSign = 788, "space age diner sign", 1300.0, [237, 137, 48], [((0.01, -0.36, 1.10), (0.20, 0.17, 2.21), [173, 175, 179]), ((0.01, 0.56, 1.10), (0.20, 0.17, 2.21), [173, 175, 179]), ((0.01, 0.10, 2.76), (1.07, 0.24, 1.10), [123, 143, 179]), ((0.01, 0.17, 3.87), (2.46, 0.25, 1.10), [220, 174, 155]), ((0.01, 0.07, 4.97), (2.95, 0.24, 1.10), [224, 172, 147]), ((0.02, 0.11, 6.08), (0.61, 0.60, 1.10), [206, 196, 174])];
    /// A cowboy boot as tall as a room.
    GiantBoot = 789, "giant boot", 2400.0, [162, 108, 63], [((0.03, 0.00, 0.30), (1.45, 2.57, 0.60), [154, 148, 142]), ((-0.01, 0.00, 0.90), (0.80, 2.34, 0.60), [162, 108, 63]), ((-0.59, 0.00, 1.80), (0.82, 0.86, 1.20), [173, 130, 96]), ((-0.59, 0.00, 2.70), (1.19, 1.05, 0.60), [162, 108, 63])];
    /// A sign with a star for a car wash.
    CarWashStarSign = 790, "car wash star sign", 1500.0, [48, 124, 203], [((0.00, 0.00, 1.13), (0.30, 0.30, 2.27), [75, 77, 82]), ((0.00, 0.26, 2.83), (1.96, 0.36, 1.13), [197, 196, 195]), ((0.00, 0.02, 4.53), (2.46, 0.34, 2.27), [92, 133, 193]), ((0.02, 0.00, 6.23), (0.90, 0.27, 1.13), [192, 110, 92])];
    /// A painted surfer as tall as a house.
    GiantSurfer = 791, "giant surfer", 1800.0, [89, 170, 203], [((0.00, 0.05, 0.40), (2.00, 1.39, 0.79), [159, 180, 190]), ((0.00, 0.06, 1.19), (1.11, 2.72, 0.79), [205, 184, 117]), ((-0.04, -0.47, 1.98), (0.14, 0.23, 0.79), [188, 134, 75]), ((0.22, 0.58, 1.98), (0.12, 0.27, 0.79), [188, 134, 75]), ((-0.02, 0.02, 2.78), (1.01, 0.59, 0.79), [190, 118, 67]), ((-0.10, 0.42, 3.57), (1.25, 0.50, 0.79), [191, 110, 63]), ((0.09, -0.41, 4.36), (1.59, 0.33, 0.79), [194, 144, 70])];
    /// A pink star set in dark stone in the pavement.
    StarInThePavement = 792, "star in the pavement", 70.0, [221, 124, 129], [];
    /// A slab with the hands and shoes of a star.
    HandsInCement = 793, "hands in cement", 140.0, [196, 194, 188], [];
    /// A great reel of film in bronze.
    ReelOfFilmInBronze = 794, "reel of film in bronze", 1600.0, [179, 149, 89], [((0.00, -0.41, 0.31), (1.69, 0.90, 0.62), [160, 152, 139]), ((0.00, -0.42, 1.54), (1.81, 0.52, 1.85), [140, 117, 72])];
    /// A gilded figure on a black stone.
    GoldenWinner = 795, "golden winner", 940.0, [218, 184, 97], [((0.00, 0.00, 0.33), (0.96, 0.97, 0.65), [62, 59, 56]), ((0.00, 0.00, 0.98), (0.68, 0.68, 0.65), [165, 140, 80]), ((0.00, 0.00, 1.96), (0.34, 0.34, 1.31), [218, 184, 97]), ((0.00, 0.00, 2.94), (0.98, 0.31, 0.65), [218, 184, 97]), ((0.00, 0.00, 3.59), (0.32, 0.05, 0.65), [218, 184, 97])];
    /// A small round box where film tickets are sold.
    BoxForTickets = 796, "box for tickets", 680.0, [191, 56, 56], [((0.00, 0.00, 0.35), (1.48, 1.48, 0.70), [191, 56, 56]), ((0.01, 0.00, 1.05), (1.42, 1.44, 0.70), [189, 147, 139]), ((0.00, 0.00, 1.75), (1.39, 1.39, 0.70), [188, 193, 185]), ((0.01, 0.00, 2.45), (1.71, 1.73, 0.70), [194, 112, 109])];
    /// Three lit frames with bills of films.
    BillsOfComingFilms = 797, "bills of coming films", 310.0, [89, 89, 97], [((0.00, 0.00, 0.29), (3.20, 0.16, 0.57), [89, 89, 97]), ((0.00, 0.00, 1.44), (2.84, 0.14, 1.72), [154, 129, 118])];
    /// A great lamp on a cart that sweeps the sky.
    LampThatSweepsTheSky = 798, "lamp that sweeps the sky", 780.0, [149, 153, 158], [((-0.44, 0.00, 0.32), (1.86, 2.17, 0.64), [113, 115, 119]), ((-0.52, 0.00, 0.96), (1.52, 1.97, 0.64), [149, 153, 158]), ((-0.31, 0.00, 1.60), (1.53, 1.35, 0.64), [149, 153, 158]), ((-0.40, 0.00, 2.24), (1.21, 0.97, 0.64), [196, 188, 170])];
    /// A yellow sign that shows a film crew the way.
    SignForAFilmCrew = 799, "sign for a film crew", 14.0, [243, 218, 48], [((0.01, 0.00, 0.25), (0.37, 0.40, 0.50), [187, 169, 143]), ((-0.01, 0.03, 1.26), (0.57, 0.05, 0.50), [226, 204, 80])];
    /// A water tower over a film studio.
    TowerOfWaterForAStudio = 800, "tower of water for a studio", 21000.0, [206, 188, 153], [((0.00, 0.00, 1.47), (2.97, 3.01, 2.94), [173, 175, 179]), ((0.00, 0.00, 3.68), (1.79, 1.67, 1.47), [173, 175, 179]), ((0.00, 0.00, 5.15), (2.29, 2.29, 1.47), [206, 188, 153]), ((0.00, 0.00, 7.35), (2.95, 2.97, 2.94), [206, 188, 153])];
    /// Three canvas chairs for a crew.
    RowOfCanvasChairs = 801, "row of canvas chairs", 17.0, [69, 75, 124], [((-0.01, 0.00, 0.31), (1.31, 0.40, 0.62), [191, 158, 115]), ((-0.04, 0.01, 0.94), (2.23, 0.59, 0.62), [129, 115, 125])];
    /// A painted gate with curved roofs and dragons.
    GateOfDragons = 802, "gate of dragons", 8800.0, [188, 56, 48], [((0.00, -2.05, 0.42), (1.60, 0.60, 0.85), [188, 181, 176]), ((0.00, 2.05, 0.42), (1.60, 0.60, 0.85), [188, 181, 176]), ((0.00, -2.05, 1.70), (1.44, 0.35, 1.70), [188, 56, 48]), ((0.00, 2.05, 1.70), (1.44, 0.35, 1.70), [188, 56, 48]), ((0.00, -0.01, 3.39), (5.54, 1.75, 1.70), [105, 117, 130]), ((0.00, 0.01, 4.67), (3.59, 1.54, 0.85), [119, 145, 75])];
    /// Red lanterns on lines from a pole.
    PoleOfRedLanterns = 803, "pole of red lanterns", 90.0, [203, 48, 39], [((0.00, 0.00, 0.34), (0.41, 0.41, 0.69), [159, 158, 155]), ((0.00, 0.00, 1.37), (0.11, 0.11, 1.37), [75, 77, 82]), ((0.00, -0.01, 2.40), (0.14, 1.40, 0.69), [178, 114, 72]), ((0.00, 0.00, 3.09), (2.26, 2.17, 0.69), [197, 102, 62]), ((0.00, 0.00, 3.78), (1.01, 0.07, 0.69), [133, 120, 98])];
    /// A noodle stand with a cloth over its counter.
    ShopFrontWithCurtains = 804, "shop front with curtains", 340.0, [63, 85, 149], [((0.22, 0.00, 0.31), (2.20, 1.57, 0.62), [163, 122, 89]), ((0.04, 0.00, 0.94), (2.23, 1.21, 0.62), [181, 154, 123]), ((0.78, 0.00, 1.56), (2.60, 0.44, 0.62), [134, 95, 124]), ((-0.29, 0.00, 1.56), (1.59, 0.29, 0.62), [157, 139, 120]), ((0.06, -0.03, 2.19), (2.59, 1.73, 0.62), [99, 99, 108])];
    /// An old mission bell on a bent iron post.
    BellOnABentPost = 805, "bell on a bent post", 130.0, [111, 115, 105], [((0.00, -0.28, 0.30), (0.52, 0.52, 0.59), [176, 175, 169]), ((0.00, -0.28, 1.18), (0.09, 0.09, 1.18), [111, 115, 105]), ((0.02, -0.14, 2.07), (0.72, 0.12, 0.59), [111, 115, 105]), ((0.00, 0.06, 2.96), (0.89, 0.38, 1.18), [111, 115, 105])];
    /// A piece of wall painted with birds and suns.
    WallOfPaintedBirds = 806, "wall of painted birds", 3900.0, [89, 170, 188], [((-0.01, 0.02, 1.22), (3.29, 0.23, 2.44), [138, 168, 159])];
    /// A stall hung with paper stars and animals.
    StallOfPaperStars = 807, "stall of paper stars", 120.0, [225, 89, 160], [((-0.20, 0.00, 0.61), (2.40, 1.07, 1.23), [204, 137, 134]), ((0.52, 0.00, 1.53), (2.39, 0.38, 0.61), [209, 206, 195]), ((-0.75, 0.00, 1.53), (1.77, 0.05, 0.61), [191, 158, 115]), ((-0.05, 0.01, 2.14), (2.48, 1.41, 0.61), [228, 180, 198])];
    /// A stone lion that guards a door, on a drum.
    LionOnADrum = 808, "lion on a drum", 890.0, [188, 184, 177], [((-0.03, 0.00, 0.28), (0.80, 1.00, 0.56), [188, 184, 177]), ((-0.03, 0.00, 1.12), (0.50, 0.87, 1.12), [188, 184, 177])];
    /// A green stand with papers in many tongues.
    NewsstandOfTheWorld = 809, "newsstand of the world", 640.0, [63, 137, 108], [((0.09, 0.00, 0.33), (2.98, 1.28, 0.66), [156, 161, 136]), ((-0.17, 0.00, 0.99), (3.00, 0.77, 0.66), [145, 153, 126]), ((-0.17, 0.00, 1.66), (3.00, 0.77, 0.66), [63, 137, 108]), ((0.18, 0.00, 2.32), (3.00, 1.45, 0.66), [63, 137, 108])];
    /// A round picture of a sun in small stones.
    PavingWithASun = 810, "paving with a sun", 1200.0, [218, 173, 89], [];
    /// A buffer where the track ends.
    EndOfTheLine = 811, "end of the line", 2600.0, [196, 56, 48], [((-0.20, 0.02, 0.33), (1.94, 2.94, 0.66), [155, 140, 128]), ((0.04, 0.06, 0.99), (2.02, 0.80, 0.66), [192, 105, 102])];
    /// A signal with a red and a green lamp over a track.
    SignalOfARailway = 812, "signal of a railway", 480.0, [75, 77, 82], [((0.00, 0.26, 0.84), (0.94, 0.42, 1.67), [178, 179, 179]), ((-0.07, 0.00, 2.09), (0.42, 0.29, 0.84), [183, 184, 187]), ((-0.06, 0.00, 2.93), (0.13, 0.28, 0.84), [179, 180, 183]), ((-0.17, 0.00, 3.77), (0.69, 0.95, 0.84), [109, 112, 115]), ((0.16, 0.00, 4.60), (0.57, 0.41, 0.84), [119, 106, 107])];
    /// A lever that moves the rails of a switch.
    LeverOfASwitch = 813, "lever of a switch", 190.0, [225, 188, 48], [((0.00, 0.14, 0.27), (1.45, 0.26, 0.55), [133, 117, 99]), ((0.00, 0.51, 0.82), (0.28, 0.05, 0.55), [192, 162, 62]), ((0.00, 0.20, 1.37), (0.35, 0.05, 0.55), [139, 106, 72])];
    /// A small cart on rails that two people pump.
    CartWithAPumpHandle = 814, "cart with a pump handle", 520.0, [89, 144, 124], [((-0.01, 0.07, 0.29), (2.13, 2.60, 0.59), [143, 128, 113]), ((-0.02, 0.00, 0.88), (1.48, 1.83, 0.59), [89, 144, 124]), ((0.00, 0.00, 1.47), (0.45, 1.69, 0.59), [89, 144, 124])];
    /// Old sleepers stacked crosswise.
    SleepersInAStack = 815, "sleepers in a stack", 2200.0, [111, 89, 69], [((-0.02, 0.00, 0.47), (2.15, 2.11, 0.95), [111, 89, 69])];
    /// Rusty rails stacked on beams.
    RailsInAStack = 816, "rails in a stack", 4300.0, [162, 115, 80], [((-0.12, 0.00, 0.33), (1.20, 4.37, 0.66), [162, 115, 80])];
    /// Spare wheels of wagons on a piece of track.
    WheelsOfAWagon = 817, "wheels of a wagon", 3100.0, [149, 111, 85], [((-0.02, 0.07, 0.31), (2.13, 3.12, 0.61), [149, 111, 85]), ((0.00, -0.60, 0.92), (0.40, 2.83, 0.61), [149, 111, 85]), ((0.00, 0.40, 0.92), (0.80, 2.80, 0.61), [149, 111, 85])];
    /// A railway wagon for goods, left on a siding.
    WagonForGoods = 818, "wagon for goods", 24000.0, [173, 93, 63], [((-0.02, 0.00, 0.32), (2.04, 8.51, 0.64), [138, 126, 113]), ((-0.05, 0.00, 0.97), (2.45, 7.64, 0.64), [133, 76, 58]), ((0.00, 0.00, 2.26), (2.82, 8.20, 1.93), [173, 93, 63]), ((-0.04, 0.00, 3.55), (2.77, 7.73, 0.65), [173, 93, 63])];
    /// A small hut by the track with a stove pipe.
    HutOfASignalman = 819, "hut of a signalman", 2900.0, [203, 184, 149], [((0.09, 0.00, 0.33), (1.99, 2.18, 0.66), [203, 184, 149]), ((0.02, 0.00, 0.98), (1.80, 1.84, 0.66), [203, 184, 149]), ((0.02, 0.00, 1.64), (1.80, 1.85, 0.66), [179, 194, 188]), ((0.00, 0.00, 2.30), (2.34, 2.34, 0.66), [163, 158, 145]), ((0.00, 0.05, 2.95), (0.63, 0.58, 0.66), [95, 99, 105])];
    /// A great round tank with stairs round it.
    RoundTankWithStairs = 820, "round tank with stairs", 88000.0, [231, 231, 226], [((-0.26, -0.07, 0.37), (6.01, 6.41, 0.74), [231, 231, 226]), ((-0.23, -0.07, 1.11), (6.30, 6.77, 0.74), [231, 231, 226]), ((-0.35, -0.07, 1.85), (6.31, 6.54, 0.74), [231, 231, 226]), ((-0.44, -0.07, 2.97), (6.30, 6.34, 1.48), [231, 231, 226]), ((-0.46, -0.05, 4.08), (5.51, 5.46, 0.74), [231, 231, 226])];
    /// Two tall silos with a ladder and a bridge.
    TwoTallSilos = 821, "two tall silos", 46000.0, [221, 222, 223], [((0.14, 0.00, 0.68), (4.11, 2.10, 1.35), [122, 114, 101]), ((-0.08, 0.00, 4.06), (4.35, 2.11, 5.41), [221, 222, 223]), ((-0.10, 0.00, 7.44), (4.34, 2.07, 1.35), [221, 222, 223])];
    /// Pipes of many colours on a tall rack.
    RackOfPipes = 822, "rack of pipes", 3800.0, [196, 197, 200], [((0.00, 0.00, 0.93), (2.04, 4.14, 1.87), [123, 126, 131]), ((0.00, 0.01, 2.18), (1.78, 4.72, 0.62), [171, 161, 141]), ((0.00, 0.00, 2.80), (2.03, 4.86, 0.62), [88, 130, 104]), ((0.00, -0.02, 3.42), (1.54, 4.86, 0.62), [196, 197, 200])];
    /// A tall round chimney of brick.
    ChimneyOfBrick = 823, "chimney of brick", 31000.0, [162, 97, 75], [((0.00, 0.00, 0.72), (1.90, 1.90, 1.43), [162, 97, 75]), ((0.04, 0.00, 3.58), (1.47, 1.55, 4.30), [162, 97, 75]), ((0.00, 0.00, 6.45), (1.13, 1.14, 1.43), [177, 146, 137]), ((0.05, 0.00, 7.88), (1.07, 1.16, 1.43), [162, 97, 75])];
    /// A belt that pours gravel on a heap.
    BeltAndHeap = 824, "belt and heap", 12000.0, [200, 188, 162], [((-0.08, 0.00, 0.33), (3.15, 6.33, 0.67), [200, 188, 162]), ((0.38, 0.00, 1.00), (1.84, 5.96, 0.67), [179, 159, 115]), ((-0.22, 0.00, 1.67), (0.78, 3.17, 0.67), [154, 136, 92]), ((-0.65, 0.00, 2.34), (0.78, 1.42, 0.67), [147, 127, 79])];
    /// Rusty scrap in a great heap.
    HeapOfScrap = 825, "heap of scrap", 7600.0, [158, 115, 85], [((-0.11, 0.10, 0.29), (3.67, 3.65, 0.59), [158, 115, 85]), ((-0.05, 0.05, 0.88), (3.55, 3.48, 0.59), [158, 115, 85]), ((-0.24, 0.16, 1.47), (2.54, 2.40, 0.59), [158, 115, 85]), ((-0.08, -0.03, 2.06), (1.21, 1.25, 0.59), [158, 115, 85])];
    /// Old cars pressed flat and stacked.
    CarsPressedFlat = 826, "cars pressed flat", 4400.0, [179, 63, 56], [((0.03, -0.03, 0.29), (1.78, 3.83, 0.58), [150, 79, 105]), ((-0.06, -0.03, 0.87), (1.75, 3.90, 0.58), [137, 150, 175]), ((0.06, 0.05, 1.44), (1.71, 3.71, 0.58), [118, 146, 123])];
    /// Heavy rolls of sheet steel on beams.
    RollsOfSteel = 827, "rolls of steel", 27000.0, [188, 191, 196], [((-0.09, 0.00, 0.56), (1.20, 3.17, 1.12), [184, 172, 152]), ((-0.05, 0.00, 1.41), (1.20, 2.70, 0.56), [188, 191, 196]), ((0.52, 0.00, 1.97), (1.20, 1.09, 0.56), [188, 191, 196])];
    /// Two white tanks in cages on pallets.
    CubesOfLiquid = 828, "cubes of liquid", 2100.0, [221, 226, 229], [((0.00, 0.00, 0.30), (2.25, 1.03, 0.60), [189, 181, 173]), ((0.00, 0.00, 0.90), (2.25, 1.03, 0.60), [199, 204, 207])];
    /// Three sea containers, one on another.
    TowerOfContainers = 829, "tower of containers", 9800.0, [69, 124, 173], [((0.03, 0.00, 1.29), (2.45, 6.00, 2.59), [69, 124, 173]), ((0.03, 0.06, 3.88), (2.45, 5.99, 2.59), [191, 103, 40]), ((0.01, 0.00, 6.47), (2.45, 6.02, 2.59), [64, 145, 88])];
    /// A sea container on a trailer without its truck.
    ContainerOnWheels = 830, "container on wheels", 8900.0, [188, 89, 56], [((-0.70, -0.69, 0.31), (0.93, 5.20, 0.62), [102, 103, 106]), ((-0.70, 0.69, 0.31), (0.93, 5.21, 0.62), [102, 103, 106]), ((-0.34, 0.00, 0.94), (2.00, 5.88, 0.62), [140, 86, 77]), ((-0.21, 0.00, 2.49), (2.45, 6.04, 2.49), [188, 89, 56])];
    /// A heavy truck with an arm for containers.
    TruckThatLiftsContainers = 831, "truck that lifts containers", 62000.0, [234, 173, 48], [((1.17, -1.25, 0.41), (0.71, 1.38, 0.82), [141, 141, 140]), ((-2.62, -1.15, 0.41), (0.51, 1.11, 0.82), [145, 145, 144]), ((1.17, 1.25, 0.41), (0.71, 1.38, 0.82), [141, 141, 140]), ((-2.62, 1.15, 0.41), (0.51, 1.11, 0.82), [145, 145, 144]), ((-0.82, 0.00, 1.23), (2.84, 5.20, 0.82), [208, 161, 83]), ((-1.00, 0.00, 2.04), (2.20, 4.94, 0.82), [234, 173, 48]), ((-1.38, 0.00, 2.86), (1.64, 3.67, 0.82), [195, 153, 86]), ((0.95, 0.00, 3.68), (5.60, 4.47, 0.82), [234, 173, 48]), ((1.49, 0.00, 4.50), (1.64, 1.88, 0.82), [214, 170, 105])];
    /// A tall funnel that fills trucks with grain.
    HopperForGrain = 832, "hopper for grain", 9200.0, [124, 162, 149], [((-0.09, 0.00, 0.46), (2.76, 2.94, 0.93), [177, 169, 136]), ((1.30, -1.30, 1.39), (0.20, 0.20, 0.93), [124, 162, 149]), ((-1.30, -1.30, 1.39), (0.20, 0.20, 0.93), [124, 162, 149]), ((1.30, 1.30, 1.39), (0.20, 0.20, 0.93), [124, 162, 149]), ((-1.38, 0.70, 1.39), (0.70, 0.16, 0.93), [124, 162, 149]), ((-0.09, 0.00, 2.31), (2.75, 2.93, 0.93), [124, 162, 149]), ((-0.03, 0.00, 3.70), (2.60, 2.74, 1.85), [124, 162, 149]), ((-0.01, 0.01, 5.09), (2.98, 2.98, 0.93), [124, 162, 149])];
    /// Planks in bundles with straps.
    BundlesOfPlanks = 833, "bundles of planks", 5400.0, [206, 173, 129], [((-0.09, 0.00, 0.81), (2.19, 3.42, 1.62), [206, 173, 129])];
    /// The steel frame that cranes lift containers with.
    SpreaderInItsStand = 834, "spreader in its stand", 7200.0, [237, 188, 39], [((2.60, -1.10, 0.27), (0.20, 0.20, 0.55), [75, 77, 82]), ((-2.60, -1.10, 0.27), (0.20, 0.20, 0.55), [75, 77, 82]), ((2.60, 1.10, 0.27), (0.20, 0.20, 0.55), [75, 77, 82]), ((-2.60, 1.10, 0.27), (0.20, 0.20, 0.55), [75, 77, 82]), ((0.00, 0.02, 0.82), (2.36, 5.80, 0.55), [237, 188, 39]), ((-0.04, 0.00, 1.37), (1.30, 5.45, 0.55), [237, 188, 39]), ((0.00, 0.01, 1.92), (0.82, 0.95, 0.55), [143, 144, 148])];
    /// Ropes of ships as thick as arms, in coils.
    RopesAsThickAsArms = 835, "ropes as thick as arms", 420.0, [203, 188, 149], [];
    /// A tall mast with a ring of lamps.
    LampMastOfAPort = 836, "lamp mast of a port", 2900.0, [203, 205, 208], [((0.00, 0.00, 0.81), (1.11, 1.11, 1.61), [185, 184, 182]), ((0.00, 0.00, 4.83), (0.41, 0.41, 6.44), [203, 205, 208]), ((0.00, 0.00, 8.85), (2.01, 2.01, 1.61), [175, 170, 162])];
    /// A hut of a container with a window and a stair.
    MooringHandsHut = 837, "mooring hands hut", 2300.0, [225, 227, 231], [((-0.13, 0.01, 0.30), (3.99, 2.68, 0.61), [225, 227, 231]), ((-0.29, 0.00, 1.52), (4.20, 2.41, 1.83), [225, 227, 231]), ((-0.32, 0.03, 2.74), (3.72, 2.30, 0.61), [225, 227, 231])];
    /// A pump on a trailer that pushes concrete up.
    PumpForConcrete = 838, "pump for concrete", 2700.0, [231, 89, 48], [((0.72, -0.07, 0.24), (2.36, 2.47, 0.48), [135, 136, 140]), ((0.36, -0.44, 0.72), (1.30, 3.18, 0.48), [167, 85, 73]), ((0.53, -0.44, 1.20), (1.32, 3.23, 0.48), [208, 102, 80])];
    /// Yellow boards held up to pour a wall.
    ShuttersForConcrete = 839, "shutters for concrete", 3600.0, [225, 188, 69], [((0.11, 0.01, 0.34), (2.83, 1.47, 0.68), [202, 179, 124]), ((0.55, 0.01, 1.35), (2.83, 0.61, 1.35), [204, 179, 123]), ((0.58, 0.01, 2.36), (2.77, 0.40, 0.67), [225, 188, 69])];
    /// A tall cage of steel bars for a pillar.
    CageOfSteelBars = 840, "cage of steel bars", 480.0, [162, 118, 85], [((0.00, 0.00, 0.34), (0.98, 0.98, 0.69), [180, 165, 153]), ((0.00, 0.00, 2.06), (0.23, 0.23, 2.74), [162, 118, 85])];
    /// A wall of bricks that is half built, with a line.
    WallHalfBuilt = 841, "wall half built", 740.0, [166, 101, 80], [((-0.08, -0.05, 0.28), (2.34, 0.68, 0.55), [172, 136, 123]), ((-0.35, 0.00, 0.83), (2.85, 0.12, 0.55), [166, 101, 80])];
    /// Steel walls that keep a trench open.
    BoxThatHoldsATrench = 842, "box that holds a trench", 1900.0, [89, 149, 118], [((-0.02, 0.00, 0.32), (2.75, 2.91, 0.65), [101, 118, 86]), ((-0.03, -0.62, 0.97), (0.13, 2.82, 0.65), [89, 149, 118]), ((-0.03, 0.54, 0.97), (0.28, 2.82, 0.65), [89, 149, 118]), ((-0.05, -0.54, 1.62), (0.29, 2.87, 0.65), [89, 149, 118]), ((-0.03, 0.34, 1.62), (0.69, 2.82, 0.65), [89, 149, 118]), ((-0.08, 0.00, 2.27), (1.30, 2.82, 0.65), [136, 157, 107])];
    /// An instrument on three legs that measures land.
    GlassThatMeasures = 843, "glass that measures", 9.0, [243, 206, 63], [((-0.03, 0.05, 0.28), (0.49, 0.28, 0.57), [240, 208, 122]), ((-0.03, 0.12, 0.85), (0.51, 0.24, 0.57), [205, 170, 69]), ((-0.11, -0.13, 1.42), (0.22, 0.20, 0.57), [201, 171, 63]), ((0.18, 0.57, 1.42), (0.05, 0.05, 0.57), [223, 199, 196])];
    /// A welding set with two bottles on a cart.
    WelderAndBottles = 844, "welder and bottles", 130.0, [63, 108, 170], [((-0.14, -0.21, 0.23), (0.75, 0.63, 0.47), [105, 86, 98]), ((-0.13, -0.20, 0.70), (0.67, 0.76, 0.47), [151, 78, 110]), ((-0.28, -0.25, 1.17), (0.46, 0.50, 0.47), [121, 103, 141])];
    /// New doors and windows that lean on a frame.
    DoorsAndWindowsWaiting = 845, "doors and windows waiting", 210.0, [237, 236, 231], [((-0.02, 0.00, 0.34), (2.16, 0.66, 0.69), [213, 202, 191]), ((-0.04, 0.06, 1.03), (1.97, 0.52, 0.69), [214, 205, 195]), ((-0.15, -0.02, 1.72), (1.87, 0.49, 0.69), [204, 179, 154])];
    /// Planks over a ditch with rails on both sides.
    BridgeOfPlanks = 846, "bridge of planks", 160.0, [188, 155, 115], [((0.00, 0.01, 0.30), (1.75, 2.58, 0.60), [136, 110, 81]), ((-0.03, -0.63, 0.90), (0.07, 2.43, 0.60), [188, 155, 115]), ((-0.03, 0.63, 0.90), (0.07, 2.43, 0.60), [188, 155, 115])];
    /// Young trees in pots, in two rows.
    PottedTreesInRows = 847, "potted trees in rows", 290.0, [124, 179, 124], [((0.00, 0.06, 0.29), (1.56, 2.66, 0.59), [48, 46, 48]), ((-0.03, -0.53, 1.18), (0.28, 2.53, 1.18), [95, 122, 80]), ((-0.03, 0.57, 1.18), (0.28, 2.53, 1.18), [101, 130, 89])];
    /// A long tunnel of clear film over young plants.
    TunnelOfFilm = 848, "tunnel of film", 340.0, [241, 243, 243], [((-0.02, 0.00, 0.26), (2.98, 5.17, 0.53), [136, 141, 132]), ((0.03, -1.42, 0.80), (0.10, 5.36, 0.53), [241, 243, 243]), ((0.03, 1.42, 0.80), (0.10, 5.36, 0.53), [241, 243, 243]), ((-0.27, -1.24, 1.33), (0.24, 4.74, 0.53), [241, 243, 243]), ((-0.27, 1.24, 1.33), (0.26, 4.74, 0.53), [241, 243, 243]), ((-0.23, 0.00, 1.86), (2.11, 4.68, 0.53), [241, 243, 243])];
    /// A roof of dark cloth over rows of plants.
    HouseOfShadeCloth = 849, "house of shade cloth", 420.0, [97, 105, 101], [((-0.02, 0.02, 0.31), (3.19, 3.18, 0.61), [155, 132, 89]), ((0.00, 0.00, 1.22), (3.88, 3.88, 1.22), [188, 156, 113]), ((-0.03, 0.00, 2.13), (3.72, 3.81, 0.61), [97, 105, 101])];
    /// Long tables of trays with seedlings.
    TablesOfSeedlings = 850, "tables of seedlings", 190.0, [124, 196, 124], [((0.01, 0.01, 0.70), (2.40, 2.62, 0.47), [138, 145, 136])];
    /// Wooden crates full of oranges under a ladder.
    CratesOfOranges = 851, "crates of oranges", 78.0, [249, 188, 63], [((-0.24, -0.10, 0.34), (1.30, 1.04, 0.67), [198, 160, 106]), ((0.20, -0.33, 1.01), (0.48, 0.42, 0.67), [215, 169, 97]), ((0.39, -0.10, 1.68), (0.31, 0.08, 0.67), [191, 158, 115])];
    /// A great reel of hose that waters fields.
    ReelOfWaterHose = 852, "reel of water hose", 1400.0, [63, 160, 124], [((-0.25, 0.00, 0.32), (1.84, 3.63, 0.65), [116, 104, 67]), ((0.09, 0.00, 0.97), (1.53, 1.71, 0.65), [59, 87, 72]), ((0.14, 0.00, 1.62), (0.89, 1.97, 0.65), [56, 106, 84]), ((0.16, 0.00, 2.26), (0.90, 1.51, 0.65), [47, 109, 86])];
    /// Three bays of blocks with bark, sand and stone.
    BaysOfMulch = 853, "bays of mulch", 18000.0, [162, 124, 89], [((-0.26, 0.01, 0.65), (5.35, 2.53, 1.30), [183, 174, 163])];
    /// A tall cart with shelves of flowers.
    CartWithPlants = 854, "cart with plants", 120.0, [89, 170, 134], [((0.00, 0.00, 0.96), (1.23, 0.63, 1.93), [116, 143, 107])];
    /// A wide round swing of net for lying in.
    BasketSwing = 855, "basket swing", 260.0, [89, 160, 211], [((0.00, 0.00, 0.31), (3.51, 1.73, 0.62), [141, 100, 129]), ((0.46, 0.00, 0.93), (3.40, 0.34, 0.62), [89, 160, 211]), ((-0.46, 0.00, 0.93), (3.40, 0.34, 0.62), [89, 160, 211]), ((0.36, -1.59, 1.55), (0.09, 0.09, 0.62), [89, 160, 211]), ((-0.36, -1.59, 1.55), (0.09, 0.09, 0.62), [89, 160, 211]), ((0.36, 1.59, 1.55), (0.09, 0.09, 0.62), [89, 160, 211]), ((-0.36, 1.59, 1.55), (0.09, 0.09, 0.62), [89, 160, 211]), ((0.00, 0.00, 2.17), (3.13, 0.31, 0.62), [89, 160, 211])];
    /// A wooden ship to climb, with a mast and a slide.
    ShipToClimb = 856, "ship to climb", 1700.0, [188, 144, 97], [((-0.06, -0.22, 0.31), (4.32, 1.52, 0.62), [188, 144, 97]), ((-0.06, 0.24, 0.93), (3.61, 1.52, 0.62), [188, 144, 97]), ((-0.06, 0.64, 1.54), (3.81, 1.52, 0.62), [188, 144, 97]), ((0.07, 0.58, 2.16), (1.78, 0.34, 0.62), [230, 226, 217]), ((-0.02, 0.62, 2.78), (1.58, 0.14, 0.62), [229, 227, 222]), ((-0.06, 0.64, 3.39), (1.24, 0.23, 0.62), [208, 181, 164])];
    /// Coloured pipes that sound when they are struck.
    PipesThatSing = 857, "pipes that sing", 140.0, [225, 160, 225], [((0.00, -0.80, 0.32), (0.50, 0.11, 0.63), [206, 159, 175]), ((0.03, 1.05, 0.32), (0.15, 0.11, 0.63), [191, 149, 108]), ((0.00, 0.00, 1.27), (2.08, 0.12, 1.27), [184, 163, 133])];
    /// Two horns that carry a whisper across a lawn.
    TubeToTalkThrough = 858, "tube to talk through", 190.0, [249, 225, 89], [((0.00, 0.03, 0.33), (2.53, 0.25, 0.65), [204, 195, 166]), ((0.21, -1.20, 0.98), (0.25, 0.41, 0.65), [249, 225, 89]), ((0.21, 1.20, 0.98), (0.25, 0.41, 0.65), [153, 176, 89])];
    /// A hand pump with a run of water to play in.
    PumpAndWaterRun = 859, "pump and water run", 230.0, [149, 188, 179], [((0.00, -0.13, 0.28), (3.34, 0.83, 0.56), [172, 155, 144]), ((-0.10, 1.23, 0.84), (0.87, 0.24, 0.56), [170, 165, 149])];
    /// A stone tortoise as large as a table.
    TortoiseToClimb = 860, "tortoise to climb", 1300.0, [160, 188, 149], [((0.01, 0.00, 0.18), (1.25, 1.29, 0.36), [160, 188, 149]), ((0.17, 0.01, 0.54), (1.06, 1.38, 0.36), [160, 188, 149])];
    /// Spring mushrooms to hop across.
    MushroomsToHopOn = 861, "mushrooms to hop on", 150.0, [231, 89, 80], [((-0.12, 0.00, 0.18), (2.54, 0.65, 0.37), [236, 187, 169]), ((-0.03, 0.00, 0.55), (2.23, 0.72, 0.37), [232, 172, 113])];
    /// A rocket of bars to climb up inside.
    RocketToClimb = 862, "rocket to climb", 820.0, [225, 226, 229], [((0.00, 0.00, 0.38), (2.53, 2.53, 0.75), [200, 105, 102]), ((0.00, 0.00, 1.13), (1.20, 1.17, 0.75), [170, 149, 173]), ((0.00, 0.00, 1.88), (1.77, 1.77, 0.75), [207, 175, 115]), ((0.00, 0.00, 2.63), (1.55, 1.54, 0.75), [182, 154, 172]), ((0.00, 0.00, 3.38), (0.62, 0.62, 0.75), [170, 149, 173]), ((0.00, 0.00, 4.13), (0.29, 0.29, 0.75), [206, 146, 146])];
    /// Three bright sails that shade a play yard.
    SailsOverTheSand = 863, "sails over the sand", 640.0, [249, 203, 108], [((1.50, 0.00, 0.99), (3.93, 0.13, 1.98), [173, 175, 179]), ((-1.70, 0.00, 0.99), (3.92, 0.53, 1.98), [173, 175, 179]), ((-0.07, 0.00, 2.31), (3.74, 3.05, 0.66), [199, 157, 132]), ((-0.15, 0.00, 2.97), (3.62, 3.25, 0.66), [222, 179, 122])];
    /// A tower with a bell to ring with a mallet.
    RingTheBellTower = 864, "ring the bell tower", 320.0, [231, 89, 80], [((0.00, 0.05, 0.45), (1.38, 0.90, 0.89), [231, 89, 80]), ((-0.19, 0.01, 2.68), (0.74, 0.17, 3.57), [230, 160, 137]), ((-0.10, 0.00, 4.90), (0.79, 0.44, 0.89), [217, 156, 89])];
    /// Great cups that spin on a round floor.
    CupsThatSpin = 865, "cups that spin", 4200.0, [243, 188, 211], [((0.00, 0.00, 0.28), (4.42, 4.42, 0.55), [228, 227, 226]), ((0.13, 0.00, 0.83), (3.91, 3.80, 0.55), [167, 148, 156])];
    /// A small carousel with horses on bars.
    SmallCarousel = 866, "small carousel", 5200.0, [237, 124, 137], [((0.00, 0.00, 0.38), (3.93, 3.93, 0.75), [237, 124, 137]), ((0.01, -0.01, 1.50), (3.15, 3.33, 1.50), [205, 197, 183]), ((0.00, 0.00, 3.00), (4.28, 4.28, 1.50), [237, 124, 137]), ((0.00, 0.00, 4.12), (0.92, 0.92, 0.75), [237, 124, 137])];
    /// A swing boat with seats at both ends.
    BoatThatSwingsHigh = 867, "boat that swings high", 3900.0, [89, 160, 218], [((1.00, 0.13, 0.34), (4.11, 0.70, 0.69), [118, 108, 87]), ((-0.99, 0.13, 0.34), (4.11, 0.72, 0.69), [118, 108, 87]), ((0.00, 0.21, 1.03), (3.24, 1.31, 0.69), [139, 136, 171]), ((0.00, 0.44, 1.72), (3.40, 2.30, 0.69), [170, 142, 153]), ((0.00, 0.79, 2.40), (3.64, 2.35, 0.69), [193, 179, 148]), ((0.88, 0.07, 3.09), (1.16, 0.56, 0.69), [212, 185, 120]), ((-0.88, 0.07, 3.09), (1.16, 0.56, 0.69), [212, 185, 120]), ((0.00, 0.00, 3.77), (0.48, 2.26, 0.69), [221, 188, 96])];
    /// A crooked mirror in a bright frame.
    MirrorThatBendsYou = 868, "mirror that bends you", 85.0, [249, 218, 89], [((0.00, 0.00, 0.32), (1.33, 0.73, 0.63), [230, 207, 134]), ((-0.01, 0.00, 1.27), (1.42, 0.34, 1.27), [222, 209, 159]), ((0.08, 0.00, 2.22), (1.35, 0.15, 0.63), [223, 204, 146])];
    /// A small hut that sells tickets for the fair.
    HutWithStripedRoof = 869, "hut with striped roof", 240.0, [237, 97, 89], [((0.01, 0.00, 0.30), (1.50, 1.31, 0.60), [237, 97, 89]), ((0.11, 0.00, 0.90), (1.60, 1.52, 0.60), [236, 148, 143]), ((0.60, 0.00, 1.50), (0.80, 0.05, 0.60), [234, 234, 231]), ((-0.60, 0.00, 1.50), (1.50, 0.10, 0.60), [237, 138, 133]), ((0.00, 0.00, 2.10), (2.35, 2.16, 0.60), [236, 179, 173]), ((0.00, 0.00, 2.70), (1.59, 1.51, 0.60), [236, 182, 179]), ((0.00, 0.00, 3.00), (0.06, 0.06, 1.2), IRON)];
    /// A round trough of yellow ducks to hook.
    DucksToHook = 870, "ducks to hook", 460.0, [89, 188, 218], [((0.00, 0.00, 0.60), (2.31, 2.31, 1.20), [89, 188, 218]), ((0.00, 0.00, 1.50), (0.98, 0.98, 0.60), [204, 176, 173]), ((0.00, 0.00, 2.70), (2.16, 2.16, 0.60), [196, 48, 39])];
    /// A tower with a slide that winds round it.
    SlideRoundATower = 871, "slide round a tower", 2700.0, [243, 108, 89], [((0.22, -0.10, 0.56), (2.12, 2.25, 1.12), [222, 162, 144]), ((-0.26, 0.31, 1.67), (2.16, 2.15, 1.12), [223, 172, 154]), ((0.23, -0.22, 2.79), (2.04, 1.96, 1.12), [221, 179, 159]), ((-0.25, 0.36, 3.91), (1.84, 1.72, 1.12), [222, 197, 184]), ((-0.03, 0.05, 5.03), (1.60, 1.60, 1.12), [242, 135, 123]), ((-0.03, 0.05, 6.14), (0.51, 0.50, 1.12), [243, 108, 89])];
    /// A round tent with stars and a glass ball.
    TentOfAFortuneTeller = 872, "tent of a fortune teller", 110.0, [160, 97, 188], [((-0.02, 0.00, 1.35), (2.52, 2.46, 2.70), [160, 97, 188]), ((0.00, 0.00, 3.04), (0.97, 0.94, 0.68), [160, 97, 188])];
    /// A mermaid built of sand with shells.
    MermaidOfSand = 873, "mermaid of sand", 700.0, [229, 209, 173], [];
    /// A red beach quad with a board on a rack.
    QuadOfTheLifeguards = 874, "quad of the lifeguards", 290.0, [237, 89, 69], [((0.06, -0.07, 0.35), (1.20, 1.66, 0.70), [168, 111, 95]), ((0.01, 0.04, 1.05), (1.12, 1.81, 0.70), [187, 109, 70]), ((0.01, 0.45, 1.75), (0.45, 0.11, 0.70), [231, 191, 48])];
    /// The boards and the sign of a surf school.
    BoardsAndAChalkSign = 875, "boards and a chalk sign", 74.0, [108, 196, 218], [((0.01, 0.00, 0.29), (2.26, 1.27, 0.58), [166, 151, 132]), ((-0.06, 0.06, 0.87), (2.46, 1.20, 0.58), [175, 158, 136]), ((-0.42, 0.00, 1.74), (2.21, 0.15, 1.16), [171, 163, 150])];
    /// A metal detector, a small spade and a find.
    FinderOfLostCoins = 876, "finder of lost coins", 3.0, [89, 89, 97], [((0.08, 0.00, 0.22), (0.49, 0.56, 0.43), [171, 158, 140]), ((-0.36, 0.01, 0.65), (0.06, 0.23, 0.43), [124, 127, 130])];
    /// A hut that someone built of driftwood.
    HutOfDriftwood = 877, "hut of driftwood", 240.0, [203, 191, 173], [((0.03, 0.00, 0.28), (1.97, 2.12, 0.55), [203, 191, 173]), ((0.05, -0.02, 0.83), (1.42, 1.58, 0.55), [203, 191, 173]), ((0.14, 0.02, 1.39), (1.04, 1.18, 0.55), [203, 191, 173]), ((-0.05, 0.00, 1.94), (0.21, 0.18, 0.55), [203, 191, 173])];
    /// A water bike on a trailer for the sand.
    WaterBikeOnItsTrailer = 878, "water bike on its trailer", 430.0, [249, 203, 63], [((-0.27, 0.00, 0.30), (1.32, 2.18, 0.60), [198, 192, 181]), ((-0.27, 0.00, 0.90), (0.76, 1.97, 0.60), [215, 198, 162])];
    /// A curved kite on the sand with its board.
    KiteAndItsBoard = 879, "kite and its board", 9.0, [89, 218, 188], [((0.79, 0.70, 0.24), (1.68, 0.42, 0.48), [207, 111, 39]), ((-0.31, 0.00, 0.24), (3.21, 0.64, 0.48), [89, 218, 188]), ((-0.51, -1.24, 0.71), (0.44, 0.58, 0.48), [170, 231, 212]), ((-0.51, 1.24, 0.71), (0.45, 0.58, 0.48), [144, 228, 204]), ((-0.61, 0.00, 1.19), (1.98, 0.67, 0.48), [139, 227, 203])];
    /// Washed up kelp with bulbs and a crate.
    HeapOfSeaweed = 880, "heap of seaweed", 38.0, [149, 124, 63], [];
    /// A tee with a map of the hole and a ball washer.
    FirstTee = 881, "first tee", 320.0, [196, 162, 118], [((-0.28, -0.03, 0.24), (2.54, 1.87, 0.48), [98, 150, 95]), ((-0.96, 0.33, 0.97), (1.49, 0.35, 0.97), [196, 162, 118])];
    /// A sand bunker with its rake.
    SandAndARake = 882, "sand and a rake", 900.0, [237, 223, 191], [];
    /// Two mats with baskets of balls to practise on.
    MatsToPractiseOn = 883, "mats to practise on", 380.0, [89, 179, 124], [((0.05, 0.00, 0.26), (3.15, 1.38, 0.53), [95, 138, 109]), ((-0.05, 0.01, 0.79), (0.15, 1.52, 0.53), [182, 181, 176])];
    /// A net to drive golf balls into.
    NetToDriveInto = 884, "net to drive into", 46.0, [97, 101, 105], [((0.02, 0.00, 0.32), (2.84, 2.91, 0.64), [118, 157, 130]), ((0.02, 0.00, 1.28), (2.86, 0.07, 1.28), [173, 175, 179]), ((-1.21, 0.00, 1.28), (2.60, 0.22, 1.28), [189, 174, 173]), ((-0.51, 0.00, 2.25), (2.78, 1.11, 0.64), [169, 171, 174])];
    /// A golf bag that stands on two legs.
    BagOnItsLegs = 885, "bag on its legs", 11.0, [89, 108, 188], [((-0.01, -0.01, 0.34), (0.36, 0.58, 0.68), [89, 108, 188]), ((-0.21, 0.00, 1.01), (0.35, 0.34, 0.68), [144, 145, 180])];
    /// A hole of small golf with a windmill.
    SmallWindmillHole = 886, "small windmill hole", 640.0, [225, 108, 97], [((-0.04, 0.00, 0.34), (1.32, 3.62, 0.68), [147, 142, 114]), ((-0.24, -0.02, 1.02), (0.94, 1.09, 0.68), [225, 208, 202]), ((-0.19, 0.02, 1.70), (0.93, 1.01, 0.68), [224, 140, 130])];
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
const COVERS: &[[u8; 3]] = &[[170, 172, 168], [96, 104, 84], [120, 84, 70]];
const SHEDS: &[[u8; 3]] = &[[150, 112, 76], [112, 132, 140], [134, 62, 48]];

impl OutdoorKind {
    /// How long it is from left to right, how deep the way it faces and how high, in metres.
    pub fn size_m(self) -> (f64, f64, f64) {
        let size = self.model().size_m().as_dvec3();
        (size.x, size.z, size.y)
    }

    /// Whether a crane or a forklift can take it from where it stands: it is fixed to nothing
    /// and holds together when it is lifted.
    pub fn is_lifted(self) -> bool {
        matches!(
            self,
            Self::LogStore
                | Self::RainBarrel
                | Self::StoneLion
                | Self::SiteCabin
                | Self::WasteSkip
                | Self::PipeStack
                | Self::TimberStack
                | Self::CementBags
                | Self::CementMixer
                | Self::BrickStack
                | Self::PortableToilet
                | Self::LightTower
                | Self::FieldStone
                | Self::FallenLog
                | Self::LobsterTrapStack
                | Self::BuoyHeap
                | Self::GiantPropeller
                | Self::ChainHeap
                | Self::OysterBaskets
                | Self::RopeBarrel
                | Self::MooringRingStone
                | Self::BoatOnStands
                | Self::DinghyTrailer
                | Self::ShipAnchor
                | Self::WaterBarrier
                | Self::RoadPlates
                | Self::TrafficDrum
                | Self::RoadLightTrailer
                | Self::PlanterBarrier
                | Self::PropaneTank
                | Self::StandbyGenerator
                | Self::WaterTrough
                | Self::RoundHayBale
                | Self::HayWagon
                | Self::DockBox
                | Self::FishCrates
                | Self::BaitTank
                | Self::TowerOfContainers
                | Self::BundlesOfPlanks
                | Self::RailsInAStack
                | Self::SleepersInAStack
                | Self::WheelsOfAWagon
                | Self::RollsOfSteel
                | Self::CubesOfLiquid
                | Self::CarsPressedFlat
                | Self::RopesAsThickAsArms
                | Self::CagesOfRock
                | Self::BoxThatHoldsATrench
                | Self::CageOfSteelBars
                | Self::GreatOilJar
                | Self::MooringHandsHut
        )
    }

    /// The main colour of the one with this number in its tile, as sRGB.
    pub(crate) fn color_of(self, number: u32) -> [u8; 3] {
        let others = match self {
            Self::ChildBike => BIKES,
            Self::RoseBush => ROSES,
            Self::Hammock | Self::PaddlingPool => CLOTHS,
            Self::CoveredCar | Self::CoveredMotorbike | Self::CurbSofa => COVERS,
            Self::DogHouse | Self::RabbitHutch | Self::RaisedHenHouse => SHEDS,
            Self::HibiscusBush | Self::CamelliaBush | Self::AzaleaBush | Self::Dahlias => ROSES,
            Self::CurbMailbox | Self::ParcelDropBox | Self::BirthdayTable => CLOTHS,
            _ => return self.color(),
        };
        // One more than there are, for its own.
        let drawn = SeededRng::new(u64::from(number)).index(others.len() + 1);
        others.get(drawn).copied().unwrap_or(self.color())
    }

    /// The kind with this number among them.
    pub(crate) fn from_code(code: u16) -> Option<Self> {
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
