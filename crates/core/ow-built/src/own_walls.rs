//! Walls that say what a building is for: the pointed windows of a church, the rolling doors
//! and ribbed sheets of a workshop, the bars between the panes of a greenhouse, and the door of
//! a shed.
//!
//! The map says what such a building is and nothing of its walls, so these are ours. They
//! only show: nobody is stopped by them who is not by the wall.

use crate::entrance::{DoorIn, Doorway, Streets, add_block, corners_of, doors_of};
use crate::facade::{SHORTEST_M, clear_pane_uv, is_shed};
use crate::hall::{Hall, hall_doorway};
use crate::home::{Home, sides};
use crate::mesh::{BuiltMesh, OPEN_DOOR, Site, WALL_THICKNESS_M, linear, tone_of, variation};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{Building, BuiltTile, GeoPoint, Purpose, Roof};
use ow_geo::Geodetic;
use ow_math::hypot;
use ow_math::polygon::signed_area_m2;

/// Walls whose lengths differ by less than this are as long as each other, in metres.
const SAME_LENGTH_M: f64 = 0.3;
/// How far walls go into the ground at the most level place, in metres. What stands on the
/// ground begins under it by as much.
const IN_GROUND_M: f64 = 0.6;
/// How far frames, and what is within them, are out from the wall, in metres.
const OUT_M: (f64, f64) = (0.025, 0.045);
/// How much room there is between a door and what else is on its wall, in metres.
const FROM_DOOR_M: f64 = 0.6;

/// The windows of a church: how high over the ground they begin, up to what share of the wall
/// they go, how wide each is as a share of how high it is, and between what, in metres but
/// for the shares. They are so many of their widths apart, and their points so many higher
/// than their sides.
const NAVE_FROM_M: f64 = 1.3;
const NAVE_SHARE: f64 = 0.78;
const NAVE_WIDE: f64 = 0.24;
const NAVE_WIDE_M: Plan = (0.9, 2.4);
const NAVE_APART: f64 = 2.7;
const NAVE_POINT: f64 = 0.85;
/// How far apart they are at least, in metres.
const NAVE_LEAST_APART_M: f64 = 3.6;
/// How far the stone round one reaches beyond it, in metres.
const STONE_M: f64 = 0.16;
/// The least height of a window at its side, in metres: a wall with less room has none.
const NAVE_LEAST_M: f64 = 0.8;
/// How many pieces of glass there are over one another at a side.
const NAVE_ROWS: usize = 5;
/// How much brighter coloured glass is than dark panes are, for the light comes through it.
const STAINED_LIFT: f32 = 4.0;
/// The openings of a tower that its bells are heard through: how wide as a share of its side,
/// how high, and how far their points are under the roof, in metres but for the share.
const BELFRY_WIDE: f64 = 0.36;
const BELFRY_M: Plan = (1.9, 0.5);
/// No wall of a tower is longer than this, in metres.
const TOWER_MOST_M: f64 = 6.0;
/// How many corners the outline of a tower has.
const TOWER_CORNERS: usize = 4;
const IN_BELFRY: [u8; 3] = [44, 42, 44];
const STONE: [u8; 3] = [212, 204, 188];
/// The colours of glass in churches, as sRGB.
const STAINED: [[u8; 3]; 5] = [
    [170, 60, 60],
    [70, 100, 190],
    [210, 170, 80],
    [70, 150, 100],
    [140, 90, 170],
];

/// How far apart the ribs of a sheet are at least, how wide and how dark, in metres and as a
/// share of the wall's own colour.
const RIB_EVERY_M: f64 = 1.5;
const RIB_M: f64 = 0.09;
const RIB_KEEPS: f32 = 0.8;
/// How far apart rolling doors are, how wide and high each, and the least length of a wall
/// with any, in metres.
const ROLLING_EVERY_M: f64 = 9.0;
const ROLLING_M: Plan = (3.7, 4.1);
const ROLLING_WALL_M: f64 = 11.0;
/// How much wall there is over a rolling door at least, in metres.
const OVER_ROLLING_M: f64 = 0.7;
/// How far the frame of one reaches beyond it and how high each of its slats is, in metres.
const ROLLING_FRAME_M: f64 = 0.14;
const SLAT_M: f64 = 0.52;
/// The most rolling doors of a wall.
const MOST_ROLLING: usize = 12;
/// The colours of rolling doors, and what frames them.
const ROLLING_COLORS: [[u8; 3]; 4] = [
    [168, 172, 174],
    [204, 202, 194],
    [96, 116, 134],
    [138, 104, 82],
];
const ROLLING_FRAME: [u8; 3] = [66, 68, 72];
/// A strip of windows runs under the roof of a workshop from this height on: how far its top
/// is under the edge and how high it is, in metres.
const STRIP_FROM_M: f64 = 6.0;
const STRIP_M: Plan = (0.8, 0.9);

/// How far apart the bars of a greenhouse are, how thick each is, and how high the wall is
/// that it stands on, in metres.
const BARS_EVERY_M: f64 = 1.2;
const BAR_M: f64 = 0.06;
const SILL_M: f64 = 0.5;
const BAR: [u8; 3] = [232, 236, 232];

/// The door of a shed, and that of a garage, which is in a wall at least so long, in metres.
const SHED_DOOR_M: Plan = (0.95, 1.95);
const YARD_GARAGE_M: Plan = (2.5, 2.1);
const YARD_GARAGE_WALL_M: f64 = 3.6;
/// How much wall there is over either at least, and how wide its frame is, in metres.
const OVER_SHED_DOOR_M: f64 = 0.25;
const SHED_FRAME_M: f64 = 0.09;
/// The window beside a shed's door: from how high over the ground, how wide and how high, and
/// how far from the middle of the wall, in metres.
const SHED_WINDOW_M: (f64, Plan, f64) = (1.15, (0.6, 0.55), 1.25);
const SHED_FRAME: [u8; 3] = [232, 230, 222];
const SHED_DOORS: [[u8; 3]; 5] = [
    [148, 118, 88],
    [214, 210, 200],
    [96, 112, 104],
    [124, 82, 66],
    [170, 176, 180],
];

/// One wall of a building, and what is kept free of it.
struct Here<'a> {
    site: &'a Site,
    from: Plan,
    /// One metre along it, and one metre out from it.
    along: Plan,
    long_m: f64,
    high_m: f64,
    /// From where to where along it doors are, in metres.
    doors: Vec<Plan>,
}

impl Here<'_> {
    /// The place `along_m` along the wall, `up_m` over its foot and `out_m` out from it.
    fn at(&self, along_m: f64, up_m: f64, out_m: f64) -> ow_math::DVec3 {
        let (along, out) = (self.along, (self.along.1, -self.along.0));
        self.site.world(
            self.from.0 + along.0 * along_m + out.0 * out_m,
            self.from.1 + along.1 * along_m + out.1 * out_m,
            up_m,
        )
    }

    /// Whether no door is from one place along it to another.
    fn is_free(&self, from_m: f64, to_m: f64) -> bool {
        let is_clear = |door: &Plan| door.1 + FROM_DOOR_M < from_m || to_m + FROM_DOOR_M < door.0;
        from_m > 0.0 && to_m < self.long_m && self.doors.iter().all(is_clear)
    }

    /// Adds an upright piece that lies flat against the wall.
    fn panel(
        &self,
        mesh: &mut BuiltMesh,
        (start, end): Plan,
        (low, high): Plan,
        out_m: f64,
        color: [f32; 4],
    ) {
        mesh.quad(
            [(start, low), (end, low), (end, high), (start, high)]
                .map(|(along_m, up_m)| self.at(along_m, up_m, out_m)),
            color,
        );
    }

    /// Adds a pane of glass that a room behind lights at night, tinted.
    fn pane(&self, mesh: &mut BuiltMesh, across: Plan, up: [Plan; 2], tint: [f32; 4]) {
        // The foot goes from the first height to the second, and the top as well.
        let [foot, top] = up;
        let corners = [
            (across.0, foot.0),
            (across.1, foot.1),
            (across.1, top.1),
            (across.0, top.0),
        ];
        let corners = corners.map(|(along_m, up_m)| self.at(along_m, up_m, OUT_M.1));
        mesh.wall_quad(corners, Some(clear_pane_uv()), tint);
    }

    /// The middles of things that stand `every_m` apart along the wall, evenly.
    fn middles(&self, every_m: f64) -> impl Iterator<Item = f64> + use<> {
        let count = (self.long_m / every_m).floor().max(0.0) as usize;
        let apart_m = self.long_m / count.max(1) as f64;
        (0..count).map(move |index| (index as f64 + 0.5) * apart_m)
    }

    /// The opening high up in the wall of a tower.
    fn add_belfry(&self, mesh: &mut BuiltMesh, tone: f32) {
        let half_m = self.long_m * BELFRY_WIDE * 0.5;
        let (middle_m, point_m) = (self.long_m * 0.5, self.high_m - BELFRY_M.1);
        let foot_m = point_m - BELFRY_M.0;
        for (beyond_m, out_m, color) in [
            (STONE_M, OUT_M.0, linear(STONE, tone)),
            (0.0, OUT_M.1, linear(IN_BELFRY, tone)),
        ] {
            let sides = (middle_m - half_m - beyond_m, middle_m + half_m + beyond_m);
            let side_m = point_m - half_m * 1.4;
            self.panel(mesh, sides, (foot_m - beyond_m, side_m), out_m, color);
            let point = (middle_m, point_m + beyond_m * 1.7);
            let gable = [(sides.0, side_m), (sides.1, side_m), point];
            mesh.triangle(
                gable.map(|(along_m, up_m)| self.at(along_m, up_m, out_m)),
                color,
            );
        }
    }

    /// The pointed windows of a church.
    fn add_nave(&self, mesh: &mut BuiltMesh, tone: f32, draw: f64) {
        let foot_m = IN_GROUND_M + NAVE_FROM_M;
        let tall_m = self.high_m * NAVE_SHARE - foot_m;
        let wide_m = (tall_m * NAVE_WIDE).clamp(NAVE_WIDE_M.0, NAVE_WIDE_M.1);
        let rises_m = wide_m * NAVE_POINT;
        let side_m = foot_m + tall_m - rises_m;
        if side_m - foot_m < NAVE_LEAST_M {
            return;
        }
        let half_m = wide_m * 0.5;
        let stone = linear(STONE, tone);
        for (number, middle_m) in self
            .middles((wide_m * NAVE_APART).max(NAVE_LEAST_APART_M))
            .enumerate()
        {
            let reach_m = half_m + STONE_M;
            if !self.is_free(middle_m - reach_m, middle_m + reach_m) {
                continue;
            }
            let low_m = foot_m - STONE_M;
            let sides = (middle_m - reach_m, middle_m + reach_m);
            self.panel(mesh, sides, (low_m, side_m), OUT_M.0, stone);
            let point_m = side_m + rises_m;
            let corner = |along_m: f64, up_m: f64| self.at(along_m, up_m, OUT_M.0);
            let gable = [
                corner(sides.0, side_m),
                corner(sides.1, side_m),
                corner(middle_m, point_m + STONE_M * 2.0),
            ];
            mesh.triangle(gable, stone);
            let row_m = (side_m - foot_m) / NAVE_ROWS as f64;
            for (half, across) in [(middle_m - half_m, middle_m), (middle_m, middle_m + half_m)]
                .into_iter()
                .enumerate()
            {
                for row in 0..=NAVE_ROWS {
                    let pick = (draw * 977.0) as usize + number + row * 2 + half * 3;
                    let tint = STAINED.get(pick % STAINED.len()).map_or([1.0; 4], |color| {
                        let [red, green, blue, all] = linear(*color, 1.0);
                        [
                            red * STAINED_LIFT,
                            green * STAINED_LIFT,
                            blue * STAINED_LIFT,
                            all,
                        ]
                    });
                    let low_m = foot_m + row as f64 * row_m;
                    let up = if row < NAVE_ROWS {
                        [(low_m, low_m), (low_m + row_m, low_m + row_m)]
                    } else if half == 0 {
                        [(side_m, side_m), (side_m, point_m)]
                    } else {
                        [(side_m, side_m), (point_m, side_m)]
                    };
                    self.pane(mesh, across, up, tint);
                }
            }
        }
    }

    /// The ribs, the rolling doors and the strip of windows of a workshop.
    fn add_workshop(
        &self,
        mesh: &mut BuiltMesh,
        own: [u8; 3],
        (tone, draw): (f32, f64),
        wall: usize,
    ) {
        let rib = linear(own, tone * RIB_KEEPS);
        for middle_m in self.middles(RIB_EVERY_M) {
            if self.is_free(middle_m - RIB_M, middle_m + RIB_M) {
                let across = (middle_m - RIB_M * 0.5, middle_m + RIB_M * 0.5);
                self.panel(mesh, across, (0.0, self.high_m), OUT_M.0 * 0.5, rib);
            }
        }
        let frame = linear(ROLLING_FRAME, tone);
        if self.high_m >= STRIP_FROM_M {
            let top_m = self.high_m - STRIP_M.0;
            let up = (top_m - STRIP_M.1, top_m);
            for middle_m in self.middles(RIB_EVERY_M * 2.0) {
                let half_m = RIB_EVERY_M - RIB_M;
                let across = (middle_m - half_m, middle_m + half_m);
                self.panel(mesh, across, up, OUT_M.0, frame);
                let across = (across.0 + RIB_M, across.1 - RIB_M);
                let (low_m, high_m) = (up.0 + RIB_M, up.1 - RIB_M);
                self.pane(mesh, across, [(low_m, low_m), (high_m, high_m)], [1.0; 4]);
            }
        }
        // Every other wall is where the lorries come.
        let has_doors = (wall + (draw * 311.0) as usize).is_multiple_of(2);
        let top_m = IN_GROUND_M + ROLLING_M.1;
        if !has_doors || self.long_m < ROLLING_WALL_M || self.high_m < top_m + OVER_ROLLING_M {
            return;
        }
        let color = ROLLING_COLORS
            .get((draw * 701.0) as usize % ROLLING_COLORS.len())
            .copied()
            .unwrap_or(ROLLING_FRAME);
        let half_m = ROLLING_M.0 * 0.5;
        for middle_m in self.middles(ROLLING_EVERY_M).take(MOST_ROLLING) {
            let reach_m = half_m + ROLLING_FRAME_M;
            if !self.is_free(middle_m - reach_m, middle_m + reach_m) {
                continue;
            }
            let at = |along_m: f64, up_m: f64, out_m: f64| self.at(along_m, up_m, out_m);
            let whole = (middle_m - reach_m, middle_m + reach_m);
            add_block(
                mesh,
                &at,
                (whole.0, whole.1, 0.0, top_m + ROLLING_FRAME_M),
                OUT_M.1,
                false,
                frame,
            );
            let slats = (ROLLING_M.1 / SLAT_M).round() as u32;
            let slat_m = ROLLING_M.1 / f64::from(slats);
            for slat in 0..slats {
                // The lowest goes on into the ground, where that falls away.
                let low_m = if slat == 0 {
                    0.0
                } else {
                    IN_GROUND_M + f64::from(slat) * slat_m
                };
                let high_m = IN_GROUND_M + f64::from(slat + 1) * slat_m;
                let shade = if slat.is_multiple_of(2) { 1.0 } else { 0.8 };
                self.panel(
                    mesh,
                    (middle_m - half_m, middle_m + half_m),
                    (low_m, high_m),
                    OUT_M.1 + 0.015,
                    linear(color, tone * shade),
                );
            }
        }
    }

    /// The door of a shed or a garage in a yard, and the window beside it. The ground is
    /// `ground_m` high at the wall, in metres above its foot.
    fn add_shed_door(&self, mesh: &mut BuiltMesh, ground_m: f64, (tone, draw): (f32, f64)) {
        let is_garage = self.long_m >= YARD_GARAGE_WALL_M;
        let (wide_m, tall_m) = if is_garage {
            YARD_GARAGE_M
        } else {
            SHED_DOOR_M
        };
        let top_m = ground_m + tall_m;
        let half_m = wide_m * 0.5;
        let room_m = half_m + SHED_FRAME_M * 2.0;
        if self.high_m < top_m + OVER_SHED_DOOR_M || self.long_m < room_m * 2.0 {
            return;
        }
        let color = SHED_DOORS
            .get((draw * 701.0) as usize % SHED_DOORS.len())
            .copied()
            .unwrap_or(SHED_FRAME);
        let frame = linear(SHED_FRAME, tone);
        let middle_m = self.long_m * 0.5;
        let at = |along_m: f64, up_m: f64, out_m: f64| self.at(along_m, up_m, out_m);
        let out = (
            middle_m - half_m - SHED_FRAME_M,
            middle_m + half_m + SHED_FRAME_M,
        );
        let around = (out.0, out.1, 0.0, top_m + SHED_FRAME_M);
        add_block(mesh, &at, around, OUT_M.1, false, frame);
        // A garage has panels over one another, a shed planks side by side.
        let count = if is_garage { 4_u32 } else { 5 };
        for piece in 0..count {
            let share = |number: u32| f64::from(number) / f64::from(count);
            let shade = if piece.is_multiple_of(2) { 1.0 } else { 0.86 };
            let paint = linear(color, tone * shade);
            let (across, up) = if is_garage {
                let low_m = if piece == 0 {
                    0.0
                } else {
                    ground_m + tall_m * share(piece)
                };
                let high_m = ground_m + tall_m * share(piece + 1);
                ((middle_m - half_m, middle_m + half_m), (low_m, high_m))
            } else {
                let left_m = middle_m - half_m;
                let sides = (
                    left_m + wide_m * share(piece),
                    left_m + wide_m * share(piece + 1),
                );
                (sides, (0.0, top_m))
            };
            self.panel(mesh, across, up, OUT_M.1 + 0.015, paint);
        }
        let (over_m, (across_m, high_m), aside_m) = SHED_WINDOW_M;
        let window_m = middle_m + aside_m;
        if !is_garage && window_m + across_m < self.long_m {
            let (low_m, high_m) = (ground_m + over_m, ground_m + over_m + high_m);
            let reach_m = across_m * 0.5 + SHED_FRAME_M;
            let sides = (window_m - reach_m, window_m + reach_m);
            let up = (low_m - SHED_FRAME_M, high_m + SHED_FRAME_M);
            self.panel(mesh, sides, up, OUT_M.0, frame);
            let pane = (sides.0 + SHED_FRAME_M, sides.1 - SHED_FRAME_M);
            self.pane(mesh, pane, [(low_m, low_m), (high_m, high_m)], [1.0; 4]);
        }
    }

    /// The bars of a greenhouse, and the low wall under them.
    fn add_bars(&self, mesh: &mut BuiltMesh, tone: f32) {
        let color = linear(BAR, tone);
        let sill_m = IN_GROUND_M + SILL_M;
        let whole = (0.0, self.long_m);
        self.panel(mesh, whole, (0.0, sill_m), OUT_M.0, linear(STONE, tone));
        for up_m in [f64::midpoint(sill_m, self.high_m), self.high_m - BAR_M] {
            self.panel(mesh, whole, (up_m, up_m + BAR_M), OUT_M.0, color);
        }
        for middle_m in self.middles(BARS_EVERY_M) {
            let across = (middle_m - BAR_M * 0.5, middle_m + BAR_M * 0.5);
            self.panel(mesh, across, (sill_m, self.high_m), OUT_M.0, color);
        }
    }
}

/// Adds what is on the walls of the buildings of a tile that are for something of their own.
/// `streets` says where their doors are, and `lost_walls` which wall sections are knocked out
/// of one, one bit each: then it has none of this.
pub(crate) fn add_own_walls(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    streets: &Streets,
    lost_walls: &dyn Fn(u32) -> u64,
) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    for (index, building) in tile.buildings.iter().enumerate() {
        let is_whole = lost_walls(index as u32) & ((1 << OPEN_DOOR) - 1) == 0;
        // The front of a shop is on the wall it is told, which another may take for its own. Of
        // those people walk into, a church keeps its windows.
        let mut places = tile
            .places
            .iter()
            .filter(|at| at.building as usize == index);
        let hall = places.next();
        if hall.is_some_and(|place| place.hall() != Some(Hall::Church)) {
            continue;
        }
        let is_home = matches!(building.purpose, Purpose::Other | Purpose::House);
        let is_any = building.purpose.has_own_walls() || is_home;
        if is_any && building.roof != Roof::Deck && is_whole {
            let open = hall.and_then(|place| hall_doorway(tile, place, 0));
            let open = open.map(|(_, _, doorway)| doorway);
            add_to(mesh, building, streets, open);
        }
    }
    mesh.bare_from_here();
}

fn add_to(mesh: &mut BuiltMesh, building: &Building, streets: &Streets, open: Option<Doorway>) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let high_m = f64::from(building.height_m);
    if !high_m.is_finite() {
        return;
    }
    let site = Site::at(first, f64::from(building.base_m));
    let corners = corners_of(building, &site);
    let over_m = high_m - building.highest_ground_m();
    let is_shed = is_shed(building.purpose, over_m, signed_area_m2(&corners));
    if !is_shed && !building.purpose.has_own_walls() {
        return;
    }
    // What is walked into has the one door.
    let doors = doors_of(streets, building, &corners).filter(|_| open.is_none());
    let doors: Vec<DoorIn> = doors
        .map(|doors| [doors.alley, doors.garage, doors.front])
        .into_iter()
        .flatten()
        .flatten()
        .collect();
    let (tone, draw) = (tone_of(first), f64::from(variation(first)));
    let ends = corners.iter().zip(corners.iter().cycle().skip(1));
    let length_m = |(from, to): (&Plan, &Plan)| hypot(to.0 - from.0, to.1 - from.1);
    let longest_m = ends.clone().map(length_m).fold(0.0, f64::max);
    let mut has_door = false;
    for (wall, (from, to)) in ends.enumerate() {
        let way = (to.0 - from.0, to.1 - from.1);
        let long_m = hypot(way.0, way.1);
        if long_m.is_nan() || long_m < SHORTEST_M || building.is_cut(wall) {
            continue;
        }
        let is_here = |door: &&DoorIn| {
            let at = door.0.from;
            hypot(at.0 - from.0, at.1 - from.1) < 0.01
        };
        let taken = |door: &DoorIn| (door.1 - door.2.0 * 0.5, door.1 + door.2.0 * 0.5);
        let way_in = open.filter(|open| open.wall == wall);
        let way_in = way_in.map(|open| (open.hole.0, open.hole.1));
        let here = Here {
            site: &site,
            from: *from,
            along: (way.0 / long_m, way.1 / long_m),
            long_m,
            high_m,
            doors: doors
                .iter()
                .filter(is_here)
                .map(taken)
                .chain(way_in)
                .collect(),
        };
        match building.purpose {
            Purpose::Church if building.roof == Roof::Pyramid && long_m < TOWER_MOST_M => {
                here.add_belfry(mesh, tone);
            }
            Purpose::Church => here.add_nave(mesh, tone, draw),
            Purpose::Workshop => {
                here.add_workshop(mesh, building.wall_color, (tone, draw), wall);
            }
            Purpose::Glasshouse => here.add_bars(mesh, tone),
            // The door is in the first of the longest walls, or as good as.
            Purpose::Other | Purpose::House if !has_door && long_m > longest_m - SAME_LENGTH_M => {
                has_door = true;
                let ground_m = building.highest_ground_m().max(IN_GROUND_M);
                here.add_shed_door(mesh, ground_m, (tone, draw));
            }
            _ => {}
        }
    }
}

/// Adds the windows of a church to the insides of its walls, where its room is behind them.
pub(crate) fn add_nave_inside(
    mesh: &mut BuiltMesh,
    building: &Building,
    (site, corners): (&Site, &[Plan]),
    home: &Home,
    open: &Doorway,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let (tone, draw) = (tone_of(first), f64::from(variation(first)));
    let up_to_m = home.levels.first().map_or(0.0, |level| level.ceiling_m);
    for (wall, from, along, long_m) in sides(corners) {
        if long_m < SHORTEST_M {
            continue;
        }
        // Seen from inside, the wall runs the other way: what is so far from its end is as far
        // from its start.
        let turned = |along_m: f64| long_m - along_m;
        let to = (from.0 + along.0 * long_m, from.1 + along.1 * long_m);
        let way_in = (open.wall == wall).then(|| (turned(open.hole.1), turned(open.hole.0)));
        // Where no room is behind the wall nothing is added either.
        let mut free: Vec<Plan> = Vec::new();
        for (_, corner, way, length_m) in sides(&home.outline) {
            let off = (corner.0 - from.0, corner.1 - from.1);
            let aside_m = off.0 * along.1 - off.1 * along.0;
            if way.0 * along.0 + way.1 * along.1 > 0.999 && aside_m.abs() < 1e-3 {
                let start_m = off.0 * along.0 + off.1 * along.1;
                free.push((turned(start_m + length_m), turned(start_m)));
            }
        }
        free.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut taken = Vec::new();
        let mut from_m = -FROM_DOOR_M;
        for (start, end) in free {
            if start > from_m + FROM_DOOR_M + SAME_LENGTH_M {
                taken.push((from_m, start));
            }
            from_m = from_m.max(end);
        }
        if from_m < long_m - SAME_LENGTH_M {
            taken.push((from_m, long_m + FROM_DOOR_M));
        }
        let inward = (-along.1, along.0);
        let here = Here {
            site,
            from: (
                to.0 + inward.0 * WALL_THICKNESS_M,
                to.1 + inward.1 * WALL_THICKNESS_M,
            ),
            along: (-along.0, -along.1),
            long_m,
            high_m: f64::from(building.height_m),
            doors: taken.into_iter().chain(way_in).collect(),
        };
        if here.high_m * NAVE_SHARE + STONE_M * 2.0 < up_to_m {
            here.add_nave(mesh, tone, draw);
        }
    }
}

/// Where the bells hang of those buildings that are the towers of churches.
pub fn bells(buildings: &[Building]) -> impl Iterator<Item = Geodetic> {
    let is_tower = |building: &&Building| {
        building.purpose == Purpose::Church
            && building.roof == Roof::Pyramid
            && building.footprint.len() == TOWER_CORNERS
    };
    buildings.iter().filter(is_tower).map(|tower| {
        let middle = |of: fn(&GeoPoint) -> f64| {
            tower.footprint.iter().map(of).sum::<f64>() / TOWER_CORNERS as f64
        };
        Geodetic::from_degrees(
            middle(|corner| corner.latitude_deg),
            middle(|corner| corner.longitude_deg),
            f64::from(tower.base_m + tower.height_m) - BELFRY_M.0,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::tests::sample;

    fn added(purpose: Purpose, lost: u64) -> (usize, usize) {
        let mut tile = sample();
        tile.places.clear();
        tile.buildings[0].purpose = purpose;
        tile.buildings[0].height_m = 7.0;
        let streets = Streets::of(&tile).unwrap();
        let mut mesh = BuiltMesh::new(&tile);
        add_own_walls(&mut mesh, &tile, &streets, &|_| lost);
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        let glass = clear_pane_uv();
        let lit = mesh.uvs.iter().filter(|uv| glass.contains(uv)).count();
        (mesh.triangle_count(), lit)
    }

    #[test]
    fn a_church_a_workshop_and_a_greenhouse_have_walls_of_their_own_while_they_stand() {
        assert_eq!(added(Purpose::Other, 0), (0, 0));
        assert_eq!(added(Purpose::School, 0), (0, 0));
        for purpose in [Purpose::Church, Purpose::Workshop] {
            let (triangles, lit) = added(purpose, 0);
            assert!(triangles > 20 && lit > 8, "{purpose:?} {triangles} {lit}");
        }
        let (triangles, lit) = added(Purpose::Glasshouse, 0);
        assert!(triangles > 20 && lit == 0, "{triangles} {lit}");
        assert_eq!(added(Purpose::Church, 1), (0, 0));
        // A tower has an opening on each side: a frame, what is in it, and both their points.
        let mut tile = sample();
        tile.places.clear();
        let corner = tile.buildings[0].footprint[0];
        let tower = &mut tile.buildings[0];
        (tower.purpose, tower.roof) = (Purpose::Church, Roof::Pyramid);
        for (number, at) in tower.footprint.iter_mut().enumerate() {
            let east = if matches!(number % 4, 1 | 2) {
                4e-5
            } else {
                0.0
            };
            let north = if number % 4 > 1 { 4e-5 } else { 0.0 };
            *at = crate::GeoPoint::new(corner.longitude_deg + east, corner.latitude_deg + north);
        }
        let streets = Streets::of(&tile).unwrap();
        let mut mesh = BuiltMesh::new(&tile);
        add_own_walls(&mut mesh, &tile, &streets, &|_| 0);
        assert_eq!(mesh.triangle_count(), 4 * 2 * 3);
        let bell = bells(&tile.buildings).next().unwrap();
        let tower = &tile.buildings[0];
        let top_m = f64::from(tower.base_m + tower.height_m);
        assert!(bell.height_m < top_m && bell.height_m > top_m - 3.0);
        assert!((bell.latitude_rad.to_degrees() - corner.latitude_deg).abs() < 4e-5);
        tile.buildings[0].purpose = Purpose::Other;
        assert_eq!(bells(&tile.buildings).count(), 0);
        // The same outline as a shed has one door, in one of its two longest walls, and one so
        // low that no door fits has none.
        for (height_m, least, most) in [(3.2, 8, 24), (1.8, 0, 0)] {
            tile.buildings[0].height_m = height_m;
            let mut mesh = BuiltMesh::new(&tile);
            add_own_walls(&mut mesh, &tile, &streets, &|_| 0);
            assert!((least..=most).contains(&mesh.triangle_count()));
        }
    }
}
