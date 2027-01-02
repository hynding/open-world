//! What cars, vans and trucks carry on their roofs, in their beds and behind them: surfboards,
//! ladders, hay. Each vehicle has its own, told from its number alone, so that everybody sees
//! the same and nothing is sent or kept.

use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_props::Prop;
use ow_session::{Appearance, NetId, StandIn};
use ow_vehicles::CarKind;
use std::collections::BTreeMap;

/// A vehicle that is first seen nearer than this, in metres, carries nothing: it may have been
/// bought, or fetched from a garage, a moment ago.
const MET_BARE_M: f64 = 25.0;
/// How many vehicles are remembered. The oldest are forgotten first.
const MOST_MET: usize = 4_096;
/// How far a load is sunk into what it stands on, which is a little round, in metres.
const SUNK_M: f32 = 0.025;
/// How high over the ground a rack behind a car is held, in metres.
const RACK_M: f32 = 0.36;
/// How high over the ground the foot of a wheel on a back door is, in metres.
const WHEEL_M: f32 = 0.62;
/// How high the edge of the bed of a pickup is, as a share of its height, and how far over that
/// its cover lies, in metres.
const BED_UP: f32 = 0.62;
const COVER_M: f32 = 0.02;
/// Where the middle of that bed is, as a share of the length from the front.
const BED_ALONG: f32 = 0.787;
/// Where the box of a truck begins, as a share of its length, and how high the roof of its cab
/// is, as one of its height.
const BOX_ALONG: f32 = 0.285;
const CAB_UP: f32 = 0.7;
/// Of how many vehicles the shares below are.
const OF: u64 = 100;

/// Where on a vehicle a load is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spot {
    Roof,
    /// On a rack behind it.
    Behind,
    /// On its back door.
    BackDoor,
    Bed,
    /// Over the cab of a truck, before its box.
    OverCab,
}

/// A load, the colours it comes in, where it is, and on how many of a hundred vehicles.
type Load = (Prop, [[f32; 3]; 2], Spot, u64);

const WHITE: [f32; 3] = [0.8, 0.8, 0.78];
const BLACK: [f32; 3] = [0.03, 0.032, 0.036];
const SILVER: [f32; 3] = [0.5, 0.51, 0.53];
const RED: [f32; 3] = [0.6, 0.06, 0.03];
const ORANGE: [f32; 3] = [0.75, 0.1, 0.03];
const YELLOW: [f32; 3] = [0.85, 0.6, 0.03];
const GREEN: [f32; 3] = [0.06, 0.2, 0.1];
const BLUE: [f32; 3] = [0.05, 0.2, 0.5];
const SEA: [f32; 3] = [0.12, 0.42, 0.44];
const CREAM: [f32; 3] = [0.82, 0.8, 0.7];
const BROWN: [f32; 3] = [0.34, 0.17, 0.07];
const EARTH: [f32; 3] = [0.1, 0.06, 0.035];
const STRAW: [f32; 3] = [0.55, 0.42, 0.16];
const TIMBER: [f32; 3] = [0.6, 0.42, 0.23];
const WINE: [f32; 3] = [0.35, 0.1, 0.08];

/// What a saloon, a hatchback or an electric car carries.
const ON_CARS: [Load; 8] = [
    (Prop::SurfboardsOnARack, [CREAM, SEA], Spot::Roof, 5),
    (Prop::LongboardOnARoof, [SEA, RED], Spot::Roof, 4),
    (Prop::RoofBox, [BLACK, WHITE], Spot::Roof, 4),
    (Prop::BicyclesOnARoof, [BLUE, ORANGE], Spot::Roof, 2),
    (Prop::BicyclesBehindACar, [ORANGE, GREEN], Spot::Behind, 2),
    (Prop::MattressOnARoof, [CREAM, CREAM], Spot::Roof, 1),
    (Prop::PizzaSignOnARoof, [RED, RED], Spot::Roof, 3),
    (Prop::DrivingSchoolSign, [YELLOW, WHITE], Spot::Roof, 2),
];
/// What an estate carries.
const ON_ESTATES: [Load; 11] = [
    (Prop::RoofBox, [BLACK, SILVER], Spot::Roof, 9),
    (Prop::SurfboardsOnARack, [CREAM, SEA], Spot::Roof, 5),
    (Prop::KayakOnARoof, [ORANGE, YELLOW], Spot::Roof, 4),
    (Prop::CanoeOnARoof, [GREEN, RED], Spot::Roof, 2),
    (Prop::BicyclesOnARoof, [BLUE, RED], Spot::Roof, 2),
    (Prop::BasketOfLuggage, [BROWN, BROWN], Spot::Roof, 5),
    (Prop::CarpetsOnARoof, [RED, RED], Spot::Roof, 1),
    (Prop::LampsAndASpareWheel, [BLACK, BLACK], Spot::Roof, 4),
    (Prop::BicyclesBehindACar, [ORANGE, BLUE], Spot::Behind, 4),
    (Prop::TrayBehindACar, [BLUE, RED], Spot::Behind, 2),
    (
        Prop::SpareWheelWithACover,
        [BLACK, BLACK],
        Spot::BackDoor,
        9,
    ),
];
/// What a pickup carries.
const ON_PICKUPS: [Load; 11] = [
    (Prop::MowerAndGardenTools, [RED, GREEN], Spot::Bed, 11),
    (Prop::ToolChestAndCones, [SILVER, BLACK], Spot::Bed, 9),
    (Prop::LumberInABed, [TIMBER, TIMBER], Spot::Bed, 8),
    (Prop::MovingHouseInABed, [WINE, BLUE], Spot::Bed, 6),
    (Prop::DirtBikeInABed, [BLUE, ORANGE], Spot::Bed, 5),
    (Prop::SoilInABed, [EARTH, EARTH], Spot::Bed, 5),
    (Prop::HayInABed, [STRAW, STRAW], Spot::Bed, 3),
    (Prop::WaterTankInABed, [WHITE, WHITE], Spot::Bed, 4),
    (Prop::FruitInABed, [TIMBER, TIMBER], Spot::Bed, 4),
    (Prop::LampsAndASpareWheel, [BLACK, BLACK], Spot::Roof, 3),
    (Prop::TrayBehindACar, [BLUE, RED], Spot::Behind, 2),
];
/// What a van carries.
const ON_VANS: [Load; 2] = [
    (Prop::LaddersOnARack, [ORANGE, YELLOW], Spot::Roof, 24),
    (Prop::PipesOnARack, [WHITE, WHITE], Spot::Roof, 14),
];
/// What a truck with a box carries.
const ON_TRUCKS: [Load; 1] = [(Prop::CoolerOverACab, [WHITE, WHITE], Spot::OverCab, 45)];

/// A model on a vehicle: what it is, its colour, and where its middle is from the origin of the
/// vehicle, stretched from one unit to its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Carried {
    pub(crate) prop: Prop,
    pub(crate) color: [f32; 4],
    pub(crate) at: Transform,
}

/// Which vehicles were met, and whether each may carry something.
#[derive(Debug, Default)]
pub(crate) struct Met(BTreeMap<NetId, bool>);

impl Met {
    /// Whether a vehicle that is `away_m` from the eye now may carry something. What was said
    /// of it once holds.
    pub(crate) fn may_carry(&mut self, id: NetId, away_m: f64) -> bool {
        if let Some(may) = self.0.get(&id) {
            return *may;
        }
        while self.0.len() >= MOST_MET {
            self.0.pop_first();
        }
        let may = away_m > MET_BARE_M;
        self.0.insert(id, may);
        may
    }
}

/// What a vehicle with this number carries, if it looks like one that could and is not crushed
/// on any side.
pub(crate) fn load_of(id: NetId, appearance: &Appearance) -> Option<Carried> {
    let Appearance::Figure {
        kind: StandIn::Car,
        size,
        ground_drop,
        dents,
        ..
    } = appearance
    else {
        return None;
    };
    if dents.sides().contains(&ow_session::Dents::WORST) {
        return None;
    }
    let kind = CarKind::of_size(*size);
    let mixed = mixed(id.0);
    let (prop, colors, spot, _) = chosen(kind, mixed % OF)?;
    let [red, green, blue] = colors[usize::from(mixed >> 32 & 1 == 1)];
    Some(Carried {
        prop,
        color: [red, green, blue, 1.0],
        at: placed(kind, (*size, *ground_drop), (prop.size_m(), spot)),
    })
}

/// The loads of a kind of vehicle.
fn loads(kind: CarKind) -> &'static [Load] {
    match kind {
        CarKind::Saloon | CarKind::Hatchback | CarKind::Electric => &ON_CARS,
        CarKind::Estate => &ON_ESTATES,
        CarKind::Pickup => &ON_PICKUPS,
        CarKind::Van => &ON_VANS,
        CarKind::BoxTruck => &ON_TRUCKS,
        CarKind::Sports
        | CarKind::TowTruck
        | CarKind::CarCarrier
        | CarKind::GolfCart
        | CarKind::Trailer => &[],
    }
}

/// The load of the vehicle that is this many of a hundred.
fn chosen(kind: CarKind, mut number: u64) -> Option<Load> {
    for load in loads(kind) {
        if number < load.3 {
            return Some(*load);
        }
        number -= load.3;
    }
    None
}

/// The same number for the same vehicle, unlike that of the next.
fn mixed(number: u64) -> u64 {
    let mut mixed = number.wrapping_add(0x9e37_79b9_7f4a_7c15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}

/// Where a load of a size goes on a vehicle of a size whose origin is `drop` over the ground,
/// all in metres.
fn placed(kind: CarKind, (size, drop): (Vec3, f32), (load, spot): (Vec3, Spot)) -> Transform {
    let along = |share: f32| (share - 0.5) * size.z;
    let (foot, z) = match spot {
        Spot::Roof => (size.y - SUNK_M, along(roof_along(kind))),
        Spot::Behind => (RACK_M, along(1.0) + load.z * 0.5 - 0.06),
        Spot::BackDoor => (WHEEL_M, along(1.0) + load.z * 0.5 - 0.03),
        Spot::Bed => (size.y * BED_UP + COVER_M - SUNK_M * 0.2, along(BED_ALONG)),
        Spot::OverCab => (
            (size.y - load.y - 0.06).max(size.y * CAB_UP),
            along(BOX_ALONG) - load.z * 0.5,
        ),
    };
    Transform {
        translation: DVec3::new(0.0, f64::from(foot - drop + load.y * 0.5), f64::from(z)),
        rotation: Quat::IDENTITY,
        scale: load,
    }
}

/// Where the middle of the roof is, as a share of the length from the front.
fn roof_along(kind: CarKind) -> f32 {
    match kind {
        CarKind::Hatchback => 0.62,
        CarKind::Estate => 0.66,
        CarKind::Pickup => 0.46,
        CarKind::Electric => 0.56,
        CarKind::Van => 0.7,
        _ => 0.575,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_session::Dents;

    fn car(size: Vec3) -> Appearance {
        Appearance::Figure {
            kind: StandIn::Car,
            size,
            color: [0.5, 0.5, 0.5, 1.0],
            ground_drop: 0.6,
            dents: Dents::NONE,
        }
    }

    /// One vehicle of each kind that carries something.
    const SIZES: [(CarKind, Vec3); 7] = [
        (CarKind::Saloon, Vec3::new(1.8, 1.45, 4.5)),
        (CarKind::Hatchback, Vec3::new(1.8, 1.54, 4.18)),
        (CarKind::Electric, Vec3::new(1.8, 1.6, 4.5)),
        (CarKind::Estate, Vec3::new(1.8, 1.74, 4.68)),
        (CarKind::Pickup, Vec3::new(1.84, 1.73, 5.04)),
        (CarKind::Van, Vec3::new(2.03, 2.49, 5.7)),
        (CarKind::BoxTruck, Vec3::new(2.27, 3.19, 7.2)),
    ];

    #[test]
    fn some_carry_something_and_most_sedans_do_not() {
        for (kind, size) in SIZES {
            assert_eq!(CarKind::of_size(size), kind);
            let many = (0..2_000)
                .filter(|id| load_of(NetId(*id), &car(size)).is_some())
                .count();
            let whole: u64 = loads(kind).iter().map(|load| load.3).sum();
            assert!(whole <= 60, "{kind:?}");
            let told = whole as f64 / OF as f64;
            assert!(
                (many as f64 / 2_000.0 - told).abs() < 0.05,
                "{kind:?} {many}"
            );
        }
        assert_eq!(load_of(NetId(3), &car(Vec3::new(1.9, 1.22, 4.5))), None);
    }

    #[test]
    fn a_load_lies_on_its_vehicle_and_over_the_ground() {
        for (kind, size) in SIZES {
            for &(prop, _, spot, _) in loads(kind) {
                let load = prop.size_m();
                let at = placed(kind, (size, 0.6), (load, spot));
                let middle = at.translation.as_vec3();
                let foot = middle.y - load.y * 0.5 + 0.6;
                let (front, back) = (middle.z - load.z * 0.5, middle.z + load.z * 0.5);
                assert!(foot > 0.3, "{prop:?} drags on the ground");
                assert!(foot + load.y < 4.0, "{prop:?} is too high");
                assert!(
                    load.x < size.x + 0.05,
                    "{prop:?} is wider than its {kind:?}"
                );
                assert!(
                    front > -size.z * 0.5,
                    "{prop:?} sticks out before its {kind:?}"
                );
                assert!(back < size.z * 0.5 + 1.05, "{prop:?} sticks out behind");
            }
        }
    }

    #[test]
    fn a_crushed_car_and_one_met_close_by_carry_nothing() {
        let size = Vec3::new(1.84, 1.73, 5.04);
        let loaded = (0..)
            .map(NetId)
            .find(|id| load_of(*id, &car(size)).is_some())
            .unwrap();
        let mut crushed = car(size);
        if let Appearance::Figure { dents, .. } = &mut crushed {
            *dents = Dents::of(0.9, [1.0, 0.0, 0.0, 0.0]);
        }
        assert_eq!(load_of(loaded, &crushed), None);

        let mut met = Met::default();
        assert!(!met.may_carry(NetId(1), 10.0));
        assert!(!met.may_carry(NetId(1), 400.0), "it stays as it was met");
        assert!(met.may_carry(NetId(2), 60.0));
        assert!(met.may_carry(NetId(2), 2.0), "nothing vanishes");
        for id in 3..6_000 {
            met.may_carry(NetId(id), 60.0);
        }
        assert!(met.0.len() <= MOST_MET);
    }
}
