//! What shops sell, close enough to tell one thing from another.
//!
//! From across the street the goods of a shop are plain boxes, see [`crate::add_displays`].
//! Close by they are models of the library: tins and bread, books, lamps, shoes. What a shop
//! sells, and how it is set out, follows from the shop's own number, so everybody sees the same.

use crate::display::{BREAD, Block, CLOTH, FRUIT, Goods, SHELF_M, WOOD};
use crate::goods::{FROM_A_DISPLAY, Left, comes_off, take_off};
use crate::mesh::{BuiltMesh, linear};
use crate::shopfront::{Front, HEIGHT_M};
use ow_math::{SeededRng, Vec3};
use ow_props::{Prop, Solid};
use std::rc::Rc;

/// What a shop sells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wares {
    /// Clothes, shoes and hats.
    Clothes,
    /// Fruit and vegetables, and food in packets.
    Groceries,
    /// Bread and cakes, coffee and tea.
    Bakery,
    /// Bottles, plates and what else stands about in a restaurant.
    Kitchen,
    /// Balls, boards, weights and rackets.
    Sport,
    /// Tools, paint and rope.
    Tools,
    /// Books, toys, things for a home and whatever else is sold.
    General,
    /// Bottles and glasses on shelves behind a bar.
    Drinks,
}

impl Wares {
    /// Every kind.
    pub const ALL: [Self; 8] = [
        Self::Clothes,
        Self::Groceries,
        Self::Bakery,
        Self::Kitchen,
        Self::Sport,
        Self::Tools,
        Self::General,
        Self::Drinks,
    ];

    /// What they look like from across the street.
    pub fn from_afar(self) -> Goods {
        match self {
            Self::Clothes => Goods::Clothes,
            Self::Groceries => Goods::Fruit,
            Self::Bakery | Self::Kitchen => Goods::Food,
            Self::Sport => Goods::Boards,
            Self::Tools | Self::General | Self::Drinks => Goods::Shelves,
        }
    }
}

/// Something that is sold, and the colours it comes in, as sRGB.
#[derive(Clone, Copy)]
pub(crate) struct Ware {
    prop: Prop,
    colors: &'static [[u8; 3]],
    /// Whether it lies along the shelf, with a side to whoever looks.
    is_along: bool,
}

const fn ware(prop: Prop) -> Ware {
    tinted(prop, &CLOTH)
}

const fn tinted(prop: Prop, colors: &'static [[u8; 3]]) -> Ware {
    Ware {
        prop,
        colors,
        is_along: false,
    }
}

const fn along(prop: Prop) -> Ware {
    Ware {
        is_along: true,
        ..ware(prop)
    }
}

/// A stand of goods.
#[derive(Clone, Copy)]
pub(crate) enum Stand {
    /// Shelves one above the other, this many metres apart, with what may stand on them.
    Shelves(f64, &'static [Ware]),
    /// Large things side by side, their feet this many metres above the floor.
    Pieces(f64, &'static [Ware]),
}

const METAL: [[u8; 3]; 4] = [[196, 58, 52], [44, 78, 122], [206, 202, 194], [48, 48, 54]];
const WOODS: [[u8; 3]; 3] = [[146, 108, 70], [104, 70, 44], [178, 142, 98]];
const STEEL: [[u8; 3]; 2] = [[190, 192, 196], [150, 156, 162]];
const DARK: [[u8; 3]; 1] = [[44, 46, 52]];
const PALE: [[u8; 3]; 2] = [[236, 234, 230], [224, 206, 204]];
const LEAF: [[u8; 3]; 2] = [[96, 146, 62], [122, 168, 76]];
const PAPER: [[u8; 3]; 3] = [[236, 230, 216], [214, 200, 172], [222, 150, 158]];
const ORANGE: [[u8; 3]; 1] = [[222, 118, 32]];
const YELLOW: [[u8; 3]; 1] = [[232, 200, 62]];

const PACKETS: [Ware; 36] = [
    ware(Prop::CerealBox),
    ware(Prop::SoupTin),
    ware(Prop::SodaCan),
    ware(Prop::Jar),
    ware(Prop::MilkCarton),
    tinted(Prop::JuiceBottle, &FRUIT),
    ware(Prop::CoffeeBag),
    ware(Prop::Crisps),
    ware(Prop::EggBox),
    ware(Prop::RiceSack),
    ware(Prop::SauceBottle),
    ware(Prop::IceCreamTub),
    ware(Prop::Tissues),
    tinted(Prop::Loaf, &BREAD),
    ware(Prop::Pasta),
    ware(Prop::Flour),
    ware(Prop::Honey),
    ware(Prop::OliveOil),
    along(Prop::FishTin),
    ware(Prop::TeaBox),
    ware(Prop::Popcorn),
    ware(Prop::JuiceBox),
    ware(Prop::SpiceJars),
    ware(Prop::SixPack),
    ware(Prop::RotisserieBox),
    ware(Prop::WrappedSandwiches),
    ware(Prop::SoupInACup),
    tinted(Prop::GherkinsInAJar, &LEAF),
    tinted(Prop::BabyFoodJars, &FRUIT),
    tinted(Prop::BagOfFrozenPeas, &LEAF),
    ware(Prop::TinOfBiscuits),
    tinted(Prop::PeanutButter, &BREAD),
    tinted(Prop::StackOfTortillas, &PAPER),
    ware(Prop::CupsOfNoodles),
    ware(Prop::BagOfPetFood),
    ware(Prop::EnergyDrinks),
];
const BAKES: [Ware; 19] = [
    tinted(Prop::Loaf, &PAPER),
    tinted(Prop::Croissant, &PAPER),
    tinted(Prop::Cupcake, &BREAD),
    tinted(Prop::Cake, &BREAD),
    tinted(Prop::Pie, &FRUIT),
    tinted(Prop::Doughnut, &BREAD),
    ware(Prop::CupStack),
    ware(Prop::CoffeeBag),
    ware(Prop::Teapot),
    tinted(Prop::Pretzel, &PAPER),
    tinted(Prop::Muffins, &WOODS),
    ware(Prop::TeaBox),
    tinted(Prop::Macarons, &PAPER),
    tinted(Prop::Honey, &YELLOW),
    ware(Prop::FruitCup),
    ware(Prop::WrappedSandwiches),
    ware(Prop::CupsOfGelato),
    tinted(Prop::CinnamonRolls, &BREAD),
    tinted(Prop::BoxOfChocolates, &METAL),
];
const SHOES: [Ware; 15] = [
    ware(Prop::FoldedShirts),
    ware(Prop::Trainers),
    ware(Prop::Boots),
    ware(Prop::Sandals),
    ware(Prop::Handbag),
    ware(Prop::Cap),
    ware(Prop::SunHat),
    ware(Prop::Sunglasses),
    ware(Prop::FoldedShirts),
    ware(Prop::Jeans),
    ware(Prop::Slippers),
    ware(Prop::HighHeels),
    ware(Prop::Socks),
    ware(Prop::CowboyHat),
    tinted(Prop::BeltsInRolls, &WOODS),
];
const PLAYTHINGS: [Ware; 18] = [
    tinted(Prop::TeddyBear, &WOODS),
    along(Prop::ToyCar),
    along(Prop::ToyTrain),
    ware(Prop::ToyRobot),
    ware(Prop::Globe),
    ware(Prop::Gift),
    tinted(Prop::ChessSet, &WOODS),
    ware(Prop::SoccerBall),
    ware(Prop::ToyPlane),
    ware(Prop::ToyBoat),
    ware(Prop::Jigsaw),
    ware(Prop::FlyingDisc),
    ware(Prop::BoxOfCrayons),
    ware(Prop::PaintByNumbersSet),
    tinted(Prop::WoodenToyAnimals, &WOODS),
    ware(Prop::KitOfBricks),
    ware(Prop::JarOfMarbles),
    tinted(Prop::TwoWayRadios, &METAL),
];
const KITCHENWARE: [Ware; 18] = [
    ware(Prop::Plates),
    ware(Prop::Mug),
    ware(Prop::Teapot),
    along(Prop::FryingPan),
    ware(Prop::CookingPot),
    ware(Prop::KnifeBlock),
    ware(Prop::Toaster),
    ware(Prop::Kettle),
    ware(Prop::CoffeeMachine),
    ware(Prop::Blender),
    ware(Prop::Vase),
    ware(Prop::StandMixer),
    ware(Prop::Utensils),
    tinted(Prop::CuttingBoard, &WOODS),
    ware(Prop::KitchenScales),
    ware(Prop::WineGlasses),
    tinted(Prop::DishRack, &METAL),
    ware(Prop::SoapAndSponges),
];
const PICTURES: [Ware; 9] = [
    ware(Prop::PierPicture),
    ware(Prop::Portrait),
    ware(Prop::ShapesPicture),
    tinted(Prop::RoundMirror, &WOODS),
    ware(Prop::TableLamp),
    tinted(Prop::SunMirror, &WOODS),
    ware(Prop::SurfPoster),
    ware(Prop::Tapestry),
    tinted(Prop::CuckooClock, &WOODS),
];

const RAILS: [Ware; 3] = [
    ware(Prop::ClothesRail),
    ware(Prop::ShopDummy),
    ware(Prop::Dress),
];
const DRESSED: [Ware; 6] = [
    ware(Prop::ShopDummy),
    ware(Prop::Coat),
    ware(Prop::Dress),
    ware(Prop::Hoodie),
    ware(Prop::Skirt),
    ware(Prop::Swimsuit),
];
const FRESH: [Ware; 15] = [
    tinted(Prop::FruitCrate, &FRUIT),
    tinted(Prop::GreensCrate, &LEAF),
    tinted(Prop::Pineapple, &YELLOW),
    tinted(Prop::Watermelon, &LEAF),
    tinted(Prop::Pumpkin, &ORANGE),
    tinted(Prop::Lettuce, &LEAF),
    tinted(Prop::Bananas, &YELLOW),
    tinted(Prop::Pear, &LEAF),
    tinted(Prop::Broccoli, &LEAF),
    tinted(Prop::Avocados, &LEAF),
    tinted(Prop::Peppers, &FRUIT),
    tinted(Prop::Strawberries, &PAPER),
    tinted(Prop::MushroomsInABox, &METAL),
    tinted(Prop::HalfAMelon, &ORANGE),
    tinted(Prop::BunchOfRadishes, &FRUIT),
];
const COOLERS: [Ware; 1] = [tinted(Prop::DrinksCooler, &METAL)];
const DRINKS: [Ware; 8] = [
    ware(Prop::WineBottle),
    tinted(Prop::JuiceBottle, &FRUIT),
    tinted(Prop::Cheese, &YELLOW),
    ware(Prop::CoffeeBag),
    ware(Prop::OliveOil),
    ware(Prop::SixPack),
    tinted(Prop::BeerGlass, &YELLOW),
    tinted(Prop::Champagne, &METAL),
];
const BREADS: [Ware; 4] = [
    ware(Prop::StackOfDoughnutBoxes),
    tinted(Prop::Baguettes, &PAPER),
    tinted(Prop::Baguettes, &WOODS),
    ware(Prop::CoffeeMachine),
];
const TABLEWARE: [Ware; 11] = [
    ware(Prop::WineBottle),
    ware(Prop::Plates),
    ware(Prop::CookingPot),
    ware(Prop::Jar),
    ware(Prop::CupStack),
    ware(Prop::Vase),
    ware(Prop::SauceBottle),
    ware(Prop::OliveOil),
    ware(Prop::SpiceJars),
    tinted(Prop::BeerGlass, &YELLOW),
    ware(Prop::CoffeePress),
];
const BOTTLES: [Ware; 3] = [
    ware(Prop::WineRack),
    ware(Prop::Vase),
    ware(Prop::WineBottle),
];
const BEHIND_THE_BAR: [Ware; 13] = [
    ware(Prop::WineBottle),
    tinted(Prop::JuiceBottle, &FRUIT),
    ware(Prop::WineGlasses),
    tinted(Prop::Champagne, &METAL),
    ware(Prop::OliveOil),
    tinted(Prop::BeerGlass, &YELLOW),
    ware(Prop::WineBottle),
    ware(Prop::CocktailShaker),
    ware(Prop::IceBucket),
    ware(Prop::BeerMugs),
    tinted(Prop::WhiskeyDecanter, &YELLOW),
    ware(Prop::RowOfBeerBottles),
    ware(Prop::ShotGlasses),
];
const BAR_GLASSES: [Ware; 5] = [
    tinted(Prop::BeerGlass, &YELLOW),
    ware(Prop::WineGlasses),
    ware(Prop::CupStack),
    tinted(Prop::BeerGlass, &YELLOW),
    tinted(Prop::JuiceBottle, &FRUIT),
];
const CELLAR: [Ware; 3] = [
    ware(Prop::WineRack),
    tinted(Prop::Champagne, &METAL),
    ware(Prop::WineBottle),
];
const BOARDS: [Ware; 1] = [ware(Prop::BoardRack)];
const SPORTS: [Ware; 17] = [
    tinted(Prop::SoccerBall, &METAL),
    tinted(Prop::GridironBall, &WOODS),
    tinted(Prop::Basketball, &ORANGE),
    ware(Prop::Dumbbells),
    ware(Prop::Kettlebell),
    ware(Prop::BoxingGloves),
    ware(Prop::CycleHelmet),
    ware(Prop::Trainers),
    ware(Prop::YogaMat),
    tinted(Prop::BaseballGlove, &WOODS),
    ware(Prop::FootballHelmet),
    ware(Prop::FlyingDisc),
    ware(Prop::DuffelBag),
    ware(Prop::CampStove),
    ware(Prop::SnorkelSetInABox),
    ware(Prop::GogglesAndCap),
    ware(Prop::WaterFlasks),
];
const LONG_SPORTS: [Ware; 5] = [
    ware(Prop::TennisRacket),
    ware(Prop::SwimFins),
    ware(Prop::TennisRacket),
    ware(Prop::YogaMat),
    ware(Prop::CoolBox),
];
const TOOL_BOARDS: [Ware; 1] = [ware(Prop::ToolBoard)];
const REELS: [Ware; 1] = [ware(Prop::CableReels)];
const SMALL_TOOLS: [Ware; 16] = [
    ware(Prop::PaintTin),
    along(Prop::PowerDrill),
    ware(Prop::Screwdrivers),
    ware(Prop::Hammer),
    ware(Prop::Lantern),
    ware(Prop::Pail),
    ware(Prop::Toolbox),
    along(Prop::WateringCan),
    ware(Prop::PaintTin),
    along(Prop::CircularSaw),
    ware(Prop::SpiritLevel),
    ware(Prop::Sander),
    ware(Prop::NailDrawers),
    ware(Prop::RollsOfTape),
    tinted(Prop::PadlocksOnACard, &STEEL),
    tinted(Prop::TwoWayRadios, &METAL),
];
const BOOKS: [Ware; 6] = [
    ware(Prop::BookRow),
    ware(Prop::BookRow),
    ware(Prop::BookStack),
    ware(Prop::Book),
    ware(Prop::BookRow),
    ware(Prop::StackOfPostcards),
];
const RACKS: [Ware; 2] = [
    tinted(Prop::MagazineRack, &WOODS),
    tinted(Prop::PostcardRack, &METAL),
];
const SCREENS: [Ware; 4] = [
    tinted(Prop::Television, &METAL),
    tinted(Prop::Speaker, &METAL),
    tinted(Prop::DesktopComputer, &METAL),
    tinted(Prop::Printer, &METAL),
];
const DEVICES: [Ware; 16] = [
    ware(Prop::Radio),
    ware(Prop::Telephone),
    tinted(Prop::Camera, &METAL),
    tinted(Prop::Laptop, &METAL),
    ware(Prop::Headphones),
    along(Prop::RecordPlayer),
    ware(Prop::AlarmClock),
    tinted(Prop::Tablet, &METAL),
    tinted(Prop::GameConsole, &METAL),
    tinted(Prop::Projector, &METAL),
    ware(Prop::MobilePhone),
    tinted(Prop::Printer, &METAL),
    ware(Prop::PhoneCasesRow),
    ware(Prop::PackOfBatteries),
    tinted(Prop::TalkingSpeaker, &METAL),
    tinted(Prop::TwoWayRadios, &METAL),
];
const FOR_ROOMS: [Ware; 18] = [
    ware(Prop::TableLamp),
    ware(Prop::Vase),
    ware(Prop::Candles),
    ware(Prop::WallClock),
    tinted(Prop::PhotoFrame, &WOODS),
    ware(Prop::AlarmClock),
    ware(Prop::Gift),
    ware(Prop::DeskLamp),
    tinted(Prop::MantelClock, &WOODS),
    tinted(Prop::ModelShip, &WOODS),
    ware(Prop::MusicBox),
    ware(Prop::Trophy),
    ware(Prop::ScentedCandles),
    tinted(Prop::PillowInABag, &PALE),
    tinted(Prop::BoxForSewing, &PAPER),
    ware(Prop::BallsOfWool),
    ware(Prop::StackOfTowels),
    tinted(Prop::LampLikeAMoon, &YELLOW),
];
const CURES: [Ware; 14] = [
    ware(Prop::PillBottle),
    ware(Prop::SoapBottle),
    ware(Prop::Tissues),
    ware(Prop::FirstAidKit),
    ware(Prop::Sunglasses),
    ware(Prop::SauceBottle),
    ware(Prop::Candles),
    ware(Prop::Shampoo),
    ware(Prop::ToiletRolls),
    ware(Prop::Perfume),
    ware(Prop::Toothbrushes),
    ware(Prop::BlowDryer),
    ware(Prop::SunscreenAndBalm),
    tinted(Prop::PackOfNappies, &PALE),
];
const STEPS: [Ware; 1] = [ware(Prop::FlowerStand)];
const POTTED: [Ware; 7] = [
    ware(Prop::Bouquet),
    ware(Prop::Seedlings),
    ware(Prop::Cactus),
    ware(Prop::Vase),
    ware(Prop::Bonsai),
    ware(Prop::FlowerPots),
    ware(Prop::CanToWaterWith),
];
const GUITARS: [Ware; 4] = [
    tinted(Prop::Guitar, &WOODS),
    ware(Prop::ElectricGuitar),
    tinted(Prop::Violin, &WOODS),
    ware(Prop::Ukulele),
];
const PLAYERS: [Ware; 4] = [
    along(Prop::RecordPlayer),
    tinted(Prop::Speaker, &METAL),
    ware(Prop::Headphones),
    ware(Prop::Radio),
];

const SHOE_STANDS: [Ware; 2] = [
    tinted(Prop::ShoeStand, &WOODS),
    tinted(Prop::SunglassesRack, &METAL),
];
const WORN: [Ware; 7] = [
    ware(Prop::Scarf),
    ware(Prop::DuffelBag),
    ware(Prop::HatBoxes),
    ware(Prop::Ties),
    ware(Prop::Necklace),
    ware(Prop::SchoolBackpack),
    tinted(Prop::BeltsInRolls, &WOODS),
];
const COLD: [Ware; 1] = [tinted(Prop::FridgeWall, &METAL)];
const FOR_THE_HOUSE: [Ware; 10] = [
    ware(Prop::ToiletRolls),
    ware(Prop::SoapBottle),
    ware(Prop::Shampoo),
    ware(Prop::Tissues),
    ware(Prop::Toothbrushes),
    ware(Prop::PillBottle),
    ware(Prop::Candles),
    ware(Prop::SoapAndSponges),
    ware(Prop::RollsOfTape),
    tinted(Prop::PackOfNappies, &PALE),
];
const BREAD_STANDS: [Ware; 1] = [tinted(Prop::BreadShelves, &WOODS)];
const COFFEE: [Ware; 1] = [tinted(Prop::CoffeeStation, &WOODS)];
const OUTDOORS: [Ware; 6] = [
    ware(Prop::GolfBag),
    ware(Prop::Snowboard),
    ware(Prop::CampChair),
    ware(Prop::Kite),
    ware(Prop::HockeySticks),
    ware(Prop::CoolBox),
];
const FOR_YARDS: [Ware; 4] = [
    tinted(Prop::ToolChest, &METAL),
    ware(Prop::GardenShovel),
    ware(Prop::BirdHouse),
    tinted(Prop::GardenRake, &WOODS),
];
const CARDS: [Ware; 2] = [
    tinted(Prop::CardWall, &WOODS),
    tinted(Prop::SunglassesRack, &METAL),
];
const JEWELS: [Ware; 1] = [tinted(Prop::JewelleryCase, &WOODS)];
const LOUD: [Ware; 4] = [
    tinted(Prop::Amplifier, &METAL),
    ware(Prop::ElectricGuitar),
    tinted(Prop::Synthesizer, &METAL),
    tinted(Prop::Microphone, &METAL),
];
const TREASURES: [Ware; 9] = [
    ware(Prop::MusicBox),
    tinted(Prop::MantelClock, &WOODS),
    ware(Prop::PiggyBank),
    tinted(Prop::ModelShip, &WOODS),
    ware(Prop::Trophy),
    ware(Prop::JewelleryBox),
    tinted(Prop::Hourglass, &WOODS),
    ware(Prop::BallsOfWool),
    tinted(Prop::BoxForSewing, &PAPER),
];

const SHOE_WALLS: [Ware; 2] = [
    ware(Prop::TrainersWall),
    tinted(Prop::HandbagShelves, &WOODS),
];
const WORN_ONCE: [Ware; 2] = [
    tinted(Prop::HandbagShelves, &WOODS),
    tinted(Prop::WigHeads, &WOODS),
];
const LOOSE: [Ware; 1] = [tinted(Prop::LooseGoodsBins, &WOODS)];
const SERVED: [Ware; 2] = [ware(Prop::SauceStand), tinted(Prop::TrayStand, &WOODS)];
const PASSED_ON: [Ware; 1] = [tinted(Prop::HeatLampPass, &STEEL)];
const ON_WHEELS: [Ware; 2] = [
    tinted(Prop::BicycleWall, &WOODS),
    tinted(Prop::SportsRack, &STEEL),
];
const COLOURS: [Ware; 2] = [
    ware(Prop::ColourCards),
    tinted(Prop::WallpaperRolls, &WOODS),
];
const KEYS: [Ware; 2] = [
    tinted(Prop::KeyCutter, &STEEL),
    tinted(Prop::WallOfGardenTools, &WOODS),
];
const SMALL_ANIMALS: [Ware; 4] = [
    tinted(Prop::HamsterCage, &METAL),
    ware(Prop::PetBowls),
    ware(Prop::ToysForADog),
    ware(Prop::BagOfPetFood),
];
const GUITAR_WALLS: [Ware; 1] = [tinted(Prop::GuitarWall, &WOODS)];
const TELEVISIONS: [Ware; 1] = [tinted(Prop::TelevisionWall, &DARK)];
const POLISH: [Ware; 2] = [
    tinted(Prop::PolishRack, &PALE),
    tinted(Prop::GreetingCards, &STEEL),
];

const BACK_BARS: [Ware; 1] = [tinted(Prop::BackBar, &WOODS)];
const WINE_WALLS: [Ware; 1] = [tinted(Prop::WineWall, &WOODS)];
const BAR_MACHINES: [Ware; 4] = [
    tinted(Prop::BeerFridge, &DARK),
    tinted(Prop::CocktailStation, &STEEL),
    tinted(Prop::BeerFridge, &DARK),
    tinted(Prop::GlassWasher, &STEEL),
];
const HUNG_GLASSES: [Ware; 1] = [tinted(Prop::HangingGlasses, &WOODS)];
const DISHES: [Ware; 6] = [
    ware(Prop::BowlOfNoodleSoup),
    ware(Prop::FishAndChips),
    ware(Prop::FruitCup),
    ware(Prop::TrayOfCanapes),
    ware(Prop::SoupInACup),
    ware(Prop::Plates),
];

/// How many stands of a shop that sells one thing come first in every such shop. Which of the
/// others follow is the shop's own.
const ALWAYS: usize = 2;

impl Wares {
    /// The stand inside with this number, counted from the one seen from the door, in the shop
    /// with this seed. A general shop begins anywhere.
    pub(crate) fn stand(self, number: usize, seed: u32) -> Option<Stand> {
        let stands = self.stands();
        let first = seed as usize;
        let place = if self == Self::General {
            first.wrapping_add(number) % stands.len()
        } else if number < ALWAYS {
            number
        } else {
            let others = stands.len().saturating_sub(ALWAYS).max(1);
            ALWAYS + first.wrapping_add(number) % others
        };
        stands.get(place).or(stands.first()).copied()
    }

    /// What stands along the walls inside, the stand seen from the door first.
    fn stands(self) -> &'static [Stand] {
        match self {
            Self::Clothes => &[
                Stand::Pieces(0.0, &RAILS),
                Stand::Shelves(0.38, &SHOES),
                Stand::Pieces(0.0, &DRESSED),
                Stand::Pieces(0.0, &SHOE_STANDS),
                Stand::Shelves(0.62, &WORN),
                Stand::Pieces(0.0, &SHOE_WALLS),
                Stand::Pieces(0.0, &WORN_ONCE),
            ],
            Self::Groceries => &[
                Stand::Shelves(0.42, &PACKETS),
                Stand::Pieces(0.0, &COOLERS),
                Stand::Shelves(0.42, &FRESH),
                Stand::Shelves(0.42, &DRINKS),
                Stand::Pieces(0.0, &COLD),
                Stand::Shelves(0.36, &FOR_THE_HOUSE),
                Stand::Pieces(0.0, &LOOSE),
            ],
            Self::Bakery => &[
                Stand::Shelves(0.36, &BAKES),
                Stand::Shelves(0.72, &BREADS),
                Stand::Shelves(0.42, &TABLEWARE),
                Stand::Pieces(0.0, &BREAD_STANDS),
                Stand::Pieces(0.0, &COFFEE),
            ],
            Self::Kitchen => &[
                Stand::Shelves(0.62, &BOTTLES),
                Stand::Shelves(0.42, &TABLEWARE),
                Stand::Pieces(0.0, &SERVED),
                Stand::Shelves(0.42, &DISHES),
                Stand::Pieces(0.0, &PASSED_ON),
            ],
            Self::Sport => &[
                Stand::Pieces(0.0, &BOARDS),
                Stand::Shelves(0.42, &SPORTS),
                Stand::Shelves(0.92, &LONG_SPORTS),
                Stand::Pieces(0.0, &OUTDOORS),
                Stand::Pieces(0.0, &ON_WHEELS),
            ],
            Self::Tools => &[
                Stand::Pieces(0.9, &TOOL_BOARDS),
                Stand::Shelves(0.46, &SMALL_TOOLS),
                Stand::Pieces(0.0, &REELS),
                Stand::Pieces(0.0, &FOR_YARDS),
                Stand::Pieces(0.0, &COLOURS),
                Stand::Pieces(0.0, &KEYS),
            ],
            Self::Drinks => &[
                Stand::Pieces(0.0, &BACK_BARS),
                Stand::Shelves(0.46, &BEHIND_THE_BAR),
                Stand::Pieces(0.0, &BAR_MACHINES),
                Stand::Pieces(0.0, &WINE_WALLS),
                Stand::Pieces(0.0, &HUNG_GLASSES),
                Stand::Shelves(0.62, &CELLAR),
                Stand::Shelves(0.46, &BAR_GLASSES),
            ],
            Self::General => &[
                Stand::Shelves(0.37, &BOOKS),
                Stand::Shelves(0.92, &SCREENS),
                Stand::Shelves(0.46, &PLAYTHINGS),
                Stand::Shelves(0.46, &KITCHENWARE),
                Stand::Pieces(0.0, &RACKS),
                Stand::Shelves(0.62, &FOR_ROOMS),
                Stand::Shelves(0.36, &CURES),
                Stand::Shelves(1.2, &GUITARS),
                Stand::Shelves(0.46, &DEVICES),
                Stand::Shelves(0.46, &POTTED),
                Stand::Shelves(0.92, &PICTURES),
                Stand::Shelves(0.62, &PLAYERS),
                Stand::Pieces(0.0, &STEPS),
                Stand::Pieces(0.0, &CARDS),
                Stand::Shelves(0.46, &TREASURES),
                Stand::Pieces(0.0, &LOUD),
                Stand::Pieces(0.0, &JEWELS),
                Stand::Pieces(0.0, &GUITAR_WALLS),
                Stand::Shelves(0.62, &SMALL_ANIMALS),
                Stand::Pieces(0.0, &TELEVISIONS),
                Stand::Pieces(0.0, &POLISH),
            ],
        }
    }

    /// What may stand in the windows, one of these: nothing deep.
    fn in_windows(self) -> &'static [Stand] {
        match self {
            Self::Clothes => &[Stand::Pieces(HEIGHT_M.0, &DRESSED)],
            Self::Groceries => &[Stand::Shelves(0.42, &FRESH)],
            Self::Bakery => &[Stand::Shelves(0.42, &BAKES)],
            Self::Kitchen => &[Stand::Shelves(0.42, &TABLEWARE)],
            Self::Sport => &[
                Stand::Shelves(0.92, &LONG_SPORTS),
                Stand::Shelves(0.46, &SPORTS),
            ],
            Self::Tools => &[Stand::Shelves(0.46, &SMALL_TOOLS)],
            Self::Drinks => &[Stand::Shelves(0.46, &BEHIND_THE_BAR)],
            Self::General => &[
                Stand::Shelves(0.46, &BOOKS),
                Stand::Shelves(0.46, &DEVICES),
                Stand::Shelves(0.46, &PLAYTHINGS),
                Stand::Shelves(0.62, &FOR_ROOMS),
                Stand::Shelves(0.46, &KITCHENWARE),
                Stand::Shelves(0.46, &CURES),
                Stand::Shelves(0.62, &POTTED),
                Stand::Shelves(1.2, &GUITARS),
            ],
        }
    }
}

impl Stand {
    /// Whether it is one of coolers, which hum.
    pub(crate) fn has_coolers(self) -> bool {
        matches!(self, Self::Pieces(_, wares) if wares.iter().any(|ware| ware.prop == Prop::DrinksCooler))
    }
}

/// How far from the wall goods begin, and how deep they may be, in metres: in a window and
/// inside. What is deeper is drawn flatter.
const WINDOW_M: (f64, f64) = (0.07, 0.19);
const INSIDE_M: (f64, f64) = (0.025, 0.4);
/// How deep shelves inside are, in metres.
const DEEP_M: f64 = 0.3;
/// How far things keep apart, in metres and as a share of their width.
const APART_M: f64 = 0.03;
const APART_SHARE: f64 = 0.22;
/// How wide a row of one ware is at most, in metres, and how many there are in it.
const ROW_M: f64 = 0.5;
const MOST_IN_A_ROW: usize = 3;
/// The most things on one shelf.
const MOST_SIDE_BY_SIDE: usize = 40;
/// The most triangles that stand in one window and on one stand inside. What would be more
/// leaves room between what there is.
pub(crate) const MOST_TRIANGLES: (usize, usize) = (8_000, 12_000);

/// A model that is ready to be put on a shelf: its middle at zero, its back at zero too and
/// its front away from the wall.
pub(crate) struct Ready {
    pub(crate) prop: Prop,
    /// Its main colour, as sRGB.
    pub(crate) color: [u8; 3],
    pub(crate) solid: Solid,
    wide_m: f64,
}

/// Something that a stand is made of.
pub(crate) enum Stood {
    /// A shelf.
    Shelf(Block),
    /// Something on it.
    One {
        thing: Rc<Ready>,
        /// How far to the right, up and out from the wall the middle of its back is at its foot,
        /// in metres.
        place: (f64, f64, f64),
        /// Its number among the goods of its stand, or that of the first that comes off it.
        good: u32,
    },
}

impl Ware {
    /// Makes one, no deeper than `deep_m`, with its foot at zero.
    fn ready(self, deep_m: f64, rng: &mut SeededRng) -> Ready {
        let color = self.colors.get(rng.index(self.colors.len().max(1)));
        let color = color.copied().unwrap_or(WOOD);
        let mut solid = self.prop.solid(linear(color, 1.0));
        if self.is_along {
            for way in solid.positions.iter_mut().chain(&mut solid.normals) {
                *way = [way[2], way[1], -way[0]];
            }
        }
        let (low, high) = solid.bounds();
        let size = high - low;
        let flatter = (deep_m as f32 / size.z.max(f32::EPSILON)).min(1.0);
        let from = Vec3::new(low.x + size.x * 0.5, low.y, high.z);
        for place in &mut solid.positions {
            let at = Vec3::from_array(*place) - from;
            *place = [at.x, at.y, at.z * flatter];
        }
        Ready {
            prop: self.prop,
            color,
            solid,
            wide_m: f64::from(size.x),
        }
    }
}

impl Ready {
    /// How much of a shelf it takes, in metres.
    fn step_m(&self) -> f64 {
        self.wide_m * (1.0 + APART_SHARE) + APART_M
    }
}

/// Where goods are put: a stretch of wall between two places to its right, in metres.
pub(crate) struct Counter<'a> {
    pub(crate) wall: &'a Front<'a>,
    pub(crate) across: (f64, f64),
}

impl Counter<'_> {
    /// Adds what a shop shows in a window.
    pub(crate) fn add_window(&self, mesh: &mut BuiltMesh, wares: Wares, rng: &mut SeededRng) {
        let shown = wares.in_windows();
        if let Some(stand) = shown.get(rng.index(shown.len().max(1))) {
            let stood = self.set_out(*stand, (WINDOW_M, MOST_TRIANGLES.0), rng);
            self.add(mesh, &stood, Left::default());
        }
    }

    /// Adds what is left of a stand inside.
    pub(crate) fn add_stand(
        &self,
        mesh: &mut BuiltMesh,
        stand: Stand,
        left: Left,
        rng: &mut SeededRng,
    ) {
        self.add(mesh, &self.stood(stand, rng), left);
    }

    /// What a stand inside is made of, when nothing has been taken from it.
    pub(crate) fn stood(&self, stand: Stand, rng: &mut SeededRng) -> Vec<Stood> {
        self.set_out(stand, (INSIDE_M, MOST_TRIANGLES.1), rng)
    }

    fn add(&self, mesh: &mut BuiltMesh, stood: &[Stood], left: Left) {
        for thing in stood {
            let (thing, (right, up, out), good) = match thing {
                Stood::Shelf(shelf) => {
                    shelf.add(mesh, self.wall, 1.0, linear(WOOD, 1.0));
                    continue;
                }
                Stood::One { thing, place, good } => (thing, *place, *good),
            };
            // A model looks towards -Z, so to whoever sees its front X runs to the left.
            let at = |[x, y, z]: [f32; 3]| {
                let (x, y, z) = (f64::from(x), f64::from(y), f64::from(z));
                self.wall.at(right - x, up + y, out - z)
            };
            if comes_off(thing.prop).is_empty() {
                if !left.has_lost(good) {
                    mesh.model(&thing.solid, &at);
                }
            } else {
                match left.off_display(good) {
                    0 => mesh.model(&thing.solid, &at),
                    gone => {
                        let mut solid = thing.solid.clone();
                        take_off(&mut solid, gone);
                        mesh.model(&solid, &at);
                    }
                }
            }
        }
    }

    fn set_out(
        &self,
        stand: Stand,
        ((near, deep_m), most): ((f64, f64), usize),
        rng: &mut SeededRng,
    ) -> Vec<Stood> {
        let mut stood = Vec::new();
        let (rise_m, wares) = match stand {
            Stand::Pieces(up, wares) => {
                let things = wares
                    .iter()
                    .cycle()
                    .map(|ware| Rc::new(ware.ready(deep_m, rng)));
                let row = self.row_of(things, most);
                self.put_row(&mut stood, 0, &row, (up, near));
                return stood;
            }
            Stand::Shelves(rise_m, wares) => (rise_m, wares),
        };
        let (low, high) = HEIGHT_M;
        let count = ((high - low) / rise_m).floor().max(1.0);
        let rise_m = (high - low) / count;
        let deep_m = deep_m.min(DEEP_M);
        let mut first = rng.index(wares.len().max(1));
        let mut good = 0;
        for shelf in 0..count as u32 {
            let up = low + rise_m * f64::from(shelf);
            stood.push(Stood::Shelf(Block {
                across: self.across,
                up: (up, up + SHELF_M),
                out: (near.min(INSIDE_M.0), near + deep_m),
            }));
            // Some of each, side by side: one model, put down several times.
            let things = wares.iter().cycle().skip(first).flat_map(|ware| {
                let thing = ware.ready(deep_m, rng);
                let many = (ROW_M / thing.step_m()).floor() as usize;
                std::iter::repeat_n(Rc::new(thing), many.clamp(1, MOST_IN_A_ROW))
            });
            let row = self.row_of(things, most / count as usize);
            good = self.put_row(&mut stood, good, &row, (up + SHELF_M, near));
            first += 1 + row.len() / MOST_IN_A_ROW;
        }
        stood
    }

    /// As many of these as have room side by side and weigh no more than `most` triangles.
    fn row_of(&self, things: impl Iterator<Item = Rc<Ready>>, most: usize) -> Vec<Rc<Ready>> {
        let wide_m = self.across.1 - self.across.0;
        let (mut taken_m, mut drawn) = (0.0, 0);
        things
            .take(MOST_SIDE_BY_SIDE)
            .take_while(|thing| {
                taken_m += thing.step_m();
                drawn += thing.solid.triangle_count();
                taken_m <= wide_m && drawn <= most
            })
            .collect()
    }

    /// Puts things side by side with as much room between all of them. Their goods are numbered
    /// from `good`. Gives the number after the last.
    fn put_row(
        &self,
        stood: &mut Vec<Stood>,
        mut good: u32,
        row: &[Rc<Ready>],
        (up, near): (f64, f64),
    ) -> u32 {
        let taken_m: f64 = row.iter().map(|thing| thing.wide_m).sum();
        let between = (self.across.1 - self.across.0 - taken_m) / (row.len() + 1) as f64;
        let mut from = self.across.0 + between;
        for thing in row {
            stood.push(Stood::One {
                thing: Rc::clone(thing),
                place: (from + thing.wide_m * 0.5, up, near),
                good,
            });
            good += match comes_off(thing.prop) {
                [] => 1,
                _ => FROM_A_DISPLAY,
            };
            from += thing.wide_m + between;
        }
        good
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How deep what stands inside is at most, squeezed or not, as a share of what it is.
    const FLATTEST: f32 = 0.6;

    #[test]
    fn everything_sold_fits_where_it_stands() {
        for wares in Wares::ALL {
            let inside = wares.stands().iter().map(|stand| (*stand, INSIDE_M));
            let windows = wares.in_windows().iter().map(|stand| (*stand, WINDOW_M));
            for (stand, (_, deep_m)) in inside.chain(windows) {
                let (rise_m, sold, deep_m) = match stand {
                    Stand::Shelves(rise_m, sold) => (rise_m, sold, deep_m.min(DEEP_M)),
                    Stand::Pieces(up, sold) => (2.6 - up, sold, deep_m),
                };
                for ware in sold {
                    let what = ware.prop.word();
                    let size = ware.prop.size_m();
                    let deep = if ware.is_along { size.x } else { size.z };
                    assert!(f64::from(size.y) + SHELF_M < rise_m, "{what} is too tall");
                    let flatter = deep_m as f32 / deep;
                    let least = if deep_m < DEEP_M { 0.35 } else { FLATTEST };
                    assert!(flatter > least, "{what} is too deep: {flatter}");
                }
            }
        }
    }
}
