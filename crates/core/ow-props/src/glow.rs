//! What of the models gives light where they are lit: shades, glass and flames.

use crate::{Color, Prop};

/// The shade of a lamp for a table.
pub(crate) const LAMPSHADE: Color = [0.9, 0.78, 0.55, 1.0];
/// The bulb under the shade of a taller lamp.
pub(crate) const GLOW: Color = [0.95, 0.8, 0.52, 1.0];
/// The glass of a lantern.
pub(crate) const LANTERN_GLASS: Color = [1.0, 0.72, 0.3, 1.0];
/// The flame of a candle on a dish, and of one among many in a church.
pub(crate) const CANDLE_FLAME: Color = [1.0, 0.66, 0.18, 1.0];
/// See [`CANDLE_FLAME`].
pub(crate) const FLAME: Color = [1.0, 0.72, 0.24, 1.0];
/// What the wax of a lava lamp swims in.
pub(crate) const LAVA: Color = [0.95, 0.62, 0.24, 1.0];
/// The tongues of a fire.
pub(crate) const FIRE: [Color; 3] = [
    [1.0, 0.42, 0.05, 1.0],
    [1.0, 0.55, 0.1, 1.0],
    [1.0, 0.75, 0.25, 1.0],
];

/// The bulbs along the edge of a stall or a machine at a fair.
pub(crate) const FAIR_BULB: Color = [1.0, 0.86, 0.5, 1.0];

/// A red, an amber and a white light of a signal.
pub(crate) const SIGNAL_RED: Color = [1.0, 0.08, 0.04, 1.0];
pub(crate) const AMBER: Color = [1.0, 0.5, 0.04, 1.0];
pub(crate) const WALK_WHITE: Color = [0.98, 0.95, 0.9, 1.0];
/// The coloured lights of a party.
pub(crate) const PARTY_LIGHTS: [Color; 4] = [
    [1.0, 0.2, 0.15, 1.0],
    [1.0, 0.75, 0.2, 1.0],
    [0.2, 0.9, 0.4, 1.0],
    [0.25, 0.5, 1.0, 1.0],
];
/// The sky on a screen that is on.
pub(crate) const SCREEN: Color = [0.1, 0.35, 0.75, 1.0];
/// What bubbles in a cauldron.
pub(crate) const BREW: Color = [0.2, 1.0, 0.1, 1.0];

impl Prop {
    /// Whether there is a lamp or a flame on it.
    pub fn has_lamp(self) -> bool {
        matches!(
            self,
            Self::TableLamp
                | Self::BedsideTable
                | Self::FloorLamp
                | Self::ArcLamp
                | Self::Lantern
                | Self::Candles
                | Self::CandleRack
                | Self::Fireplace
                | Self::FairStall
                | Self::BallLane
                | Self::ClawCase
                | Self::GopherGarden
                | Self::WallLamp
                | Self::Sideboard
                | Self::WoodStove
                | Self::DeskLamp
                | Self::LavaLamp
                | Self::ExamLamp
                | Self::FirePit
                | Self::LightTower
                | Self::HarborBuoy
                | Self::ShorePowerPost
                | Self::ArrowBoard
                | Self::DentistChair
                | Self::CarCharger
                | Self::AdvertTotem
                | Self::GasLamp
                | Self::ClockTower
                | Self::PatioHeater
                | Self::BrickOven
                | Self::CampfireRing
                | Self::BirthdayCake
                | Self::HarborLight
                | Self::StoneLantern
                | Self::RoadLightTrailer
                | Self::DoubleStreetLamp
                | Self::GlobeStreetLamp
                | Self::PathLight
                | Self::SolarStreetLamp
                | Self::FloodlightMast
                | Self::PorchRoof
                | Self::BarberPole
                | Self::WallClockSign
                | Self::ChristmasTree
                | Self::HanukkahLamp
                | Self::CarvedPumpkin
                | Self::RemembranceAltar
                | Self::PhotoBooth
                | Self::PorchLanternPost
                | Self::GatePillar
                | Self::NeonOpenSign
                | Self::PaperLanternString
                | Self::WireReindeer
                | Self::PartyLights
                | Self::DanceLights
                | Self::PartyStage
                | Self::TrafficLight
                | Self::WalkSignal
                | Self::FlashingBeacon
                | Self::BallScoreboard
                | Self::BubblingCauldron
                | Self::LotLamp
                | Self::FuelPriceSign
                | Self::MessageBoard
                | Self::FilmLight
                | Self::SoftLight
                | Self::MakeupStation
                | Self::StageTruss
                | Self::OperatingLamp
                | Self::StudyBooth
                | Self::NailTable
                | Self::HeatLampPass
                | Self::TelevisionWall
                | Self::PinballMachine
                | Self::BackBar
                | Self::BeerFridge
                | Self::OneArmedBandit
                | Self::BulbArrowSign
                | Self::StringLightPosts
                | Self::TaxiwaySign
                | Self::ApronFloodlights
                | Self::SchoolMarquee
                | Self::EmergencySign
                | Self::FlameHeater
                | Self::GraveLanterns
                | Self::RoofLounge
                | Self::CandleAndWine
                | Self::TripodLamp
                | Self::PaperGlobeLamp
                | Self::MirrorBall
                | Self::NeonWave
                | Self::KaraokeCorner
                | Self::RoofAntennaMast
                | Self::RunwayEdgeLights
                | Self::TallTotemOfScreens
                | Self::ArrowAndBowlingPin
                | Self::MotelSign
                | Self::SpaceAgeDinerSign
                | Self::CarWashStarSign
                | Self::BoxForTickets
                | Self::BillsOfComingFilms
                | Self::LampThatSweepsTheSky
                | Self::RingTheBellTower
                | Self::SmallCarousel
                | Self::HutWithStripedRoof
                | Self::TentOfAFortuneTeller
                | Self::QuadOfTheLifeguards
                | Self::RadioMast
                | Self::IronCandleTree
                | Self::TableWithAFlame
                | Self::PoleOfRedLanterns
                | Self::SignalOfARailway
                | Self::LampMastOfAPort
        )
    }

    /// Whether what of it has the colour `face` gives light while it is lit, where `main` is
    /// the colour it was made in.
    pub fn shines(self, face: Color, main: Color) -> bool {
        match self {
            Self::TableLamp
            | Self::BedsideTable
            | Self::Sideboard
            | Self::TripodLamp
            | Self::PaperGlobeLamp => face == LAMPSHADE,
            // Their shades have the main colour, and nothing else of them has.
            Self::FloorLamp | Self::ArcLamp => face == main || face == GLOW,
            Self::Lantern => face == LANTERN_GLASS,
            Self::Candles | Self::BirthdayCake | Self::RoofLounge | Self::CandleAndWine => {
                face == CANDLE_FLAME
            }
            Self::CandleRack => face == FLAME,
            Self::FairStall | Self::BallLane | Self::ClawCase | Self::GopherGarden => {
                face == FAIR_BULB
            }
            Self::WallLamp
            | Self::DeskLamp
            | Self::ExamLamp
            | Self::LightTower
            | Self::HarborBuoy
            | Self::ShorePowerPost
            | Self::ArrowBoard
            | Self::DentistChair
            | Self::CarCharger
            | Self::AdvertTotem
            | Self::GasLamp
            | Self::ClockTower
            | Self::HarborLight
            | Self::StoneLantern
            | Self::RoadLightTrailer
            | Self::DoubleStreetLamp
            | Self::GlobeStreetLamp
            | Self::PathLight
            | Self::SolarStreetLamp
            | Self::FloodlightMast
            | Self::PorchRoof
            | Self::BarberPole
            | Self::WallClockSign
            | Self::ChristmasTree
            | Self::HanukkahLamp
            | Self::CarvedPumpkin
            | Self::RemembranceAltar
            | Self::PhotoBooth
            | Self::LotLamp
            | Self::FuelPriceSign
            | Self::MessageBoard
            | Self::FilmLight
            | Self::SoftLight
            | Self::MakeupStation
            | Self::OperatingLamp
            | Self::StudyBooth
            | Self::NailTable
            | Self::HeatLampPass
            | Self::PinballMachine
            | Self::BackBar
            | Self::BeerFridge
            | Self::OneArmedBandit
            | Self::BulbArrowSign
            | Self::StringLightPosts
            | Self::TaxiwaySign
            | Self::ApronFloodlights
            | Self::SchoolMarquee
            | Self::EmergencySign
            | Self::ArrowAndBowlingPin
            | Self::MotelSign
            | Self::SpaceAgeDinerSign
            | Self::CarWashStarSign
            | Self::BoxForTickets
            | Self::BillsOfComingFilms
            | Self::LampThatSweepsTheSky
            | Self::RingTheBellTower
            | Self::SmallCarousel
            | Self::HutWithStripedRoof
            | Self::TentOfAFortuneTeller
            | Self::QuadOfTheLifeguards => face == GLOW,
            Self::PorchLanternPost
            | Self::GatePillar
            | Self::GraveLanterns
            | Self::IronCandleTree
            | Self::PoleOfRedLanterns => face == LANTERN_GLASS,
            // Their lights have the main colour, and nothing else of them has.
            Self::NeonOpenSign | Self::PaperLanternString | Self::WireReindeer => face == main,
            Self::PartyLights | Self::DanceLights | Self::PartyStage => {
                PARTY_LIGHTS.contains(&face)
            }
            Self::TrafficLight
            | Self::RoofAntennaMast
            | Self::RadioMast
            | Self::SignalOfARailway => face == SIGNAL_RED,
            Self::WalkSignal => face == WALK_WHITE || face == SIGNAL_RED,
            Self::FlashingBeacon | Self::BallScoreboard => face == AMBER,
            Self::BubblingCauldron => face == BREW,
            Self::StageTruss | Self::MirrorBall | Self::NeonWave => PARTY_LIGHTS.contains(&face),
            Self::TelevisionWall | Self::TallTotemOfScreens => face == SCREEN,
            Self::KaraokeCorner => face == SCREEN || PARTY_LIGHTS.contains(&face),
            Self::RunwayEdgeLights | Self::LampMastOfAPort => face == GLOW || face == SIGNAL_RED,

            Self::LavaLamp => face == LAVA,
            Self::Fireplace
            | Self::WoodStove
            | Self::FirePit
            | Self::PatioHeater
            | Self::BrickOven
            | Self::CampfireRing
            | Self::FlameHeater
            | Self::TableWithAFlame => FIRE.contains(&face),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_of_a_lamp_shines_and_not_all_of_it() {
        let main = [0.1, 0.2, 0.6, 1.0];
        for prop in Prop::ALL {
            let solid = prop.solid(main);
            let lit = solid.colors.iter().filter(|it| prop.shines(**it, main));
            let (lit, all) = (lit.count(), solid.colors.len());
            assert_eq!(lit > 0, prop.has_lamp(), "{}", prop.word());
            assert!(lit < all, "{}", prop.word());
        }
    }
}
