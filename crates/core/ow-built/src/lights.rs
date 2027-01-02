//! Street lights.
//!
//! The map does not say where the street lights are, so they are put where
//! a street would have them: along both sides of a road in turn, standing
//! back from its edge with an arm out over it. Everybody who holds the
//! same tile works out the same lights, each with the same number.

use crate::changes::TakenKind;
use crate::mesh::{BuiltMesh, ROAD_LIFT_M, Site, linear, ring};
use crate::paint::{Footing, Plan, is_street_on_foot, square, squares};
use crate::street_room::StreetRoom;
use crate::sun_roof::is_sun_roof;
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use crate::verge::verge_beside_m;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot, shorter_2d};
use std::collections::BTreeMap;

/// The coarsest tile level whose tiles have street lights. Coarser tiles
/// have their roads drawn with less detail, and lights beside them would
/// stand elsewhere.
pub const STREET_LIGHTS_FROM_LEVEL: u8 = 15;
/// How far past the edge of the road a post stands, in metres.
const BESIDE_ROAD_M: f64 = 1.5;
/// The nearest a post stands to the edge of another road, in metres.
const CLEAR_OF_ROADS_M: f64 = 0.4;
/// The nearest a post stands to a tree's trunk, in metres.
const CLEAR_OF_TREES_M: f64 = 1.2;
/// How far the arm reaches out over the road, in metres.
const ARM_M: f64 = 1.8;
/// The radius of a post at its foot, in metres.
pub const POST_RADIUS_M: f64 = 0.09;
/// The length, width and thickness of a lamp, in metres.
const LAMP_M: (f64, f64, f64) = (0.7, 0.3, 0.12);
/// How much larger than the lamp its lit cover is drawn, so that it hides
/// the dark one.
const COVER_SCALE: f64 = 1.06;
/// The radius of the lit ground under a lamp, as a share of its height.
const POOL_SHARE: f64 = 2.3;
/// How far above the road's surface the lit ground is drawn, in metres.
const POOL_LIFT_M: f64 = ROAD_LIFT_M + 0.05;
/// How far into the ground a post is drawn, in metres, so that none floats
/// where the ground falls away beside the road.
const POST_SUNK_M: f64 = 0.6;
/// How opaque the middle of the lit ground is, 0 to 1. Its edge is clear.
const POOL_OPACITY: f32 = 0.16;
/// The number of sides of a post and of a pool of light.
const POST_SIDES: usize = 4;
const POOL_SIDES: usize = 12;
/// The rings of a pool, from its middle out: how far out each is, as a share of its radius, and
/// how strong the light still is there, as a share of that in the middle.
const POOL_RINGS: [(f64, f32); 4] = [(0.2, 0.8), (0.42, 0.38), (0.68, 0.12), (1.0, 0.0)];
/// The share of street lights with a post that cars can be charged at. Several
/// hundred in Los Angeles have one.
const CHARGES_SHARE: f64 = 0.2;
/// Mixed into a tile's number for its charging posts.
const CHARGER_SALT: u64 = 0x766f_6c74;
/// How high up its post the box to charge from is, and its depth, width and
/// height, in metres.
const CHARGER_UP_M: f64 = 1.25;
const CHARGER_M: (f64, f64, f64) = (0.16, 0.28, 0.5);
/// The depth, width and height of the light on it, in metres.
const CHARGER_LIGHT_M: (f64, f64, f64) = (0.02, 0.2, 0.07);
/// The box and its light, as sRGB.
const CHARGER_COLOR: [u8; 3] = [226, 230, 232];
const CHARGER_LIGHT_COLOR: [u8; 3] = [40, 200, 110];
/// The height of the stub a felled post leaves, in metres.
const STUB_M: f64 = 0.12;
/// Painted metal, as sRGB.
const POST_COLOR: [u8; 3] = [92, 98, 100];
/// The glass of a lamp that is off, as sRGB.
const GLASS_COLOR: [u8; 3] = [186, 190, 188];
/// The farthest from a post that anything is looked at to make sure it
/// stands clear, in metres: more than the half-width of the widest road.
const LOOK_WITHIN_M: f64 = 30.0;
/// The most room anything that stands along a street may ask for, in metres.
const MOST_ROOM_M: f64 = 8.0;

/// How far apart the lights of a street for people on foot are, and how high the lamps, in
/// metres.
pub(crate) const ON_FOOT_LIGHTS_M: (f64, f64) = (20.0, 4.6);
/// How far from the middle of such a street its posts stand, in metres: behind the stalls
/// of a market and before the trees.
pub(crate) const ON_FOOT_OUT_M: f64 = 5.4;

/// How a kind of road is lit: how far apart the lights are and how high
/// the lamps, in metres. `None` for a road with no lights.
fn lighting(kind: RoadKind) -> Option<(f64, f64)> {
    match kind {
        RoadKind::Major => Some((42.0, 9.0)),
        RoadKind::Minor => Some((46.0, 8.0)),
        RoadKind::Residential => Some((55.0, 6.5)),
        RoadKind::Motorway
        | RoadKind::Service
        | RoadKind::Path
        | RoadKind::Rail
        | RoadKind::Runway => None,
    }
}

/// One street light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StreetLight {
    /// Its number in its tile. Numbers go up along the list, but some are
    /// left out where a light would have stood in the way.
    pub number: u32,
    /// Where the post stands.
    pub point: GeoPoint,
    /// The height of the ground at its foot, in metres above the ellipsoid.
    pub base_m: f32,
    /// How high above the ground the lamp is, in metres.
    pub height_m: f32,
    /// The compass direction the arm points, out over the road, in radians
    /// clockwise from north.
    pub heading_rad: f64,
    /// How steeply the road climbs toward the right of the arm, in metres
    /// up for each metre along.
    pub climb: f64,
    /// How steeply the road rises the way the light faces, in metres up for each metre along.
    pub rises: f64,
    /// How much higher the middle of the road is than it would be without a crown, in metres.
    pub crown_m: f64,
    /// Whether cars can be charged at its post.
    pub charges: bool,
}

/// Whether cars can be charged at the post of a tile's street light with a
/// number: the same wherever it is asked.
fn has_charger(tile: &BuiltTile, number: u32) -> bool {
    let id = tile.id;
    let seed = (u64::from(id.level) << 56) ^ (u64::from(id.x) << 28) ^ u64::from(id.y);
    let mut rng = SeededRng::new(seed ^ CHARGER_SALT).fork(u64::from(number));
    rng.next_f64() < CHARGES_SHARE
}

impl StreetLight {
    fn site(&self) -> Site {
        Site::at(self.point, f64::from(self.base_m))
    }

    /// Where the lamp is, in Earth-centred metres.
    pub fn lamp(&self) -> DVec3 {
        let (east, north) = self.over_road(ARM_M);
        self.site().world(east, north, f64::from(self.height_m))
    }

    /// The top of the end of the arm, in Earth-centred metres: a bird has room to stand there.
    pub fn top(&self) -> DVec3 {
        let (east, north) = self.over_road(ARM_M - POST_RADIUS_M);
        let up_m = f64::from(self.height_m) + POST_RADIUS_M * 0.5;
        self.site().world(east, north, up_m)
    }

    /// Where the lamp is from the foot of the post, in metres east and north.
    pub fn lamp_from_foot(&self) -> (f64, f64) {
        self.over_road(ARM_M)
    }

    /// The place `out_m` metres along the arm, as metres east and north of
    /// the post.
    fn over_road(&self, out_m: f64) -> (f64, f64) {
        (
            self.heading_rad.sin() * out_m,
            self.heading_rad.cos() * out_m,
        )
    }
}

/// Whether a point is less than `reach_m` from a stretch of line, all in
/// metres. It is quickest for the points far from it, which are most of them.
pub(crate) fn within_of_stretch(
    at: (f64, f64),
    a: (f64, f64),
    b: (f64, f64),
    reach_m: f64,
) -> bool {
    let (east_m, north_m) = to_stretch_m(at, a, b);
    east_m.abs() < reach_m && north_m.abs() < reach_m && shorter_2d(east_m, north_m, reach_m)
}

/// The way from a point to the nearest place on a stretch of line, in metres
/// east and north.
pub(crate) fn to_stretch_m(at: (f64, f64), a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let along = (b.0 - a.0, b.1 - a.1);
    let square = along.0 * along.0 + along.1 * along.1;
    let share = if square > 0.0 {
        (((at.0 - a.0) * along.0 + (at.1 - a.1) * along.1) / square).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (a.0 + along.0 * share - at.0, a.1 + along.1 * share - at.1)
}

/// Whether something may stand at a place: clear of every road, tree and
/// building. They are found by the squares of the plan they may matter in.
pub(crate) struct Clear {
    squares: BTreeMap<(i64, i64), Near>,
    buildings: Vec<Footing>,
}

/// What may matter to a place in one square of the plan.
#[derive(Default)]
struct Near {
    /// Stretches of road: the road's number in the tile, the two ends in
    /// metres east and north, and half its width in metres.
    roads: Vec<(usize, Plan, Plan, f64)>,
    trees: Vec<Plan>,
    /// The numbers of buildings.
    buildings: Vec<usize>,
}

impl Clear {
    /// What a tile leaves clear, in the plan of the frame at its middle.
    pub(crate) fn of(tile: &BuiltTile) -> Self {
        let frame = LocalFrame::at(tile.id.bounds().center());
        Self::new(tile, &|point: GeoPoint| {
            let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            (at.x, -at.z)
        })
    }

    pub(crate) fn new(tile: &BuiltTile, local: &dyn Fn(GeoPoint) -> Plan) -> Self {
        let mut near: BTreeMap<(i64, i64), Near> = BTreeMap::new();
        for (number, road) in tile.roads.iter().enumerate() {
            if road.kind == RoadKind::Path {
                continue;
            }
            let half_m = f64::from(road.width_m) * 0.5;
            let line: Vec<Plan> = road.points.iter().map(|p| local(p.point)).collect();
            for pair in line.windows(2) {
                let [a, b] = pair else { continue };
                for square in squares(pair, half_m + MOST_ROOM_M) {
                    let here = near.entry(square).or_default();
                    here.roads.push((number, *a, *b, half_m));
                }
            }
        }
        for tree in &tile.trees {
            let at = local(tree.point);
            for square in squares(&[at], MOST_ROOM_M) {
                near.entry(square).or_default().trees.push(at);
            }
        }
        let mut buildings = Vec::with_capacity(tile.buildings.len());
        for building in &tile.buildings {
            let corners: Vec<Plan> = building.footprint.iter().map(|p| local(*p)).collect();
            // Cars stand under a roof of panels as they do beside it.
            if corners.is_empty() || is_sun_roof(building) {
                continue;
            }
            for square in squares(&corners, 0.0) {
                near.entry(square)
                    .or_default()
                    .buildings
                    .push(buildings.len());
            }
            buildings.push(Footing::new(corners));
        }
        Self {
            squares: near,
            buildings,
        }
    }

    fn at(&self, at: (f64, f64)) -> bool {
        self.with_room(at, None, CLEAR_OF_ROADS_M, CLEAR_OF_TREES_M)
    }

    /// Whether a place is outdoors, at least `roads_m` metres from the edge
    /// of every road, and `trees_m` metres from every tree. The road with
    /// the number `beside` in the tile is left out of account. Neither room is
    /// to be more than [`MOST_ROOM_M`]: nothing further off is known of here.
    pub(crate) fn with_room(
        &self,
        at: (f64, f64),
        beside: Option<usize>,
        roads_m: f64,
        trees_m: f64,
    ) -> bool {
        let Some(near) = self.squares.get(&square(at)) else {
            return true;
        };
        let far = |point: &Plan| {
            (point.0 - at.0).abs() > LOOK_WITHIN_M || (point.1 - at.1).abs() > LOOK_WITHIN_M
        };
        let in_tree = || {
            near.trees
                .iter()
                .any(|tree| !far(tree) && shorter_2d(tree.0 - at.0, tree.1 - at.1, trees_m))
        };
        let indoors = || {
            near.buildings
                .iter()
                .filter_map(|number| self.buildings.get(*number))
                .any(|building| building.holds(at))
        };
        self.is_off_roads(at, beside, roads_m) && !in_tree() && !indoors()
    }

    /// Whether a place is outdoors and `trees_m` metres from every tree, be it on a road or not.
    pub(crate) fn is_clear_of_trees_and_houses(&self, at: (f64, f64), trees_m: f64) -> bool {
        self.squares.get(&square(at)).is_none_or(|near| {
            let mut trees = near.trees.iter();
            let mut houses = near.buildings.iter();
            !trees.any(|tree| shorter_2d(tree.0 - at.0, tree.1 - at.1, trees_m))
                && !houses
                    .any(|number| (self.buildings.get(*number)).is_some_and(|it| it.holds(at)))
        })
    }

    /// Whether a place is further than `roads_m` metres from the edge of every road but
    /// `beside`, as [`Clear::with_room`] has it.
    pub(crate) fn is_off_roads(&self, at: (f64, f64), beside: Option<usize>, roads_m: f64) -> bool {
        let Some(near) = self.squares.get(&square(at)) else {
            return true;
        };
        !near.roads.iter().any(|(number, a, b, half_m)| {
            let passes = |one: f64, other: f64, at: f64| {
                one.min(other) - LOOK_WITHIN_M < at && at < one.max(other) + LOOK_WITHIN_M
            };
            Some(*number) != beside
                && passes(a.0, b.0, at.0)
                && passes(a.1, b.1, at.1)
                && within_of_stretch(at, *a, *b, half_m + roads_m)
        })
    }
}

/// The street lights of a tile.
pub fn street_lights(tile: &BuiltTile) -> Vec<StreetLight> {
    street_lights_in(tile, &StreetRoom::default())
}

/// The [`street_lights`] of a tile, with what is known of its streets.
pub fn street_lights_in(tile: &BuiltTile, room: &StreetRoom) -> Vec<StreetLight> {
    let mut lights = room.lights(tile).to_vec();
    if !tile.changed.by.is_empty() && tile.id.level >= STREET_LIGHTS_FROM_LEVEL {
        lights.retain(|light| !tile.changed.has_taken(TakenKind::Light, light.point));
        lights.extend(tile.changed.lights());
    }
    lights
}

/// Finds what [`StreetRoom::lights`] tells of.
pub(crate) fn find_lights(tile: &BuiltTile, room: &StreetRoom) -> Vec<StreetLight> {
    if tile.id.level < STREET_LIGHTS_FROM_LEVEL {
        return Vec::new();
    }
    // The tile's own middle at sea level is flat enough for what is a
    // kilometre across: heights are taken from the roads.
    let frame = LocalFrame::at(tile.id.bounds().center());
    let local = |point: GeoPoint| {
        let at = frame.to_local(
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef(),
        );
        (at.x, -at.z)
    };
    let clear = room.clear(tile);
    let mut lights = Vec::new();
    let mut number = 0;
    // Those in streets for people on foot come last, so that the rest keep the numbers they
    // had without.
    let (on_foot, others): (Vec<&Road>, Vec<&Road>) =
        tile.roads.iter().partition(|road| is_street_on_foot(road));
    for road in others.into_iter().chain(on_foot) {
        let is_on_foot = is_street_on_foot(road);
        let lit = if is_on_foot {
            Some(ON_FOOT_LIGHTS_M)
        } else {
            lighting(road.kind)
        };
        let Some((every_m, height_m)) = lit else {
            continue;
        };
        let out_m = if is_on_foot {
            ON_FOOT_OUT_M
        } else {
            let beside_m = verge_beside_m(road.kind)
                .map_or(BESIDE_ROAD_M, |(from_m, to_m)| (from_m + to_m) * 0.5);
            f64::from(road.width_m) * 0.5 + beside_m
        };
        // Half a space in from the road's start, then one to each space.
        let mut to_next_m = every_m * 0.5;
        let mut left = false;
        for (stretch, pair) in road.points.windows(2).enumerate() {
            let [from, to] = pair else { continue };
            let (a, b) = (local(from.point), local(to.point));
            let length_m = hypot(b.0 - a.0, b.1 - a.1);
            if length_m <= 0.0 {
                continue;
            }
            let way = ((b.0 - a.0) / length_m, (b.1 - a.1) / length_m);
            while to_next_m <= length_m {
                let share = to_next_m / length_m;
                // To the right of the way the road runs, or to its left.
                let aside = if left {
                    (-way.1, way.0)
                } else {
                    (way.1, -way.0)
                };
                let at = (
                    a.0 + way.0 * to_next_m + aside.0 * out_m,
                    a.1 + way.1 * to_next_m + aside.1 * out_m,
                );
                let left_m = if left { out_m } else { -out_m };
                // To the left of a roundabout is its middle.
                if clear.at(at) && !(left && road.round.is_some()) {
                    let foot = Geodetic::from_ecef(frame.to_world(DVec3::new(at.0, 0.0, -at.1)));
                    lights.push(StreetLight {
                        number,
                        point: GeoPoint::new(
                            foot.longitude_rad.to_degrees(),
                            foot.latitude_rad.to_degrees(),
                        ),
                        base_m: road.surface_m(stretch, share, left_m) as f32,
                        height_m: height_m as f32,
                        heading_rad: (-aside.0).atan2(-aside.1),
                        climb: f64::from(to.height_m - from.height_m) / length_m
                            * if left { -1.0 } else { 1.0 },
                        rises: (road.surface_m(stretch, share, 0.0)
                            - road.surface_m(stretch, share, left_m))
                            / out_m,
                        crown_m: road.crown_m(stretch, share, 0.0),
                        charges: !is_on_foot && has_charger(tile, number),
                    });
                }
                number += 1;
                left = !left;
                to_next_m += every_m;
            }
            to_next_m -= length_m;
        }
    }
    lights
}

/// The meshes of a tile's street lights.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetLightMeshes {
    /// The posts, their arms and their lamps, dark.
    pub posts: BuiltMesh,
    /// The lamps lit, drawn over the dark ones.
    pub lamps: BuiltMesh,
    /// The ground each lamp lights, as discs that fade to nothing at the
    /// edge: the opacity is in the colour.
    pub pools: BuiltMesh,
}

/// A box along the way `heading_rad` points: its middle `out_m` metres
/// that way and `up_m` metres up, with its length, width and thickness, all
/// in metres. Its faces share their corners: there are hundreds of these
/// in a tile and each is a few pixels across.
fn add_box(
    mesh: &mut BuiltMesh,
    site: &Site,
    (heading_rad, out_m, up_m): (f64, f64, f64),
    (length, width, thick): (f64, f64, f64),
    color: [f32; 4],
) {
    let (sin, cos) = heading_rad.sin_cos();
    let at = |out: f64, side: f64, up: f64| {
        site.world(sin * out + cos * side, cos * out - sin * side, up)
    };
    let middle = at(out_m, 0.0, up_m);
    // Corner by corner: near then far, left then right, bottom then top.
    let corners: [Option<u32>; 8] = std::array::from_fn(|corner| {
        let way = |bit: usize| if corner & bit == 0 { -1.0 } else { 1.0 };
        let (along, across, up) = (way(4), way(2), way(1));
        let facing = at(out_m + along, across, up_m + up) - middle;
        mesh.vertex(
            at(
                out_m + along * length * 0.5,
                across * width * 0.5,
                up_m + up * thick * 0.5,
            ),
            facing,
            color,
        )
    });
    let faces = [
        [1, 3, 7, 5],
        [0, 4, 6, 2],
        [4, 5, 7, 6],
        [0, 2, 3, 1],
        [2, 6, 7, 3],
        [0, 1, 5, 4],
    ];
    for [a, b, c, d] in faces {
        let pick = |corner: usize| corners.get(corner).copied().flatten();
        mesh.join([pick(a), pick(b), pick(c)]);
        mesh.join([pick(a), pick(c), pick(d)]);
    }
}

/// A post of the given height, or the stub of one.
fn add_post(mesh: &mut BuiltMesh, site: &Site, turn: f64, height_m: f64, color: [f32; 4]) {
    let foot: [Option<u32>; POST_SIDES] =
        ring(mesh, site, (-POST_SUNK_M, POST_RADIUS_M, turn, 0.0), color);
    let top: [Option<u32>; POST_SIDES] = ring(
        mesh,
        site,
        (height_m, POST_RADIUS_M * 0.7, turn, 0.0),
        color,
    );
    let pick = |ring: &[Option<u32>; POST_SIDES], i: usize| ring.get(i).copied().flatten();
    for index in 0..POST_SIDES {
        let next = (index + 1) % POST_SIDES;
        mesh.join([pick(&foot, index), pick(&foot, next), pick(&top, next)]);
        mesh.join([pick(&foot, index), pick(&top, next), pick(&top, index)]);
    }
    mesh.join([pick(&top, 0), pick(&top, 1), pick(&top, 2)]);
    mesh.join([pick(&top, 0), pick(&top, 2), pick(&top, 3)]);
}

/// The meshes of a tile's street `lights`. `stands` says whether the light
/// with a number is still up; one that is down leaves a stub. `shines` says
/// whether the lamp of one that is up is whole.
pub fn street_lights_meshes(
    tile: &BuiltTile,
    lights: &[StreetLight],
    stands: &dyn Fn(u32) -> bool,
    shines: &dyn Fn(u32) -> bool,
) -> StreetLightMeshes {
    let mut meshes = StreetLightMeshes {
        posts: BuiltMesh::new(tile),
        lamps: BuiltMesh::new(tile),
        pools: BuiltMesh::new(tile),
    };
    let (paint, glass) = (linear(POST_COLOR, 1.0), linear(GLASS_COLOR, 1.0));
    let white = [1.0, 1.0, 1.0, 1.0];
    for light in lights {
        let site = light.site();
        let height_m = f64::from(light.height_m);
        if !stands(light.number) {
            add_post(&mut meshes.posts, &site, light.heading_rad, STUB_M, paint);
            continue;
        }
        add_post(&mut meshes.posts, &site, light.heading_rad, height_m, paint);
        let thick = POST_RADIUS_M;
        add_box(
            &mut meshes.posts,
            &site,
            (light.heading_rad, ARM_M * 0.5, height_m),
            (ARM_M, thick, thick),
            paint,
        );
        if light.charges {
            let out_m = POST_RADIUS_M + CHARGER_M.0 * 0.5;
            let on_post = (light.heading_rad, out_m, CHARGER_UP_M);
            let color = linear(CHARGER_COLOR, 1.0);
            add_box(&mut meshes.posts, &site, on_post, CHARGER_M, color);
            let front = (
                light.heading_rad,
                out_m + CHARGER_M.0 * 0.5,
                CHARGER_UP_M + CHARGER_M.2 * 0.3,
            );
            let color = linear(CHARGER_LIGHT_COLOR, 1.0);
            add_box(&mut meshes.posts, &site, front, CHARGER_LIGHT_M, color);
        }
        if !shines(light.number) {
            continue;
        }
        let hangs = (light.heading_rad, ARM_M, height_m - thick);
        add_box(&mut meshes.posts, &site, hangs, LAMP_M, glass);
        let (length, width, thickness) = LAMP_M;
        add_box(
            &mut meshes.lamps,
            &site,
            hangs,
            (
                length * COVER_SCALE,
                width * COVER_SCALE,
                thickness * COVER_SCALE,
            ),
            white,
        );
        add_pool(&mut meshes.pools, light, &site);
    }
    meshes
}

/// The lit ground under a lamp: a disc, bright in the middle and clear at
/// its edge.
fn add_pool(mesh: &mut BuiltMesh, light: &StreetLight, site: &Site) {
    let (east, north) = light.over_road(ARM_M);
    let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
    let radius_m = f64::from(light.height_m) * POOL_SHARE;
    // To the right of the arm the road climbs.
    let (sin, cos) = light.heading_rad.sin_cos();
    let climb = |east: f64, north: f64| {
        let (right_m, ahead_m) = (east * cos - north * sin, east * sin + north * cos);
        POOL_LIFT_M + light.crown_m + right_m * light.climb + ahead_m * light.rises
    };
    let shade = |opacity: f32| [1.0, 1.0, 1.0, opacity];
    let middle = mesh.vertex(
        site.world(east, north, climb(east, north)),
        up,
        shade(POOL_OPACITY),
    );
    let mut ring_at = |share: f64, opacity: f32| -> [Option<u32>; POOL_SIDES] {
        std::array::from_fn(|index| {
            let angle = std::f64::consts::TAU * index as f64 / POOL_SIDES as f64;
            let (east, north) = (
                east + angle.cos() * radius_m * share,
                north + angle.sin() * radius_m * share,
            );
            mesh.vertex(
                site.world(east, north, climb(east, north)),
                up,
                shade(opacity),
            )
        })
    };
    let rings = POOL_RINGS.map(|(share, left)| ring_at(share, POOL_OPACITY * left));
    let pick = |ring: &[Option<u32>; POOL_SIDES], i: usize| ring.get(i).copied().flatten();
    for index in 0..POOL_SIDES {
        let next = (index + 1) % POOL_SIDES;
        if let Some(near) = rings.first() {
            mesh.join([middle, pick(near, index), pick(near, next)]);
        }
        for (near, edge) in rings.iter().zip(rings.iter().skip(1)) {
            mesh.join([pick(near, index), pick(edge, index), pick(edge, next)]);
            mesh.join([pick(near, index), pick(edge, next), pick(near, next)]);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::tile::tests::sample;
    use crate::{Road, RoadPoint, Tree, TreeSpecies};
    use ow_math::Vec3;

    /// A straight street 300 m long running east, with nothing beside it.
    pub(crate) fn street() -> BuiltTile {
        let mut tile = sample();
        let at = |east_m: f64| RoadPoint {
            point: GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086),
            height_m: 12.0 + east_m as f32 * 0.01,
        };
        tile.areas.clear();
        tile.buildings.clear();
        tile.places.clear();
        tile.trees.clear();
        tile.roads = vec![Road {
            points: vec![at(0.0), at(100.0), at(300.0)],
            width_m: 9.0,
            kind: RoadKind::Residential,
            ..Road::default()
        }];
        tile
    }

    #[test]
    fn lamps_and_parked_cars_stand_on_a_street_that_leans() {
        let mut tile = street();
        let level = street_lights(&tile);
        tile.roads[0].leans = vec![0.05; tile.roads[0].points.len()];
        let leaning = street_lights(&tile);
        assert_eq!(level.len(), leaning.len());
        for (index, (before, now)) in level.iter().zip(&leaning).enumerate() {
            // The first is on the right, which is the lower side.
            let side = if index % 2 == 0 { -1.0 } else { 1.0 };
            let higher_m = f64::from(now.base_m - before.base_m) * side;
            assert!((0.2..0.5).contains(&higher_m), "{index}: {higher_m}");
            assert!((now.rises + 0.05 * side).abs() < 1e-3, "{now:?}");
        }
        let parked = crate::parking_places(&tile, &crate::ParkingRoom::new(&tile), |_| true);
        let mut sides = parked.iter().map(|place| place.base_m);
        let first = sides.next().unwrap();
        assert!(sides.any(|other| (other - first).abs() > 0.2));
    }

    #[test]
    fn a_street_has_lights_on_both_sides_in_turn() {
        let tile = street();
        let lights = street_lights(&tile);
        assert_eq!(lights.len(), 5);
        for (index, light) in lights.iter().enumerate() {
            assert_eq!(light.number, index as u32);
            let north_m = (light.point.latitude_deg - 34.0086) * 110_900.0;
            let side = if index % 2 == 0 { -1.0 } else { 1.0 };
            // In the middle of the planted strip, past the parked cars.
            assert!((north_m - side * 7.41).abs() < 0.1, "{light:?}");
            // The arm reaches back over the road.
            assert!(light.heading_rad.cos() * side < -0.99, "{light:?}");
        }
        // The road climbs a centimetre a metre to the east: to the right of
        // an arm that points north and to the left of one that points south.
        assert!((lights[0].climb - 0.01).abs() < 1e-3, "{:?}", lights[0]);
        assert!((lights[1].climb + 0.01).abs() < 1e-3, "{:?}", lights[1]);
        assert!((lights[1].base_m - 12.825).abs() < 0.02, "{:?}", lights[1]);
        // A tile drawn with less detail has none.
        let mut coarse = tile.clone();
        coarse.id = coarse.id.parent().unwrap();
        assert!(street_lights(&coarse).is_empty());
    }

    #[test]
    fn a_street_on_foot_has_low_lights_near_one_another_and_a_path_has_none() {
        let mut tile = street();
        tile.roads[0].kind = RoadKind::Path;
        tile.roads[0].width_m = 2.0;
        assert!(street_lights(&tile).is_empty());
        tile.roads[0].width_m = 3.3;
        let lights = street_lights(&tile);
        assert_eq!(lights.len(), 15);
        for light in &lights {
            let north_m = (light.point.latitude_deg - 34.0086) * 110_900.0;
            assert!((north_m.abs() - 5.4).abs() < 0.1, "{light:?}");
            assert!(light.height_m < 5.0 && !light.charges, "{light:?}");
        }
    }

    #[test]
    fn a_light_that_would_be_in_the_way_is_left_out_and_the_rest_keep_their_numbers() {
        let mut tile = street();
        let whole = street_lights(&tile);
        tile.trees.push(Tree {
            point: whole[1].point,
            base_m: 12.0,
            height_m: 8.0,
            crown_radius_m: 2.0,
            species: TreeSpecies::Palm,
        });
        // A road across where the fourth would stand.
        let across = whole[3].point;
        tile.roads.push(Road {
            points: [-60.0, 60.0]
                .map(|north_m: f64| RoadPoint {
                    point: GeoPoint::new(
                        across.longitude_deg,
                        across.latitude_deg + north_m / 110_900.0,
                    ),
                    height_m: 12.0,
                })
                .to_vec(),
            width_m: 6.0,
            kind: RoadKind::Service,
            ..Road::default()
        });
        let numbers: Vec<u32> = street_lights(&tile).iter().map(|l| l.number).collect();
        assert_eq!(numbers, [0, 2, 4]);
    }

    #[test]
    fn a_felled_light_leaves_a_stub_and_no_lamp() {
        let tile = street();
        let lights = street_lights(&tile);
        let whole = street_lights_meshes(&tile, &lights, &|_| true, &|_| true);
        let down = street_lights_meshes(&tile, &lights, &|number| number != 2, &|_| true);
        let dark = street_lights_meshes(&tile, &lights, &|_| true, &|number| number != 2);
        assert!(dark.lamps.positions.len() < whole.lamps.positions.len());
        assert_eq!(dark.lamps.positions.len(), down.lamps.positions.len());
        assert!(dark.posts.positions.len() > down.posts.positions.len());
        assert!(down.posts.triangle_count() < whole.posts.triangle_count());
        assert_eq!(down.lamps.triangle_count(), 4 * 12);
        assert_eq!(whole.lamps.triangle_count(), 5 * 12);
        assert_eq!(
            whole.pools.triangle_count(),
            5 * POOL_SIDES * (POOL_RINGS.len() * 2 - 1)
        );
        for mesh in [&whole.posts, &whole.lamps, &whole.pools] {
            assert_eq!(mesh.positions.len(), mesh.colors.len());
            assert!(
                mesh.indices
                    .iter()
                    .all(|i| (*i as usize) < mesh.positions.len())
            );
        }
        // Every face looks the way its corners' normals do.
        for mesh in [&whole.posts, &whole.lamps, &whole.pools] {
            for triangle in mesh.indices.chunks(3) {
                let corner = |i: usize| Vec3::from_array(mesh.positions[triangle[i] as usize]);
                let face = (corner(1) - corner(0)).cross(corner(2) - corner(0));
                let normal = Vec3::from_array(mesh.normals[triangle[0] as usize]);
                // The cap of a post shares the level normals of its side.
                assert!(face.dot(normal) > -1e-5, "a face looks inwards");
            }
        }
        // The lamp hangs over the road, at the height it should.
        let lamp = Geodetic::from_ecef(lights[0].lamp());
        assert!((lamp.height_m - f64::from(lights[0].base_m) - 6.5).abs() < 0.01);
    }
}
