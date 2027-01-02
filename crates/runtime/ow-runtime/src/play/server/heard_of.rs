//! What is heard of a thing by what it is: as it is taken off a shelf, comes down, breaks, is
//! knocked against or is used.

use ow_built::Use;
use ow_destruction::Material;
use ow_inventory::{Brittle, Item};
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
