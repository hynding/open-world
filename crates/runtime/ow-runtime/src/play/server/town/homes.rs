//! People who come out of their houses when an ice cream truck stops near, go down the path
//! to the street, stand in line, and go back in.

use super::buskers::{Music, Stage, StageKind, is_in_building};
use super::{Person, Town, apart, is_by_a_car, offset};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_built::{BuiltTile, GeoPoint, front_paths};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::hypot;
use ow_session::ServerArea;

/// How far before their door somebody is first seen, in metres.
const BEFORE_DOOR_M: f64 = 0.7;
/// How much farther than a door may be from a truck the tile it is in is looked over, in
/// degrees.
const TILE_WITHIN_DEG: f64 = 0.0006;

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

impl Home {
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
            .built_tiles()
            .filter(|tile| is_round(tile, window.at))
            .flat_map(front_paths)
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
