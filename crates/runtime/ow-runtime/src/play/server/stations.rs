//! Has a fire engine and an ambulance stand in each fire station that players come near, or
//! before it where it has no bays.
//!
//! Whoever is sent for takes the one that stands there. It is back once nobody looks.

use super::PlayServer;
use super::open_ground::{Clear, level};
use super::traffic::{BayKey, Obstacles, Service, Shapes, Spot};
use crate::ServerContext;
use ow_built::StationBay;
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
/// How far from the place of a station on the list its building is at most, in metres.
const ITS_OWN_WITHIN_M: f64 = 80.0;
/// Trees and posts are looked at this far from a bay, in metres.
const POSTS_WITHIN_M: f64 = 60.0;
/// How often the ways out of bays that have none are looked for again, in ticks.
const WAYS_LOOKED_FOR_EVERY_TICKS: u64 = 1_200;
/// The numbers of those that come back to a station begin here.
const BACK_IDS: u64 = 0x6261_636b_0000_0000;
/// Those that stand before each station.
const CREWS: [Service; 2] = [Service::Fire, Service::Ambulance];

/// What is known of the stations players are near.
#[derive(Debug, Default)]
pub(super) struct StationYards {
    /// The numbers of the stations theirs have been put before since a player came near.
    filled: Vec<bool>,
    /// The tick from which the ways out of the bays of each are looked for again.
    looks_at: Vec<u64>,
    /// How many have come back into their bays, as far as that has been said.
    backed_in: u32,
    /// How many have been put on the road on their way back.
    brought: u64,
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
        self.station_yards.looks_at.resize(count, 0);
        let backed_in = self.traffic.backed_in();
        if backed_in > self.station_yards.backed_in {
            self.station_yards.backed_in = backed_in;
            let line = "a crew has backed into its bay";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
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
        let bays = &self.fixtures.bays;
        self.traffic.forget_bays(
            |station, key| is_left(station) || !bays.has(key),
            context.world,
            &mut *context.ports.physics,
        );
        let for_s = f64::from(LOOKED_AT_EVERY_TICKS as u32) * context.clock.step_seconds();
        for station in 0..count {
            if is_left(station) {
                if let Some(filled) = self.station_yards.filled.get_mut(station) {
                    *filled = false;
                }
                if let Some(looks_at) = self.station_yards.looks_at.get_mut(station) {
                    *looks_at = 0;
                }
                continue;
            }
            let least_m = away_m.get(station).copied().unwrap_or(f64::INFINITY);
            let is_filled = self.station_yards.filled.get(station) == Some(&true);
            let is_unseen = least_m > self.traffic.out_of_sight_m();
            if least_m < PUT_OUT_WITHIN_M && (!is_filled || is_unseen) {
                self.fill_station(station, context);
            } else if least_m < PUT_OUT_WITHIN_M {
                self.bring_back(station, for_s, &watchers, context);
            }
        }
    }

    /// Has those whose bays have been empty for long come back along the road.
    fn bring_back(
        &mut self,
        station: usize,
        for_s: f64,
        watchers: &[DVec3],
        context: &mut ServerContext<'_>,
    ) {
        let shapes = self.traffic_shapes();
        for service in CREWS {
            if self.traffic.stands_at(station, service) || self.traffic.is_out(station, service) {
                continue;
            }
            let number = BACK_IDS + self.station_yards.brought;
            let is_back = self.traffic.brings_back(
                (station, service, number),
                for_s,
                watchers,
                &shapes,
                (context.world, &mut *context.ports.physics),
            );
            self.station_yards.brought += u64::from(is_back);
        }
    }

    /// The bays of the station at a place, if its building is there, each with its key.
    fn bays_of(&self, at: Geodetic) -> Vec<(BayKey, StationBay)> {
        let flat_m = |door: DVec3| {
            let height_m = Geodetic::from_ecef(door).height_m;
            Geodetic { height_m, ..at }.to_ecef().distance(door)
        };
        let nearest = self
            .fixtures
            .bays
            .stations()
            .map(|(key, door, bays)| (flat_m(door), key, bays))
            .filter(|(away_m, ..)| *away_m < ITS_OWN_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let bays = nearest.into_iter().flat_map(|(_, key, bays)| {
            let sides = bays.iter().enumerate();
            sides.map(move |(side, bay)| ((key, side), *bay))
        });
        bays.collect()
    }

    /// Works out how those of a station get out of its bays, if it has any.
    fn see_bays(
        &mut self,
        (station, at): (usize, Geodetic),
        (frame, clear): (&LocalFrame, &Clear),
        shapes: &Shapes,
    ) {
        let bays = self.bays_of(at);
        let Some((_, first)) = bays.first() else {
            return;
        };
        let door = first.sill;
        let posts = self.ground.built_worked().flat_map(|(_, worked)| {
            worked.posts.iter().map(|(_, (point, base_m), ..)| {
                let height_m = f64::from(*base_m);
                Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, height_m).to_ecef()
            })
        });
        let level = LocalFrame::at(Geodetic {
            height_m: Geodetic::from_ecef(door).height_m,
            ..Geodetic::from_ecef(frame.origin)
        });
        let posts: Vec<DVec3> = posts
            .chain(clear.trees(&level))
            .filter(|post| post.distance(door) < POSTS_WITHIN_M)
            .collect();
        let is_indoors = |at: DVec3| clear.is_indoors(frame, at);
        for posts in [posts.as_slice(), &[]] {
            // Rather past a post than not at all.
            let obstacles = Obstacles {
                is_indoors: &is_indoors,
                posts,
            };
            self.traffic.see_bays(station, &bays, &obstacles, shapes);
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
        // Its bays may have come with the ground this very moment.
        self.hang_bays(context);
        let shapes = self.traffic_shapes();
        let frame = level(at);
        let clear = self.clear_around(&frame, LOOKED_WITHIN_M);
        let tick = context.clock.tick().0;
        let looks_at = self.station_yards.looks_at.get(station).copied();
        if looks_at.is_none_or(|looks_at| tick >= looks_at) {
            self.see_bays((station, at), (&frame, &clear), &shapes);
            if let Some(looks_at) = self.station_yards.looks_at.get_mut(station) {
                *looks_at = tick + WAYS_LOOKED_FOR_EVERY_TICKS;
            }
        }
        let ways_out = self.traffic.ways_out(station);
        for service in missing.into_iter().flatten() {
            if self.traffic.is_out(station, service) {
                continue;
            }
            let taken: Vec<DVec3> = self
                .traffic
                .standing_places()
                .chain(self.car_spots())
                .map(|at| at.to_ecef())
                .chain(ways_out.iter().copied())
                .collect();
            let inside = self.traffic.spot_inside((station, service), &shapes);
            let found = inside.map(|(spot, bay)| (spot, Some(bay))).or_else(|| {
                let spots = self.traffic.spots_before(at.to_ecef(), service, &shapes);
                spots
                    .into_iter()
                    .find_map(|spot| self.has_room((&frame, &clear), spot, &taken))
                    .map(|spot| (spot, None))
            });
            let Some((spot, bay)) = found else { continue };
            let name = self.config.stations.fire.get(station);
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "{} stands {} {} at {:.6}, {:.6}, facing {:.0} degrees",
                    match service {
                        Service::Fire => "a fire engine",
                        _ => "an ambulance",
                    },
                    if bay.is_some() { "in" } else { "before" },
                    name.map_or("its station", |it| it.name.as_str()),
                    spot.place.latitude_rad.to_degrees(),
                    spot.place.longitude_rad.to_degrees(),
                    spot.heading_rad.to_degrees().rem_euclid(360.0),
                ),
            );
            self.traffic.stand(
                (station, service, spot, bay),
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
