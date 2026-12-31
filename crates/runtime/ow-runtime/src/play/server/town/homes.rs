//! People who come out of their houses when an ice cream truck stops near, go down the path
//! to the street, stand in line, and go back in.

use super::buskers::{Music, Stage, StageKind, is_in_building};
use super::{Person, Town, apart, is_by_a_car, offset};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_built::{Building, BuiltTile, GeoPoint};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};
use ow_session::ServerArea;

/// How far before their door somebody is first seen, in metres.
const BEFORE_DOOR_M: f64 = 0.7;
/// How much farther than a door may be from a truck the tile it is in is looked over, in
/// degrees.
const TILE_WITHIN_DEG: f64 = 0.0006;

/// How far from its door a corner of a house is at most, in degrees: some 60 m.
const CORNER_WITHIN_DEG: f64 = 0.0006;

/// The house somebody came out of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Home {
    /// Just outside its front door.
    door: Geodetic,
    /// Where its path comes to the street.
    gate: Geodetic,
    /// Which way they are bound, and how far they are.
    stage: Way,
}

/// How far somebody is on their way out and back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Way {
    /// Coming down the path.
    Out,
    /// In the street.
    Street,
    /// Going up the path again.
    Back,
    /// In the house.
    In,
}

/// A house whose people come and go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct House {
    pub(super) number: u64,
    /// The number of its building, which players' own programs know it by too.
    pub(super) building: u64,
    pub(super) home: Home,
    /// Where its path comes to the street, in Earth-centred metres.
    pub(super) gate: DVec3,
}

impl Home {
    pub(super) fn door(&self) -> Geodetic {
        self.door
    }

    pub(super) fn gate(&self) -> Geodetic {
        self.gate
    }

    /// Puts its door and the end of its path on the ground. Returns whether there is any.
    pub(super) fn stands_on(&mut self, ground: &GroundTiles) -> bool {
        for at in [&mut self.door, &mut self.gate] {
            let height = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
            let Some(height_m) = height else {
                return false;
            };
            at.height_m = height_m;
        }
        true
    }

    /// The house of somebody who stands at its door.
    pub(super) fn at_door(door: Geodetic, gate: Geodetic) -> Self {
        Self {
            door,
            gate,
            stage: Way::Back,
        }
    }

    /// The same for somebody who goes back in.
    pub(super) fn on_the_way_in(&self) -> Self {
        Self {
            stage: Way::Back,
            ..*self
        }
    }

    /// The same for somebody who is in the street before it.
    pub(super) fn in_the_street(&self) -> Self {
        Self {
            stage: Way::Street,
            ..*self
        }
    }

    /// Whether they are back in it.
    pub(super) fn is_in(&self) -> bool {
        self.stage == Way::In
    }
}

/// The number of a house, by where its door is.
pub(super) fn number_of(door: GeoPoint) -> u64 {
    let (north, east) = (door.latitude_deg * 1e6, door.longitude_deg * 1e6);
    ((north.round() as i64 as u64) << 32) ^ (east.round() as i64 as u64 & 0xffff_ffff)
}

/// Whether a tile holds houses near a place.
fn is_round(tile: &BuiltTile, at: Geodetic) -> bool {
    let bounds = tile.id.bounds();
    let (north, east) = (at.latitude_rad, at.longitude_rad);
    let within = TILE_WITHIN_DEG.to_radians();
    north > bounds.south_rad - within
        && north < bounds.north_rad + within
        && east > bounds.west_rad - within
        && east < bounds.east_rad + within
}

/// The building with a corner nearest a place, by its number in its tile, and how high it
/// stands, in metres.
fn nearest_building(tile: &BuiltTile, at: GeoPoint) -> Option<(u32, f64)> {
    let away = |point: &GeoPoint| {
        hypot(
            point.latitude_deg - at.latitude_deg,
            point.longitude_deg - at.longitude_deg,
        )
    };
    let is_near = |building: &&Building| {
        let corner = building.footprint.first();
        corner.is_some_and(|corner| away(corner) < CORNER_WITHIN_DEG)
    };
    let all = (0_u32..).zip(&tile.buildings);
    let near = all
        .filter(|(_, building)| is_near(building))
        .map(|(number, building)| {
            let corners = building.footprint.iter().map(away);
            (corners.fold(f64::MAX, f64::min), number, building.base_m)
        });
    near.min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, number, base_m)| (number, f64::from(base_m)))
}

/// Whether the house with a front door at a place still stands.
fn stands(ground: &GroundTiles, tile: &BuiltTile, door: GeoPoint) -> bool {
    nearest_building(tile, door).is_none_or(|(number, _)| !ground.has_fallen(tile.id, number))
}

impl Person {
    /// Has them come down the path of their house for `dt` seconds. Returns whether they are
    /// in the street.
    pub(super) fn comes_out(&mut self, dt: f64, ground: &GroundTiles, world: &mut World) -> bool {
        let Some(home) = self.home.filter(|home| home.stage == Way::Out) else {
            return true;
        };
        if self.go_toward(home.gate, dt, ground, world) {
            self.home = Some(Home {
                stage: Way::Street,
                ..home
            });
        }
        false
    }

    /// Has them go back to their house for `dt` seconds. Returns whether they are in.
    pub(super) fn goes_home(&mut self, dt: f64, ground: &GroundTiles, world: &mut World) -> bool {
        let Some(home) = self.home else {
            return true;
        };
        let (to, next) = match home.stage {
            // Whoever turns round on the path does not go to the street first.
            Way::Out | Way::Back => (home.door, Way::In),
            Way::Street => (home.gate, Way::Back),
            Way::In => return true,
        };
        if self.go_toward(to, dt, ground, world) {
            self.home = Some(Home {
                stage: next,
                ..home
            });
        }
        false
    }
}

impl Town {
    /// Notes the doors of the houses in a tile that has arrived, one tile at a time, and
    /// forgets those of tiles that have gone.
    pub(super) fn know_doors(&mut self, ground: &GroundTiles) {
        let settled = &self.settled;
        self.doors.retain(|tile, _| settled.contains(tile));
        let mut all = ground.built_worked();
        let new = all.find(|(tile, _)| !self.doors.contains_key(&tile.id));
        let Some((tile, worked)) = new else {
            return;
        };
        // How high the ground is there is seen to when somebody comes or goes.
        let houses = worked.paths.iter().copied();
        let houses = houses.filter_map(|(index, door, gate)| {
            if ground.has_fallen(tile.id, index) {
                return None;
            }
            let (_, base_m) = nearest_building(tile, door)?;
            let place_of = |point: GeoPoint| {
                Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, base_m)
            };
            let (wall, at_street) = (place_of(door), place_of(gate));
            let frame = LocalFrame::at(wall);
            let way = frame.to_local(at_street.to_ecef());
            let long_m = hypot(way.x, way.z);
            if long_m < BEFORE_DOOR_M {
                return None;
            }
            let share = BEFORE_DOOR_M / long_m;
            let before = offset(&frame, way.x * share, -way.z * share, base_m);
            Some(House {
                number: number_of(door),
                building: tile.buildings.get(index as usize)?.number(),
                home: Home {
                    door: before,
                    gate: at_street,
                    stage: Way::Out,
                },
                gate: at_street.to_ecef(),
            })
        });
        let houses = houses.collect();
        self.doors.insert(tile.id, houses);
    }

    /// Has people come out of the houses near an ice cream truck that has just begun to sell.
    pub(super) fn call_out(
        &mut self,
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let is_window = |stage: &&Stage| stage.kind == StageKind::IceCream;
        let windows: Vec<Stage> = self.sights.iter().filter(is_window).copied().collect();
        self.called_out
            .retain(|id| windows.iter().any(|window| window.id == *id));
        for window in windows {
            if self.called_out.contains(&window.id) {
                continue;
            }
            self.called_out.push(window.id);
            self.come_out_for(&window, ceded, ground, world);
        }
    }

    fn come_out_for(
        &mut self,
        window: &Stage,
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let rules = self.street;
        let place_of = |point: GeoPoint| {
            Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, window.at.height_m)
        };
        let mut houses: Vec<(f64, u64, Geodetic, Geodetic)> = ground
            .built_worked()
            .filter(|(tile, _)| is_round(tile, window.at))
            .flat_map(|(tile, worked)| {
                let paths = worked.paths.iter().map(|(_, door, gate)| (*door, *gate));
                paths.filter(|(door, _)| stands(ground, tile, *door))
            })
            .filter(|(door, _)| rules.comes_out(number_of(*door), window.id))
            .map(|(door, gate)| {
                let (at, gate) = (place_of(door), place_of(gate));
                (apart(at, window.at).0, number_of(door), at, gate)
            })
            .filter(|(away_m, _, _, gate)| {
                *away_m < rules.ice_cream_homes_within_m && window.is_before(*gate)
            })
            .collect();
        houses.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut taken: Vec<usize> = self
            .people
            .iter()
            .filter_map(|person| match person.music {
                Some(Music::Stops { to, place, .. }) if to == window.id => Some(place),
                _ => None,
            })
            .collect();
        for (_, id, wall, gate) in houses {
            if taken.len() as f64 >= rules.ice_cream_most {
                break;
            }
            let frame = LocalFrame::at(wall);
            let way = frame.to_local(gate.to_ecef());
            let (east, north) = (way.x, -way.z);
            let long_m = hypot(east, north);
            if long_m < BEFORE_DOOR_M || self.people.iter().any(|person| person.id == id) {
                continue;
            }
            let share = BEFORE_DOOR_M / long_m;
            let mut door = offset(&frame, east * share, north * share, wall.height_m);
            let height = ground.surface_m(door.latitude_rad, door.longitude_rad, door.height_m);
            let Some(height_m) = height else {
                continue;
            };
            door.height_m = height_m;
            let spot = (0..window.places())
                .filter(|place| !taken.contains(place))
                .map(|place| (place, window.spot(place)))
                .find(|(_, (at, _))| {
                    !is_in_building(ground, *at) && !is_by_a_car(&self.parked, *at)
                });
            let Some((place, spot)) = spot else {
                break;
            };
            if PlayServer::is_ceded(ceded, door.to_ecef()) {
                continue;
            }
            taken.push(place);
            let mut person = self.someone_at(id, door, east.atan2(north), world);
            person.home = Some(Home {
                door,
                gate,
                stage: Way::Out,
            });
            person.stand_on(ground);
            person.show(world);
            let for_s = rules.takes_s(id);
            person.music = Some(Music::stops(window, place, spot, for_s, 0));
            person.heard = Some(window.id);
            self.people.push(person);
            self.street_watch.came_out += 1;
        }
    }
}
