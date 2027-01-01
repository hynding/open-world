//! The inside of a building of flats whose street door stands open: a hall on every storey, with
//! stairs and a lift between them and the doors of the flats off it.
//!
//! The map knows nothing of it, so it is ours, worked out from the outline and the storeys that
//! the windows outside show. The halls lie over one another behind the street door, with a flat
//! to either side of them on every storey, or in a narrow building with one behind them. Only those
//! flats have rooms whose doors stand open. Which those are is in the building's record, so that
//! everybody who holds the same tile walks into the same rooms.

use crate::ceilings::Under;
use crate::entrance::{Doorway, OpenDoors};
use crate::finish::add_boards;
use crate::garage::{DoorPart, GARAGE_UP, MOST_GARAGE_UP, Spot};
use crate::glass::Walls;
use crate::home::{
    Home, HomeRoom, InnerWall, LEAST_ROOM_M, Level, Placed, SLAB_M, UNDER_ROOF_M, add_box, sides,
};
use crate::lettering::letters;
use crate::mesh::{
    BuiltMesh, CEILING, FLOOR_LIFT_M, Hole, INSIDE_WALL, Site, WALL_THICKNESS_M, is_reversed,
    linear,
};
use crate::room::cut_off;
use crate::tile::BuiltTile;
use ow_math::DVec3;
use ow_math::polygon::{holds_point, signed_area_m2, triangulate};
use std::f64::consts::PI;

mod things;

/// A place, or a way, in metres east and north, or in metres to the right of the left side of
/// the halls and in from the street wall.
type Plan = (f64, f64);

/// The first bit of a building's record that says which of its flats stand open: after what it
/// says of its garage. Two numbers of so many bits follow one another, each that of a flat or 0.
const OPEN_FLATS: u32 = GARAGE_UP + MOST_GARAGE_UP.count_ones();
const FLAT_BITS: u32 = 6;
/// How many flats there are on a storey at most: flats are numbered from below, so many a storey.
pub const FLATS_ON_A_STOREY: usize = 2;
/// How many flats of one building stand open at once at most.
pub const MOST_OPEN_FLATS: usize = 2;
/// The bit of a building's record that says its street door leads into a hall with flats off it,
/// and not into a flat: after those.
pub const OPEN_HALL: u32 = OPEN_FLATS + FLAT_BITS * MOST_OPEN_FLATS as u32;
/// The most storeys with a hall, so that every flat's number fits in the record.
const MOST_STOREYS: usize = 31;

/// How wide the halls with the stairs and the lift behind them are, and how deep a hall is, with
/// the walls round them, in metres.
const WIDE_M: f64 = 4.6;
const HALL_M: f64 = 2.6;
/// How deep a flight of stairs goes from there, and the landing between two of them, in metres.
const FLIGHT_DEEP_M: f64 = 2.15;
const LANDING_M: f64 = 1.05;
/// How deep all of it is, in metres.
const CORE_DEEP_M: f64 = HALL_M + FLIGHT_DEEP_M + LANDING_M;
/// How wide the passage to a flat behind them is, to the right of the lift, in metres.
const PASSAGE_M: f64 = 1.4;
/// How far the middle of the street door is from the side of the hall at least, in metres, and
/// how many places between the two sides are tried.
const DOOR_FROM_SIDE_M: f64 = 1.35;
const PLACES: usize = 5;
/// The first flight of a storey, the wall beside it and the second, each from where to where from
/// the left side of the halls, in metres.
const UP_M: Plan = (WALL_THICKNESS_M, 1.1);
const BETWEEN_M: Plan = (1.1, 1.2);
const ON_M: Plan = (1.2, 2.18);
/// The highest a step is, and how thick a flight, in metres.
const RISER_M: f64 = 0.19;
const FLIGHT_M: f64 = 0.26;
/// The most one storey is over another, so that the steps are deep enough to stand on, in metres.
const MOST_RISE_M: f64 = 3.9;
/// How high the rail before the stairwell of the top storey is, in metres.
const RAIL_M: f64 = 1.05;
/// The highest a room under the roof is, in metres.
const MOST_ROOM_M: f64 = 3.4;

/// The doors of the flats: how far in from the street wall one begins and ends, and how high it
/// is, in metres.
const FLAT_DOOR_M: Plan = (0.55, 1.45);
const FLAT_DOOR_HIGH_M: f64 = 2.05;
/// The frame of one: how wide and how far it stands out, and how thick its leaf is, in metres.
const FRAME_M: Plan = (0.08, 0.03);
const LEAF_M: f64 = 0.045;
/// How far a flat goes to the side of the halls, or to either side of its door behind them, in
/// metres, and the least floor it has, in square metres.
const FLAT_ASIDE_M: f64 = 7.5;
const LEAST_FLAT_M2: f64 = 20.0;
/// How much wall there has to be to either side of the door of a flat, in metres.
const BESIDE_DOOR_M: f64 = 0.15;

/// The doorway of the lift, its cabin, and where that begins and ends in from the street wall, in
/// metres. The cabin is there on every storey, behind doors that open only where the lift is.
const LIFT_DOOR_M: Plan = (2.95, 3.95);
const LIFT_DOOR_HIGH_M: f64 = 2.05;
const CABIN_M: Plan = (2.55, 4.35);
const CABIN_DEEP_M: Plan = (HALL_M + WALL_THICKNESS_M, HALL_M + 1.75);
const CABIN_HIGH_M: f64 = 2.15;
/// How far before the doors of the lift somebody stands who calls it, in metres.
const BEFORE_LIFT_M: f64 = 0.8;

/// How far apart the ground under the lowest storey is asked for, in metres.
const GROUND_EVERY_M: f64 = 1.0;
/// How high letters are, and their foot over the floor, in metres.
const NUMBER_M: Plan = (0.12, 2.2);
const STOREY_M: Plan = (0.34, 1.45);
/// How far out from a wall what is painted on it is, in metres.
const PAINT_OUT_M: f64 = 0.012;

const HALL_FLOOR: [u8; 3] = [152, 146, 136];
const STAIR_COLOR: [u8; 3] = [170, 166, 158];
const RAIL_COLOR: [u8; 3] = [82, 84, 88];
const FRAME_COLOR: [u8; 3] = [238, 236, 230];
const LEAF_COLOR: [u8; 3] = [104, 70, 46];
const KNOB_COLOR: [u8; 3] = [186, 164, 104];
const LETTER_COLOR: [u8; 3] = [52, 50, 48];
const STEEL: [u8; 3] = [164, 168, 172];
const CABIN_COLOR: [u8; 3] = [188, 178, 160];
const CABIN_FLOOR: [u8; 3] = [74, 70, 68];
const PANEL_COLOR: [u8; 3] = [60, 62, 66];
const BUTTON_COLOR: [u8; 3] = [240, 214, 140];

/// The record of a building whose street door leads into a hall, with these flats standing open.
/// No more than [`MOST_OPEN_FLATS`] do, the first of them.
pub fn with_hall(lost: u64, flats: &[u8]) -> u64 {
    let mask = (1 << FLAT_BITS) - 1;
    let all = (1 << (FLAT_BITS * MOST_OPEN_FLATS as u32)) - 1;
    let mut record = lost & !(all << OPEN_FLATS) | 1 << OPEN_HALL;
    for (slot, flat) in (0_u32..).zip(flats.iter().take(MOST_OPEN_FLATS)) {
        record |= (u64::from(*flat) & mask) << (OPEN_FLATS + slot * FLAT_BITS);
    }
    record
}

/// The numbers of the flats that stand open, or `None` where the record says of no hall.
pub fn open_flats(lost: u64) -> Option<[u8; MOST_OPEN_FLATS]> {
    let mask = (1 << FLAT_BITS) - 1;
    (lost >> OPEN_HALL & 1 == 1).then(|| {
        std::array::from_fn(|slot| {
            let from = OPEN_FLATS + slot as u32 * FLAT_BITS;
            (lost >> from & mask) as u8
        })
    })
}

/// Which storey a flat is on, and which of the two there it is, from its number.
fn place_of(flat: u8) -> Option<(usize, usize)> {
    let index = usize::from(flat.checked_sub(1)?);
    Some((index / FLATS_ON_A_STOREY, index % FLATS_ON_A_STOREY))
}

/// Where the halls are.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Frame {
    /// The left end of the street wall of the lowest, one metre to the right of it, and one
    /// metre in.
    from: Plan,
    along: Plan,
    inward: Plan,
}

impl Frame {
    fn at(&self, (x, y): Plan) -> Plan {
        (
            self.from.0 + self.along.0 * x + self.inward.0 * y,
            self.from.1 + self.along.1 * x + self.inward.1 * y,
        )
    }

    fn way(&self, (x, y): Plan) -> Plan {
        (
            self.along.0 * x + self.inward.0 * y,
            self.along.1 * x + self.inward.1 * y,
        )
    }
}

/// The door of the flats over one another in one place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct FlatDoor {
    /// Whether its wall runs across the halls, or into them.
    across: bool,
    /// Where the wall is, from the left side of the halls or from the street wall, and where
    /// along that wall the door begins and ends, in metres.
    wall_m: f64,
    span_m: Plan,
    /// Which way from the wall the hall is: 1 for right or in, and -1.
    sign: f64,
}

impl FlatDoor {
    const LEFT: Self = Self {
        across: false,
        wall_m: 0.0,
        span_m: FLAT_DOOR_M,
        sign: 1.0,
    };
    const RIGHT: Self = Self {
        wall_m: WIDE_M,
        sign: -1.0,
        ..Self::LEFT
    };
    /// At the end of the passage beside the lift.
    const BEHIND: Self = Self {
        across: true,
        wall_m: CORE_DEEP_M,
        span_m: (
            WIDE_M + PASSAGE_M * 0.5 - 0.45,
            WIDE_M + PASSAGE_M * 0.5 + 0.45,
        ),
        sign: -1.0,
    };

    /// The place so far along the wall and so far from it toward the hall.
    fn at(&self, along_m: f64, out_m: f64) -> Plan {
        let through_m = self.wall_m + self.sign * out_m;
        if self.across {
            (along_m, through_m)
        } else {
            (through_m, along_m)
        }
    }

    fn middle_m(&self) -> f64 {
        f64::midpoint(self.span_m.0, self.span_m.1)
    }

    /// The way from the wall into the hall.
    fn out(&self) -> Plan {
        if self.across {
            (0.0, self.sign)
        } else {
            (self.sign, 0.0)
        }
    }

    /// The hole in the inside of the wall of a room that is on the left of who goes along the
    /// wall one way or the other, between two heights.
    fn hole(&self, frame: &Frame, in_hall: bool, up: Plan) -> (Plan, Plan, Hole) {
        let into = if in_hall { self.sign } else { -self.sign };
        // The corners of a room run counter-clockwise.
        let is_forward = if self.across { into > 0.0 } else { into < 0.0 };
        let (from, to) = self.span_m;
        let way = if self.across { (1.0, 0.0) } else { (0.0, 1.0) };
        let corner = frame.at(self.at(0.0, 0.0));
        if is_forward {
            (corner, frame.way(way), (from, to, up.0, up.1))
        } else {
            (
                corner,
                frame.way((-way.0, -way.1)),
                (-to, -from, up.0, up.1),
            )
        }
    }
}

/// The flats over one another in one place, one on each storey.
#[derive(Debug, Clone, PartialEq)]
struct Stack {
    door: FlatDoor,
    outline: Vec<Plan>,
}

/// The halls of a building of flats, and the flats of it that stand open.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Block {
    frame: Frame,
    /// How far from the left side of the halls the middle of the street door is, in metres.
    door_m: f64,
    /// The hall of each storey, from below.
    halls: Vec<Home>,
    /// The flats: those to the left and to the right, or those behind the halls.
    stacks: [Option<Stack>; 2],
    /// The flats that stand open, by their numbers.
    open: Vec<(u8, Home)>,
}

/// Whether an outline is in one piece, so that floors are laid in it.
fn is_whole(outline: &[Plan]) -> bool {
    let laid: f64 = triangulate(outline)
        .iter()
        .map(|three| signed_area_m2(&three.map(|corner| outline[corner])).max(0.0))
        .sum();
    (laid - signed_area_m2(outline)).abs() < 0.05
}

/// The storeys over a floor that is `floor_m` over the building's base.
fn storeys(walls: &Walls<'_>, floor_m: f64) -> Vec<Level> {
    let under_roof_m = walls.height_m() - UNDER_ROOF_M;
    let mut floors = vec![floor_m];
    for next_m in walls.storeys_m() {
        let rise_m = next_m - floors.last().copied().unwrap_or(floor_m);
        if rise_m < LEAST_ROOM_M + SLAB_M {
            continue;
        }
        if rise_m > MOST_RISE_M
            || under_roof_m - next_m < LEAST_ROOM_M
            || floors.len() == MOST_STOREYS
        {
            break;
        }
        floors.push(next_m);
    }
    let over = floors.iter().skip(1).map(|next_m| next_m - SLAB_M);
    let top_m = floors
        .last()
        .map_or(under_roof_m, |last_m| last_m + MOST_ROOM_M);
    let ceilings = over.chain([under_roof_m.min(top_m)]);
    let levels = floors.iter().zip(ceilings);
    levels
        .map(|(floor_m, ceiling_m)| Level {
            floor_m: *floor_m,
            ceiling_m,
        })
        .collect()
}

impl Block {
    /// The halls behind the street door of a building of flats with these walls and corners,
    /// which run counter-clockwise. `None` where there is no room for them, no second storey, or
    /// no flat, and where the record says of none.
    pub(crate) fn of(walls: &Walls<'_>, corners: &[Plan], doorway: &Doorway) -> Option<Self> {
        let open = doorway.flats?;
        let levels = storeys(walls, doorway.hole.2 + FLOOR_LIFT_M);
        if levels.len() < 2 {
            return None;
        }
        let (_, from, along, length_m) =
            sides(corners).find(|(index, ..)| *index == doorway.wall)?;
        let inward = (-along.1, along.0);
        let middle_m = f64::midpoint(doorway.hole.0, doorway.hole.1);
        let mut best: Option<(f64, Frame, f64, [Option<Stack>; 2])> = None;
        for has_passage in [false, true] {
            let wide_m = wide_m(has_passage);
            for place in 0..PLACES {
                let share = place as f64 / (PLACES - 1) as f64;
                let door_m = DOOR_FROM_SIDE_M + (wide_m - 2.0 * DOOR_FROM_SIDE_M) * share;
                let start_m = middle_m - door_m;
                if start_m < 0.0 || start_m + wide_m > length_m {
                    continue;
                }
                let frame = Frame {
                    from: (from.0 + along.0 * start_m, from.1 + along.1 * start_m),
                    along,
                    inward,
                };
                if !has_room(corners, &frame, wide_m) {
                    continue;
                }
                let stack = |door: FlatDoor| {
                    let outline = flat_outline(corners, &frame, &door, doorway.deep_m)?;
                    Some(Stack { door, outline })
                };
                let stacks = if has_passage {
                    [stack(FlatDoor::BEHIND), None]
                } else {
                    [stack(FlatDoor::LEFT), stack(FlatDoor::RIGHT)]
                };
                let count = stacks.iter().flatten().count() as f64;
                let areas = stacks
                    .iter()
                    .flatten()
                    .map(|it| signed_area_m2(&it.outline));
                // Two flats are better than one that is larger.
                let worth = count * 1000.0 + areas.sum::<f64>();
                if count > 0.0 && best.as_ref().is_none_or(|best| worth > best.0 + 1.0) {
                    best = Some((worth, frame, door_m, stacks));
                }
            }
        }
        let (_, frame, door_m, stacks) = best?;
        let wide_m = wide_m(stacks.iter().flatten().any(|stack| stack.door.across));
        let mut outline = vec![(0.0, 0.0), (wide_m, 0.0)];
        if wide_m > WIDE_M {
            outline.extend([(wide_m, CORE_DEEP_M), (WIDE_M, CORE_DEEP_M)]);
        }
        outline.extend([(WIDE_M, HALL_M), (0.0, HALL_M)]);
        let outline: Vec<Plan> = outline.into_iter().map(|at| frame.at(at)).collect();
        let door = frame.at((door_m, 0.0));
        let halls = levels
            .iter()
            .map(|level| Home::one_room(outline.clone(), *level, (door, inward)))
            .collect();
        let mut block = Self {
            frame,
            door_m,
            halls,
            stacks,
            open: Vec::new(),
        };
        for flat in open {
            let is_known = block.open.iter().any(|(known, _)| *known == flat);
            if let Some(home) = block.flat(flat).filter(|_| !is_known) {
                block.open.push((flat, home));
            }
        }
        Some(block)
    }

    /// The rooms of the flat of a number, if there is one.
    pub(crate) fn flat(&self, flat: u8) -> Option<Home> {
        let (storey, side) = place_of(flat)?;
        let hall = self.halls.get(storey)?;
        let level = hall.levels.first()?;
        let Stack { door, outline } = self.stacks.get(side)?.as_ref()?;
        let middle = self.frame.at(door.at(door.middle_m(), 0.0));
        let out = self.frame.way(door.out());
        let inward = (-out.0, -out.1);
        Some(Home::one_room(outline.clone(), *level, (middle, inward)))
    }

    /// The door of a flat and the storey it is on.
    fn door_of(&self, flat: u8) -> Option<(usize, FlatDoor)> {
        let (storey, side) = place_of(flat)?;
        let stack = self.stacks.get(side)?.as_ref()?;
        Some((storey, stack.door))
    }

    /// The rooms of the flats that stand open.
    pub(crate) fn open_flats(&self) -> impl Iterator<Item = &Home> {
        self.open.iter().map(|(_, home)| home)
    }

    /// Every room there is to walk in: the halls from below, and then the flats.
    pub(crate) fn rooms(&self) -> impl Iterator<Item = &Home> {
        self.halls.iter().chain(self.open_flats())
    }

    /// Every room there is to walk in, the halls from below and then the flats, with the walls
    /// between them.
    pub(crate) fn as_rooms(&self, building: u32, site: &Site, base_m: f64) -> Vec<HomeRoom> {
        let halls = self.halls.iter().enumerate();
        let halls = halls
            .map(|(storey, hall)| (hall, self.walls_round_hall(storey), self.overhead(storey)));
        let flats = self.open.iter();
        let flats =
            flats.map(|(flat, home)| (home, self.walls_round_flat(*flat, home), Vec::new()));
        let mut found = Vec::new();
        for (home, walls, overhead) in halls.chain(flats) {
            for mut room in home.as_rooms(building, site, base_m) {
                let (low_m, high_m) = (room.floor_m - base_m, room.ceiling_m - room.floor_m);
                let world = |at: Plan, over_m: f64| site.world(at.0, at.1, low_m + over_m);
                let upright = walls.iter().map(|(from, to)| InnerWall {
                    foot: world(*from, 0.0),
                    along: world(*to, 0.0) - world(*from, 0.0),
                    up: world(*from, high_m) - world(*from, 0.0),
                });
                let overhead = overhead.iter().map(|piece| {
                    let [foot, beside, top] = piece.map(|(at, over_m)| world(at, over_m));
                    InnerWall {
                        foot,
                        along: beside - foot,
                        up: top - foot,
                    }
                });
                room.walls = upright.chain(overhead).collect();
                found.push(room);
            }
        }
        found
    }

    /// The walls round the hall of a storey, its stairs and its lift, but where a flat stands
    /// open: each from where to where.
    fn walls_round_hall(&self, storey: usize) -> Vec<(Plan, Plan)> {
        let far_m = HALL_M + FLIGHT_DEEP_M;
        let (between_m, cabin_far_m) = (f64::midpoint(BETWEEN_M.0, BETWEEN_M.1), CABIN_DEEP_M.1);
        let mut walls = vec![
            ((ON_M.1, HALL_M), (WIDE_M, HALL_M)),
            ((0.0, HALL_M), (0.0, CORE_DEEP_M)),
            ((ON_M.1, HALL_M), (ON_M.1, CORE_DEEP_M)),
            ((0.0, CORE_DEEP_M), (ON_M.1, CORE_DEEP_M)),
            ((between_m, HALL_M), (between_m, far_m)),
            ((CABIN_M.0, HALL_M), (CABIN_M.0, cabin_far_m)),
            ((CABIN_M.1, HALL_M), (CABIN_M.1, cabin_far_m)),
            ((CABIN_M.0, cabin_far_m), (CABIN_M.1, cabin_far_m)),
        ];
        let is_open = |side: usize| {
            let number = u8::try_from(storey * FLATS_ON_A_STOREY + side + 1);
            number.is_ok_and(|number| self.is_open(number))
        };
        let has_passage = self.stacks.iter().flatten().any(|it| it.door.across);
        let behind = FlatDoor::BEHIND;
        // The wall along which a door is, how far that goes, and whether the flat is open.
        let doors = if has_passage {
            walls.push(((0.0, 0.0), (0.0, HALL_M)));
            walls.push(((WIDE_M, HALL_M), (WIDE_M, CORE_DEEP_M)));
            let right_m = WIDE_M + PASSAGE_M;
            walls.push(((right_m, 0.0), (right_m, CORE_DEEP_M)));
            vec![(behind, (WIDE_M, right_m), is_open(0))]
        } else {
            vec![
                (FlatDoor::LEFT, (0.0, HALL_M), is_open(0)),
                (FlatDoor::RIGHT, (0.0, HALL_M), is_open(1)),
            ]
        };
        for (door, (from, to), is_open) in doors {
            let mut pieces = vec![(from, to)];
            if is_open {
                pieces = vec![(from, door.span_m.0), (door.span_m.1, to)];
            }
            walls.extend(
                pieces
                    .into_iter()
                    .map(|(from, to)| (door.at(from, 0.0), door.at(to, 0.0))),
            );
        }
        walls
            .into_iter()
            .map(|(from, to)| (self.frame.at(from), self.frame.at(to)))
            .collect()
    }

    /// What is over people's heads on a storey but its ceiling, as flat pieces: the two flights of
    /// stairs up from it with the landing between them, and the top of the lift's cabin. Each is
    /// the two ends of one side and what is over or behind the first of them, with how high each
    /// is over the floor of the storey, in metres.
    fn overhead(&self, storey: usize) -> Vec<[(Plan, f64); 3]> {
        let far_m = HALL_M + FLIGHT_DEEP_M;
        let piece = |x: Plan, y: Plan, up: Plan| {
            let at = |x, y| self.frame.at((x, y));
            [
                (at(x.0, y.0), up.0),
                (at(x.1, y.0), up.0),
                (at(x.0, y.1), up.1),
            ]
        };
        let mut pieces = vec![piece(CABIN_M, CABIN_DEEP_M, (CABIN_HIGH_M, CABIN_HIGH_M))];
        if let Some((first, second, riser_m)) = self.steps(storey) {
            let half_m = riser_m * f64::from(first);
            let next_m = riser_m * f64::from(first + second);
            pieces.extend([
                piece(UP_M, (HALL_M, far_m), (0.0, half_m)),
                piece((UP_M.0, ON_M.1), (far_m, CORE_DEEP_M), (half_m, half_m)),
                piece(ON_M, (far_m, HALL_M), (half_m, next_m)),
            ]);
        }
        pieces
    }

    /// The walls round a flat, but for its doorway.
    fn walls_round_flat(&self, flat: u8, home: &Home) -> Vec<(Plan, Plan)> {
        let holes: Vec<(Plan, Plan, Hole)> = self.hole_in_flat(flat).into_iter().collect();
        let mut walls = Vec::new();
        for (_, foot, along, length_m) in sides(&home.outline) {
            let at = |along_m: f64| (foot.0 + along.0 * along_m, foot.1 + along.1 * along_m);
            let mut from_m = 0.0;
            for hole in crate::home::holes_on(&holes, foot, along) {
                walls.push((at(from_m), at(hole.0)));
                from_m = hole.1;
            }
            walls.push((at(from_m), at(length_m)));
        }
        walls
    }

    /// What a flat is called: its storey, counted from the street, and which of those on it it is.
    fn name(flat: u8) -> Option<u32> {
        let (storey, side) = place_of(flat)?;
        Some((storey as u32 + 1) * 100 + side as u32 + 1)
    }

    /// The numbers of all flats.
    fn numbers(&self) -> impl Iterator<Item = u8> + '_ {
        (0..self.halls.len()).flat_map(move |storey| {
            (0..2)
                .filter(|side| self.stacks[*side].is_some())
                .filter_map(move |side| u8::try_from(storey * FLATS_ON_A_STOREY + side + 1).ok())
        })
    }

    pub(crate) fn is_open(&self, flat: u8) -> bool {
        self.open.iter().any(|(open, _)| *open == flat)
    }

    /// How high the floor and the ceiling of a storey are over the building's base, in metres.
    fn level(&self, storey: usize) -> Level {
        let level = self.halls.get(storey).and_then(|hall| hall.levels.first());
        level.copied().unwrap_or(Level {
            floor_m: 0.0,
            ceiling_m: 0.0,
        })
    }

    /// The holes in the insides of the walls of the hall of a storey, each with a place on its
    /// wall and one metre along that: with the doors of the flats that stand open, or of `all`.
    fn holes_in_hall(&self, storey: usize, all: bool) -> Vec<(Plan, Plan, Hole)> {
        let Level { floor_m, ceiling_m } = self.level(storey);
        let up = (floor_m, floor_m + FLAT_DOOR_HIGH_M);
        let doors = self
            .numbers()
            .filter(|flat| all || self.is_open(*flat))
            .filter_map(|flat| self.door_of(flat));
        let mut holes: Vec<(Plan, Plan, Hole)> = doors
            .filter(|(on, _)| *on == storey)
            .map(|(_, door)| door.hole(&self.frame, true, up))
            .collect();
        // The second flight comes out over a wall on the lowest storey.
        let stairs_to = if storey == 0 { UP_M.1 } else { ON_M.1 };
        let back = (self.frame.at((0.0, HALL_M)), self.frame.way((-1.0, 0.0)));
        holes.push((back.0, back.1, (-stairs_to, -UP_M.0, floor_m, ceiling_m)));
        let lift_m = floor_m + LIFT_DOOR_HIGH_M;
        let lift = (-LIFT_DOOR_M.1, -LIFT_DOOR_M.0, floor_m, lift_m);
        holes.push((back.0, back.1, lift));
        holes
    }

    /// The hole in the inside of its walls for the door of a flat.
    fn hole_in_flat(&self, flat: u8) -> Option<(Plan, Plan, Hole)> {
        let (storey, door) = self.door_of(flat)?;
        let floor_m = self.level(storey).floor_m;
        let up = (floor_m, floor_m + FLAT_DOOR_HIGH_M);
        Some(door.hole(&self.frame, false, up))
    }

    /// Adds the halls, the stairs, the lift and the rooms of the flats that stand open. `inner`
    /// are the holes in the insides of the outer walls. What is only there to be seen is left out
    /// unless it `sees`.
    pub(crate) fn add(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        inner: &[(Plan, Plan, Hole)],
        (sees, near): (bool, bool),
        floor_color: [u8; 3],
    ) {
        for (storey, hall) in self.halls.iter().enumerate() {
            let mut holes = inner.to_vec();
            holes.extend(self.holes_in_hall(storey, false));
            hall.add_bare(
                mesh,
                site,
                (&holes, HALL_FLOOR),
                Some(Under::Stairwell).filter(|_| sees && near),
            );
            if sees && near {
                // No board runs across a door that is shut.
                holes.extend(self.holes_in_hall(storey, true));
                self.add_hall_boards(mesh, site, hall, &holes);
            }
        }
        self.add_things(mesh, site, inner, (sees, near));
        for (flat, home) in &self.open {
            let mut holes = inner.to_vec();
            holes.extend(self.hole_in_flat(*flat));
            home.add_bare(
                mesh,
                site,
                (&holes, floor_color),
                Some(Under::Home).filter(|_| sees && near),
            );
            home.add_things(mesh, site, &holes, (sees, near));
        }
        let within = Within {
            site,
            frame: self.frame,
        };
        self.add_stairs(mesh, &within);
        if self.stacks.iter().flatten().any(|stack| stack.door.across) {
            self.add_corner(mesh, &within);
        }
        for storey in 0..self.halls.len() {
            self.add_cabin(mesh, &within, storey);
        }
        for flat in self.numbers() {
            self.add_flat_door(mesh, &within, flat);
        }
        if sees {
            self.add_words(mesh, &within);
        }
    }

    fn add_hall_boards(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        hall: &Home,
        holes: &[(Plan, Plan, Hole)],
    ) {
        for level in &hall.levels {
            for (_, foot, along, length_m) in sides(&hall.outline) {
                let into = (-along.1, along.0);
                let here = crate::home::holes_on(holes, foot, along);
                let placed = Placed { foot, along, into };
                let heights = (level.floor_m, level.ceiling_m);
                add_boards(mesh, site, &placed, length_m, heights, &here);
            }
        }
    }

    /// Closes the corner of the halls between the lift and the passage beside it.
    fn add_corner(&self, mesh: &mut BuiltMesh, within: &Within<'_>) {
        let d = WALL_THICKNESS_M;
        let inside = linear(INSIDE_WALL, 1.0);
        for storey in 0..self.halls.len() {
            let Level { floor_m, ceiling_m } = self.level(storey);
            for (from, to, toward) in [
                (
                    (WIDE_M, HALL_M - d),
                    (WIDE_M + d, HALL_M - d),
                    (0.0, -1.0, 0.0),
                ),
                (
                    (WIDE_M + d, HALL_M - d),
                    (WIDE_M + d, HALL_M),
                    (1.0, 0.0, 0.0),
                ),
            ] {
                let wall = [
                    (from.0, from.1, floor_m),
                    (to.0, to.1, floor_m),
                    (to.0, to.1, ceiling_m),
                    (from.0, from.1, ceiling_m),
                ];
                within.face(mesh, wall, toward, inside);
            }
        }
    }

    /// The steps from the hall of a storey to the landing over it, and from there to the next.
    fn steps(&self, storey: usize) -> Option<(u32, u32, f64)> {
        let next = self.halls.get(storey + 1).map(|_| self.level(storey + 1))?;
        let rise_m = next.floor_m - self.level(storey).floor_m;
        let all = (rise_m / RISER_M).ceil().max(4.0) as u32;
        let first = all.div_ceil(2);
        Some((first, all - first, rise_m / f64::from(all)))
    }

    fn add_stairs(&self, mesh: &mut BuiltMesh, within: &Within<'_>) {
        let (stair, rail) = (linear(STAIR_COLOR, 1.0), linear(RAIL_COLOR, 1.0));
        let inside = linear(INSIDE_WALL, 1.0);
        let top = self.halls.len().saturating_sub(1);
        let (foot_m, last) = (self.level(0).floor_m, self.level(top));
        let far_m = HALL_M + FLIGHT_DEEP_M;
        let end_m = CORE_DEEP_M - WALL_THICKNESS_M;
        for storey in 0..top {
            let Some((first, second, riser_m)) = self.steps(storey) else {
                continue;
            };
            let floor_m = self.level(storey).floor_m;
            let next_m = self.level(storey + 1).floor_m;
            // The last step of each flight is the floor it comes out on.
            let deep_m = |steps: u32| FLIGHT_DEEP_M / f64::from((steps - 1).max(1));
            let tread_m = deep_m(first);
            for step in 1..first {
                let high_m = floor_m + riser_m * f64::from(step);
                let y = HALL_M + tread_m * f64::from(step - 1);
                // The lowest flight is boxed in. Under the others there is room to climb.
                let low_m = if storey == 0 {
                    floor_m
                } else {
                    (high_m - FLIGHT_M).max(floor_m - SLAB_M)
                };
                within.block(mesh, (UP_M, (y, y + tread_m), (low_m, high_m)), stair);
            }
            let half_m = floor_m + riser_m * f64::from(first);
            let landing = (
                (UP_M.0, ON_M.1),
                (far_m, end_m),
                (half_m - FLIGHT_M, half_m),
            );
            within.block(mesh, landing, stair);
            let tread_m = deep_m(second);
            for step in 1..second {
                let high_m = half_m + riser_m * f64::from(step);
                let y = far_m - tread_m * f64::from(step);
                let up = (high_m - FLIGHT_M, high_m);
                within.block(mesh, (ON_M, (y, y + tread_m), up), stair);
            }
            // The thickness of the floor they come out on.
            let edge = [
                (UP_M.0, HALL_M, next_m - SLAB_M),
                (ON_M.1, HALL_M, next_m - SLAB_M),
                (ON_M.1, HALL_M, next_m),
                (UP_M.0, HALL_M, next_m),
            ];
            within.face(mesh, edge, (0.0, 1.0, 0.0), inside);
        }
        // The wall between the flights, and what keeps people on the top storey from falling.
        let rail_m = last.floor_m + RAIL_M;
        within.block(mesh, (BETWEEN_M, (HALL_M, far_m), (foot_m, rail_m)), inside);
        let before = ((UP_M.0, BETWEEN_M.1), (HALL_M - 0.06, HALL_M));
        within.block(mesh, (before.0, before.1, (last.floor_m, rail_m)), rail);
        // The walls round them, in one piece each from the lowest floor to the roof.
        let near_m = HALL_M - WALL_THICKNESS_M;
        let (low, high) = (foot_m, last.ceiling_m);
        for (x, toward) in [(UP_M.0, 1.0), (ON_M.1, -1.0)] {
            let wall = [
                (x, near_m, low),
                (x, end_m, low),
                (x, end_m, high),
                (x, near_m, high),
            ];
            within.face(mesh, wall, (toward, 0.0, 0.0), inside);
        }
        let back = [
            (UP_M.0, end_m, low),
            (ON_M.1, end_m, low),
            (ON_M.1, end_m, high),
            (UP_M.0, end_m, high),
        ];
        within.face(mesh, back, (0.0, -1.0, 0.0), inside);
        let over = [
            (UP_M.0, HALL_M, high),
            (ON_M.1, HALL_M, high),
            (ON_M.1, end_m, high),
            (UP_M.0, end_m, high),
        ];
        within.face(mesh, over, (0.0, 0.0, -1.0), linear(CEILING, 1.0));
    }

    /// Adds the cabin of the lift as it is behind the doors of a storey.
    fn add_cabin(&self, mesh: &mut BuiltMesh, within: &Within<'_>, storey: usize) {
        let floor_m = self.level(storey).floor_m;
        let high_m = floor_m + CABIN_HIGH_M;
        let door_m = floor_m + LIFT_DOOR_HIGH_M;
        let ((left, right), (near, far)) = (CABIN_M, CABIN_DEEP_M);
        let (wall, steel) = (linear(CABIN_COLOR, 1.0), linear(STEEL, 1.0));
        let floor = [
            (left, HALL_M, floor_m),
            (right, HALL_M, floor_m),
            (right, far, floor_m),
            (left, far, floor_m),
        ];
        within.face(mesh, floor, (0.0, 0.0, 1.0), linear(CABIN_FLOOR, 1.0));
        let over = floor.map(|(x, y, _)| (x, y, high_m));
        within.face(mesh, over, (0.0, 0.0, -1.0), linear(CEILING, 1.0));
        let upright = |from: Plan, to: Plan, low: f64, high: f64| {
            [
                (from.0, from.1, low),
                (to.0, to.1, low),
                (to.0, to.1, high),
                (from.0, from.1, high),
            ]
        };
        let (door_from, door_to) = LIFT_DOOR_M;
        for (corners, toward, color) in [
            (
                upright((left, near), (left, far), floor_m, high_m),
                (1.0, 0.0, 0.0),
                wall,
            ),
            (
                upright((right, near), (right, far), floor_m, high_m),
                (-1.0, 0.0, 0.0),
                wall,
            ),
            (
                upright((left, far), (right, far), floor_m, high_m),
                (0.0, -1.0, 0.0),
                wall,
            ),
            // Beside and over its doors, seen from within.
            (
                upright((left, near), (door_from, near), floor_m, high_m),
                (0.0, 1.0, 0.0),
                steel,
            ),
            (
                upright((door_to, near), (right, near), floor_m, high_m),
                (0.0, 1.0, 0.0),
                steel,
            ),
            (
                upright((door_from, near), (door_to, near), door_m, high_m),
                (0.0, 1.0, 0.0),
                steel,
            ),
        ] {
            within.face(mesh, corners, toward, color);
        }
        let through = (HALL_M - WALL_THICKNESS_M, near);
        within.jambs(mesh, true, LIFT_DOOR_M, through, (floor_m, door_m), steel);
        // The buttons are to the right of whoever comes in.
        let high = (floor_m + 0.95, floor_m + 1.45);
        let panel = ((right - 0.015, right), (near + 0.12, near + 0.3), high);
        within.block(mesh, panel, linear(PANEL_COLOR, 1.0));
        for button in 0..4 {
            let up_m = high.0 + 0.07 + 0.11 * f64::from(button);
            let round = ((right - 0.02, right - 0.01), (near + 0.19, near + 0.23));
            let lit = linear(BUTTON_COLOR, 1.0);
            within.block(mesh, (round.0, round.1, (up_m, up_m + 0.04)), lit);
        }
    }

    /// Adds the door of a flat: shut in its frame, or standing open in it.
    fn add_flat_door(&self, mesh: &mut BuiltMesh, within: &Within<'_>, flat: u8) {
        let Some((storey, door)) = self.door_of(flat) else {
            return;
        };
        let floor_m = self.level(storey).floor_m;
        let high_m = floor_m + FLAT_DOOR_HIGH_M;
        let (from, to) = door.span_m;
        let (wide, out) = FRAME_M;
        // From where to where along the wall, out from its inside into the hall, and up.
        let block = |mesh: &mut BuiltMesh, along: Plan, thick: Plan, up: Plan, color: [f32; 4]| {
            let a = door.at(along.0, WALL_THICKNESS_M + thick.0);
            let b = door.at(along.1, WALL_THICKNESS_M + thick.1);
            let (x, y) = ((a.0.min(b.0), a.0.max(b.0)), (a.1.min(b.1), a.1.max(b.1)));
            within.block(mesh, (x, y, up), color);
        };
        let frame = linear(FRAME_COLOR, 1.0);
        for (along, up) in [
            ((from - wide, from), (floor_m, high_m + wide)),
            ((to, to + wide), (floor_m, high_m + wide)),
            ((from, to), (high_m, high_m + wide)),
        ] {
            block(mesh, along, (0.0, out), up, frame);
        }
        let (leaf, knob) = (linear(LEAF_COLOR, 1.0), linear(KNOB_COLOR, 1.0));
        if self.is_open(flat) {
            let through = (
                door.wall_m - WALL_THICKNESS_M,
                door.wall_m + WALL_THICKNESS_M,
            );
            let up = (floor_m, high_m);
            within.jambs(mesh, door.across, door.span_m, through, up, frame);
            // It stands into the flat, about one end of its doorway.
            let edge_m = 2.0 * WALL_THICKNESS_M;
            let open = (-edge_m - (to - from), -edge_m);
            block(
                mesh,
                (from - LEAF_M, from),
                open,
                (floor_m + 0.01, high_m),
                leaf,
            );
        } else {
            block(mesh, (from, to), (0.0, out * 0.5), (floor_m, high_m), leaf);
            let up = (floor_m + 0.98, floor_m + 1.04);
            block(
                mesh,
                (to - 0.12, to - 0.07),
                (0.0, out * 0.5 + 0.05),
                up,
                knob,
            );
        }
    }

    /// Adds the numbers over the doors and of the storeys.
    fn add_words(&self, mesh: &mut BuiltMesh, within: &Within<'_>) {
        let color = linear(LETTER_COLOR, 1.0);
        for flat in self.numbers() {
            let (Some((storey, door)), Some(name)) = (self.door_of(flat), Self::name(flat)) else {
                continue;
            };
            let floor_m = self.level(storey).floor_m;
            let toward = door.out();
            // The way to the right of whoever stands before it.
            let right = if door.across { -door.sign } else { door.sign };
            let (quads, _) = letters(&name.to_string(), NUMBER_M.0, 1.0);
            for quad in quads {
                let corners = quad.map(|(across, up)| {
                    let along_m = door.middle_m() + across * right;
                    let (x, y) = door.at(along_m, WALL_THICKNESS_M + PAINT_OUT_M);
                    (x, y, floor_m + NUMBER_M.1 + up)
                });
                within.face(mesh, corners, (toward.0, toward.1, 0.0), color);
            }
        }
        // The number of the storey is on the wall between the stairs and the lift.
        let y = HALL_M - WALL_THICKNESS_M - PAINT_OUT_M;
        let middle = f64::midpoint(ON_M.1, LIFT_DOOR_M.0);
        for storey in 0..self.halls.len() {
            let floor_m = self.level(storey).floor_m;
            let (quads, _) = letters(&(storey + 1).to_string(), STOREY_M.0, 0.6);
            for quad in quads {
                let corners =
                    quad.map(|(across, up)| (middle + across, y, floor_m + STOREY_M.1 + up));
                within.face(mesh, corners, (0.0, -1.0, 0.0), color);
            }
        }
    }

    /// Places all over the floor of the lowest storey.
    fn ground(&self, site: &Site) -> Vec<DVec3> {
        let floor_m = self.level(0).floor_m;
        let flats = self.stacks.iter().flatten().map(|stack| &stack.outline);
        let wide_m = wide_m(self.stacks.iter().flatten().any(|stack| stack.door.across));
        let halls = [
            (0.0, 0.0),
            (wide_m, 0.0),
            (wide_m, CORE_DEEP_M),
            (0.0, CORE_DEEP_M),
        ];
        let halls = halls.map(|at| self.frame.at(at)).to_vec();
        let mut found = Vec::new();
        for outline in flats.chain([&halls]) {
            let bounds = |axis: fn(&Plan) -> f64| {
                let all = outline.iter().map(axis);
                all.fold((f64::INFINITY, f64::NEG_INFINITY), |range, at| {
                    (range.0.min(at), range.1.max(at))
                })
            };
            let every = |(least, most): Plan| {
                let count = ((most - least) / GROUND_EVERY_M).ceil().max(0.0) as u32;
                (0..=count).map(move |step| least + f64::from(step) * GROUND_EVERY_M)
            };
            for east in every(bounds(|at| at.0)) {
                for north in every(bounds(|at| at.1)) {
                    if holds_point(outline, (east, north)) {
                        found.push(site.world(east, north, floor_m));
                    }
                }
            }
        }
        found
    }

    /// The way from the hall of a storey up to the next, by where people turn, each with its
    /// height over the building's base.
    fn way_up(&self, storey: usize) -> Vec<(Plan, f64)> {
        let Some((first, _, riser_m)) = self.steps(storey) else {
            return Vec::new();
        };
        let (floor_m, next_m) = (self.level(storey).floor_m, self.level(storey + 1).floor_m);
        let half_m = floor_m + riser_m * f64::from(first);
        let (up, on) = (f64::midpoint(UP_M.0, UP_M.1), f64::midpoint(ON_M.0, ON_M.1));
        let far = HALL_M + FLIGHT_DEEP_M;
        let turn = far + (LANDING_M - WALL_THICKNESS_M) * 0.5;
        [
            ((up, HALL_M - 0.5), floor_m),
            ((up, HALL_M), floor_m),
            ((up, far), half_m),
            ((up, turn), half_m),
            ((on, turn), half_m),
            ((on, far), half_m),
            ((on, HALL_M), next_m),
            ((on, HALL_M - 0.5), next_m),
        ]
        .map(|(at, up_m)| (self.frame.at(at), up_m))
        .to_vec()
    }

    /// The way from before the door of a flat out into the street, by where people turn.
    pub(crate) fn way_out(&self, site: &Site, flat: u8) -> Vec<DVec3> {
        let Some((storey, _)) = place_of(flat) else {
            return Vec::new();
        };
        let mut way = Vec::new();
        for under in (0..storey).rev() {
            way.extend(self.way_up(under).into_iter().rev());
        }
        way.push((self.frame.at((self.door_m, 1.0)), self.level(0).floor_m));
        way.push((self.frame.at((self.door_m, -0.6)), self.level(0).floor_m));
        way.into_iter()
            .map(|((east, north), up_m)| site.world(east, north, up_m))
            .collect()
    }
}

/// How wide the halls are, with the passage to a flat behind them or without, in metres.
fn wide_m(has_passage: bool) -> f64 {
    if has_passage {
        WIDE_M + PASSAGE_M
    } else {
        WIDE_M
    }
}

/// Whether there is floor for halls so wide and all behind them.
fn has_room(corners: &[Plan], frame: &Frame, wide_m: f64) -> bool {
    let steps = 12;
    let share = |step: i32| f64::from(step) / f64::from(steps);
    (0..=steps).all(|x| {
        (0..=steps).all(|y| {
            let at = (
                0.02 + (wide_m - 0.04) * share(x),
                0.02 + (CORE_DEEP_M - 0.04) * share(y),
            );
            holds_point(corners, frame.at(at))
        })
    })
}

/// The outline of the flats behind a door off the halls of a building with these corners, that
/// go only so deep, if there is room for them.
fn flat_outline(
    corners: &[Plan],
    frame: &Frame,
    door: &FlatDoor,
    deep_m: f64,
) -> Option<Vec<Plan>> {
    let middle = frame.at(door.at(door.middle_m(), 0.0));
    let out = frame.way(door.out());
    let (into, along) = ((-out.0, -out.1), (-out.1, out.0));
    let away = (-along.0, -along.1);
    let street = frame.at((0.0, 0.0));
    let cuts = if door.across {
        [
            (middle, out, 0.0),
            (middle, into, deep_m),
            (middle, along, FLAT_ASIDE_M),
            (middle, away, FLAT_ASIDE_M),
        ]
    } else {
        [
            (middle, out, 0.0),
            (middle, into, FLAT_ASIDE_M),
            (street, frame.inward, deep_m),
            (street, frame.inward, deep_m),
        ]
    };
    let mut outline = corners.to_vec();
    for (place, way, most) in cuts {
        outline = cut_off(&outline, place, way, most);
    }
    if outline.len() < 3 || signed_area_m2(&outline) < LEAST_FLAT_M2 || !is_whole(&outline) {
        return None;
    }
    // There has to be one wall all round its door.
    let need_m = (door.span_m.1 - door.span_m.0) * 0.5 + BESIDE_DOOR_M;
    let has_wall = sides(&outline).any(|(_, from, way, length_m)| {
        let off = (from.0 - middle.0, from.1 - middle.1);
        let aside_m = off.0 * out.0 + off.1 * out.1;
        let before_m = -(off.0 * way.0 + off.1 * way.1);
        (way.0 * out.0 + way.1 * out.1).abs() < 1e-3
            && aside_m.abs() < 1e-3
            && before_m > need_m
            && length_m - before_m > need_m
    });
    // And floor behind it.
    let is_floor = [0.4, 1.0, 1.8].into_iter().all(|in_m| {
        [-0.45, 0.45].into_iter().all(|aside_m| {
            holds_point(
                &outline,
                (
                    middle.0 + into.0 * in_m + along.0 * aside_m,
                    middle.1 + into.1 * in_m + along.1 * aside_m,
                ),
            )
        })
    });
    (has_wall && is_floor).then_some(outline)
}

/// A place to the right of the left side of the halls, in from the street wall and over the
/// building's base, in metres.
type Spatial = (f64, f64, f64);

/// The halls as things are put into them.
struct Within<'a> {
    site: &'a Site,
    frame: Frame,
}

impl Within<'_> {
    fn world(&self, (x, y, z): Spatial) -> DVec3 {
        let (east, north) = self.frame.at((x, y));
        self.site.world(east, north, z)
    }

    /// Adds a flat face that is seen from the side `toward`.
    fn face(&self, mesh: &mut BuiltMesh, corners: [Spatial; 4], toward: Spatial, color: [f32; 4]) {
        let origin = self.world((0.0, 0.0, 0.0));
        let toward = self.world(toward) - origin;
        let mut places = corners.map(|at| self.world(at));
        let normal = (places[1] - places[0]).cross(places[2] - places[0]);
        if normal.dot(toward) < 0.0 {
            places.reverse();
        }
        mesh.quad(places, color);
    }

    /// Adds a box from where to where across, in and up.
    fn block(&self, mesh: &mut BuiltMesh, sizes: (Plan, Plan, Plan), color: [f32; 4]) {
        let placed = Placed {
            foot: self.frame.from,
            along: self.frame.along,
            into: self.frame.inward,
        };
        add_box(mesh, self.site, &placed, sizes, color);
    }

    /// Adds what is seen in the thickness of a wall round a doorway: its two sides, what is over
    /// it and its sill. The wall runs `across` the halls or into them.
    fn jambs(
        &self,
        mesh: &mut BuiltMesh,
        across: bool,
        (from, to): Plan,
        (near, far): Plan,
        (low, high): Plan,
        color: [f32; 4],
    ) {
        let at = |along: f64, through: f64, up: f64| {
            if across {
                (along, through, up)
            } else {
                (through, along, up)
            }
        };
        for (along, toward) in [(from, 1.0), (to, -1.0)] {
            let side = [
                at(along, near, low),
                at(along, far, low),
                at(along, far, high),
                at(along, near, high),
            ];
            self.face(mesh, side, at(toward, 0.0, 0.0), color);
        }
        for (up, toward) in [(low, 1.0), (high, -1.0)] {
            let level = [
                at(from, near, up),
                at(to, near, up),
                at(to, far, up),
                at(from, far, up),
            ];
            self.face(mesh, level, (0.0, 0.0, toward), color);
        }
    }
}

/// A storey of a building of flats, for whoever is in its hall.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatsStorey {
    /// The middle of its hall on the floor, in Earth-centred metres.
    pub middle: DVec3,
    /// How high the floor and the ceiling are, in metres above the ellipsoid.
    pub floor_m: f64,
    /// See `floor_m`.
    pub ceiling_m: f64,
    /// Where somebody stands who calls the lift, and the middle of its cabin, on the floor, in
    /// Earth-centred metres.
    pub before_lift: DVec3,
    /// See `before_lift`.
    pub cabin: DVec3,
    /// The left and the right half of the doors of the lift as seen from the hall, each as it is
    /// shut. They slide apart.
    pub lift_doors: [DoorPart; 2],
    /// The way up to the next storey, by where people turn, in Earth-centred metres. Nothing for
    /// the highest.
    pub way_up: Vec<DVec3>,
}

/// A flat off a hall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flat {
    /// Its number in the building's record, from 1.
    pub number: u8,
    /// What is written over its door.
    pub name: u32,
    /// The storey it is on: 0 is that of the street door.
    pub storey: usize,
    /// The middle of its doorway on the floor, on the side of the hall, in Earth-centred metres.
    pub door: DVec3,
    /// The compass direction out of it into the hall, in radians.
    pub outward_rad: f64,
    /// How much floor it has, in square metres.
    pub floor_m2: f64,
}

/// What there is behind the street door of a building of flats.
#[derive(Debug, Clone, PartialEq)]
pub struct FlatsInside {
    /// Its storeys from below: at least two.
    pub storeys: Vec<FlatsStorey>,
    /// Its flats, those of the lowest storey first.
    pub flats: Vec<Flat>,
    /// How far the cabin of the lift goes to either side of its middle, and in and out from it,
    /// in metres.
    pub cabin_half_m: (f64, f64),
    /// Places all over the floor of its lowest storey, that has to lie over the ground at each of
    /// them, in Earth-centred metres.
    pub ground: Vec<DVec3>,
}

fn compass_rad(way: Plan) -> f64 {
    way.0.atan2(way.1).rem_euclid(2.0 * PI)
}

/// The halls of a building of a tile whose record is `lost`, with where its first corner is.
pub(crate) fn block_of(tile: &BuiltTile, building: u32, lost: u64) -> Option<(Site, Block)> {
    let lost_walls = |_: u32| lost;
    let mut doors = OpenDoors::of(tile, &lost_walls);
    let house = tile.buildings.get(building as usize)?;
    let (site, corners, doorway) = doors.doorway(building)?;
    let walls = Walls::of(house, &corners, is_reversed(house, &site), false);
    let block = Block::of(&walls, &corners, &doorway)?;
    Some((site, block))
}

/// The halls and the flats of a building of a tile whose record is `lost`. `None` for one that
/// is shut, and where there is no room for halls behind its street door: that leads into a flat.
pub fn flats_inside(tile: &BuiltTile, building: u32, lost: u64) -> Option<FlatsInside> {
    let (site, block) = block_of(tile, building, lost)?;
    let base_m = f64::from(tile.buildings.get(building as usize)?.base_m);
    let world = |at: Plan, up_m: f64| {
        let (east, north) = block.frame.at(at);
        site.world(east, north, up_m)
    };
    let lift = f64::midpoint(LIFT_DOOR_M.0, LIFT_DOOR_M.1);
    let cabin_y = f64::midpoint(CABIN_DEEP_M.0, CABIN_DEEP_M.1);
    let half_door_m = (LIFT_DOOR_M.1 - LIFT_DOOR_M.0) * 0.5;
    let storeys = (0..block.halls.len())
        .map(|storey| {
            let Level { floor_m, ceiling_m } = block.level(storey);
            let leaf = |from_middle: f64| DoorPart {
                shut: Spot {
                    at: world((lift + from_middle * half_door_m, HALL_M), floor_m),
                    heading_rad: compass_rad(block.frame.way((0.0, -1.0))),
                },
                size_m: (half_door_m, LIFT_DOOR_HIGH_M),
                color: linear(STEEL, 1.0),
            };
            FlatsStorey {
                middle: world((WIDE_M * 0.5, HALL_M * 0.5), floor_m),
                floor_m: base_m + floor_m,
                ceiling_m: base_m + ceiling_m,
                before_lift: world((lift, HALL_M - BEFORE_LIFT_M), floor_m),
                cabin: world((f64::midpoint(CABIN_M.0, CABIN_M.1), cabin_y), floor_m),
                lift_doors: [leaf(-0.5), leaf(0.5)],
                way_up: block
                    .way_up(storey)
                    .into_iter()
                    .map(|((east, north), up_m)| site.world(east, north, up_m))
                    .collect(),
            }
        })
        .collect();
    let flats = block
        .numbers()
        .filter_map(|number| {
            let home = block.flat(number)?;
            let (storey, _) = place_of(number)?;
            let ((east, north), inward) = home.door();
            let out = (-inward.0, -inward.1);
            let up_m = block.level(storey).floor_m;
            let d = WALL_THICKNESS_M;
            Some(Flat {
                number,
                name: Block::name(number)?,
                storey,
                door: site.world(east + out.0 * d, north + out.1 * d, up_m),
                outward_rad: compass_rad(out),
                floor_m2: signed_area_m2(&home.outline),
            })
        })
        .collect();
    Some(FlatsInside {
        storeys,
        flats,
        cabin_half_m: (
            (CABIN_M.1 - CABIN_M.0) * 0.5,
            (CABIN_DEEP_M.1 - CABIN_DEEP_M.0) * 0.5,
        ),
        ground: block.ground(&site),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use crate::home::tests::met;
    use crate::household::home_inside;
    use crate::mesh::OPEN_DOOR;
    use crate::tile::{GeoPoint, Purpose};
    use crate::{home_rooms, solid_as};
    use ow_geo::Geodetic;

    const OPEN: u64 = 1 << OPEN_DOOR;

    /// The sample's house made higher: a building of flats of several storeys.
    fn block() -> BuiltTile {
        let mut tile = street();
        tile.buildings[0].purpose = Purpose::Flats;
        tile.buildings[0].height_m = 15.0;
        tile
    }

    fn inside(tile: &BuiltTile) -> FlatsInside {
        flats_inside(tile, 0, with_hall(OPEN, &[])).expect("room for halls")
    }

    #[test]
    fn a_building_of_flats_has_halls_over_one_another_and_flats_off_them() {
        let tile = block();
        assert_eq!(flats_inside(&tile, 0, OPEN), None, "an open flat");
        assert_eq!(flats_inside(&tile, 0, 0), None, "it is shut");
        let found = inside(&tile);
        assert!(found.storeys.len() >= 3, "{}", found.storeys.len());
        for pair in found.storeys.windows(2) {
            assert!(pair[0].ceiling_m < pair[1].floor_m);
            assert!(!pair[0].way_up.is_empty());
        }
        assert!(found.storeys.last().is_some_and(|it| it.way_up.is_empty()));
        assert!(found.flats.len() >= found.storeys.len());
        assert!(!found.ground.is_empty());
        for flat in &found.flats {
            assert_eq!(flat.name / 100, flat.storey as u32 + 1);
            let height_m = Geodetic::from_ecef(flat.door).height_m;
            assert!((height_m - found.storeys[flat.storey].floor_m).abs() < 0.01);
            assert!(flat.floor_m2 >= LEAST_FLAT_M2);
        }
        // One storey has no upstairs.
        let mut low = tile;
        low.buildings[0].height_m = 4.0;
        assert_eq!(flats_inside(&low, 0, with_hall(OPEN, &[])), None);
    }

    #[test]
    fn only_the_flats_that_the_record_names_have_rooms() {
        let tile = block();
        let found = inside(&tile);
        let storeys = found.storeys.len();
        assert_eq!(home_rooms(&tile, &|_| with_hall(OPEN, &[])).len(), storeys);
        let last = *found.flats.last().expect("a flat");
        let first = found.flats[0];
        let both = with_hall(OPEN, &[last.number, first.number]);
        assert_eq!(home_rooms(&tile, &|_| both).len(), storeys + 2);
        let twice = with_hall(OPEN, &[last.number, last.number]);
        assert_eq!(home_rooms(&tile, &|_| twice).len(), storeys + 1);
        let none = with_hall(OPEN, &[63]);
        assert_eq!(home_rooms(&tile, &|_| none).len(), storeys);
        let home = home_inside(&tile, 0, both, last.number).expect("an open flat");
        assert!(!home.spots.is_empty());
        let height_m = Geodetic::from_ecef(home.door).height_m;
        assert!((height_m - found.storeys[last.storey].floor_m).abs() < 0.02);
        assert!(home.way_out.len() > 8, "{:?}", home.way_out);
        assert_eq!(
            home_inside(&tile, 0, with_hall(OPEN, &[first.number]), last.number),
            None,
            "it is shut"
        );
        // The first record is what is left when another takes its place.
        assert_eq!(with_hall(both, &[]), with_hall(OPEN, &[]));
    }

    #[test]
    fn the_halls_have_things_by_the_walls_and_every_way_through_them_is_free() {
        let tile = block();
        let (_, block) = block_of(&tile, 0, with_hall(OPEN, &[])).expect("room for halls");
        let mut count = 0;
        for storey in 0..block.halls.len() {
            let things = block.things(storey, &[]);
            count += things.len();
            let has_boxes = things
                .iter()
                .any(|it| it.look.0 == ow_props::Prop::WallOfLetterBoxes);
            assert_eq!(has_boxes, storey == 0);
            let frame = &block.frame;
            let free = |(x0, x1): Plan, (y0, y1): Plan| {
                [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|at| frame.at(at))
            };
            let wide_m = wide_m(block.stacks.iter().flatten().any(|it| it.door.across));
            for thing in &things {
                let ring = thing.ring(0.0);
                assert!(
                    ring.iter()
                        .all(|at| holds_point(&block.halls[storey].outline, *at)),
                    "{thing:?}"
                );
                // To the doors of the flats, the stairs and the lift.
                for way in [
                    free((0.15, wide_m - 0.5), (0.62, 1.4)),
                    free((0.15, 3.9), (0.62, HALL_M)),
                ] {
                    assert!(!crate::interior::touch(&ring, &way), "{storey}: {thing:?}");
                }
                if storey == 0 {
                    let way = free((block.door_m - 0.75, block.door_m + 0.75), (0.0, HALL_M));
                    assert!(!crate::interior::touch(&ring, &way), "{thing:?}");
                }
            }
        }
        assert!(count > block.halls.len(), "{count}");
    }

    #[test]
    fn the_stairs_can_be_climbed_from_the_street_to_the_top() {
        let tile = block();
        let found = inside(&tile);
        let mesh = solid_as(&tile, &|_| with_hall(OPEN, &[]), &|_| &[]);
        let up = found.storeys[0].middle.normalize_or(DVec3::Y);
        let mut climbed = 0;
        for storey in &found.storeys {
            let Some(first) = storey.way_up.first() else {
                continue;
            };
            let mut stands = *first;
            for (corner, turn) in storey.way_up.windows(2).enumerate() {
                let ahead = turn[1] - turn[0];
                let ahead = ahead - up * ahead.dot(up);
                // A little farther, and not onto the very edge of the floor.
                let ahead = ahead * (1.0 + 0.002 / ahead.length().max(0.01));
                for step in 1..=40 {
                    let at = turn[0] + ahead * (f64::from(step) / 40.0);
                    let at = at + up * (stands - at).dot(up);
                    let eye = at + up * 0.4;
                    let fell = met(&mesh, eye, eye - up * 3.0).expect("something to stand on");
                    let now_m = 0.4 - f64::from(fell) * 3.0;
                    assert!((-0.02..0.21).contains(&now_m), "{now_m} at {step}");
                    stands = at + up * now_m;
                    let feet = stands + up * 0.05;
                    let over = met(&mesh, feet, feet + up * 1.9);
                    assert!(over.is_none(), "{over:?} at {step} after {corner}");
                }
            }
            climbed += 1;
            let height_m = Geodetic::from_ecef(stands).height_m;
            assert!((height_m - found.storeys[climbed].floor_m).abs() < 0.03);
        }
        assert_eq!(climbed + 1, found.storeys.len());
    }

    #[test]
    fn a_flat_is_shut_until_its_number_is_in_the_record() {
        let tile = block();
        let found = inside(&tile);
        for flat in &found.flats {
            let up = flat.door.normalize_or(DVec3::Y);
            let middle = found.storeys[flat.storey].middle;
            let eye = middle + up * 1.2;
            let into = (flat.door - middle) * 1.8;
            let shut = solid_as(&tile, &|_| with_hall(OPEN, &[]), &|_| &[]);
            assert!(met(&shut, eye, eye + into).is_some(), "{flat:?}");
            let open = solid_as(&tile, &|_| with_hall(OPEN, &[flat.number]), &|_| &[]);
            assert!(met(&open, eye, eye + into).is_none(), "{flat:?}");
        }
    }

    #[test]
    fn the_walls_round_a_hall_and_a_flat_are_told_of_but_for_open_doors() {
        let tile = block();
        let found = inside(&tile);
        let flat = found.flats[0];
        let up = flat.door.normalize_or(DVec3::Y);
        let eye = found.storeys[flat.storey].middle + up * 1.2;
        let beyond = eye + (flat.door + up * 1.2 - eye) * 1.8;
        let is_met = |record: u64, from: DVec3, to: DVec3| {
            let rooms = home_rooms(&tile, &|_| record);
            let walls = rooms.iter().flat_map(|room| &room.walls);
            walls.into_iter().any(|wall| wall.met(from, to).is_some())
        };
        let (shut, open) = (with_hall(OPEN, &[]), with_hall(OPEN, &[flat.number]));
        assert!(is_met(shut, eye, beyond) && is_met(shut, beyond, eye));
        assert!(!is_met(open, eye, beyond) && !is_met(open, beyond, eye));
        // The lift's cabin and the wall of the other flat.
        assert!(is_met(open, eye, found.storeys[0].cabin + up * 1.2));
        assert!(is_met(open, eye, eye - (beyond - eye)));
    }

    #[test]
    fn a_flight_of_stairs_is_told_of_as_a_wall_that_leans() {
        let tile = block();
        let found = inside(&tile);
        let rooms = home_rooms(&tile, &|_| with_hall(OPEN, &[]));
        let way = &found.storeys[1].way_up;
        let up = way[0].normalize_or(DVec3::Y);
        let is_met = |from: DVec3, to: DVec3| {
            let walls = rooms[1].walls.iter();
            walls.into_iter().any(|wall| wall.met(from, to).is_some())
        };
        let flights: Vec<_> = way
            .windows(2)
            .filter(|turn| (turn[1] - turn[0]).dot(up) > 1.0)
            .collect();
        assert_eq!(flights.len(), 2);
        let cabin = found.storeys[1].cabin;
        assert!(is_met(cabin + up * 1.6, cabin + up * 2.4), "it has a top");
        for flight in flights {
            let middle = flight[0].lerp(flight[1], 0.5);
            assert!(is_met(middle - up * 0.8, middle + up * 0.8));
            // The look along it from over the shoulder is free.
            let back = flight[0] + (flight[1] - flight[0]) * 0.2;
            assert!(!is_met(middle + up * 1.6, back + up * 1.9));
        }
    }

    #[test]
    fn the_lift_has_a_cabin_behind_a_doorway_on_every_storey() {
        let tile = block();
        let found = inside(&tile);
        let mesh = solid_as(&tile, &|_| with_hall(OPEN, &[]), &|_| &[]);
        for storey in &found.storeys {
            let up = storey.cabin.normalize_or(DVec3::Y);
            // The doors are no part of the mesh, so the way in is free.
            let (from, to) = (storey.before_lift + up, storey.cabin + up);
            assert!(met(&mesh, from, to).is_none());
            let beyond = storey.cabin + (storey.cabin - storey.before_lift) * 2.0 + up;
            assert!(met(&mesh, to, beyond).is_some(), "it has a back");
            assert!(met(&mesh, to, to - up * 1.2).is_some(), "and a floor");
            let [left, right] = &storey.lift_doors;
            let between_m = left.shut.at.distance(right.shut.at);
            assert!((between_m - left.size_m.0).abs() < 1e-3);
        }
    }

    #[test]
    fn a_narrow_building_has_its_flats_behind_the_halls() {
        let mut tile = block();
        let house = &mut tile.buildings[0].footprint;
        let at = |east_m: f64, north_m: f64| {
            let share = |from: f64, to: f64, by: f64| from + (to - from) * by;
            GeoPoint::new(
                share(
                    house[0].longitude_deg,
                    house[1].longitude_deg,
                    east_m / 20.0,
                ),
                share(house[1].latitude_deg, house[2].latitude_deg, north_m / 10.0),
            )
        };
        *house = vec![at(0.0, 0.0), at(7.5, 0.0), at(7.5, 14.0), at(0.0, 14.0)];
        let found = inside(&tile);
        assert_eq!(found.flats.len(), found.storeys.len());
        assert!(found.flats.iter().all(|flat| flat.number % 2 == 1));
        let mesh = solid_as(&tile, &|_| with_hall(OPEN, &[3]), &|_| &[]);
        let flat = found.flats[1];
        let up = flat.door.normalize_or(DVec3::Y);
        let way = home_inside(&tile, 0, with_hall(OPEN, &[3]), 3).expect("an open flat");
        let eye = flat.door + up;
        assert!(met(&mesh, eye, way.hub + up).is_none());
    }
}
