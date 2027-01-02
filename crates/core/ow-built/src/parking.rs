//! Places to park at the kerb.
//!
//! The map does not say where cars are parked, so places are laid out where
//! a street would have them: nose to tail along both sides of a residential
//! street, clear of its corners, side roads, shop doors, trees and lights. Everybody who
//! holds the same tile works out the same places, each with the same number.

use crate::car_park::bays_to_park_in;
use crate::hall::Hall;
use crate::lights::{Clear, STREET_LIGHTS_FROM_LEVEL, street_lights_in, within_of_stretch};
use crate::mesh::door_of;
use crate::street_room::StreetRoom;
use crate::tile::{BuiltTile, GeoPoint, Road, RoadKind};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{hypot, shorter_2d};
use std::sync::Arc;

/// The length and width of the car a place has room for, in metres.
pub const PARKED_CAR_M: (f64, f64) = (4.6, 1.9);
/// How far past the edge of the road the middle of a parked car is, in
/// metres: its side is at the edge, so that traffic has the road.
const BESIDE_ROAD_M: f64 = 1.05;
/// How wide a road for more than its residents is at least for a truck to stand on it, and how
/// far in from its edge the middle of the truck is, in metres.
const LOADS_ON_FROM_M: f64 = 6.5;
const TRUCK_HALF_WIDE_M: f64 = 1.3;
/// The spacing of the places, in metres.
pub(crate) const EVERY_M: f64 = 6.5;
/// How much of each end of a road is left clear, in metres, so that drivers
/// see round the corner.
pub(crate) const CLEAR_OF_ENDS_M: f64 = 9.0;
/// The nearest either end of a parked car's middle line is to the edge of its
/// own road, in metres.
const CLEAR_OF_BEND_M: f64 = 0.7;
/// The nearest the middle line of a parked car is to the edge of another
/// road, to a tree's trunk and to a street light, in metres.
const CLEAR_OF_ROADS_M: f64 = 1.6;
const CLEAR_OF_TREES_M: f64 = 1.6;
const CLEAR_OF_LIGHTS_M: f64 = 1.3;

/// How far straight out from a shop's door the way is kept clear, and how
/// near it a parked car's middle line may come, in metres.
const CLEAR_WAY_OUT_M: f64 = 14.0;
const CLEAR_OF_WAY_M: f64 = 2.2;
/// The same before a fire station, whose engines turn there: how far out, and how far to either
/// side of its door the lines are along which nobody parks, in metres.
const ENGINES_WAY_OUT_M: f64 = 26.0;
const ENGINES_ASIDE_M: [f64; 5] = [-8.0, -4.0, 0.0, 4.0, 8.0];

/// One place to park at the kerb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParkingPlace {
    /// Its number in its tile. Numbers go up along the list, but some are
    /// left out where a car would have stood in the way.
    pub number: u32,
    /// Where the middle of the car is.
    pub point: GeoPoint,
    /// The height of the road there, in metres above the ellipsoid.
    pub base_m: f32,
    /// The compass direction a car parked there faces, in radians clockwise
    /// from north: the way the traffic beside it goes.
    pub heading_rad: f64,
    /// How steeply the road climbs that way, in metres up for each metre
    /// along.
    pub climb: f64,
    /// Whether it is on a floor of a garage off the ground, whose height `base_m` is.
    pub on_floor: bool,
}

/// What a tile holds that nobody may park against: its roads, trees,
/// buildings, street lights and the ways out of its shops. With it are the places of its car
/// parks, which take a while to find.
pub struct ParkingRoom {
    frame: LocalFrame,
    clear: Arc<Clear>,
    /// Its street lights, from west to east.
    lights: Vec<(f64, f64)>,
    /// From each shop's door straight out.
    ways_out: Vec<((f64, f64), (f64, f64))>,
    /// The places in its car parks.
    bays: Vec<ParkingPlace>,
}

/// A point as metres east and north in a frame.
fn local(frame: &LocalFrame, point: GeoPoint) -> (f64, f64) {
    let at = frame
        .to_local(Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, 0.0).to_ecef());
    (at.x, -at.z)
}

impl ParkingRoom {
    /// The room a tile leaves.
    pub fn new(tile: &BuiltTile) -> Self {
        Self::within(tile, &StreetRoom::default())
    }

    /// The room a tile leaves, with what is known of its streets.
    pub fn within(tile: &BuiltTile, room: &StreetRoom) -> Self {
        let frame = LocalFrame::at(tile.id.bounds().center());
        let here = |point: GeoPoint| local(&frame, point);
        let clear = Arc::clone(room.clear(tile));
        let mut bays = if tile.id.level >= STREET_LIGHTS_FROM_LEVEL {
            bays_to_park_in(tile, &clear)
        } else {
            Vec::new()
        };
        let lights = street_lights_in(tile, room);
        let mut lights: Vec<(f64, f64)> = lights.iter().map(|light| here(light.point)).collect();
        lights.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut ways_out = Vec::new();
        for place in &tile.places {
            let Some(door) = door_of(tile, place) else {
                continue;
            };
            let is_station = Hall::of_kind(place.kind) == Some(Hall::FireStation);
            let (asides, out_m): (&[f64], f64) = if is_station {
                (&ENGINES_ASIDE_M, ENGINES_WAY_OUT_M)
            } else {
                (&[0.0], CLEAR_WAY_OUT_M)
            };
            let at = here(door.point);
            let (sin, cos) = door.inward_rad.sin_cos();
            let first = ways_out.len();
            ways_out.extend(asides.iter().map(|aside_m| {
                let from = (at.0 + cos * aside_m, at.1 - sin * aside_m);
                (from, (from.0 - sin * out_m, from.1 - cos * out_m))
            }));
            if is_station {
                let ways = ways_out.get(first..).unwrap_or_default();
                bays.retain(|bay: &ParkingPlace| {
                    let spot = here(bay.point);
                    let mut ways = ways.iter();
                    ways.all(|(door, out)| !within_of_stretch(spot, *door, *out, CLEAR_OF_WAY_M))
                });
            }
        }
        Self {
            clear,
            bays,
            lights,
            ways_out,
            frame,
        }
    }

    /// Whether a place of a neighbouring tile is clear of everything in
    /// this one.
    pub fn leaves(&self, place: &ParkingPlace) -> bool {
        self.fits(local(&self.frame, place.point), place.heading_rad, None)
    }

    /// Whether a car fits with its middle at a place in the tile's frame.
    /// The road with the number `beside`, which it is parked on, may come
    /// nearer than others, as it does where it bends.
    fn fits(&self, at: (f64, f64), heading_rad: f64, beside: Option<usize>) -> bool {
        self.has_room(at, heading_rad, beside, true)
    }

    /// The same, for what stands on that road if it is not `off_road`.
    fn has_room(
        &self,
        at: (f64, f64),
        heading_rad: f64,
        beside: Option<usize>,
        off_road: bool,
    ) -> bool {
        [-0.5, 0.0, 0.5].into_iter().all(|share| {
            let end_m = share * PARKED_CAR_M.0;
            let spot = (
                at.0 + heading_rad.sin() * end_m,
                at.1 + heading_rad.cos() * end_m,
            );
            self.clear
                .with_room(spot, beside, CLEAR_OF_ROADS_M, CLEAR_OF_TREES_M)
                && (!off_road
                    || beside.is_none()
                    || self
                        .clear
                        .with_room(spot, None, CLEAR_OF_BEND_M, CLEAR_OF_TREES_M))
                && self
                    .ways_out
                    .iter()
                    .all(|(door, out)| !within_of_stretch(spot, *door, *out, CLEAR_OF_WAY_M))
                && !self.is_by_light(spot)
        })
    }

    fn is_by_light(&self, at: (f64, f64)) -> bool {
        let first = self
            .lights
            .partition_point(|light| light.0 < at.0 - CLEAR_OF_LIGHTS_M);
        self.lights
            .iter()
            .skip(first)
            .take_while(|light| light.0 <= at.0 + CLEAR_OF_LIGHTS_M)
            .any(|light| shorter_2d(light.0 - at.0, light.1 - at.1, CLEAR_OF_LIGHTS_M))
    }
}

/// The places to park at the kerbs of a tile's residential streets and in its car parks, given
/// the room the tile leaves. What stands just over the edge in the next
/// tile is not looked at: ask that tile's [`ParkingRoom`] too. Only the
/// places whose numbers are `wanted` are worked out, which saves most of the
/// work when few are.
pub fn parking_places(
    tile: &BuiltTile,
    room: &ParkingRoom,
    wanted: impl Fn(u32) -> bool,
) -> Vec<ParkingPlace> {
    let mut places = Vec::new();
    let asked = |_: (usize, bool), number: u32, _: f64, _: (f64, f64)| wanted(number);
    kerb_places(tile, room, asked, |place, _| places.push(place));
    let bays = room.bays.iter().filter(|bay| wanted(bay.number));
    places.extend(bays.copied());
    places
}

/// The places to park at one kerb: beside the road with the number `road` in its tile, on
/// the right of the way its line runs if `forward`, else on the left. Only those whose
/// middle is from `from_m` to `to_m` metres along that line are worked out. Each comes with
/// how far along it is, in metres.
pub fn parking_places_beside(
    tile: &BuiltTile,
    room: &ParkingRoom,
    (road, forward): (usize, bool),
    (from_m, to_m): (f64, f64),
) -> Vec<(ParkingPlace, f64)> {
    let mut places = Vec::new();
    let is_there = |(of, runs_on): (usize, bool), _: u32, along_m: f64, _: (f64, f64)| {
        (of, runs_on) == (road, forward) && (from_m..=to_m).contains(&along_m)
    };
    kerb_places(tile, room, is_there, |place, along_m| {
        places.push((place, along_m));
    });
    places
}

/// The places to park at the kerbs of a tile's residential streets whose middles are at most
/// `within_m` metres from a point. Only those are worked out.
pub fn parking_places_near(
    tile: &BuiltTile,
    room: &ParkingRoom,
    point: GeoPoint,
    within_m: f64,
) -> Vec<ParkingPlace> {
    let mut places = Vec::new();
    let near = local(&room.frame, point);
    let is_near = |_: (usize, bool), _: u32, _: f64, at: (f64, f64)| {
        shorter_2d(at.0 - near.0, at.1 - near.1, within_m)
    };
    kerb_places(tile, room, is_near, |place, _| places.push(place));
    places
}

/// Where a truck can stand for a while to be unloaded, at most `within_m` metres from a point: at
/// the kerbs of the streets people live in, as [`parking_places_near`] has them, and in the
/// outer lane of a busier road, whose drivers go round it.
pub fn loading_places_near(
    tile: &BuiltTile,
    room: &ParkingRoom,
    point: GeoPoint,
    within_m: f64,
) -> Vec<ParkingPlace> {
    let mut places = parking_places_near(tile, room, point, within_m);
    let near = local(&room.frame, point);
    let is_near = |_: (usize, bool), _: u32, _: f64, at: (f64, f64)| {
        shorter_2d(at.0 - near.0, at.1 - near.1, within_m)
    };
    let in_lane = |road: &Road| {
        let has_room = matches!(road.kind, RoadKind::Major | RoadKind::Minor)
            && f64::from(road.width_m) >= LOADS_ON_FROM_M;
        has_room.then(|| f64::from(road.width_m) * 0.5 - TRUCK_HALF_WIDE_M)
    };
    places_along(tile, room, (&in_lane, false), is_near, |place, _| {
        places.push(place);
    });
    places
}

/// How far from the middle of a road `width_m` metres wide the middle of a car parked at its
/// kerb is, in metres.
pub fn parked_out_m(width_m: f64) -> f64 {
    width_m * 0.5 + BESIDE_ROAD_M
}

/// Works out the places at the kerbs of a tile's streets that are `wanted`, which is asked
/// with the road and whether the place is on the right of the way its line runs, the place's
/// number, how far along the line it is, and where it is east and north of the middle of the
/// room's frame, in metres. Each that has room is given to
/// `found` with how far along it is.
fn kerb_places(
    tile: &BuiltTile,
    room: &ParkingRoom,
    wanted: impl Fn((usize, bool), u32, f64, (f64, f64)) -> bool,
    found: impl FnMut(ParkingPlace, f64),
) {
    let at_kerb = |road: &Road| {
        (road.kind == RoadKind::Residential).then(|| parked_out_m(f64::from(road.width_m)))
    };
    places_along(tile, room, (&at_kerb, true), wanted, found);
}

/// How far from the middle of a road something stands, in metres, if it stands by it at all.
type OutOf<'a> = &'a dyn Fn(&Road) -> Option<f64>;

/// The same for the roads that `out_of` has a distance for: how far from the middle of the road
/// the middle of whatever stands there is, in metres. `off_road` is whether that is beside the
/// road and not on it.
fn places_along(
    tile: &BuiltTile,
    room: &ParkingRoom,
    (out_of, off_road): (OutOf<'_>, bool),
    wanted: impl Fn((usize, bool), u32, f64, (f64, f64)) -> bool,
    mut found: impl FnMut(ParkingPlace, f64),
) {
    if tile.id.level < STREET_LIGHTS_FROM_LEVEL {
        return;
    }
    let mut number = 0;
    for (road_number, road) in tile.roads.iter().enumerate() {
        let Some(out_m) = out_of(road) else {
            continue;
        };
        let line: Vec<((f64, f64), f64)> = road
            .points
            .iter()
            .map(|point| (local(&room.frame, point.point), f64::from(point.height_m)))
            .collect();
        let stretch_m = |pair: &[((f64, f64), f64)]| match pair {
            [(a, _), (b, _)] => hypot(b.0 - a.0, b.1 - a.1),
            _ => 0.0,
        };
        let length_m: f64 = line.windows(2).map(stretch_m).sum();
        let mut next_m = CLEAR_OF_ENDS_M + PARKED_CAR_M.0 * 0.5;
        let last_m = length_m - next_m;
        let mut passed_m = 0.0;
        for (stretch, pair) in line.windows(2).enumerate() {
            let [(a, from_m), (b, to_m)] = pair else {
                continue;
            };
            let this_m = stretch_m(pair);
            if this_m <= 0.0 {
                continue;
            }
            let way = ((b.0 - a.0) / this_m, (b.1 - a.1) / this_m);
            while next_m <= (passed_m + this_m).min(last_m) {
                let along_m = next_m - passed_m;
                let on = (a.0 + way.0 * along_m, a.1 + way.1 * along_m);
                // To the right of the way the road runs and facing that
                // way, then to its left and facing back.
                for side in [1.0, -1.0] {
                    let faces = (way.0 * side, way.1 * side);
                    let at = (on.0 + faces.1 * out_m, on.1 - faces.0 * out_m);
                    let this = number;
                    number += 1;
                    let heading_rad = faces.0.atan2(faces.1);
                    if !wanted((road_number, side > 0.0), this, next_m, at)
                        || !room.has_room(at, heading_rad, Some(road_number), off_road)
                    {
                        continue;
                    }
                    let point = Geodetic::from_ecef(
                        room.frame.to_world(ow_math::DVec3::new(at.0, 0.0, -at.1)),
                    );
                    let place = ParkingPlace {
                        number: this,
                        point: GeoPoint::new(
                            point.longitude_rad.to_degrees(),
                            point.latitude_rad.to_degrees(),
                        ),
                        base_m: road.surface_m(stretch, along_m / this_m, -out_m * side) as f32,
                        heading_rad,
                        climb: (to_m - from_m) / this_m * side,
                        on_floor: false,
                    };
                    found(place, next_m);
                }
                next_m += EVERY_M;
            }
            passed_m += this_m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lights::tests::street;
    use crate::{RoadPoint, Tree, TreeSpecies, street_lights};

    /// How far north of the middle of the test street a place is, in metres.
    fn north_m(place: &ParkingPlace) -> f64 {
        (place.point.latitude_deg - 34.0086) * 110_900.0
    }

    fn places_of(tile: &BuiltTile) -> Vec<ParkingPlace> {
        parking_places(tile, &ParkingRoom::new(tile), |_| true)
    }

    #[test]
    fn places_near_a_point_are_those_of_all_that_are_near_it() {
        let tile = street();
        let room = ParkingRoom::new(&tile);
        let all = places_of(&tile);
        let point = all[all.len() / 2].point;
        let near = parking_places_near(&tile, &room, point, 20.0);
        let of_all = all.iter().filter(|place| {
            let (a, b) = (local(&room.frame, place.point), local(&room.frame, point));
            hypot(a.0 - b.0, a.1 - b.1) < 20.0
        });
        assert!(near.len() > 4 && near.iter().eq(of_all), "{}", near.len());
    }

    #[test]
    fn trucks_are_unloaded_in_the_outer_lane_of_a_busy_road() {
        let mut tile = street();
        let point = places_of(&tile)[10].point;
        let near =
            |tile: &BuiltTile| loading_places_near(tile, &ParkingRoom::new(tile), point, 25.0);
        let at_kerb = near(&tile);
        let room = ParkingRoom::new(&tile);
        assert_eq!(at_kerb, parking_places_near(&tile, &room, point, 25.0));
        for road in &mut tile.roads {
            road.kind = RoadKind::Major;
        }
        let half_m = f64::from(tile.roads[0].width_m) * 0.5;
        let on_road = near(&tile);
        assert!(on_road.len() > 3, "{}", on_road.len());
        for place in &on_road {
            let out_m = north_m(place).abs();
            assert!((out_m - half_m + TRUCK_HALF_WIDE_M).abs() < 0.1, "{out_m}");
        }
        for road in &mut tile.roads {
            road.kind = RoadKind::Motorway;
        }
        assert!(near(&tile).is_empty());
    }

    #[test]
    fn nobody_parks_where_the_engines_of_a_fire_station_turn() {
        let places = |hall| {
            let mut tile = crate::hall::tests::town(hall, 3, (24.0, 18.0, 8.0));
            let first = tile.buildings[0].footprint[0];
            let at = |east_m: f64| RoadPoint {
                point: GeoPoint::new(
                    first.longitude_deg + east_m / 92_300.0,
                    first.latitude_deg - 14.0 / 110_900.0,
                ),
                height_m: 0.0,
            };
            tile.roads = vec![Road {
                points: vec![at(-60.0), at(84.0)],
                width_m: 8.0,
                kind: RoadKind::Residential,
                ..Road::default()
            }];
            tile.trees.clear();
            places_of(&tile).len()
        };
        let (gallery, station) = (places(Hall::Gallery), places(Hall::FireStation));
        assert!(station + 4 <= gallery, "{station} of {gallery}");
    }

    #[test]
    fn a_street_has_places_down_both_sides_facing_the_way_traffic_goes() {
        let places = places_of(&street());
        assert!(places.len() > 60, "{}", places.len());
        for place in &places {
            let north_m = north_m(place);
            assert!((north_m.abs() - 5.55).abs() < 0.1, "{place:?}");
            // Traffic keeps right: east on the south side, west on the north.
            assert!(
                place.heading_rad.sin() * north_m.signum() < -0.99,
                "{place:?}"
            );
            assert!(
                (place.climb + 0.01 * north_m.signum()).abs() < 1e-3,
                "{place:?}"
            );
        }
        let mut coarse = street();
        coarse.id = coarse.id.parent().unwrap();
        assert!(places_of(&coarse).is_empty());
    }

    #[test]
    fn nobody_parks_against_a_light_or_a_tree_or_across_a_side_street() {
        let mut tile = street();
        let whole = places_of(&tile);
        for light in street_lights(&tile) {
            for place in &whole {
                let (north, east) = (
                    (light.point.latitude_deg - place.point.latitude_deg) * 110_900.0,
                    (light.point.longitude_deg - place.point.longitude_deg) * 92_300.0,
                );
                assert!(
                    north.abs() > 1.2 || east.abs() > PARKED_CAR_M.0 * 0.5,
                    "{place:?} is against {light:?}"
                );
            }
        }
        tile.trees.push(Tree {
            point: whole[0].point,
            base_m: 12.0,
            height_m: 8.0,
            crown_radius_m: 2.0,
            species: TreeSpecies::Palm,
        });
        let at = |north_m: f64| RoadPoint {
            point: GeoPoint::new(-118.4986 + 200.0 / 92_300.0, 34.0086 + north_m / 110_900.0),
            height_m: 14.0,
        };
        tile.roads.push(Road {
            points: vec![at(0.0), at(80.0)],
            width_m: 6.0,
            kind: RoadKind::Service,
            ..Road::default()
        });
        let left = places_of(&tile);
        assert!(left.len() < whole.len() && left.iter().all(|place| whole.contains(place)));
        assert!(!left.contains(&whole[0]));
        for place in left.iter().filter(|place| north_m(place) > 0.0) {
            let east_m = (place.point.longitude_deg + 118.4986) * 92_300.0;
            assert!(
                (east_m - 200.0).abs() > 3.0 + PARKED_CAR_M.0 * 0.5,
                "{place:?}"
            );
        }
    }

    #[test]
    fn nobody_parks_across_a_shops_door() {
        let mut tile = street();
        let whole = places_of(&tile);
        // A shop on the north side with its door 100 m along the street.
        let shop = crate::tile::tests::sample();
        let corner = |east_m: f64, north_m: f64| {
            GeoPoint::new(-118.4986 + east_m / 92_300.0, 34.0086 + north_m / 110_900.0)
        };
        let mut building = shop.buildings[0].clone();
        building.footprint = vec![
            corner(90.0, 12.0),
            corner(110.0, 12.0),
            corner(110.0, 24.0),
            corner(90.0, 24.0),
        ];
        tile.buildings = vec![building];
        tile.places = vec![crate::Place {
            building: 0,
            edge: 0,
            along: 0.5,
            floor_m: 12.0,
            kind: 0,
            seed: 1,
            letting: Default::default(),
        }];
        let left = places_of(&tile);
        let across = |place: &&ParkingPlace| {
            let east_m = (place.point.longitude_deg + 118.4986) * 92_300.0;
            north_m(place) > 0.0 && (east_m - 100.0).abs() < 3.5
        };
        assert_eq!(whole.iter().filter(across).count(), 1);
        assert_eq!(left.iter().filter(across).count(), 0);
        assert!(whole.len() - left.len() <= 2);
        // The same when the shop is in the next tile and the street is not.
        tile.roads.clear();
        let room = ParkingRoom::new(&tile);
        let beside: Vec<_> = whole
            .iter()
            .copied()
            .filter(|place| room.leaves(place))
            .collect();
        assert_eq!(beside, left);
    }
}
