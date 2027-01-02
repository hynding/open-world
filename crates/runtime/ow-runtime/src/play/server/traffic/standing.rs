//! Fire engines and ambulances that stand in their station or before it until somebody needs them, and
//! drive out onto the road from there.

use super::bays::BayKey;
use super::emergency::{LEAST_FROM_BAY_M, LEAST_FROM_STATION_M, LaneKey, along_m_of};
use super::junctions::Turn;
use super::{
    CarShape, PutOut, Service, Shapes, Traffic, TrafficCar, car_body, car_transform, look_of,
    moved_aside, put_out, spawn_replicated, stood_on,
};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::DVec3;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_traffic::RoadClass;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::FRAC_PI_2;

/// How far from the middle of a road the station beside it is at least and at most, in metres.
const STATION_ASIDE_M: std::ops::Range<f64> = 3.0..60.0;
/// How far along the road from the point the map has for a station its cars stand, in metres,
/// and in what steps.
const ALONG_M: (i32, f64) = (9, 4.0);
/// How far from the kerb the front of one stands, in metres: past the pavement at the nearest,
/// and then in steps for as many times.
const FRONT_FROM_KERB_M: f64 = 2.6;
const BACK_M: (i32, f64) = (8, 1.5);
/// How far along the road it is when it has turned onto it, in metres.
const TURNS_OUT_IN_M: f64 = 11.0;
/// The lanes that are looked at for one station, nearest first.
const LANES: usize = 4;

/// One that stands before its station.
pub(super) struct Standing {
    /// The number of its station.
    station: usize,
    service: Service,
    spot: Spot,
    entity: Entity,
    body: Option<BodyId>,
    /// The bay it stands in, if it is inside.
    bay: Option<BayKey>,
}

/// Where one can stand before its station.
#[derive(Debug, Clone, Copy)]
pub(in crate::play::server) struct Spot {
    pub(in crate::play::server) place: Geodetic,
    /// The compass direction it faces, which is that of the road, in radians.
    pub(in crate::play::server) heading_rad: f64,
    /// Half its width and half its length, in metres.
    pub(in crate::play::server) half_m: (f64, f64),
    /// Where on the road its front comes out.
    pub(in crate::play::server) kerb: Geodetic,
    /// The lane it turns onto, and how far along that it stands, in metres.
    pub(super) lane: (LaneKey, f64),
}

pub(super) fn shape_of(service: Service, shapes: &Shapes) -> CarShape {
    CarShape {
        size: service.size_m(shapes.car.size),
        ground_drop: shapes.car.ground_drop,
    }
}

/// Half the width and half the length of one of a service, in metres.
pub(super) fn half_of(service: Service, shapes: &Shapes) -> (f64, f64) {
    let size = shape_of(service, shapes).size;
    (f64::from(size.x) * 0.5, f64::from(size.z) * 0.5)
}

impl Traffic {
    /// Where one of a service could stand before a station at a place, Earth-centred, the
    /// nearest to it first: beside a road, with its front to that.
    pub(in crate::play::server) fn spots_before(
        &self,
        station: DVec3,
        service: Service,
        shapes: &Shapes,
    ) -> Vec<Spot> {
        let half_m = half_of(service, shapes);
        let mut lanes: Vec<(f64, LaneKey, f64)> = Vec::new();
        for (tile, list) in &self.lanes {
            for (number, lane) in list.iter().enumerate() {
                if let Some((gone_m, right_m)) = lane.beside(station)
                    && STATION_ASIDE_M.contains(&right_m)
                    && lane.class != RoadClass::Motorway
                {
                    lanes.push((right_m, (*tile, number), gone_m));
                }
            }
        }
        lanes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut spots = Vec::new();
        for (_, key, by_m) in lanes.into_iter().take(LANES) {
            let Some(lane) = self.lanes.get(&key.0).and_then(|list| list.get(key.1)) else {
                continue;
            };
            let mut beside: Vec<i32> = (-ALONG_M.0..=ALONG_M.0).collect();
            beside.sort_by_key(|step| step.abs());
            for step in beside {
                let gone_m = by_m + f64::from(step) * ALONG_M.1;
                let ends_m = lane.length_m - lane.end_back_m - TURNS_OUT_IN_M;
                if !(lane.start_back_m..ends_m).contains(&gone_m) {
                    continue;
                }
                let along_m = along_m_of(lane, gone_m);
                let Some((at, heading_rad)) = lane.place(along_m, lane.height_m(along_m)) else {
                    continue;
                };
                let kerb = moved_aside(at, heading_rad, lane.half_wide_m);
                spots.extend((0..BACK_M.0).map(|back| Spot {
                    place: moved_aside(
                        kerb,
                        heading_rad,
                        FRONT_FROM_KERB_M + f64::from(back) * BACK_M.1 + half_m.1,
                    ),
                    heading_rad: heading_rad - FRAC_PI_2,
                    half_m,
                    kerb,
                    lane: (key, gone_m),
                }));
            }
        }
        // As near to the station itself as can be, and not before the house next to it.
        let frame = LocalFrame::at_ecef(station);
        let off_m = |spot: &Spot| {
            let to = frame.to_local(spot.place.to_ecef());
            to.x.hypot(to.z)
        };
        spots.sort_by(|a, b| off_m(a).total_cmp(&off_m(b)));
        spots
    }

    /// Has one stand before the station of a number, at a spot on the ground, or in a bay.
    pub(in crate::play::server) fn stand(
        &mut self,
        (station, service, spot, bay): (usize, Service, Spot, Option<BayKey>),
        shapes: &Shapes,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let shape = shape_of(service, shapes);
        let transform = car_transform(
            stood_on(spot.place, shape.ground_drop),
            spot.heading_rad,
            0.0,
        );
        let body = if physics.capabilities().collisions {
            car_body(physics, transform, shape.size, shape.ground_drop)
        } else {
            None
        };
        let (entity, _) = spawn_replicated(world, transform, look_of(service.ride(), 0, shape));
        self.standing.push(Standing {
            station,
            service,
            spot,
            entity,
            body,
            bay,
        });
        if let Some(key) = bay {
            self.fills_bay(key);
        }
    }

    /// Has a vehicle that has backed into its bay stand there from now on.
    pub(super) fn stands_again(&mut self, car: TrafficCar) {
        let bay = self.bays.iter().find(|bay| Some(bay.key) == car.bay);
        let Some((station, service, key, lane)) =
            bay.map(|bay| (bay.station, bay.service, bay.key, bay.joins()))
        else {
            return;
        };
        self.standing.push(Standing {
            station,
            service,
            spot: Spot {
                place: car.place,
                heading_rad: car.heading_rad,
                half_m: car.half_m,
                kerb: car.place,
                lane,
            },
            entity: car.entity,
            body: car.body,
            bay: Some(key),
        });
        self.fills_bay(key);
    }

    /// Takes away those that stand in some bays.
    pub(super) fn clear_bays_of(
        &mut self,
        bays: &[BayKey],
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.clear_standing(
            |one| one.bay.is_some_and(|bay| bays.contains(&bay)),
            world,
            physics,
        );
    }

    /// Where each stands and which way it faces, with half its width and length in metres.
    pub(super) fn standing_poses(&self) -> impl Iterator<Item = (Geodetic, f64, (f64, f64))> {
        let standing = self.standing.iter();
        standing.map(|one| (one.spot.place, one.spot.heading_rad, one.spot.half_m))
    }

    /// How many stand inside.
    pub(super) fn standing_inside(&self) -> usize {
        self.standing.iter().filter(|one| one.bay.is_some()).count()
    }

    /// Whether one of a service stands before the station of a number.
    pub(in crate::play::server) fn stands_at(&self, station: usize, service: Service) -> bool {
        self.standing
            .iter()
            .any(|one| one.station == station && one.service == service)
    }

    /// Where those are that stand before their stations.
    pub(in crate::play::server) fn standing_places(&self) -> impl Iterator<Item = Geodetic> {
        self.standing.iter().map(|one| one.spot.place)
    }

    /// Takes away those before the stations that `is_over` says so of.
    pub(in crate::play::server) fn clear_stations(
        &mut self,
        is_over: impl Fn(usize) -> bool,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.clear_standing(|one| is_over(one.station), world, physics);
    }

    fn clear_standing(
        &mut self,
        is_over: impl Fn(&Standing) -> bool,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        self.standing.retain(|one| {
            let stays = !is_over(one);
            if !stays {
                world.despawn(one.entity);
                if let Some(body) = one.body {
                    let _ = physics.remove_body(body);
                }
            }
            stays
        });
    }

    /// Takes away those whose road is not there any more.
    pub(super) fn clear_stations_without_roads(
        &mut self,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let here: BTreeSet<TileId> = self.lanes.keys().copied().collect();
        let lost: BTreeSet<usize> = self
            .standing
            .iter()
            .filter(|one| !here.contains(&one.spot.lane.0.0))
            .map(|one| one.station)
            .collect();
        if !lost.is_empty() {
            self.clear_stations(|station| lost.contains(&station), world, physics);
        }
    }

    /// The entities of those that stand within `within_m` metres of any of `viewers`, given in
    /// Earth-centred metres.
    pub(super) fn standing_near<'a>(
        &'a self,
        viewers: &'a [DVec3],
        within_m: f64,
    ) -> impl Iterator<Item = Entity> + 'a {
        self.standing
            .iter()
            .filter(move |one| {
                let at = one.spot.place.to_ecef();
                viewers.iter().any(|eye| eye.distance(at) <= within_m)
            })
            .map(|one| one.entity)
    }

    /// The lane that the one of a service at the station at a place drives out onto, and how far
    /// along it, in metres, if one stands there.
    pub(super) fn standing_lane(
        &self,
        service: Service,
        station: DVec3,
    ) -> Option<((LaneKey, f64), bool)> {
        let mut standing = self.standing.iter();
        let one = standing.find(|one| {
            let its = self.stations.get(one.station);
            one.service == service && its.is_some_and(|(_, at)| *at == station)
        })?;
        Some((one.spot.lane, one.bay.is_some()))
    }

    /// Where crews have driven out of their stations since this was last asked, in
    /// Earth-centred metres.
    pub(in crate::play::server) fn take_called_out(&mut self) -> Vec<DVec3> {
        std::mem::take(&mut self.called_out)
    }

    /// Whether one who comes onto a lane there gets to `goal` by a way that is long enough and
    /// not too long. `ways` are how far it is from the start of each lane, in metres. Who comes
    /// out of a bay is seen to do so, and may be wanted just beyond.
    pub(super) fn is_way_from(
        &self,
        ((from, gone_m), is_inside): ((LaneKey, f64), bool),
        goal: LaneKey,
        ways: &BTreeMap<LaneKey, f64>,
    ) -> bool {
        let least_m = if is_inside {
            LEAST_FROM_BAY_M
        } else {
            LEAST_FROM_STATION_M
        };
        (is_inside || from != goal)
            && ways.get(&from).is_some_and(|way_m| {
                (least_m..=self.emergency.from_station_m).contains(&(way_m - gone_m))
            })
    }

    /// Has the one that stands before the station at a place drive out, if it is of the service
    /// and its road leads where it is wanted by a way of `ways` that is short enough. Gives the
    /// car, which has no errand yet.
    pub(super) fn drives_out(
        &mut self,
        (id, service, station): (u64, Service, DVec3),
        (goal, ways): (LaneKey, &BTreeMap<LaneKey, f64>),
        shapes: &Shapes,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) -> Option<TrafficCar> {
        let index = self.standing.iter().position(|one| {
            let is_its = self
                .stations
                .get(one.station)
                .is_some_and(|(_, at)| *at == station);
            is_its
                && one.service == service
                && self.is_way_from((one.spot.lane, one.bay.is_some()), goal, ways)
        })?;
        let (key, gone_m) = self.standing.get(index)?.spot.lane;
        let lane = self.lanes.get(&key.0)?.get(key.1)?;
        let is_inside = self.standing.get(index)?.bay.is_some();
        let turns_in_m = if is_inside { 0.0 } else { TURNS_OUT_IN_M };
        let along_m = along_m_of(lane, gone_m + turns_in_m);
        let (at, heading_rad) = lane.place(along_m, lane.height_m(along_m))?;
        let one = self.standing.remove(index);
        let ride = service.ride();
        let mut car = put_out(
            PutOut {
                id,
                home: (key.0, key.1, usize::MAX),
                ride,
                shape: shape_of(service, shapes),
                person_m: shapes.person,
            },
            lane,
            (along_m, at, heading_rad),
            &self.rules,
            Some((one.entity, one.body)),
            world,
            physics,
        );
        self.watch.drove_out += 1;
        // The loudspeakers hang outside over the doors, between where it stood and the road.
        let (stood, road) = (one.spot.place.to_ecef(), at.to_ecef());
        self.called_out.push((stood + road) * 0.5);
        if let Some(key) = one.bay {
            self.begins_from_bay(&mut car, key);
            return Some(car);
        }
        let keeps_m = ride.keeps_m(lane);
        car.turn = Some(Turn::between(
            None,
            (one.spot.place, one.spot.heading_rad),
            (moved_aside(at, heading_rad, keeps_m), heading_rad),
            keeps_m,
        ));
        car.place = one.spot.place;
        car.heading_rad = one.spot.heading_rad;
        car.driver.speed_m_s = 0.0;
        Some(car)
    }
}
