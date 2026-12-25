//! Buses: cars in traffic that are long, keep to roads with bus stops, and
//! stand at each stop for a while.

use super::super::{PlayServer, Player};
use super::junctions::road_marks;
use super::{CarShape, Lane, Slot, Traffic, TrafficCar, Way};
use crate::{PlayerInputs, ServerContext};
use ow_built::{BuiltTile, FittingKind, fittings};
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_traffic::RoadClass;

/// The size of a bus: width, height and length, in metres.
const BUS_SIZE_M: Vec3 = Vec3::new(2.55, 3.05, 12.0);
/// What buses are painted.
pub(super) const BUS_PAINT: [f32; 4] = [0.02, 0.32, 0.36, 1.0];
/// How far ahead of its front a bus driver starts to stop for a stop, in
/// metres.
pub(super) const BUS_LOOKS_M: f64 = 60.0;
/// How far short of a stop a bus counts as at it, once it stands, in metres.
const AT_STOP_M: f64 = 5.0;
/// How far past a stop the front of a bus may be and still stand at it, in
/// metres.
const PAST_STOP_M: f64 = 1.5;
/// The slowest speed that counts as moving, in metres per second.
const STANDS_BELOW_M_S: f64 = 0.3;
/// How far from the edge of a road a stop for its buses is, at most, in
/// metres. Many roads are wider than they are drawn, for the map seldom says
/// how wide they are.
const STOP_BESIDE_M: f64 = 8.0;
/// The least room between two stops of one lane, in metres. Of two nearer
/// each other the first is kept: several signs often stand for one stop.
const STOPS_APART_M: f64 = 40.0;

/// How many times as heavy as a car a bus is.
pub(super) const BUS_WEIGHS: f64 = 8.0;
/// How far ahead of the middle of a bus its front door is, as a share of the
/// bus's length.
const DOOR_AHEAD: f64 = 0.42;
/// How far from the side of a bus someone getting off is put, in metres.
const OFF_ASIDE_M: f64 = 1.0;
/// How near to where they would get off someone must be to get on, in metres.
const DOOR_REACH_M: f64 = 2.5;

/// A place on a bus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct BusSeat {
    /// Which bus.
    bus: u64,
    /// Whether the rider has asked to get off.
    leaving: bool,
}

/// How full the roads have to be for every bus to be out, as a share of the
/// busiest hour.
const QUIET_HOUR_SHARE: f64 = 0.5;

/// What a bus is doing at its stops.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct BusRun {
    /// How long it has stood at the stop it is at, in seconds.
    stood_s: Option<f64>,
    /// The stop it set off from last: its lane and the stop's number on it.
    left: Option<((TileId, usize), usize)>,
}

/// The size and stance of a bus whose balance point is `ground_drop` metres
/// above the road.
pub(super) fn shape(ground_drop: f32) -> CarShape {
    CarShape {
        size: BUS_SIZE_M,
        ground_drop,
    }
}

impl TrafficCar {
    /// Whether it is a bus that stands at a stop.
    pub(super) fn at_stop(&self) -> bool {
        self.bus.is_some_and(|bus| bus.stood_s.is_some())
    }

    /// Whether it is going nowhere for now: a wreck, stopped after a crash,
    /// or a bus at a stop.
    pub(super) fn goes_nowhere(&self) -> bool {
        self.wreck_s.is_some() || self.halted_s > 0.0 || self.at_stop()
    }

    /// The next stop a bus is to stand at on the lane it is on, and how far
    /// the front of the bus has to go to it, in metres.
    pub(super) fn stop_ahead(&self, lane: &Lane) -> Option<(usize, f64)> {
        let bus = self.bus?;
        let front_m = lane.gone_m(self.driver.along_m) + self.half_m.1;
        let stops = lane.bus_stops.iter().enumerate();
        stops
            .map(|(number, at_m)| (number, at_m - front_m))
            .find(|(number, gap_m)| {
                *gap_m > -PAST_STOP_M && bus.left != Some(((self.tile, self.lane), *number))
            })
    }

    /// Stands a bus at a stop once it has come to it, for `stands_s` seconds.
    /// Returns whether it sets off again now.
    pub(super) fn stand_at(&mut self, stop: usize, gap_m: f64, dt: f64, stands_s: f64) -> bool {
        let here = (self.tile, self.lane);
        let stands = self.driver.speed_m_s < STANDS_BELOW_M_S && gap_m < AT_STOP_M;
        let Some(bus) = self.bus.as_mut() else {
            return false;
        };
        if !stands {
            bus.stood_s = None;
            return false;
        }
        let stood_s = bus.stood_s.unwrap_or(0.0) + dt;
        if stood_s < stands_s {
            bus.stood_s = Some(stood_s);
            return false;
        }
        *bus = BusRun {
            stood_s: None,
            left: Some((here, stop)),
        };
        true
    }
}

/// Leaves a bus only the roads it keeps to, if any are among those that lead
/// on: those with stops first, else main roads, and of those straight on
/// before a turn.
pub(super) fn keep_to_route<'a>(
    onward: &mut Vec<(TileId, Vec<usize>, Way)>,
    lane: impl Fn(TileId, usize) -> Option<&'a Lane>,
) {
    let worth = |(tile, numbers, way): &(TileId, Vec<usize>, Way)| {
        let last = numbers.last().and_then(|number| lane(*tile, *number));
        let road = last.map_or(0, |lane| match lane.class {
            _ if !lane.bus_stops.is_empty() => 3,
            RoadClass::Major => 2,
            RoadClass::Minor => 1,
            RoadClass::Motorway | RoadClass::Street => 0,
        });
        (road.min(2), *way == Way::On, road)
    };
    if let Some(best) = onward.iter().map(worth).max() {
        onward.retain(|way| worth(way) == best);
    }
}

/// Puts a tile's bus stops on the lanes beside them, and places for buses to
/// appear at on those lanes: one to `stops_per_bus` stops.
pub(super) fn add_stops(tile: &BuiltTile, lanes: &mut [Lane], stops_per_bus: f64, seed: u64) {
    if lanes.iter().all(|lane| !takes_buses(lane.class)) {
        return;
    }
    let stops = fittings(tile, &road_marks(tile))
        .into_iter()
        .filter(|thing| matches!(thing.kind, FittingKind::BusStop | FittingKind::BusShelter));
    for stop in stops {
        let at = Geodetic::from_degrees(stop.point.latitude_deg, stop.point.longitude_deg, 0.0)
            .to_ecef();
        let nearest = lanes
            .iter()
            .enumerate()
            .filter(|(_, lane)| takes_buses(lane.class) && lane.index + 1 == lane.of)
            .filter_map(|(number, lane)| {
                let (gone_m, beside_m) = lane.beside(at)?;
                (beside_m > 0.0 && beside_m < lane.edge_m() + STOP_BESIDE_M)
                    .then_some((number, gone_m, beside_m))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((number, gone_m, _)) = nearest else {
            continue;
        };
        if let Some(lane) = lanes.get_mut(number) {
            // Not over the line it would wait at for the junction.
            let last_m = lane.length_m - lane.end_back_m;
            lane.bus_stops.push(gone_m.min(last_m));
        }
    }
    for (number, lane) in lanes.iter_mut().enumerate() {
        if lane.bus_stops.is_empty() {
            continue;
        }
        lane.bus_stops.sort_by(f64::total_cmp);
        lane.bus_stops
            .dedup_by(|next, kept| *next - *kept < STOPS_APART_M);
        let mut rng = SeededRng::new(seed).fork(0x0b05_0000 + number as u64);
        let id = rng.next_u64();
        let gone_m = lane.length_m * rng.range(0.1, 0.9);
        // Buses run to a timetable, so more of them stay out in quiet hours.
        let off_below = rng.next_f64() * QUIET_HOUR_SHARE;
        if rng.next_f64() * stops_per_bus.max(0.0) > lane.bus_stops.len() as f64 {
            continue;
        }
        let along_m = if lane.forward {
            gone_m
        } else {
            lane.length_m - gone_m
        };
        let Some((home, _)) = lane.place(along_m, 0.0) else {
            continue;
        };
        lane.slots.push(Slot {
            id,
            along_m,
            home: home.to_ecef(),
            off_below,
            out: false,
            bus: true,
        });
    }
}

/// Whether buses run on roads of a kind.
fn takes_buses(class: RoadClass) -> bool {
    matches!(class, RoadClass::Major | RoadClass::Minor)
}

impl Lane {
    /// How far from the middle of the road the edge by this lane is, for the
    /// lane by the edge, in metres.
    fn edge_m(&self) -> f64 {
        self.side_m + self.half_wide_m
    }

    /// How far from the start of the lane, and how far to the right of the
    /// middle of the road as its cars go, a place is, in metres. `None` for one
    /// that is not beside it.
    fn beside(&self, at: DVec3) -> Option<(f64, f64)> {
        let local = self.frame.to_local(at);
        let (east, north) = (local.x, -local.z);
        let mut gone_m = 0.0;
        let mut best: Option<(f64, f64)> = None;
        for pair in self.line.windows(2) {
            let [a, b] = pair else { continue };
            let way = (b.0 - a.0, b.1 - a.1);
            let length_m = way.0.hypot(way.1);
            if length_m <= 0.0 {
                continue;
            }
            let from = (east - a.0, north - a.1);
            let along_m = (from.0 * way.0 + from.1 * way.1) / length_m;
            let right_m = (from.0 * way.1 - from.1 * way.0) / length_m;
            if (0.0..=length_m).contains(&along_m)
                && best.is_none_or(|(_, known): (f64, f64)| right_m.abs() < known.abs())
            {
                best = Some((gone_m + along_m, right_m));
            }
            gone_m += length_m;
        }
        best.map(|(along_m, right_m)| {
            if self.forward {
                (along_m, right_m)
            } else {
                (self.length_m - along_m, -right_m)
            }
        })
    }
}

impl TrafficCar {
    /// Where someone stands who has just got off a bus by its front door.
    fn door(&self) -> Geodetic {
        let ahead_m = self.half_m.1 * 2.0 * DOOR_AHEAD;
        beside(
            self.place,
            self.heading_rad,
            ahead_m,
            self.half_m.0 + OFF_ASIDE_M,
        )
    }

    /// Whether someone may get on or off it now.
    fn is_open(&self) -> bool {
        self.at_stop() && self.wreck_s.is_none()
    }
}

impl Player {
    /// Whether something else says where they are: a big wheel, a train, a
    /// bus or a bench.
    pub(in crate::play::server) fn is_carried(&self) -> bool {
        self.seat.is_some() || self.berth.is_some() || self.bus.is_some() || self.sits.is_some()
    }
}

impl PlayServer {
    /// What a ride costs, in cents.
    fn bus_fare_cents(&self) -> i64 {
        (self.traffic.rules.bus_fare.max(0.0) * 100.0).round() as i64
    }

    /// The bus standing at a stop that a player on foot is at the door of.
    fn bus_in_reach(&self, player: &Player) -> Option<&TrafficCar> {
        let on_foot = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive()
            && !player.composure.is_down();
        let here = player.place.to_ecef();
        self.traffic
            .cars
            .iter()
            .filter(|_| on_foot)
            .filter(|car| car.is_open())
            .find(|car| car.door().to_ecef().distance(here) <= DOOR_REACH_M)
    }

    /// What a player on a bus or at the door of one is told.
    pub(in crate::play::server) fn bus_prompt(&self, player: &Player) -> Option<String> {
        if let Some(seat) = player.bus {
            return Some(
                if seat.leaving {
                    "You get off at the next stop"
                } else {
                    "Press E to get off at the next stop"
                }
                .to_owned(),
            );
        }
        self.bus_in_reach(player)?;
        let fare = self.bus_fare_cents();
        Some(if player.inventory.money_cents < fare {
            format!("The bus is {} and you are short", money_text(fare))
        } else {
            format!("Press E to get on the bus: {}", money_text(fare))
        })
    }

    /// The use key on a bus or at the door of one. Returns whether it was for
    /// the bus.
    pub(in crate::play::server) fn use_bus(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let bus = self.bus_in_reach(player).map(|car| car.id);
        let fare = self.bus_fare_cents();
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if let Some(seat) = &mut player.bus {
            seat.leaving = true;
            return true;
        }
        let Some(bus) = bus else {
            return false;
        };
        if player.inventory.pay(fare).is_ok() {
            player.bus = Some(BusSeat {
                bus,
                leaving: false,
            });
            player.surf = None;
            self.traffic.watch.got_on_bus += 1;
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "a player got on a bus");
        }
        true
    }

    /// Carries whoever rides a bus, and lets them off.
    pub(in crate::play::server) fn step_bus_riders(
        &mut self,
        inputs: &PlayerInputs,
        context: &mut ServerContext<'_>,
    ) {
        let area = self.config.area;
        for (peer, player) in &mut self.players {
            let Some(seat) = player.bus else {
                continue;
            };
            let facing = inputs
                .of(*peer)
                .map_or(player.character.facing_rad, |input| {
                    f64::from(input.heading_rad)
                });
            let bus = self.traffic.cars.iter().find(|car| car.id == seat.bus);
            let goes_on = bus.filter(|bus| {
                // The service ends where another server's streets begin.
                let ours = area.is_none_or(|area| {
                    area.contains(bus.place.latitude_rad, bus.place.longitude_rad)
                });
                let gets_off = seat.leaving && bus.is_open();
                ours && !gets_off && bus.wreck_s.is_none() && player.character.is_alive()
            });
            if let Some(bus) = goes_on {
                player.place = bus.place;
                player.climb_m_s = 0.0;
                player.above_m = 0.0;
                player.speed_m_s = bus.driver.speed_m_s as f32;
                player.sprinting = false;
                player.character.position = DVec3::new(0.0, player.place.height_m, 0.0);
                player.character.velocity = DVec3::ZERO;
                player.character.facing_rad = facing;
                player.character.mode = Mode::OnFoot;
                continue;
            }
            if let Some(bus) = bus {
                player.place = bus.door();
            }
            let (health, stamina_s) = (player.character.health, player.character.stamina_s);
            player.character = Character::new(DVec3::ZERO, facing, &self.character_rules);
            player.character.health = health;
            player.character.stamina_s = stamina_s;
            player.speed_m_s = 0.0;
            player.bus = None;
            self.traffic.watch.got_off_bus += 1;
            context
                .ports
                .telemetry
                .log(Severity::Info, "play", "a player got off a bus");
        }
    }
}

/// A bus that stands at a stop with its doors open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct OpenBus {
    /// Which bus.
    pub(in crate::play::server) id: u64,
    /// Where someone stands who has just got off by its front door.
    pub(in crate::play::server) door: Geodetic,
}

impl Traffic {
    /// The buses that stand at a stop now.
    pub(in crate::play::server) fn open_buses(&self) -> Vec<OpenBus> {
        self.cars
            .iter()
            .filter(|car| car.is_open())
            .map(|car| OpenBus {
                id: car.id,
                door: car.door(),
            })
            .collect()
    }

    /// Whether a bus is still in service.
    pub(in crate::play::server) fn is_running(&self, bus: u64) -> bool {
        self.cars
            .iter()
            .any(|car| car.id == bus && car.wreck_s.is_none())
    }

    /// Where people wait for buses: by the front door of one that stands at
    /// each stop.
    pub(in crate::play::server) fn waiting_places(&self) -> Vec<Geodetic> {
        let (half_wide_m, long_m) = (f64::from(BUS_SIZE_M.x) * 0.5, f64::from(BUS_SIZE_M.z));
        self.lanes
            .values()
            .flatten()
            .flat_map(|lane| {
                lane.bus_stops.iter().filter_map(move |stop_m| {
                    let door_m = stop_m - long_m * (0.5 - DOOR_AHEAD);
                    let along_m = if lane.forward {
                        door_m
                    } else {
                        lane.length_m - door_m
                    };
                    let (at, heading_rad) = lane.place(along_m, lane.height_m(along_m))?;
                    Some(beside(at, heading_rad, 0.0, half_wide_m + OFF_ASIDE_M))
                })
            })
            .collect()
    }
}

/// The place some metres ahead of another and to the right of it, facing
/// `heading_rad`.
fn beside(at: Geodetic, heading_rad: f64, ahead_m: f64, right_m: f64) -> Geodetic {
    let (sin, cos) = heading_rad.sin_cos();
    let offset = DVec3::new(
        sin * ahead_m + cos * right_m,
        0.0,
        -cos * ahead_m + sin * right_m,
    );
    Geodetic::from_ecef(LocalFrame::at(at).to_world(offset))
}
