//! What stands along a street: benches, bins, hydrants, letter boxes,
//! parking meters, bus shelters and stop signs.
//!
//! What the map knows of stands where the map has it. The rest is put where
//! a street of its kind would have it, the same for everybody who holds the
//! same tile.

use crate::lights::Clear;
use crate::mesh::{BuiltMesh, ROAD_LIFT_M, Site, linear, ring};
use crate::nearby::Nearby;
use crate::outdoors::OutdoorKind;
use crate::paint::{PAINT_FROM_LEVEL, PAVEMENT_DROP_M, RoadMark, pavement};
use crate::roof_things::roof_things;
use crate::street_room::StreetRoom;
use crate::terrace::{CANOPY_M, CHAIR_OUT_M, add_parasol, add_plants, cloth_of, flowers_of};
use crate::tile::{BuiltTile, GeoPoint, RoadKind};
use crate::trim::from_origin_m;
use crate::verge::stands_beside_m;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, SeededRng, Vec3, hypot};
use ow_props::{Bulk, Prop, Solid};
use std::f64::consts::PI;

/// The number of the first thing in a tile, more than there are street
/// lights in any.
const FIRST_NUMBER: u32 = 1 << 20;
/// The number of the first thing in a tile that the map knows of, more than
/// there are places for the others in any.
const FIRST_MAPPED_NUMBER: u32 = 1 << 21;
/// How near a road something on the map stands to face it, in metres.
const FACES_ROAD_M: f64 = 12.0;
/// How near a footpath's edge a thing with no road near faces it, in metres.
const FACES_PATH_M: f64 = 3.0;
/// How far from one on the map another of its kind may be made up, in
/// metres.
const NONE_MADE_UP_M: f64 = 120.0;
/// How far in from the kerb the middle of a thing stands, as a share of
/// the width of the pavement: in line with the street lights, with people
/// walking between them and the kerb.
const IN_FROM_KERB_SHARE: f64 = 0.72;
/// The nearest a thing stands to a road that crosses, in metres.
const CLEAR_OF_ROADS_M: f64 = 4.0;
/// The nearest a thing stands to a tree or a street light, in metres.
const CLEAR_OF_OTHERS_M: f64 = 1.6;
/// How far below the pavement a thing begins, in metres, so that none
/// floats on a slope.
const SUNK_M: f64 = 0.15;
/// The height of the middle of a stop sign and the radius of its plate,
/// in metres.
const SIGN_M: (f64, f64) = (2.3, 0.4);

/// How far a stop sign stands from the kerb of the street that crosses, in metres, so that it is
/// behind the round corner; and how much farther back than the line it stands for that at most,
/// and by how much at a time.
const SIGN_PAST_KERB_M: f64 = 1.6;
const SIGN_BACK_M: (f64, f64) = (8.0, 0.5);

/// How high a flagpole is, in metres.
pub const FLAGPOLE_M: f64 = 9.0;

/// How far from the middle of a picnic table the middle of a seat of it is, in metres.
pub const TABLE_SEAT_OUT_M: f64 = 0.68;

/// What is at least so long or wide, in metres, and weighs at least so much, in kilograms, is as
/// solid as it looks; anything else is a post.
const BULKY_M: f64 = 0.7;
const BULKY_KG: f64 = 16.0;
/// What is lower than this lies flat on the ground, in metres.
const FLAT_M: f64 = 0.09;
/// The part of a thing that has to give way for it to come off its fixings, as a share of what it
/// weighs, and the most of it, in kilograms: a bus shelter is mostly roof and glass on thin posts.
const FOOT_SHARE: f64 = 0.4;
const FOOT_MOST_KG: f64 = 70.0;
/// What is over this weight, in kilograms, stands by its weight too, and so much of that must
/// give way: a car goes through a hut of 900 kg from about 18 m/s and not through a tank.
const HEAVY_KG: f64 = 500.0;
const HEAVY_SHARE: f64 = 0.2;

/// The kinds of thing that stand along a street.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FittingKind {
    /// A seat with its back to the road's edge.
    Bench,
    /// A litter bin.
    Bin,
    /// A fire hydrant.
    Hydrant,
    /// A box to post letters in.
    LetterBox,
    /// A parking meter.
    Meter,
    /// A roof and a seat to wait for a bus under.
    BusShelter,
    /// The sign at a junction where cars must stop.
    StopSign,
    /// A sign on a post where a bus stops.
    BusStop,
    /// A fountain to drink from.
    Fountain,
    /// A hoop to lock a bicycle to.
    BicycleStand,
    /// The place on a track where a tram stops. Nothing is drawn there and
    /// nothing stands in the way: it is for whoever runs the trams.
    TramStop,
    /// The place on a track where trains with people stop, as [`FittingKind::TramStop`].
    TrainStop,
    /// The place beside a road where the gate stands that keeps cars off a railway they
    /// cross. Nothing is drawn there: it is for whoever runs the trains.
    CrossingGate,
    /// A place marked for helicopters to land, on the ground or on a roof. It
    /// lies flat and is drawn with the buildings.
    Helipad,
    /// A pump of a gas station, on its island.
    Pump,
    /// A pole with flags on it. The flags are not drawn with it, as they move.
    FlagPole,
    /// A post that keeps cars off a path.
    Bollard,
    /// A machine that sells cold drinks.
    VendingMachine,
    /// A board with a map or a notice for visitors.
    InformationBoard,
    /// A table with a seat fixed to it on either side.
    PicnicTable,
    /// A small table before a cafe with two chairs and a parasol.
    CafeTable,
    /// A box with flowers.
    Planter,
    /// Boxes that sell newspapers.
    NewsBoxes,
    /// A cabinet for whatever runs under the street.
    UtilityBox,
    /// Two bins side by side, one for bottles and paper.
    TwinBin,
    /// A clock on a pillar.
    StreetClock,
    /// A small house on a post with books anybody may take.
    BookHouse,
    /// The sign where cars give way without having to stop, as before a roundabout.
    GiveWaySign,
    /// A bin that presses what is thrown in, by the sun.
    SolarBin,
    /// A machine that sells tickets for parking.
    TicketMachine,
    /// A glazed booth with a telephone.
    PhoneBooth,
    /// A post with tools and a pump for bicycles.
    RepairPost,
    /// A post with bags for whoever walks a dog, and a bin.
    DogStation,
    /// Something in a yard, in a park or on a building site.
    Outdoor(OutdoorKind),
}

impl FittingKind {
    /// What people call it, in a few words of plain English.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bench => "bench",
            Self::Bin => "litter bin",
            Self::Hydrant => "hydrant",
            Self::LetterBox => "letter box",
            Self::Meter => "parking meter",
            Self::BusShelter => "bus shelter",
            Self::StopSign => "stop sign",
            Self::GiveWaySign => "give way sign",
            Self::BusStop => "bus stop",
            Self::Fountain => "drinking fountain",
            Self::BicycleStand => "bicycle stand",
            Self::TramStop => "tram stop",
            Self::TrainStop => "train stop",
            Self::CrossingGate => "level crossing gate",
            Self::Helipad => "helipad",
            Self::Pump => "gas pump",
            Self::FlagPole => "flagpole",
            Self::Bollard => "bollard",
            Self::VendingMachine => "vending machine",
            Self::InformationBoard => "information board",
            Self::PicnicTable => "picnic table",
            Self::CafeTable => "cafe table",
            Self::Planter => "flower box",
            Self::NewsBoxes => "newspaper boxes",
            Self::UtilityBox => "utility box",
            Self::TwinBin => "recycling bins",
            Self::StreetClock => "street clock",
            Self::BookHouse => "little library",
            Self::SolarBin => "solar bin",
            Self::TicketMachine => "ticket machine",
            Self::PhoneBooth => "phone booth",
            Self::RepairPost => "bicycle repair post",
            Self::DogStation => "dog station",
            Self::Outdoor(kind) => kind.name(),
        }
    }

    /// The colour most of it is, as sRGB.
    pub fn color(self) -> [u8; 3] {
        match self {
            Self::Hydrant => HYDRANT_YELLOW,
            Self::StopSign | Self::GiveWaySign => SIGN_RED,
            Self::BusStop => BLUE,
            Self::FlagPole => STEEL,
            Self::Outdoor(kind) => kind.color(),
            _ => blocks(self).first().map_or(IRON, |(_, _, color)| *color),
        }
    }

    /// Roughly what it weighs, in kilograms.
    pub fn mass_kg(self) -> f64 {
        match self {
            Self::Bench => 60.0,
            Self::Bin => 45.0,
            Self::Hydrant => 90.0,
            Self::LetterBox => 100.0,
            Self::Meter => 20.0,
            Self::BusShelter => 500.0,
            Self::StopSign | Self::GiveWaySign | Self::BicycleStand => 15.0,
            Self::BusStop => 25.0,
            Self::Fountain => 80.0,
            Self::Pump => 220.0,
            Self::FlagPole => 90.0,
            Self::Bollard => 40.0,
            Self::VendingMachine => 280.0,
            Self::InformationBoard => 60.0,
            Self::PicnicTable => 120.0,
            Self::CafeTable => 55.0,
            Self::Planter => 420.0,
            Self::NewsBoxes => 110.0,
            Self::UtilityBox => 180.0,
            Self::TwinBin => 90.0,
            Self::StreetClock => 260.0,
            Self::BookHouse => 35.0,
            Self::SolarBin => 130.0,
            Self::TicketMachine => 110.0,
            Self::PhoneBooth => 320.0,
            Self::RepairPost => 55.0,
            Self::DogStation => 30.0,
            Self::Outdoor(kind) => kind.mass_kg(),
            Self::TramStop | Self::TrainStop | Self::CrossingGate | Self::Helipad => 0.0,
        }
    }

    /// The length along the road, the width across it and the height of the
    /// space it takes up, in metres.
    pub fn size_m(self) -> (f64, f64, f64) {
        match self {
            Self::Bench => (1.7, 0.55, 0.85),
            Self::Bin => (0.55, 0.55, 0.95),
            Self::Hydrant => (0.34, 0.34, 0.75),
            Self::LetterBox => (0.55, 0.5, 1.25),
            Self::Meter => (0.18, 0.12, 1.4),
            Self::BusShelter => (3.4, 1.3, 2.5),
            // The plate is above whoever walks past.
            Self::StopSign | Self::GiveWaySign => (0.08, 0.08, SIGN_M.0 + SIGN_M.1),
            Self::BusStop => (0.1, 0.1, 2.75),
            Self::Fountain => (0.45, 0.45, 0.95),
            Self::BicycleStand => (0.75, 0.06, 0.85),
            Self::Pump => (0.95, 0.55, 2.0),
            Self::FlagPole => (0.16, 0.16, FLAGPOLE_M),
            Self::Bollard => (0.15, 0.15, 1.0),
            Self::VendingMachine => (0.95, 0.8, 1.85),
            Self::InformationBoard => (1.5, 0.14, 2.0),
            Self::PicnicTable => (1.8, 1.65, 0.76),
            Self::CafeTable => (1.0, 0.7, CANOPY_M.1),
            Self::Planter => (1.8, 0.7, 0.98),
            Self::NewsBoxes => (1.24, 0.42, 1.13),
            Self::UtilityBox => (1.04, 0.5, 1.29),
            Self::TwinBin => (1.04, 0.5, 1.09),
            Self::StreetClock => (0.4, 0.4, 3.63),
            Self::BookHouse => (0.6, 0.45, 1.7),
            Self::SolarBin => (0.62, 0.65, 1.3),
            Self::TicketMachine => (0.4, 0.34, 2.07),
            Self::PhoneBooth => (0.92, 0.92, 2.44),
            // Its handles are over whoever walks past.
            Self::RepairPost => (0.5, 0.42, 1.39),
            Self::DogStation => (0.36, 0.4, 1.8),
            Self::Outdoor(kind) => kind.size_m(),
            Self::TramStop | Self::TrainStop | Self::CrossingGate | Self::Helipad => {
                (0.0, 0.0, 0.0)
            }
        }
    }

    /// The whole of it as one part, in the main colour of its model.
    pub fn whole(self) -> FittingPart {
        let size_m = self.size_m();
        FittingPart {
            middle_m: (0.0, 0.0, size_m.2 * 0.5),
            size_m,
            color: self.model_color(),
            mass_kg: self.mass_kg(),
        }
    }

    /// What it comes apart into: the largest of the pieces it is put together from, at most
    /// `most`, and together as heavy as it is.
    pub fn parts(self, most: usize) -> Vec<FittingPart> {
        let volume_m3 = |(_, (long, deep, high), _): &&Block| long * deep * high;
        let mut pieces: Vec<&Block> = blocks(self).iter().collect();
        pieces.sort_by(|a, b| volume_m3(b).total_cmp(&volume_m3(a)));
        let all_m3: f64 = pieces.iter().map(volume_m3).sum();
        // What is painted on or let into something larger comes off with it.
        pieces.retain(|piece| volume_m3(piece) >= all_m3 * LEAST_PART);
        pieces.truncate(most.max(1));
        let left_m3: f64 = pieces.iter().map(volume_m3).sum();
        if pieces.is_empty() {
            let size_m = self.size_m();
            return vec![FittingPart {
                middle_m: (0.0, 0.0, size_m.2 * 0.5),
                size_m,
                color: self.color(),
                mass_kg: self.mass_kg(),
            }];
        }
        let part = |piece: &&Block| FittingPart {
            middle_m: piece.0,
            size_m: piece.1,
            color: piece.2,
            mass_kg: self.mass_kg() * volume_m3(piece) / left_m3.max(1e-9),
        };
        pieces.iter().map(part).collect()
    }

    /// The model it is drawn with from near by, if it has one, with its front the way the
    /// thing faces.
    pub fn model(self) -> Option<Prop> {
        Some(match self {
            Self::Bench => Prop::Bench,
            Self::Bin => Prop::LitterBin,
            Self::Hydrant => Prop::Hydrant,
            Self::LetterBox => Prop::LetterBox,
            Self::Meter => Prop::ParkingMeter,
            Self::BusShelter => Prop::BusShelter,
            Self::StopSign => Prop::StopSign,
            Self::GiveWaySign => Prop::GiveWaySign,
            Self::BusStop => Prop::BusStop,
            Self::Fountain => Prop::DrinkingFountain,
            Self::BicycleStand => Prop::BicycleStand,
            Self::Pump => Prop::FuelPump,
            Self::Bollard => Prop::Bollard,
            Self::VendingMachine => Prop::VendingMachine,
            Self::InformationBoard => Prop::InformationBoard,
            Self::PicnicTable => Prop::PicnicTable,
            Self::CafeTable => Prop::ParasolTable,
            Self::Planter => Prop::FlowerTrough,
            Self::NewsBoxes => Prop::NewsBoxes,
            Self::UtilityBox => Prop::UtilityBox,
            Self::TwinBin => Prop::TwinBin,
            Self::StreetClock => Prop::StreetClock,
            Self::BookHouse => Prop::BookHouse,
            Self::SolarBin => Prop::SolarBin,
            Self::TicketMachine => Prop::TicketMachine,
            Self::PhoneBooth => Prop::PhoneBooth,
            Self::RepairPost => Prop::RepairPost,
            Self::DogStation => Prop::DogStation,
            Self::Outdoor(kind) => kind.model(),
            Self::TramStop
            | Self::TrainStop
            | Self::CrossingGate
            | Self::Helipad
            | Self::FlagPole => return None,
        })
    }

    /// Whether it is large and heavy enough to be as solid as it looks. What is not is a round
    /// post to whoever comes up against it, or lies flat.
    pub fn is_large(self) -> bool {
        let (long_m, wide_m, _) = self.size_m();
        // Cars go in between the legs of a wash, which are known to the centimetre.
        !self.lies_flat()
            && self != Self::Outdoor(OutdoorKind::CarWashArch)
            && long_m.max(wide_m) >= BULKY_M
            && self.mass_kg() >= BULKY_KG
    }

    /// The boxes that are solid of it if it is large, each from the middle of its foot with its
    /// front towards -Z. Empty for what is all leaves. The first time anybody asks about a model
    /// it takes some milliseconds to work out.
    pub fn bulks(self) -> &'static [Bulk] {
        let model = self.model().filter(|_| self.is_large());
        model.map_or(&[], Prop::bulks)
    }

    /// Whether it is so low that feet and wheels go over it, like a star in the pavement.
    pub fn lies_flat(self) -> bool {
        let (_, _, high_m) = self.size_m();
        high_m > 0.0 && high_m < FLAT_M
    }

    /// The weight of what must give way for it to come down, in kilograms: it stands on bolts
    /// or thin legs, and the heavier it is the more of it must be broken.
    pub fn breaking_kg(self) -> f64 {
        let kg = self.mass_kg();
        (kg * FOOT_SHARE).min(FOOT_MOST_KG) + (kg - HEAVY_KG).max(0.0) * HEAVY_SHARE
    }

    /// How the one with this number in its tile looks from near by, if it has a model: that and
    /// its main colour, as sRGB. Some of a kind are of another make than the rest.
    pub fn look(self, number: u32) -> Option<(Prop, [u8; 3])> {
        const DOMES: [[u8; 3]; 3] = [GREEN, [86, 62, 44], [48, 62, 82]];
        let usual = (self.model()?, self.model_color());
        let mut rng = SeededRng::new(u64::from(number));
        let is_other = rng.next_f64() < OTHER_MAKES;
        Some(match self {
            Self::Bench if is_other => {
                if rng.next_f64() < 0.5 {
                    (Prop::SteelBench, IRON)
                } else {
                    (Prop::PlankBench, BLUE)
                }
            }
            Self::VendingMachine if is_other => (Prop::SnackMachine, SIGN_RED),
            Self::Bin if is_other => {
                let color = DOMES.get(rng.index(DOMES.len()));
                (Prop::DomeBin, color.copied().unwrap_or(GREEN))
            }
            Self::Planter => (Prop::FlowerTrough, flowers_of(number)),
            Self::CafeTable => (Prop::ParasolTable, cloth_of(number)),
            Self::Outdoor(kind) => (kind.model(), kind.color_of(number)),
            Self::BookHouse => {
                let color = DOORS.get(rng.index(DOORS.len()));
                (Prop::BookHouse, color.copied().unwrap_or(BLUE))
            }
            _ => usual,
        })
    }

    /// The main colour of its model, as sRGB.
    pub fn model_color(self) -> [u8; 3] {
        match self {
            // Most of a pump is white, and its sign has the colour of the brand.
            Self::Pump => SIGN_RED,
            Self::TwinBin => GREEN,
            _ => self.color(),
        }
    }

    /// Whether it comes off its foot in one piece when something knocks it down, rather than in
    /// boards, panes and legs.
    pub fn holds_together(self) -> bool {
        !matches!(
            self,
            Self::Bench
                | Self::BusShelter
                | Self::Pump
                | Self::InformationBoard
                | Self::PicnicTable
                | Self::FlagPole
                | Self::CafeTable
                | Self::PhoneBooth
        )
    }

    /// Whether it only marks a place, and nothing stands there.
    fn is_mark(self) -> bool {
        matches!(
            self,
            Self::TramStop | Self::TrainStop | Self::CrossingGate | Self::Helipad
        )
    }

    /// Whether it marks where a bus stops.
    fn is_bus_stop(self) -> bool {
        matches!(self, Self::BusStop | Self::BusShelter)
    }
}

/// One of the pieces that something along a street comes apart into, as a box.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FittingPart {
    /// Where its middle is, in metres the way the thing faces, to the right of that, and up
    /// from its foot.
    pub middle_m: (f64, f64, f64),
    /// Its length from left to right, its depth the way the thing faces and its height, in
    /// metres.
    pub size_m: (f64, f64, f64),
    /// Its colour, as sRGB.
    pub color: [u8; 3],
    /// What it weighs, in kilograms.
    pub mass_kg: f64,
}

/// How many of the benches and bins are of another make, as a share of them.
const OTHER_MAKES: f64 = 0.4;
/// The colours small houses for books are painted in, as sRGB.
const DOORS: [[u8; 3]; 4] = [[168, 52, 44], [44, 78, 128], [40, 92, 74], [208, 162, 70]];

/// The least share of all a thing is made of that comes off as a piece of its own.
const LEAST_PART: f64 = 0.02;

/// One thing that stands along a street.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fitting {
    /// Its number among what stands in its tile, whatever else is there: past those of the street
    /// lights, so that one list tells which of either are down.
    pub number: u32,
    /// What it is.
    pub kind: FittingKind,
    /// Where it stands.
    pub point: GeoPoint,
    /// The height of the pavement there as it is drawn, in metres above the
    /// ellipsoid.
    pub base_m: f32,
    /// The compass direction it faces, in radians clockwise from north:
    /// across the road, or for a stop sign toward the cars that come to it.
    pub heading_rad: f64,
}

/// How far apart things may stand along each side of a road, in metres, and
/// how likely each kind is where one may. What is left over is a gap.
fn along(kind: RoadKind) -> Option<(f64, &'static [(FittingKind, f64)])> {
    use FittingKind::{Bench, Bin, BusShelter, Hydrant, LetterBox, Meter, VendingMachine};
    use FittingKind::{BookHouse, NewsBoxes, StreetClock, TwinBin, UtilityBox};
    use FittingKind::{DogStation, Outdoor, PhoneBooth, RepairPost, SolarBin, TicketMachine};
    match kind {
        RoadKind::Major => Some((
            13.0,
            &[
                (Meter, 0.27),
                (Bin, 0.12),
                (Bench, 0.12),
                (Hydrant, 0.07),
                (LetterBox, 0.05),
                (BusShelter, 0.04),
                (VendingMachine, 0.03),
                (NewsBoxes, 0.04),
                (UtilityBox, 0.03),
                (TwinBin, 0.03),
                (StreetClock, 0.008),
                (SolarBin, 0.03),
                (TicketMachine, 0.025),
                (RepairPost, 0.012),
                (PhoneBooth, 0.004),
                (Outdoor(OutdoorKind::AdvertTotem), 0.012),
                (Outdoor(OutdoorKind::BikeShare), 0.012),
                (Outdoor(OutdoorKind::SortingBins), 0.008),
                (Outdoor(OutdoorKind::IronBench), 0.01),
                (Outdoor(OutdoorKind::HangingBaskets), 0.012),
                (Outdoor(OutdoorKind::WaterRefillPost), 0.006),
                (Outdoor(OutdoorKind::AgaveTrough), 0.006),
                (Outdoor(OutdoorKind::ClippedBoxPot), 0.008),
                (Outdoor(OutdoorKind::LavenderBox), 0.006),
                (Outdoor(OutdoorKind::BannerPost), 0.006),
                (Outdoor(OutdoorKind::WayPillar), 0.005),
                (Outdoor(OutdoorKind::ChargingBench), 0.004),
                (Outdoor(OutdoorKind::CabRankSign), 0.003),
                (Outdoor(OutdoorKind::ChainedPosts), 0.004),
                (Outdoor(OutdoorKind::BusBench), 0.02),
                (Outdoor(OutdoorKind::TelephoneCabinet), 0.006),
                (Outdoor(OutdoorKind::ParkingPlaceSign), 0.006),
                (Outdoor(OutdoorKind::StreetCleaningSign), 0.02),
                (Outdoor(OutdoorKind::PlanterBarrier), 0.004),
                (Outdoor(OutdoorKind::BikeRouteSign), 0.006),
                (Outdoor(OutdoorKind::TrashBagHeap), 0.006),
                (Outdoor(OutdoorKind::ScatteredLitter), 0.008),
                (Outdoor(OutdoorKind::FreeStuffBox), 0.002),
                (Outdoor(OutdoorKind::TippedBin), 0.002),
                (Outdoor(OutdoorKind::BucketDrums), 0.002),
                (Outdoor(OutdoorKind::OneManBand), 0.002),
                (Outdoor(OutdoorKind::FallenScooters), 0.006),
                (Outdoor(OutdoorKind::BikeLockedToPost), 0.012),
                (Outdoor(OutdoorKind::FlattenedCans), 0.004),
                (Outdoor(OutdoorKind::OldNewspapersBlown), 0.004),
                (Outdoor(OutdoorKind::LostCatPoster), 0.004),
                (Outdoor(OutdoorKind::BrokenGlass), 0.003),
                (Outdoor(OutdoorKind::LostGloveOnPost), 0.002),
                (Outdoor(OutdoorKind::WhiteGhostBike), 0.0015),
                (Outdoor(OutdoorKind::RoadsideMemorial), 0.0015),
                (Outdoor(OutdoorKind::DroppedIceCream), 0.002),
                (Outdoor(OutdoorKind::LostUmbrella), 0.002),
                (Outdoor(OutdoorKind::PoliceTape), 0.001),
            ],
        )),
        RoadKind::Minor => Some((
            17.0,
            &[
                (Meter, 0.22),
                (Bin, 0.1),
                (Bench, 0.07),
                (Hydrant, 0.08),
                (LetterBox, 0.05),
                (NewsBoxes, 0.03),
                (UtilityBox, 0.03),
                (TwinBin, 0.03),
                (SolarBin, 0.03),
                (TicketMachine, 0.03),
                (DogStation, 0.02),
                (RepairPost, 0.012),
                (PhoneBooth, 0.004),
                (Outdoor(OutdoorKind::BikeShare), 0.01),
                (Outdoor(OutdoorKind::IronBench), 0.01),
                (Outdoor(OutdoorKind::HangingBaskets), 0.01),
                (Outdoor(OutdoorKind::PottedOlive), 0.01),
                (Outdoor(OutdoorKind::LavenderBox), 0.012),
                (Outdoor(OutdoorKind::ClippedBoxPot), 0.01),
                (Outdoor(OutdoorKind::AgaveTrough), 0.008),
                (Outdoor(OutdoorKind::SortingBins), 0.006),
                (Outdoor(OutdoorKind::WaterRefillPost), 0.005),
                (Outdoor(OutdoorKind::BikePump), 0.005),
                (Outdoor(OutdoorKind::ChainedPosts), 0.008),
                (Outdoor(OutdoorKind::SpeedDisplay), 0.006),
                (Outdoor(OutdoorKind::CornerMirror), 0.004),
                (Outdoor(OutdoorKind::BusBench), 0.01),
                (Outdoor(OutdoorKind::TelephoneCabinet), 0.008),
                (Outdoor(OutdoorKind::ParkingPlaceSign), 0.006),
                (Outdoor(OutdoorKind::StreetCleaningSign), 0.03),
                (Outdoor(OutdoorKind::DisabledParkingSign), 0.01),
                (Outdoor(OutdoorKind::BikeRouteSign), 0.008),
                (Outdoor(OutdoorKind::TrashBagHeap), 0.008),
                (Outdoor(OutdoorKind::CardboardHeap), 0.006),
                (Outdoor(OutdoorKind::ScatteredLitter), 0.01),
                (Outdoor(OutdoorKind::CurbSofa), 0.003),
                (Outdoor(OutdoorKind::EmptyBottles), 0.003),
                (Outdoor(OutdoorKind::FreeStuffBox), 0.005),
                (Outdoor(OutdoorKind::TippedBin), 0.003),
                (Outdoor(OutdoorKind::FallenScooters), 0.006),
                (Outdoor(OutdoorKind::BikeLockedToPost), 0.014),
                (Outdoor(OutdoorKind::FlattenedCans), 0.005),
                (Outdoor(OutdoorKind::OldNewspapersBlown), 0.005),
                (Outdoor(OutdoorKind::LostCatPoster), 0.007),
                (Outdoor(OutdoorKind::BrokenGlass), 0.004),
                (Outdoor(OutdoorKind::LostGloveOnPost), 0.003),
                (Outdoor(OutdoorKind::WhiteGhostBike), 0.0015),
                (Outdoor(OutdoorKind::SpilledGroceries), 0.002),
                (Outdoor(OutdoorKind::DroppedIceCream), 0.002),
                (Outdoor(OutdoorKind::LostShoe), 0.002),
                (Outdoor(OutdoorKind::PileOfMoveOutStuff), 0.002),
            ],
        )),
        RoadKind::Residential => Some((
            38.0,
            &[
                (Hydrant, 0.22),
                (LetterBox, 0.05),
                (UtilityBox, 0.05),
                (BookHouse, 0.05),
                (DogStation, 0.05),
                (Outdoor(OutdoorKind::SpeedDisplay), 0.006),
                (Outdoor(OutdoorKind::CornerMirror), 0.006),
                (Outdoor(OutdoorKind::CurbMailbox), 0.14),
                (Outdoor(OutdoorKind::BrickMailbox), 0.03),
                (Outdoor(OutdoorKind::StreetCleaningSign), 0.05),
                (Outdoor(OutdoorKind::GroundTransformer), 0.012),
                (Outdoor(OutdoorKind::WaterValves), 0.01),
                (Outdoor(OutdoorKind::TelephoneCabinet), 0.01),
                (Outdoor(OutdoorKind::YardWasteBags), 0.03),
                (Outdoor(OutdoorKind::TrashBagHeap), 0.01),
                (Outdoor(OutdoorKind::FreeStuffBox), 0.014),
                (Outdoor(OutdoorKind::CurbSofa), 0.01),
                (Outdoor(OutdoorKind::OldMattress), 0.008),
                (Outdoor(OutdoorKind::OldTelevision), 0.006),
                (Outdoor(OutdoorKind::OldFridge), 0.004),
                (Outdoor(OutdoorKind::BrokenChair), 0.005),
                (Outdoor(OutdoorKind::MovingBoxes), 0.006),
                (Outdoor(OutdoorKind::RolledCarpet), 0.004),
                (Outdoor(OutdoorKind::OldToilet), 0.003),
                (Outdoor(OutdoorKind::SweptLeaves), 0.015),
                (Outdoor(OutdoorKind::LostCatPoster), 0.014),
                (Outdoor(OutdoorKind::BikeLockedToPost), 0.014),
                (Outdoor(OutdoorKind::PileOfMoveOutStuff), 0.008),
                (Outdoor(OutdoorKind::YardSaleSign), 0.008),
                (Outdoor(OutdoorKind::FallenScooters), 0.006),
                (Outdoor(OutdoorKind::FlattenedCans), 0.005),
                (Outdoor(OutdoorKind::LostShoe), 0.003),
                (Outdoor(OutdoorKind::SpilledGroceries), 0.003),
                (Outdoor(OutdoorKind::LostGloveOnPost), 0.004),
                (Outdoor(OutdoorKind::OldNewspapersBlown), 0.004),
            ],
        )),
        RoadKind::Motorway
        | RoadKind::Service
        | RoadKind::Path
        | RoadKind::Rail
        | RoadKind::Runway => None,
    }
}

fn pick(kinds: &[(FittingKind, f64)], mut drawn: f64) -> Option<FittingKind> {
    for (kind, share) in kinds {
        if drawn < *share {
            return Some(*kind);
        }
        drawn -= share;
    }
    None
}

/// What stands along the streets of a tile. `marks` are the ends of roads
/// where cars stop; those with no lights have a sign. A tile coarser than
/// level 15 has nothing.
pub fn fittings(tile: &BuiltTile, marks: &[RoadMark]) -> Vec<Fitting> {
    fittings_in(tile, marks, &StreetRoom::default())
}

/// The [`fittings`] of a tile, with what is known of its streets.
pub fn fittings_in(tile: &BuiltTile, marks: &[RoadMark], room: &StreetRoom) -> Vec<Fitting> {
    if tile.id.level < PAINT_FROM_LEVEL {
        return Vec::new();
    }
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let point_at = |at: (f64, f64)| {
        let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
        GeoPoint::new(
            foot.longitude_rad.to_degrees(),
            foot.latitude_rad.to_degrees(),
        )
    };
    let clear = room.clear(tile);
    let mut taken: Vec<(f64, f64)> = room
        .lights(tile)
        .iter()
        .map(|light| local(light.point))
        .collect();
    let mut found = mapped(tile, clear, &local, &point_at);
    taken.extend(found.iter().map(|thing| local(thing.point)));
    let known: Vec<(FittingKind, (f64, f64))> = tile
        .standing
        .iter()
        .map(|thing| (thing.kind, local(thing.point)))
        .collect();
    // Whether the map has shown where things of a kind are about here.
    let shown = |kind: FittingKind, at: (f64, f64)| {
        known.iter().any(|(other, there)| {
            (kind.is_bus_stop() && other.is_bus_stop())
                || (kind == *other && hypot(there.0 - at.0, there.1 - at.1) < NONE_MADE_UP_M)
        })
    };
    // Counted for every place there might be something, so that a thing's
    // number does not hang on what is in the way of others.
    let mut number_of_next = FIRST_NUMBER;
    let mut next_number = || {
        number_of_next += 1;
        number_of_next - 1
    };
    let seed = (u64::from(tile.id.x) << 32) | u64::from(tile.id.y);
    let lines: Vec<Vec<(f64, f64)>> = (tile.roads.iter())
        .map(|road| road.points.iter().map(|p| local(p.point)).collect())
        .collect();
    for (number, (road, line)) in tile.roads.iter().zip(&lines).enumerate() {
        if road.round.is_some() {
            continue;
        }
        let (Some(beside_m), Some((every_m, kinds))) = (
            stands_beside_m(road.kind, IN_FROM_KERB_SHARE),
            along(road.kind),
        ) else {
            continue;
        };
        let out_m = f64::from(road.width_m) * 0.5 + beside_m;
        let lengths: Vec<f64> = line
            .windows(2)
            .map(|pair| match pair {
                [a, b] => hypot(b.0 - a.0, b.1 - a.1),
                _ => 0.0,
            })
            .collect();
        let length_m: f64 = lengths.iter().sum();
        // The place `along_m` metres along the road and `out_m` to its
        // left, with the way the road runs there and its height.
        let place = |along_m: f64, out_m: f64| {
            let mut left_m = along_m;
            for (stretch, (ends, length)) in line.windows(2).zip(&lengths).enumerate() {
                let [a, b] = ends else { continue };
                if left_m <= *length && *length > 0.0 {
                    let share = left_m / length;
                    let way = ((b.0 - a.0) / length, (b.1 - a.1) / length);
                    let at = (
                        a.0 + way.0 * left_m - way.1 * out_m,
                        a.1 + way.1 * left_m + way.0 * out_m,
                    );
                    let height_m = road.surface_m(stretch, share, out_m) as f32;
                    return Some((at, way, height_m));
                }
                left_m -= length;
            }
            None
        };
        let base = |height_m: f32| height_m + (ROAD_LIFT_M - PAVEMENT_DROP_M) as f32;
        // Whether a place is on another street or in the bend of the kerb into it.
        let is_in_a_bend = |at: (f64, f64)| {
            let others = lines.iter().zip(&tile.roads).enumerate();
            others
                .filter(|(other, _)| *other != number)
                .any(|(_, (line, road))| {
                    let Some((_, begins_m)) = pavement(road.kind) else {
                        return false;
                    };
                    let off = |place: &(f64, f64)| (place.0 - at.0, place.1 - at.1);
                    let reach_m = f64::from(road.width_m) * 0.5 + begins_m + SIGN_PAST_KERB_M;
                    line.windows(2).any(
                        |pair| matches!(pair, [a, b] if from_origin_m(off(a), off(b)) < reach_m),
                    )
                })
        };
        for mark in marks.iter().filter(|m| m.road == number && !m.crossing) {
            let its_number = next_number();
            if mark.back_m * 2.0 > length_m {
                continue;
            }
            // On the right of whoever comes to the junction.
            let side = if mark.at_end { -1.0 } else { 1.0 };
            let stands = |more_m: f64| {
                let back_m = mark.back_m + more_m;
                let along_m = if mark.at_end {
                    length_m - back_m
                } else {
                    back_m
                };
                place(along_m, out_m * side)
            };
            let (most_m, step_m) = SIGN_BACK_M;
            let steps = (most_m.min(length_m * 0.5 - mark.back_m) / step_m) as u32;
            let behind = (0..=steps)
                .filter_map(|step| stands(f64::from(step) * step_m))
                .find(|(at, ..)| !is_in_a_bend(*at));
            if let Some((at, way, height_m)) = behind.or_else(|| stands(0.0))
                && clear.with_room(at, Some(number), 0.0, 0.5)
            {
                taken.push(at);
                found.push(Fitting {
                    number: its_number,
                    kind: if mark.gives_way {
                        FittingKind::GiveWaySign
                    } else {
                        FittingKind::StopSign
                    },
                    point: point_at(at),
                    base_m: base(height_m),
                    heading_rad: (way.0 * side).atan2(way.1 * side),
                });
            }
        }
        let mut rng = SeededRng::new(seed).fork(number as u64 + 1);
        for side in [-1.0, 1.0] {
            let mut along_m = every_m * rng.range(0.3, 0.7);
            while along_m < length_m {
                let its_number = next_number();
                let kind = pick(kinds, rng.next_f64());
                let here = place(along_m, out_m * side);
                along_m += every_m * rng.range(0.8, 1.2);
                let (Some(kind), Some((at, way, height_m))) = (kind, here) else {
                    continue;
                };
                if shown(kind, at) {
                    continue;
                }
                let room_m = CLEAR_OF_OTHERS_M + kind.size_m().0 * 0.5;
                let alone = taken
                    .iter()
                    .all(|other| hypot(other.0 - at.0, other.1 - at.1) > room_m);
                if alone && clear.with_room(at, Some(number), CLEAR_OF_ROADS_M, room_m) {
                    taken.push(at);
                    found.push(Fitting {
                        number: its_number,
                        kind,
                        point: point_at(at),
                        base_m: base(height_m),
                        heading_rad: (way.1 * side).atan2(-way.0 * side),
                    });
                }
            }
        }
    }
    found.extend(roof_things(tile));
    found
}

/// What the map knows to stand in a tile. What it has in the road or on the
/// pavement goes in line with the rest of what is on the pavement, and faces
/// the road; what it has inside a building or a tree is left out.
fn mapped(
    tile: &BuiltTile,
    clear: &Clear,
    local: &dyn Fn(GeoPoint) -> (f64, f64),
    point_at: &dyn Fn((f64, f64)) -> GeoPoint,
) -> Vec<Fitting> {
    let mut found: Vec<Fitting> = Vec::new();
    for (thing, number) in tile.standing.iter().zip(FIRST_MAPPED_NUMBER..) {
        if thing.kind.is_mark() {
            continue;
        }
        let at = local(thing.point);
        if let Some(heading_rad) = thing.heading_rad {
            // Whoever put it there has looked that it has room.
            found.push(Fitting {
                number,
                kind: thing.kind,
                point: thing.point,
                base_m: thing.base_m,
                heading_rad,
            });
            continue;
        }
        let turn = SeededRng::new(u64::from(number)).range(0.0, 2.0 * PI);
        let (mut at, mut base_m, mut heading_rad) = (at, thing.base_m, turn);
        let near = nearest(tile, thing.point, local, FACES_ROAD_M, |kind| {
            along(kind).is_some()
        });
        if near.is_none()
            && let Some(path) = nearest(tile, thing.point, local, FACES_PATH_M, |k| {
                k == RoadKind::Path
            })
        {
            heading_rad = path.side.0.atan2(path.side.1) + PI;
        }
        if let Some(near) = &near {
            heading_rad = near.side.0.atan2(near.side.1) + PI;
            if let Some((wide_m, begins_m)) = near.pavement
                && near.away_m < near.half_m + begins_m + wide_m
            {
                let out_m = near.half_m + near.stands_m;
                at = (
                    near.foot.0 + near.side.0 * out_m,
                    near.foot.1 + near.side.1 * out_m,
                );
                base_m = near.surface_m(out_m) + (ROAD_LIFT_M - PAVEMENT_DROP_M) as f32;
            }
        }
        let room_m = thing.kind.size_m().0 * 0.5;
        let alone = found.iter().all(|other| {
            let there = local(other.point);
            hypot(there.0 - at.0, there.1 - at.1) > room_m + other.kind.size_m().0 * 0.5
        });
        // Pumps have a roof over them, which is no building they are in.
        let has_room = thing.kind == FittingKind::Pump
            || clear.with_room(at, near.map(|near| near.number), 0.0, room_m);
        if alone && has_room {
            found.push(Fitting {
                number,
                kind: thing.kind,
                point: point_at(at),
                base_m,
                heading_rad,
            });
        }
    }
    found
}

/// The road nearest a place.
pub(crate) struct NearRoad {
    /// Its number in the tile.
    pub(crate) number: usize,
    /// How far its line is, in metres.
    away_m: f64,
    /// The nearest place on its line, in metres east and north.
    pub(crate) foot: (f64, f64),
    /// The way from there to the place, east and north, one metre long.
    pub(crate) side: (f64, f64),
    /// The height of the road there, in metres.
    height_m: f32,
    /// How much its surface rises toward the place, as metres up for each metre.
    rises: f32,
    /// Half its width, in metres.
    half_m: f64,
    /// Its pavement, if it has one.
    pavement: Option<(f64, f64)>,
    /// How far from its edge what stands there stands, in metres.
    stands_m: f64,
}

impl NearRoad {
    /// How high its surface is, or that of its pavement, so many metres from its line toward
    /// the place, in metres.
    pub(crate) fn surface_m(&self, out_m: f64) -> f32 {
        self.height_m + self.rises * out_m as f32
    }

    /// How high the surface is where it is nearest to the place, in metres.
    pub(crate) fn edge_m(&self) -> f32 {
        let beside_m = self
            .pavement
            .map_or(0.0, |(wide_m, begins_m)| wide_m + begins_m);
        self.surface_m(self.away_m.min(self.half_m + beside_m))
    }
}

/// The road of a kind that `is_meant` nearest to a place, by its edge, if one is within so
/// many metres of it. `local` gives places in metres east and north.
pub(crate) fn nearest(
    tile: &BuiltTile,
    point: GeoPoint,
    local: &dyn Fn(GeoPoint) -> (f64, f64),
    within_m: f64,
    is_meant: impl Fn(RoadKind) -> bool,
) -> Option<NearRoad> {
    let at = local(point);
    let widest_m = tile.roads.iter().map(|road| road.width_m);
    let widest_m = f64::from(widest_m.fold(0.0, f32::max));
    let on_map = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
    let nearby = Nearby::new(on_map, within_m + widest_m * 0.5);
    let mut best: Option<NearRoad> = None;
    let roads = tile.roads.iter().enumerate();
    for (number, road) in roads.filter(|(_, road)| is_meant(road.kind)) {
        let half_m = f64::from(road.width_m) * 0.5;
        for (stretch, pair) in road.points.windows(2).enumerate() {
            let [from, to] = pair else { continue };
            if !nearby.may_meet([&from.point, &to.point]) {
                continue;
            }
            let (a, b) = (local(from.point), local(to.point));
            let way = (b.0 - a.0, b.1 - a.1);
            let length_m = hypot(way.0, way.1);
            if length_m <= 0.0 {
                continue;
            }
            let share = (((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1) / (length_m * length_m))
                .clamp(0.0, 1.0);
            let foot = (a.0 + way.0 * share, a.1 + way.1 * share);
            let out = (at.0 - foot.0, at.1 - foot.1);
            let away_m = hypot(out.0, out.1);
            let edge_m = away_m - half_m;
            if edge_m > within_m || best.as_ref().is_some_and(|b| b.away_m - b.half_m <= edge_m) {
                continue;
            }
            // On the line itself, the right of the way it runs.
            let side = if away_m > 1e-3 {
                (out.0 / away_m, out.1 / away_m)
            } else {
                (way.1 / length_m, -way.0 / length_m)
            };
            let left = (side.1 * way.0 - side.0 * way.1) / length_m;
            let height_m = road.surface_m(stretch, share, 0.0);
            best = Some(NearRoad {
                number,
                away_m,
                foot,
                side,
                height_m: height_m as f32,
                rises: (road.surface_m(stretch, share, left) - height_m) as f32,
                half_m,
                pavement: pavement(road.kind),
                stands_m: stands_beside_m(road.kind, IN_FROM_KERB_SHARE).unwrap_or(0.0),
            });
        }
    }
    best
}

/// A box by its middle: metres out along the way a thing faces, metres to
/// the right of it and metres up, with its length across that way, its
/// depth along it and its height, in metres, and its colour as sRGB.
pub(crate) type Block = ((f64, f64, f64), (f64, f64, f64), [u8; 3]);

const TIMBER: [u8; 3] = [128, 92, 60];
const IRON: [u8; 3] = [54, 58, 60];
const STEEL: [u8; 3] = [140, 146, 150];
const GREEN: [u8; 3] = [44, 74, 58];
const BLUE: [u8; 3] = [36, 66, 128];
const GLASS: [u8; 3] = [132, 156, 164];

/// The island a pump stands on, its case and its face, as sRGB.
const CONCRETE: [u8; 3] = [170, 168, 162];
const PUMP_WHITE: [u8; 3] = [226, 226, 222];
const PUMP_DARK: [u8; 3] = [40, 42, 46];
/// The box flowers stand in.
const TERRACOTTA: [u8; 3] = [158, 124, 98];

/// The boxes a thing is made of.
fn blocks(kind: FittingKind) -> &'static [Block] {
    match kind {
        FittingKind::Outdoor(kind) => kind.blocks(),
        FittingKind::Bench => &[
            ((0.0, 0.0, 0.44), (1.7, 0.45, 0.06), TIMBER),
            ((-0.22, 0.0, 0.7), (1.7, 0.05, 0.3), TIMBER),
            ((0.0, -0.65, 0.14), (0.07, 0.42, 0.58), IRON),
            ((0.0, 0.65, 0.14), (0.07, 0.42, 0.58), IRON),
        ],
        FittingKind::Bin => &[
            ((0.0, 0.0, 0.36), (0.5, 0.5, 1.02), GREEN),
            ((0.0, 0.0, 0.91), (0.56, 0.56, 0.08), IRON),
        ],
        FittingKind::LetterBox => &[
            ((0.0, 0.0, 0.58), (0.52, 0.48, 1.0), BLUE),
            ((0.0, 0.0, 1.14), (0.44, 0.4, 0.14), BLUE),
            ((0.0, 0.0, 0.0), (0.4, 0.36, 0.3), IRON),
        ],
        FittingKind::Meter => &[
            ((0.0, 0.0, 0.5), (0.05, 0.05, 1.3), STEEL),
            ((0.0, 0.0, 1.27), (0.18, 0.12, 0.28), IRON),
        ],
        FittingKind::BusShelter => &[
            ((0.0, 0.0, 2.45), (3.4, 1.4, 0.1), IRON),
            ((-0.6, 0.0, 1.2), (3.3, 0.05, 2.1), GLASS),
            ((-0.6, -1.65, 1.1), (0.08, 0.08, 2.5), STEEL),
            ((-0.6, 1.65, 1.1), (0.08, 0.08, 2.5), STEEL),
            ((-0.3, 0.0, 0.45), (2.4, 0.4, 0.06), TIMBER),
            ((-0.3, -1.0, 0.15), (0.06, 0.3, 0.6), IRON),
            ((-0.3, 1.0, 0.15), (0.06, 0.3, 0.6), IRON),
        ],
        FittingKind::StopSign | FittingKind::GiveWaySign => {
            &[((0.0, 0.0, 1.2), (0.06, 0.06, 2.7), STEEL)]
        }
        FittingKind::Hydrant
        | FittingKind::TramStop
        | FittingKind::TrainStop
        | FittingKind::CrossingGate
        | FittingKind::Helipad
        | FittingKind::FlagPole => &[],
        FittingKind::BusStop => &[
            ((0.0, 0.0, 1.3), (0.06, 0.06, 2.9), STEEL),
            ((0.0, -0.24, 2.4), (0.42, 0.03, 0.55), BLUE),
        ],
        FittingKind::Fountain => &[
            ((0.0, 0.0, 0.35), (0.28, 0.28, 1.0), STEEL),
            ((0.0, 0.0, 0.9), (0.45, 0.4, 0.1), STEEL),
        ],
        FittingKind::Pump => &[
            ((0.0, 0.0, 0.0), (2.6, 1.1, 0.3), CONCRETE),
            ((0.0, 0.0, 1.0), (0.9, 0.5, 1.8), PUMP_WHITE),
            ((0.0, 0.0, 1.62), (0.7, 0.53, 0.4), PUMP_DARK),
            ((0.0, 0.0, 0.95), (0.62, 0.53, 0.3), SIGN_RED),
            ((0.0, 0.56, 1.05), (0.1, 0.16, 0.5), PUMP_DARK),
            ((0.0, -0.56, 1.05), (0.1, 0.16, 0.5), PUMP_DARK),
            ((0.0, 1.15, 0.6), (0.14, 0.14, 1.0), HYDRANT_YELLOW),
            ((0.0, -1.15, 0.6), (0.14, 0.14, 1.0), HYDRANT_YELLOW),
        ],
        FittingKind::Bollard => &[
            ((0.0, 0.0, 0.4), (0.13, 0.13, 1.1), SIGN_YELLOW),
            ((0.0, 0.0, 0.8), (0.14, 0.14, 0.1), SIGN_WHITE),
        ],
        FittingKind::VendingMachine => &[
            ((0.0, 0.0, 0.85), (0.95, 0.76, 2.0), MACHINE_BLUE),
            // The picture on its front, the window with what there is, and the buttons.
            ((0.36, -0.14, 1.12), (0.58, 0.06, 1.2), GLASS),
            ((0.375, -0.14, 1.55), (0.5, 0.06, 0.16), SIGN_RED),
            ((0.375, -0.14, 1.3), (0.5, 0.06, 0.16), HYDRANT_YELLOW),
            ((0.375, -0.14, 1.05), (0.5, 0.06, 0.16), GREEN),
            ((0.375, -0.14, 0.8), (0.5, 0.06, 0.16), SIGN_WHITE),
            ((0.36, 0.32, 1.25), (0.2, 0.06, 0.5), PUMP_DARK),
            ((0.36, -0.14, 0.3), (0.58, 0.06, 0.2), PUMP_DARK),
        ],
        FittingKind::InformationBoard => &[
            ((0.0, -0.68, 0.9), (0.1, 0.1, 2.1), TIMBER),
            ((0.0, 0.68, 0.9), (0.1, 0.1, 2.1), TIMBER),
            ((0.0, 0.0, 1.3), (1.26, 0.06, 0.9), GREEN),
            ((0.02, 0.0, 1.27), (1.1, 0.06, 0.7), SIGN_WHITE),
            ((0.03, -0.2, 1.22), (0.6, 0.06, 0.5), MAP_GREEN),
            ((0.035, 0.32, 1.34), (0.3, 0.06, 0.06), PUMP_DARK),
            ((0.035, 0.32, 1.2), (0.3, 0.06, 0.03), PUMP_DARK),
            ((0.035, 0.32, 1.1), (0.3, 0.06, 0.03), PUMP_DARK),
            ((0.0, 0.0, 2.0), (1.6, 0.4, 0.06), TIMBER),
        ],
        FittingKind::PicnicTable => &[
            ((0.0, 0.0, 0.73), (1.8, 0.72, 0.06), TIMBER),
            ((TABLE_SEAT_OUT_M, 0.0, 0.43), (1.8, 0.28, 0.05), TIMBER),
            ((-TABLE_SEAT_OUT_M, 0.0, 0.43), (1.8, 0.28, 0.05), TIMBER),
            ((0.0, -0.6, 0.37), (0.08, 1.5, 0.07), IRON),
            ((0.0, 0.6, 0.37), (0.08, 1.5, 0.07), IRON),
            ((0.0, -0.6, 0.27), (0.08, 0.1, 0.86), IRON),
            ((0.0, 0.6, 0.27), (0.08, 0.1, 0.86), IRON),
            ((TABLE_SEAT_OUT_M, -0.6, 0.13), (0.08, 0.08, 0.56), IRON),
            ((TABLE_SEAT_OUT_M, 0.6, 0.13), (0.08, 0.08, 0.56), IRON),
            ((-TABLE_SEAT_OUT_M, -0.6, 0.13), (0.08, 0.08, 0.56), IRON),
            ((-TABLE_SEAT_OUT_M, 0.6, 0.13), (0.08, 0.08, 0.56), IRON),
        ],
        FittingKind::CafeTable => &[
            ((0.0, 0.0, 0.73), (0.64, 0.64, 0.04), TIMBER),
            ((0.0, 0.0, 1.17), (0.05, 0.05, 2.68), STEEL),
            ((0.0, 0.0, 0.0), (0.46, 0.46, 0.12), IRON),
            ((0.0, CHAIR_OUT_M, 0.44), (0.42, 0.42, 0.04), TIMBER),
            ((0.0, -CHAIR_OUT_M, 0.44), (0.42, 0.42, 0.04), TIMBER),
            ((0.0, CHAIR_OUT_M + 0.2, 0.74), (0.04, 0.4, 0.24), TIMBER),
            ((0.0, -CHAIR_OUT_M - 0.2, 0.74), (0.04, 0.4, 0.24), TIMBER),
            ((-0.18, CHAIR_OUT_M + 0.2, 0.36), (0.035, 0.035, 1.02), IRON),
            ((0.18, CHAIR_OUT_M + 0.2, 0.36), (0.035, 0.035, 1.02), IRON),
            (
                (-0.18, -CHAIR_OUT_M - 0.2, 0.36),
                (0.035, 0.035, 1.02),
                IRON,
            ),
            ((0.18, -CHAIR_OUT_M - 0.2, 0.36), (0.035, 0.035, 1.02), IRON),
            (
                (-0.18, CHAIR_OUT_M - 0.18, 0.14),
                (0.035, 0.035, 0.58),
                IRON,
            ),
            ((0.18, CHAIR_OUT_M - 0.18, 0.14), (0.035, 0.035, 0.58), IRON),
            (
                (-0.18, 0.18 - CHAIR_OUT_M, 0.14),
                (0.035, 0.035, 0.58),
                IRON,
            ),
            ((0.18, 0.18 - CHAIR_OUT_M, 0.14), (0.035, 0.035, 0.58), IRON),
        ],
        FittingKind::Planter => &[
            ((0.0, 0.0, 0.2), (1.8, 0.7, 0.7), TERRACOTTA),
            ((0.0, 0.0, 0.52), (1.88, 0.78, 0.08), CONCRETE),
        ],
        FittingKind::NewsBoxes => &[
            ((0.0, -0.42, 0.82), (0.4, 0.4, 0.62), SIGN_RED),
            ((0.0, 0.0, 0.82), (0.4, 0.4, 0.62), BLUE),
            ((0.0, 0.42, 0.82), (0.4, 0.4, 0.62), HYDRANT_YELLOW),
            ((0.0, -0.42, 0.2), (0.08, 0.08, 0.7), SIGN_RED),
            ((0.0, 0.0, 0.2), (0.08, 0.08, 0.7), BLUE),
            ((0.0, 0.42, 0.2), (0.08, 0.08, 0.7), HYDRANT_YELLOW),
        ],
        FittingKind::UtilityBox => &[
            ((0.0, 0.0, 0.55), (0.98, 0.44, 1.4), CABINET),
            ((0.0, 0.0, 1.26), (1.04, 0.5, 0.06), CABINET),
        ],
        FittingKind::TwinBin => &[
            ((0.0, -0.26, 0.43), (0.5, 0.48, 1.16), IRON),
            ((0.0, 0.26, 0.43), (0.5, 0.48, 1.16), IRON),
            ((0.0, -0.26, 1.05), (0.52, 0.5, 0.08), GREEN),
            ((0.0, 0.26, 1.05), (0.52, 0.5, 0.08), BLUE),
        ],
        FittingKind::StreetClock => &[
            ((0.0, 0.0, 0.1), (0.4, 0.4, 0.5), GREEN),
            ((0.0, 0.0, 1.5), (0.13, 0.13, 2.9), GREEN),
            ((0.0, 0.0, 3.2), (0.76, 0.3, 0.72), SIGN_WHITE),
        ],
        FittingKind::BookHouse => &[
            ((0.0, 0.0, 0.45), (0.1, 0.1, 1.2), TIMBER),
            ((0.0, 0.0, 1.3), (0.5, 0.36, 0.5), BLUE),
            ((0.0, 0.0, 1.6), (0.6, 0.45, 0.14), TIMBER),
        ],
        FittingKind::SolarBin => &[
            ((0.0, 0.0, 0.53), (0.62, 0.6, 1.36), GREEN),
            ((0.0, 0.0, 1.25), (0.6, 0.6, 0.08), IRON),
        ],
        FittingKind::TicketMachine => &[
            ((0.0, 0.0, 0.0), (0.4, 0.34, 0.12), CONCRETE),
            ((0.0, 0.0, 0.78), (0.32, 0.26, 1.46), BLUE),
            ((0.0, 0.0, 1.7), (0.04, 0.04, 0.4), STEEL),
            ((0.0, 0.0, 1.95), (0.24, 0.03, 0.24), BLUE),
        ],
        FittingKind::PhoneBooth => &[
            ((0.0, 0.0, 2.3), (0.92, 0.92, 0.28), BLUE),
            ((0.0, 0.0, 0.0), (0.92, 0.92, 0.2), BLUE),
            ((-0.41, 0.0, 1.12), (0.8, 0.04, 2.1), GLASS),
            ((0.0, 0.41, 1.12), (0.04, 0.8, 2.1), GLASS),
            ((0.0, -0.41, 1.12), (0.04, 0.8, 2.1), GLASS),
            ((-0.35, 0.0, 1.3), (0.3, 0.1, 0.42), IRON),
        ],
        FittingKind::RepairPost => &[
            ((0.0, 0.0, 0.62), (0.2, 0.13, 1.54), BLUE),
            ((0.0, 0.0, 1.28), (0.72, 0.04, 0.04), STEEL),
            ((0.0, 0.0, 0.0), (0.5, 0.42, 0.04), IRON),
            ((0.0, 0.18, 0.4), (0.05, 0.05, 0.7), STEEL),
        ],
        FittingKind::DogStation => &[
            ((-0.05, 0.0, 0.82), (0.06, 0.06, 1.96), IRON),
            ((0.0, 0.0, 1.62), (0.32, 0.02, 0.36), GREEN),
            ((0.02, 0.0, 1.25), (0.24, 0.11, 0.26), GREEN),
            ((0.14, 0.0, 0.65), (0.36, 0.36, 0.48), IRON),
        ],
        FittingKind::BicycleStand => &[
            ((0.0, -0.35, 0.33), (0.05, 0.05, 0.95), STEEL),
            ((0.0, 0.35, 0.33), (0.05, 0.05, 0.95), STEEL),
            ((0.0, 0.0, 0.825), (0.75, 0.05, 0.05), STEEL),
        ],
    }
}

/// A cabinet for whatever is under a street.
const CABINET: [u8; 3] = [108, 122, 108];

const POLE_WHITE: [u8; 3] = [214, 216, 218];
const GILT: [u8; 3] = [196, 150, 52];
const SIGN_RED: [u8; 3] = [188, 30, 36];
const SIGN_WHITE: [u8; 3] = [238, 238, 236];
const HYDRANT_YELLOW: [u8; 3] = [212, 172, 44];
const SIGN_YELLOW: [u8; 3] = [214, 176, 52];
const MACHINE_BLUE: [u8; 3] = [32, 74, 148];
const MAP_GREEN: [u8; 3] = [146, 176, 122];
/// The number of sides of a hydrant and of a stop sign.
const HYDRANT_SIDES: usize = 6;
const SIGN_SIDES: usize = 8;

/// Adds the shapes of those `fittings` to a tile's mesh that still stand:
/// `stands` says so for each one's number.
pub fn add_fittings(mesh: &mut BuiltMesh, fittings: &[Fitting], stands: &dyn Fn(u32) -> bool) {
    for fitting in fittings.iter().filter(|fitting| stands(fitting.number)) {
        let site = Site::at(fitting.point, f64::from(fitting.base_m));
        let heading = fitting.heading_rad;
        let (sin, cos) = heading.sin_cos();
        for ((out, right, up), (long, deep, high), color) in blocks(fitting.kind) {
            let foot = site.moved(sin * out + cos * right, cos * out - sin * right);
            let size = (*deep, *long, *high);
            add_block(mesh, &foot, (heading, 0.0, *up), size, linear(*color, 1.0));
        }
        match fitting.kind {
            FittingKind::StopSign => {
                add_plate(mesh, &site, heading, (0.04, SIGN_M.1), SIGN_WHITE);
                add_plate(mesh, &site, heading, (0.045, SIGN_M.1 * 0.9), SIGN_RED);
                add_plate(mesh, &site, heading + PI, (-0.035, SIGN_M.1), STEEL);
            }
            FittingKind::GiveWaySign => {
                for (out_m, share, color) in [(0.04, 1.3, SIGN_RED), (0.045, 0.7, SIGN_WHITE)] {
                    let plate = (out_m, SIGN_M.1 * share);
                    add_triangle(mesh, &site, heading, plate, color);
                }
                add_triangle(mesh, &site, heading + PI, (-0.035, SIGN_M.1 * 1.3), STEEL);
            }
            FittingKind::Hydrant => add_hydrant(mesh, &site, heading),
            FittingKind::FlagPole => add_flagpole(mesh, &site, heading),
            FittingKind::CafeTable => add_parasol(mesh, &site, fitting.number, -heading),
            FittingKind::Planter => add_plants(mesh, &site, fitting.number, heading),
            _ => {}
        }
    }
}

/// Adds the models of those `fittings` that are to be `seen` from near by, by each one's number.
/// What has no model is not added.
pub fn add_fitting_models(mesh: &mut BuiltMesh, fittings: &[Fitting], seen: &dyn Fn(u32) -> bool) {
    let mut made: Vec<((Prop, [u8; 3]), Solid)> = Vec::new();
    for fitting in fittings.iter().filter(|fitting| seen(fitting.number)) {
        let Some(look) = fitting.kind.look(fitting.number) else {
            continue;
        };
        if !made.iter().any(|(other, _)| *other == look) {
            let mut solid = look.0.solid(linear(look.1, 1.0));
            if fitting.kind == FittingKind::CafeTable {
                add_chairs(&mut solid, linear(look.1, 1.0));
            }
            made.push((look, solid));
        }
        if let Some((_, model)) = made.iter().find(|(other, _)| *other == look) {
            add_model(mesh, fitting, model);
        }
    }
}

/// How far before the glass its light is laid, in metres.
const LIT_BEFORE_M: f32 = 0.006;

/// Adds what gives light after dark of those `fittings` that are to be `seen` from near by: the
/// letters of a sign, the glass of a lantern, a flame. It lies just before the same faces of
/// their models. What has no lamp on it is not added.
pub fn add_fitting_lights(mesh: &mut BuiltMesh, fittings: &[Fitting], seen: &dyn Fn(u32) -> bool) {
    let mut made: Vec<((Prop, [u8; 3]), Solid)> = Vec::new();
    for fitting in fittings.iter().filter(|fitting| seen(fitting.number)) {
        let Some(look) = (fitting.kind.look(fitting.number)).filter(|look| look.0.has_lamp())
        else {
            continue;
        };
        if !made.iter().any(|(other, _)| *other == look) {
            made.push((look, lit_faces(look.0, linear(look.1, 1.0))));
        }
        if let Some((_, model)) = made.iter().find(|(other, _)| *other == look) {
            add_model(mesh, fitting, model);
        }
    }
}

/// The faces of a model that give light, a little before where they are.
fn lit_faces(prop: Prop, main: [f32; 4]) -> Solid {
    let whole = prop.solid(main);
    let mut lit = Solid::default();
    // Where each corner went, for those that are wanted.
    let mut kept: Vec<Option<u32>> = Vec::with_capacity(whole.positions.len());
    let corners = whole.positions.iter().zip(&whole.normals);
    for ((place, normal), color) in corners.zip(&whole.colors) {
        let shines = prop.shines(*color, main);
        kept.push(shines.then_some(lit.positions.len() as u32));
        if shines {
            let before = Vec3::from_array(*place) + Vec3::from_array(*normal) * LIT_BEFORE_M;
            lit.positions.push(before.to_array());
            lit.normals.push(*normal);
            lit.colors.push(*color);
        }
    }
    for corners in whole.indices.as_chunks::<3>().0 {
        let [a, b, c] = corners.map(|corner| kept.get(corner as usize).copied().flatten());
        if let (Some(a), Some(b), Some(c)) = (a, b, c) {
            lit.indices.extend([a, b, c]);
        }
    }
    lit
}

/// Adds the two chairs of a table of a cafe, each with its front to it.
fn add_chairs(table: &mut Solid, color: [f32; 4]) {
    let chair = Prop::CafeChair.solid(color);
    for (side, turn) in [(1.0, PI * 0.5), (-1.0, -PI * 0.5)] {
        let turned = Quat::from_rotation_y(turn as f32);
        let at = Vec3::X * (CHAIR_OUT_M * side) as f32;
        table.placed(at, turned, |table| table.add(&chair));
    }
}

/// Adds a model where a fitting stands. What touches the ground is drawn down into it, so that
/// nothing floats on a slope.
fn add_model(mesh: &mut BuiltMesh, fitting: &Fitting, model: &Solid) {
    let site = Site::at(fitting.point, f64::from(fitting.base_m));
    let (sin, cos) = fitting.heading_rad.sin_cos();
    let mut model = model.clone();
    for [_, up, _] in &mut model.positions {
        if *up < 0.004 {
            *up -= SUNK_M as f32;
        }
    }
    // To the right of the way it faces, up, and back from it.
    mesh.model(&model, &|[right, up, back]| {
        let (right, up, back) = (f64::from(right), f64::from(up), f64::from(back));
        site.world(cos * right - sin * back, -sin * right - cos * back, up)
    });
}

/// A box about a place `up_m` metres above a site and `out_m` metres along
/// the way `heading_rad`, with its depth along that way, its length across
/// it and its height, in metres. Its faces are flat to the light.
fn add_block(
    mesh: &mut BuiltMesh,
    site: &Site,
    (heading_rad, out_m, up_m): (f64, f64, f64),
    (deep, long, high): (f64, f64, f64),
    color: [f32; 4],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let at = |(out, right): (f64, f64), up: f64| {
        let out = out_m + out * deep * 0.5;
        let right = right * long * 0.5;
        site.world(
            sin * out + cos * right,
            cos * out - sin * right,
            up_m + up * high * 0.5,
        )
    };
    // Round the sides, each from its left foot as seen from outside.
    let corners = [(1.0, 1.0), (1.0, -1.0), (-1.0, -1.0), (-1.0, 1.0)];
    for (a, b) in corners.into_iter().zip(corners.into_iter().cycle().skip(1)) {
        mesh.quad([at(a, -1.0), at(b, -1.0), at(b, 1.0), at(a, 1.0)], color);
    }
    mesh.quad(corners.map(|corner| at(corner, 1.0)), color);
}

/// An eight-sided plate that faces the way `heading_rad`, `out_m` metres
/// that way from its post, and `radius_m` metres across from its middle.
fn add_plate(
    mesh: &mut BuiltMesh,
    site: &Site,
    heading_rad: f64,
    (out_m, radius_m): (f64, f64),
    color: [u8; 3],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let color = linear(color, 1.0);
    let normal = site.world(sin, cos, 0.0) - site.world(0.0, 0.0, 0.0);
    let corners: [Option<u32>; SIGN_SIDES] = std::array::from_fn(|index| {
        let angle = PI * 2.0 * (index as f64 + 0.5) / SIGN_SIDES as f64;
        // To the right of whoever the plate faces away from.
        let across = angle.cos() * radius_m;
        mesh.vertex(
            site.world(
                sin * out_m + cos * across,
                cos * out_m - sin * across,
                SIGN_M.0 + angle.sin() * radius_m,
            ),
            normal,
            color,
        )
    });
    let corner = |index: usize| corners.get(index).copied().flatten();
    for index in 1..SIGN_SIDES - 1 {
        mesh.join([corner(0), corner(index + 1), corner(index)]);
    }
}

/// Adds a triangle on its point, as [`add_plate`] adds a plate.
fn add_triangle(
    mesh: &mut BuiltMesh,
    site: &Site,
    heading_rad: f64,
    (out_m, radius_m): (f64, f64),
    color: [u8; 3],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let corners = [0.0, 1.0, 2.0].map(|side| {
        let (up, across) = (PI * (2.0 * side / 3.0 - 0.5)).sin_cos();
        let across = across * radius_m;
        site.world(
            sin * out_m + cos * across,
            cos * out_m - sin * across,
            SIGN_M.0 + 0.15 + up * radius_m,
        )
    });
    let [a, b, c] = corners;
    mesh.triangle([a, c, b], linear(color, 1.0));
}

/// Joins rings of a thing that is round, each from the one below it.
fn join_rings(mesh: &mut BuiltMesh, rings: &[[Option<u32>; HYDRANT_SIDES]]) {
    let pick = |ring: &[Option<u32>; HYDRANT_SIDES], i: usize| ring.get(i).copied().flatten();
    for pair in rings.windows(2) {
        let [low, high] = pair else { continue };
        for index in 0..HYDRANT_SIDES {
            let next = (index + 1) % HYDRANT_SIDES;
            mesh.join([pick(low, index), pick(low, next), pick(high, next)]);
            mesh.join([pick(low, index), pick(high, next), pick(high, index)]);
        }
    }
}

/// A pole that gets thinner upward, on a round foot, with a gilt ball on its top.
fn add_flagpole(mesh: &mut BuiltMesh, site: &Site, turn: f64) {
    let mut round = |rings: &[(f64, f64)], color: [u8; 3]| {
        let color = linear(color, 1.0);
        let rings: Vec<_> = rings
            .iter()
            .map(|(up, radius)| ring(mesh, site, (*up, *radius, turn, 0.2), color))
            .collect();
        join_rings(mesh, &rings);
    };
    let top_m = FLAGPOLE_M;
    round(&[(-SUNK_M, 0.42), (0.12, 0.42), (0.13, 0.05)], CONCRETE);
    round(&[(0.1, 0.075), (top_m, 0.04), (top_m, 0.0)], POLE_WHITE);
    let ball = [(0.0, 0.03), (0.05, 0.1), (0.13, 0.1), (0.18, 0.0)];
    round(&ball.map(|(up, radius)| (top_m + up, radius)), GILT);
}

fn add_hydrant(mesh: &mut BuiltMesh, site: &Site, turn: f64) {
    let color = linear(HYDRANT_YELLOW, 1.0);
    let rings: [[Option<u32>; HYDRANT_SIDES]; 4] =
        [(-SUNK_M, 0.13), (0.5, 0.13), (0.56, 0.16), (0.74, 0.05)]
            .map(|(up, radius)| ring(mesh, site, (up, radius, turn, 0.3), color));
    join_rings(mesh, &rings);
    let caps = (turn, 0.0, 0.42);
    add_block(mesh, site, caps, (0.12, 0.4, 0.12), color);
    add_block(mesh, site, (turn, 0.15, 0.42), (0.1, 0.14, 0.14), color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tree;
    use crate::TreeSpecies;
    use crate::lights::street_lights;
    use crate::lights::tests::street;
    use crate::tile::Standing;
    use ow_math::Vec3;

    /// Whether a place is in one of the boxes that are solid of a thing.
    fn is_solid_at(kind: OutdoorKind, at: Vec3) -> bool {
        FittingKind::Outdoor(kind).bulks().iter().any(|bulk| {
            let off = at - bulk.middle;
            off.x.abs() < bulk.half.x && off.y.abs() < bulk.half.y && off.z.abs() < bulk.half.z
        })
    }

    #[test]
    fn large_things_are_solid_where_they_are_seen() {
        let chest = Vec3::Y * 1.2;
        assert!(is_solid_at(OutdoorKind::TowerOfContainers, chest));
        assert!(!is_solid_at(
            OutdoorKind::TowerOfContainers,
            chest + Vec3::X * 1.5
        ));
        // Between the four legs of a hoist there is room, and under an arch.
        assert!(!is_solid_at(OutdoorKind::BoatHoist, chest));
        assert!(!is_solid_at(OutdoorKind::ArchSculpture, chest));
        assert!(
            !FittingKind::Outdoor(OutdoorKind::BoatHoist)
                .bulks()
                .is_empty()
        );
        assert!(
            !FittingKind::Outdoor(OutdoorKind::ArchSculpture)
                .bulks()
                .is_empty()
        );
    }

    #[test]
    fn slim_light_flat_and_leafy_things_are_not() {
        let star = FittingKind::Outdoor(OutdoorKind::StarInThePavement);
        assert!(star.lies_flat() && star.bulks().is_empty());
        for kind in [
            FittingKind::StopSign,
            FittingKind::Meter,
            FittingKind::Outdoor(OutdoorKind::BalloonArch),
            FittingKind::Outdoor(OutdoorKind::IcePlant),
            FittingKind::Outdoor(OutdoorKind::CarWashArch),
        ] {
            assert!(kind.bulks().is_empty(), "{kind:?}");
        }
    }

    #[test]
    fn what_is_heavy_takes_more_to_bring_down() {
        let kg = |kind: FittingKind| kind.breaking_kg();
        assert!(kg(FittingKind::StopSign) < 10.0);
        assert_eq!(kg(FittingKind::BusShelter), FOOT_MOST_KG);
        let tower = kg(FittingKind::Outdoor(OutdoorKind::TowerOfContainers));
        assert!(tower > 1_500.0, "{tower}");
    }

    fn north_m(fitting: &Fitting) -> f64 {
        (fitting.point.latitude_deg - 34.0086) * 110_900.0
    }

    fn east_m(fitting: &Fitting) -> f64 {
        (fitting.point.longitude_deg + 118.4986) * 92_300.0
    }

    fn main_road() -> BuiltTile {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Major;
        // Nothing the map knows of, so that all of it is made up.
        tile.standing.clear();
        tile
    }

    #[test]
    fn a_main_road_has_things_on_both_pavements_that_face_it() {
        let tile = main_road();
        let found = fittings(&tile, &[]);
        assert!(found.len() > 12, "{}", found.len());
        assert_eq!(found, fittings(&tile, &[]));
        assert!(found.iter().any(|f| north_m(f) > 0.0));
        assert!(found.iter().any(|f| north_m(f) < 0.0));
        for (index, fitting) in found.iter().enumerate() {
            assert!(fitting.number >= FIRST_NUMBER + index as u32);
            assert!((north_m(fitting).abs() - 6.37).abs() < 0.1, "{fitting:?}");
            let toward_road = fitting.heading_rad.cos() * north_m(fitting).signum();
            assert!(toward_road < -0.99, "{fitting:?}");
        }
        let mut coarse = main_road();
        coarse.id = coarse.id.parent().unwrap();
        assert!(fittings(&coarse, &[]).is_empty());
    }

    #[test]
    fn nothing_stands_at_a_light_or_a_tree_or_in_a_side_street() {
        let mut tile = main_road();
        let whole = fittings(&tile, &[]);
        let taken = whole[0];
        tile.trees.push(Tree {
            point: taken.point,
            base_m: 12.0,
            height_m: 8.0,
            crown_radius_m: 2.0,
            species: TreeSpecies::Broadleaf,
        });
        let left = fittings(&tile, &[]);
        assert!(left.iter().all(|f| f.point != taken.point));
        assert!(left.iter().any(|f| Some(f) == whole.last()));
        for light in street_lights(&tile) {
            for fitting in &whole {
                let apart_m = ((light.point.latitude_deg - fitting.point.latitude_deg) * 110_900.0)
                    .hypot((light.point.longitude_deg - fitting.point.longitude_deg) * 92_300.0);
                assert!(apart_m > CLEAR_OF_OTHERS_M, "{fitting:?}");
            }
        }
    }

    #[test]
    fn what_the_map_knows_stands_there_and_none_is_made_up_beside_it() {
        let at = |east_m: f64, north_m: f64| {
            GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
        };
        let thing = |kind, point| Standing {
            kind,
            point,
            base_m: 12.0,
            heading_rad: None,
        };
        let mut tile = main_road();
        let made_up = fittings(&tile, &[]);
        tile.standing = vec![
            // In the road, as the map often has them.
            thing(FittingKind::BusStop, at(100.0, -2.0)),
            thing(FittingKind::TramStop, at(140.0, -2.0)),
            thing(FittingKind::Bench, at(150.0, 40.0)),
            thing(FittingKind::Bench, at(160.0, 9.0)),
        ];
        let found = fittings(&tile, &[]);
        let stop = found[0];
        assert_eq!(stop.kind, FittingKind::BusStop);
        assert!((north_m(&stop) + 6.37).abs() < 0.1, "{stop:?}");
        assert!((east_m(&stop) - 100.0).abs() < 0.2, "{stop:?}");
        assert!(stop.heading_rad.cos() > 0.99, "{stop:?}");
        // Out on the grass it stays where it is, on the ground.
        assert!((north_m(&found[1]) - 40.0).abs() < 0.2 && found[1].base_m == 12.0);
        // Beside the road it stays there too, and looks at the road.
        assert!((north_m(&found[2]) - 9.0).abs() < 0.2, "{:?}", found[2]);
        assert!(found[2].heading_rad.cos() < -0.99, "{:?}", found[2]);
        // No shelter is made up anywhere, and no bench near those.
        let near = |f: &Fitting| (east_m(f) - 155.0).abs() < 100.0;
        for other in &found[3..] {
            assert_ne!(other.kind, FittingKind::BusShelter);
            assert!(other.kind != FittingKind::Bench || !near(other));
        }
        // What is still made up keeps its number and its place.
        let kept = found[3..].iter().filter(|f| made_up.contains(f)).count();
        assert!(kept > 5 && kept + 3 >= found.len() - 3, "{kept}");
    }

    #[test]
    fn a_bench_by_a_path_looks_across_it() {
        let mut tile = main_road();
        let path_north_m = 60.0;
        for point in &mut tile.roads[0].points {
            point.point.latitude_deg += path_north_m / 110_900.0;
        }
        tile.roads[0].kind = RoadKind::Path;
        tile.roads[0].width_m = 3.0;
        tile.standing = vec![Standing {
            kind: FittingKind::Bench,
            point: GeoPoint::new(-118.4970, 34.0086 + (path_north_m + 1.5) / 110_900.0),
            base_m: 12.0,
            heading_rad: None,
        }];
        let found = fittings(&tile, &[]);
        assert_eq!(found.len(), 1);
        assert!(found[0].heading_rad.cos() < -0.99, "{found:?}");
        assert!((north_m(&found[0]) - path_north_m - 1.5).abs() < 0.2);
    }

    #[test]
    fn a_stop_sign_faces_whoever_comes_to_it_on_their_right() {
        let mark = |at_end, crossing| RoadMark {
            road: 0,
            at_end,
            back_m: 8.0,
            crossing,
            gives_way: false,
            ways: crate::Ways::default(),
            left: crate::LeftLane::Shared,
        };
        let signs = |marks: &[RoadMark]| -> Vec<Fitting> {
            let mut found = fittings(&main_road(), marks);
            found.retain(|f| f.kind == FittingKind::StopSign);
            found
        };
        let east = signs(&[mark(true, false)]);
        assert_eq!(east.len(), 1);
        // Whoever drives east keeps south, and looks at a sign that faces
        // west.
        assert!((east_m(&east[0]) - 292.0).abs() < 1.0 && north_m(&east[0]) < 0.0);
        assert!(east[0].heading_rad.sin() < -0.99, "{east:?}");
        let west = signs(&[mark(false, false)]);
        assert!(north_m(&west[0]) > 0.0 && west[0].heading_rad.sin() > 0.99);
        assert!(signs(&[mark(true, true)]).is_empty(), "lights need no sign");
    }

    #[test]
    fn a_stop_sign_stands_behind_the_round_corner_of_the_street_that_crosses() {
        let mut tile = main_road();
        let mark = RoadMark {
            road: 0,
            at_end: true,
            back_m: 6.0,
            crossing: false,
            gives_way: false,
            ways: crate::Ways::default(),
            left: crate::LeftLane::Shared,
        };
        let sign_m = |tile: &BuiltTile| {
            let found = fittings(tile, &[mark]);
            let sign = found.iter().find(|f| f.kind == FittingKind::StopSign);
            sign.map(east_m).unwrap()
        };
        assert!((sign_m(&tile) - 294.0).abs() < 0.2);
        let mut across = tile.roads[0].clone();
        across.kind = RoadKind::Residential;
        across.width_m = 8.0;
        let node = across.points[across.points.len() - 1];
        across.points = [-1e-3, 1e-3]
            .map(|north_deg| {
                let mut point = node;
                point.point.latitude_deg += north_deg;
                point
            })
            .to_vec();
        tile.roads.push(across);
        // The street is 4 m wide on this side and has 2.1 m to park on.
        let east_m = sign_m(&tile);
        assert!((291.7..292.35).contains(&east_m), "{east_m}");
    }

    #[test]
    fn what_is_drawn_fits_the_room_it_takes_and_what_is_down_is_gone() {
        use FittingKind::{Bench, Bin, BusShelter, Hydrant, LetterBox, Meter, StopSign};
        use FittingKind::{BicycleStand, BusStop, CafeTable, Fountain, Planter};
        let kinds = [
            FittingKind::NewsBoxes,
            FittingKind::UtilityBox,
            FittingKind::TwinBin,
            FittingKind::StreetClock,
            FittingKind::BookHouse,
            FittingKind::SolarBin,
            FittingKind::TicketMachine,
            FittingKind::PhoneBooth,
            FittingKind::RepairPost,
            FittingKind::DogStation,
            Bench,
            Bin,
            Hydrant,
            LetterBox,
            Meter,
            BusShelter,
            StopSign,
            BusStop,
            Fountain,
            BicycleStand,
            CafeTable,
            Planter,
        ];
        for kind in kinds {
            let tile = main_road();
            let fitting = Fitting {
                number: 7,
                kind,
                point: GeoPoint::new(-118.4986, 34.0086),
                base_m: 12.0,
                heading_rad: 0.6,
            };
            let mut mesh = BuiltMesh::new(&tile);
            add_fittings(&mut mesh, &[fitting], &|_| true);
            assert!(mesh.triangle_count() > 10, "{kind:?}");
            let (long, _, high) = kind.size_m();
            let top = mesh
                .positions
                .iter()
                .map(|p| Geodetic::from_ecef(mesh.center + Vec3::from_array(*p).as_dvec3()))
                .map(|at| at.height_m - 12.0)
                .fold(f64::MIN, f64::max);
            assert!((top - high).abs() < 0.08, "{kind:?} is {top} m high");
            assert!(long > 0.0 && kind.mass_kg() > 0.0);
            // Every plate and side is seen from outside: what it faces is
            // away from the thing's own middle, or the plate's post.
            for triangle in mesh.indices.chunks(3) {
                let [a, b, c] =
                    [0, 1, 2].map(|i| Vec3::from_array(mesh.positions[triangle[i] as usize]));
                let normal = Vec3::from_array(mesh.normals[triangle[0] as usize])
                    + Vec3::from_array(mesh.normals[triangle[1] as usize])
                    + Vec3::from_array(mesh.normals[triangle[2] as usize]);
                assert!(
                    (b - a).cross(c - a).dot(normal) > 0.0,
                    "{kind:?} is inside out"
                );
            }
            let mut gone = BuiltMesh::new(&tile);
            add_fittings(&mut gone, &[fitting], &|number| number != 7);
            assert_eq!(gone.triangle_count(), 0);
        }
    }

    #[test]
    fn a_thing_comes_apart_into_what_it_is_made_of() {
        let bench = FittingKind::Bench.parts(8);
        assert_eq!(bench.len(), 4);
        let weighs: f64 = bench.iter().map(|part| part.mass_kg).sum();
        assert!((weighs - FittingKind::Bench.mass_kg()).abs() < 1e-6);
        // A letter box is not cut up, and a hydrant is one piece.
        assert_eq!(FittingKind::Hydrant.parts(8).len(), 1);
        assert_eq!(FittingKind::PicnicTable.parts(5).len(), 5);
        // The buttons of a machine stay on it.
        assert!(FittingKind::VendingMachine.parts(8).len() <= 2);
    }

    #[test]
    fn the_letters_of_a_sign_give_light_and_lie_before_it() {
        use crate::OutdoorKind;
        let tile = main_road();
        let add = |kind, seen: bool, add: fn(&mut BuiltMesh, &[Fitting], &dyn Fn(u32) -> bool)| {
            let fitting = Fitting {
                number: 7,
                kind,
                point: GeoPoint::new(-118.4986, 34.0086),
                base_m: 10.0,
                heading_rad: 0.0,
            };
            let mut mesh = BuiltMesh::new(&tile);
            add(&mut mesh, &[fitting], &|_| seen);
            mesh
        };
        let sign = FittingKind::Outdoor(OutdoorKind::MotelSign);
        let (whole, lit) = (
            add(sign, true, add_fitting_models),
            add(sign, true, add_fitting_lights),
        );
        assert!(lit.triangle_count() > 50);
        assert!(lit.triangle_count() * 2 < whole.triangle_count());
        // Each corner is a few millimetres out from one of the sign's own.
        for (place, normal) in lit.positions.iter().zip(&lit.normals) {
            let under = Vec3::from_array(*place) - Vec3::from_array(*normal) * LIT_BEFORE_M;
            let is_there = |it: &[f32; 3]| (Vec3::from_array(*it) - under).length() < 1e-3;
            assert!(whole.positions.iter().any(is_there));
        }
        assert!(add(sign, false, add_fitting_lights).is_empty());
        assert!(add(FittingKind::Bench, true, add_fitting_lights).is_empty());
    }

    #[test]
    fn a_model_stands_where_its_boxes_do_and_faces_the_same_way() {
        let tile = main_road();
        // How far what is drawn reaches to the right, ahead and up, and back to the other
        // side, from where it stands.
        let reach = |kind, add: fn(&mut BuiltMesh, &[Fitting], &dyn Fn(u32) -> bool)| {
            let fitting = Fitting {
                number: 7,
                kind,
                point: GeoPoint::new(-118.4986, 34.0086),
                base_m: 12.0,
                heading_rad: 2.1,
            };
            let mut mesh = BuiltMesh::new(&tile);
            add(&mut mesh, &[fitting], &|_| true);
            let site = Site::at(fitting.point, 12.0);
            let origin = site.world(0.0, 0.0, 0.0);
            let (sin, cos) = fitting.heading_rad.sin_cos();
            let ways = [
                site.world(cos, -sin, 0.0) - origin,
                site.world(sin, cos, 0.0) - origin,
                site.world(0.0, 0.0, 1.0) - origin,
            ];
            let along = |way: DVec3| {
                let far = |p: &[f32; 3]| {
                    let at = mesh.center + Vec3::from_array(*p).as_dvec3();
                    (at - origin).dot(way)
                };
                let all = mesh.positions.iter().map(far);
                all.fold((f64::MAX, f64::MIN), |(low, high), at| {
                    (low.min(at), high.max(at))
                })
            };
            ways.map(along)
        };
        for &kind in ALL_KINDS {
            if kind.model().is_none() {
                continue;
            }
            let (boxes, model) = (reach(kind, add_fittings), reach(kind, add_fitting_models));
            for (axis, (boxes, model)) in boxes.iter().zip(&model).enumerate() {
                let apart = (boxes.0 - model.0).abs().max((boxes.1 - model.1).abs());
                assert!(apart < 0.12, "{kind:?} {axis}: {boxes:?} for {model:?}");
            }
            assert!(kind.mass_kg() > 0.0);
        }
        // Whoever sits on a bench looks the way it faces: its back is behind them.
        let [_, (back, ahead), _] = reach(FittingKind::Bench, add_fitting_models);
        assert!(back < -0.2 && ahead > 0.2);
    }

    const ALL_KINDS: &[FittingKind] = &[
        FittingKind::SolarBin,
        FittingKind::TicketMachine,
        FittingKind::PhoneBooth,
        FittingKind::RepairPost,
        FittingKind::DogStation,
        FittingKind::Bench,
        FittingKind::Bin,
        FittingKind::Hydrant,
        FittingKind::LetterBox,
        FittingKind::Meter,
        FittingKind::BusShelter,
        FittingKind::StopSign,
        FittingKind::BusStop,
        FittingKind::Fountain,
        FittingKind::BicycleStand,
        FittingKind::TramStop,
        FittingKind::TrainStop,
        FittingKind::CrossingGate,
        FittingKind::Helipad,
        FittingKind::Pump,
        FittingKind::FlagPole,
        FittingKind::Bollard,
        FittingKind::VendingMachine,
        FittingKind::InformationBoard,
        FittingKind::PicnicTable,
        FittingKind::CafeTable,
        FittingKind::Planter,
        FittingKind::NewsBoxes,
        FittingKind::UtilityBox,
        FittingKind::TwinBin,
        FittingKind::StreetClock,
        FittingKind::BookHouse,
    ];
}
