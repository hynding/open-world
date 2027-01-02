//! What is heard of a thing by what it is: as it is taken off a shelf, comes down, breaks, is
//! knocked against or is used.

use ow_built::{FittingKind, Use};
use ow_destruction::Material;
use ow_flight::Thin;
use ow_inventory::{Brittle, Item, Strike};
use ow_props::Prop;
use ow_sound::NoiseKind;

/// Words in what goods are called that say that they are soft, rustle, or are of metal. What has
/// none of them and does not break is taken for cardboard and plastic.
const SOFT: &[&str] = &[
    "bag",
    "baguettes",
    "balls",
    "boots",
    "cap",
    "cheese",
    "coat",
    "dress",
    "gloves",
    "handbag",
    "backpack",
    "hat",
    "heels",
    "hoodie",
    "jeans",
    "kite",
    "loaf",
    "mat",
    "nappies",
    "net",
    "pillow",
    "rolls",
    "sack",
    "sandals",
    "scarf",
    "shirts",
    "skirt",
    "slippers",
    "socks",
    "swimsuit",
    "tapestry",
    "teddy",
    "ties",
    "tissues",
    "tortillas",
    "towels",
    "trainers",
];
const RUSTLES: &[&str] = &[
    "bag",
    "crisps",
    "flour",
    "macarons",
    "nappies",
    "noodles",
    "pasta",
    "popcorn",
    "pretzel",
    "sandwiches",
    "soap",
    "tissues",
    "tortillas",
];
const OF_METAL: &[&str] = &[
    "camp",
    "can",
    "dumbbells",
    "drinks",
    "flasks",
    "hammer",
    "kettlebell",
    "padlocks",
    "pail",
    "pan",
    "pot",
    "rake",
    "screwdrivers",
    "shaker",
    "shovel",
    "tin",
    "toolbox",
    "trophy",
];

fn is_one_of(item: &Item, words: &[&str]) -> bool {
    item.id.split('-').any(|word| words.contains(&word))
}

fn is_ball(item: &Item) -> bool {
    let words = ["ball", "basketball"];
    is_one_of(item, &words) || ["tennis-ball", "rubber-balls"].contains(&item.id.as_str())
}

/// As somebody takes it off a shelf.
pub(super) fn taken(item: &Item) -> NoiseKind {
    if item.breaks == Some(Brittle::Glass) {
        NoiseKind::GlassUp
    } else if is_one_of(item, RUSTLES) {
        NoiseKind::PacketUp
    } else {
        NoiseKind::BoxUp
    }
}

/// As it comes down on something hard and stays whole.
pub(super) fn lands(item: &Item) -> NoiseKind {
    let of = match item.breaks {
        _ if is_ball(item) => return NoiseKind::Ball,
        Some(Brittle::Glass) => Material::Glass,
        Some(Brittle::Pottery) => Material::Masonry,
        Some(Brittle::Wood) => Material::Wood,
        Some(Brittle::Food) => Material::Fabric,
        None if is_one_of(item, OF_METAL) => Material::Steel,
        None if is_one_of(item, SOFT) => Material::Fabric,
        Some(Brittle::Plastic) | None => Material::Plastic,
    };
    NoiseKind::Struck(of, Material::Concrete)
}

/// As it breaks on a floor.
pub(super) fn breaks(as_what: Brittle) -> NoiseKind {
    match as_what {
        Brittle::Glass => NoiseKind::BottleBreaks,
        Brittle::Pottery => NoiseKind::CrockeryBreaks,
        Brittle::Plastic => NoiseKind::Broke(Material::Plastic),
        Brittle::Wood => NoiseKind::Broke(Material::Wood),
        Brittle::Food => NoiseKind::FoodSplats,
    }
}

/// What furniture is made of, as far as one hears it.
pub(super) fn made_of(prop: Prop) -> Material {
    use Prop as P;
    match prop {
        P::SnackMachine
        | P::CashMachine
        | P::CoinCounter
        | P::MakerOfIce
        | P::WaterCooler
        | P::Treadmill
        | P::ExerciseBike
        | P::SpinBike
        | P::CrossTrainer
        | P::StairClimber
        | P::RowingMachine
        | P::WeightBench
        | P::SquatRack
        | P::CableMachine
        | P::LegPress
        | P::PullUpFrame
        | P::WeightRack
        | P::PushSled
        | P::HospitalScales
        | P::ScalesAndParcels
        | P::MarketScale
        | P::FlameHeater => Material::Steel,
        P::Photocopier | P::PaperShredder | P::HairDryer | P::FilmReader => Material::Plastic,
        P::PunchingBag | P::MedicineBalls => Material::Fabric,
        _ => Material::Wood,
    }
}

/// As somebody lets go of a shot that does this to whoever it meets; `points` if it flies point
/// first, as an arrow does.
pub(super) fn fired(strike: Strike, points: bool) -> NoiseKind {
    match strike {
        Strike::Sting { .. } => NoiseKind::SprayCan,
        Strike::Paint => NoiseKind::MarkerPops,
        Strike::Hold { .. } => NoiseKind::NetFlies,
        Strike::Smart { .. } if points => NoiseKind::BowString,
        Strike::Smart { .. } => NoiseKind::BandSnaps,
    }
}

/// As a shot goes through something thin.
pub(super) fn goes_through(thin: Thin) -> NoiseKind {
    match thin {
        Thin::Leaves(_) => NoiseKind::ThroughLeaves,
        Thin::Boards(_) => NoiseKind::ThroughBoards,
        Thin::Steel(_) => NoiseKind::ThroughSteel,
    }
}

/// Words in what stands out of doors is called that say what it sounds like. The first list that
/// has one of its words holds, and what has none of them is of metal.
const OUT_OF_DOORS: &[(Material, &[&str])] = &[
    (
        Material::Steel,
        &[
            "anchor",
            "cabin",
            "cage",
            "camper",
            "caravan",
            "container",
            "containers",
            "digger",
            "generator",
            "hopper",
            "iron",
            "kegs",
            "lookout",
            "pump",
            "rail",
            "rails",
            "shutters",
            "sign",
            "silo",
            "silos",
            "steel",
            "substation",
            "tank",
            "tanker",
            "tractor",
            "trailer",
            "transformer",
            "wheels",
        ],
    ),
    (
        Material::Masonry,
        &[
            "block",
            "boulder",
            "brick",
            "bricks",
            "cement",
            "cemetery",
            "chess",
            "concrete",
            "cross",
            "fountain",
            "grave",
            "gravel",
            "island",
            "jar",
            "lion",
            "mausoleum",
            "mosaic",
            "oven",
            "paving",
            "ping-pong",
            "pond",
            "pots",
            "rock",
            "rocks",
            "sculpture",
            "seats",
            "statue",
            "stone",
            "stones",
            "sundial",
            "urn",
            "wall",
        ],
    ),
    (
        Material::Wood,
        &[
            "barrel",
            "beam",
            "bench",
            "board",
            "boards",
            "booth",
            "bow",
            "chair",
            "chairs",
            "classroom",
            "crates",
            "deck",
            "doors",
            "fence",
            "firewood",
            "frames",
            "gate",
            "gazebo",
            "hives",
            "house",
            "hurdles",
            "hut",
            "hutch",
            "library",
            "loft",
            "log",
            "logs",
            "owl",
            "pallet",
            "pallets",
            "pergola",
            "piano",
            "planks",
            "shed",
            "sleepers",
            "stage",
            "stall",
            "stand",
            "steps",
            "stumps",
            "table",
            "timber",
            "tower",
            "wagon",
            "wooden",
        ],
    ),
    (
        Material::Plastic,
        &[
            "barrier",
            "bin",
            "bins",
            "boxes",
            "cones",
            "cooler",
            "drum",
            "fenders",
            "flamingo",
            "flamingos",
            "kayaks",
            "noodles",
            "posts",
            "slide",
            "toilet",
            "trash",
            "tub",
            "tunnel",
        ],
    ),
    (
        Material::Fabric,
        &[
            "bag",
            "bags",
            "bale",
            "balloon",
            "banner",
            "bunting",
            "carpet",
            "castle",
            "flag",
            "hammock",
            "hay",
            "marquee",
            "mat",
            "mats",
            "mattress",
            "nets",
            "parasol",
            "parcels",
            "rope",
            "ropes",
            "sacks",
            "sail",
            "sails",
            "sand",
            "scarecrow",
            "sofa",
            "tent",
            "towel",
            "towels",
            "washing",
        ],
    ),
    (
        Material::Plant,
        &[
            "agaves",
            "aloe",
            "azalea",
            "bamboo",
            "bark",
            "bed",
            "berries",
            "bouquets",
            "brush",
            "buckwheat",
            "bush",
            "camellia",
            "ears",
            "fescue",
            "flowers",
            "grass",
            "hedge",
            "hibiscus",
            "hollyhocks",
            "lantana",
            "lavender",
            "leaves",
            "lettuce",
            "lilies",
            "lupins",
            "manzanita",
            "moss",
            "mulch",
            "mustard",
            "oak",
            "oleander",
            "palm",
            "paradise",
            "pear",
            "plant",
            "plants",
            "poppies",
            "potted",
            "pumpkin",
            "pumpkins",
            "rosemary",
            "roses",
            "sagebrush",
            "seaweed",
            "seedlings",
            "thistles",
            "topiary",
            "toyon",
            "tree",
            "trees",
            "vines",
            "willow",
            "yucca",
        ],
    ),
];
/// The same for what is large and empty within, and for what is a light frame, of metal both.
const EMPTY_WITHIN: &[&str] = &[
    "cabin",
    "cabinets",
    "camper",
    "caravan",
    "container",
    "containers",
    "generator",
    "hopper",
    "lookout",
    "rocket",
    "silo",
    "silos",
    "tank",
    "tanker",
    "toilets",
    "trailer",
    "transformer",
];
const FRAMES: &[&str] = &[
    "antennas",
    "barrow",
    "bars",
    "bicycle",
    "bicycles",
    "bike",
    "bikes",
    "bleachers",
    "cage",
    "cart",
    "carts",
    "chairs",
    "crane",
    "dome",
    "frame",
    "goal",
    "hoist",
    "hoop",
    "ladder",
    "mast",
    "motorbike",
    "motorbikes",
    "poles",
    "rack",
    "rail",
    "scaffold",
    "scooters",
    "truss",
    "turbine",
    "windmill",
];
/// What is empty within booms from this on, and a block of stone is heard as one from this on,
/// in kilograms.
const BOOMS_FROM_KG: f64 = 500.0;
const STONE_FROM_KG: f64 = 40.0;
/// Furniture that goes over is heard as that from this on, in kilograms.
const FURNITURE_FROM_KG: f64 = 15.0;

fn has_word(kind: FittingKind, words: &[&str]) -> bool {
    let name = kind.name().split(' ');
    name.into_iter().any(|word| words.contains(&word))
}

/// What something out of doors sounds like when something knocks against it.
pub(super) fn outdoors(kind: FittingKind) -> Material {
    match kind {
        FittingKind::Planter => return Material::Concrete,
        FittingKind::CafeTable => return Material::Steel,
        _ => {}
    }
    let of = OUT_OF_DOORS.iter().find(|(_, words)| has_word(kind, words));
    of.map_or(Material::Aluminium, |(material, _)| *material)
}

/// As something out of doors goes over or is run into, where it has a sound of its own.
pub(super) fn goes_over(kind: FittingKind) -> Option<NoiseKind> {
    let mass_kg = kind.mass_kg();
    let of = outdoors(kind);
    let is_metal = matches!(of, Material::Steel | Material::Aluminium);
    match of {
        _ if kind == FittingKind::CafeTable => Some(NoiseKind::FrameFalls),
        _ if is_metal && mass_kg >= BOOMS_FROM_KG && has_word(kind, EMPTY_WITHIN) => {
            Some(NoiseKind::HollowBoom)
        }
        _ if is_metal && has_word(kind, FRAMES) => Some(NoiseKind::FrameFalls),
        Material::Masonry | Material::Concrete if mass_kg >= STONE_FROM_KG => {
            Some(NoiseKind::StoneFalls)
        }
        Material::Wood if mass_kg >= FURNITURE_FROM_KG => Some(NoiseKind::GoesOver),
        _ => None,
    }
}

/// How hard it has to come down or be struck to be heard so, in joules. Less is a knock.
pub(super) fn goes_over_from_j(kind: NoiseKind) -> f64 {
    match kind {
        NoiseKind::HollowBoom => 400.0,
        NoiseKind::StoneFalls => 80.0,
        NoiseKind::GoesOver => 60.0,
        _ => 20.0,
    }
}

/// How hard somebody leaps onto a box and dips a hand into a barrel, in
/// joules.
const LEAPS_J: f64 = 60.0;
const DIPS_J: f64 = 25.0;

/// As somebody uses it, and how hard in joules where that is heard. Nothing for what one only
/// looks at.
pub(super) fn used(of: Use, prop: Prop) -> Option<(NoiseKind, f64)> {
    use NoiseKind as N;
    use Prop as P;
    let kind = match (of, prop) {
        (Use::Drink, _) => N::CoolerGlugs,
        (Use::Eat, P::CoffeeStation | P::CornerWithCoffee) => N::CupFills,
        (Use::Eat, P::DrinksTub) => N::GlassUp,
        (Use::Eat, _) => N::Crunch,
        (Use::Snack, _) => N::VendingDrops,
        (Use::Play, P::ChurchOrgan) => N::OrganBars,
        (Use::Play, P::Harp) => N::HarpRuns,
        (Use::Play, P::Cello) => N::CelloBars,
        (Use::Play, P::OneManBand) => N::BandBars,
        (Use::Play, _) => N::PianoBars,
        (Use::Ring, P::BellsToRingByHand) => N::HandBells,
        (Use::Ring, _) => N::RopeBell,
        (Use::Train, P::Treadmill | P::StairClimber) => N::BeltRuns,
        (
            Use::Train,
            P::ExerciseBike | P::SpinBike | P::CrossTrainer | P::RowingMachine | P::OutdoorRower,
        ) => N::FlywheelSpins,
        (Use::Train, P::PunchingBag | P::MedicineBalls) => N::BagThuds,
        (Use::Train, P::BattleRopes) => N::RopesSlap,
        (Use::Train, P::JumpingBoxes | P::VaultingBox | P::StepPosts) => {
            return Some((N::Struck(Material::Wood, Material::Fabric), LEAPS_J));
        }
        (
            Use::Train,
            P::PullUpFrame | P::HighBars | P::ParallelBars | P::SitUpBench | P::StretchPost,
        ) => N::BarCreaks,
        (Use::Train, _) => N::WeightsClank,
        (Use::Bounce, P::BounceCastle) => N::SoftBounce,
        (Use::Bounce, _) => N::Trampoline,
        (
            Use::Read,
            P::WorldMap
            | P::GlobeOfTheNightSky
            | P::StoneTablet
            | P::ModelTown
            | P::ModelOfAMountain
            | P::ParkMapStone
            | P::TrailMapBoard
            | P::MemorialWall,
        ) => return None,
        (Use::Read, _) => N::PagesTurn,
        (Use::Wash, P::OutdoorShower | P::HorseWashPost) => N::ShowerRuns,
        (Use::Wash, P::RainBarrel) => return Some((N::Splash, DIPS_J)),
        (Use::Wash, _) => N::HandsWashed,
        (Use::Warm, P::SaunaCabin) => N::SaunaHisses,
        (Use::Warm, P::HairDryer) => N::HairDryer,
        (Use::Warm, P::FlameHeater) => N::HeaterLights,
        (Use::Warm, _) => N::HandsRubbed,
        (Use::Weigh, _) => N::ScaleSettles,
        (Use::Bank, _) => N::CashKeys,
        (Use::Try, P::Photocopier) => N::Photocopies,
        (Use::Try, P::PaperShredder) => N::Shreds,
        (Use::Try, P::HomeOfficePrinterStand) => N::Prints,
        (Use::Try, P::CoinCounter) => N::CoinsCounted,
        (Use::Try, P::FilmReader | P::PlanetariumProjector) => N::ProjectorWhirrs,
        (Use::Try, P::WheelForSpinning | P::PottersWheel) => N::Treadle,
        (Use::Try, P::MakerOfIce) => N::IceTumbles,
        (Use::Try, P::PlayerWithAGreatHorn) => N::GreatHorn,
        (Use::Try, P::WindMachine) => N::StageWind,
        (Use::Try, _) => N::OldComputer,
    };
    Some((kind, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::use_of;
    use ow_inventory::Catalogue;
    use std::collections::BTreeSet;

    #[test]
    fn goods_sound_like_what_they_are_made_of() {
        let all = Catalogue::built_in();
        let of = |id: &str| all.get(id).unwrap();
        assert_eq!(taken(of("wine-bottle")), NoiseKind::GlassUp);
        assert_eq!(taken(of("crisps")), NoiseKind::PacketUp);
        assert_eq!(taken(of("book")), NoiseKind::BoxUp);
        let falls = |id: &str| match lands(of(id)) {
            NoiseKind::Struck(of, Material::Concrete) => Some(of),
            _ => None,
        };
        for (id, material) in [
            ("wine-bottle", Material::Glass),
            ("soup-tin", Material::Steel),
            ("teddy-bear", Material::Fabric),
            ("mug", Material::Masonry),
            ("violin", Material::Wood),
            ("milk-carton", Material::Plastic),
        ] {
            assert_eq!(falls(id), Some(material), "{id}");
        }
        for id in ["soccer-ball", "basketball", "tennis-ball"] {
            assert_eq!(lands(of(id)), NoiseKind::Ball, "{id}");
        }
        assert_eq!(breaks(Brittle::Food), NoiseKind::FoodSplats);
    }

    #[test]
    fn what_stands_outdoors_sounds_like_what_it_is() {
        use ow_built::OutdoorKind as O;
        for (kind, material, over) in [
            (
                FittingKind::Bench,
                Material::Wood,
                Some(NoiseKind::GoesOver),
            ),
            (
                FittingKind::CafeTable,
                Material::Steel,
                Some(NoiseKind::FrameFalls),
            ),
            (
                FittingKind::Planter,
                Material::Concrete,
                Some(NoiseKind::StoneFalls),
            ),
            (FittingKind::Hydrant, Material::Aluminium, None),
            (
                FittingKind::Outdoor(O::MovingContainer),
                Material::Steel,
                Some(NoiseKind::HollowBoom),
            ),
            (
                FittingKind::Outdoor(O::HeroStatue),
                Material::Masonry,
                Some(NoiseKind::StoneFalls),
            ),
            (FittingKind::Outdoor(O::RoseBush), Material::Plant, None),
            (
                FittingKind::Outdoor(O::PortableToilet),
                Material::Plastic,
                None,
            ),
        ] {
            assert_eq!(outdoors(kind), material, "{}", kind.name());
            assert_eq!(goes_over(kind), over, "{}", kind.name());
        }
    }

    #[test]
    fn what_can_be_used_is_heard_and_most_of_it_by_itself() {
        let (mut heard, mut silent) = (BTreeSet::new(), 0);
        for prop in Prop::ALL.iter().copied() {
            let Some(of) = use_of(prop) else { continue };
            match used(of, prop) {
                Some((kind, _)) => drop(heard.insert(kind)),
                None => {
                    assert_eq!(of, Use::Read, "{prop:?}");
                    silent += 1;
                }
            }
        }
        assert!(heard.len() > 35, "{heard:?}");
        assert!(silent < 10, "{silent}");
    }
}
