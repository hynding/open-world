//! Buses: cars in traffic that are long, keep to roads with bus stops, and
//! stand at each stop for a while.

use super::super::railway::{Controls, Hands, distance_words};
use super::super::{PlayServer, Player};
use super::{CarShape, Lane, Ride, Slot, Traffic, TrafficCar, Way};
use crate::play::server::offered::{BUS_DOOR_M, Sight};
use crate::{PlayerInputs, ServerContext};
use ow_built::GeoPoint;
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Vec3, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;
use ow_traffic::RoadClass;

/// The size of a bus: width, height and length, in metres.
const BUS_SIZE_M: Vec3 = Vec3::new(2.55, 3.05, 12.0);
/// How far ahead of its front a bus driver starts to stop for a stop, in
/// metres.
pub(super) const BUS_LOOKS_M: f64 = 60.0;
/// How far short of a stop a bus counts as at it, once it stands, in metres.
pub(super) const AT_STOP_M: f64 = 5.0;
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
pub(super) const OFF_ASIDE_M: f64 = 1.0;
/// More than any bus, tram or train is long, in metres.
const LONGEST_M: f64 = 400.0;
/// How near to where they would get off someone must be to get on, in metres.
const DOOR_REACH_M: f64 = 2.5;

/// A bus or a tram, as whoever rides one has it.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Carrier {
    pub(in crate::play::server) id: u64,
    /// What it is, as a sentence names it.
    pub(in crate::play::server) name: &'static str,
    /// Where whoever rides it is.
    pub(in crate::play::server) place: Geodetic,
    /// Which way it goes there, as a compass heading in radians.
    pub(in crate::play::server) heading_rad: f64,
    /// How fast it goes, in metres per second.
    pub(in crate::play::server) speed_m_s: f64,
    /// Where someone stands who has just got off by each of its doors.
    pub(in crate::play::server) doors: Vec<Geodetic>,
    /// Whether someone may get on or off now.
    pub(in crate::play::server) is_open: bool,
    /// Whether it is still in service.
    pub(in crate::play::server) runs: bool,
    /// What a ride costs, in dollars.
    pub(in crate::play::server) fare: f64,
    /// Who has called it, if it is a cab: they pay, and whoever gets in with them does not.
    pub(in crate::play::server) called_by: Option<PeerId>,
    /// Where it is driven from, if a player may.
    pub(in crate::play::server) cab: Option<Cab>,
}

/// The cab of a train or a tram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Cab {
    /// Where whoever drives is.
    pub(in crate::play::server) place: Geodetic,
    /// Where someone stands who is at its door on either side.
    pub(in crate::play::server) doors: [Geodetic; 2],
    /// Whether a player may get in and drive now.
    pub(in crate::play::server) is_free: bool,
}

impl Carrier {
    /// What it costs somebody to get on, in cents.
    fn fare_cents(&self, who: PeerId) -> i64 {
        if self.called_by.is_some_and(|caller| caller != who) {
            return 0;
        }
        (self.fare.max(0.0) * 100.0).round() as i64
    }

    /// The door nearest a place, and how far off that is, in metres.
    fn nearest_door(&self, at: DVec3) -> Option<(Geodetic, f64)> {
        self.doors
            .iter()
            .map(|door| (*door, door.to_ecef().distance(at)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How far a place is from the nearest door of its cab, in metres, if a
    /// player may get in there.
    fn cab_away_m(&self, at: DVec3) -> Option<f64> {
        let cab = self.cab.filter(|cab| cab.is_free)?;
        cab.doors
            .iter()
            .map(|door| door.to_ecef().distance(at))
            .min_by(f64::total_cmp)
    }
}

/// What whoever rides a bus or a tram is told of where it goes.
#[derive(Debug, Clone, PartialEq, Default)]
pub(in crate::play::server) struct Goes {
    /// The number of its line and where that ends.
    pub(in crate::play::server) line: Option<(u8, String)>,
    /// The name of the next stop.
    pub(in crate::play::server) next: Option<String>,
}

/// A place on a bus or a tram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct BusSeat {
    /// Which one.
    pub(in crate::play::server) bus: u64,
    /// Whether the rider has asked to get off.
    pub(in crate::play::server) leaving: bool,
    /// What each one who rides with them pays, in cents.
    pub(in crate::play::server) fare_cents: i64,
    /// What they hold down, if they sit in the cab and drive.
    pub(in crate::play::server) drives: Option<Hands>,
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
    /// Whether it is a bus that stands at a stop, or a garbage truck before a house.
    pub(super) fn at_stop(&self) -> bool {
        self.stood_s().is_some()
    }

    /// How long it has stood there, in seconds.
    pub(super) fn stood_s(&self) -> Option<f64> {
        self.bus?.stood_s
    }

    /// Whether it is going nowhere for now: a wreck, stopped after a crash,
    /// without its rider, or a bus at a stop.
    pub(super) fn goes_nowhere(&self) -> bool {
        self.wreck_s.is_some()
            || self.halted_s > 0.0
            || self.stands_broken()
            || self.is_riderless()
            || self.at_stop()
            || self.is_at_errand()
            || (self.is_off_the_lanes() && self.driver.speed_m_s < 0.1)
    }

    /// The next of the `stops` a bus is to stand at on the lane it is on, and how far
    /// the front of the bus has to go to it, in metres.
    pub(super) fn stop_ahead(&self, lane: &Lane, stops: &[f64]) -> Option<(usize, f64)> {
        let bus = self.bus?;
        let front_m = lane.gone_m(self.driver.along_m) + self.half_m.1;
        stops
            .iter()
            .enumerate()
            .map(|(number, at_m)| (number, at_m - front_m))
            .find(|(number, gap_m)| {
                *gap_m > -PAST_STOP_M && bus.left != Some(((self.tile, self.lane), *number))
            })
    }

    /// Has it stand at nothing any more.
    pub(super) fn stops_standing(&mut self) {
        if let Some(bus) = &mut self.bus {
            bus.stood_s = None;
        }
    }

    /// Whether the last place it stood at was the one with a number on the lane it is on.
    pub(super) fn has_been_at(&self, number: usize) -> bool {
        self.bus
            .is_some_and(|bus| bus.left == Some(((self.tile, self.lane), number)))
    }

    /// Stands a bus at a stop once it has come to it, for `stands_s` seconds.
    /// Returns whether it sets off again now.
    /// Within `there_m` metres of it is near enough.
    pub(super) fn stand_at(
        &mut self,
        stop: usize,
        (gap_m, there_m): (f64, f64),
        dt: f64,
        stands_s: f64,
    ) -> bool {
        let here = (self.tile, self.lane);
        let stands = self.driver.speed_m_s < STANDS_BELOW_M_S && gap_m < there_m;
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
/// on: those with stops first, else main roads for a bus and
/// streets for a garbage or an ice cream truck or a sweeper, and of those straight on before a turn.
pub(super) fn keep_to_route<'a>(
    ride: Ride,
    onward: &mut Vec<(TileId, Vec<usize>, Way)>,
    lane: impl Fn(TileId, usize) -> Option<&'a Lane>,
) {
    let worth = |(tile, numbers, way): &(TileId, Vec<usize>, Way)| {
        let last = numbers.last().and_then(|number| lane(*tile, *number));
        let road = last.map_or(0, |lane| match lane.class {
            _ if matches!(
                ride,
                Ride::GarbageTruck | Ride::IceCreamTruck | Ride::Sweeper
            ) =>
            {
                match lane.class {
                    _ if !lane.bins_m.is_empty() => 3,
                    RoadClass::Street => 2,
                    RoadClass::Minor => 1,
                    RoadClass::Major | RoadClass::Motorway => 0,
                }
            }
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

/// Puts the bus stops of a tile, which stand at `stops`, on the lanes beside them, and places for buses to
/// appear at on those lanes: one to `stops_per_bus` stops.
pub(super) fn add_stops(stops: &[GeoPoint], lanes: &mut [Lane], stops_per_bus: f64, seed: u64) {
    if lanes.iter().all(|lane| !takes_buses(lane.class)) {
        return;
    }
    for stop in stops {
        let at = Geodetic::from_degrees(stop.latitude_deg, stop.longitude_deg, 0.0).to_ecef();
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
            ride: Ride::Bus,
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
    pub(super) fn edge_m(&self) -> f64 {
        self.side_m + self.half_wide_m
    }

    /// How far from the start of the lane, and how far to the right of the
    /// middle of the road as its cars go, a place is, in metres. `None` for one
    /// that is not beside it.
    pub(super) fn beside(&self, at: DVec3) -> Option<(f64, f64)> {
        let local = self.frame.to_local(at);
        let (east, north) = (local.x, -local.z);
        let mut gone_m = 0.0;
        let mut best: Option<(f64, f64)> = None;
        for pair in self.line.windows(2) {
            let [a, b] = pair else { continue };
            let way = (b.0 - a.0, b.1 - a.1);
            let length_m = hypot(way.0, way.1);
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
    /// bus, a bench, what a friend drives or a rescue crew.
    pub(in crate::play::server) fn is_carried(&self) -> bool {
        self.seat.is_some()
            || self.berth.is_some()
            || self.bus.is_some()
            || self.along.is_some()
            || self.sits.is_some()
            || self.at_chess.is_some()
            || self.at_pier.is_some()
            || self.on_rings.is_some()
            || self.at_play.is_some()
            || self.hoist.is_some()
            || self.fetched.is_some()
    }
}

impl PlayServer {
    /// Every bus and tram there is.
    fn carriers(&self) -> impl Iterator<Item = Carrier> + '_ {
        let fare = self.traffic.rules.bus_fare;
        let buses = self.traffic.cars.iter().filter(|car| car.ride == Ride::Bus);
        buses
            .map(move |car| Carrier {
                id: car.id,
                name: "bus",
                place: car.place,
                heading_rad: car.heading_rad,
                speed_m_s: car.driver.speed_m_s,
                doors: vec![car.door()],
                is_open: car.is_open(),
                runs: car.wreck_s.is_none(),
                fare,
                called_by: None,
                cab: None,
            })
            .chain(self.cab_carriers())
            .chain(self.trams.carriers())
            .chain(self.railway.carriers())
    }

    /// The bus, tram or train that a player on foot is at a door of, and
    /// whether that is the one of its cab.
    fn bus_in_reach(&self, player: &Player) -> Option<(Carrier, bool)> {
        let on_foot = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive()
            && !player.composure.is_down();
        if !on_foot {
            return None;
        }
        let here = player.place.to_ecef();
        let mut by = self.carriers().filter(|carrier| {
            super::super::town::apart_within(carrier.place, player.place, LONGEST_M).is_some()
        });
        by.find_map(|mut carrier| {
            // Somebody may have got in a moment ago.
            let mut seats = self.players.values().filter_map(|player| player.bus);
            if seats.any(|seat| seat.bus == carrier.id && seat.drives.is_some()) {
                carrier.cab = None;
            }
            let door_m = carrier
                .nearest_door(here)
                .filter(|_| carrier.is_open)
                .map_or(f64::MAX, |(_, away_m)| away_m);
            let cab_m = carrier.cab_away_m(here).unwrap_or(f64::MAX);
            (door_m.min(cab_m) <= DOOR_REACH_M).then_some((carrier, cab_m < door_m))
        })
    }

    /// Where whoever rides in a seat at a place would stand who got off there and then.
    pub(in crate::play::server) fn beside_carrier(
        &self,
        seat: BusSeat,
        at: Geodetic,
    ) -> Option<Geodetic> {
        let carrier = self.carriers().find(|carrier| carrier.id == seat.bus)?;
        let cab = carrier.cab.filter(|_| seat.drives.is_some());
        cab.and_then(|cab| cab.doors.first().copied())
            .or_else(|| carrier.nearest_door(at.to_ecef()).map(|(door, _)| door))
    }

    /// What a player on a bus or a tram or at the door of one is told.
    pub(in crate::play::server) fn bus_prompt(
        &self,
        player: &Player,
        peer: PeerId,
    ) -> Option<String> {
        if let Some(prompt) = self.cab_prompt(player) {
            return Some(prompt);
        }
        if let Some(seat) = player.bus
            && seat.drives.is_some()
        {
            return self.driver_prompt(&seat);
        }
        if let Some(seat) = player.bus {
            let goes = self.goes_of(seat.bus);
            let stop = goes.next.as_deref().unwrap_or("the next stop");
            // With its doors open one gets off right here, and not where it goes next.
            let stands_open = self
                .carriers()
                .any(|carrier| carrier.id == seat.bus && carrier.is_open);
            return Some(if stands_open {
                match (goes.line, goes.next.as_deref()) {
                    (Some((number, end)), _) => {
                        format!("{number} to {end}. Press E to get off here")
                    }
                    (None, Some(stop)) => format!("Next stop {stop}. Press E to get off here"),
                    (None, None) => "Press E to get off here".to_owned(),
                }
            } else if seat.leaving {
                format!("You get off at {stop}")
            } else if let Some((number, end)) = goes.line {
                format!("{number} to {end}. Press E to get off at {stop}")
            } else if self.railway.is_running(seat.bus) && goes.next.is_none() {
                "Press E to get off where the train stops".to_owned()
            } else {
                format!("Press E to get off at {stop}")
            });
        }
        let (carrier, is_cab) = self.bus_in_reach(player)?;
        if is_cab {
            return Some(format!("Press E to drive the {}", carrier.name));
        }
        let goes = self.goes_of(carrier.id);
        let (name, fare) = (carrier.name, carrier.fare_cents(peer));
        Some(if carrier.called_by.is_some() && fare == 0 {
            "Press E to get in the cab".to_owned()
        } else if carrier.called_by.is_some() {
            format!("Press E to get in the cab: {}", money_text(fare))
        } else if fare == 0 {
            format!("Press E to get on the {name}")
        } else if player.inventory.money_cents < fare {
            format!("The {name} is {} and you are short", money_text(fare))
        } else {
            let fare = money_text(fare);
            match (goes.line, goes.next) {
                (Some((number, end)), _) => {
                    format!("Press E to get on the {name} {number} to {end}: {fare}")
                }
                (None, Some(stop)) if matches!(name, "tram" | "train") => {
                    format!("Press E to get on the {name} to {stop}: {fare}")
                }
                _ => format!("Press E to get on the {name}: {fare}"),
            }
        })
    }

    /// The door of the bus, the tram or the cab those words are about.
    pub(in crate::play::server) fn bus_sight(&self, player: &Player) -> Option<Sight> {
        let here = player.place.to_ecef();
        let (carrier, is_cab) = self.bus_in_reach(player)?;
        let away_m = |door: &Geodetic| door.to_ecef().distance(here);
        let doors = match carrier.cab.as_ref().filter(|_| is_cab) {
            Some(cab) => cab.doors.to_vec(),
            None => carrier.doors.clone(),
        };
        let door = doors
            .into_iter()
            .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))?;
        let to_it_rad = carrier.heading_rad + std::f64::consts::FRAC_PI_2;
        Some(Sight::spot(door, to_it_rad, BUS_DOOR_M))
    }

    /// What whoever drives a train or a tram reads.
    fn driver_prompt(&self, seat: &BusSeat) -> Option<String> {
        if seat.leaving {
            return Some("Stop to get out".to_owned());
        }
        let words = self
            .railway
            .cab_words(seat.bus)
            .or_else(|| self.trams.cab_words(seat.bus))?;
        let station = self
            .railway
            .next_station(seat.bus, &self.config.train_stations);
        Some(match station {
            Some((name, away_m)) if self.railway.has_to_brake(seat.bus, away_m) => {
                let away = distance_words(away_m);
                format!("{name} in {away}. Hold S to stop there. {words}")
            }
            Some((name, away_m)) => format!("{name} in {}. {words}", distance_words(away_m)),
            None => match self
                .trams
                .next_station(seat.bus, &self.config.tram_stations)
            {
                Some(name) => format!("Next stop {name}. {words}"),
                None => words,
            },
        })
    }

    /// Has a player who drives a train or a tram go to its other end.
    /// Returns whether they drive one.
    pub(in crate::play::server) fn change_ends(&mut self, peer: PeerId) -> bool {
        self.railway.change_ends(peer) || self.trams.change_ends(peer)
    }

    /// The use key on a bus or a tram or at the door of one. Returns whether
    /// it was for that.
    pub(in crate::play::server) fn use_bus(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let carrier = self.bus_in_reach(player);
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if let Some(seat) = &mut player.bus {
            let asks = !std::mem::replace(&mut seat.leaving, true);
            let cab = seat.bus;
            if asks && self.traffic.is_between_stops(cab) {
                let at = player.place.to_ecef();
                self.noise.make(NoiseKind::StopBell, at, 0.0);
            }
            self.stop_cab(cab);
            return true;
        }
        let Some((carrier, is_cab)) = carrier else {
            return false;
        };
        let fare_cents = if is_cab { 0 } else { carrier.fare_cents(peer) };
        if player.inventory.pay(fare_cents).is_ok() {
            player.bus = Some(BusSeat {
                bus: carrier.id,
                leaving: false,
                // Whoever they have along rides in their cab for nothing.
                fare_cents: if carrier.called_by.is_some() {
                    0
                } else {
                    fare_cents
                },
                drives: is_cab.then(Hands::default),
            });
            player.surf = None;
            if fare_cents > 0 && matches!(carrier.name, "bus" | "tram") {
                let at = player.place.to_ecef();
                self.noise.make(NoiseKind::FareTaken, at, 0.0);
            }
            match carrier.name {
                "tram" => self.trams.watch.got_on += 1,
                "train" | "freight train" => self.railway.watch.got_on += 1,
                "cab" => self.traffic.watch.got_in_cab += 1,
                _ => self.traffic.watch.got_on_bus += 1,
            }
            if is_cab {
                self.railway.watch.took_controls += 1;
            }
            let line = format!("a player got on a {}", carrier.name);
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        true
    }

    /// Carries whoever rides a bus or a tram, and lets them off.
    pub(in crate::play::server) fn step_bus_riders(
        &mut self,
        inputs: &PlayerInputs,
        context: &mut ServerContext<'_>,
    ) {
        self.railway.controls.clear();
        self.trams.controls.clear();
        if self.players.values().all(|player| player.bus.is_none()) {
            return;
        }
        let area = self.config.area;
        let carriers: Vec<Carrier> = self.carriers().collect();
        for (peer, player) in &mut self.players {
            let Some(seat) = player.bus else {
                continue;
            };
            if let Some(held) = seat.drives
                && let Some(input) = inputs.of(*peer)
            {
                let hands = Hands::of(input);
                let controls = (*peer, Controls::of(input));
                self.railway.controls.insert(seat.bus, controls);
                self.trams.controls.insert(seat.bus, controls);
                if hands.steers != 0 && hands.steers != held.steers {
                    self.railway.set_points(*peer, hands.steers);
                }
                if hands.hoots && !held.hoots {
                    self.railway.hoot(*peer);
                    self.trams.hoot(*peer);
                }
                player.bus = Some(BusSeat {
                    drives: Some(hands),
                    ..seat
                });
            }
            let facing = inputs
                .of(*peer)
                .map_or(player.character.facing_rad, |input| {
                    f64::from(input.heading_rad)
                });
            let carrier = carriers.iter().find(|carrier| carrier.id == seat.bus);
            let goes_on = carrier.filter(|carrier| {
                // The service ends where another server's streets begin.
                let ours = area.is_none_or(|area| {
                    area.contains(carrier.place.latitude_rad, carrier.place.longitude_rad)
                });
                let stands = seat.drives.is_some() && carrier.speed_m_s < STANDS_BELOW_M_S;
                let gets_off = seat.leaving && (carrier.is_open || stands);
                ours && !gets_off && carrier.runs && player.character.is_alive()
            });
            if let Some(carrier) = goes_on {
                player.place = match carrier.cab {
                    Some(cab) if seat.drives.is_some() => cab.place,
                    _ => carrier.place,
                };
                player.climb_m_s = 0.0;
                player.above_m = 0.0;
                player.speed_m_s = carrier.speed_m_s as f32;
                player.sprinting = false;
                player.character.position = DVec3::new(0.0, player.place.height_m, 0.0);
                player.character.velocity = DVec3::ZERO;
                // They sit facing the way it goes, whatever they look at, and the view keeps
                // behind that.
                player.character.facing_rad = carrier.heading_rad;
                player.character.mode = Mode::OnFoot;
                continue;
            }
            let door = carrier.and_then(|carrier| {
                // The side they face, as near as may be.
                let here = LocalFrame::at(carrier.place);
                let ahead = here.to_world(DVec3::new(facing.sin() * 2.0, 0.0, -facing.cos() * 2.0));
                if seat.drives.is_some()
                    && let Some(cab) = carrier.cab
                {
                    let doors = cab.doors.iter().copied();
                    return doors
                        .map(|door| (door, door.to_ecef().distance(ahead)))
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                }
                carrier.nearest_door(ahead)
            });
            if let Some((door, _)) = door {
                player.place = door;
            }
            let (health, stamina_s) = (player.character.health, player.character.stamina_s);
            player.character = Character::new(DVec3::ZERO, facing, &self.character_rules);
            player.character.health = health;
            player.character.stamina_s = stamina_s;
            player.speed_m_s = 0.0;
            player.bus = None;
            let name = carrier.map_or("bus", |carrier| carrier.name);
            match name {
                "tram" => self.trams.watch.got_off += 1,
                "train" | "freight train" => self.railway.watch.got_off += 1,
                "cab" => self.traffic.watch.got_out_of_cab += 1,
                _ => self.traffic.watch.got_off_bus += 1,
            }
            let line = format!("a player got off a {name}");
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
    }
}

/// How far from the path beside a road someone getting off a bus may be to
/// walk on along it, in metres.
pub(in crate::play::server) const PATH_WITHIN_M: f64 = 9.0;

/// The most stops someone rides on a bus.
const RIDES_MOST: u64 = 3;

/// A door of a bus or a tram that stands at a stop with its doors open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct OpenBus {
    /// Which bus or tram.
    pub(in crate::play::server) id: u64,
    /// Where someone stands who has just got off by it.
    pub(in crate::play::server) door: Geodetic,
    /// How far from there the path they walk on along may be, in metres.
    pub(in crate::play::server) path_within_m: f64,
    /// The most stops someone rides on it.
    pub(in crate::play::server) rides_most: u64,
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
                path_within_m: PATH_WITHIN_M,
                rides_most: RIDES_MOST,
            })
            .collect()
    }

    /// Whether this is a bus that goes, and not one that stands at a stop with its doors open.
    fn is_between_stops(&self, bus: u64) -> bool {
        let mut cars = self.cars.iter();
        cars.any(|car| car.id == bus && car.ride == Ride::Bus && !car.is_open())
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
pub(super) fn beside(at: Geodetic, heading_rad: f64, ahead_m: f64, right_m: f64) -> Geodetic {
    let (sin, cos) = heading_rad.sin_cos();
    let offset = DVec3::new(
        sin * ahead_m + cos * right_m,
        0.0,
        -cos * ahead_m + sin * right_m,
    );
    Geodetic::from_ecef(LocalFrame::at(at).to_world(offset))
}
