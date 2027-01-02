//! What stands out from the walls of blocks: the cornice round a flat roof,
//! the band over the ground floor, and balconies.
//!
//! The map knows of none of these, so they are ours, as the windows are. The
//! cornice and the band only show; balconies can be stood on.

use crate::Awning;
use crate::court::rings_of;
use crate::covering::{Covering, Eaves, Skin};
use crate::entrance::add_block;
use crate::facade::{Front, WallWindows, is_house};
use crate::hall::Hall;
use crate::mesh::{
    BuiltMesh, OPEN_DOOR, Site, breaches_of, linear, local_corners, tone_of, variation,
};
use crate::mural::{Murals, mural_on};
use crate::paint::{PAINT_FROM_LEVEL, Plan};
use crate::shopfront::AWNING_M;
use crate::style::Style;
use crate::tile::{
    Building, BuiltTile, GeoPoint, METRES_PER_DEGREE, Place, Road, RoadKind, RoadPoint, Roof,
};
use ow_math::hypot;
use ow_math::polygon::{holds_origin, signed_area_m2};

/// How far a trim stands out from the wall and how high it is, in metres.
type Profile = (f64, f64);

/// The cornices of fronts of brick, of stucco and of glass.
const BRICK_CORNICE_M: Profile = (0.32, 0.5);
const STUCCO_CORNICE_M: Profile = (0.14, 0.3);
const GLASS_CORNICE_M: Profile = (0.08, 0.35);
/// Those of hand-laid stucco, whose top is tiles of clay, of wide fronts, whose top is a thin
/// slab, and of fronts of the thirties.
const CLAY_CORNICE_M: Profile = (0.28, 0.1);
const SLAB_CORNICE_M: Profile = (0.55, 0.2);
const DECO_CORNICE_M: Profile = (0.16, 0.45);
/// How high the tiles rise from the edge to the roof side of such a wall, in metres, and the
/// colour of them, as sRGB.
const CLAY_RISE_M: f64 = 0.34;
const CLAY: [u8; 3] = [184, 104, 76];
/// How high the slab over a wide front is above the roof, in metres.
const SLAB_OVER_M: f64 = 0.06;
/// The ribs of a front of the thirties that go up past its top: how wide each is and how far it
/// stands out, how high it goes over the roof, and how much higher and wider the middle one of
/// a wall is, in metres. There is one every so many bays.
const RIB_M: (f64, f64, f64) = (0.42, 0.24, 0.85);
const TALL_RIB_M: (f64, f64) = (0.9, 0.24);
const RIBS_EVERY: usize = 3;
/// The shortest wall with ribs, in metres.
const RIBBED_WALL_M: f64 = 10.0;
/// How high the lip of a cornice is above the roof and how thick, in metres.
const LIP_M: (f64, f64) = (0.3, 0.2);
/// How much the lips of two buildings side by side may differ, in metres, so
/// that where one lies over the other they are not in one plane.
const LIP_DRAW_M: f64 = 0.08;
/// The band over the ground floor.
const BAND_M: Profile = (0.09, 0.22);
/// A band is on buildings from this many storeys.
const BAND_FROM_STOREYS: f64 = 2.0;
/// Stone and metal, as sRGB.
const STONE: [u8; 3] = [206, 196, 178];
const METAL: [u8; 3] = [74, 78, 82];
/// How much brighter than its wall the trim of stucco is.
const STUCCO_LIFT: f32 = 1.12;
/// The sharpest corner a trim is mitred round, as one and the cosine between
/// the ways its walls look.
const SHARPEST: f64 = 0.35;

/// The share of blocks of stucco that have balconies.
const WITH_BALCONIES: f64 = 0.5;
/// The heights a block with balconies has, in metres, and its most ground, in
/// square metres.
const BLOCK_M: (f64, f64) = (6.0, 45.0);
const BLOCK_MOST_M2: f64 = 2_500.0;
/// The shortest wall with balconies, in metres.
const BALCONY_WALL_M: f64 = 8.0;
/// How wide a balcony is at the most, in metres and as a share of its bay, and
/// how far it stands out, in metres.
const BALCONY_WIDE_M: f64 = 2.9;
const BALCONY_WIDE_SHARE: f64 = 0.88;
const BALCONY_OUT_M: f64 = 1.3;
/// How thick its floor is and how high its rail is above that, in metres.
const BALCONY_FLOOR_M: f64 = 0.16;
const BALCONY_RAIL_M: f64 = 1.0;
/// How much room is before a wall with balconies, in metres.
const BALCONY_CLEAR_M: f64 = 2.5;
/// Buildings whose first corner is further than this are not in the way, in
/// metres.
const NEIGHBOUR_M: f64 = 90.0;
/// How near a street comes to a block of flats, in metres. A block with none
/// about, such as one in the sea, is no place where anybody lives.
const STREET_WITHIN_M: f64 = 60.0;
/// What rails are made of when they are not of the wall's own stucco, as
/// sRGB.
const RAILS: [[u8; 3]; 2] = [[226, 222, 212], METAL];

/// The way a wall looks, one metre long, of an outline that runs
/// counter-clockwise, and the wall's length in metres.
fn outward(from: Plan, to: Plan) -> Option<(Plan, f64)> {
    let way = (to.0 - from.0, to.1 - from.1);
    let length_m = hypot(way.0, way.1);
    (length_m > 1e-3).then(|| ((way.1 / length_m, -way.0 / length_m), length_m))
}

/// How far the origin is from the line between two places, in metres.
pub(crate) fn from_origin_m(a: Plan, b: Plan) -> f64 {
    let way = (b.0 - a.0, b.1 - a.1);
    let share = -(a.0 * way.0 + a.1 * way.1) / (way.0 * way.0 + way.1 * way.1).max(1e-9);
    let share = share.clamp(0.0, 1.0);
    hypot(a.0 + way.0 * share, a.1 + way.1 * share)
}

/// An outline that runs counter-clockwise, `out_m` metres further out.
pub(crate) fn widened(corners: &[Plan], out_m: f64) -> Vec<Plan> {
    let count = corners.len();
    let corner = |index: usize| corners.get(index % count).copied().unwrap_or_default();
    let looks = |index: usize| outward(corner(index), corner(index + 1)).map(|(way, _)| way);
    (0..count)
        .map(|index| {
            let after = looks(index);
            let before = looks(index + count - 1);
            let (a, b) = match (before, after) {
                (Some(a), Some(b)) => (a, b),
                (Some(one), None) | (None, Some(one)) => (one, one),
                (None, None) => return corner(index),
            };
            let mitre = out_m / (1.0 + a.0 * b.0 + a.1 * b.1).max(SHARPEST);
            let at = corner(index);
            (at.0 + (a.0 + b.0) * mitre, at.1 + (a.1 + b.1) * mitre)
        })
        .collect()
}

/// Adds a strip round a building between two outlines, each at its height, but not
/// on the walls that `less` names.
fn add_strip(
    mesh: &mut BuiltMesh,
    site: &Site,
    (low, low_m): (&[Plan], f64),
    (high, high_m): (&[Plan], f64),
    color: [f32; 4],
    less: &[usize],
) {
    let pairs = low.iter().zip(high);
    let count = low.len().min(high.len());
    if low_m == high_m {
        // A level one looks the same way all round, so its faces share their corners. It is
        // seen from above where it runs inward, for the corners run counter-clockwise.
        let is_inward = signed_area_m2(high) < signed_area_m2(low);
        let up = site.world(0.0, 0.0, 1.0) - site.world(0.0, 0.0, 0.0);
        let looks = if is_inward { up } else { -up };
        let round = pairs.cycle().take(count + 1).map(|(low, high)| {
            (
                site.world(low.0, low.1, low_m),
                site.world(high.0, high.1, high_m),
            )
        });
        mesh.ribbon(round, &|_| looks, color, less);
        return;
    }
    for (wall, ((a, d), (b, c))) in pairs
        .clone()
        .zip(pairs.cycle().skip(1))
        .take(count)
        .enumerate()
    {
        if less.contains(&wall) {
            continue;
        }
        mesh.quad(
            [
                site.world(a.0, a.1, low_m),
                site.world(b.0, b.1, low_m),
                site.world(c.0, c.1, high_m),
                site.world(d.0, d.1, high_m),
            ],
            color,
        );
    }
}

/// How far the cornice of a front stands out and how high it is, in metres.
pub(crate) fn cornice_m(front: Front) -> Profile {
    match front {
        Front::Brick => BRICK_CORNICE_M,
        Front::Glass => GLASS_CORNICE_M,
        Front::Arched => CLAY_CORNICE_M,
        Front::Wide => SLAB_CORNICE_M,
        Front::Deco => DECO_CORNICE_M,
        Front::Stucco | Front::Boards | Front::Shingled | Front::Own => STUCCO_CORNICE_M,
    }
}

/// Whether nothing goes round the top of the walls of a building with a flat roof: it is a house
/// in no style.
pub(crate) fn has_no_top(building: &Building, height_m: f64, area_m2: f64) -> bool {
    building.style == Style::Plain && is_house(building.purpose, height_m, area_m2)
}

/// Adds the cornices and bands of the buildings of a tile. One with holes
/// knocked in it keeps its cornice and loses its band.
pub(crate) fn add_trims(mesh: &mut BuiltMesh, tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    for (index, building) in tile.buildings.iter().enumerate() {
        let holes = lost_walls(index as u32) & ((1 << OPEN_DOOR) - 1);
        // The front of a shop takes up its wall as high as the band is.
        let shops: Vec<usize> = tile
            .places
            .iter()
            .filter(|place| place.building as usize == index && place.is_shop())
            .map(|place| usize::from(place.edge))
            .collect();
        // So do the bays of a fire station.
        let station = |place: &&Place| {
            place.building as usize == index && place.hall() == Some(Hall::FireStation)
        };
        let bays = tile.places.iter().filter(station);
        let bays: Vec<usize> = bays.map(|place| usize::from(place.edge)).collect();
        add_trim(mesh, building, holes != 0, (&shops, &bays));
    }
    mesh.bare_from_here();
}

/// Adds what goes round a building. No band runs along the walls that shops or bays are in.
fn add_trim(
    mesh: &mut BuiltMesh,
    building: &Building,
    is_damaged: bool,
    (shops, bays): (&[usize], &[usize]),
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let height_m = f64::from(building.height_m);
    let site = Site::at(first, f64::from(building.base_m));
    let mut corners = local_corners(building, &site);
    let area_m2 = signed_area_m2(&corners);
    let mut fronts = [shops, bays].concat();
    if area_m2 < 0.0 {
        corners.reverse();
        let count = corners.len();
        for wall in &mut fronts {
            *wall = (2 * count).saturating_sub(2 + *wall) % count.max(1);
        }
    }
    let area_m2 = area_m2.abs();
    let is_plain = building.roof == Roof::Flat && height_m.is_finite() && area_m2.is_finite();
    if !is_plain || corners.len() < 3 || has_no_top(building, height_m, area_m2) {
        return;
    }
    let draw = f64::from(variation(first));
    let front = Front::of((building.purpose, building.style), height_m, area_m2, draw);
    let tone = tone_of(first);
    let color = match front {
        Front::Brick => linear(STONE, tone),
        Front::Glass => linear(METAL, tone),
        Front::Wide => match building.style.look() {
            Some(look) => linear(look.trim, tone),
            None => linear(METAL, tone),
        },
        _ => linear(building.wall_color, tone * STUCCO_LIFT),
    };
    let own_m = LIP_DRAW_M * (draw * 509.0).fract();
    let lip_m = match front {
        Front::Arched => height_m + own_m * 0.5,
        Front::Wide => height_m + SLAB_OVER_M + own_m * 0.5,
        _ => height_m + LIP_M.0 + own_m,
    };
    let rises = (floor_of(building, shops.is_empty()), height_m);
    let windows = WallWindows::on(front, area_m2.sqrt(), rises, draw, 0);
    if windows.is_some() && front == Front::Deco && !is_damaged {
        add_ribs(mesh, &site, (building, &corners), (rises, draw), color);
    }
    let edges = Edges {
        front,
        height_m,
        lip_m,
        // Where the band round it goes, if it has one.
        band_m: windows
            .map(|windows| (windows.cell_m().1, windows.floor_m()))
            .filter(|(storey_m, floor_m)| {
                let has_none = matches!(front, Front::Glass | Front::Arched | Front::Wide);
                let is_high = height_m - floor_m >= storey_m * BAND_FROM_STOREYS - 0.1;
                !is_damaged && !has_none && is_high
            })
            .map(|(storey_m, floor_m)| floor_m + storey_m),
        color,
    };
    for ring in rings_of(building, &corners) {
        edges.add(mesh, &site, &ring.corners, &ring.sides_with(&fronts));
    }
}

/// What goes round the walls of a building and round those of each of its courts.
struct Edges {
    front: Front,
    /// How high the walls are and how high the lip over them, in metres.
    height_m: f64,
    lip_m: f64,
    /// How high the middle of the band over the lowest storey is, in metres.
    band_m: Option<f64>,
    color: [f32; 4],
}

impl Edges {
    /// Adds it to walls with these corners, with no band on the sides that `fronts` names.
    fn add(&self, mesh: &mut BuiltMesh, site: &Site, corners: &[Plan], fronts: &[usize]) {
        let Self {
            front,
            height_m,
            lip_m,
            color,
            ..
        } = *self;
        let (out_m, tall_m) = cornice_m(front);
        let (outer, inner) = (widened(corners, out_m), widened(corners, -LIP_M.1));
        let under_m = height_m - tall_m;
        add_strip(
            mesh,
            site,
            (corners, under_m),
            (&outer, under_m),
            color,
            &[],
        );
        add_strip(mesh, site, (&outer, under_m), (&outer, lip_m), color, &[]);
        let inner_m = if front == Front::Arched {
            add_clay_top(mesh, site, (&outer, lip_m), (&inner, lip_m + CLAY_RISE_M));
            lip_m + CLAY_RISE_M
        } else {
            add_strip(mesh, site, (&outer, lip_m), (&inner, lip_m), color, &[]);
            lip_m
        };
        add_strip(
            mesh,
            site,
            (&inner, inner_m),
            (&inner, height_m),
            color,
            &[],
        );
        let Some(middle_m) = self.band_m else {
            return;
        };
        let (out_m, tall_m) = BAND_M;
        let outer = widened(corners, out_m);
        let (low_m, high_m) = (middle_m - tall_m / 2.0, middle_m + tall_m / 2.0);
        add_strip(mesh, site, (corners, low_m), (&outer, low_m), color, fronts);
        add_strip(mesh, site, (&outer, low_m), (&outer, high_m), color, fronts);
        add_strip(
            mesh,
            site,
            (&outer, high_m),
            (corners, high_m),
            color,
            fronts,
        );
    }
}

/// Adds the tiles of clay on top of a wall, from its outer edge up to the inner one.
fn add_clay_top(
    mesh: &mut BuiltMesh,
    site: &Site,
    (outer, low_m): (&[Plan], f64),
    (inner, high_m): (&[Plan], f64),
) {
    let ground = site.world(0.0, 0.0, 0.0);
    let skin = Skin {
        color: linear(CLAY, 1.0),
        covering: Some(Covering::Clay),
        from: ground,
        up: site.world(0.0, 0.0, 1.0) - ground,
        eaves: Eaves::PLAIN,
    };
    let pairs = outer.iter().zip(inner);
    for ((a, d), (b, c)) in pairs
        .clone()
        .zip(pairs.cycle().skip(1))
        .take(outer.len().min(inner.len()))
    {
        let face = [
            site.world(a.0, a.1, low_m),
            site.world(b.0, b.1, low_m),
            site.world(c.0, c.1, high_m),
            site.world(d.0, d.1, high_m),
        ];
        skin.face(mesh, &face);
    }
}

/// Adds the ribs of a front of the thirties that go up past its top, the middle one of each wall
/// the highest. They begin over the ground floor, where doors and shops are.
fn add_ribs(
    mesh: &mut BuiltMesh,
    site: &Site,
    (building, corners): (&Building, &[Plan]),
    (rises, draw): ((f64, f64), f64),
    color: [f32; 4],
) {
    let ends = corners.iter().zip(corners.iter().cycle().skip(1));
    let walls = ends.enumerate().filter(|(wall, _)| !building.is_cut(*wall));
    for (wall, (from, to)) in walls {
        let Some((out, length_m)) = outward(*from, *to).filter(|(_, long)| *long >= RIBBED_WALL_M)
        else {
            continue;
        };
        let Some(windows) = WallWindows::on(Front::Deco, length_m, rises, draw, wall) else {
            continue;
        };
        let (bay_m, storey_m) = windows.cell_m();
        let bays = (length_m / bay_m).round() as usize;
        let along = ((to.0 - from.0) / length_m, (to.1 - from.1) / length_m);
        let at = |along_m: f64, up_m: f64, out_m: f64| {
            site.world(
                from.0 + along.0 * along_m + out.0 * out_m,
                from.1 + along.1 * along_m + out.1 * out_m,
                up_m,
            )
        };
        let low_m = windows.floor_m() + storey_m;
        let (wide_m, out_m, over_m) = RIB_M;
        for bay in 0..=bays {
            let from_middle = bay.abs_diff(bays / 2);
            if !from_middle.is_multiple_of(RIBS_EVERY) && from_middle != 1 {
                continue;
            }
            let (more_m, wider_m) = match from_middle {
                0 => TALL_RIB_M,
                1 => (TALL_RIB_M.0 * 0.5, 0.0),
                _ => (0.0, 0.0),
            };
            let half = (wide_m + wider_m) * 0.5;
            let middle = (bay as f64 * bay_m).clamp(half, length_m - half);
            let (left, right, high_m) = (middle - half, middle + half, rises.1 + over_m + more_m);
            if high_m - low_m < storey_m * 0.5 {
                continue;
            }
            add_block(mesh, &at, (left, right, low_m, high_m), out_m, true, color);
            // Over the roof it is seen from behind as well.
            let back = [
                at(right, rises.1, 0.0),
                at(left, rises.1, 0.0),
                at(left, high_m, 0.0),
                at(right, high_m, 0.0),
            ];
            mesh.quad(back, color);
        }
    }
}

/// How high the lowest storey of a building begins, in metres above its base: over the highest
/// ground at it, or at its base where shops, which count from there, are in it.
fn floor_of(building: &Building, has_no_shops: bool) -> f64 {
    if has_no_shops {
        building.highest_ground_m()
    } else {
        0.0
    }
}

/// Adds the balconies of a tile's buildings. `lost_walls` names the wall
/// sections knocked out of a building, one bit each: none hangs over a hole.
pub(crate) fn add_balconies(
    mesh: &mut BuiltMesh,
    tile: &BuiltTile,
    lost_walls: &dyn Fn(u32) -> u64,
) {
    each_balcony(tile, lost_walls, &mut |at, reach, color| {
        add_balcony(mesh, at, reach, color);
    });
    mesh.bare_from_here();
}

/// The room the balconies of a tile's buildings take up, each as a box from the foot of its
/// floor to the top of its rail, for what must not look through them.
pub fn balconies(tile: &BuiltTile) -> Vec<Awning> {
    let mut found = Vec::new();
    each_balcony(tile, &|_| 0, &mut |at, (start, end), _| {
        let (along_m, out_m) = (f64::midpoint(start, end), BALCONY_OUT_M * 0.5);
        let up_m = f64::midpoint(-BALCONY_FLOOR_M, BALCONY_RAIL_M);
        let middle = at(along_m, out_m, up_m);
        found.push(Awning {
            middle,
            half: [
                at(end, out_m, up_m) - middle,
                at(along_m, out_m, BALCONY_RAIL_M) - middle,
                at(along_m, BALCONY_OUT_M, up_m) - middle,
            ],
        });
    });
    found
}

/// A place by a balcony, by how far along the wall it is, how far out from it and how high
/// above the storey's floor, in metres.
type ByBalcony<'a> = dyn Fn(f64, f64, f64) -> ow_math::DVec3 + 'a;

/// What is done with a balcony: `(at, (from, to) along the wall in metres, colour)`.
type TakeBalcony<'a> = dyn FnMut(&ByBalcony<'_>, (f64, f64), [f32; 4]) + 'a;

/// Gives `take` every balcony of a tile's buildings.
fn each_balcony(tile: &BuiltTile, lost_walls: &dyn Fn(u32) -> u64, take: &mut TakeBalcony<'_>) {
    if tile.id.level < PAINT_FROM_LEVEL {
        return;
    }
    let murals = Murals::of(tile);
    for (index, building) in tile.buildings.iter().enumerate() {
        let painted = mural_on(&murals, index).map(|mural| mural.wall);
        balconies_of(building, tile, (lost_walls(index as u32), painted), take);
    }
}

/// Whether a stretch of a street may come as near to `at` as a street before balconies does.
/// It is quick, for most streets of a tile are far from most of its buildings, and where it
/// says no there is none.
fn may_be_near(at: GeoPoint, (a, b): (GeoPoint, GeoPoint)) -> bool {
    // Half as much again leaves room for how round the Earth is.
    let reach_deg = 1.5 * STREET_WITHIN_M / METRES_PER_DEGREE;
    let meets =
        |at: f64, a: f64, b: f64, reach: f64| a.min(b) - reach < at && at < a.max(b) + reach;
    meets(at.latitude_deg, a.latitude_deg, b.latitude_deg, reach_deg) && {
        let narrow = at.latitude_deg.to_radians().cos().max(0.01);
        let reach_deg = reach_deg / narrow;
        meets(
            at.longitude_deg,
            a.longitude_deg,
            b.longitude_deg,
            reach_deg,
        )
    }
}

/// Gives `take` the balconies of a building, if it is a block that has any. `tile`
/// tells what stands before them. None hangs over a hole, nor before the wall with a mural.
fn balconies_of(
    building: &Building,
    tile: &BuiltTile,
    (lost, painted): (u64, Option<usize>),
    take: &mut TakeBalcony<'_>,
) {
    let Some(first) = building.footprint.first().copied() else {
        return;
    };
    let site = &Site::at(first, f64::from(building.base_m));
    let stored = local_corners(building, site);
    let mut corners = stored.clone();
    if signed_area_m2(&corners) < 0.0 {
        corners.reverse();
    }
    let corners = &corners;
    let height_m = f64::from(building.height_m);
    let area_m2 = signed_area_m2(corners).abs();
    let draw = f64::from(variation(first));
    let front = Front::of((building.purpose, building.style), height_m, area_m2, draw);
    let is_block = building.roof != Roof::Deck
        && (BLOCK_M.0..BLOCK_M.1).contains(&height_m)
        && area_m2 <= BLOCK_MOST_M2
        && !is_house(building.purpose, height_m, area_m2)
        && (draw * 6_007.0).fract() < WITH_BALCONIES
        && matches!(front, Front::Stucco | Front::Wide | Front::Arched);
    if !is_block {
        return;
    }
    let is_street = |road: &&Road| {
        !matches!(
            road.kind,
            RoadKind::Path | RoadKind::Rail | RoadKind::Runway
        )
    };
    let local = |point: &RoadPoint| {
        let (east, north, _) = site.local(point.point, f64::from(building.base_m));
        (east, north)
    };
    let has_street = tile.roads.iter().filter(is_street).any(|road| {
        road.points.windows(2).any(|pair| match pair {
            [a, b] => {
                may_be_near(first, (a.point, b.point))
                    && from_origin_m(local(a), local(b)) < STREET_WITHIN_M
            }
            _ => false,
        })
    });
    if !has_street {
        return;
    }
    let holes = breaches_of(&stored, height_m, lost);
    let tone = tone_of(first);
    let own_rail = building.style.look().map(|look| look.trim);
    let color = match own_rail.as_ref().or(RAILS.get((draw * 4.0) as usize)) {
        Some(rail) => linear(*rail, tone),
        None => linear(building.wall_color, tone),
    };
    // No floor hangs into the awning of a shop on its wall.
    let count = corners.len();
    let reversed = signed_area_m2(&stored) < 0.0;
    let shops: Vec<(usize, f64)> = tile
        .places
        .iter()
        .filter(|place| {
            let own = tile.buildings.get(place.building as usize);
            own.is_some_and(|own| std::ptr::eq(own, building))
        })
        .map(|place| {
            let wall = usize::from(place.edge);
            let wall = if reversed {
                (2 * count).saturating_sub(2 + wall) % count.max(1)
            } else {
                wall
            };
            let top_m = f64::from(place.floor_m - building.base_m) + AWNING_M.0;
            (wall, top_m + BALCONY_FLOOR_M)
        })
        .collect();
    let rises = (floor_of(building, shops.is_empty()), height_m);
    let every = 1 + (draw * 811.0) as usize % 2;
    let neighbours: Vec<(Vec<Plan>, f64)> = tile
        .buildings
        .iter()
        .filter(|other| !std::ptr::eq(*other, building))
        .filter_map(|other| {
            let first = other.footprint.first()?;
            let (east, north, _) = site.local(*first, f64::from(building.base_m));
            (hypot(east, north) < NEIGHBOUR_M).then(|| {
                let top_m = f64::from(other.base_m + other.height_m - building.base_m);
                (local_corners(other, site), top_m)
            })
        })
        .collect();
    let is_built_on = |at: Plan, up_m: f64| {
        neighbours.iter().any(|(corners, top_m)| {
            let seen: Vec<Plan> = corners.iter().map(|c| (c.0 - at.0, c.1 - at.1)).collect();
            *top_m > up_m && holds_origin(&seen)
        }) || {
            let seen: Vec<Plan> = corners.iter().map(|c| (c.0 - at.0, c.1 - at.1)).collect();
            holds_origin(&seen)
        }
    };
    for (wall, (from, to)) in corners
        .iter()
        .zip(corners.iter().cycle().skip(1))
        .enumerate()
    {
        let Some((out, length_m)) = outward(*from, *to) else {
            continue;
        };
        let is_blind = painted == Some(wall) || building.is_cut(wall);
        let has_room = length_m >= BALCONY_WALL_M && !is_blind;
        let windows = WallWindows::on(front, length_m, rises, draw, wall);
        let Some(windows) = windows.filter(|_| has_room) else {
            continue;
        };
        let (bay_m, storey_m) = windows.cell_m();
        let half_m = (bay_m * BALCONY_WIDE_SHARE).min(BALCONY_WIDE_M) / 2.0;
        let at = |along_m: f64, out_m: f64| {
            let share = along_m / length_m;
            (
                from.0 + (to.0 - from.0) * share + out.0 * out_m,
                from.1 + (to.1 - from.1) * share + out.1 * out_m,
            )
        };
        let bays = (length_m / bay_m).round() as usize;
        let first_m = windows.floor_m();
        let storeys = ((height_m - first_m) / storey_m).round() as usize;
        for bay in (wall % every..bays).step_by(every) {
            let middle_m = (bay as f64 + 0.5) * bay_m;
            let (start, end) = (middle_m - half_m, middle_m + half_m);
            for storey in 1..storeys {
                let floor_m = first_m + storey as f64 * storey_m;
                let is_holed = holes.iter().any(|(holed, hole)| {
                    *holed == wall && hole.0 < end && hole.1 > start && hole.3 > floor_m
                });
                let is_shut_in = [start, end]
                    .iter()
                    .any(|along| is_built_on(at(*along, BALCONY_CLEAR_M), floor_m));
                let is_in_shop = shops
                    .iter()
                    .any(|(front, top_m)| *front == wall && floor_m < *top_m);
                if !is_holed && !is_shut_in && !is_in_shop {
                    let place = |along_m: f64, out_m: f64, up_m: f64| {
                        let place = at(along_m, out_m);
                        site.world(place.0, place.1, floor_m + up_m)
                    };
                    take(&place, (start, end), color);
                }
            }
        }
    }
}

/// Adds one balcony. `at` gives a place by how far along the wall it is, how
/// far out from it and how high above the storey's floor, in metres.
fn add_balcony(
    mesh: &mut BuiltMesh,
    at: &ByBalcony<'_>,
    (start, end): (f64, f64),
    color: [f32; 4],
) {
    let (foot, floor, rail) = (-BALCONY_FLOOR_M, 0.0, BALCONY_RAIL_M);
    let out = BALCONY_OUT_M;
    // Its two sides and its front, from left to right as seen from outside.
    let ring = [(start, 0.0), (start, out), (end, out), (end, 0.0)];
    for pair in ring.windows(2) {
        let [a, b] = pair else { continue };
        for (a, b, low) in [(a, b, foot), (b, a, floor)] {
            mesh.quad(
                [
                    at(a.0, a.1, low),
                    at(b.0, b.1, low),
                    at(b.0, b.1, rail),
                    at(a.0, a.1, rail),
                ],
                color,
            );
        }
    }
    let [a, b, c, d] = ring;
    mesh.quad([a, b, c, d].map(|p| at(p.0, p.1, floor)), color);
    mesh.quad([d, c, b, a].map(|p| at(p.0, p.1, foot)), color);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::buildings_solid;
    use crate::tile::GeoPoint;
    use ow_geo::TileId;

    const EAST: f64 = 1.0 / 92_300.0;
    const NORTH: f64 = 1.0 / 110_900.0;

    /// A tile with blocks 24 m by 14 m, each so many metres east of the first.
    fn blocks(height_m: f32, east_m: &[f64]) -> BuiltTile {
        let first: (f64, f64) = (-118.49, 34.02);
        let id = TileId::containing(15, first.1.to_radians(), first.0.to_radians());
        let mut tile = BuiltTile::empty(id);
        let on_street = |east: f64| RoadPoint {
            point: GeoPoint::new(first.0 + east * EAST, first.1 - 12.0 * NORTH),
            height_m: 20.0,
        };
        tile.roads.push(Road {
            points: vec![on_street(-50.0), on_street(150.0)],
            width_m: 8.0,
            kind: RoadKind::Residential,
            ..Road::default()
        });
        for off_m in east_m {
            let at = |east: f64, north: f64| {
                GeoPoint::new(first.0 + (east + off_m) * EAST, first.1 + north * NORTH)
            };
            tile.buildings.push(Building {
                footprint: vec![at(0.0, 0.0), at(24.0, 0.0), at(24.0, 14.0), at(0.0, 14.0)],
                base_m: 20.0,
                height_m,
                roof_height_m: 0.0,
                roof: Roof::Flat,
                wall_color: [200, 190, 180],
                roof_color: [120, 120, 120],
                purpose: crate::Purpose::Other,
                style: crate::Style::Plain,
                ground_m: Vec::new(),
                courts: Vec::new(),
                stilts: None,
            });
        }
        tile
    }

    /// The first block of so many metres with balconies, or without.
    fn block(height_m: f32, with: bool) -> BuiltTile {
        (0..60)
            .map(|step| blocks(height_m, &[f64::from(step) * 0.37]))
            .find(|tile| {
                let many = buildings_solid(tile, &|_| 0).triangle_count() > 80;
                many == with
            })
            .unwrap()
    }

    #[test]
    fn some_blocks_have_balconies_that_hold_who_stands_on_them() {
        let tile = block(13.0, true);
        let count = |tile: &BuiltTile| buildings_solid(tile, &|_| 0).triangle_count();
        let alone = count(&tile);

        // One block close beside takes the balconies of the wall between.
        let mut beside = tile.clone();
        let mut other = tile.buildings[0].clone();
        for point in &mut other.footprint {
            point.latitude_deg += 15.0 * NORTH;
        }
        beside.buildings.push(other.clone());
        beside.buildings.remove(0);
        let other_alone = count(&beside);
        beside.buildings.insert(0, tile.buildings[0].clone());
        assert!(count(&beside) < alone + other_alone);
        // One that no street leads to has none, and a house has none.
        let mut far = tile.clone();
        far.roads.clear();
        assert!(count(&far) < alone);
        assert!(count(&blocks(5.0, &[0.0])) < 60);
        // None is before the wall with a mural.
        let with = |painted: Option<usize>| {
            let mut mesh = BuiltMesh::new(&tile);
            let mut add =
                |at: &ByBalcony<'_>, reach, color| add_balcony(&mut mesh, at, reach, color);
            balconies_of(&tile.buildings[0], &tile, (0, painted), &mut add);
            mesh.triangle_count()
        };
        assert!((0..4).any(|wall| with(Some(wall)) < with(None)));
        assert_eq!(with(Some(9)), with(None));
    }

    #[test]
    fn a_balcony_is_in_the_way_of_a_look_and_a_block_without_has_none() {
        let tile = block(13.0, true);
        let boxes = balconies(&tile);
        let mut mesh = BuiltMesh::new(&tile);
        add_balconies(&mut mesh, &tile, &|_| 0);
        // Three sides seen from both, a floor and its foot, of two triangles each.
        assert_eq!(boxes.len() * 16, mesh.triangle_count());
        let one = boxes[0];
        assert!((one.half[2].length() - BALCONY_OUT_M * 0.5).abs() < 0.01);
        let (above, below) = (
            one.middle + one.half[1] * 4.0,
            one.middle - one.half[1] * 4.0,
        );
        assert!((one.met(above, below).unwrap() - 0.375).abs() < 0.01);
        assert_eq!(one.met(above, above + one.half[0]), None);
        assert!(balconies(&block(13.0, false)).is_empty());
    }

    #[test]
    fn a_trim_stands_out_from_the_walls_and_only_shows() {
        let tile = block(13.0, false);
        let mut mesh = BuiltMesh::new(&tile);
        add_trims(&mut mesh, &tile, &|_| 0);
        let whole = mesh.triangle_count();
        assert!(whole >= 4 * 4 * 2, "{whole}");
        assert_eq!(mesh.uvs.len(), mesh.positions.len());
        let mut damaged = BuiltMesh::new(&tile);
        add_trims(&mut damaged, &tile, &|_| 1);
        assert!(damaged.triangle_count() < whole, "it has no band any more");
    }

    #[test]
    fn an_outline_grows_by_the_same_on_every_side() {
        let square = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let grown = widened(&square, 0.5);
        assert!((signed_area_m2(&grown) - 121.0).abs() < 1e-9);
        let shrunk = widened(&square, -0.5);
        assert!((signed_area_m2(&shrunk) - 81.0).abs() < 1e-9);
    }
}
