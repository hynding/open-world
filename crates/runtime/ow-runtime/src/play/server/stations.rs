//! Has a fire engine and an ambulance stand before each fire station that players come near.
//!
//! Whoever is sent for takes the one that stands there. It is back once nobody looks.

use super::PlayServer;
use super::open_ground::{Clear, level};
use super::traffic::{Service, Spot};
use crate::ServerContext;
use ow_character::heading_vector;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_telemetry::Severity;

/// How near a player comes before they stand there, and how far everybody has gone before
/// they are taken away, in metres.
const PUT_OUT_WITHIN_M: f64 = 280.0;
const TAKEN_BEYOND_M: f64 = 380.0;
/// How often stations are looked at, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;
/// How far around a station is looked for walls and trees, in metres.
const LOOKED_WITHIN_M: f64 = 120.0;
/// The room that one keeps to walls and trees on each side, in metres.
const ROOM_BESIDE_M: f64 = 0.5;
/// The most the ground rises or falls along one, in metres.
const LEVEL_M: f64 = 0.7;
/// How far apart two are from middle to middle at least, in metres.
const APART_M: f64 = 4.2;
/// Those that stand before each station.
const CREWS: [Service; 2] = [Service::Fire, Service::Ambulance];

/// What is known of the stations players are near.
#[derive(Debug, Default)]
pub(super) struct StationYards {
    /// The numbers of the stations theirs have been put before since a player came near.
    filled: Vec<bool>,
}

impl PlayServer {
    /// Puts fire engines and ambulances before the stations that players come near, and takes
    /// them away behind everybody.
    pub(super) fn step_stations(&mut self, context: &mut ServerContext<'_>) {
        if self.config.stations.fire.is_empty()
            || !context.clock.tick().0.is_multiple_of(LOOKED_AT_EVERY_TICKS)
            || !self.world_spawned
            || !self.traffic.has_standing_crews()
        {
            return;
        }
        let count = self.config.stations.fire.len();
        self.station_yards.filled.resize(count, false);
        let watchers = self.watchers();
        let away_m: Vec<f64> = self
            .config
            .stations
            .fire
            .iter()
            .map(|station| {
                let at = station.place;
                // The height of a station is not known.
                watchers.iter().fold(f64::INFINITY, |least_m, watcher| {
                    let height_m = Geodetic::from_ecef(*watcher).height_m;
                    let here = Geodetic { height_m, ..at }.to_ecef();
                    least_m.min(watcher.distance(here))
                })
            })
            .collect();
        let is_left = |station: usize| away_m.get(station).is_none_or(|m| *m > TAKEN_BEYOND_M);
        self.traffic
            .clear_stations(is_left, context.world, &mut *context.ports.physics);
        for station in 0..count {
            if is_left(station) {
                if let Some(filled) = self.station_yards.filled.get_mut(station) {
                    *filled = false;
                }
                continue;
            }
            let least_m = away_m.get(station).copied().unwrap_or(f64::INFINITY);
            let is_filled = self.station_yards.filled.get(station) == Some(&true);
            let is_unseen = least_m > self.traffic.out_of_sight_m();
            if least_m < PUT_OUT_WITHIN_M && (!is_filled || is_unseen) {
                self.fill_station(station, context);
            }
        }
    }

    /// Puts what is missing before a station, if the ground and the roads are there.
    fn fill_station(&mut self, station: usize, context: &mut ServerContext<'_>) {
        let missing =
            CREWS.map(|service| (!self.traffic.stands_at(station, service)).then_some(service));
        if missing.iter().all(Option::is_none) {
            return;
        }
        let Some(at) = self.config.stations.fire.get(station).map(|it| it.place) else {
            return;
        };
        let is_ready =
            self.ground.is_ready_at(at.latitude_rad, at.longitude_rad) && self.traffic.has_roads();
        if !is_ready {
            return;
        }
        if let Some(filled) = self.station_yards.filled.get_mut(station) {
            *filled = true;
        }
        let shapes = self.traffic_shapes();
        let frame = level(at);
        let clear = self.clear_around(&frame, LOOKED_WITHIN_M);
        for service in missing.into_iter().flatten() {
            let taken: Vec<DVec3> = self
                .traffic
                .standing_places()
                .chain(self.car_spots())
                .map(|at| at.to_ecef())
                .collect();
            let spots = self.traffic.spots_before(at.to_ecef(), service, &shapes);
            let spot = spots
                .into_iter()
                .find_map(|spot| self.has_room((&frame, &clear), spot, &taken));
            let Some(spot) = spot else { continue };
            let name = self.config.stations.fire.get(station);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{} stands before {} at {:.6}, {:.6}, facing {:.0} degrees",
                    match service {
                        Service::Fire => "a fire engine",
                        _ => "an ambulance",
                    },
                    name.map_or("its station", |it| it.name.as_str()),
                    spot.place.latitude_rad.to_degrees(),
                    spot.place.longitude_rad.to_degrees(),
                    spot.heading_rad.to_degrees().rem_euclid(360.0),
                ),
            );
            self.traffic.stand(
                (station, service, spot),
                &shapes,
                context.world,
                &mut *context.ports.physics,
            );
        }
    }

    /// The spot on the ground, if nothing is in the way there and out to the road.
    fn has_room(
        &self,
        (frame, clear): (&LocalFrame, &Clear),
        mut spot: Spot,
        taken: &[DVec3],
    ) -> Option<Spot> {
        let (half_wide_m, half_long_m) = spot.half_m;
        let clear_m = half_wide_m + ROOM_BESIDE_M;
        let here = LocalFrame::at(spot.place);
        let ahead = heading_vector(spot.heading_rad);
        let along = |by_m: f64| Geodetic::from_ecef(here.to_world(ahead * by_m));
        let from_end_m = half_long_m - half_wide_m;
        if ![-from_end_m, 0.0, from_end_m]
            .into_iter()
            .all(|by_m| clear.is_free(frame, along(by_m), clear_m))
            || !clear.is_free_of_trees(frame, spot.kerb, clear_m)
        {
            return None;
        }
        let ground_m = |at: Geodetic| self.ground.height_m(at.latitude_rad, at.longitude_rad);
        let height_m = ground_m(spot.place)?;
        for by_m in [-half_long_m, half_long_m] {
            if (ground_m(along(by_m))? - height_m).abs() > LEVEL_M {
                return None;
            }
        }
        let place = Geodetic {
            height_m,
            ..spot.place
        };
        let at = place.to_ecef();
        let is_taken = taken.iter().any(|other| other.distance(at) < APART_M);
        if is_taken {
            return None;
        }
        spot.place = place;
        Some(spot)
    }
}
