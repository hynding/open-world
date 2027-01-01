//! The doors of the bays of fire stations, which go up for the engines behind them.
//!
//! They are hung at every station near a player. By day they stand open, so that whoever walks
//! by sees the engines; by night each goes up only for what drives out or comes back, or for a
//! player who works it. No door comes down on anything in its way.

use super::fixtures::{Leaf, Swing, hang};
use super::halls::HallKey;
use crate::ServerContext;
use crate::play::server::offered::Sight;
use crate::play::server::quake::on_map;
use crate::play::server::traffic::BayKey;
use crate::play::server::{PlayServer, Player};
use ow_built::{Hall, StationBay, station_bays};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// How near a player comes before the doors of a station are hung, and how far everybody has
/// gone before they are taken down, in metres.
const HUNG_WITHIN_M: f64 = 420.0;
const GONE_BEYOND_M: f64 = 480.0;
/// How long a door stays as a player has put it, in seconds.
const STAYS_FOR_S: f64 = 60.0;
/// How near the way through it a vehicle or a person is that keeps a door up, in metres.
const NEAR_DOOR_M: f64 = 0.6;
/// The same for how near the middle line of a vehicle that players drive is, in metres.
const NEAR_CAR_M: f64 = 1.6;
/// How deep a knocked in wall reaches into a hall that is still one, in metres.
const DEEP_M: f64 = 1.0;
/// How far a building may have moved and still be the same, in metres.
const SAME_DOOR_M: f64 = 0.05;

/// What there is to see and count of the bays, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BayWatch {
    /// The bays near the players: where the middle of the sill of each is, the compass direction
    /// it looks in radians, and how far open its door stands, 0 to 1.
    pub bays: Vec<(Geodetic, f64, f64)>,
    /// How many times a door has begun to go up or down.
    pub moved: u32,
}

/// The bays of a station and their doors.
struct StationDoors {
    /// The door for people, in Earth-centred metres.
    entrance: DVec3,
    bays: [StationBay; 2],
    leaves: [Leaf; 2],
    /// Until which second of play each stays as a player has put it, if one has.
    kept_until_s: [Option<f64>; 2],
}

/// The bays of the stations near the players.
#[derive(Default)]
pub(in crate::play::server) struct Bays {
    stations: BTreeMap<HallKey, StationDoors>,
    moved: u32,
}

impl Bays {
    /// The bays of each station that is there, after the door of its building in Earth-centred
    /// metres.
    pub(in crate::play::server) fn stations(
        &self,
    ) -> impl Iterator<Item = (HallKey, DVec3, &[StationBay; 2])> {
        let stations = self.stations.iter();
        stations.map(|(key, station)| (*key, station.entrance, &station.bays))
    }

    /// Whether a bay is there.
    pub(in crate::play::server) fn has(&self, (hall, side): BayKey) -> bool {
        side < 2 && self.stations.contains_key(&hall)
    }
}

impl PlayServer {
    /// Hangs the doors of the stations that players come near and takes down the others.
    pub(in crate::play::server) fn hang_bays(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let is_near = |at: DVec3, within_m: f64| {
            let mut watchers = watchers.iter();
            watchers.any(|watcher| watcher.distance(at) < within_m)
        };
        let mut stand: Vec<(HallKey, DVec3)> = Vec::new();
        for (tile, worked) in self.ground.built_worked() {
            let halls = worked.halls.iter();
            for door in halls.filter(|door| door.hall == Hall::FireStation) {
                let key = (tile.id, door.building);
                let is_down = || self.ground.is_down_at(key, on_map(door.at), DEEP_M);
                if is_near(door.at, GONE_BEYOND_M) && !is_down() {
                    stand.push((key, door.at));
                }
            }
        }
        let gone: Vec<HallKey> = self
            .fixtures
            .bays
            .stations
            .iter()
            .filter(|(key, station)| {
                let is_it = |(other, at): &(HallKey, DVec3)| {
                    other == *key && at.distance(station.entrance) < SAME_DOOR_M
                };
                !stand.iter().any(is_it)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            let Some(station) = self.fixtures.bays.stations.remove(&key) else {
                continue;
            };
            for leaf in station.leaves {
                leaf.take_down(context);
            }
        }
        for (key, entrance) in stand {
            if self.fixtures.bays.stations.contains_key(&key) || !is_near(entrance, HUNG_WITHIN_M) {
                continue;
            }
            let mut tiles = self.ground.built_tiles();
            let tile = tiles.find(|tile| tile.id == key.0);
            let Some(bays) = tile.and_then(|tile| station_bays(tile, key.1, &|_| 0)) else {
                continue;
            };
            let leaves = bays.map(|bay| hang(bay.door, Swing::Up, Prop::StationDoor, context));
            let station = StationDoors {
                entrance,
                bays,
                leaves,
                kept_until_s: [None; 2],
            };
            self.fixtures.bays.stations.insert(key, station);
        }
    }

    /// Moves the doors of the bays, and tells the traffic how far open they stand.
    pub(super) fn step_bays(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let rules = self.traffic.emergency_rules();
        let is_day =
            (rules.doors_open_from_h..rules.doors_open_until_h).contains(&self.hour(seconds));
        let wanted = self.traffic.open_bays();
        let on_foot = self.on_foot();
        let mut open = BTreeMap::new();
        let mut watch = BayWatch::default();
        for (key, station) in &mut self.fixtures.bays.stations {
            let sides = station.leaves.iter_mut().zip(&mut station.kept_until_s);
            for (side, (leaf, kept_until_s)) in sides.enumerate() {
                *kept_until_s = kept_until_s.filter(|until_s| seconds < *until_s);
                let was = leaf.wanted;
                if wanted.contains(&(*key, side)) {
                    leaf.wanted = 1.0;
                } else if kept_until_s.is_none() {
                    leaf.wanted = if is_day { 1.0 } else { 0.0 };
                }
                if leaf.wanted < 0.5 && leaf.open > 0.0 {
                    // The way through, at how far the nearest edge of anything is from it.
                    let (wide_m, _) = leaf.part.size_m;
                    let through = |share: f64| leaf.in_doorway(share * (wide_m * 0.5));
                    let is_blocked = on_foot.iter().any(|at| leaf.would_hit(*at))
                        || [-1.0, 0.0, 1.0].into_iter().map(through).any(|at| {
                            let mut cars = self.cars.iter().filter(|unit| !unit.gone);
                            cars.any(|unit| unit.away_m(at) < NEAR_CAR_M)
                                || self.traffic.is_anyone_at(at, NEAR_DOOR_M)
                        });
                    if is_blocked {
                        leaf.wanted = 1.0;
                    }
                }
                if leaf.wanted != was {
                    self.fixtures.bays.moved += 1;
                    let kind = NoiseKind::BayDoor;
                    self.noise.make(kind, leaf.part.shut.at, 0.0);
                }
                leaf.moves(dt, &on_foot, context);
                open.insert((*key, side), leaf.open);
                watch.bays.push(leaf.watched());
            }
        }
        self.traffic.set_bay_doors(open);
        watch.moved = self.fixtures.bays.moved;
        context.world.insert_resource(watch);
    }

    /// The bay whose door a player on foot could work.
    fn bay_near(&self, player: &Player) -> Option<BayKey> {
        if !self.has_hands_free_at_door(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let stations = self.fixtures.bays.stations.iter();
        let (away_m, key) = stations
            .filter(|(_, station)| station.entrance.distance(here) < 40.0)
            .flat_map(|(key, station)| {
                let leaves = station.leaves.iter().enumerate();
                leaves.filter_map(move |(side, leaf)| Some((leaf.away_m(here)?, (*key, side))))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        self.is_nearest(player, away_m).then_some(key)
    }

    /// The door of a station a player could open or shut.
    pub(in crate::play::server) fn bay_sight(&self, player: &Player) -> Option<Sight> {
        let (key, side) = self.bay_near(player)?;
        let leaf = self.fixtures.bays.stations.get(&key)?.leaves.get(side)?;
        Some(Sight::Entity(leaf.entity))
    }

    /// What the use control would do with the door of a bay.
    pub(super) fn bay_prompt(&self, player: &Player) -> Option<&'static str> {
        let (hall, side) = self.bay_near(player)?;
        let leaf = self.fixtures.bays.stations.get(&hall)?.leaves.get(side)?;
        Some(if leaf.wanted < 0.5 {
            "Press E to open the bay door"
        } else {
            "Press E to shut the bay door"
        })
    }

    /// The use control by the door of a bay. Returns whether the press was used up.
    pub(super) fn use_bay(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let player = self.players.get(&peer);
        let Some((hall, side)) = player.and_then(|player| self.bay_near(player)) else {
            return false;
        };
        let Some(station) = self.fixtures.bays.stations.get_mut(&hall) else {
            return false;
        };
        let seconds = context.clock.simulated_seconds();
        if let Some(until_s) = station.kept_until_s.get_mut(side) {
            *until_s = Some(seconds + STAYS_FOR_S);
        }
        if let Some(leaf) = station.leaves.get_mut(side) {
            leaf.wanted = if leaf.wanted < 0.5 { 1.0 } else { 0.0 };
            self.fixtures.bays.moved += 1;
            self.noise.make(NoiseKind::BayDoor, leaf.part.shut.at, 0.0);
        }
        let line = "a player worked the door of a bay";
        context.ports.telemetry.log(Severity::Info, "play", line);
        true
    }
}

impl Leaf {
    /// The place on the ground in its doorway so far to the right of its middle, in
    /// Earth-centred metres.
    fn in_doorway(&self, right_m: f64) -> DVec3 {
        let frame = LocalFrame::at_ecef(self.part.shut.at);
        let (sin, cos) = self.part.shut.heading_rad.sin_cos();
        frame.to_world(DVec3::new(cos * right_m, 0.0, sin * right_m))
    }
}
