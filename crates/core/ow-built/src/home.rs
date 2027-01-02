//! The inside of a house whose front door stands open: its rooms, one over
//! another, with stairs between them and windows to look out of.
//!
//! The map knows nothing of it, so it is ours, worked out from the outline and
//! the storeys that the windows outside show, the same for everybody who holds
//! the same tile.

use crate::bays::{add_bays, bays_taken};
use crate::ceilings::{Overhead, Under};
use crate::entrance::{Doorway, OpenDoors};
use crate::facade::Piece;
use crate::finish::{add_banister, add_boards, add_step};
use crate::flats::Block;
use crate::garage::Garage;
use crate::glass::{HOLLOW_M, InWall, Pane, Walls, add_hollow, add_splinters_in, overlap};
use crate::hall::{HallIn, add_solid_pieces, pieces_in};
use crate::interior::{Seen, Story, furnish, seed_of};
use crate::mesh::{
    BuiltMesh, CEILING, FLOOR, FLOOR_LIFT_M, Hole, INSIDE_WALL, Site, WALL_THICKNESS_M, linear,
    wall_pieces,
};
use crate::room::Behind;
use crate::tile::BuiltTile;
use ow_math::DVec3;
use ow_math::polygon::{holds_point, signed_area_m2, triangulate};

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// The least height of a room with an upper floor over it, and of one under the roof, in metres.
pub(crate) const LEAST_ROOM_M: f64 = 2.2;
/// The most a room under the roof is high, in metres.
pub(crate) const MOST_ROOM_M: f64 = 4.0;
/// How thick a floor between two rooms is, in metres.
pub(crate) const SLAB_M: f64 = 0.24;
/// How far the ceiling under the roof is below the top of the walls, in metres.
pub(crate) const UNDER_ROOF_M: f64 = 0.05;
/// How many floors of a house are opened at most.
const MOST_LEVELS: usize = 4;
/// The highest a step of the stairs is, the most and the least it is deep, and how wide the
/// stairs are, in metres.
const RISER_M: f64 = 0.19;
const TREAD_M: (f64, f64) = (0.26, 0.21);
const STAIRS_WIDE_M: f64 = 0.95;
/// How much floor there is before the first step and after the last, and beside the stairs, in
/// metres.
const LANDING_M: f64 = 0.95;
const BESIDE_M: f64 = 0.85;
/// How far from the front door the stairs stay, in metres.
const CLEAR_OF_DOOR_M: f64 = 1.5;
/// How much room there is over whoever climbs the stairs, in metres.
const HEADROOM_M: f64 = 2.05;
/// How thick the steps of an upper flight are, in metres.
const FLIGHT_M: f64 = 0.3;
/// How many places along a wall are tried for the stairs, and how far apart places are looked at
/// that have to be floor, in metres.
const PLACES: usize = 7;
const LOOKED_AT_EVERY_M: f64 = 0.4;
/// The rail round the opening over the stairs: how high it is, how thick, how thick its posts
/// are and how far apart, in metres.
const RAIL_M: (f64, f64) = (0.95, 0.06);
const POST_M: f64 = 0.04;
const POSTS_APART_M: f64 = 0.32;
/// How far apart two places are that are the same, in metres.
const SAME_M: f64 = 1e-6;
/// The least glass there is between the floor or the ceiling and a window, in metres.
const CLEAR_OF_FLOOR_M: f64 = 0.03;
/// How far a window is kept from the front door, in metres.
const CLEAR_OF_FRAME_M: f64 = 0.15;
/// How thick the bars of a window are, how far in from the outside they are, in metres.
const BAR_M: f64 = 0.045;
const BAR_IN_M: f64 = 0.05;
/// How far apart lamps are at most, how far under the ceiling one is, and how long, wide and
/// deep it is, in metres.
const LAMPS_APART_M: f64 = 6.5;
const LAMP_UNDER_M: f64 = 0.35;
const LAMP_M: (f64, f64) = (0.36, 0.07);
/// Sets the lamps of a home apart from what stands in it.
const LAMP_SEED: u64 = 0x1A_3B5;

const STEP_COLOR: [u8; 3] = [176, 140, 102];
const RAIL_COLOR: [u8; 3] = [112, 78, 52];
const FRAME_COLOR: [u8; 3] = [238, 236, 230];

/// The room of one storey.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Level {
    /// How high its floor and its ceiling are above the building's base, in metres.
    pub(crate) floor_m: f64,
    pub(crate) ceiling_m: f64,
}

/// Stairs along a wall, one flight over another.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stairs {
    /// Where the first step begins at its wall, one metre up the stairs, and one metre into the
    /// room.
    foot: Plan,
    along: Plan,
    into: Plan,
    /// The number of the wall among those of the room.
    wall: usize,
    /// How long a flight is over the ground, and how wide with the wall it stands at, in metres.
    run_m: f64,
    wide_m: f64,
}

impl Stairs {
    /// The place so far up the stairs and so far into the room from the wall.
    fn at(&self, along_m: f64, into_m: f64) -> Plan {
        (
            self.foot.0 + self.along.0 * along_m + self.into.0 * into_m,
            self.foot.1 + self.along.1 * along_m + self.into.1 * into_m,
        )
    }

    /// How many steps go up `rise_m` metres.
    fn steps(rise_m: f64) -> u32 {
        (rise_m / RISER_M).ceil().max(1.0) as u32
    }

    /// How far up the stairs the floor over them has to be open, over a flight of `rise_m`.
    fn opens_at_m(&self, rise_m: f64) -> f64 {
        let count = Self::steps(rise_m);
        let under = (1..=count)
            .take_while(|step| {
                let top_m = rise_m * f64::from(*step) / f64::from(count);
                top_m + HEADROOM_M <= rise_m - SLAB_M
            })
            .count();
        self.run_m * under as f64 / f64::from(count)
    }

    /// What nothing else may stand on: the flight and the floor before and after it.
    fn taken(&self) -> [Plan; 4] {
        let (from, to) = (-LANDING_M, self.run_m + LANDING_M);
        [
            self.at(from, 0.0),
            self.at(to, 0.0),
            self.at(to, self.wide_m),
            self.at(from, self.wide_m),
        ]
    }
}

/// How the rooms of a house are laid out.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Home {
    /// The corners of its rooms, counter-clockwise: all have the same.
    pub(crate) outline: Vec<Plan>,
    /// Its storeys that can be walked in, from below.
    pub(crate) levels: Vec<Level>,
    door: Plan,
    inward: Plan,
    stairs: Option<Stairs>,
    /// Its garage, if that is a room.
    pub(crate) garage: Option<Garage>,
}

fn way(from: Plan, to: Plan) -> Option<(Plan, f64)> {
    let (east, north) = (to.0 - from.0, to.1 - from.1);
    let length_m = ow_math::hypot(east, north);
    (length_m > SAME_M).then(|| ((east / length_m, north / length_m), length_m))
}

/// Each side of an outline with its number, its first corner, one metre along it, and its length.
pub(crate) fn sides(outline: &[Plan]) -> impl Iterator<Item = (usize, Plan, Plan, f64)> + '_ {
    let next = outline.iter().cycle().skip(1);
    let pairs = outline.iter().zip(next).enumerate();
    pairs.filter_map(|(index, (from, to))| {
        way(*from, *to).map(|(along, length_m)| (index, *from, along, length_m))
    })
}

impl Home {
    /// The rooms behind an open door of a building with these walls and corners, which run
    /// counter-clockwise.
    pub(crate) fn of(walls: &Walls<'_>, corners: &[Plan], doorway: &Doorway) -> Option<Self> {
        let plain = Self::laid_out(walls, corners, doorway, |_, outline| Some(outline))?;
        let Some(place) = doorway.garage else {
            return Some(plain);
        };
        // The garage takes its room from the others, but never the way upstairs.
        let beside = Self::laid_out(walls, corners, doorway, |door, outline| {
            place.beside(&outline, door)
        });
        let with = beside
            .filter(|home| home.levels.len() >= plain.levels.len())
            .and_then(|mut home| {
                home.garage = Garage::of(place, corners, &home, walls.height_m());
                home.garage.is_some().then_some(home)
            });
        Some(with.unwrap_or(plain))
    }

    /// The same with only that floor for its rooms which `keeps` leaves of it, given the front
    /// door.
    fn laid_out(
        walls: &Walls<'_>,
        corners: &[Plan],
        doorway: &Doorway,
        keeps: impl FnOnce(Plan, Vec<Plan>) -> Option<Vec<Plan>>,
    ) -> Option<Self> {
        let from = corners.get(doorway.wall).copied()?;
        let to = corners.get((doorway.wall + 1) % corners.len()).copied()?;
        let (along, _) = way(from, to)?;
        let middle_m = f64::midpoint(doorway.hole.0, doorway.hole.1);
        let behind = Behind {
            door: (from.0 + along.0 * middle_m, from.1 + along.1 * middle_m),
            inward: (-along.1, along.0),
            deep_m: doorway.deep_m,
            aside_m: doorway.aside_m,
        };
        let mut outline = behind.outline(corners);
        let cut: f64 = triangulate(&outline)
            .iter()
            .map(|three| signed_area_m2(&three.map(|corner| outline[corner])))
            .sum();
        if (cut - signed_area_m2(&outline)).abs() > 0.05 {
            // A wing cut off from the rest: all the building's floor is as good.
            outline = corners.to_vec();
        }
        let outline = keeps(behind.door, outline)?;
        let floor_m = doorway.hole.2 + FLOOR_LIFT_M;
        let top_m = walls.height_m();
        let most_levels = doorway.hall.map_or(MOST_LEVELS, HallIn::most_levels);
        let most_room_m = doorway.hall.map_or(MOST_ROOM_M, HallIn::most_room_m);
        let mut levels = vec![Level {
            floor_m,
            ceiling_m: 0.0,
        }];
        for next_m in walls.storeys_m() {
            let over_m = levels.last().map_or(floor_m, |level| level.floor_m);
            let is_room = next_m - SLAB_M - over_m >= LEAST_ROOM_M
                && top_m - UNDER_ROOF_M - next_m >= LEAST_ROOM_M;
            if is_room && levels.len() < most_levels {
                levels.push(Level {
                    floor_m: next_m,
                    ceiling_m: 0.0,
                });
            }
        }
        let floors: Vec<f64> = levels.iter().map(|level| level.floor_m).collect();
        for (index, level) in levels.iter_mut().enumerate() {
            level.ceiling_m = match floors.get(index + 1) {
                Some(next_m) => next_m - SLAB_M,
                None => (top_m - UNDER_ROOF_M)
                    .min(level.floor_m + most_room_m)
                    .max(level.floor_m),
            };
        }
        if doorway.is_flat {
            // What is over it is somebody else's.
            levels.truncate(1);
        }
        let floors: Vec<f64> = levels.iter().map(|level| level.floor_m).collect();
        let rises_m = floors.windows(2).map(|two| two[1] - two[0]);
        let rise_m = rises_m.fold(0.0, f64::max);
        let stairs = (rise_m > 0.0)
            .then(|| stairs_in(&outline, behind.door, rise_m))
            .flatten();
        let mut home = Self {
            outline,
            levels,
            door: behind.door,
            inward: behind.inward,
            stairs,
            garage: None,
        };
        let is_whole = |level: usize| {
            let floor = home.floor_of(level);
            let cut: f64 = triangulate(&floor)
                .iter()
                .map(|three| signed_area_m2(&three.map(|corner| floor[corner])).max(0.0))
                .sum();
            (cut - signed_area_m2(&floor)).abs() < 0.05
        };
        if stairs.is_none() || !(1..home.levels.len()).all(is_whole) {
            // There is no way up, or no floor there with a gap over the stairs.
            home.levels.truncate(1);
            home.stairs = None;
        }
        Some(home)
    }

    /// One room of a storey with these corners, which run counter-clockwise, and with the middle
    /// of its door and one metre in from it.
    pub(crate) fn one_room(outline: Vec<Plan>, level: Level, (door, inward): (Plan, Plan)) -> Self {
        Self {
            outline,
            levels: vec![level],
            door,
            inward,
            stairs: None,
            garage: None,
        }
    }

    /// The flat of a number in a building with halls, or the home of a building without any,
    /// which has the number 0.
    pub(crate) fn behind(
        block: Option<&Block>,
        flat: u8,
        home: impl FnOnce() -> Option<Self>,
    ) -> Option<Self> {
        match block {
            Some(block) => block.flat(flat).filter(|_| block.is_open(flat)),
            None if flat == 0 => home(),
            None => None,
        }
    }

    /// The outline of the floor of a storey, with a gap over the stairs that come up to it. The
    /// ceiling under it has the same.
    fn floor_of(&self, level: usize) -> Vec<Plan> {
        let mut outline = self.outline.clone();
        let Some((stairs, from_m)) = self.opening(level) else {
            return outline;
        };
        let mut gap = [
            stairs.at(from_m, 0.0),
            stairs.at(from_m, stairs.wide_m),
            stairs.at(stairs.run_m, stairs.wide_m),
            stairs.at(stairs.run_m, 0.0),
        ];
        // The outline goes on along the wall in its own direction.
        let is_against = signed_area_m2(&gap) > 0.0;
        if is_against {
            gap.reverse();
        }
        outline.splice(stairs.wall + 1..stairs.wall + 1, gap);
        outline
    }

    /// The stairs up to a storey, and how far up them the floor there begins to be open.
    fn opening(&self, level: usize) -> Option<(Stairs, f64)> {
        let under = self.levels.get(level.checked_sub(1)?)?;
        let rise_m = self.levels.get(level)?.floor_m - under.floor_m;
        let stairs = self.stairs?;
        Some((stairs, stairs.opens_at_m(rise_m)))
    }

    /// Its storeys as rooms of the building of a number whose base is `base_m` over the
    /// ellipsoid, in metres, from below.
    pub(crate) fn as_rooms(&self, building: u32, site: &Site, base_m: f64) -> Vec<HomeRoom> {
        let mut found = Vec::new();
        for (index, level) in self.levels.iter().enumerate() {
            let next_m = self.levels.get(index + 1).map(|next| next.floor_m);
            let stairs = self.stairs.zip(next_m).map(|(stairs, next_m)| {
                let place = |along_m: f64, up_m: f64| {
                    let at = stairs.at(along_m, f64::midpoint(WALL_THICKNESS_M, stairs.wide_m));
                    site.world(at.0, at.1, up_m)
                };
                (
                    place(-LANDING_M / 2.0, level.floor_m),
                    place(stairs.run_m + LANDING_M / 2.0, next_m),
                )
            });
            found.push(HomeRoom {
                building,
                floor_m: base_m + level.floor_m,
                ceiling_m: base_m + level.ceiling_m,
                lamps: self
                    .lamps()
                    .into_iter()
                    .map(|(east, north)| site.world(east, north, level.ceiling_m - LAMP_UNDER_M))
                    .collect(),
                stairs,
                walls: Vec::new(),
            });
        }
        found
    }

    /// Adds its floors, its ceilings, the insides of its walls with `holes` in them, and its
    /// lamps: models of what hangs in such a room where it is seen from near by.
    pub(crate) fn add_bare(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        (holes, floor_color): (&[(Plan, Plan, Hole)], [u8; 3]),
        seen: Option<Under>,
    ) {
        add_rooms(mesh, site, self, holes, floor_color);
        self.hang_lamps(mesh, site, seen);
    }

    /// Adds the furniture of a flat, and boards and pictures for whoever sees them from near by.
    pub(crate) fn add_things(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        holes: &[(Plan, Plan, Hole)],
        (sees, near): (bool, bool),
    ) {
        let is_finished = sees && near;
        if is_finished {
            add_boards_in(mesh, site, self, holes);
        }
        for index in 0..self.levels.len() {
            let seen = sees.then_some(Seen { holes, is_finished });
            self.furnish_level(mesh, site, index, seen);
        }
    }

    fn furnish_level(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        index: usize,
        seen: Option<Seen<'_>>,
    ) {
        let Some(level) = self.levels.get(index) else {
            return;
        };
        let (story, from, taken) = self.room(index);
        let heights = (level.floor_m, WALL_THICKNESS_M);
        let room = (self.outline.as_slice(), from, taken.as_slice());
        furnish(mesh, site, room, story, heights, seen);
    }

    /// Adds the lamps of its rooms: models where they are `seen` from near by, and plain ones
    /// where no model has room.
    fn hang_lamps(&self, mesh: &mut BuiltMesh, site: &Site, seen: Option<Under>) {
        let lamps = self.lamps();
        for index in 0..self.levels.len() {
            let plain = match seen {
                Some(under) => self.hang_models(mesh, site, index, under),
                None => lamps.clone(),
            };
            let Some(level) = self.levels.get(index) else {
                continue;
            };
            for lamp in plain {
                add_lamp(mesh, site, lamp, level.ceiling_m);
            }
        }
    }

    /// Adds models of what hangs from the ceiling of a storey. Gives the lamps that have none.
    pub(crate) fn hang_models(
        &self,
        mesh: &mut BuiltMesh,
        site: &Site,
        index: usize,
        under: Under,
    ) -> Vec<Plan> {
        let (lamps, taken) = (self.lamps(), self.stairs_taken());
        let Some(level) = self.levels.get(index) else {
            return lamps;
        };
        let room = Overhead {
            outline: &self.outline,
            taken: &taken,
            heights_m: (level.floor_m, level.ceiling_m),
            inward: self.inward,
        };
        let seed = seed_of(&self.outline) ^ LAMP_SEED ^ index as u64;
        room.add(mesh, site, (under, &lamps), seed)
    }

    /// The middle of the front door and one metre in from it.
    pub(crate) fn door(&self) -> (Plan, Plan) {
        (self.door, self.inward)
    }

    /// Where somebody stands before the first step, if there are stairs.
    #[cfg(test)]
    pub(crate) fn stairs_foot(&self) -> Option<Plan> {
        let stairs = self.stairs?;
        Some(stairs.at(-LANDING_M / 2.0, stairs.wide_m / 2.0))
    }

    /// The floor that the stairs and the way to them take up.
    pub(crate) fn stairs_taken(&self) -> Vec<[Plan; 4]> {
        self.stairs.iter().map(Stairs::taken).collect()
    }

    /// Which storey a room is, the place people come into it by, and the floor of it that is
    /// taken.
    pub(crate) fn room(&self, index: usize) -> (Story, Plan, Vec<[Plan; 4]>) {
        let story = match (index, self.levels.len()) {
            (0, 1) => Story::All,
            (0, _) => Story::Ground,
            _ => Story::Upper,
        };
        // Upstairs people come from the end of the stairs, not from the door.
        let from = match (&self.stairs, index) {
            (Some(stairs), 1..) => stairs.at(stairs.run_m + LANDING_M / 2.0, stairs.wide_m / 2.0),
            _ => self.door,
        };
        let mut taken = self.stairs_taken();
        if index == 0 {
            taken.extend(self.garage.as_ref().and_then(Garage::taken));
        }
        (story, from, taken)
    }

    /// The windows the rooms look out of: the storey of each, and its two ends on the wall.
    pub(crate) fn windows(
        &self,
        walls: &Walls<'_>,
        corners: &[Plan],
        doorway: &Doorway,
    ) -> Vec<(usize, Plan, Plan)> {
        let panes = panes_beside(walls, doorway);
        let mut found = Vec::new();
        for (index, from, along, _) in sides(corners) {
            for pane in panes.iter().filter(|pane| pane.wall == index) {
                let at = |along_m: f64| (from.0 + along.0 * along_m, from.1 + along.1 * along_m);
                let level = self.level_behind(from, along, pane.hole);
                found.extend(level.map(|level| (level, at(pane.hole.0), at(pane.hole.1))));
            }
        }
        found
    }

    /// Where the lamps of each room are.
    fn lamps(&self) -> Vec<Plan> {
        let along = (self.inward.1, -self.inward.0);
        let seen = |way: Plan| {
            let off = self
                .outline
                .iter()
                .map(|corner| (corner.0 - self.door.0) * way.0 + (corner.1 - self.door.1) * way.1);
            off.fold((f64::INFINITY, f64::NEG_INFINITY), |range, at| {
                (range.0.min(at), range.1.max(at))
            })
        };
        let spread = |(from, to): Plan| {
            let count = ((to - from) / LAMPS_APART_M).ceil().max(1.0) as u32;
            (0..count)
                .map(move |index| from + (to - from) * (f64::from(index) + 0.5) / f64::from(count))
        };
        let mut found = Vec::new();
        for deep_m in spread(seen(self.inward)) {
            for aside_m in spread(seen(along)) {
                let at = (
                    self.door.0 + along.0 * aside_m + self.inward.0 * deep_m,
                    self.door.1 + along.1 * aside_m + self.inward.1 * deep_m,
                );
                if holds_point(&self.outline, at) {
                    found.push(at);
                }
            }
        }
        if found.is_empty() {
            // A bent house has nothing there: just inside the door there is always room.
            found.push((
                self.door.0 + self.inward.0 * 1.5,
                self.door.1 + self.inward.1 * 1.5,
            ));
        }
        found
    }

    /// Whether a hole in the building's wall is all before one of the rooms: which storey that is.
    fn level_behind(&self, from: Plan, along: Plan, hole: Hole) -> Option<usize> {
        let at = |along_m: f64| (from.0 + along.0 * along_m, from.1 + along.1 * along_m);
        let is_beside = [hole.0, hole.1].into_iter().all(|end_m| {
            sides(&self.outline).any(|(_, corner, way, length_m)| {
                let place = at(end_m);
                let off = (place.0 - corner.0, place.1 - corner.1);
                let run_m = off.0 * way.0 + off.1 * way.1;
                let aside_m = off.0 * way.1 - off.1 * way.0;
                let turned = way.0 * along.0 + way.1 * along.1;
                turned > 0.999
                    && aside_m.abs() < 1e-3
                    && (WALL_THICKNESS_M..length_m - WALL_THICKNESS_M).contains(&run_m)
            })
        });
        if !is_beside {
            return None;
        }
        self.levels.iter().position(|level| {
            hole.2 >= level.floor_m + CLEAR_OF_FLOOR_M
                && hole.3 <= level.ceiling_m - CLEAR_OF_FLOOR_M
        })
    }
}

/// Where stairs fit whose highest flight goes up `rise_m`: along a wall with room before, after
/// and beside them, clear of the front door, and rather away from it.
fn stairs_in(outline: &[Plan], door: Plan, rise_m: f64) -> Option<Stairs> {
    let count = f64::from(Stairs::steps(rise_m));
    let wide_m = WALL_THICKNESS_M + STAIRS_WIDE_M;
    let beside_m = |at: Plan| ow_math::hypot(at.0 - door.0, at.1 - door.1);
    let mut walls: Vec<(usize, Plan, Plan, f64)> = sides(outline).collect();
    let middle = |wall: &(usize, Plan, Plan, f64)| {
        let half = wall.3 / 2.0;
        beside_m((wall.1.0 + wall.2.0 * half, wall.1.1 + wall.2.1 * half))
    };
    walls.sort_by(|a, b| middle(b).total_cmp(&middle(a)));
    walls.iter().find_map(|(wall, from, along, length_m)| {
        let around_m = 2.0 * (LANDING_M + WALL_THICKNESS_M);
        let tread_m = ((length_m - around_m) / count).min(TREAD_M.0);
        if tread_m < TREAD_M.1 {
            return None;
        }
        let run_m = tread_m * count;
        let spare_m = length_m - around_m - run_m;
        let into = (-along.1, along.0);
        (0..PLACES).find_map(|place| {
            let least_m = LANDING_M + WALL_THICKNESS_M;
            let at_m = least_m + spare_m * place as f64 / (PLACES - 1) as f64;
            let on_wall = |along_m: f64| (from.0 + along.0 * along_m, from.1 + along.1 * along_m);
            let one = Stairs {
                foot: on_wall(at_m),
                along: *along,
                into,
                wall: *wall,
                run_m,
                wide_m,
            };
            let other = Stairs {
                foot: on_wall(at_m + run_m),
                along: (-along.0, -along.1),
                ..one
            };
            // People come to the stairs from the door.
            let stairs = if beside_m(one.foot) <= beside_m(other.foot) {
                one
            } else {
                other
            };
            let looks = ((run_m + 2.0 * LANDING_M) / LOOKED_AT_EVERY_M).ceil() as u32;
            let is_floor = (0..=looks).all(|look| {
                let share = f64::from(look) / f64::from(looks);
                let along_m = -LANDING_M + (run_m + 2.0 * LANDING_M) * share;
                [0.02, wide_m, wide_m + BESIDE_M]
                    .into_iter()
                    .all(|into_m| holds_point(outline, stairs.at(along_m, into_m)))
            });
            // The nearest point of the flight to the door.
            let off = (door.0 - stairs.foot.0, door.1 - stairs.foot.1);
            let past = |way: Plan, to_m: f64| {
                let at_m = off.0 * way.0 + off.1 * way.1;
                at_m - at_m.clamp(0.0, to_m)
            };
            let away_m = past(stairs.along, run_m).hypot(past(stairs.into, wide_m));
            (is_floor && away_m >= CLEAR_OF_DOOR_M).then_some(stairs)
        })
    })
}

/// Where a box is: a corner of its foot in metres east and north, and one metre along it and one
/// across it.
pub(crate) struct Placed {
    pub(crate) foot: Plan,
    pub(crate) along: Plan,
    pub(crate) into: Plan,
}

/// Adds a box that goes from where to where along, across and up, in metres, seen from all sides.
pub(crate) fn add_box(
    mesh: &mut BuiltMesh,
    site: &Site,
    placed: &Placed,
    sizes: (Plan, Plan, Plan),
    color: [f32; 4],
) {
    add_leaning_box(mesh, site, placed, sizes, 0.0, color);
}

/// The same of one that goes up by `slope` metres for each metre along.
pub(crate) fn add_leaning_box(
    mesh: &mut BuiltMesh,
    site: &Site,
    placed: &Placed,
    (x, y, z): (Plan, Plan, Plan),
    slope: f64,
    color: [f32; 4],
) {
    let Placed { foot, along, into } = placed;
    let at = |x: f64, y: f64, z: f64| {
        site.world(
            foot.0 + along.0 * x + into.0 * y,
            foot.1 + along.1 * x + into.1 * y,
            z + slope * x,
        )
    };
    let is_turned = along.0 * into.1 - along.1 * into.0 < 0.0;
    let faces = [
        [(0, 0, 0), (1, 0, 0), (1, 0, 1), (0, 0, 1)],
        [(1, 0, 0), (1, 1, 0), (1, 1, 1), (1, 0, 1)],
        [(1, 1, 0), (0, 1, 0), (0, 1, 1), (1, 1, 1)],
        [(0, 1, 0), (0, 0, 0), (0, 0, 1), (0, 1, 1)],
        [(0, 0, 1), (1, 0, 1), (1, 1, 1), (0, 1, 1)],
        [(0, 1, 0), (1, 1, 0), (1, 0, 0), (0, 0, 0)],
    ];
    let pick = |range: Plan, end: i32| if end == 0 { range.0 } else { range.1 };
    for face in faces {
        let mut corners = face.map(|(i, j, k)| at(pick(x, i), pick(y, j), pick(z, k)));
        if is_turned {
            corners.reverse();
        }
        mesh.quad(corners, color);
    }
}

/// What is to be drawn of a house: its place, its corners and its walls.
pub(crate) struct Around<'a> {
    pub(crate) site: &'a Site,
    pub(crate) corners: &'a [Plan],
    pub(crate) walls: &'a Walls<'a>,
    pub(crate) color: [f32; 4],
    /// Whether it is seen from near by.
    pub(crate) near: bool,
    /// Whether whole windows are seen through, or things are stopped by them.
    pub(crate) sees: bool,
}

/// The windows of a building but those that its open front door takes the place of.
fn panes_beside(walls: &Walls<'_>, doorway: &Doorway) -> Vec<Pane> {
    let frame = (
        doorway.hole.0 - CLEAR_OF_FRAME_M,
        doorway.hole.1 + CLEAR_OF_FRAME_M,
        doorway.hole.2,
        doorway.hole.3 + CLEAR_OF_FRAME_M,
    );
    let garage = doorway.garage.map(|garage| (garage.wall, garage.hole));
    let panes = walls.panes().into_iter();
    panes
        .filter(|pane| pane.wall != doorway.wall || !overlap(pane.hole, frame))
        .filter(|pane| {
            let mut bays = doorway.bays.iter().flatten();
            pane.wall != doorway.wall || !bays.any(|bay| overlap(pane.hole, *bay))
        })
        .filter(|pane| {
            garage.is_none_or(|(wall, hole)| pane.wall != wall || !overlap(pane.hole, hole))
        })
        .collect()
}

/// Adds the walls and the inside of a house whose front door stands open: with holes in its
/// walls for `breaches`, and for those windows whose numbers are in `broken`.
pub(crate) fn add_home(
    mesh: &mut BuiltMesh,
    around: &Around<'_>,
    doorway: &Doorway,
    breaches: &[(usize, Hole)],
    broken: &[u32],
) {
    let Around {
        site,
        corners,
        walls,
        ..
    } = *around;
    let block = Block::of(walls, corners, doorway);
    let home = if block.is_none() {
        Home::of(walls, corners, doorway)
    } else {
        None
    };
    let rooms: Vec<&Home> = match &block {
        Some(block) => block.rooms().collect(),
        None => home.iter().collect(),
    };
    let Some(first) = rooms.first() else {
        return;
    };
    let is_behind = |from: Plan, along: Plan, hole: Hole| {
        rooms
            .iter()
            .any(|home| home.level_behind(from, along, hole).is_some())
    };
    let panes = panes_beside(walls, doorway);
    // The holes in the inside of the walls, each with one metre along its wall and where the
    // wall begins.
    let mut inner: Vec<(Plan, Plan, Hole)> = Vec::new();
    for (index, from, along, length_m) in sides(corners) {
        let inward = (-along.1, along.0);
        let at = |along_m: f64, up_m: f64, in_m: f64| {
            site.world(
                from.0 + along.0 * along_m + inward.0 * in_m,
                from.1 + along.1 * along_m + inward.1 * in_m,
                up_m,
            )
        };
        let mut outer: Vec<Hole> = Vec::new();
        if index == doorway.wall {
            outer.push(doorway.hole);
            inner.push((from, along, doorway.hole));
            for bay in doorway.bays.iter().flatten() {
                outer.push(*bay);
                inner.push((from, along, *bay));
            }
        }
        if let Some(garage) = first.garage.as_ref().map(|garage| garage.place)
            && index == garage.wall
        {
            outer.push(garage.hole);
        }
        for (_, hole) in breaches.iter().filter(|(wall, _)| *wall == index) {
            outer.push(*hole);
            let over_floor = first
                .levels
                .first()
                .map_or(hole.2, |level| hole.2.max(level.floor_m + CLEAR_OF_FLOOR_M));
            let behind = (hole.0, hole.1, over_floor, hole.3);
            if is_behind(from, along, behind) {
                inner.push((from, along, *hole));
            } else {
                add_hollow(mesh, &at, *hole, HOLLOW_M);
            }
        }
        for pane in panes.iter().filter(|pane| pane.wall == index) {
            let is_broken = broken.contains(&pane.number);
            let is_seen_through = is_behind(from, along, pane.hole);
            if is_seen_through && (around.sees || is_broken) {
                outer.push(pane.hole);
                inner.push((from, along, pane.hole));
                add_reveal(mesh, &at, pane.hole, !is_broken);
            } else if is_broken {
                outer.push(pane.hole);
                add_hollow(mesh, &at, pane.hole, WALL_THICKNESS_M);
            }
            if is_broken {
                add_splinters_in(mesh, &at, pane.hole);
            }
        }
        let on = walls.finish(index, around.near);
        for piece in wall_pieces(length_m, 0.0, walls.top_m(index), &outer) {
            mesh.windowed_wall(
                on,
                &|along_m, up_m| at(along_m, up_m, 0.0),
                piece,
                around.color,
            );
        }
    }
    if let Some(block) = &block {
        block.add(mesh, site, &inner, (around.sees, around.near), FLOOR);
        return;
    }
    let Some(home) = home else {
        return;
    };
    if let Some(garage) = &home.garage {
        inner.extend(garage.hole_in_home());
        garage.add(mesh, site, (around.sees, around.near));
        let (at, ceiling_m) = garage.lamp();
        add_lamp(mesh, site, at, ceiling_m);
    }
    let floor = doorway
        .hall
        .map_or(FLOOR, |within| within.hall.floor_color());
    add_rooms(mesh, site, &home, &inner, floor);
    add_bays(mesh, site, corners, doorway);
    // Boards, banisters and pictures are for whoever sees them from near by.
    let is_finished = around.sees && around.near && doorway.hall.is_none();
    if is_finished {
        add_boards_in(mesh, site, &home, &inner);
    }
    if let Some(stairs) = &home.stairs {
        add_stairs(mesh, site, &home, stairs, is_finished);
    }
    // What stands in a hall is seen from near by only, and made for that apart.
    if let Some(within) = doorway.hall.filter(|_| !around.sees) {
        let windows = home.windows(walls, corners, doorway);
        let bays = bays_taken(doorway, corners);
        let pieces = pieces_in(&home, within, (&windows, &bays));
        add_solid_pieces(mesh, site, &home, &pieces);
    }
    let seen = around.sees.then_some(Seen {
        holes: &inner,
        is_finished,
    });
    if doorway.hall.is_none() {
        for index in 0..home.levels.len() {
            home.furnish_level(mesh, site, index, seen);
        }
    }
    // In a hall they hang with its furniture.
    home.hang_lamps(mesh, site, is_finished.then_some(Under::Home));
}

/// Adds a lamp under a ceiling.
fn add_lamp(mesh: &mut BuiltMesh, site: &Site, at: Plan, ceiling_m: f64) {
    let placed = Placed {
        foot: at,
        along: (1.0, 0.0),
        into: (0.0, 1.0),
    };
    let half = LAMP_M.0 / 2.0;
    let wide = (-half, half);
    let up = (ceiling_m - LAMP_M.1, ceiling_m);
    let color = linear(FRAME_COLOR, 1.0);
    add_box(mesh, site, &placed, (wide, wide, up), color);
}

/// Those of some holes that are in the wall that begins at `from` and goes on `along`: from
/// where to where along that. Each hole comes with a place on its wall and one metre along it.
pub(crate) fn holes_on(holes: &[(Plan, Plan, Hole)], from: Plan, along: Plan) -> Vec<Hole> {
    holes
        .iter()
        .filter(|(_, way, _)| way.0 * along.0 + way.1 * along.1 > 0.999)
        .filter_map(|(corner, _, hole)| {
            let off = (corner.0 - from.0, corner.1 - from.1);
            let aside_m = off.0 * along.1 - off.1 * along.0;
            let run_m = off.0 * along.0 + off.1 * along.1;
            (aside_m.abs() < 1e-3).then_some((hole.0 + run_m, hole.1 + run_m, hole.2, hole.3))
        })
        .collect()
}

/// Adds what is seen in the thickness of the wall round a window, and its bars while it is whole.
fn add_reveal(mesh: &mut BuiltMesh, at: InWall<'_>, hole: Piece, is_whole: bool) {
    let (start, end, low, high) = hole;
    let color = linear(FRAME_COLOR, 1.0);
    let d = WALL_THICKNESS_M;
    let corners = [(start, low), (end, low), (end, high), (start, high)];
    let next = corners.iter().cycle().skip(1);
    for (a, b) in corners.iter().zip(next) {
        // They look towards the middle of the window.
        mesh.quad(
            [
                at(a.0, a.1, 0.0),
                at(b.0, b.1, 0.0),
                at(b.0, b.1, d),
                at(a.0, a.1, d),
            ],
            color,
        );
    }
    if !is_whole {
        return;
    }
    let (across, up) = (f64::midpoint(start, end), f64::midpoint(low, high));
    let half = BAR_M / 2.0;
    for (from, to, foot, top) in [
        (across - half, across + half, low, high),
        (start, end, up - half, up + half),
    ] {
        let face = [(from, foot), (to, foot), (to, top), (from, top)]
            .map(|(along_m, up_m)| at(along_m, up_m, BAR_IN_M));
        let [a, b, c, d] = face;
        mesh.quad([a, b, c, d], color);
        mesh.quad([d, c, b, a], color);
    }
}

/// Adds the floors, the ceilings and the insides of the walls.
fn add_rooms(
    mesh: &mut BuiltMesh,
    site: &Site,
    home: &Home,
    holes: &[(Plan, Plan, Hole)],
    floor_color: [u8; 3],
) {
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
    let inside = linear(INSIDE_WALL, 1.0);
    let at_height = |height_m: f64| move |(east, north): Plan| site.world(east, north, height_m);
    for (index, level) in home.levels.iter().enumerate() {
        let floor = home.floor_of(index);
        mesh.level(
            &floor,
            up,
            &at_height(level.floor_m),
            linear(floor_color, 1.0),
        );
        let ceiling = home.floor_of(index + 1);
        mesh.level(
            &ceiling,
            -up,
            &at_height(level.ceiling_m),
            linear(CEILING, 1.0),
        );
        // The wall is seen through the gap over the stairs as well.
        let next = home.levels.get(index + 1);
        let top_m = next.map_or(level.ceiling_m, |next| next.floor_m);
        for (_, from, along, length_m) in sides(&home.outline) {
            let inward = (-along.1, along.0);
            let here = holes_on(holes, from, along);
            let at = |along_m: f64, up_m: f64| {
                site.world(
                    from.0 + along.0 * along_m + inward.0 * WALL_THICKNESS_M,
                    from.1 + along.1 * along_m + inward.1 * WALL_THICKNESS_M,
                    up_m,
                )
            };
            for (start, end, low, high) in wall_pieces(length_m, level.floor_m, top_m, &here) {
                mesh.quad(
                    [at(end, low), at(start, low), at(start, high), at(end, high)],
                    inside,
                );
            }
        }
    }
}

/// Adds the boards at the foot of the walls and round the holes in them, in every storey.
fn add_boards_in(mesh: &mut BuiltMesh, site: &Site, home: &Home, holes: &[(Plan, Plan, Hole)]) {
    for level in &home.levels {
        for (_, foot, along, length_m) in sides(&home.outline) {
            let into = (-along.1, along.0);
            let here = holes_on(holes, foot, along);
            let placed = Placed { foot, along, into };
            let heights = (level.floor_m, level.ceiling_m);
            add_boards(mesh, site, &placed, length_m, heights, &here);
        }
    }
}

/// Adds the flights of the stairs, the edges of the gaps over them, and the rails round those.
/// They have treads and a banister once they are `finished`.
fn add_stairs(mesh: &mut BuiltMesh, site: &Site, home: &Home, stairs: &Stairs, is_finished: bool) {
    let placed = Placed {
        foot: stairs.foot,
        along: stairs.along,
        into: stairs.into,
    };
    let (wood, rail) = (linear(STEP_COLOR, 1.0), linear(RAIL_COLOR, 1.0));
    let across = (WALL_THICKNESS_M, stairs.wide_m);
    for (index, two) in home.levels.windows(2).enumerate() {
        let (from_m, to_m) = (two[0].floor_m, two[1].floor_m);
        let count = Stairs::steps(to_m - from_m);
        let tread_m = stairs.run_m / f64::from(count);
        for step in 0..count {
            let top_m = from_m + (to_m - from_m) * f64::from(step + 1) / f64::from(count);
            // The lowest flight is boxed in. Under the others there is room to climb.
            let foot_m = if index == 0 {
                from_m
            } else {
                (top_m - FLIGHT_M).max(from_m)
            };
            let along = (tread_m * f64::from(step), tread_m * f64::from(step + 1));
            let sizes = (along, across, (foot_m, top_m));
            if is_finished {
                add_step(mesh, site, &placed, sizes, wood);
            } else {
                add_box(mesh, site, &placed, sizes, wood);
            }
        }
        if is_finished {
            let flight = (count, stairs.run_m, stairs.wide_m);
            add_banister(mesh, site, &placed, flight, (from_m, to_m), rail);
        }
        let Some((_, opens_m)) = home.opening(index + 1) else {
            continue;
        };
        // What closes the thickness of the floor round the gap, just outside of it.
        let edge = RAIL_M.1;
        let slab = (to_m - SLAB_M, to_m);
        let along_side = (opens_m - edge, stairs.run_m);
        let beside = (stairs.wide_m, stairs.wide_m + edge);
        let foot_end = (opens_m - edge, opens_m);
        add_box(mesh, site, &placed, (along_side, beside, slab), wood);
        add_box(mesh, site, &placed, (foot_end, across, slab), wood);
        let (low, high) = (to_m + RAIL_M.0 - RAIL_M.1, to_m + RAIL_M.0);
        add_box(mesh, site, &placed, (along_side, beside, (low, high)), rail);
        add_box(mesh, site, &placed, (foot_end, across, (low, high)), rail);
        let post = |mesh: &mut BuiltMesh, x: f64, y: f64| {
            let (x, y) = ((x, x + POST_M), (y, y + POST_M));
            add_box(mesh, site, &placed, (x, y, (to_m, low)), rail);
        };
        let spread = |(from, to): Plan| {
            let count = ((to - from) / POSTS_APART_M).ceil().max(1.0) as u32;
            (0..=count)
                .map(move |index| from + (to - from - POST_M) * f64::from(index) / f64::from(count))
        };
        for x in spread(along_side) {
            post(mesh, x, stairs.wide_m + 0.01);
        }
        for y in spread(across) {
            post(mesh, opens_m - edge + 0.01, y);
        }
    }
}

/// A room of a house whose front door stands open: one storey of it.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeRoom {
    /// The number of its house among the buildings of its tile.
    pub building: u32,
    /// How high its floor and its ceiling are, in metres above the ellipsoid.
    pub floor_m: f64,
    /// See `floor_m`.
    pub ceiling_m: f64,
    /// Where its lamps are, in Earth-centred metres: at least one.
    pub lamps: Vec<DVec3>,
    /// The foot of the stairs up from it and where they come out, in Earth-centred metres, if
    /// there are any.
    pub stairs: Option<(DVec3, DVec3)>,
    /// The walls round it and within it that are none of the building's outer walls, where the
    /// building has more than one room on a storey.
    pub walls: Vec<InnerWall>,
}

/// A wall, a piece of one beside a doorway, a flight of stairs or the top of a lift's cabin,
/// inside a building: a flat piece with four corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InnerWall {
    /// One end of its foot, in Earth-centred metres.
    pub foot: DVec3,
    /// From there to the other end, in metres.
    pub along: DVec3,
    /// From its foot to its top, in metres: straight up for a wall.
    pub up: DVec3,
}

impl InnerWall {
    /// How far along the straight way from one place to another, in Earth-centred metres, it is
    /// met, 0 to 1, if it is.
    pub fn met(&self, from: DVec3, to: DVec3) -> Option<f64> {
        let normal = self.along.cross(self.up);
        let across = (to - from).dot(normal);
        if across.abs() < f64::EPSILON {
            return None;
        }
        let share = (self.foot - from).dot(normal) / across;
        let off = from + (to - from) * share - self.foot;
        // How far it is along each side, as shares of them.
        let along = off.cross(self.up).dot(normal) / normal.length_squared();
        let up = self.along.cross(off).dot(normal) / normal.length_squared();
        let is_on = [share, along, up].iter().all(|it| (0.0..=1.0).contains(it));
        is_on.then_some(share)
    }
}

/// The rooms of the houses of a tile whose front doors `lost_walls` says stand open, from below.
pub fn home_rooms(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) -> Vec<HomeRoom> {
    let mut found = Vec::new();
    let mut doors = OpenDoors::of(tile, lost_walls);
    for (building, house) in (0_u32..).zip(&tile.buildings) {
        let Some((site, corners, doorway)) = doors.doorway(building) else {
            continue;
        };
        let reversed = crate::mesh::is_reversed(house, &site);
        let walls = Walls::of(house, &corners, reversed, false);
        let base_m = f64::from(house.base_m);
        if let Some(block) = Block::of(&walls, &corners, &doorway) {
            found.extend(block.as_rooms(building, &site, base_m));
            continue;
        }
        let Some(home) = Home::of(&walls, &corners, &doorway) else {
            continue;
        };
        found.extend(home.as_rooms(building, &site, base_m));
        if let Some(garage) = &home.garage {
            let (floor_m, ceiling_m) = garage.heights_m();
            let ((east, north), _) = garage.lamp();
            found.push(HomeRoom {
                building,
                floor_m: base_m + floor_m,
                ceiling_m: base_m + ceiling_m,
                lamps: vec![site.world(east, north, ceiling_m - LAMP_UNDER_M)],
                stairs: None,
                walls: Vec::new(),
            });
        }
    }
    found
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use crate::mesh::{OPEN_DOOR, solid_as};
    use crate::{LESS_DEEP, WindowPane, add_buildings_part, buildings_look_as, window_panes};
    use ow_math::Vec3;

    const OPEN: u64 = 1 << OPEN_DOOR;

    #[test]
    fn a_floor_covers_all_but_its_gap_however_the_stairs_lie_along_the_wall() {
        // The door at a wall that does not run along the axes, so that nothing lies quite on a
        // line with anything else.
        for turn in 0..40 {
            let (east, north) = (f64::from(turn) * 0.157).sin_cos();
            let place = |x: f64, y: f64| (x * north - y * east, x * east + y * north);
            let outline =
                [(0.0, 0.0), (13.7, 0.0), (13.7, 11.3), (0.0, 11.3)].map(|(x, y)| place(x, y));
            for (from_m, wide_m) in [(4.1, 1.13), (0.0, 1.0), (7.3, 0.97)] {
                let gap = [
                    place(from_m, 0.0),
                    place(from_m, wide_m),
                    place(from_m + 3.3, wide_m),
                    place(from_m + 3.3, 0.0),
                ];
                let mut floor = outline.to_vec();
                floor.splice(1..1, gap);
                let area_m2: f64 = ow_math::polygon::triangulate(&floor)
                    .iter()
                    .map(|corners| signed_area_m2(&corners.map(|corner| floor[corner])))
                    .inspect(|area_m2| assert!(*area_m2 > -1e-6, "{turn} {from_m}: {area_m2}"))
                    .sum();
                let covered = 13.7 * 11.3 - 3.3 * wide_m;
                assert!(
                    (area_m2 - covered).abs() < 1e-3,
                    "{turn} {from_m}: {area_m2}"
                );
            }
        }
    }

    /// A house of two storeys north of a street.
    fn tall() -> BuiltTile {
        let mut tile = street();
        tile.buildings[0].height_m = 6.6;
        tile
    }

    /// How far along the way from one place to another, 0 to 1, a mesh is first met.
    pub(crate) fn met(mesh: &BuiltMesh, from: DVec3, to: DVec3) -> Option<f32> {
        let way = (to - from).as_vec3();
        let corner = |index: u32| {
            Vec3::from_array(mesh.positions[index as usize]) - (from - mesh.center).as_vec3()
        };
        mesh.indices
            .chunks(3)
            .filter_map(|of| {
                let [a, b, c] = [0, 1, 2].map(|index| corner(of[index]));
                let normal = (b - a).cross(c - a);
                let share = a.dot(normal) / way.dot(normal);
                let at = way * share;
                let side = |a: Vec3, b: Vec3| (b - a).cross(at - a).dot(normal) >= 0.0;
                ((0.0..=1.0).contains(&share) && side(a, b) && side(b, c) && side(c, a))
                    .then_some(share)
            })
            .min_by(f32::total_cmp)
    }

    #[test]
    fn stairs_lead_to_the_upper_floor_of_a_house_that_stands_open() {
        let tile = tall();
        let rooms = home_rooms(&tile, &|_| OPEN);
        assert_eq!(rooms.len(), 2, "{rooms:?}");
        assert!(rooms[0].ceiling_m < rooms[1].floor_m);
        let (foot, head) = rooms[0].stairs.expect("a way up");
        assert!(rooms[1].stairs.is_none());
        let mesh = solid_as(&tile, &|_| OPEN, &|_| &[]);
        let up = foot.normalize_or(DVec3::Y);
        let ahead = (head - foot) - up * (head - foot).dot(up);
        // Whoever goes up them stands a little higher with each step, and has room overhead.
        let mut stands_m = 0.0;
        for step in 0..=200 {
            let at = foot + ahead * (f64::from(step) / 200.0);
            let eye = at + up * (stands_m + 0.4);
            let fell = met(&mesh, eye, eye - up * 3.0).expect("something to stand on");
            let now_m = stands_m + 0.4 - f64::from(fell) * 3.0;
            assert!(
                now_m >= stands_m - 0.02 && now_m < stands_m + 0.2,
                "{now_m} at {step}"
            );
            stands_m = now_m;
            let feet = at + up * (stands_m + 0.05);
            assert!(
                met(&mesh, feet, feet + up * 1.85).is_none(),
                "no headroom at {step}"
            );
        }
        let rise_m = (head - foot).dot(up);
        assert!((stands_m - rise_m).abs() < 0.05, "{stands_m} of {rise_m}");
        // A low house has one room and no stairs, a shut one none.
        let mut low = street();
        low.buildings[0].height_m = 4.0;
        assert_eq!(home_rooms(&low, &|_| OPEN).len(), 1);
        assert!(home_rooms(&tile, &|_| 0).is_empty());
    }

    #[test]
    fn a_shallower_room_ends_nearer_its_door() {
        let tile = tall();
        let reach_m = |lost: u64| {
            let rooms = home_rooms(&tile, &|_| lost);
            let lamps = rooms[0].lamps.iter();
            lamps
                .map(|lamp| lamp.distance(rooms[0].lamps[0]))
                .fold(0.0, f64::max)
        };
        assert!(reach_m(OPEN) >= reach_m(OPEN | 5 << LESS_DEEP));
        let count = |lost: u64| solid_as(&tile, &|_| lost, &|_| &[]).triangle_count();
        assert_ne!(count(OPEN), count(OPEN | 5 << LESS_DEEP));
    }

    /// From one metre before the middle of a window to one metre behind it.
    fn through(pane: &WindowPane) -> (DVec3, DVec3) {
        let inward = pane.up.cross(pane.right).normalize_or(DVec3::ZERO);
        (pane.middle - inward, pane.middle + inward)
    }

    #[test]
    fn a_window_of_an_open_house_is_seen_through_and_stops_things_until_it_breaks() {
        let tile = tall();
        let looks = buildings_look_as(&tile, &|_| OPEN);
        let whole = solid_as(&tile, &|_| OPEN, &|_| &[]);
        let panes = window_panes(&tile, 0);
        let mut seen = 0;
        for pane in &panes {
            // Beside the bars.
            let aside = pane.right * 0.4 + pane.up * 0.4;
            let (from, to) = through(pane);
            let is_clear = |mesh: &BuiltMesh| {
                let to = from + (to - from) * 0.565;
                met(mesh, from + aside, to + aside).is_none()
            };
            assert!(!is_clear(&whole), "{pane:?}");
            let numbers = [pane.number];
            let broken = solid_as(&tile, &|_| OPEN, &|_| &numbers);
            assert_eq!(is_clear(&looks), is_clear(&broken), "{pane:?}");
            seen += usize::from(is_clear(&looks));
        }
        assert!(seen >= 4, "{seen} of {}", panes.len());
    }

    #[test]
    fn a_broken_window_of_a_shut_house_is_a_dark_hole() {
        let tile = tall();
        let shut = solid_as(&tile, &|_| 0, &|_| &[]);
        let panes = window_panes(&tile, 0);
        assert!(!panes.is_empty());
        for pane in &panes {
            let numbers = [pane.number];
            let broken = solid_as(&tile, &|_| 0, &|_| &numbers);
            let (from, to) = through(pane);
            let at = met(&shut, from, to).expect("a whole window");
            assert!((at - 0.5).abs() < 0.01, "{at}");
            let behind = met(&broken, from, to).expect("the back of the hollow");
            assert!(behind > 0.9, "{behind}");
            // It looks the same way as what stops things.
            let mut looks = BuiltMesh::new(&tile);
            for part in 0..crate::BUILDING_PARTS {
                add_buildings_part(&mut looks, &tile, part, &|_| 0, &|_| &numbers, true);
            }
            let seen = met(&looks, from, to).expect("the same");
            assert!((behind - seen).abs() < 0.01);
        }
        // A number that no window has changes nothing.
        let none = solid_as(&tile, &|_| 0, &|_| &[9_999]);
        assert_eq!(none.triangle_count(), shut.triangle_count());
    }
}
