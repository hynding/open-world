//! Houses on hillsides.
//!
//! A house is as high as its lowest corner of ground lets its walls be, with its floor at the
//! highest. On a gentle slope its foundation shows along the foot of its walls and goes down
//! the hill in steps. On a steep one some stand on stilts: the walls begin under the floor, and
//! beneath are posts, braces and the open hill, with a deck on the side that looks out over the
//! valley.
//!
//! Which houses are on stilts is settled once, when the map is made
//! ([`stand_on_stilts`]), for where the base of a house is must be the same for all.

use crate::entrance::each_door;
use crate::home::{Placed, add_box, add_leaning_box};
use crate::mesh::{BuiltMesh, Hole, Site, linear, local_corners, variation};
use crate::paint::Plan;
use crate::tile::{Building, BuiltTile, Purpose, Roof};
use ow_math::hypot;
use ow_math::polygon::{holds_point, signed_area_m2, triangulate};
use std::collections::{BTreeMap, BTreeSet};

/// What a house on a hillside stands on where its walls do not reach the ground.
#[derive(Debug, Clone, PartialEq)]
pub struct Stilts {
    /// How far the ground is under the base of the building at each of its corners, in metres.
    pub under_m: Vec<f32>,
    /// The wall, counted from 0 as the corners are stored, that has a deck before it.
    pub deck: Option<u16>,
}

/// A building whose ground is at least so far under every corner goes over something, in metres:
/// a street, mostly.
const GOES_OVER_M: f32 = 3.5;

impl Stilts {
    /// Whether the building stands over a street rather than on a slope: a passage from one
    /// building to another, or the roof of a gate. It has posts at its corners alone, so that
    /// there is room to drive through, and no door.
    pub fn goes_over(&self) -> bool {
        !self.under_m.is_empty() && self.under_m.iter().all(|under_m| *under_m >= GOES_OVER_M)
    }
}

/// How much a slope falls from one corner of a house to another for it to be on stilts, in
/// metres: at least, and at most.
const FALLS_M: (f64, f64) = (2.0, 9.0);
/// How far the walls of a house on stilts go on under its floor, in metres.
const UNDER_FLOOR_M: f64 = 0.35;
/// The lowest that such walls are, in metres, and how large the house is, in square metres.
const WALLS_M: f64 = 2.5;
const FLOOR_M2: (f64, f64) = (50.0, 700.0);
/// The most corners of such a house.
const CORNERS: usize = 40;
/// A wall with a door goes down to the ground, or nearly, in metres.
const DOOR_ON_GROUND_M: f64 = 0.3;
/// How far apart the posts are at most, how thick they are, how far in from the walls, and how
/// far they go into the ground, in metres.
const POSTS_M: (f64, f64, f64, f64) = (3.6, 0.22, 0.3, 1.0);
/// Posts are where the ground is at least so far under the walls, in metres, and braces where
/// it is further.
const OPEN_FROM_M: f64 = 0.35;
const BRACED_FROM_M: f64 = 1.6;
const BRACE_M: f64 = 0.1;
/// The beams that lie on the posts along the walls, in metres: how high and how wide.
const BEAM_M: Plan = (0.28, 0.16);
/// A deck: how far it reaches out, how wide it is at least and at most, how thick its boards
/// are, and how far under the floor they end, in metres.
const DECK_OUT_M: f64 = 2.6;
const DECK_WIDE_M: Plan = (3.2, 7.5);
const DECK_THICK_M: f64 = 0.2;
const DECK_TOP_M: f64 = 0.3;
/// A deck is where the ground is at least so far under the wall, in metres on average.
const DECK_OVER_M: f64 = 1.0;
/// How far a deck keeps from another building, a road, a fence and a tree, in metres.
const DECK_CLEAR_M: f64 = 0.9;
/// Its railing: how high, how thick, and how far apart its posts are, in metres.
const RAILING_M: (f64, f64, f64) = (1.02, 0.06, 1.3);
/// The glass doors onto a deck: how wide and how high, in metres.
const GLASS_DOORS_M: Plan = (2.4, 2.1);
/// How far the wall outside is before what is drawn on it, in metres.
const BEFORE_WALL_M: f64 = 0.04;
/// Colours as sRGB: posts of wood and of steel, boards, railings, the underside, the frames of
/// the glass doors and their glass, and the concrete of foundations.
const WOOD: [u8; 3] = [112, 84, 60];
const STEEL: [u8; 3] = [72, 74, 78];
const BOARDS: [u8; 3] = [146, 114, 84];
const RAILING: [u8; 3] = [60, 52, 46];
const UNDERSIDE: [u8; 3] = [120, 104, 86];
const FRAMES: [u8; 3] = [52, 50, 48];
const GLASS: [u8; 3] = [64, 78, 88];
const CONCRETE: [u8; 3] = [158, 153, 144];

/// A foundation: how much a slope has to fall along a house for it to show, how high one of its
/// steps is, how long at least, how far its top is over the ground, how far it is before the
/// wall and how high up it goes at most over the ground, in metres.
const SHOWS_FROM_M: f64 = 0.35;
const FOUNDATION_STEP_M: f64 = 0.4;
const FOUNDATION_LONG_M: f64 = 1.2;
const FOUNDATION_OVER_M: f64 = 0.15;
const FOUNDATION_OUT_M: f64 = 0.05;

fn linked<T: Copy>(corners: &[T]) -> impl Iterator<Item = (T, T)> + '_ {
    let next = corners.iter().cycle().skip(1);
    corners.iter().copied().zip(next.copied())
}

/// How far a place is from a line of places, in metres.
fn off_line_m(line: &[Plan], at: Plan) -> f64 {
    let pairs = line
        .windows(2)
        .filter_map(|pair| <[Plan; 2]>::try_from(pair).ok());
    pairs
        .map(|[a, b]| {
            let way = (b.0 - a.0, b.1 - a.1);
            let share = ((at.0 - a.0) * way.0 + (at.1 - a.1) * way.1)
                / (way.0 * way.0 + way.1 * way.1).max(1e-9);
            let share = share.clamp(0.0, 1.0);
            hypot(a.0 + way.0 * share - at.0, a.1 + way.1 * share - at.1)
        })
        .fold(f64::INFINITY, f64::min)
}

/// A wall of a house as its deck and its posts go by it, with the corners as they are stored.
#[derive(Debug, Clone, Copy)]
struct Side {
    from: Plan,
    along: Plan,
    /// One metre out from the wall.
    out: Plan,
    long_m: f64,
    /// How far the ground is under the base at both ends, in metres.
    under_m: Plan,
}

impl Side {
    fn place(&self, along_m: f64, out_m: f64) -> Plan {
        (
            self.from.0 + self.along.0 * along_m + self.out.0 * out_m,
            self.from.1 + self.along.1 * along_m + self.out.1 * out_m,
        )
    }

    /// How far the ground is under the base at a place along it, in metres.
    fn under_m(&self, along_m: f64) -> f64 {
        let share = (along_m / self.long_m.max(1e-6)).clamp(0.0, 1.0);
        self.under_m.0 + (self.under_m.1 - self.under_m.0) * share
    }

    /// From where to where along it a deck goes, if there is room for one.
    fn deck(&self) -> Option<Plan> {
        let wide_m = (self.long_m - 0.3).min(DECK_WIDE_M.1);
        let middle_m = self.long_m * 0.5;
        (wide_m >= DECK_WIDE_M.0).then_some((middle_m - wide_m * 0.5, middle_m + wide_m * 0.5))
    }
}

fn sides_of(corners: &[Plan], under_m: &[f32]) -> Vec<Side> {
    let turn = signed_area_m2(corners).signum();
    let under = |index: usize| f64::from(under_m.get(index).copied().unwrap_or(0.0));
    let count = corners.len().max(1);
    linked(corners)
        .enumerate()
        .map(|(index, (from, to))| {
            let long_m = hypot(to.0 - from.0, to.1 - from.1);
            let along = (
                (to.0 - from.0) / long_m.max(1e-9),
                (to.1 - from.1) / long_m.max(1e-9),
            );
            Side {
                from,
                along,
                out: (along.1 * turn, -along.0 * turn),
                long_m,
                under_m: (under(index), under((index + 1) % count)),
            }
        })
        .collect()
}

/// Has some of the houses of a tile that stand on steep ground stand on stilts: their base is
/// then right under their floor, and what is beneath is open. A house whose front door or
/// garage is down the hill stays as it is. To be called once, when a tile is made and has all
/// that is in it.
pub fn stand_on_stilts(tile: &mut BuiltTile) {
    let mut doors: BTreeMap<usize, Vec<Plan>> = BTreeMap::new();
    each_door(tile, &mut |building, wall_from| {
        doors.entry(building).or_default().push(wall_from);
    });
    let places = tile.places.iter();
    let trades: BTreeSet<usize> = places.map(|place| place.building as usize).collect();
    let mut found = Vec::new();
    for (index, building) in tile.buildings.iter().enumerate() {
        let none = Vec::new();
        let doors = doors.get(&index).unwrap_or(&none);
        if trades.contains(&index) {
            continue;
        }
        if let Some(raised) = raised(tile, index, building, doors) {
            found.push((index, raised));
        }
    }
    for (index, raised) in found {
        if let Some(building) = tile.buildings.get_mut(index) {
            *building = raised;
        }
    }
}

/// A house as it is on stilts, if it is to be. `doors` has the first corner of each wall with a
/// door or a garage, the corners counter-clockwise.
fn raised(tile: &BuiltTile, index: usize, building: &Building, doors: &[Plan]) -> Option<Building> {
    if building.purpose != Purpose::House
        || building.roof == Roof::Deck
        || building.stilts.is_some()
        || !building.courts.is_empty()
        || !(4..=CORNERS).contains(&building.footprint.len())
        || building.ground_m.len() != building.footprint.len()
    {
        return None;
    }
    let falls_m = building.highest_ground_m();
    let lifted_m = ((falls_m - UNDER_FLOOR_M) / 0.1).round() * 0.1;
    let walls_m = f64::from(building.height_m) - lifted_m;
    if !(FALLS_M.0..=FALLS_M.1).contains(&falls_m) || walls_m < WALLS_M {
        return None;
    }
    let first = building.footprint.first().copied()?;
    // Drawn by where it stands, and not as its colour or its front are.
    let drawn = (f64::from(variation(first)) * 7_349.0).fract();
    if drawn >= building.style.on_stilts() {
        return None;
    }
    let site = Site::at(first, f64::from(building.base_m));
    let corners = local_corners(building, &site);
    if !(FLOOR_M2.0..=FLOOR_M2.1).contains(&signed_area_m2(&corners).abs()) {
        return None;
    }
    let under_m: Vec<f32> = building
        .ground_m
        .iter()
        .map(|ground_m| (lifted_m as f32 - ground_m).max(0.0))
        .collect();
    let sides = sides_of(&corners, &under_m);
    let is_low = |from: &Plan| {
        // Its wall begins at that corner, or ends there if they are stored the other way round.
        let mut own = sides.iter().filter(|side| {
            let end = side.place(side.long_m, 0.0);
            let turned = signed_area_m2(&corners) < 0.0;
            let start = if turned { end } else { side.from };
            hypot(start.0 - from.0, start.1 - from.1) < 0.01
        });
        own.any(|side| side.under_m.0.max(side.under_m.1) > DOOR_ON_GROUND_M)
    };
    if doors.iter().any(is_low) {
        return None;
    }
    let deck = deck_wall(tile, index, &site, (&corners, &sides));
    Some(Building {
        base_m: building.base_m + lifted_m as f32,
        height_m: building.height_m - lifted_m as f32,
        ground_m: building
            .ground_m
            .iter()
            .map(|ground_m| (ground_m - lifted_m as f32).max(0.0))
            .collect(),
        stilts: Some(Stilts { under_m, deck }),
        ..building.clone()
    })
}

/// The wall that a deck fits before: the one furthest over the ground with nothing in the way.
fn deck_wall(
    tile: &BuiltTile,
    own: usize,
    site: &Site,
    (corners, sides): (&[Plan], &[Side]),
) -> Option<u16> {
    let mut walls: Vec<(usize, f64, [Plan; 2])> = sides
        .iter()
        .enumerate()
        .filter_map(|(index, side)| {
            let (start, end) = side.deck()?;
            let over_m = side.under_m(side.long_m * 0.5);
            (over_m >= DECK_OVER_M).then_some((index, over_m, [(start, 0.0), (end, 0.0)]))
        })
        .collect();
    walls.sort_by(|a, b| b.1.total_cmp(&a.1));
    let plan = |point| {
        let (east, north, _) = site.local(point, 0.0);
        (east, north)
    };
    let may_be_near = |at: Plan| hypot(at.0, at.1) < 150.0;
    walls
        .into_iter()
        .find_map(|(index, _, [(start, _), (end, _)])| {
            let side = sides.get(index)?;
            let places: Vec<Plan> = (0..=4)
                .flat_map(|step| {
                    let along_m = start + (end - start) * f64::from(step) / 4.0;
                    [0.4, DECK_OUT_M * 0.5, DECK_OUT_M].map(|out_m| side.place(along_m, out_m))
                })
                .collect();
            let hits_own = places.iter().any(|at| holds_point(corners, *at));
            let hits_other = || {
                let others = tile.buildings.iter().enumerate();
                others.filter(|(other, _)| *other != own).any(|(_, other)| {
                    let outline: Vec<Plan> = other.footprint.iter().map(|at| plan(*at)).collect();
                    outline.first().is_some_and(|at| may_be_near(*at))
                        && places.iter().any(|at| {
                            holds_point(&outline, *at) || off_line_m(&outline, *at) < DECK_CLEAR_M
                        })
                })
            };
            let hits_line = |line: &[Plan], clear_m: f64| {
                places.iter().any(|at| off_line_m(line, *at) < clear_m)
            };
            let hits_road = || {
                tile.roads.iter().any(|road| {
                    let line: Vec<Plan> = road.points.iter().map(|at| plan(at.point)).collect();
                    hits_line(&line, road.reaches_m() + DECK_CLEAR_M)
                })
            };
            let hits_fence = || {
                tile.barriers.iter().any(|fence| {
                    let line: Vec<Plan> = fence.points.iter().map(|at| plan(at.point)).collect();
                    hits_line(&line, DECK_CLEAR_M)
                })
            };
            let hits_tree = || {
                let mut trees = tile.trees.iter().map(|tree| plan(tree.point));
                trees.any(|tree| {
                    places
                        .iter()
                        .any(|at| hypot(at.0 - tree.0, at.1 - tree.1) < 1.2)
                })
            };
            let is_clear =
                !hits_own && !hits_road() && !hits_tree() && !hits_fence() && !hits_other();
            is_clear.then(|| u16::try_from(index).ok()).flatten()
        })
}

/// Adds what a house on stilts stands on, and its deck. `stored` are its corners as it has
/// them, in metres from the site, which is as high as its base.
pub(crate) fn add_stilts(mesh: &mut BuiltMesh, site: &Site, building: &Building, stored: &[Plan]) {
    let Some(stilts) = &building.stilts else {
        return;
    };
    let sides = sides_of(stored, &stilts.under_m);
    let is_steel = building.style.is_modern();
    let post = linear(if is_steel { STEEL } else { WOOD }, 1.0);
    add_level(mesh, site, stored, (0.0, linear(UNDERSIDE, 0.8)));
    let (apart_m, thick_m, in_m, into_m) = POSTS_M;
    let half_m = thick_m * 0.5;
    let add_post = |mesh: &mut BuiltMesh, at: Plan, along: Plan, under_m: f64| {
        let placed = Placed {
            foot: at,
            along,
            into: (-along.1, along.0),
        };
        let ends = (-half_m, half_m);
        add_box(
            mesh,
            site,
            &placed,
            (ends, ends, (-under_m - into_m, 0.0)),
            post,
        );
    };
    for side in &sides {
        if side.long_m < 1.0 || side.under_m.0.max(side.under_m.1) < OPEN_FROM_M {
            continue;
        }
        let spans = if stilts.goes_over() {
            1
        } else {
            ((side.long_m - in_m * 2.0) / apart_m).ceil().max(1.0) as usize
        };
        let along = |span: usize| in_m + (side.long_m - in_m * 2.0) * span as f64 / spans as f64;
        for span in 0..spans {
            let (start, end) = (along(span), along(span + 1));
            let (left_m, right_m) = (side.under_m(start), side.under_m(end));
            if left_m > OPEN_FROM_M {
                add_post(mesh, side.place(start, -in_m), side.along, left_m);
            }
            // The next wall has the post at the corner unless it is not open there.
            // And people walk in under it in the middle.
            let is_braced = span == 0 || (spans > 2 && span + 1 == spans);
            if !is_braced
                || stilts.goes_over()
                || left_m.min(right_m) < BRACED_FROM_M
                || end - start < 1.2
            {
                continue;
            }
            // Two braces across, from the foot of one post to the head of the other.
            let long_m = end - start;
            for (from, way, foot_m) in [(start, 1.0, left_m), (end, -1.0, right_m)] {
                let placed = Placed {
                    foot: side.place(from, -in_m),
                    along: (side.along.0 * way, side.along.1 * way),
                    into: side.out,
                };
                let sizes = (
                    (0.0, long_m),
                    (-BRACE_M * 0.5, BRACE_M * 0.5),
                    (-foot_m + 0.15, -foot_m + 0.15 + BRACE_M * 1.5),
                );
                let rises = (foot_m - 0.15 - BEAM_M.0) / long_m;
                add_leaning_box(mesh, site, &placed, sizes, rises, post);
            }
        }
        // A beam under the wall.
        let placed = Placed {
            foot: side.place(0.0, -in_m),
            along: side.along,
            into: side.out,
        };
        let wide = (-BEAM_M.1 * 0.5, BEAM_M.1 * 0.5);
        add_box(
            mesh,
            site,
            &placed,
            ((in_m, side.long_m - in_m), wide, (-BEAM_M.0, 0.0)),
            post,
        );
    }
    // And posts in the middle of a wide house.
    if !stilts.goes_over() {
        for (at, under_m) in posts_within(stored, &stilts.under_m) {
            add_post(mesh, at, (1.0, 0.0), under_m);
        }
    }
    let deck = stilts.deck.and_then(|wall| sides.get(usize::from(wall)));
    if let Some((side, (start, end))) = deck.and_then(|side| Some((side, side.deck()?))) {
        add_deck(mesh, site, side, (start, end), post);
    }
}

/// Where posts stand under a house away from its walls, with how far down the ground is there.
fn posts_within(corners: &[Plan], under_m: &[f32]) -> Vec<(Plan, f64)> {
    let Some((a, b)) = linked(corners).max_by(|one, other| {
        let long_m = |(a, b): &(Plan, Plan)| hypot(b.0 - a.0, b.1 - a.1);
        long_m(one).total_cmp(&long_m(other))
    }) else {
        return Vec::new();
    };
    let long_m = hypot(b.0 - a.0, b.1 - a.1).max(1e-6);
    let along = ((b.0 - a.0) / long_m, (b.1 - a.1) / long_m);
    let apart_m = POSTS_M.0 * 1.3;
    let mut found = Vec::new();
    for row in -12..=12 {
        for column in -12..=12 {
            let (x, y) = (
                f64::from(column) * apart_m,
                (f64::from(row) + 0.5) * apart_m,
            );
            let at = (
                a.0 + along.0 * x - along.1 * y,
                a.1 + along.1 * x + along.0 * y,
            );
            let from_wall_m = linked(corners)
                .map(|(a, b)| off_line_m(&[a, b], at))
                .fold(f64::INFINITY, f64::min);
            if !holds_point(corners, at) || from_wall_m < 1.5 {
                continue;
            }
            let (mut sum, mut weights) = (0.0, 0.0);
            for (corner, under_m) in corners.iter().zip(under_m) {
                let weight = 1.0 / hypot(corner.0 - at.0, corner.1 - at.1).max(0.1).powi(2);
                sum += f64::from(*under_m) * weight;
                weights += weight;
            }
            let deep_m = sum / weights.max(1e-9);
            if deep_m > OPEN_FROM_M {
                found.push((at, deep_m));
            }
        }
    }
    found
}

/// Adds a level face that looks down over an outline.
fn add_level(
    mesh: &mut BuiltMesh,
    site: &Site,
    stored: &[Plan],
    (height_m, color): (f64, [f32; 4]),
) {
    let mut corners = stored.to_vec();
    if signed_area_m2(&corners) < 0.0 {
        corners.reverse();
    }
    let down = site.world(0.0, 0.0, 0.0) - site.world(0.0, 0.0, 1.0);
    let ring: Vec<Option<u32>> = corners
        .iter()
        .map(|at| mesh.vertex(site.world(at.0, at.1, height_m), down, color))
        .collect();
    let pick = |index: usize| ring.get(index).copied().flatten();
    for [a, b, c] in triangulate(&corners) {
        mesh.join([pick(a), pick(c), pick(b)]);
    }
}

fn add_deck(mesh: &mut BuiltMesh, site: &Site, side: &Side, (start, end): Plan, post: [f32; 4]) {
    let top_m = UNDER_FLOOR_M.min(DECK_TOP_M);
    let placed = |along_m: f64, out_m: f64| Placed {
        foot: side.place(along_m, out_m),
        along: side.along,
        into: side.out,
    };
    let wide_m = end - start;
    let boards = (
        (0.0, wide_m),
        (0.0, DECK_OUT_M),
        (top_m - DECK_THICK_M, top_m),
    );
    add_box(mesh, site, &placed(start, 0.0), boards, linear(BOARDS, 1.0));
    // Posts along its outer edge. The hill goes on down under it.
    let half_m = POSTS_M.1 * 0.5;
    let falls_m = DECK_OUT_M + POSTS_M.3;
    let spans = (wide_m / POSTS_M.0).ceil().max(1.0) as usize;
    for span in 0..=spans {
        let along_m = start + half_m + (wide_m - POSTS_M.1) * span as f64 / spans as f64;
        let deep_m = side.under_m(along_m) + falls_m;
        let ends = (-half_m, half_m);
        let sizes = (ends, ends, (-deep_m, top_m - DECK_THICK_M));
        add_box(mesh, site, &placed(along_m, DECK_OUT_M - 0.25), sizes, post);
    }
    // A railing round the three sides that people could fall from.
    let (high_m, thick_m, apart_m) = RAILING_M;
    let railing = linear(RAILING, 1.0);
    let inset_m = thick_m;
    let runs = [
        (
            side.place(start + inset_m, 0.0),
            side.out,
            DECK_OUT_M - inset_m,
        ),
        (
            side.place(end - inset_m, 0.0),
            side.out,
            DECK_OUT_M - inset_m,
        ),
        (
            side.place(start + inset_m, DECK_OUT_M - inset_m),
            side.along,
            wide_m - inset_m * 2.0,
        ),
    ];
    for (foot, along, long_m) in runs {
        let placed = Placed {
            foot,
            along,
            into: (-along.1, along.0),
        };
        let thick = (-thick_m * 0.5, thick_m * 0.5);
        for (low_m, tall_m) in [
            (high_m - thick_m, thick_m),
            (0.62, 0.03),
            (0.36, 0.03),
            (0.1, 0.03),
        ] {
            let up = (top_m + low_m, top_m + low_m + tall_m);
            add_box(mesh, site, &placed, ((0.0, long_m), thick, up), railing);
        }
        let posts = (long_m / apart_m).ceil().max(1.0) as usize;
        for number in 0..=posts {
            let at_m = long_m * number as f64 / posts as f64;
            let along = (at_m - thick_m * 0.5, at_m + thick_m * 0.5);
            let sizes = (along, thick, (top_m, top_m + high_m - thick_m));
            add_box(mesh, site, &placed, sizes, railing);
        }
    }
}

/// Adds the glass doors onto the deck of a house on stilts, which are drawn on its wall.
pub(crate) fn add_deck_doors(
    mesh: &mut BuiltMesh,
    site: &Site,
    building: &Building,
    stored: &[Plan],
) {
    let Some(stilts) = &building.stilts else {
        return;
    };
    let sides = sides_of(stored, &stilts.under_m);
    let deck = stilts.deck.and_then(|wall| sides.get(usize::from(wall)));
    let Some(side) = deck else {
        return;
    };
    let middle_m = side.long_m * 0.5;
    let (half_m, high_m) = (GLASS_DOORS_M.0 * 0.5, GLASS_DOORS_M.1);
    let foot_m = UNDER_FLOOR_M.min(DECK_TOP_M);
    if foot_m + high_m + 0.1 > f64::from(building.height_m) {
        return;
    }
    let is_turned = signed_area_m2(stored) < 0.0;
    let mut panel = |(start, end, low, high): Hole, out_m: f64, color: [f32; 4]| {
        let at = |along_m: f64, up_m: f64| {
            let (east, north) = side.place(along_m, out_m);
            site.world(east, north, up_m)
        };
        let (start, end) = if is_turned {
            (end, start)
        } else {
            (start, end)
        };
        mesh.quad(
            [at(start, low), at(end, low), at(end, high), at(start, high)],
            color,
        );
    };
    let (start, end) = (middle_m - half_m, middle_m + half_m);
    panel(
        (start, end, foot_m, foot_m + high_m),
        BEFORE_WALL_M,
        linear(FRAMES, 1.0),
    );
    for (from, to) in [
        (start + 0.07, middle_m - 0.04),
        (middle_m + 0.04, end - 0.07),
    ] {
        panel(
            (from, to, foot_m + 0.07, foot_m + high_m - 0.07),
            BEFORE_WALL_M + 0.01,
            linear(GLASS, 1.0),
        );
    }
}

/// Adds the foundation that shows along the foot of the walls of a house on a slope: concrete
/// that goes down the hill in steps. `corners` run counter-clockwise and are `reversed` from
/// how the building stores them; `holes` are what is open in its walls.
pub(crate) fn add_foundation(
    mesh: &mut BuiltMesh,
    site: &Site,
    building: &Building,
    (corners, reversed): (&[Plan], bool),
    holes: &[(usize, Hole)],
) {
    let may_have = matches!(building.purpose, Purpose::House | Purpose::Flats)
        && building.roof != Roof::Deck
        && building.stilts.is_none()
        && building.ground_m.len() == corners.len()
        && building.highest_ground_m() >= SHOWS_FROM_M;
    if !may_have {
        return;
    }
    let mut ground_m: Vec<f64> = building.ground_m.iter().copied().map(f64::from).collect();
    if reversed {
        ground_m.reverse();
    }
    let color = linear(CONCRETE, 1.0);
    let cuts = building.cuts();
    let grounds: Vec<(f64, f64)> = linked(&ground_m).collect();
    for (wall, ((from, to), (left_m, right_m))) in linked(corners).zip(grounds).enumerate() {
        let long_m = hypot(to.0 - from.0, to.1 - from.1);
        if long_m < 0.3 || cuts.contains(&wall) {
            continue;
        }
        let along = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
        let out = (along.1, -along.0);
        let at = |along_m: f64, up_m: f64, out_m: f64| {
            site.world(
                from.0 + along.0 * along_m + out.0 * out_m,
                from.1 + along.1 * along_m + out.1 * out_m,
                up_m,
            )
        };
        let here: Vec<Hole> = holes
            .iter()
            .filter(|(own, _)| *own == wall)
            .map(|(_, hole)| *hole)
            .collect();
        let steps = ((right_m - left_m).abs() / FOUNDATION_STEP_M)
            .ceil()
            .min((long_m / FOUNDATION_LONG_M).floor())
            .max(1.0) as usize;
        let ground = |share: f64| left_m + (right_m - left_m) * share;
        for step in 0..steps {
            let shares = [step, step + 1].map(|step| step as f64 / steps as f64);
            let (low_m, high_m) = (
                ground(shares[0]).min(ground(shares[1])),
                ground(shares[0]).max(ground(shares[1])),
            );
            let top_m = (high_m + FOUNDATION_OVER_M).min(f64::from(building.height_m));
            let foot_m = low_m - FOUNDATION_OVER_M;
            let (start, end) = (long_m * shares[0], long_m * shares[1]);
            let is_open =
                |hole: &Hole| hole.0 < end && start < hole.1 && hole.2 < top_m && foot_m < hole.3;
            if here.iter().any(is_open) {
                continue;
            }
            let (start, end) = (
                if step == 0 {
                    start - FOUNDATION_OUT_M
                } else {
                    start
                },
                if step + 1 == steps {
                    end + FOUNDATION_OUT_M
                } else {
                    end
                },
            );
            let front = FOUNDATION_OUT_M;
            mesh.quad(
                [
                    at(start, foot_m, front),
                    at(end, foot_m, front),
                    at(end, top_m, front),
                    at(start, top_m, front),
                ],
                color,
            );
            mesh.quad(
                [
                    at(start, top_m, front),
                    at(end, top_m, front),
                    at(end, top_m, 0.0),
                    at(start, top_m, 0.0),
                ],
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{buildings_mesh_as, buildings_solid};
    use crate::tile::GeoPoint;
    use ow_geo::{Geodetic, TileId};

    /// A hillside that falls 4 m to the north with houses of 12 m by 9 m on it, a street to
    /// the south of them.
    fn hillside(houses: usize) -> BuiltTile {
        let first = GeoPoint::new(-118.49, 34.02);
        let id = TileId::containing(
            15,
            first.latitude_deg.to_radians(),
            first.longitude_deg.to_radians(),
        );
        let point = |east: f64, north: f64| {
            GeoPoint::new(
                first.longitude_deg + east / 92_400.0,
                first.latitude_deg + north / 110_900.0,
            )
        };
        let mut tile = BuiltTile::empty(id);
        for house in 0..houses {
            let west = house as f64 * 25.0;
            tile.buildings.push(Building {
                footprint: vec![
                    point(west, 0.0),
                    point(west + 12.0, 0.0),
                    point(west + 12.0, 9.0),
                    point(west, 9.0),
                ],
                base_m: 20.0,
                height_m: 7.5,
                roof: Roof::Flat,
                roof_height_m: 0.0,
                wall_color: [200, 190, 170],
                roof_color: [120, 110, 100],
                purpose: Purpose::House,
                style: crate::style::Style::MidCentury,
                ground_m: vec![4.0, 4.0, 0.0, 0.0],
                courts: Vec::new(),
                stilts: None,
            });
        }
        tile
    }

    #[test]
    fn some_houses_on_a_steep_slope_stand_on_stilts_with_a_deck() {
        let before = hillside(16);
        let mut tile = before.clone();
        stand_on_stilts(&mut tile);
        let raised: Vec<usize> = (0..16)
            .filter(|at| tile.buildings[*at].stilts.is_some())
            .collect();
        assert!((3..16).contains(&raised.len()), "{raised:?}");
        for index in raised.iter().copied() {
            let (old, new) = (&before.buildings[index], &tile.buildings[index]);
            // Its roof and its floor are where they were.
            assert!((old.base_m + old.height_m - new.base_m - new.height_m).abs() < 0.01);
            let floor_m = |it: &Building| f64::from(it.base_m) + it.highest_ground_m();
            assert!((floor_m(old) - floor_m(new)).abs() < 0.01);
            let stilts = new.stilts.as_ref().unwrap();
            assert_eq!(stilts.deck, Some(2));
            assert!(stilts.under_m[2] > 3.0 && stilts.under_m[0] < 0.01);
        }
        // And a file keeps them.
        let back = BuiltTile::decode(&tile.encode()).unwrap();
        for (old, new) in tile.buildings.iter().zip(&back.buildings) {
            assert_eq!(old.stilts.is_some(), new.stilts.is_some());
            if let (Some(old), Some(new)) = (&old.stilts, &new.stilts) {
                assert_eq!(old.deck, new.deck);
                let pairs = old.under_m.iter().zip(&new.under_m);
                assert!(pairs.into_iter().all(|(a, b)| (a - b).abs() < 0.06));
            }
        }
        // Twice is as good as once.
        let once = tile.clone();
        stand_on_stilts(&mut tile);
        assert_eq!(tile, once);
    }

    #[test]
    fn there_is_room_under_a_house_on_stilts() {
        let mut tile = hillside(16);
        stand_on_stilts(&mut tile);
        let index = (0..16)
            .find(|at| tile.buildings[*at].stilts.is_some())
            .unwrap();
        tile.buildings = vec![tile.buildings[index].clone()];
        let building = &tile.buildings[0];
        let site = Site::at(building.footprint[0], 0.0);
        let solid = buildings_solid(&tile, &|_| 0);
        // Somebody who walks in under it from the north meets no wall at 1.5 m over the
        // ground between two posts, and has the underside over them.
        let crosses = |from: Plan, to: Plan, height_m: f64| {
            solid.indices.chunks(3).any(|face| {
                let at = |index: u32| {
                    let [x, y, z] = solid.positions[index as usize].map(f64::from);
                    let place = Geodetic::from_ecef(solid.center + ow_math::DVec3::new(x, y, z));
                    let (east, north, _) = site.local(
                        GeoPoint::new(
                            place.longitude_rad.to_degrees(),
                            place.latitude_rad.to_degrees(),
                        ),
                        0.0,
                    );
                    (east, north, place.height_m)
                };
                let face = [at(face[0]), at(face[1]), at(face[2])];
                let (low, high) = face.iter().fold((f64::MAX, f64::MIN), |(l, h), it| {
                    (l.min(it.2), h.max(it.2))
                });
                let is_wall = high - low > 1.0 && low < height_m && high > height_m;
                let (west, east) = face.iter().fold((f64::MAX, f64::MIN), |(l, h), it| {
                    (l.min(it.0), h.max(it.0))
                });
                let (south, north) = face.iter().fold((f64::MAX, f64::MIN), |(l, h), it| {
                    (l.min(it.1), h.max(it.1))
                });
                is_wall
                    && west <= from.0
                    && east >= from.0
                    && south <= from.1.max(to.1)
                    && north >= from.1.min(to.1)
            })
        };
        // 6 m along is where a post is in a wall of 12 m with four spans; 4.5 m is between two.
        assert!(!crosses((4.5, 8.0), (4.5, 12.0), 21.0));
        assert!(crosses((4.5, 8.5), (4.5, 9.5), 25.5));
        let drawn = buildings_mesh_as(&tile, &|_| 0);
        assert!(drawn.triangle_count() > 100);
    }

    #[test]
    fn a_passage_over_a_street_has_posts_at_its_corners_alone() {
        let mut tile = hillside(1);
        let building = &mut tile.buildings[0];
        building.base_m = 25.0;
        building.ground_m = vec![0.0; 4];
        building.stilts = Some(Stilts {
            under_m: vec![5.0; 4],
            deck: None,
        });
        assert!(building.stilts.as_ref().unwrap().goes_over());
        let site = Site::at(building.footprint[0], 0.0);
        for mesh in [
            buildings_solid(&tile, &|_| 0),
            buildings_mesh_as(&tile, &|_| 0),
        ] {
            let mut lowest_m = f64::MAX;
            for position in &mesh.positions {
                let [x, y, z] = position.map(f64::from);
                let place = Geodetic::from_ecef(mesh.center + ow_math::DVec3::new(x, y, z));
                let at = GeoPoint::new(
                    place.longitude_rad.to_degrees(),
                    place.latitude_rad.to_degrees(),
                );
                let (east, north, _) = site.local(at, 0.0);
                lowest_m = lowest_m.min(place.height_m);
                let off_m = east.min(12.0 - east).max(north.min(9.0 - north));
                assert!(place.height_m > 24.0 || off_m < 1.0, "{east} {north}");
            }
            assert!(lowest_m < 21.0, "{lowest_m}");
        }
    }

    #[test]
    fn a_house_with_its_garage_down_the_hill_stays_on_the_ground() {
        use crate::tile::{Road, RoadKind, RoadPoint};
        let mut tile = hillside(16);
        let point = |east: f64| RoadPoint {
            point: GeoPoint::new(-118.49 + east / 92_400.0, 34.02 + 18.0 / 110_900.0),
            height_m: 20.0,
        };
        tile.roads.push(Road {
            points: vec![point(-20.0), point(440.0)],
            width_m: 7.5,
            kind: RoadKind::Residential,
            ..Road::default()
        });
        stand_on_stilts(&mut tile);
        assert!(tile.buildings.iter().all(|it| it.stilts.is_none()));
    }

    #[test]
    fn a_foundation_goes_down_a_hill_in_steps() {
        let tile = hillside(1);
        let building = &tile.buildings[0];
        let site = Site::at(building.footprint[0], 20.0);
        let corners = local_corners(building, &site);
        let mut mesh = BuiltMesh::new(&tile);
        add_foundation(&mut mesh, &site, building, (&corners, false), &[]);
        // Seven steps down each side of 9 m, and one before each level wall.
        assert_eq!(mesh.triangle_count(), (7 + 7 + 1 + 1) * 4);
    }

    #[test]
    fn a_house_on_stilts_falls_onto_the_hill_and_is_moved_with_walls_to_the_ground() {
        let mut tile = hillside(16);
        stand_on_stilts(&mut tile);
        let index = (0..16)
            .find(|at| tile.buildings[*at].stilts.is_some())
            .unwrap();
        tile.buildings = vec![tile.buildings[index].clone()];
        let lowest_m = |mesh: &BuiltMesh| {
            let height = |at: &[f32; 3]| {
                let [x, y, z] = at.map(f64::from);
                Geodetic::from_ecef(mesh.center + ow_math::DVec3::new(x, y, z)).height_m
            };
            mesh.positions.iter().map(height).fold(f64::MAX, f64::min)
        };
        // Its base is at 23.6 m and the foot of the hill at 20 m: the rubble lies down there.
        let heap = crate::mesh::building_mesh(&tile, 0, 1 << crate::ruin::FALLEN);
        assert!(heap.triangle_count() > 0 && lowest_m(&heap) < 21.5);
        let whole = tile.buildings[0].grounded();
        assert!((whole.base_m - 20.0).abs() < 0.1 && (whole.height_m - 7.5).abs() < 0.1);
        let (shell, _) = crate::Shell::of(&tile.buildings, &[], 0).unwrap();
        assert!((shell.height_m - 7.5).abs() < 0.1);
    }
}
