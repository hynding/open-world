//! What is kept in a garage: a workbench, a freezer, bins and boxes along its back wall, which stop
//! people and cars, and boards, a ladder and hooks on its side walls, which stop nobody.

use super::{DEEP_M, Garage, INNER_STEP_M, INNER_TREAD_M};
use crate::interior::{Standing, seed_of};
use crate::mesh::{BuiltMesh, Site, WALL_THICKNESS_M};
use crate::put_down::{Look, Put};
use ow_math::SeededRng;
use ow_props::Prop;

/// How deep a garage is left free for a car, from its doorway in, in metres.
const FOR_A_CAR_M: f64 = 5.4;
/// How far things are from the wall behind them, from each other and from the corners, and how
/// far apart the places are that are tried for them, in metres.
const OFF_WALL_M: f64 = 0.015;
const APART_M: f64 = 0.12;
const EVERY_M: f64 = 0.2;
/// How many things stand along the back wall at most.
const MOST: usize = 4;
/// How far in the middles of the things are that hang on each side wall, how high up their middle
/// is, and how high up their foot is at least, in metres.
const HANG_AT_M: [f64; 2] = [1.9, 4.2];
const HUNG_UP_M: f64 = 1.5;
const LEAST_UP_M: f64 = 0.35;
/// How much room there is between what hangs and the ceiling, in metres.
const UNDER_CEILING_M: f64 = 0.1;
/// The share of the places on the side walls where something hangs.
const SHARE: f64 = 0.8;
/// How much floor is left free before the steps to the house, in metres.
const BEFORE_STEPS_M: f64 = 0.8;
/// Sets what is in a garage apart from what is in the rooms beside it.
const SEED: u64 = 0x6A2A_6E00;

/// What stands along the back wall.
const ALONG_THE_BACK: &[Look] = &[
    (Prop::BenchWithABoard, [188, 153, 111]),
    (Prop::SteelShelvesOfBoxes, [181, 184, 188]),
    (Prop::BikesOnARack, [89, 162, 124]),
    (Prop::DeepFreezerWithThingsOnTop, [236, 237, 239]),
    (Prop::RowOfHouseBins, [80, 129, 89]),
    (Prop::TowerOfTyres, [63, 63, 66]),
    (Prop::BoxesForTheHolidays, [188, 149, 105]),
    (Prop::MowerAndItsCan, [203, 69, 56]),
    (Prop::RedToolCabinet, [203, 56, 48]),
    (Prop::WasherDryerAndBaskets, [239, 240, 241]),
    (Prop::HalfMendedMotorbike, [188, 56, 48]),
    (Prop::CampingThingsOnAShelf, [105, 158, 124]),
    (Prop::BandInTheGarage, [97, 89, 89]),
    (Prop::WorkshopShopVacuum, [221, 173, 48]),
    (Prop::OldThingsUnderASheet, [221, 218, 209]),
];
/// What hangs on the side walls.
const ON_HOOKS: &[Look] = &[
    (Prop::SurfboardsOnAWall, [89, 177, 181]),
    (Prop::ToolsForTheYardOnHooks, [134, 162, 105]),
    (Prop::LadderOnHooks, [212, 214, 215]),
    (Prop::HoseOnAWheel, [89, 162, 105]),
    (Prop::HelmetsAndPadsOnHooks, [223, 89, 63]),
    (Prop::ShelfOfPaintAndOil, [188, 158, 124]),
    (Prop::NumberPlatesOnAWall, [69, 124, 173]),
    (Prop::KayakOnAWall, [231, 149, 48]),
];

impl Garage {
    /// The floor before the door to the house and its steps, if there is one.
    fn before_the_house(&self) -> Option<Standing> {
        let door = self.inner.as_ref()?;
        let steps = ((door.hole.2 - self.floor_m) / INNER_STEP_M)
            .ceil()
            .max(0.0);
        let out_m = -(WALL_THICKNESS_M + steps * INNER_TREAD_M + BEFORE_STEPS_M);
        Some([
            door.at(door.hole.0, 0.0),
            door.at(door.hole.1, 0.0),
            door.at(door.hole.1, out_m),
            door.at(door.hole.0, out_m),
        ])
    }

    /// What stands along its back wall.
    fn along_the_back(&self, rng: &mut SeededRng) -> Vec<Put> {
        let inward = self.place.inward();
        let off = self.outline.iter().map(|corner| {
            let off = (corner.0 - self.place.from.0, corner.1 - self.place.from.1);
            off.0 * inward.0 + off.1 * inward.1
        });
        let back_m = off.fold(0.0, f64::max).min(DEEP_M) - WALL_THICKNESS_M - OFF_WALL_M;
        let taken: Vec<Standing> = self.before_the_house().into_iter().collect();
        let (middle_m, half_m) = (self.place.middle_m(), self.half_m());
        let mut found: Vec<Put> = Vec::new();
        let mut from_m = -half_m + APART_M;
        let first = rng.index(ALONG_THE_BACK.len());
        // A few steps on through the list each time, so that no two garages are alike.
        let step = [1, 2, 4, 7][rng.index(4)];
        for number in 0..ALONG_THE_BACK.len() {
            let look = ALONG_THE_BACK[(first + number * step) % ALONG_THE_BACK.len()];
            let size = look.0.size_m();
            let (wide_m, deep_m) = (f64::from(size.x), f64::from(size.z));
            if found.len() == MOST {
                break;
            }
            if back_m - deep_m < FOR_A_CAR_M {
                continue;
            }
            let mut start_m = from_m;
            while start_m + wide_m <= half_m {
                let put = Put {
                    look,
                    at: self
                        .place
                        .at(middle_m + start_m + wide_m * 0.5, back_m - deep_m * 0.5),
                    front: (-inward.0, -inward.1),
                    foot_m: self.floor_m,
                };
                if put.fits(&self.outline, &taken, 0.0) {
                    from_m = start_m + wide_m + APART_M;
                    found.push(put);
                    break;
                }
                start_m += EVERY_M;
            }
        }
        found
    }

    /// How far its side walls are from its middle, in metres.
    fn half_m(&self) -> f64 {
        (self.place.hole.1 - self.place.hole.0) / 2.0 + super::BESIDE_DOOR_M - WALL_THICKNESS_M
    }

    /// What hangs on its side walls.
    fn on_the_sides(&self, rng: &mut SeededRng) -> Vec<Put> {
        let taken: Vec<Standing> = self.before_the_house().into_iter().collect();
        let along = self.place.along;
        let mut found = Vec::new();
        let mut next = rng.index(ON_HOOKS.len());
        for side in [1.0, -1.0] {
            for in_m in HANG_AT_M {
                let look = ON_HOOKS[next % ON_HOOKS.len()];
                next += 1;
                let size = look.0.size_m();
                let (high_m, deep_m) = (f64::from(size.y), f64::from(size.z));
                let most_m = self.ceiling_m - self.floor_m - UNDER_CEILING_M - high_m;
                let up_m = (HUNG_UP_M - high_m * 0.5).max(LEAST_UP_M).min(most_m);
                let aside_m = side * (self.half_m() - OFF_WALL_M - deep_m * 0.5);
                let put = Put {
                    look,
                    at: self.place.at(self.place.middle_m() + aside_m, in_m),
                    front: (-along.0 * side, -along.1 * side),
                    foot_m: self.floor_m + up_m,
                };
                let is_wanted = rng.chance(SHARE) && up_m > 0.0;
                if is_wanted && put.fits(&self.outline, &taken, 0.0) {
                    found.push(put);
                }
            }
        }
        found
    }

    /// Adds what is kept in it: models for whoever sees it from near by, and otherwise, where it
    /// is made to be run into, a box for each thing on the floor.
    pub(super) fn add_things(&self, mesh: &mut BuiltMesh, site: &Site, (sees, near): (bool, bool)) {
        let mut rng = SeededRng::new(seed_of(&self.outline) ^ SEED);
        let standing = self.along_the_back(&mut rng);
        if !sees {
            standing.iter().for_each(|put| put.add_boxed(mesh, site));
        } else if near {
            let hung = self.on_the_sides(&mut rng);
            let all = standing.iter().chain(&hung);
            all.for_each(|put| put.add_seen(mesh, site, 0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::GarageIn;
    use super::*;
    use crate::interior::touch;

    /// A garage with a doorway this wide whose room begins `east` metres along a wall.
    fn garage(wide_m: f64, east: f64) -> Garage {
        let (start, end) = (east + 0.5, east + 0.5 + wide_m);
        let place = GarageIn {
            wall: 0,
            from: (0.0, 0.0),
            along: (1.0, 0.0),
            hole: (start, end, 0.1, 2.3),
        };
        let corners = [(0.0, 0.0), (60.0, 0.0), (60.0, 12.0), (0.0, 12.0)];
        Garage {
            place,
            outline: place.outline(&corners).unwrap(),
            floor_m: 0.12,
            ceiling_m: 2.7,
            inner: None,
        }
    }

    #[test]
    fn a_garage_is_full_of_things_and_a_car_still_goes_in() {
        let (mut stand, mut hang) = (Vec::new(), Vec::new());
        for number in 0..120_u32 {
            let wide_m = if number % 2 == 0 { 2.5 } else { 4.9 };
            let garage = garage(wide_m, f64::from(number) * 0.37);
            let mut rng = SeededRng::new(number.into());
            let back = garage.along_the_back(&mut rng);
            assert!(!back.is_empty() && (wide_m < 3.0 || back.len() > 1));
            for (index, put) in back.iter().enumerate() {
                let ring = put.ring(0.0);
                assert!(ring.iter().all(|at| at.1 > FOR_A_CAR_M - 1e-6), "{put:?}");
                assert!(!back[..index].iter().any(|it| touch(&it.ring(0.0), &ring)));
                stand.push(put.look.0);
            }
            for put in garage.on_the_sides(&mut rng) {
                // A car two metres wide goes in between.
                let middle_m = garage.place.middle_m();
                let ring = put.ring(0.0);
                assert!(ring.iter().all(|at| (at.0 - middle_m).abs() > 1.05));
                assert!(put.foot_m + put.size_m().1 < garage.ceiling_m);
                hang.push(put.look.0);
            }
        }
        assert!(ALONG_THE_BACK.iter().all(|(it, _)| stand.contains(it)));
        assert!(ON_HOOKS.iter().all(|(it, _)| hang.contains(it)));
    }
}
