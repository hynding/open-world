//! What stands in the halls of a building of flats: letter boxes by the street door, and on every
//! storey a pram, parcels, a plant, a hose for the firemen.

use super::{Block, Frame, HALL_M, Plan, WIDE_M, wide_m};
use crate::home::holes_on;
use crate::interior::seed_of;
use crate::mesh::{BuiltMesh, Hole, Site, WALL_THICKNESS_M};
use crate::put_down::{Look, Put};
use ow_math::SeededRng;
use ow_props::Prop;

/// How far to either side of the middle of the street door nothing stands, in metres.
const BESIDE_DOOR_M: f64 = 0.95;
/// How far things are from the wall behind them, from the corners and from each other, in metres.
const OFF_WALL_M: f64 = 0.015;
const APART_M: f64 = 0.2;
/// The deepest a thing by the street wall is, so that the doors of the flats stay free, in metres.
const MOST_DEEP_M: f64 = 0.43;
/// From where to where in from the street wall a thing stands on the right, between the door of
/// the flat there and the lift, in metres.
const ON_THE_RIGHT_M: Plan = (1.6, HALL_M - WALL_THICKNESS_M - 0.05);
/// The share of the places that have something.
const SHARE: f64 = 0.75;
/// Sets one storey apart from another.
const SEED: u64 = 0xF1A7_4A11;

/// Where the mail of the whole building is, by the street door.
const BOXES: &[Look] = &[(Prop::WallOfLetterBoxes, [206, 173, 111])];
/// What people leave before their flats, and what the building has there.
const LEFT_THERE: &[Look] = &[
    (Prop::HallBoardWithNotes, [188, 149, 105]),
    (Prop::ParcelsByTheWall, [188, 153, 115]),
    (Prop::PramByTheWall, [111, 134, 162]),
    (Prop::HallTableAndMirror, [173, 134, 89]),
    (Prop::UmbrellasInAPot, [89, 134, 173]),
    (Prop::TallPlantForAHall, [197, 194, 188]),
    (Prop::BucketAndFloorSign, [236, 197, 48]),
    (Prop::FireHoseInACase, [203, 48, 39]),
];

/// A stretch of a wall of a hall: its middle and how long it is, and the way into the hall.
struct Stretch {
    from: Plan,
    along: Plan,
    into: Plan,
    long_m: f64,
}

impl Stretch {
    /// Something in the middle of it, its back to the wall.
    fn put(&self, frame: &Frame, look: Look, floor_m: f64) -> Put {
        let out_m = WALL_THICKNESS_M + OFF_WALL_M + f64::from(look.0.size_m().z) * 0.5;
        let along_m = self.long_m * 0.5;
        Put {
            look,
            at: frame.at((
                self.from.0 + self.along.0 * along_m + self.into.0 * out_m,
                self.from.1 + self.along.1 * along_m + self.into.1 * out_m,
            )),
            front: frame.way(self.into),
            foot_m: floor_m,
        }
    }
}

impl Block {
    /// Where something may stand in the hall of a storey.
    fn stretches(&self, storey: usize) -> Vec<Stretch> {
        let has_passage = self.stacks.iter().flatten().any(|stack| stack.door.across);
        let wide_m = wide_m(has_passage);
        let near = WALL_THICKNESS_M + APART_M * 0.5;
        let middle = if storey == 0 {
            self.door_m
        } else {
            wide_m * 0.5
        };
        let beside_m = if storey == 0 {
            BESIDE_DOOR_M
        } else {
            APART_M * 0.5
        };
        let mut found: Vec<Stretch> = [
            (near, middle - beside_m),
            (middle + beside_m, wide_m - near),
        ]
        .into_iter()
        .map(|(from, to)| Stretch {
            from: (from, 0.0),
            along: (1.0, 0.0),
            into: (0.0, 1.0),
            long_m: to - from,
        })
        .collect();
        // Beside the lift there is a passage in a narrow building.
        if !has_passage {
            found.push(Stretch {
                from: (WIDE_M, ON_THE_RIGHT_M.0),
                along: (0.0, 1.0),
                into: (-1.0, 0.0),
                long_m: ON_THE_RIGHT_M.1 - ON_THE_RIGHT_M.0,
            });
        }
        found
    }

    /// What stands in the hall of a storey, clear of the `holes` in its walls.
    pub(super) fn things(&self, storey: usize, holes: &[(Plan, Plan, Hole)]) -> Vec<Put> {
        let Some(hall) = self.halls.get(storey) else {
            return Vec::new();
        };
        let floor_m = self.level(storey).floor_m;
        let mut rng = SeededRng::new(seed_of(&hall.outline) ^ SEED ^ storey as u64);
        let mut next = rng.index(LEFT_THERE.len());
        let mut found: Vec<Put> = Vec::new();
        for (number, place) in self.stretches(storey).iter().enumerate() {
            let is_wanted = rng.chance(SHARE) || (storey, number) == (0, 0);
            if !is_wanted {
                continue;
            }
            let fits = |look: Look| {
                let size = look.0.size_m();
                let deep_m = f64::from(size.z);
                let put = place.put(&self.frame, look, floor_m);
                let most_m = if number < 2 { MOST_DEEP_M } else { 0.34 };
                let wide_m = f64::from(size.x);
                let along = self.frame.way(place.along);
                let from = self.frame.at(place.from);
                let (start, end) = ((place.long_m - wide_m) * 0.5, (place.long_m + wide_m) * 0.5);
                let high_m = floor_m + f64::from(size.y);
                let is_before_hole = holes_on(holes, from, along).iter().any(|hole| {
                    hole.0 < end && hole.1 > start && hole.2 < high_m && hole.3 > floor_m
                });
                (wide_m <= place.long_m && deep_m <= most_m && !is_before_hole).then_some(put)
            };
            let boxes = BOXES.iter().filter(|_| storey == 0 && number < 2);
            let has_boxes = found.iter().any(|put| BOXES.contains(&put.look));
            let boxes = boxes.filter(|_| !has_boxes);
            let others = LEFT_THERE.iter().cycle().skip(next).take(LEFT_THERE.len());
            let new = |look: &&Look| !found.iter().any(|put| put.look == **look);
            if let Some(put) = boxes.chain(others).filter(new).find_map(|look| fits(*look)) {
                found.push(put);
                next += 1;
            }
        }
        found
    }

    /// Adds that of every storey: models for whoever sees them from near by, and a box for each
    /// where the halls are made to be run into.
    pub(super) fn add_things(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        holes: &[(Plan, Plan, Hole)],
        (sees, near): (bool, bool),
    ) {
        for storey in 0..self.halls.len() {
            for put in self.things(storey, holes) {
                if !sees {
                    put.add_boxed(mesh, site);
                } else if near {
                    put.add_seen(mesh, site, 0);
                }
            }
        }
    }
}
