//! Finding the way inside a building: from room to room, up stairs and out by a door.
//!
//! Nothing says beforehand where the rooms of a building are, for its walls may have been
//! knocked in or be somebody's own. So whoever looks for a way feels for it: a lattice of
//! steps is laid over the floor from where they start, and each step is tried by asking
//! whether somebody can take it and how high the floor is at its end. Where storeys lie over
//! one another a place on the lattice has several floors. What is in the open is not walked
//! over: a search stays in the building it began in.
//!
//! A search is done a few steps at a time, so that it never holds up a tick.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// A place, in metres to the right, ahead and up from somewhere.
pub type RoomPlace = (f64, f64, f64);

/// How far one step of the lattice goes, in metres: a doorway and a flight of stairs are two or
/// three wide.
pub const ROOM_STEP_M: f64 = 0.3;
/// How far apart two floors over one another are at least, in metres.
const STOREY_M: f64 = 1.2;
/// How far from where a way is to lead its last step may end, in steps to each side and in
/// metres up or down.
const THERE_STEPS: f64 = 0.8;
const THERE_UP_M: f64 = 0.8;
/// How near a place that somebody has looked at another counts as looked at too, in metres, and
/// how far up or down from it.
const LOOKED_M: f64 = 3.0;
const LOOKED_UP_M: f64 = 1.8;
/// What a step towards a goal counts for that is still to go, where one gone counts for 1,000:
/// more, so that a search goes for it rather than all round.
const TOWARD: f64 = 1_600.0;
/// How many places a search tries before it gives up.
const MOST_PLACES: usize = 12_000;

/// What a search asks of the building.
pub trait RoomFloor {
    /// Whether somebody can step from a place to another, given to the right and ahead: the
    /// height of the floor there, in metres, if so.
    fn step(&self, from: RoomPlace, to: (f64, f64)) -> Option<f64>;
    /// Whether a place is outside, on the ground.
    fn is_outside(&self, at: RoomPlace) -> bool;
}

/// Where a way is to lead.
#[derive(Debug, Clone, PartialEq)]
pub enum RoomGoal {
    /// To a place.
    To(RoomPlace),
    /// Out of the building, by the nearest way.
    Out,
    /// To the nearest place that is not near any of these.
    Unlooked(Vec<RoomPlace>),
}

/// How a search stands.
#[derive(Debug, Clone, PartialEq)]
pub enum RoomWay {
    /// It goes on.
    Looking,
    /// The way, from where the search began to its goal.
    Found(Vec<RoomPlace>),
    /// There is none.
    None,
}

struct Node {
    cell: (i32, i32),
    up_m: f64,
    from: usize,
    steps: u32,
    is_done: bool,
}

/// A search for a way.
pub struct RoomSearch {
    goal: RoomGoal,
    start: RoomPlace,
    /// How far one step goes, in metres.
    step_m: f64,
    nodes: Vec<Node>,
    /// The nodes at each place of the lattice, one for each floor.
    known: BTreeMap<(i32, i32), Vec<usize>>,
    next: BinaryHeap<Reverse<(u64, usize)>>,
}

impl RoomSearch {
    /// One that begins at a place on a floor and goes on by so many metres a step:
    /// [`ROOM_STEP_M`] inside, and more over the ground outside.
    pub fn new(start: RoomPlace, goal: RoomGoal, step_m: f64) -> Self {
        let mut search = Self {
            goal,
            start,
            step_m: step_m.max(ROOM_STEP_M),
            nodes: Vec::new(),
            known: BTreeMap::new(),
            next: BinaryHeap::new(),
        };
        search.reach((0, 0), start.2, 0, 0);
        search
    }

    fn place(&self, cell: (i32, i32), up_m: f64) -> RoomPlace {
        (
            self.start.0 + f64::from(cell.0) * self.step_m,
            self.start.1 + f64::from(cell.1) * self.step_m,
            up_m,
        )
    }

    /// How far a place is from the goal at least, in thousandths of a step.
    fn left(&self, at: RoomPlace) -> u64 {
        let RoomGoal::To(goal) = self.goal else {
            return 0;
        };
        let away_m = (goal.0 - at.0).abs() + (goal.1 - at.1).abs();
        (away_m.max((goal.2 - at.2).abs()) / self.step_m * TOWARD) as u64
    }

    /// Notes that a place can be come to in so many steps.
    fn reach(&mut self, cell: (i32, i32), up_m: f64, from: usize, steps: u32) {
        let here = self.known.entry(cell).or_default();
        let nodes = &mut self.nodes;
        let floor = here.iter().copied().find(|index| {
            nodes
                .get(*index)
                .is_some_and(|node| (node.up_m - up_m).abs() < STOREY_M)
        });
        let index = if let Some(index) = floor {
            let Some(node) = nodes.get_mut(index) else {
                return;
            };
            if node.is_done || node.steps <= steps {
                return;
            }
            (node.steps, node.from, node.up_m) = (steps, from, up_m);
            index
        } else {
            here.push(nodes.len());
            nodes.push(Node {
                cell,
                up_m,
                from,
                steps,
                is_done: false,
            });
            nodes.len() - 1
        };
        let left = self.left(self.place(cell, up_m));
        let counts = u64::from(steps) * 1_000 + left;
        self.next.push(Reverse((counts, index)));
    }

    fn is_goal(&self, at: RoomPlace, is_outside: bool) -> bool {
        match &self.goal {
            RoomGoal::To(goal) => {
                let most_m = self.step_m * THERE_STEPS;
                (goal.0 - at.0).abs() <= most_m
                    && (goal.1 - at.1).abs() <= most_m
                    && (goal.2 - at.2).abs() <= THERE_UP_M
            }
            RoomGoal::Out => is_outside,
            RoomGoal::Unlooked(looked) => {
                !is_outside
                    && looked.iter().all(|it| {
                        let (right_m, ahead_m) = (it.0 - at.0, it.1 - at.1);
                        right_m * right_m + ahead_m * ahead_m > LOOKED_M * LOOKED_M
                            || (it.2 - at.2).abs() > LOOKED_UP_M
                    })
            }
        }
    }

    /// The way from the start to a node.
    fn way_to(&self, mut index: usize) -> Vec<RoomPlace> {
        let mut way = Vec::new();
        while let Some(node) = self.nodes.get(index) {
            way.push(self.place(node.cell, node.up_m));
            if index == node.from {
                break;
            }
            index = node.from;
        }
        way.reverse();
        way
    }

    /// Looks on from at most so many more places, and counts them off.
    pub fn look(&mut self, places: &mut u32, floor: &dyn RoomFloor) -> RoomWay {
        while *places > 0 {
            let Some(Reverse((_, index))) = self.next.pop() else {
                return RoomWay::None;
            };
            let Some(node) = self.nodes.get_mut(index).filter(|node| !node.is_done) else {
                continue;
            };
            node.is_done = true;
            let (cell, up_m, steps) = (node.cell, node.up_m, node.steps);
            *places -= 1;
            let at = self.place(cell, up_m);
            let is_outside = floor.is_outside(at);
            if self.is_goal(at, is_outside) {
                return RoomWay::Found(self.way_to(index));
            }
            if is_outside && index != 0 {
                continue;
            }
            if self.nodes.len() >= MOST_PLACES {
                return RoomWay::None;
            }
            for (right, ahead) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (cell.0 + right, cell.1 + ahead);
                let to = self.place(next, up_m);
                if let Some(floor_m) = floor.step(at, (to.0, to.1)) {
                    self.reach(next, floor_m, index, steps + 1);
                }
            }
        }
        RoomWay::Looking
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two storeys of 6 m by 4 m with a wall across that has a doorway at its far end, a flight
    /// of stairs up along the right side of the second room, and the street door in the first.
    struct House;

    const UP_M: f64 = 2.8;

    impl RoomFloor for House {
        fn step(&self, from: RoomPlace, to: (f64, f64)) -> Option<f64> {
            let is_in = |at: (f64, f64)| (0.0..6.0).contains(&at.0) && (0.0..4.0).contains(&at.1);
            let is_low = from.2 < 1.4;
            if !is_in(to) || !is_in((from.0, from.1)) {
                let is_door = (from.1 - 1.0).abs() < 0.5 && (to.1 - 1.0).abs() < 0.5;
                return (is_door && from.0 < 1.0 && is_low).then_some(0.0);
            }
            if (from.0 < 3.0) != (to.0 < 3.0) && to.1 < 3.0 {
                return None;
            }
            // The stairs go up from 0.5 m to 3.5 m ahead.
            let stairs_m = |ahead_m: f64| ((ahead_m - 0.5) / 3.0).clamp(0.0, 1.0) * UP_M;
            let floor_m = if to.0 > 5.0 {
                stairs_m(to.1)
            } else if is_low {
                0.0
            } else {
                UP_M
            };
            ((floor_m - from.2).abs() < 0.5).then_some(floor_m)
        }

        fn is_outside(&self, at: RoomPlace) -> bool {
            at.0 < 0.0
        }
    }

    fn look(start: RoomPlace, goal: RoomGoal) -> RoomWay {
        let mut search = RoomSearch::new(start, goal, ROOM_STEP_M);
        for _ in 0..1_000 {
            let found = search.look(&mut 5, &House);
            if found != RoomWay::Looking {
                return found;
            }
        }
        RoomWay::Looking
    }

    fn found(way: RoomWay) -> Vec<RoomPlace> {
        let RoomWay::Found(way) = way else {
            panic!("no way: {way:?}");
        };
        for pair in way.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let step_m = (a.0 - b.0).abs() + (a.1 - b.1).abs();
            assert!((step_m - ROOM_STEP_M).abs() < 1e-9, "{pair:?}");
        }
        way
    }

    #[test]
    fn a_way_leads_through_a_doorway_and_up_the_stairs() {
        let upstairs = (1.0, 1.0, UP_M);
        let way = found(look((1.0, 1.0, 0.0), RoomGoal::To(upstairs)));
        let end = way.last().unwrap();
        assert!((end.2 - UP_M).abs() < 1e-9, "{end:?}");
        assert!(way.iter().any(|at| at.0 > 5.0 && at.2 > 1.0), "{way:?}");
        assert!(way.len() > 20);
    }

    #[test]
    fn a_way_out_leads_from_upstairs_to_the_street_door() {
        let way = found(look((1.0, 1.0, UP_M), RoomGoal::Out));
        let end = way.last().unwrap();
        assert!(end.0 < 0.0 && end.2 == 0.0, "{end:?}");
    }

    #[test]
    fn whoever_looks_comes_to_every_room_and_is_done_then() {
        let mut looked = vec![(1.0, 1.0, 0.0)];
        let mut at = looked[0];
        let mut is_up = false;
        while let RoomWay::Found(way) = look(at, RoomGoal::Unlooked(looked.clone())) {
            at = *way.last().unwrap();
            is_up |= at.2 > 2.0 && at.0 < 3.0;
            looked.push(at);
            assert!(looked.len() < 20, "{looked:?}");
        }
        assert!(is_up, "{looked:?}");
        assert!(looked.iter().all(|at| at.0 >= 0.0), "{looked:?}");
    }

    #[test]
    fn there_is_no_way_to_where_nobody_can_go() {
        assert_eq!(
            look((1.0, 1.0, 0.0), RoomGoal::To((9.0, 1.0, 0.0))),
            RoomWay::None
        );
    }
}
