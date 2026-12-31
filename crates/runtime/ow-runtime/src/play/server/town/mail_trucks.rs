//! Mail trucks: one stands at the kerb of the road along which a carrier walks with the mail.
//!
//! The map does not say where they stop. One stops where a car would be parked, near the middle
//! of the houses of the road, always in the same place, and no car is parked there.

use super::mail::carrier_of;
use super::market::solid_of;
use super::trucks::CLEAR_OF_CARS_M;
use super::{APPEAR_WITHIN_M, INDOORS_BEYOND_M, Town, VANISH_BEYOND_M};
use crate::mail_truck_mesh::MAIL_TRUCK_M;
use crate::play::GroundTiles;
use crate::play::server::traffic::car_transform;
use crate::spawn_replicated;
use ow_built::{ParkingRoom, parking_places};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, Vec3};
use ow_port_physics::{BodyId, PhysicsPort};
use ow_session::{Appearance, StandIn};
use std::collections::BTreeSet;

/// How far from the house in the middle it may stand, in metres.
const STANDS_WITHIN_M: f64 = 45.0;
/// How steeply the road may climb there, in metres up for each metre along.
const LEVEL_CLIMB: f64 = 0.1;
/// What it is painted.
const PAINT: [f32; 4] = [0.8, 0.81, 0.82, 1.0];

/// Where a mail truck stands while somebody brings the mail along a road.
pub(super) struct MailTruck {
    tile: TileId,
    /// The number of whoever comes with it.
    carrier: u64,
    /// Where it stands, on the ground.
    place: Geodetic,
    at: DVec3,
    /// The compass direction it faces, in radians, and how steeply the road climbs that way.
    heading_rad: f64,
    climb: f64,
    /// Whether a player has been near since it was last looked at.
    seen: bool,
    /// What shows it, and what makes it solid, while it is there.
    out: Option<(Entity, Option<BodyId>)>,
}

impl MailTruck {
    fn goes(&mut self, physics: &mut dyn PhysicsPort, world: &mut World) {
        if let Some((entity, solid)) = self.out.take() {
            world.despawn(entity);
            if let Some(body) = solid {
                let _ = physics.remove_body(body);
            }
        }
    }
}

impl Town {
    /// Where mail trucks and those of people who move house stop, whether or not they are
    /// there, in Earth-centred metres.
    pub(in crate::play::server) fn mail_truck_places(&self) -> impl Iterator<Item = DVec3> + '_ {
        let mail = self.mail_trucks.iter().map(|truck| truck.at);
        mail.chain(self.moving_truck_places())
    }

    /// Finds where the trucks stop in one tile with mail that has not been looked over yet.
    /// `rooms` say what room the tiles leave at their kerbs.
    pub(super) fn look_for_mail_trucks<'a>(
        &mut self,
        mut rooms: impl Iterator<Item = (TileId, &'a ParkingRoom)>,
        ground: &GroundTiles,
    ) {
        let mail = &mut self.mail;
        let Some((id, room)) = rooms.find(|(id, _)| {
            mail.get(id).is_some_and(|mail| !mail.has_trucks) && ground.has_ground_under(*id)
        }) else {
            return;
        };
        let (Some(mail), Some(tile)) = (
            mail.get_mut(&id),
            ground.built_tiles().find(|tile| tile.id == id),
        ) else {
            return;
        };
        mail.has_trucks = true;
        if mail.stops.is_empty() {
            return;
        }
        let places: Vec<_> = parking_places(tile, room, |_| true)
            .into_iter()
            .filter(|place| place.climb.abs() < LEVEL_CLIMB)
            .map(|place| {
                let (point, up_m) = (place.point, f64::from(place.base_m));
                let on = Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, up_m);
                (on, on.to_ecef(), place)
            })
            .collect();
        let roads: BTreeSet<u32> = mail.stops.iter().map(|stop| stop.road).collect();
        for road in roads {
            let stops: Vec<_> = mail.stops.iter().filter(|stop| stop.road == road).collect();
            let Some(house) = stops.get(stops.len() / 2) else {
                continue;
            };
            let gate = house.gate;
            let by = Geodetic::from_degrees(gate.latitude_deg, gate.longitude_deg, house.road_m);
            let by = by.to_ecef();
            let nearest = places
                .iter()
                .map(|(on, at, place)| (at.distance(by), on, at, place))
                .filter(|(away_m, ..)| *away_m < STANDS_WITHIN_M)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, on, at, place)) = nearest else {
                continue;
            };
            let height_m = ground.surface_m(on.latitude_rad, on.longitude_rad, on.height_m);
            self.mail_trucks.push(MailTruck {
                tile: id,
                carrier: carrier_of(id, road),
                place: Geodetic {
                    height_m: height_m.unwrap_or(on.height_m),
                    ..*on
                },
                at: *at,
                heading_rad: place.heading_rad,
                climb: place.climb,
                seen: false,
                out: None,
            });
        }
    }

    /// Has the trucks near `players` stand where they stop while somebody is out with the mail
    /// from them. Nobody sees them come or go. Returns where one came to, if any did.
    pub(super) fn set_mail_trucks_out(
        &mut self,
        players: &[DVec3],
        physics: &mut dyn PhysicsPort,
        world: &mut World,
    ) -> Option<Geodetic> {
        let mut came = None;
        let settled = &self.settled;
        self.mail_trucks.retain_mut(|truck| {
            let stays = settled.contains(&truck.tile);
            if !stays {
                truck.goes(physics, world);
            }
            stays
        });
        for truck in &mut self.mail_trucks {
            let away = players.iter().map(|player| player.distance(truck.at));
            let away_m = away.fold(f64::MAX, f64::min);
            let mut people = self.people.iter();
            let is_wanted =
                people.any(|person| person.id == truck.carrier && person.brings_any_mail());
            let known = truck.seen;
            let is_near = away_m < APPEAR_WITHIN_M;
            let unseen = away_m > INDOORS_BEYOND_M;
            if truck.out.is_some() {
                if away_m > VANISH_BEYOND_M || (!is_wanted && unseen) {
                    truck.goes(physics, world);
                }
                truck.seen = is_near;
                continue;
            }
            // A car that is still parked there leaves first.
            let mut cars = self.parked.iter().map(|car| car.to_ecef());
            if cars.any(|car| car.distance(truck.at) < CLEAR_OF_CARS_M) {
                continue;
            }
            truck.seen = is_near;
            if !is_wanted || !is_near || (known && !unseen) {
                continue;
            }
            let look = Appearance::Figure {
                kind: StandIn::MailTruck,
                size: MAIL_TRUCK_M,
                color: PAINT,
                ground_drop: 0.0,
                dents: ow_session::Dents::NONE,
            };
            let stands = car_transform(truck.place, truck.heading_rad, truck.climb.atan());
            let middle = Vec3::new(0.0, MAIL_TRUCK_M.y * 0.5, 0.0);
            let solid = [(middle, MAIL_TRUCK_M)];
            let solid = solid_of(physics, truck.place, truck.heading_rad, &solid);
            truck.out = Some((spawn_replicated(world, stands, look).0, solid));
            came = Some(truck.place);
        }
        came
    }
}
