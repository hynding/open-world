//! The garage of a house whose doors stand open, and what in the house opens, runs or is lain
//! down on.
//!
//! A house on the map has its garage painted on a wall. Once somebody owns the house there is a
//! room behind that, cut out of the rooms beside it, with a ramp before it where its floor lies
//! over the ground and a door through to the house where the two floors are near one height. The
//! doors themselves are no part of the mesh: whoever runs the world hangs them where
//! [`home_parts`] says they are.

use crate::entrance::{Hung, OpenDoors};
use crate::flats::Block;
use crate::glass::Walls;
use crate::home::{Home, Placed, add_box, holes_on, sides};
use crate::interior::standing;
use crate::mesh::{
    BuiltMesh, CEILING, FLOOR_LIFT_M, Hole, INSIDE_WALL, Site, WALL_THICKNESS_M, is_reversed,
    linear, wall_pieces,
};
use crate::room::{Behind, cut_off};
use crate::tile::BuiltTile;
use ow_math::polygon::{holds_point, signed_area_m2};
use ow_math::{DVec3, hypot};
use ow_props::Prop;

mod things;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// The section of a building's record that says its garage is a room to drive into: after all
/// that says how its front door stands open.
pub const OPEN_GARAGE: u32 = crate::mesh::EIGHT_STEPS_UP + 1;
/// The first of three bits after it that say how much higher the floor of the garage is than
/// the door that is painted on the wall of others.
pub const GARAGE_UP: u32 = OPEN_GARAGE + 1;
/// The most those three bits can say.
pub const MOST_GARAGE_UP: u32 = 7;
/// How much higher the floor is for each of them, in metres.
pub const GARAGE_RISE_M: f64 = 0.1;

/// How deep a garage goes, and how far it has to for a car, in metres.
const DEEP_M: f64 = 6.3;
const LEAST_DEEP_M: f64 = 5.3;
/// How far its walls are from its doorway on either side, in metres.
const BESIDE_DOOR_M: f64 = 0.42;
/// How much of the house has to be left beside it, in square metres, and how far from the front
/// door it ends at least, in metres.
const LEAST_HOME_M2: f64 = 20.0;
const CLEAR_OF_DOOR_M: f64 = 0.75;
/// How much room there is over its doorway for the door that lies there while it is open, in
/// metres.
const OVER_DOOR_M: f64 = 0.3;
/// How far the ramp before it reaches, how steep it is, as metres down for each metre out, and
/// how much wider than the doorway it is to each side, in metres.
const RAMP_M: f64 = 6.0;
const RAMP_FALLS: f64 = 0.16;
const RAMP_ASIDE_M: f64 = 0.15;
/// How far apart the ground is asked for, in metres.
const GROUND_EVERY_M: f64 = 0.75;

/// The width and height of a door between two rooms, in metres.
const INNER_DOOR_M: Plan = (0.84, 2.02);
/// The least and the most the floor of the house may lie over that of the garage for a door
/// between them, how high each step up to it is and how deep, in metres.
const DOOR_OVER_M: Plan = (-0.12, 1.3);
const INNER_STEP_M: f64 = 0.18;
const INNER_TREAD_M: f64 = 0.28;
/// How far an inner door is from the ends of its wall, and how much floor is left free before
/// it, in metres.
const FROM_ENDS_M: f64 = 0.35;
const BEFORE_INNER_M: f64 = 1.0;
/// How many places along a wall are tried for it.
const PLACES: u32 = 9;

const CONCRETE: [u8; 3] = [150, 148, 143];
const FRAME_COLOR: [u8; 3] = [238, 236, 230];

/// How far up from its painted place the floor of a garage that stands open is, in metres, from
/// the house's record.
pub(crate) fn garage_up_m(lost: u64) -> Option<f64> {
    (lost & (1 << OPEN_GARAGE) != 0)
        .then(|| f64::from((lost >> GARAGE_UP) as u32 & MOST_GARAGE_UP) * GARAGE_RISE_M)
}

/// A garage as the record and the outline of a house have it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GarageIn {
    /// The number of its wall once the corners run counter-clockwise, where that wall begins
    /// and one metre along it.
    pub(crate) wall: usize,
    from: Plan,
    along: Plan,
    /// The doorway, whose foot is the sill.
    pub(crate) hole: Hole,
}

impl GarageIn {
    /// The garage of a house behind this door, so much higher than it is painted.
    pub(crate) fn of(hung: &Hung<'_>, corners: &[Plan], ground_m: f64, up_m: f64) -> Option<Self> {
        let half = hung.size_m.0 / 2.0;
        let foot = ground_m + up_m;
        Some(Self {
            wall: corners
                .iter()
                .position(|corner| *corner == hung.wall.from)?,
            from: hung.wall.from,
            along: hung.wall.along,
            hole: (
                hung.middle_m - half,
                hung.middle_m + half,
                foot,
                foot + hung.size_m.1,
            ),
        })
    }

    fn inward(&self) -> Plan {
        (-self.along.1, self.along.0)
    }

    /// The place so far along its wall and so far in from it, in metres.
    fn at(&self, along_m: f64, in_m: f64) -> Plan {
        let inward = self.inward();
        (
            self.from.0 + self.along.0 * along_m + inward.0 * in_m,
            self.from.1 + self.along.1 * along_m + inward.1 * in_m,
        )
    }

    fn middle_m(&self) -> f64 {
        f64::midpoint(self.hole.0, self.hole.1)
    }

    /// The corners of the room behind it, if a car has room there.
    fn outline(&self, corners: &[Plan]) -> Option<Vec<Plan>> {
        let half = (self.hole.1 - self.hole.0) / 2.0;
        let steps = (LEAST_DEEP_M / GROUND_EVERY_M).ceil() as u32;
        let is_free = (1..=steps).all(|step| {
            let in_m = LEAST_DEEP_M * f64::from(step) / f64::from(steps);
            [self.hole.0, self.middle_m(), self.hole.1]
                .into_iter()
                .all(|along_m| holds_point(corners, self.at(along_m, in_m)))
        });
        let behind = Behind {
            door: self.at(self.middle_m(), 0.0),
            inward: self.inward(),
            deep_m: DEEP_M,
            aside_m: half + BESIDE_DOOR_M,
        };
        is_free.then(|| behind.outline(corners))
    }

    /// What is left of the rooms of a house beside this garage: the largest part on one side of
    /// it that has the front door, `door`. `None` when that is not enough of a home.
    pub(crate) fn beside(&self, rooms: &[Plan], door: Plan) -> Option<Vec<Plan>> {
        let half = (self.hole.1 - self.hole.0) / 2.0 + BESIDE_DOOR_M;
        let inward = self.inward();
        let back = |way: Plan| (-way.0, -way.1);
        // Away from its back, and from its two sides.
        let ways = [
            (self.at(0.0, DEEP_M), back(inward)),
            (self.at(self.middle_m() + half, 0.0), back(self.along)),
            (self.at(self.middle_m() - half, 0.0), self.along),
        ];
        let whole_m2 = signed_area_m2(rooms);
        ways.into_iter()
            .filter_map(|(edge, out)| {
                let off_m = (edge.0 - door.0) * out.0 + (edge.1 - door.1) * out.1;
                let kept = cut_off(rooms, edge, out, 0.0);
                let area_m2 = signed_area_m2(&kept);
                let is_home = off_m >= CLEAR_OF_DOOR_M
                    && (area_m2 >= LEAST_HOME_M2 || area_m2 >= whole_m2 - 1e-6);
                is_home.then_some((area_m2, kept))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, kept)| kept)
    }
}

/// A doorway between the house and its garage.
#[derive(Debug, Clone, Copy, PartialEq)]
struct InnerDoor {
    /// A corner of the house's rooms, one metre along the wall between the two, and one metre
    /// into the house.
    from: Plan,
    along: Plan,
    into: Plan,
    hole: Hole,
}

impl InnerDoor {
    fn at(&self, along_m: f64, into_m: f64) -> Plan {
        (
            self.from.0 + self.along.0 * along_m + self.into.0 * into_m,
            self.from.1 + self.along.1 * along_m + self.into.1 * into_m,
        )
    }

    /// The floor of the house that is left free before it.
    fn taken(&self) -> [Plan; 4] {
        let far_m = WALL_THICKNESS_M + BEFORE_INNER_M;
        [
            self.at(self.hole.0, 0.0),
            self.at(self.hole.1, 0.0),
            self.at(self.hole.1, far_m),
            self.at(self.hole.0, far_m),
        ]
    }
}

/// The room of a garage.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Garage {
    pub(crate) place: GarageIn,
    outline: Vec<Plan>,
    floor_m: f64,
    ceiling_m: f64,
    inner: Option<InnerDoor>,
}

impl Garage {
    /// The room behind a garage door of a house laid out as `home`, whose walls are `top_m`
    /// high.
    pub(crate) fn of(place: GarageIn, corners: &[Plan], home: &Home, top_m: f64) -> Option<Self> {
        let outline = place.outline(corners)?;
        let floor_m = place.hole.2 + FLOOR_LIFT_M;
        let home_floor_m = home.levels.first()?.floor_m;
        let most_m = top_m - WALL_THICKNESS_M;
        let ceiling_m = (place.hole.3 + OVER_DOOR_M).max(home_floor_m + INNER_DOOR_M.1 + 0.1);
        if place.hole.3 + 0.1 > most_m {
            return None;
        }
        let mut garage = Self {
            place,
            outline,
            floor_m,
            ceiling_m: ceiling_m.min(most_m),
            inner: None,
        };
        garage.inner = garage.inner_door(home, home_floor_m);
        Some(garage)
    }

    /// Where there is a wall between the garage and the house with room for a door.
    fn inner_door(&self, home: &Home, home_floor_m: f64) -> Option<InnerDoor> {
        let over_m = home_floor_m - self.floor_m;
        let top_m = home_floor_m + INNER_DOOR_M.1;
        let ceiling_m = self.ceiling_m.min(home.levels.first()?.ceiling_m);
        if !(DOOR_OVER_M.0..=DOOR_OVER_M.1).contains(&over_m) || top_m > ceiling_m {
            return None;
        }
        let stairs = home.stairs_taken();
        sides(&home.outline).find_map(|(_, from, along, length_m)| {
            // The part of it that a wall of the garage runs along.
            let shared = sides(&self.outline).find_map(|(_, corner, way, other_m)| {
                let off = (corner.0 - from.0, corner.1 - from.1);
                let aside_m = off.0 * along.1 - off.1 * along.0;
                let is_turned = way.0 * along.0 + way.1 * along.1 < -0.999;
                let end_m = off.0 * along.0 + off.1 * along.1;
                let (low, high) = ((end_m - other_m).max(0.0), end_m.min(length_m));
                (aside_m.abs() < 1e-3 && is_turned && high > low).then_some((low, high))
            })?;
            let beside_m = WALL_THICKNESS_M + FROM_ENDS_M;
            let (low, high) = (shared.0 + beside_m, shared.1 - beside_m - INNER_DOOR_M.0);
            if high < low {
                return None;
            }
            (0..PLACES).find_map(|place| {
                let start_m = low + (high - low) * f64::from(place) / f64::from(PLACES - 1);
                let door = InnerDoor {
                    from,
                    along,
                    into: (-along.1, along.0),
                    hole: (start_m, start_m + INNER_DOOR_M.0, home_floor_m, top_m),
                };
                let taken = door.taken();
                let is_free = !stairs
                    .iter()
                    .any(|stairs| crate::interior::touch(stairs, &taken))
                    && taken[2..]
                        .iter()
                        .all(|corner| holds_point(&home.outline, *corner));
                is_free.then_some(door)
            })
        })
    }

    /// The floor of the house that nothing stands on, before the door to here.
    pub(crate) fn taken(&self) -> Option<[Plan; 4]> {
        self.inner.as_ref().map(InnerDoor::taken)
    }

    /// The hole that the door to here makes in the walls inside the house: where that wall
    /// begins, one metre along it, and the hole.
    pub(crate) fn hole_in_home(&self) -> Option<(Plan, Plan, Hole)> {
        self.inner.map(|door| (door.from, door.along, door.hole))
    }

    /// Where its lamp is.
    pub(crate) fn lamp(&self) -> (Plan, f64) {
        (
            self.place.at(self.place.middle_m(), DEEP_M * 0.62),
            self.ceiling_m,
        )
    }

    /// How high its floor and its ceiling are above the building's base, in metres.
    pub(crate) fn heights_m(&self) -> (f64, f64) {
        (self.floor_m, self.ceiling_m)
    }

    /// Adds the inside of the garage, the doorway to the house, the ramp before it and what is
    /// kept in it: only what stops people unless it `sees`, and models for whoever is near.
    pub(crate) fn add(&self, mesh: &mut BuiltMesh, site: &Site, (sees, near): (bool, bool)) {
        self.add_things(mesh, site, (sees, near));
        let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
        let concrete = linear(CONCRETE, 1.0);
        let inside = linear(INSIDE_WALL, 1.0);
        let at_height =
            |height_m: f64| move |(east, north): Plan| site.world(east, north, height_m);
        mesh.level(&self.outline, up, &at_height(self.floor_m), concrete);
        let ceiling = linear(CEILING, 1.0);
        mesh.level(&self.outline, -up, &at_height(self.ceiling_m), ceiling);
        let mut holes = vec![(self.place.from, self.place.along, self.place.hole)];
        if let Some(door) = &self.inner {
            // From this side it runs the other way.
            let (start, end, low, high) = door.hole;
            let from = door.at(end, 0.0);
            holes.push((
                from,
                (-door.along.0, -door.along.1),
                (0.0, end - start, low, high),
            ));
        }
        for (_, from, along, length_m) in sides(&self.outline) {
            let inward = (-along.1, along.0);
            let at = |along_m: f64, up_m: f64| {
                site.world(
                    from.0 + along.0 * along_m + inward.0 * WALL_THICKNESS_M,
                    from.1 + along.1 * along_m + inward.1 * WALL_THICKNESS_M,
                    up_m,
                )
            };
            let here = holes_on(&holes, from, along);
            for (start, end, low, high) in
                wall_pieces(length_m, self.floor_m, self.ceiling_m, &here)
            {
                mesh.quad(
                    [at(end, low), at(start, low), at(start, high), at(end, high)],
                    inside,
                );
            }
        }
        let place = &self.place;
        let sill = place.hole.2;
        let on_wall = |along_m: f64, up_m: f64, in_m: f64| {
            let (east, north) = place.at(along_m, in_m);
            site.world(east, north, up_m)
        };
        let (start, end, _, high) = place.hole;
        add_jambs(
            mesh,
            &on_wall,
            (start, end, sill, high),
            (0.0, WALL_THICKNESS_M),
        );
        add_ramp(mesh, &on_wall, (start, end, sill, high));
        let Some(door) = &self.inner else {
            return;
        };
        let (start, end, low, high) = door.hole;
        let through = |along_m: f64, up_m: f64, into_m: f64| {
            let (east, north) = door.at(along_m, into_m);
            site.world(east, north, up_m)
        };
        let thick = (-WALL_THICKNESS_M, WALL_THICKNESS_M);
        add_jambs(mesh, &through, (start, end, low, high), thick);
        // Up from the floor of the garage to it.
        let steps = ((low - self.floor_m) / INNER_STEP_M).ceil() - 1.0;
        for step in 0..steps.max(0.0) as u32 {
            let near_m = WALL_THICKNESS_M + f64::from(step) * INNER_TREAD_M;
            let top_m = low - INNER_STEP_M * f64::from(step + 1);
            let placed = Placed {
                foot: door.at(start, 0.0),
                along: door.along,
                into: door.into,
            };
            let deep = (-near_m - INNER_TREAD_M, -near_m);
            let box_m = ((0.0, end - start), deep, (self.floor_m, top_m));
            add_box(mesh, site, &placed, box_m, concrete);
        }
    }
}

/// How steeply the ramp before a doorway for cars falls, as metres down for each metre out, and
/// how far out it goes, in metres.
pub const RAMP_DOWN: (f64, f64) = (RAMP_FALLS, RAMP_M);

/// Adds the ramp before a doorway for cars, from its sill down to under the ground. `on_wall`
/// gives places by its wall: metres along it, up, and in from it.
pub(crate) fn add_ramp(
    mesh: &mut BuiltMesh,
    on_wall: &dyn Fn(f64, f64, f64) -> DVec3,
    (start, end, sill, _): Hole,
) {
    let concrete = linear(CONCRETE, 1.0);
    let (left, right) = (start - RAMP_ASIDE_M, end + RAMP_ASIDE_M);
    let foot = sill - RAMP_M * RAMP_FALLS;
    let corner = |along_m: f64, up_m: f64, out_m: f64| on_wall(along_m, up_m, -out_m);
    mesh.quad(
        [
            corner(left, foot, RAMP_M),
            corner(right, foot, RAMP_M),
            corner(right, sill, 0.0),
            corner(left, sill, 0.0),
        ],
        concrete,
    );
    mesh.quad(
        [
            corner(left, foot, 0.0),
            corner(left, foot, RAMP_M),
            corner(left, sill, 0.0),
            corner(left, sill, 0.0),
        ],
        concrete,
    );
    mesh.quad(
        [
            corner(right, foot, RAMP_M),
            corner(right, foot, 0.0),
            corner(right, sill, 0.0),
            corner(right, sill, 0.0),
        ],
        concrete,
    );
}

/// Adds what is seen in the thickness of a wall round a doorway, from where to where into it:
/// its sides, its top and its threshold.
pub(crate) fn add_jambs(
    mesh: &mut BuiltMesh,
    at: &dyn Fn(f64, f64, f64) -> DVec3,
    (start, end, low, high): Hole,
    (near_m, far_m): Plan,
) {
    let corners = [(start, low), (end, low), (end, high), (start, high)];
    let next = corners.iter().cycle().skip(1);
    for (index, (a, b)) in corners.iter().zip(next).enumerate() {
        // They look towards the middle of the doorway. The threshold is of the floor.
        let color = if index == 0 { CONCRETE } else { FRAME_COLOR };
        mesh.quad(
            [
                at(a.0, a.1, near_m),
                at(b.0, b.1, near_m),
                at(b.0, b.1, far_m),
                at(a.0, a.1, far_m),
            ],
            linear(color, 1.0),
        );
    }
}

/// A place in a house, and the compass direction that what is there looks, in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Spot {
    /// Where, in Earth-centred metres.
    pub at: DVec3,
    /// Clockwise from north.
    pub heading_rad: f64,
}

/// A door that has to be hung.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorPart {
    /// The middle of its foot while it is shut. It looks out of the garage or the bathroom.
    pub shut: Spot,
    /// How wide and how high it is, in metres.
    pub size_m: (f64, f64),
    /// Its colour, as linear red, green, blue and alpha.
    pub color: [f32; 4],
}

/// The garage of a house.
#[derive(Debug, Clone, PartialEq)]
pub struct GaragePart {
    /// The door to the street or the alley.
    pub door: DoorPart,
    /// Places all over its floor, as high as that is, in Earth-centred metres. The ground has to
    /// lie under them.
    pub floor: Vec<DVec3>,
    /// Places down the middle of the ramp before it, from the sill. The ground has to come up to
    /// one of them, and to lie under all before that.
    pub ramp: Vec<DVec3>,
}

/// What kind of water runs somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TapKind {
    /// Into the sink of a kitchen.
    Sink,
    /// Into the basin of a bathroom.
    Basin,
    /// Over whoever stands in a shower.
    Shower,
}

/// A tap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TapPart {
    /// What it is of.
    pub kind: TapKind,
    /// Where the water comes out, which looks at whoever opens it.
    pub spout: Spot,
    /// How far the water falls, in metres.
    pub falls_m: f64,
    /// Where somebody stands who opens it, in Earth-centred metres.
    pub before: DVec3,
}

/// What in a house whose doors stand open can be opened, run or lain down on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HomeParts {
    /// Its garage, if it has one to drive into.
    pub garage: Option<GaragePart>,
    /// The doors between its rooms.
    pub doors: Vec<DoorPart>,
    /// Its taps.
    pub taps: Vec<TapPart>,
    /// The middle of the top of its bed, with whoever lies there looking away from its head, and
    /// where somebody stands beside it.
    pub bed: Option<(Spot, DVec3)>,
}

/// The heading of a way in metres east and north, in radians clockwise from north.
fn heading(way: Plan) -> f64 {
    way.0.atan2(way.1)
}

/// How the leaf of an inner door is made: a little smaller than its doorway, in metres.
const LEAF_LESS_M: f64 = 0.03;
/// The colour of doors between rooms, as sRGB.
const INNER_COLOR: [u8; 3] = [226, 222, 212];
/// Where the doorway of a bathroom is: from the right end of the piece as seen from before it,
/// out from its back, how wide and how high it is, in metres.
const BATHROOM_DOOR_M: (f64, f64, f64, f64) = (0.7, 1.86, 0.77, 2.0);
/// Where water comes out in a kitchen and in a bathroom, in the same way: across, out and up,
/// how far it falls, and how far before the back whoever opens it stands, all in metres.
const KITCHEN_TAP: (TapKind, [f64; 5]) = (TapKind::Sink, [1.165, 0.21, 1.1, 0.35, 1.05]);
const BATHROOM_TAPS: [(TapKind, [f64; 5]); 2] = [
    (TapKind::Basin, [0.995, 0.2, 0.97, 0.12, 0.85]),
    (TapKind::Shower, [1.82, 0.3, 1.95, 1.86, 1.2]),
];
/// Whoever opens the shower stands so far across, in metres, before its screen.
const SHOWER_FROM_M: f64 = 1.1;
/// How high the top of a bed is, and how far beside it somebody stands, in metres.
const BED_TOP_M: f64 = 0.55;
const BESIDE_BED_M: f64 = 0.45;

/// What there is in a house of a tile whose record is `lost`. `None` for one that is shut.
///
/// In a building whose street door leads into a hall, `flat` is the number of the flat, and in all
/// others 0.
pub fn home_parts(tile: &BuiltTile, building: u32, lost: u64, flat: u8) -> Option<HomeParts> {
    let lost_walls = |_: u32| lost;
    let mut doors = OpenDoors::of(tile, &lost_walls);
    let house = tile.buildings.get(building as usize)?;
    let garage_color = doors.garage_color(building);
    let (site, corners, doorway) = doors.doorway(building)?;
    if doorway.hall.is_some() {
        return None;
    }
    let walls = Walls::of(house, &corners, is_reversed(house, &site), false);
    let block = Block::of(&walls, &corners, &doorway);
    let home = Home::behind(block.as_ref(), flat, || {
        Home::of(&walls, &corners, &doorway)
    })?;
    let world = |(east, north): Plan, up_m: f64| site.world(east, north, up_m);
    let mut parts = HomeParts::default();
    if let Some(garage) = &home.garage {
        let place = &garage.place;
        let (start, end, sill, high) = place.hole;
        let inward = place.inward();
        let steps = |length_m: f64| (length_m / GROUND_EVERY_M).ceil() as u32;
        // As far as its back wall, whose foot is the edge of the floor.
        let deep_m = DEEP_M - WALL_THICKNESS_M;
        let (across, deep) = (steps(end - start), steps(deep_m));
        let mut floor = Vec::new();
        for column in 0..=across {
            for row in 0..=deep {
                let along_m = start + (end - start) * f64::from(column) / f64::from(across);
                let at = place.at(along_m, deep_m * f64::from(row) / f64::from(deep));
                if row == 0 || holds_point(&garage.outline, at) {
                    floor.push(world(at, garage.floor_m));
                }
            }
        }
        let down = steps(RAMP_M);
        parts.garage = Some(GaragePart {
            door: DoorPart {
                shut: Spot {
                    at: world(place.at(place.middle_m(), WALL_THICKNESS_M * 0.5), sill),
                    heading_rad: heading((-inward.0, -inward.1)),
                },
                size_m: (end - start, high - sill),
                color: garage_color.unwrap_or(linear(FRAME_COLOR, 1.0)),
            },
            floor,
            ramp: (0..=down)
                .map(|step| {
                    let out_m = RAMP_M * f64::from(step) / f64::from(down);
                    let at = place.at(place.middle_m(), -out_m);
                    world(at, sill - out_m * RAMP_FALLS)
                })
                .collect(),
        });
        if let Some(door) = &garage.inner {
            let middle_m = f64::midpoint(door.hole.0, door.hole.1);
            parts.doors.push(DoorPart {
                shut: Spot {
                    at: world(door.at(middle_m, 0.0), door.hole.2),
                    heading_rad: heading(door.into),
                },
                size_m: (
                    door.hole.1 - door.hole.0 - LEAF_LESS_M,
                    door.hole.3 - door.hole.2 - LEAF_LESS_M,
                ),
                color: linear(INNER_COLOR, 1.0),
            });
        }
    }
    for index in 0..home.levels.len() {
        let Some(level) = home.levels.get(index) else {
            continue;
        };
        let (story, from, taken) = home.room(index);
        let room = (home.outline.as_slice(), from, taken.as_slice());
        for (prop, (wide_m, deep_m), [back_at, end, _, front]) in
            standing(room, story, WALL_THICKNESS_M)
        {
            let along = ((end.0 - back_at.0) / wide_m, (end.1 - back_at.1) / wide_m);
            let out = (
                (front.0 - back_at.0) / deep_m,
                (front.1 - back_at.1) / deep_m,
            );
            let at = |across_m: f64, out_m: f64| {
                (
                    back_at.0 + along.0 * across_m + out.0 * out_m,
                    back_at.1 + along.1 * across_m + out.1 * out_m,
                )
            };
            let spot = |across_m: f64, out_m: f64, up_m: f64| Spot {
                at: world(at(across_m, out_m), level.floor_m + up_m),
                heading_rad: heading(out),
            };
            let tap = |(kind, [across, out_m, up, falls_m, stands]): (TapKind, [f64; 5])| {
                let by = if kind == TapKind::Shower {
                    SHOWER_FROM_M
                } else {
                    across
                };
                TapPart {
                    kind,
                    spout: spot(across, out_m, up),
                    falls_m,
                    before: world(at(by, stands), level.floor_m),
                }
            };
            match prop {
                Prop::Kitchen => parts.taps.push(tap(KITCHEN_TAP)),
                Prop::Bathroom => {
                    let (across, out_m, wide, high) = BATHROOM_DOOR_M;
                    parts.doors.push(DoorPart {
                        shut: spot(across, out_m, 0.0),
                        size_m: (wide, high),
                        color: linear(INNER_COLOR, 1.0),
                    });
                    parts.taps.extend(BATHROOM_TAPS.map(tap));
                }
                Prop::Bed if parts.bed.is_none() => {
                    // On the side with more room to stand.
                    let sides = [-BESIDE_BED_M, wide_m + BESIDE_BED_M].map(|across| {
                        let place = at(across, deep_m * 0.6);
                        let is_free = holds_point(&home.outline, place);
                        (is_free, hypot(place.0 - from.0, place.1 - from.1), place)
                    });
                    let beside = sides
                        .into_iter()
                        .filter(|(is_free, ..)| *is_free)
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .map_or(at(wide_m * 0.5, deep_m + BESIDE_BED_M), |side| side.2);
                    parts.bed = Some((
                        spot(wide_m * 0.5, deep_m * 0.5, BED_TOP_M),
                        world(beside, level.floor_m),
                    ));
                }
                _ => {}
            }
        }
    }
    Some(parts)
}

/// How a house with this record would have its garage a room so many times
/// [`GARAGE_RISE_M`] higher than it is painted.
pub fn with_garage(lost: u64, up: u32) -> u64 {
    let all = 1 | u64::from(MOST_GARAGE_UP) << 1;
    let garage = 1 | u64::from(up.min(MOST_GARAGE_UP)) << 1;
    lost & !(all << OPEN_GARAGE) | garage << OPEN_GARAGE
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use crate::home::tests::met;
    use crate::mesh::{OPEN_DOOR, solid_as};
    use crate::{buildings_look_as, home_rooms};

    const OPEN: u64 = 1 << OPEN_DOOR;

    /// A house of two storeys north of a street with a garage beside its door, and that open.
    fn with_room(up: u32) -> (BuiltTile, u64, HomeParts) {
        so_high(6.6, up)
    }

    /// The same with walls so high, in metres.
    fn so_high(height_m: f32, up: u32) -> (BuiltTile, u64, HomeParts) {
        let mut tile = street();
        let house = &mut tile.buildings[0];
        house.height_m = height_m;
        // Narrow enough for its rooms to reach its garage.
        let first = house.footprint[0];
        for corner in &mut house.footprint {
            corner.longitude_deg += (first.longitude_deg - corner.longitude_deg) * 0.36;
        }
        let lost = with_garage(OPEN, up);
        let parts = home_parts(&tile, 0, lost, 0).unwrap();
        (tile, lost, parts)
    }

    fn up(at: DVec3) -> DVec3 {
        at.normalize_or(DVec3::Y)
    }

    #[test]
    fn a_garage_is_driven_into_only_when_the_record_says_so() {
        let (tile, lost, parts) = with_room(0);
        let garage = parts.garage.as_ref().unwrap();
        let sill = garage.door.shut.at;
        let deepest = garage
            .floor
            .iter()
            .max_by(|a, b| a.distance(sill).total_cmp(&b.distance(sill)))
            .unwrap();
        assert!(deepest.distance(sill) > LEAST_DEEP_M, "{garage:?}");
        // Over the ramp, through the doorway and on to the back, as high as a bonnet.
        let is_clear = |lost: u64| {
            let mesh = solid_as(&tile, &|_| lost, &|_| &[]);
            let over = |at: DVec3| at + up(at) * 0.9;
            let back = sill + (*deepest - sill) * 0.9;
            met(&mesh, over(garage.ramp[4]), over(back)).is_none()
        };
        assert!(is_clear(lost) && !is_clear(OPEN));
        assert_eq!(home_parts(&tile, 0, OPEN, 0).unwrap().garage, None);
        assert_eq!(home_parts(&tile, 0, 0, 0), None);
        // It has a lamp of its own, and nobody has lost their stairs to it.
        assert_eq!(home_rooms(&tile, &|_| lost).len(), 3);
        assert_eq!(home_rooms(&tile, &|_| OPEN).len(), 2);
    }

    #[test]
    fn its_floor_is_where_it_says_and_higher_when_the_ground_is() {
        for steps in [0, 3, MOST_GARAGE_UP] {
            let (tile, lost, parts) = with_room(steps);
            let garage = parts.garage.unwrap();
            for mesh in [
                solid_as(&tile, &|_| lost, &|_| &[]),
                buildings_look_as(&tile, &|_| lost),
            ] {
                let falls_m = |at: DVec3, from_m: f64| {
                    let from = at + up(at) * from_m;
                    met(&mesh, from, from - up(at) * (from_m + 1.5))
                        .map(|share| f64::from(share) * (from_m + 1.5) - from_m)
                };
                let sill = garage.door.shut.at;
                // The sill itself is in the thickness of the wall.
                for at in garage.floor.iter().chain(&garage.ramp[1..3]) {
                    if at.distance(sill) < LEAST_DEEP_M {
                        let off_m = falls_m(*at, 0.5).unwrap_or(f64::INFINITY);
                        assert!(off_m.abs() < FLOOR_LIFT_M + 0.02, "{off_m} at {at:?}");
                    } else {
                        // Along its back there may be something to fall on.
                        let off_m = falls_m(*at, 2.1).unwrap_or(f64::INFINITY);
                        assert!(off_m < FLOOR_LIFT_M + 0.02, "{off_m} at {at:?}");
                    }
                }
            }
            let height_m = |parts: &GaragePart| parts.door.shut.at.length();
            let (_, _, low) = with_room(0);
            let rise_m = height_m(&garage) - height_m(&low.garage.unwrap());
            assert!((rise_m - f64::from(steps) * GARAGE_RISE_M).abs() < 1e-3);
        }
    }

    #[test]
    fn every_door_between_rooms_has_a_doorway() {
        // In a low house nothing but furniture is in the way of a door to the garage.
        let (tile, lost, parts) = so_high(4.0, 0);
        assert_eq!(
            parts.doors.len(),
            2,
            "one to the garage, one to the bathroom"
        );
        for mesh in [
            solid_as(&tile, &|_| lost, &|_| &[]),
            buildings_look_as(&tile, &|_| lost),
        ] {
            for door in &parts.doors {
                let at = door.shut.at;
                let frame = ow_geo::LocalFrame::at_ecef(at);
                let (east, north) = door.shut.heading_rad.sin_cos();
                let out = frame.orientation() * DVec3::new(east, 0.0, -north);
                let side = out.cross(up(at));
                for aside_m in [-0.3, 0.0, 0.3] {
                    let middle = at + up(at) * 1.4 + side * aside_m;
                    let met = met(&mesh, middle - out * 0.45, middle + out * 0.45);
                    assert!(met.is_none(), "{met:?} in {door:?}");
                }
                let high = at + up(at) * (door.size_m.1 + 0.08);
                assert!(met_across(&mesh, high, out), "nothing over {door:?}");
            }
        }
    }

    fn met_across(mesh: &BuiltMesh, at: DVec3, out: DVec3) -> bool {
        met(mesh, at - out * 0.4, at + out * 0.4).is_some()
    }

    #[test]
    fn water_falls_into_what_is_under_it() {
        let (tile, lost, parts) = with_room(0);
        let kinds: Vec<TapKind> = parts.taps.iter().map(|tap| tap.kind).collect();
        assert_eq!(kinds, [TapKind::Sink, TapKind::Basin, TapKind::Shower]);
        assert!(parts.bed.is_some());
        let mesh = buildings_look_as(&tile, &|_| lost);
        for tap in &parts.taps {
            let from = tap.spout.at - up(tap.spout.at) * 0.03;
            let share = met(&mesh, from, from - up(from) * 3.0).unwrap();
            let falls_m = f64::from(share) * 3.0 + 0.03;
            assert!(
                (falls_m - tap.falls_m).abs() < 0.03,
                "{falls_m} for {tap:?}"
            );
            assert!(tap.before.distance(tap.spout.at) < 2.4);
        }
    }

    #[test]
    fn a_record_with_a_garage_says_nothing_else_new() {
        assert_eq!(with_garage(OPEN, 9), with_garage(OPEN, MOST_GARAGE_UP));
        assert_eq!(with_garage(with_garage(OPEN, 5), 2), with_garage(OPEN, 2));
        assert_eq!(garage_up_m(with_garage(OPEN, 2)), Some(0.2));
        assert_eq!(garage_up_m(OPEN), None);
        const { assert!(OPEN_GARAGE + 3 < crate::FALLEN) };
    }
}
