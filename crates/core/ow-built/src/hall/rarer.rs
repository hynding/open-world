//! What only some halls of a kind have, so that no two clinics or libraries are alike.

use super::{CLEAN, CLOTH, DARK, Hall, METAL, PALE_WOOD, PAPER, RED, STONE, WOOD};
use ow_props::Prop;

/// A model and the colours it comes in, as sRGB.
pub(super) type Rarer = (Prop, &'static [[u8; 3]]);

const LIGHT_BLUE: [[u8; 3]; 2] = [[122, 166, 186], [150, 180, 160]];
const NIGHT: [[u8; 3]; 1] = [[68, 85, 129]];
const BRASS: [[u8; 3]; 2] = [[188, 150, 72], [150, 116, 60]];
const BLACK: [[u8; 3]; 1] = [[56, 58, 62]];
const MAMMOTH: [[u8; 3]; 1] = [[124, 88, 62]];

/// How many of them one room has at most.
pub(super) const IN_A_ROOM: usize = 6;

/// What halls of this kind have some of, each against a wall.
pub(super) fn rarer(hall: Hall) -> &'static [Rarer] {
    match hall {
        Hall::Office => &[
            (Prop::BossDesk, &WOOD),
            (Prop::FileShelves, &METAL),
            (Prop::Pigeonholes, &WOOD),
            (Prop::StudyBooth, &WOOD),
            (Prop::ModelTown, &WOOD),
            (Prop::HomeOfficePrinterStand, &PALE_WOOD),
            (Prop::AquariumWall, &DARK),
            (Prop::BranchCoatStand, &WOOD),
        ],
        Hall::Bank => &[
            (Prop::VaultDoor, &METAL),
            (Prop::TellerWindow, &WOOD),
            (Prop::DepositBoxes, &BRASS),
            (Prop::CoinCounter, &METAL),
            (Prop::MoneyCart, &METAL),
            (Prop::BossDesk, &WOOD),
            (Prop::TellerWindow, &WOOD),
            (Prop::FileShelves, &METAL),
            (Prop::QueueNumberStand, &METAL),
            (Prop::StackOfGold, &BRASS),
        ],
        Hall::Clinic => &[
            (Prop::BodyScanner, &CLEAN),
            (Prop::BedCurtain, &LIGHT_BLUE),
            (Prop::HeartMonitor, &CLEAN),
            (Prop::OperatingTable, &LIGHT_BLUE),
            (Prop::XRayArm, &CLEAN),
            (Prop::OxygenBottles, &[[38, 128, 88]]),
            (Prop::UltrasoundMachine, &CLEAN),
            (Prop::OperatingLamp, &CLEAN),
            (Prop::Incubator, &CLEAN),
            (Prop::DialysisChair, &LIGHT_BLUE),
            (Prop::HearingBooth, &CLEAN),
            (Prop::GeneSequencer, &CLEAN),
            (Prop::QueueNumberStand, &CLEAN),
            (Prop::AquariumWall, &DARK),
        ],
        Hall::Church => &[
            (Prop::Pulpit, &WOOD),
            (Prop::Confessional, &WOOD),
            (Prop::ColouredWindow, &[[62, 124, 176], [176, 70, 62]]),
            (Prop::PrayerDesk, &WOOD),
            (Prop::ChoirSteps, &WOOD),
            (Prop::NativityScene, &WOOD),
        ],
        Hall::Library => &[
            (Prop::CardCatalogue, &WOOD),
            (Prop::StudyBooth, &WOOD),
            (Prop::BookBins, &PAPER),
            (Prop::AtlasStand, &WOOD),
            (Prop::LibrarySteps, &WOOD),
            (Prop::BookReturn, &CLOTH),
            (Prop::FilmReader, &METAL),
            (Prop::StoryMat, &CLOTH),
            (Prop::RowOfTypewriters, &DARK),
            (Prop::GlobeOfTheNightSky, &NIGHT),
            (Prop::ModelOfAMountain, &WOOD),
            (Prop::IronPrintingPress, &BLACK),
        ],
        Hall::Gallery => &[
            (Prop::LargeAbstractCanvas, &CLEAN),
            (Prop::GreekVase, &BLACK),
            (Prop::CrownCase, &BRASS),
            (Prop::HangingMobile, &RED),
            (Prop::GiantAmmonite, &STONE),
            (Prop::ModelTown, &WOOD),
            (Prop::SamuraiArmour, &RED),
            (Prop::StoneTablet, &STONE),
            (Prop::VikingBoatProw, &WOOD),
            (Prop::GlobeOfTheNightSky, &NIGHT),
            (Prop::ModelOfAMountain, &WOOD),
            (Prop::WeavingLoom, &WOOD),
            (Prop::RowOfTypewriters, &DARK),
            (Prop::TheatreThrone, &RED),
            (Prop::IronPrintingPress, &BLACK),
        ],
        Hall::Gym => &[
            (Prop::CableMachine, &DARK),
            (Prop::BattleRopes, &DARK),
            (Prop::JumpingBoxes, &PALE_WOOD),
            (Prop::MedicineBalls, &DARK),
            (Prop::SaunaCabin, &PALE_WOOD),
            (Prop::PushSled, &[[204, 160, 42]]),
            (Prop::IceBath, &WOOD),
            (Prop::VaultingBox, &PALE_WOOD),
            (Prop::SquatRack, &DARK),
            (Prop::RowOfLockersAndBench, &CLOTH),
        ],
        Hall::Hotel => &[
            (Prop::BrochureRack, &WOOD),
            (Prop::BreakfastBuffet, &WOOD),
            (Prop::HousekeepingCart, &CLOTH),
            (Prop::LuggageRack, &WOOD),
            (Prop::RoomServiceTable, &CLEAN),
            (Prop::FoldingBed, &CLOTH),
            (Prop::ChaiseLongue, &CLOTH),
            (Prop::ConciergeDesk, &WOOD),
            (Prop::AquariumWall, &DARK),
            (Prop::VelvetArmchair, &CLOTH),
            (Prop::CurvedSofa, &CLOTH),
        ],
        Hall::School => &[
            (Prop::CoatCubbies, &PALE_WOOD),
            (Prop::ScienceBench, &DARK),
            (Prop::PlanetModel, &BRASS),
            (Prop::ArtTable, &PALE_WOOD),
            (Prop::CountingFrame, &WOOD),
            (Prop::StoryMat, &CLOTH),
            (Prop::LunchTable, &CLEAN),
            (Prop::PotteryKiln, &METAL),
            (Prop::BookBins, &PAPER),
            (Prop::PottersWheel, &PALE_WOOD),
            (Prop::ChemistryHood, &CLEAN),
            (Prop::GlobeOfTheNightSky, &NIGHT),
            (Prop::ModelOfAMountain, &WOOD),
            (Prop::WeavingLoom, &WOOD),
            (Prop::PlanetariumProjector, &BLACK),
        ],
        Hall::Salon => &[
            (Prop::PolishRack, &CLEAN),
            (Prop::NailTable, &CLEAN),
            (Prop::HairWashChair, &DARK),
            (Prop::FootBathChair, &CLOTH),
            (Prop::WigHeads, &WOOD),
            (Prop::TowelWarmer, &CLEAN),
            (Prop::MassageTable, &LIGHT_BLUE),
            (Prop::TattooChair, &DARK),
            (Prop::VelvetArmchair, &CLOTH),
        ],
        Hall::FireStation => &[
            (Prop::AirBottleRack, &METAL),
            (Prop::HoseDryingRack, &WOOD),
            (Prop::ReadyBoots, &[[204, 148, 40]]),
            (Prop::RescueTools, &DARK),
            (Prop::FirePole, &BRASS),
            (Prop::CrewBunk, &RED),
            (Prop::HandDrawnFirePump, &RED),
            (Prop::RowOfLockersAndBench, &METAL),
        ],
    }
}

/// What takes much of the floor of a large hall of this kind: the first of these, from one of
/// the hall's own on, that has room.
pub(super) fn large(hall: Hall) -> &'static [Rarer] {
    match hall {
        Hall::Gallery => &[
            (Prop::OldBiplane, &[[176, 60, 48], [74, 100, 128]]),
            (Prop::Mammoth, &MAMMOTH),
            (Prop::FirstMotorCar, &[[46, 82, 62], [120, 36, 34]]),
            (Prop::WhaleSkeleton, &[[222, 214, 196]]),
            (Prop::HornedDinosaur, &[[196, 176, 142], [120, 98, 76]]),
            (Prop::MoonLander, &[[206, 168, 72]]),
            (Prop::SteamEngine, &[[46, 82, 62], [120, 36, 34]]),
            (Prop::TotemPole, &WOOD),
        ],
        Hall::Gym => &[(Prop::BoxingRing, &[[52, 84, 132], [150, 52, 46]])],
        Hall::Hotel => &[(Prop::HotelFountain, &STONE)],
        Hall::Office => &[(Prop::TallTotemOfScreens, &DARK)],
        _ => &[],
    }
}
