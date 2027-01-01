//! What grows along the fronts of houses: clipped hedges, round shrubs and beds of flowers or
//! succulents, for whoever is near enough to see them.
//!
//! The map knows only the few hedges somebody has drawn, so these are ours. They are not
//! solid, and everybody who holds the same tile sees the same ones.

use crate::entrance::{Streets, Wall, corners_of, front_of};
use crate::garden::{Blossom, CLIMBER_FOOT_M, DRY, FLOWERS, Small};
use crate::leaves::{SOLID_UV, leaf_uv};
use crate::mesh::{BuiltMesh, Site, linear, variation};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::tile::{Building, BuiltTile, Roof};
use ow_math::{DVec3, SeededRng};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, TAU};

/// How much room is left beside a door and at the end of a wall, in metres.
const FROM_DOOR_M: f64 = 0.6;
const FROM_END_M: f64 = 0.3;
/// How much is left between a door and what climbs the wall beside it, in metres.
const CLIMBER_FROM_DOOR_M: f64 = 1.0;
/// The walls of a front beside the one with the door: the shortest that counts and how far back
/// or forward one may be, in metres, how nearly it looks the same way, as the cosine of what is
/// between, and the most walls planted before one house.
const SHORTEST_M: f64 = 2.0;
const SET_BACK_M: f64 = 7.0;
const SAME_WAY: f64 = 0.95;
const MOST_WALLS: usize = 4;
/// The shortest hedge, how long one bush of it is and how thick it is, in metres.
const LEAST_M: f64 = 1.2;
const BUSH_M: f64 = 1.1;
const THICK_M: f64 = 0.55;
/// How far from the wall anything stands and how far the street has to be from the wall, in
/// metres.
const FROM_WALL_M: f64 = 0.25;
const STREET_BEYOND_M: f64 = 8.0;
/// The most the ground may rise or fall along the wall, in metres to a metre.
const STEEPEST: f64 = 0.2;
/// How far over its base a building has the ground where its tile says nothing of it, in metres:
/// what is under the ground there is its foundation.
const LEVEL_GROUND_M: f64 = 0.65;
/// The least and the most a hedge and a shrub are high, in metres, and how deep each goes
/// into the ground for where that falls away.
const HEDGE_HIGH_M: (f64, f64) = (0.6, 1.2);
const SHRUB_HIGH_M: (f64, f64) = (0.45, 1.1);
pub(crate) const SUNK_M: f64 = 0.8;
/// The most plants before one building.
const MOST: usize = 14;
const MOST_SMALL: usize = 16;
/// By how much a bed is made longer until it meets something, and the longest one is without a
/// gap, in metres.
const BED_STEP_M: f64 = 0.4;
const LONGEST_BED_M: f64 = 7.0;
/// How many sides a shrub has, and how much a corner is moved in or out at most, as a share.
const SIDES: usize = 6;
const LUMPY: f64 = 0.2;
/// How many bunches of leaves stand out of a shrub, how large each is against its width, and how
/// far from its middle, as a share of the way to its outside.
const TUFTS: usize = 6;
const TUFT: (f64, f64) = (0.24, 0.32);
const TUFTS_OUT: f64 = 0.88;
/// How many stand out of the edge and of the front of each bush of a hedge, how large they are in
/// metres, and how far before its faces.
const HEDGE_TUFTS: usize = 3;
const HEDGE_TUFT_M: (f64, f64) = (0.16, 0.26);
const TUFT_BEFORE_M: f64 = 0.03;
/// How much brighter leaves are than their colour, for their picture takes as much away, and
/// how dark they are at the foot.
pub(crate) const LEAF_LIFT: f64 = 1.7;
const FOOT_TONE: f64 = 0.6;
/// Colours of leaves, and of shrubs in flower, as sRGB.
const LEAVES: [[u8; 3]; 4] = [[58, 92, 44], [76, 104, 50], [48, 80, 46], [92, 106, 66]];
const IN_FLOWER: [[u8; 3]; 4] = [
    [176, 54, 108],
    [206, 120, 60],
    [150, 112, 176],
    [222, 214, 196],
];
const FLOWERS_ONE_IN: usize = 5;

/// The hedges and shrubs along the fronts of a tile's buildings that nobody trades in. Its
/// texture coordinates are those of [`leaf_picture`](crate::leaf_picture). A tile that is only
/// seen from far off has none. What flowers does so as it is on a day,
/// counted from the turn of the year.
pub fn hedges_mesh(tile: &BuiltTile, day_of_year: f64) -> BuiltMesh {
    let mut mesh = BuiltMesh::new(tile);
    if tile.id.level < PAINT_FROM_LEVEL {
        return mesh;
    }
    let Some(streets) = Streets::of(tile) else {
        return mesh;
    };
    let trades: BTreeSet<u32> = tile.places.iter().map(|place| place.building).collect();
    for (index, building) in (0_u32..).zip(&tile.buildings) {
        if building.roof != Roof::Deck && !trades.contains(&index) {
            plant(&mut mesh, &streets, building, day_of_year, &mut Vec::new());
        }
    }
    mesh.uvs.resize(mesh.positions.len(), SOLID_UV);
    // They are clipped and stiff: the wind that bends trees leaves them be.
    for color in &mut mesh.colors {
        color[3] = 0.0;
    }
    mesh
}

/// The plants in flower in the beds before the houses of a tile that stand within so many metres
/// of a place, given in Earth-centred metres, on a day counted from the turn of the year. They
/// are those [`hedges_mesh`] draws.
pub fn blossoms(tile: &BuiltTile, day_of_year: f64, near: DVec3, within_m: f64) -> Vec<Blossom> {
    let mut found = Vec::new();
    if tile.id.level < PAINT_FROM_LEVEL {
        return found;
    }
    let is_near = |building: &Building| {
        let base_m = f64::from(building.base_m);
        building.footprint.iter().any(|corner| {
            let at = Site::at(*corner, base_m).world(0.0, 0.0, 0.0);
            at.distance(near) < within_m
        })
    };
    let near: Vec<(u32, &Building)> = (0_u32..)
        .zip(&tile.buildings)
        .filter(|(_, building)| building.roof != Roof::Deck && is_near(building))
        .collect();
    if near.is_empty() {
        return found;
    }
    let Some(streets) = Streets::of(tile) else {
        return found;
    };
    let mut mesh = BuiltMesh::new(tile);
    for (index, building) in near {
        if tile.places.iter().any(|place| place.building == index) {
            continue;
        }
        let mut own = Vec::new();
        plant(&mut mesh, &streets, building, day_of_year, &mut own);
        found.extend(own.into_iter().map(|blossom| Blossom {
            building: index,
            ..blossom
        }));
    }
    found
}

/// Something that grows before a wall.
pub(crate) struct Bed<'a> {
    pub(crate) mesh: &'a mut BuiltMesh,
    /// What of it is in flower and can be cut.
    pub(crate) blossoms: &'a mut Vec<Blossom>,
    site: Site,
    from: Plan,
    along: Plan,
    out: Plan,
    /// How high the ground is where the wall begins, in metres above the base of the building,
    /// and how much higher it is with each metre along the wall.
    ground_m: f64,
    climb: f64,
}

/// How high the ground is at a corner of a building, in metres above its base. What a tile says
/// nothing of is level.
fn ground_at(building: &Building, site: &Site, corner: Plan) -> f64 {
    let base_m = f64::from(building.base_m);
    let off_m = |point| {
        let (east, north, _) = site.local(point, base_m);
        (east - corner.0).hypot(north - corner.1)
    };
    building
        .footprint
        .iter()
        .zip(&building.ground_m)
        .map(|(point, ground_m)| (off_m(*point), f64::from(*ground_m)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(LEVEL_GROUND_M, |(_, ground_m)| ground_m)
}

fn plant(
    mesh: &mut BuiltMesh,
    streets: &Streets,
    building: &Building,
    day_of_year: f64,
    blossoms: &mut Vec<Blossom>,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let mut rng = SeededRng::new((f64::from(variation(first)) * 7e9) as u64);
    let draw = rng.next_f64();
    let garden = building.style.garden();
    let climbs = rng.next_f64() < garden.climber;
    let (with_shrubs, with_flowers) = (
        garden.hedge + garden.shrubs,
        garden.hedge + garden.shrubs + garden.flowers,
    );
    if draw >= with_flowers + garden.dry && !climbs {
        return;
    }
    let grows = if draw < garden.hedge {
        let high_m = rng.range(HEDGE_HIGH_M.0, HEDGE_HIGH_M.1);
        Some(Grows::Hedge(high_m, LEAVES[rng.index(LEAVES.len())]))
    } else if draw < with_shrubs {
        Some(Grows::Shrubs(LEAVES[rng.index(LEAVES.len())]))
    } else if draw < with_flowers + garden.dry {
        let is_dry = draw >= with_flowers;
        let kinds = if is_dry { DRY } else { FLOWERS };
        let kinds = [rng.index(kinds.len()), rng.index(kinds.len())].map(|kind| &kinds[kind]);
        Some(Grows::Small { is_dry, kinds })
    } else {
        None
    };
    let site = Site::at(first, f64::from(building.base_m));
    let corners = corners_of(building, &site);
    let Some((front, taken)) = front_of(streets, building, &corners) else {
        return;
    };
    if front.road_m.0 < STREET_BEYOND_M {
        return;
    }
    let mut waits = climbs;
    for (from, length_m, taken) in fronts(&front, taken, &corners) {
        let end = (
            from.0 + front.along.0 * length_m,
            from.1 + front.along.1 * length_m,
        );
        let ground_m = [from, end].map(|corner| ground_at(building, &site, corner));
        let climb = (ground_m[1] - ground_m[0]) / length_m;
        if climb.abs() > STEEPEST {
            continue;
        }
        let mut bed = Bed {
            mesh,
            blossoms,
            site: Site::at(first, f64::from(building.base_m)),
            from,
            along: front.along,
            out: front.out,
            ground_m: ground_m[0],
            climb,
        };
        if waits {
            let high_m = f64::from(building.height_m) - ground_m[0].max(ground_m[1]);
            let mut own = rng.fork(1);
            waits = !bed.climbs((length_m, high_m), &taken, day_of_year, &mut own);
        }
        match &grows {
            Some(Grows::Hedge(high_m, color)) => {
                bed.hedges(length_m, &taken, (*high_m, *color), &mut rng);
            }
            Some(Grows::Shrubs(color)) => bed.shrubs(length_m, &taken, *color, &mut rng),
            Some(Grows::Small { is_dry, kinds }) => {
                bed.beds(length_m, &taken, (*is_dry, kinds), day_of_year, &mut rng);
            }
            None => {}
        }
    }
}

/// What grows along the front of one house.
enum Grows {
    /// A hedge so high, in metres, of a colour.
    Hedge(f64, [u8; 3]),
    Shrubs([u8; 3]),
    /// Two kinds of small plants by turns, in bark or in stones.
    Small {
        is_dry: bool,
        kinds: [&'static Small; 2],
    },
}

/// Where along a wall doors are, from and to, in metres from its beginning.
type Doors = Vec<(f64, f64)>;

/// The walls along the front of a house: where each begins, how long it is and where its doors
/// are. First the one with the front door, then those beside it that look the same way, since
/// few houses have a front in one piece.
fn fronts(front: &Wall, doors: Doors, corners: &[Plan]) -> Vec<(Plan, f64, Doors)> {
    let mut walls = vec![(front.from, front.length_m, doors)];
    for (from, to) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        let way = (to.0 - from.0, to.1 - from.1);
        let length_m = way.0.hypot(way.1);
        let off = (from.0 - front.from.0, from.1 - front.from.1);
        let behind_m = -(off.0 * front.out.0 + off.1 * front.out.1);
        let is_along = way.0 * front.along.0 + way.1 * front.along.1 > SAME_WAY * length_m;
        if from != &front.from
            && length_m > SHORTEST_M
            && is_along
            && (-SET_BACK_M..SET_BACK_M).contains(&behind_m)
        {
            walls.push((*from, length_m, Vec::new()));
        }
    }
    walls.truncate(MOST_WALLS);
    walls
}

/// Whether a stretch of a wall so long is clear of its ends and its doors, all in metres.
fn is_free(length_m: f64, doors: &Doors, from: f64, to: f64) -> bool {
    let is_off = |(start, end): &(f64, f64)| to < start - FROM_DOOR_M || from > end + FROM_DOOR_M;
    from >= FROM_END_M && to <= length_m - FROM_END_M && doors.iter().all(is_off)
}

impl Bed<'_> {
    /// Bougainvillea from one end of the wall or the other, where no door is. False if there is
    /// no room at either.
    fn climbs(
        &mut self,
        (length_m, high_m): (f64, f64),
        doors: &Doors,
        day_of_year: f64,
        rng: &mut SeededRng,
    ) -> bool {
        if length_m < CLIMBER_FOOT_M * 2.0 {
            return false;
        }
        let ends = [
            (CLIMBER_FOOT_M * 0.6, 1.0),
            (length_m - CLIMBER_FOOT_M * 0.6, -1.0),
        ];
        let free = |at: &(f64, f64)| {
            let half_m = CLIMBER_FOOT_M * 0.5;
            let is_off = |(start, end): &(f64, f64)| at.0 + half_m < *start || at.0 - half_m > *end;
            doors.iter().all(is_off)
        };
        let first = rng.index(2);
        let mut either = [ends[first], ends[1 - first]].into_iter();
        let Some((from_m, way)) = either.find(free) else {
            return false;
        };
        // Not over a door, nor over the number beside it.
        let to_door_m = doors
            .iter()
            .map(|(start, end)| {
                if way > 0.0 {
                    start - from_m
                } else {
                    from_m - end
                }
            })
            .filter(|away_m| *away_m > 0.0)
            .fold(length_m, f64::min);
        let room_m = to_door_m - CLIMBER_FROM_DOOR_M;
        self.climber((from_m, way, room_m), (length_m, high_m), day_of_year, rng);
        true
    }

    fn beds(
        &mut self,
        length_m: f64,
        doors: &Doors,
        (is_dry, kinds): (bool, &[&Small; 2]),
        day_of_year: f64,
        rng: &mut SeededRng,
    ) {
        let mut from = FROM_END_M;
        let mut planted = 0;
        while from + LEAST_M < length_m && planted < MOST_SMALL {
            let mut to = from;
            while is_free(length_m, doors, from, to + BED_STEP_M) && to - from < LONGEST_BED_M {
                to += BED_STEP_M;
            }
            if to - from >= LEAST_M {
                self.earth((from, to), is_dry);
                let mut at = from;
                while planted < MOST_SMALL {
                    let kind = kinds[planted % kinds.len()];
                    let high_m = rng.range(kind.high_m.0, kind.high_m.1);
                    let wide_m = high_m * kind.wide * rng.range(0.9, 1.1);
                    if at + wide_m > to {
                        break;
                    }
                    let out_m = 0.55 + rng.range(-0.1, 0.12);
                    let place = (at + wide_m * 0.5, out_m);
                    self.small(place, kind, (wide_m, high_m), day_of_year, rng);
                    at += wide_m + rng.range(0.0, 0.15);
                    planted += 1;
                }
            }
            from = to + BED_STEP_M;
        }
    }

    fn hedges(
        &mut self,
        length_m: f64,
        doors: &Doors,
        (high_m, color): (f64, [u8; 3]),
        rng: &mut SeededRng,
    ) {
        let mut from = FROM_END_M;
        let mut planted = 0;
        while from < length_m && planted < MOST {
            // As far as it goes to the next door.
            let mut to = from;
            while is_free(length_m, doors, from, to + BUSH_M) && planted < MOST {
                to += BUSH_M;
                planted += 1;
            }
            if to - from >= LEAST_M {
                self.hedge((from, to), high_m, color, rng);
            }
            from = to + BUSH_M * 0.5;
        }
    }

    fn shrubs(&mut self, length_m: f64, doors: &Doors, color: [u8; 3], rng: &mut SeededRng) {
        let mut at = FROM_END_M;
        for _ in 0..MOST {
            let high_m = rng.range(SHRUB_HIGH_M.0, SHRUB_HIGH_M.1);
            let wide_m = high_m * rng.range(0.9, 1.3);
            at += wide_m * 0.5 + rng.range(0.0, 0.9);
            if is_free(length_m, doors, at - wide_m * 0.5, at + wide_m * 0.5) {
                let color = if rng.index(FLOWERS_ONE_IN) == 0 {
                    IN_FLOWER[rng.index(IN_FLOWER.len())]
                } else {
                    color
                };
                self.shrub(at, (wide_m, high_m), color, rng);
            }
            at += wide_m * 0.5;
        }
    }

    /// A place so far along the wall, out from it and above the ground, in metres.
    pub(crate) fn at(&self, along_m: f64, out_m: f64, up_m: f64) -> DVec3 {
        self.site.world(
            self.from.0 + self.along.0 * along_m + self.out.0 * out_m,
            self.from.1 + self.along.1 * along_m + self.out.1 * out_m,
            self.ground_m + self.climb * along_m + up_m,
        )
    }

    /// A way given along the wall, out from it and up, in the world.
    pub(crate) fn way(&self, (along, out, up): (f64, f64, f64)) -> DVec3 {
        self.at(along, out, up) - self.at(0.0, 0.0, 0.0)
    }

    pub(crate) fn vertex(
        &mut self,
        at: DVec3,
        normal: DVec3,
        color: [f32; 4],
        uv: [f32; 2],
    ) -> Option<u32> {
        let vertex = self.mesh.vertex(at, normal, color)?;
        self.mesh.uvs.resize(vertex as usize, SOLID_UV);
        self.mesh.uvs.push(uv);
        Some(vertex)
    }

    /// A clipped hedge from one place along the wall to another.
    fn hedge(&mut self, (from, to): (f64, f64), high_m: f64, color: [u8; 3], rng: &mut SeededRng) {
        let (near, far) = (FROM_WALL_M, FROM_WALL_M + THICK_M);
        let (dark, bright) = (
            linear(color, (LEAF_LIFT * FOOT_TONE) as f32),
            linear(color, LEAF_LIFT as f32),
        );
        let down = (high_m + SUNK_M) / BUSH_M;
        let face = |bed: &mut Self, corners: [DVec3; 4], tones: [[f32; 4]; 4], down: f64| {
            let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]);
            let uvs = [
                leaf_uv(0.0, down),
                leaf_uv(1.0, down),
                leaf_uv(1.0, 0.0),
                leaf_uv(0.0, 0.0),
            ];
            let mut ring = [None; 4];
            for (index, slot) in ring.iter_mut().enumerate() {
                *slot = bed.vertex(corners[index], normal, tones[index], uvs[index]);
            }
            let [a, b, c, d] = ring;
            bed.mesh.join([a, b, c]);
            bed.mesh.join([a, c, d]);
        };
        let upright = [dark, dark, bright, bright];
        let low = -SUNK_M;
        let count = ((to - from) / BUSH_M).round().max(1.0) as u32;
        let step = (to - from) / f64::from(count);
        for bush in 0..count {
            let (start, end) = (
                from + step * f64::from(bush),
                from + step * f64::from(bush + 1),
            );
            // Corners run counter-clockwise round the building, so its wall goes from left
            // to right for whoever looks at it.
            let front = [
                self.at(start, far, low),
                self.at(end, far, low),
                self.at(end, far, high_m),
                self.at(start, far, high_m),
            ];
            face(self, front, upright, down);
            let top = [
                self.at(start, far, high_m),
                self.at(end, far, high_m),
                self.at(end, near, high_m),
                self.at(start, near, high_m),
            ];
            face(self, top, [bright; 4], THICK_M / BUSH_M);
            // It was clipped a while ago.
            for tuft in 0..HEDGE_TUFTS {
                let half_m = rng.range(HEDGE_TUFT_M.0, HEDGE_TUFT_M.1);
                let along = rng.range(start, end);
                let is_on_top = tuft.is_multiple_of(2);
                let (place, faces) = if is_on_top {
                    let out = rng.range(near + half_m * 0.5, far);
                    ((along, out, high_m + TUFT_BEFORE_M), (0.0, 0.5, 1.0))
                } else {
                    let up = high_m * rng.range(0.35, 0.95);
                    ((along, far + TUFT_BEFORE_M, up), (0.0, 1.0, 0.35))
                };
                self.spray(place, faces, half_m, color, rng);
            }
        }
        for (at, [a, b]) in [(from, [near, far]), (to, [far, near])] {
            let end = [
                self.at(at, a, low),
                self.at(at, b, low),
                self.at(at, b, high_m),
                self.at(at, a, high_m),
            ];
            face(self, end, upright, down);
        }
    }

    /// A round shrub so far along the wall.
    fn shrub(
        &mut self,
        along_m: f64,
        (wide_m, high_m): (f64, f64),
        color: [u8; 3],
        rng: &mut SeededRng,
    ) {
        let out_m = FROM_WALL_M + wide_m * 0.5;
        self.shrub_at((along_m, out_m), (wide_m, high_m), color, rng);
    }

    /// The same, with its middle so far along the wall and out from it.
    pub(crate) fn shrub_at(
        &mut self,
        (along_m, out_m): (f64, f64),
        (wide_m, high_m): (f64, f64),
        color: [u8; 3],
        rng: &mut SeededRng,
    ) {
        let half = wide_m * 0.5;
        let turn = rng.range(0.0, TAU);
        let middle = self.at(along_m, out_m, 0.0);
        // Two rings and a top; what is under the ground is left out.
        let mut rings: Vec<Vec<Option<u32>>> = Vec::new();
        for (ring, tilt) in [-0.25, 0.4].into_iter().enumerate() {
            let (up, out) = (tilt * FRAC_PI_2).sin_cos();
            let tone = if ring == 0 { FOOT_TONE } else { 0.9 };
            let color = linear(color, (LEAF_LIFT * tone) as f32);
            let row = (0..SIDES)
                .map(|side| {
                    let angle = turn + TAU * (side as f64 + ring as f64 * 0.5) / SIDES as f64;
                    let (sin, cos) = angle.sin_cos();
                    let bump = 1.0 + rng.range(-LUMPY, LUMPY);
                    let up_m = if ring == 0 {
                        -SUNK_M
                    } else {
                        high_m * (0.45 + 0.4 * up)
                    };
                    let at = self.at(
                        along_m + cos * out * half * bump,
                        // Clockwise, for out is to the right of along.
                        out_m - sin * out * half * bump,
                        up_m,
                    );
                    let normal = at - middle;
                    self.vertex(
                        at,
                        normal,
                        color,
                        leaf_uv((side % 2) as f64, 1.0 - 0.6 * ring as f64),
                    )
                })
                .collect();
            rings.push(row);
        }
        let top = self.at(along_m, out_m, high_m);
        let bright = linear(color, (LEAF_LIFT * 1.15) as f32);
        let top = self.vertex(top, top - middle, bright, leaf_uv(0.5, 0.0));
        let [low, high] = &rings[..] else {
            return;
        };
        let pick = |ring: &[Option<u32>], side: usize| ring.get(side % SIDES).copied().flatten();
        for side in 0..SIDES {
            let (a, b) = (pick(low, side), pick(low, side + 1));
            let (c, d) = (pick(high, side + 1), pick(high, side));
            self.mesh.join([a, b, c]);
            self.mesh.join([a, c, d]);
            self.mesh.join([d, c, top]);
        }
        // Leaves that stand out of it, or its outline would be that of a cut stone.
        for tuft in 0..TUFTS {
            let share = (tuft as f64 + 0.5) / TUFTS as f64;
            // Each a third of the way round and a little from the last, and higher.
            let (sin, cos) = (turn + TAU * (tuft as f64 * 0.382 + rng.range(0.0, 0.08))).sin_cos();
            let (up, out) = ((0.1 + 0.8 * share) * FRAC_PI_2).sin_cos();
            let at = (
                along_m + cos * out * half * TUFTS_OUT,
                out_m - sin * out * half * TUFTS_OUT,
                high_m * (0.4 + 0.5 * up),
            );
            let faces = (cos * out, -sin * out, 0.3 + up);
            let half_m = wide_m * rng.range(TUFT.0, TUFT.1);
            self.spray(at, faces, half_m, color, rng);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::Flower;
    use crate::tile::tests::sample;
    use ow_math::Vec3;

    /// Streets of houses 10 m north of a street, each a little east of the last, so that they
    /// differ.
    fn plants() -> Vec<BuiltMesh> {
        (0..40)
            .map(|index| {
                let mut tile = sample();
                tile.places.clear();
                for building in &mut tile.buildings {
                    for corner in &mut building.footprint {
                        corner.longitude_deg += f64::from(index) * 1e-6;
                    }
                }
                hedges_mesh(&tile, 200.0)
            })
            .collect()
    }

    #[test]
    fn many_houses_have_a_hedge_or_shrubs_and_some_have_none() {
        let all = plants();
        let bare = all.iter().filter(|mesh| mesh.is_empty()).count();
        assert!((3..25).contains(&bare), "{bare} of 40 have none");
        assert_eq!(all, plants());
        for mesh in all.iter().filter(|mesh| !mesh.is_empty()) {
            assert!(mesh.triangle_count() < 600, "{}", mesh.triangle_count());
            assert_eq!(mesh.uvs.len(), mesh.positions.len());
            let at = |i: u32| Vec3::from_array(mesh.positions[i as usize]);
            for face in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = face.map(at);
                let normals = face.map(|i| Vec3::from_array(mesh.normals[i as usize]));
                let normal = normals[0] + normals[1] + normals[2];
                assert!((b - a).cross(c - a).dot(normal) > 0.0, "it faces inwards");
            }
        }
    }

    #[test]
    fn a_bed_follows_the_ground_the_tile_knows() {
        let mut tile = sample();
        let building = &mut tile.buildings[0];
        let first = building.footprint[0];
        let site = Site::at(first, f64::from(building.base_m));
        let corner = |building: &Building, index: usize| {
            let (east, north, _) =
                site.local(building.footprint[index], f64::from(building.base_m));
            (east, north)
        };
        let second = corner(building, 1);
        building.ground_m.clear();
        assert_eq!(ground_at(building, &site, second), LEVEL_GROUND_M);
        building.ground_m = (0..building.footprint.len())
            .map(|i| 1.0 + i as f32)
            .collect();
        assert_eq!(ground_at(building, &site, second), 2.0);
    }

    #[test]
    fn nothing_that_climbs_a_wall_goes_through_it() {
        let tile = sample();
        let building = &tile.buildings[0];
        for seed in 0..20 {
            let site = Site::at(building.footprint[0], f64::from(building.base_m));
            let mut mesh = BuiltMesh::new(&tile);
            let wall = (site.world(0.0, 0.0, 0.0) - mesh.center).as_vec3();
            let mut cut = Vec::new();
            let mut bed = Bed {
                blossoms: &mut cut,
                mesh: &mut mesh,
                site,
                from: (0.0, 0.0),
                along: (1.0, 0.0),
                out: (0.0, 1.0),
                ground_m: 0.0,
                climb: 0.0,
            };
            let away = bed.way((0.0, 1.0, 0.0));
            let mut rng = SeededRng::new(seed);
            bed.climber((2.0, 1.0, 4.0), (8.0, 5.0), 180.0, &mut rng);
            assert!(!mesh.is_empty());
            for at in &mesh.positions {
                let out_m = (Vec3::from_array(*at) - wall).as_dvec3().dot(away);
                assert!(out_m > 0.02, "{out_m} m from the wall");
            }
        }
    }

    #[test]
    fn a_shop_and_a_tile_far_off_have_none() {
        assert!(hedges_mesh(&sample(), 200.0).is_empty());
        let mut far = sample();
        far.places.clear();
        far.id.level = PAINT_FROM_LEVEL - 1;
        assert!(hedges_mesh(&far, 200.0).is_empty());
    }

    #[test]
    fn what_can_be_cut_is_in_flower_and_stands_before_its_house() {
        let mut tile = crate::tile::tests::sample();
        tile.places.clear();
        let house = tile.buildings[0].clone();
        let base = Site::at(house.footprint[0], f64::from(house.base_m)).world(0.0, 0.0, 0.0);
        let mut seen = std::collections::BTreeSet::new();
        // Houses a little apart each have a garden of their own.
        for step in 0..160 {
            let mut one = tile.clone();
            for corner in &mut one.buildings[0].footprint {
                corner.longitude_deg += f64::from(step) * 1e-7;
            }
            for blossom in blossoms(&one, 160.0, base, 60.0) {
                assert_eq!(blossom.building, 0);
                assert!((blossom.out.length() - 1.0).abs() < 1e-6);
                assert!(blossom.foot.distance(base) < 60.0);
                seen.insert(blossom.flower);
            }
            assert!(blossoms(&one, 160.0, base + DVec3::X * 900.0, 60.0).is_empty());
            // Nothing blooms in a bed whose season is over.
            let lilies = |day| {
                let all = blossoms(&one, day, base, 60.0);
                all.iter()
                    .filter(|it| it.flower == Flower::LilyOfTheNile)
                    .count()
            };
            assert_eq!(lilies(20.0), 0);
        }
        assert!(seen.len() >= 3, "{seen:?}");
    }
}
