//! Roofs of solar panels on posts over the bays of car parks, which shade the cars under them.
//!
//! They stand over two rows of bays that meet head to head, with one line of posts where the
//! rows meet, so that no car has to drive round any. Which car parks have them follows from
//! where each is. A roof is a building of the tile like any other: it is solid, can be landed
//! on and comes down like one.

use crate::car_park::{BAY_M, Bay, Laid, clear_of, dot, each_area, left_of, point_at};
use crate::car_ramps::clear_piles;
use crate::mesh::{BuiltMesh, Piles, Site, linear, piles_under};
use crate::paint::Plan;
use crate::tile::{Building, BuiltTile, GeoPoint, PavedKind, Purpose, Roof};
use crate::{FittingKind, Style};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, length_2d, shorter_2d};
use std::collections::BTreeSet;

/// The share of the car parks with room for them that have such roofs, and the least a car
/// park is large that may, in square metres.
const SHARE: f64 = 0.45;
const LEAST_M2: f64 = 700.0;
/// Sets the draw apart from the others made from the same place.
const SALT: u64 = 0x7375_6e72_6f6f_6600;
/// The fewest and the most bays side by side under one roof, and how many more than the fewest
/// a longer row needs before it is shared out among more roofs.
const IN_A_ROW: (usize, usize) = (4, 12);
/// How far apart the heads of two rows may be that meet, in metres.
const MEET_M: f64 = 1.0;
/// How far a roof ends before the ends of the bays, and how far from the next, in metres.
const SHORT_M: f64 = 0.35;
/// How much room there is under it where the ground is highest, how thick it is, and how far
/// its posts go into the ground, in metres.
const UNDER_M: f64 = 2.9;
const THICK_M: f64 = 0.32;
const POST_DEEP_M: f64 = 0.4;
/// The most the ground may fall from one end of a roof to the other, in metres.
const FALLS_M: f64 = 1.4;
/// How far roads and the trunks of trees are from the bays under it, and lamps and signs, in
/// metres.
const FROM_ROADS_M: f64 = 0.3;
const FROM_TREES_M: f64 = 2.6;
const FROM_THINGS_M: f64 = 0.7;
/// How many bays there are from one post to the next, and half of how thick one is, in metres.
const BAYS_TO_A_POST: f64 = 3.0;
const POST_HALF_M: f64 = 0.14;
/// The colours of the steel at the edge and of the panels on top, as sRGB. No other roof has
/// this colour, and so it says what the roof is.
const STEEL: [u8; 3] = [198, 200, 203];
const PANELS: [u8; 3] = [21, 27, 47];
/// How long and wide a panel is, how wide the frame between two looks, and how far it stands
/// out over them, in metres.
const PANEL_M: Plan = (1.13, 1.95);
const FRAME_M: f64 = 0.045;
const FRAME_UP_M: f64 = 0.012;

/// Whether a building is a roof of solar panels over a car park.
pub(crate) fn is_sun_roof(building: &Building) -> bool {
    building.roof == Roof::Deck && building.roof_color == PANELS
}

/// What the deck of a building stands on: a line of posts down the middle of a roof of panels,
/// and rows of piles under any other. `corners` are those of its outline, counter-clockwise, in
/// metres.
pub(crate) fn piles_of(building: &Building, corners: &[Plan]) -> Option<Piles> {
    let deep_m = f64::from(building.roof_height_m);
    if !is_sun_roof(building) {
        let mut piles = piles_under(corners, deep_m)?;
        clear_piles(&mut piles.at, corners);
        return Some(piles);
    }
    let [a, b, c, d] = *corners else { return None };
    // The longer way of the two.
    let middle = |one: Plan, other: Plan| ((one.0 + other.0) * 0.5, (one.1 + other.1) * 0.5);
    let long = |from: Plan, to: Plan| length_2d(to.0 - from.0, to.1 - from.1);
    let (from, to) = if long(a, b) >= long(b, c) {
        (middle(d, a), middle(b, c))
    } else {
        (middle(a, b), middle(c, d))
    };
    let long_m = long(from, to);
    if deep_m <= 0.0 || long_m < 1.0 || !long_m.is_finite() {
        return None;
    }
    let along = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
    let apart_m = BAYS_TO_A_POST * BAY_M.0;
    let posts = (long_m / apart_m).round().max(2.0);
    let at = (0..posts as u32).map(|post| {
        let on_m = (f64::from(post) + 0.5) * long_m / posts;
        (from.0 + along.0 * on_m, from.1 + along.1 * on_m)
    });
    Some(Piles {
        along,
        half_m: POST_HALF_M,
        at: at.collect(),
    })
}

/// Draws the frames between the panels of a roof at `site`, whose top is `up_m` over it.
pub(crate) fn add_frames(mesh: &mut BuiltMesh, site: &Site, corners: &[Plan], up_m: f64) {
    let [a, b, c, d] = *corners else { return };
    let color = linear(STEEL, 1.0);
    let between = |from: Plan, to: Plan, share: f64| {
        (
            from.0 + (to.0 - from.0) * share,
            from.1 + (to.1 - from.1) * share,
        )
    };
    let world = |at: Plan| -> DVec3 { site.world(at.0, at.1, up_m + FRAME_UP_M) };
    // Lines from the side between the first two corners to the one across from it.
    let mut lines = |[a, b, c, d]: [Plan; 4], apart_m: f64| {
        let long_m = length_2d(b.0 - a.0, b.1 - a.1);
        let count = (long_m / apart_m).round().max(1.0);
        let half = FRAME_M * 0.5 / long_m.max(1.0);
        for line in 0..=count as u32 {
            let share = (f64::from(line) / count).clamp(half, 1.0 - half);
            let (low, high) = (share - half, share + half);
            let corners = [
                between(a, b, low),
                between(a, b, high),
                between(d, c, high),
                between(d, c, low),
            ];
            mesh.quad(corners.map(world), color);
        }
    };
    let is_long = length_2d(b.0 - a.0, b.1 - a.1) >= length_2d(c.0 - b.0, c.1 - b.1);
    let (first, second) = if is_long {
        (PANEL_M.0, PANEL_M.1)
    } else {
        (PANEL_M.1, PANEL_M.0)
    };
    lines([a, b, c, d], first);
    lines([b, c, d, a], second);
}

/// One row of bays, seen along the aisles.
struct Row {
    /// How far left the heads of its bays are, and to which side of that the bays lie, 1 or -1.
    head_m: f64,
    side: f64,
    /// Which bays it has, counted from the same place in every row.
    bays: BTreeSet<i64>,
}

fn rows_of(laid: &Laid<'_>, bays: &[Bay], from_m: f64) -> Vec<Row> {
    let left = left_of(laid.along);
    let mut rows: Vec<Row> = Vec::new();
    for bay in bays {
        let side = -dot(bay.inward, left).signum();
        let head_m = dot(bay.at, left) - side * BAY_M.1 * 0.5;
        let number = ((dot(bay.at, laid.along) - from_m) / BAY_M.0).round() as i64;
        let is_same = |row: &&mut Row| row.side == side && (row.head_m - head_m).abs() < 0.1;
        match rows.iter_mut().find(is_same) {
            Some(row) => {
                row.bays.insert(number);
            }
            None => rows.push(Row {
                head_m,
                side,
                bays: BTreeSet::from([number]),
            }),
        }
    }
    rows
}

/// The stretches of bays side by side, each by its first and how many there are, cut so that
/// none is longer than a roof.
fn stretches(bays: &BTreeSet<i64>) -> Vec<(i64, usize)> {
    let mut whole: Vec<(i64, usize)> = Vec::new();
    for bay in bays {
        match whole.last_mut() {
            Some((first, count)) if *first + *count as i64 == *bay => *count += 1,
            _ => whole.push((*bay, 1)),
        }
    }
    let mut cut = Vec::new();
    for (first, count) in whole.into_iter().filter(|(_, count)| *count >= IN_A_ROW.0) {
        let roofs = count.div_ceil(IN_A_ROW.1);
        let mut next = first;
        for roof in 0..roofs {
            let long = count * (roof + 1) / roofs - count * roof / roofs;
            cut.push((next, long));
            next += long as i64;
        }
    }
    cut
}

fn roofs_over(laid: &Laid<'_>, frame: &LocalFrame, bays: &[Bay]) -> Vec<Building> {
    let Some(first) = bays.first() else {
        return Vec::new();
    };
    let from_m = dot(first.at, laid.along);
    let rows = rows_of(laid, bays, from_m);
    let (ground_m, rise) = laid.plane();
    let mut roofs = Vec::new();
    for one in rows.iter().filter(|row| row.side > 0.0) {
        let meets = |other: &&Row| other.side < 0.0 && (other.head_m - one.head_m).abs() < MEET_M;
        let Some(other) = rows.iter().find(meets) else {
            continue;
        };
        let shared = one.bays.intersection(&other.bays).copied().collect();
        let (low_m, high_m) = (other.head_m - BAY_M.1, one.head_m + BAY_M.1);
        for (bay, count) in stretches(&shared) {
            let start_m = from_m + (bay as f64 - 0.5) * BAY_M.0 + SHORT_M;
            let end_m = from_m + (bay as f64 - 0.5 + count as f64) * BAY_M.0 - SHORT_M;
            let corners = [
                laid.plan(start_m, low_m + SHORT_M),
                laid.plan(end_m, low_m + SHORT_M),
                laid.plan(end_m, high_m - SHORT_M),
                laid.plan(start_m, high_m - SHORT_M),
            ];
            let heights = corners.map(|corner| ground_m + dot(rise, corner));
            let lowest_m = heights.into_iter().fold(f64::MAX, f64::min);
            let highest_m = heights.into_iter().fold(f64::MIN, f64::max);
            if highest_m - lowest_m > FALLS_M {
                continue;
            }
            let under_m = highest_m + UNDER_M;
            roofs.push(Building {
                footprint: corners.map(|corner| point_at(frame, corner)).to_vec(),
                base_m: under_m as f32,
                height_m: THICK_M as f32,
                roof: Roof::Deck,
                roof_height_m: (under_m - lowest_m + POST_DEEP_M) as f32,
                wall_color: STEEL,
                roof_color: PANELS,
                purpose: Purpose::Other,
                style: Style::Plain,
                ground_m: Vec::new(),
                courts: Vec::new(),
                stilts: None,
            });
        }
    }
    roofs
}

/// Whether a car park of this outline has such roofs.
fn has_roofs(outline: &[crate::tile::RoadPoint]) -> bool {
    outline.first().is_some_and(|corner| {
        let whole = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
        let at = whole(corner.point.latitude_deg).rotate_left(32);
        SeededRng::new(at ^ whole(corner.point.longitude_deg) ^ SALT).chance(SHARE)
    })
}

/// Puts roofs of solar panels over some of the car parks of a tile that has everything else in
/// it. Returns how many.
pub fn add_sun_roofs(tile: &mut BuiltTile) -> usize {
    let mut roofs = Vec::new();
    each_area(tile, &mut |_, laid, frame| {
        let is_large = ow_math::polygon::signed_area_m2(&laid.corners).abs() >= LEAST_M2;
        if laid.area.kind != PavedKind::CarPark || !is_large || !has_roofs(&laid.area.outline) {
            return;
        }
        let clear = clear_of(tile, frame);
        let local = |point: GeoPoint| {
            let at = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0);
            let at = frame.to_local(at.to_ecef());
            (at.x, -at.z)
        };
        let things = tile.standing.iter();
        let things: Vec<Plan> = things
            .filter(|thing| thing.kind != FittingKind::Helipad)
            .map(|thing| local(thing.point))
            .collect();
        let is_free = |at: Plan| {
            let near = |thing: &Plan| shorter_2d(thing.0 - at.0, thing.1 - at.1, FROM_THINGS_M);
            clear.with_room(at, None, FROM_ROADS_M, FROM_TREES_M) && !things.iter().any(near)
        };
        roofs.extend(roofs_over(laid, frame, &laid.bays(0, &is_free)));
    });
    let count = roofs.len();
    tile.buildings.extend(roofs);
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_park::tests::with_car_park;
    use crate::mesh::local_corners;
    use crate::parking::{ParkingRoom, parking_places};

    /// A car park 60 m by 40 m whose place has the draw come out for roofs.
    fn roofed() -> (BuiltTile, usize) {
        let mut tile = with_car_park(PavedKind::CarPark);
        for _ in 0..40 {
            let count = add_sun_roofs(&mut tile);
            if count > 0 {
                return (tile, count);
            }
            for corner in &mut tile.areas[0].outline {
                corner.point.latitude_deg += 1e-6;
            }
        }
        panic!("no car park has roofs");
    }

    /// How many places to park a tile has.
    fn places(tile: &BuiltTile) -> usize {
        parking_places(tile, &ParkingRoom::new(tile), |_| true).len()
    }

    #[test]
    fn a_roof_stands_over_two_rows_that_meet_and_cars_still_park_under_it() {
        let (tile, count) = roofed();
        assert!(count >= 2, "{count}");
        let bare = BuiltTile {
            buildings: Vec::new(),
            ..tile.clone()
        };
        assert_eq!(places(&tile), places(&bare));
        for roof in tile.buildings.iter().filter(|it| is_sun_roof(it)) {
            let site = Site::at(roof.footprint[0], f64::from(roof.base_m));
            let corners = local_corners(roof, &site);
            assert!(ow_math::polygon::signed_area_m2(&corners) > 60.0);
            let posts = piles_of(roof, &corners).unwrap();
            assert!(posts.at.len() >= 2);
            // In the middle of it, half the depth of two bays from either side.
            for post in &posts.at {
                let from_side = |from: Plan, to: Plan| {
                    let long_m = length_2d(to.0 - from.0, to.1 - from.1);
                    let way = ((to.0 - from.0) / long_m, (to.1 - from.1) / long_m);
                    dot((post.0 - from.0, post.1 - from.1), left_of(way))
                };
                assert!((from_side(corners[0], corners[1]) - 4.55).abs() < 0.5);
            }
            let room_m = f64::from(roof.roof_height_m) - POST_DEEP_M;
            assert!((UNDER_M - 1e-3..UNDER_M + FALLS_M).contains(&room_m));
        }
    }

    #[test]
    fn long_rows_are_shared_out_among_roofs_and_short_ones_have_none() {
        let bays = |ranges: &[std::ops::Range<i64>]| ranges.iter().cloned().flatten().collect();
        assert_eq!(stretches(&bays(&[0..3, 10..15])), [(10, 5)]);
        assert_eq!(
            stretches(&bays(&[(0..13), (13..25)])),
            [(0, 8), (8, 8), (16, 9)]
        );
    }

    #[test]
    fn the_frames_between_the_panels_lie_over_the_roof() {
        let (tile, _) = roofed();
        let roof = tile.buildings.iter().find(|it| is_sun_roof(it)).unwrap();
        let site = Site::at(roof.footprint[0], f64::from(roof.base_m));
        let mut mesh = BuiltMesh::new(&tile);
        add_frames(&mut mesh, &site, &local_corners(roof, &site), THICK_M);
        assert!((20..160).contains(&mesh.triangle_count()));
    }
}
