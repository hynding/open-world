//! What the things that stand about can be used for, by kind and not by model: what one drinks
//! from, plays, trains on, reads or washes at.

use ow_props::Prop;

/// What somebody does with a thing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Use {
    /// Drinks from it.
    Drink,
    /// Helps themselves to something to eat or a hot drink.
    Eat,
    /// Buys something to eat from it, for coins.
    Snack,
    /// Plays a tune on it.
    Play,
    /// Rings it.
    Ring,
    /// Trains on it.
    Train,
    /// Jumps on it.
    Bounce,
    /// Reads what is in it or on it.
    Read,
    /// Washes at it.
    Wash,
    /// Gets warm and dry by it.
    Warm,
    /// Weighs themselves on it.
    Weigh,
    /// Asks it how much money they have.
    Bank,
    /// Switches it on to see what it does.
    Try,
}

impl Use {
    /// Every way there is.
    pub const ALL: [Self; 13] = [
        Self::Drink,
        Self::Eat,
        Self::Snack,
        Self::Play,
        Self::Ring,
        Self::Train,
        Self::Bounce,
        Self::Read,
        Self::Wash,
        Self::Warm,
        Self::Weigh,
        Self::Bank,
        Self::Try,
    ];

    /// Whether the thing needs power from the wall for it.
    pub fn needs_power(self) -> bool {
        matches!(self, Self::Snack | Self::Bank | Self::Try)
    }

    /// Whether it needs water from the mains.
    pub fn needs_water(self) -> bool {
        matches!(self, Self::Drink | Self::Wash)
    }
}

/// What a thing that looks like a model is good for, if it is for anything. Seats, games and
/// what has rules of its own are not among them.
pub fn use_of(prop: Prop) -> Option<Use> {
    use Prop as P;
    Some(match prop {
        P::WaterCooler | P::WaterRefillPost => Use::Drink,
        P::CoffeeStation
        | P::CornerWithCoffee
        | P::BreakfastBuffet
        | P::CrewFoodTable
        | P::DrinksTub => Use::Eat,
        P::SnackMachine => Use::Snack,
        P::Piano
        | P::GrandPiano
        | P::StreetPiano
        | P::ChurchOrgan
        | P::Harp
        | P::Cello
        | P::CornerForMusic
        | P::OneManBand => Use::Play,
        P::BellsToRingByHand | P::HarborBell | P::YardSchoolBell => Use::Ring,
        P::Treadmill
        | P::ExerciseBike
        | P::SpinBike
        | P::CrossTrainer
        | P::StairClimber
        | P::RowingMachine
        | P::WeightBench
        | P::SquatRack
        | P::CableMachine
        | P::LegPress
        | P::PunchingBag
        | P::PullUpFrame
        | P::BattleRopes
        | P::WeightRack
        | P::MedicineBalls
        | P::PushSled
        | P::JumpingBoxes
        | P::VaultingBox
        | P::SitUpBench
        | P::OutdoorRower
        | P::StretchPost
        | P::HighBars
        | P::ParallelBars
        | P::StepPosts => Use::Train,
        P::Trampoline | P::BounceNet | P::BounceCastle => Use::Bounce,
        P::Bookcase
        | P::OpenShelves
        | P::AtlasStand
        | P::NewspapersOnSticks
        | P::NoticeBoard
        | P::BoardOfColouredNotes
        | P::BrochureRack
        | P::CardCatalogue
        | P::WorldMap
        | P::GlobeOfTheNightSky
        | P::StoneTablet
        | P::BookTrolley
        | P::ModelTown
        | P::ModelOfAMountain
        | P::ParkMapStone
        | P::TrailMapBoard
        | P::MemorialWall => Use::Read,
        P::WashBasin
        | P::FootBathChair
        | P::OutdoorShower
        | P::FootWash
        | P::HorseWashPost
        | P::RainBarrel => Use::Wash,
        P::SaunaCabin | P::TowelWarmer | P::HairDryer | P::FlameHeater | P::BeachFireRing => {
            Use::Warm
        }
        P::HospitalScales | P::ScalesAndParcels | P::MarketScale => Use::Weigh,
        P::CashMachine => Use::Bank,
        P::Photocopier
        | P::PaperShredder
        | P::HomeOfficePrinterStand
        | P::CoinCounter
        | P::FilmReader
        | P::FirstComputers
        | P::PlanetariumProjector
        | P::WheelForSpinning
        | P::PottersWheel
        | P::MakerOfIce
        | P::PlayerWithAGreatHorn
        | P::WindMachine => Use::Try,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OutdoorKind;

    #[test]
    fn there_is_something_for_every_use_indoors_or_out() {
        let count = |wanted: Use| {
            let all = Prop::ALL.iter();
            all.filter(|prop| use_of(**prop) == Some(wanted)).count()
        };
        for one in Use::ALL {
            assert!(count(one) > 0, "{one:?}");
        }
        let outdoors = OutdoorKind::ALL.iter();
        let used = outdoors.filter(|kind| use_of(kind.model()).is_some());
        assert!(used.count() > 20);
    }

    #[test]
    fn nobody_needs_the_mains_to_ring_a_bell() {
        assert_eq!(use_of(Prop::HarborBell), Some(Use::Ring));
        assert!(!Use::Ring.needs_power() && !Use::Ring.needs_water());
        assert!(Use::Snack.needs_power() && Use::Drink.needs_water());
        assert_eq!(use_of(Prop::Rug), None);
    }
}
