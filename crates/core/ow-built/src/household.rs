//! Where the people of a home are: on the couch, at the kitchen counter, before the bookcase or
//! in bed, and how they get there from the front door without walking through the furniture.

use crate::entrance::OpenDoors;
use crate::flats::Block;
use crate::glass::Walls;
use crate::home::Home;
use crate::interior::{Standing, standing};
use crate::mesh::{WALL_THICKNESS_M, is_reversed};
use crate::tile::BuiltTile;
use ow_math::polygon::holds_point;
use ow_math::{DVec3, hypot};
use ow_props::Prop;
use std::f64::consts::PI;

/// A place, or a way, in metres east and north.
type Plan = (f64, f64);

/// How far in from the front door whoever has come in stands, in metres.
const HUB_IN_M: f64 = 1.1;
/// How much room there is round somebody who walks, in metres.
const ROOM_M: f64 = 0.24;
/// How far apart the places are at which a way is looked at, in metres.
const LOOKED_AT_EVERY_M: f64 = 0.15;
/// How far apart the places are that a way may turn at, in metres.
const TURNS_EVERY_M: f64 = 0.8;
/// How high over the floor whoever lies in a bed is, sunk in a little, and how far from its
/// middle their feet are, in metres.
const BED_TOP_M: f64 = 0.45;
const FEET_M: f64 = 0.86;

/// What somebody does in a place of a home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HomeSpotKind {
    /// Sits on the couch.
    Couch,
    /// Stands at the counter of the kitchen.
    Kitchen,
    /// Stands before the bookcase.
    Bookcase,
    /// Stands before the wardrobe.
    Wardrobe,
    /// Lies in the bed.
    Bed,
}

/// A place in a home for one of its people.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeSpot {
    /// What they do there.
    pub kind: HomeSpotKind,
    /// Where their feet are, in Earth-centred metres.
    pub at: DVec3,
    /// The compass direction they look, in radians clockwise from north; for whoever lies, the
    /// way their feet point.
    pub heading_rad: f64,
    /// Which storey it is on: 0 is the one with the front door.
    pub level: usize,
    /// Where they turn on the way there from [`HomeInside::hub`], in Earth-centred metres. `None`
    /// where there is no short way, as on another storey.
    pub way: Option<Vec<DVec3>>,
}

/// What people find in a home whose front door stands open.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeInside {
    /// The middle of the doorway on the floor, in Earth-centred metres.
    pub door: DVec3,
    /// The compass direction that leads in by it, in radians clockwise from north.
    pub inward_rad: f64,
    /// The floor just inside, where whoever opens the door stands, in Earth-centred metres.
    pub hub: DVec3,
    /// The outline of the rooms, as east and north in metres from `door`, counter-clockwise.
    pub outline: Vec<(f64, f64)>,
    /// How high the ceiling over the top floor is above the doorway, in metres.
    pub high_m: f64,
    /// The places there are, those by the front door's floor first.
    pub spots: Vec<HomeSpot>,
    /// From the hall before the door of a flat out into the street, by where people turn, in
    /// Earth-centred metres. Nothing for a home with its door in the street.
    pub way_out: Vec<DVec3>,
}

fn compass_rad(way: Plan) -> f64 {
    way.0.atan2(way.1)
}

/// The floor that somebody has to keep off, in one storey.
struct Floor<'a> {
    outline: &'a [Plan],
    taken: Vec<Standing>,
}

impl Floor<'_> {
    /// Whether somebody can stand at a place, not counting the piece of a number.
    fn is_free(&self, at: Plan, but: Option<usize>) -> bool {
        let round = [(0.0, 0.0), (1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
        round.into_iter().all(|(x, y)| {
            let near = (at.0 + x * ROOM_M, at.1 + y * ROOM_M);
            let mut taken = self.taken.iter().enumerate();
            holds_point(self.outline, near)
                && !taken.any(|(index, piece)| Some(index) != but && holds_point(piece, near))
        })
    }

    /// Whether the straight way between two places is free.
    fn is_clear(&self, from: Plan, to: Plan, but: Option<usize>) -> bool {
        let long_m = hypot(to.0 - from.0, to.1 - from.1);
        let looks = (long_m / LOOKED_AT_EVERY_M).ceil().max(1.0) as u32;
        // Where they stand in the end is against the piece they use.
        (0..looks).all(|look| {
            let share = f64::from(look) / f64::from(looks);
            let at = (
                from.0 + (to.0 - from.0) * share,
                from.1 + (to.1 - from.1) * share,
            );
            self.is_free(at, but)
        })
    }

    /// Where to turn on the way from one place to another, if there is a way with one turn at
    /// most.
    fn way(&self, from: Plan, to: Plan, but: Option<usize>) -> Option<Vec<Plan>> {
        if self.is_clear(from, to, but) {
            return Some(Vec::new());
        }
        let bounds = |axis: fn(&Plan) -> f64| {
            let all = self.outline.iter().map(axis);
            all.fold((f64::INFINITY, f64::NEG_INFINITY), |range, at| {
                (range.0.min(at), range.1.max(at))
            })
        };
        let every = |(least, most): Plan| {
            let count = ((most - least) / TURNS_EVERY_M).ceil().max(0.0) as u32;
            (0..count).map(move |step| least + (f64::from(step) + 0.5) * TURNS_EVERY_M)
        };
        let mut turns: Vec<(f64, Plan)> = every(bounds(|at| at.0))
            .flat_map(|east| every(bounds(|at| at.1)).map(move |north| (east, north)))
            .map(|at| {
                let first_m = hypot(at.0 - from.0, at.1 - from.1);
                (first_m + hypot(to.0 - at.0, to.1 - at.1), at)
            })
            .collect();
        turns.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut turns = turns.into_iter().map(|(_, at)| at);
        let turn =
            turns.find(|at| self.is_clear(from, *at, None) && self.is_clear(*at, to, but))?;
        Some(vec![turn])
    }
}

/// What there is for people in a home of a tile whose record is `lost`. `None` for one that is
/// shut, and for a building that is no home.
///
/// In a building whose street door leads into a hall, `flat` is the number of the flat, and in all
/// others 0.
pub fn home_inside(tile: &BuiltTile, building: u32, lost: u64, flat: u8) -> Option<HomeInside> {
    let lost_walls = |_: u32| lost;
    let mut doors = OpenDoors::of(tile, &lost_walls);
    let house = tile.buildings.get(building as usize)?;
    let (site, corners, doorway) = doors.doorway(building)?;
    if doorway.hall.is_some() {
        return None;
    }
    let walls = Walls::of(house, &corners, is_reversed(house, &site), false);
    let block = Block::of(&walls, &corners, &doorway);
    let home = Home::behind(block.as_ref(), flat, || {
        Home::of(&walls, &corners, &doorway)
    })?;
    let way_out = block.map_or_else(Vec::new, |block| block.way_out(&site, flat));
    let (door, inward) = home.door();
    let hub = (door.0 + inward.0 * HUB_IN_M, door.1 + inward.1 * HUB_IN_M);
    let floor_m = home.levels.first()?.floor_m;
    let ceiling_m = home.levels.last()?.ceiling_m;
    let mut spots = Vec::new();
    for (index, level) in home.levels.iter().enumerate() {
        let (story, from, taken) = home.room(index);
        let room = (home.outline.as_slice(), from, taken.as_slice());
        let pieces: Vec<(Prop, Plan, Standing)> = standing(room, story, WALL_THICKNESS_M).collect();
        let floor = Floor {
            outline: &home.outline,
            taken: pieces
                .iter()
                .map(|(.., corners)| *corners)
                .chain(taken.iter().copied())
                .collect(),
        };
        for (number, (prop, (wide_m, deep_m), [back_at, end, _, front])) in
            pieces.iter().enumerate()
        {
            let along = ((end.0 - back_at.0) / wide_m, (end.1 - back_at.1) / wide_m);
            let out = (
                (front.0 - back_at.0) / deep_m,
                (front.1 - back_at.1) / deep_m,
            );
            let away = compass_rad(out);
            let toward = compass_rad((-out.0, -out.1));
            // How far across and out from its back corner somebody is, how high, and which way
            // they look, in metres and radians.
            let uses: &[(HomeSpotKind, f64, f64, f64, f64)] = match prop {
                Prop::Couch => &[
                    (
                        HomeSpotKind::Couch,
                        wide_m * 0.5 - 0.42,
                        deep_m * 0.5 + 0.05,
                        0.0,
                        away,
                    ),
                    (
                        HomeSpotKind::Couch,
                        wide_m * 0.5 + 0.42,
                        deep_m * 0.5 + 0.05,
                        0.0,
                        away,
                    ),
                ],
                Prop::Kitchen => &[(HomeSpotKind::Kitchen, 1.7, deep_m + 0.4, 0.0, toward)],
                Prop::Bookcase => &[(
                    HomeSpotKind::Bookcase,
                    wide_m * 0.5,
                    deep_m + 0.42,
                    0.0,
                    toward,
                )],
                Prop::Wardrobe => &[(
                    HomeSpotKind::Wardrobe,
                    wide_m * 0.5,
                    deep_m + 0.42,
                    0.0,
                    toward,
                )],
                Prop::Bed => &[(
                    HomeSpotKind::Bed,
                    wide_m * 0.5,
                    deep_m * 0.5 + FEET_M,
                    BED_TOP_M,
                    away,
                )],
                _ => &[],
            };
            for (kind, across_m, out_m, up_m, heading_rad) in uses {
                let at = (
                    back_at.0 + along.0 * across_m + out.0 * out_m,
                    back_at.1 + along.1 * across_m + out.1 * out_m,
                );
                let way = (index == 0)
                    .then(|| floor.way(hub, at, Some(number)))
                    .flatten();
                spots.push(HomeSpot {
                    kind: *kind,
                    at: site.world(at.0, at.1, level.floor_m + up_m),
                    heading_rad: heading_rad.rem_euclid(2.0 * PI),
                    level: index,
                    way: way.map(|way| {
                        let turns = way.into_iter();
                        turns
                            .map(|turn| site.world(turn.0, turn.1, level.floor_m))
                            .collect()
                    }),
                });
            }
        }
    }
    Some(HomeInside {
        door: site.world(door.0, door.1, floor_m),
        inward_rad: compass_rad(inward),
        hub: site.world(hub.0, hub.1, floor_m),
        outline: home
            .outline
            .iter()
            .map(|corner| (corner.0 - door.0, corner.1 - door.1))
            .collect(),
        high_m: ceiling_m - floor_m,
        spots,
        way_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entrance::tests::street;
    use crate::entrance::{door_steps, flat_doors, house_doors};
    use crate::home_rooms;
    use crate::mesh::OPEN_DOOR;
    use crate::tile::Purpose;
    use ow_geo::{Geodetic, LocalFrame};

    const OPEN: u64 = 1 << OPEN_DOOR;

    #[test]
    fn people_of_a_home_have_places_they_can_walk_to() {
        let tile = street();
        assert_eq!(home_inside(&tile, 0, 0, 0), None, "it is shut");
        let inside = home_inside(&tile, 0, OPEN, 0).unwrap();
        let frame = LocalFrame::at(Geodetic::from_ecef(inside.door));
        let holds = |at: DVec3| {
            let local = frame.to_local(at);
            holds_point(&inside.outline, (local.x, -local.z))
        };
        assert!(holds(inside.hub));
        let reached: Vec<_> = inside
            .spots
            .iter()
            .filter(|spot| spot.way.is_some())
            .collect();
        assert!(reached.len() >= 2, "{:?}", inside.spots);
        for spot in reached {
            assert!(holds(spot.at) && spot.level == 0, "{spot:?}");
            assert!(spot.way.iter().flatten().all(|turn| holds(*turn)));
        }
    }

    #[test]
    fn a_building_of_flats_has_one_flat_to_walk_into() {
        let mut tile = street();
        assert!(flat_doors(&tile).is_empty());
        // Too high for a house.
        tile.buildings[0].purpose = Purpose::Flats;
        tile.buildings[0].height_m = 12.0;
        assert!(house_doors(&tile).is_empty());
        let doors = flat_doors(&tile);
        assert_eq!(doors.len(), 1);
        assert!(doors[0].floor_m2 <= 120.0);
        assert_eq!(door_steps(OPEN), Some(0));
        let rooms = home_rooms(&tile, &|_| OPEN);
        assert_eq!(rooms.len(), 1, "the flats over it are not open: {rooms:?}");
        let inside = home_inside(&tile, 0, OPEN, 0).unwrap();
        assert!(!inside.spots.is_empty());
        let at = Geodetic::from_ecef(inside.door);
        assert!((at.height_m - doors[0].step_m).abs() < 0.1, "{at:?}");
        // Nobody walks into an office so.
        tile.buildings[0].purpose = Purpose::Office;
        assert!(flat_doors(&tile).is_empty() && home_inside(&tile, 0, OPEN, 0).is_none());
    }
}
