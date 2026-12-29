//! Ice cream trucks: on a warm afternoon one goes slowly along the streets where people
//! live, playing its tune, and stops for whoever waits at the kerb.
//!
//! One is a car in traffic that stops as a bus does, at places of its own and wherever it
//! sees somebody. It sells through the window on its right side.

use super::super::{PlayServer, Player};
use super::buses::beside;
use super::{APPEAR_WITHIN_M, CarShape, Lane, NOT_WITHIN_M, Ride, Slot, Traffic, TrafficCar};
use crate::ServerContext;
use crate::ice_cream_truck_mesh::{ICE_CREAM_TRUCK_M, WINDOW_BEHIND_FRONT_M};
use ow_character::Mode;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, StandIn};
use ow_traffic::{IceCreamRules, RoadClass};
use std::collections::BTreeMap;

/// What the trucks are painted.
pub(super) const TRUCK_PAINT: [f32; 4] = [0.82, 0.8, 0.74, 1.0];
/// What one sells.
const ICE_CREAM: &str = "ice-cream";
/// The fewest houses with bins on a street for a truck to stop there of itself, or to come
/// out there.
const HOMES_FROM: usize = 2;
/// Of a street from its start, where a truck stops of itself, and between which shares one
/// comes out.
const STOPS_AT: f64 = 0.6;
const BEGINS: (f64, f64) = (0.05, 0.4);
/// How far off a lane somebody is no longer beside it, in metres on its left.
const LEFT_OF_ROAD_M: f64 = 0.5;
/// Places where somebody waits are told apart by stretches of a lane this long, in metres,
/// so that a truck stops once for each.
const WAITS_APART_M: f64 = 15.0;
/// The numbers of those stretches begin here, after all the stops of a lane.
const WAITING_FROM: usize = 1 << 16;
/// How far short of where it means to stop one counts as there, once it stands, in metres.
pub(super) const AT_WINDOW_M: f64 = 2.5;
/// Whoever goes slower than this stands still, in metres per second.
const STILL_BELOW_M_S: f32 = 0.5;
/// Whoever is this near a truck need not stand still for it to stop, in metres from its middle:
/// they are on their way to it.
const COMES_UP_M: f64 = 13.0;
/// How far off its side whoever buys stands, in metres.
const BUYS_ASIDE_M: f64 = 0.7;
/// How far off its side somebody who waits by the kerb is out of its way, in metres. It goes
/// slowly, and up to them.
const PAST_THEM_M: f64 = 0.25;
/// Mixed into the number of a tile for its trucks.
const TRUCK_SALT: u64 = 0x6963_6563;

/// The size and stance of an ice cream truck whose balance point is `ground_drop` metres
/// above the road.
pub(super) fn shape(ground_drop: f32) -> CarShape {
    CarShape {
        size: ICE_CREAM_TRUCK_M,
        ground_drop,
    }
}

/// Puts places for trucks to stop and to appear at on the streets of a tile, once the bins
/// of its houses are on them.
pub(super) fn add_rounds(lanes: &mut [Lane], seed: u64) {
    for (number, lane) in lanes.iter_mut().enumerate() {
        if lane.class != RoadClass::Street || lane.bins_m.len() < HOMES_FROM {
            continue;
        }
        lane.ice_cream_m
            .push((lane.length_m - lane.end_back_m) * STOPS_AT);
        let mut rng = SeededRng::new(seed ^ TRUCK_SALT).fork(number as u64);
        let id = rng.next_u64();
        let gone_m = lane.length_m * rng.range(BEGINS.0, BEGINS.1);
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
            off_below: 0.0,
            out: false,
            ride: Ride::IceCreamTruck,
        });
    }
}

/// The place where the next truck comes out, if there is one: of those that are far enough
/// from every truck there is among the cars, the one nearest to one of the `players`, who will
/// not see it appear, and best on its way to them.
pub(super) fn next_out(
    rules: &IceCreamRules,
    cars: &[TrafficCar],
    lanes: &BTreeMap<TileId, Vec<Lane>>,
    players: &[DVec3],
) -> Option<(TileId, usize, usize)> {
    let trucks: Vec<DVec3> = cars
        .iter()
        .filter(|car| car.ride == Ride::IceCreamTruck)
        .map(|car| car.place.to_ecef())
        .collect();
    let of_tiles = lanes.iter().flat_map(|(tile, list)| {
        let of_lanes = list.iter().enumerate();
        of_lanes.map(move |(number, lane)| (*tile, number, lane))
    });
    of_tiles
        .flat_map(|(tile, number, lane)| {
            let slots = lane.slots.iter().enumerate();
            slots.map(move |(place, slot)| ((tile, number, place), lane, slot))
        })
        .filter(|(_, _, slot)| slot.ride == Ride::IceCreamTruck && !slot.out)
        .filter_map(|(at, lane, slot)| {
            let near = players
                .iter()
                .map(|player| (player.distance(slot.home), *player))
                .min_by(|a, b| a.0.total_cmp(&b.0))?;
            let (_, heading_rad) = lane.place(slot.along_m, 0.0)?;
            let to = LocalFrame::at(Geodetic::from_ecef(slot.home)).to_local(near.1);
            let comes = to.x * heading_rad.sin() - to.z * heading_rad.cos() > 0.0;
            Some((at, slot.home, near.0, comes))
        })
        .filter(|(_, home, away_m, _)| {
            (NOT_WITHIN_M..=APPEAR_WITHIN_M).contains(away_m)
                && trucks
                    .iter()
                    .all(|truck| truck.distance(*home) > rules.trucks_apart_m)
        })
        .min_by(|a, b| b.3.cmp(&a.3).then(a.2.total_cmp(&b.2)))
        .map(|(at, ..)| at)
}

/// How far behind the front of a truck the middle of its window is, in metres.
fn window_m() -> f64 {
    f64::from(WINDOW_BEHIND_FRONT_M)
}

impl TrafficCar {
    /// Whether it is an ice cream truck that goes on past somebody who stands `right_m` metres
    /// to the right of its middle, rather than stop short of them.
    pub(super) fn goes_past(&self, right_m: f64) -> bool {
        self.ride == Ride::IceCreamTruck && right_m > self.half_m.0 + PAST_THEM_M
    }

    /// Where whoever buys from an ice cream truck stands, if it sells now.
    fn sells_at(&self) -> Option<Geodetic> {
        let sells = self.ride == Ride::IceCreamTruck && self.at_stop() && self.wreck_s.is_none();
        sells.then(|| {
            beside(
                self.place,
                self.heading_rad,
                self.half_m.1 - window_m(),
                self.half_m.0 + BUYS_ASIDE_M,
            )
        })
    }
}

impl Traffic {
    /// Notes whether ice cream trucks are out at an hour of the day in some weather, and
    /// where players on foot are, in Earth-centred metres, each with whether they stand still,
    /// and where people from the street buy.
    pub(super) fn see_who_waits(
        &mut self,
        are_out: bool,
        waiting: Vec<(DVec3, bool)>,
        buying: Vec<DVec3>,
    ) {
        self.buying = buying;
        self.sells_ice_cream = are_out;
        self.waiting = waiting;
    }

    /// How ice cream trucks go round.
    pub(in crate::play::server) fn ice_cream(&self) -> &IceCreamRules {
        &self.ice_cream
    }

    /// The fastest an ice cream truck goes on a lane, in metres per second.
    pub(super) fn strolls_m_s(&self, car: &TrafficCar, lane: &Lane) -> f64 {
        if car.ride == Ride::IceCreamTruck && lane.class == RoadClass::Street {
            self.ice_cream.goes_m_s.max(1.0)
        } else {
            f64::MAX
        }
    }

    /// The next place an ice cream truck is to stand at on the lane it is on: where somebody
    /// waits, or one of its own. Gives how far its front has to go to it, in metres.
    pub(super) fn customer_ahead(&self, car: &TrafficCar, lane: &Lane) -> Option<(usize, f64)> {
        if !self.sells_ice_cream {
            return None;
        }
        let own = car.stop_ahead(lane, &lane.ice_cream_m);
        let front_m = lane.gone_m(car.driver.along_m) + car.half_m.1;
        let last_m = lane.length_m - lane.end_back_m;
        let near_m = self.ice_cream.sees_m + car.half_m.1;
        let here = car.place.to_ecef();
        let waits = self
            .waiting
            .iter()
            .filter(|(at, is_still)| {
                let away_m = at.distance(here);
                away_m < if *is_still { near_m } else { COMES_UP_M }
            })
            .filter_map(|(at, _)| {
                let (gone_m, beside_m) = lane.beside(*at)?;
                let is_beside = beside_m > lane.side_m - lane.half_wide_m + LEFT_OF_ROAD_M
                    && beside_m < lane.edge_m() + self.ice_cream.waits_beside_m;
                let stops_m = gone_m + window_m();
                let number = WAITING_FROM + (gone_m / WAITS_APART_M) as usize;
                // Not over the line it would wait at for the junction, and not if it has
                // been there.
                (is_beside && stops_m < last_m && !car.has_been_at(number))
                    .then_some((number, stops_m - front_m))
            })
            .filter(|(_, gap_m)| *gap_m > -AT_WINDOW_M * 0.5);
        waits.chain(own).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Whether somebody stands before the window of a truck.
    pub(super) fn has_customer(&self, car: &TrafficCar) -> bool {
        car.sells_at().is_some_and(|at| {
            let at = at.to_ecef();
            let near_m = self.ice_cream.calls_within_m;
            self.waiting
                .iter()
                .map(|(who, _)| who)
                .chain(&self.buying)
                .any(|who| who.distance(at) <= near_m)
        })
    }

    /// The windows of ice cream trucks that sell: a number for each truck where it stands, the
    /// place, and the compass direction the window faces, in radians.
    pub(in crate::play::server) fn windows_that_sell(
        &self,
    ) -> impl Iterator<Item = (u64, Geodetic, f64)> + '_ {
        self.cars.iter().filter_map(|car| {
            car.sells_at()?;
            let ahead_m = car.half_m.1 - window_m();
            let at = beside(car.place, car.heading_rad, ahead_m, car.half_m.0);
            // Another for each place it stands at, so that whoever bought at the last may
            // buy again.
            let stood = (car.driver.along_m.abs() / WAITS_APART_M) as u64;
            let faces_rad = car.heading_rad + std::f64::consts::FRAC_PI_2;
            Some((car.id.rotate_left(8) ^ stood, at, faces_rad))
        })
    }

    /// How far a place is from the nearest window that sells, in metres.
    fn ice_cream_from_m(&self, place: DVec3) -> Option<f64> {
        self.cars
            .iter()
            .filter_map(TrafficCar::sells_at)
            .map(|at| at.to_ecef().distance(place))
            .min_by(f64::total_cmp)
    }

    /// Has the ice cream trucks look as they are: their windows shut, or open.
    pub(super) fn show_windows(&self, world: &mut World) {
        let trucks = self.cars.iter().filter(|c| c.ride == Ride::IceCreamTruck);
        for car in trucks {
            let looks = if car.sells_at().is_some() {
                StandIn::IceCreamTruckSelling
            } else {
                StandIn::IceCreamTruck
            };
            if let Some(Appearance::Figure { kind, .. }) = world.get_mut::<Appearance>(car.entity)
                && *kind != looks
            {
                *kind = looks;
            }
        }
    }
}

impl PlayServer {
    /// Where players on foot are, in Earth-centred metres, each with whether they stand
    /// still, as somebody does whom the driver of an ice cream truck would stop for.
    pub(super) fn who_waits(&self) -> Vec<(DVec3, bool)> {
        self.players
            .values()
            .filter(|player| {
                player.character.mode == Mode::OnFoot
                    && player.driving.is_none()
                    && player.riding.is_none()
                    && !player.is_carried()
            })
            .map(|player| {
                let is_still = player.speed_m_s.abs() < STILL_BELOW_M_S;
                (player.place.to_ecef(), is_still)
            })
            .collect()
    }

    fn ice_cream_cents(&self) -> i64 {
        (self.traffic.ice_cream().price.max(0.0) * 100.0).round() as i64
    }

    /// How far a player on foot is from the nearest window that sells, in metres.
    fn ice_cream_ahead_m(&self, player: &Player) -> Option<f64> {
        let can_buy = Self::has_hands_free(player) && player.character.mode == Mode::OnFoot;
        self.traffic
            .ice_cream_from_m(player.place.to_ecef())
            .filter(|_| can_buy)
    }

    /// What a player is told when an ice cream truck has stopped near them.
    pub(in crate::play::server) fn ice_cream_call(&self, player: &Player) -> Option<String> {
        let away_m = self.ice_cream_ahead_m(player)?;
        (away_m <= self.traffic.ice_cream().calls_within_m)
            .then(|| "The ice cream truck is here: go up to its window".to_owned())
    }

    /// What the use control would do at the window of an ice cream truck.
    pub(in crate::play::server) fn ice_cream_prompt(&self, player: &Player) -> Option<String> {
        let away_m = self.ice_cream_ahead_m(player)?;
        if away_m > self.traffic.ice_cream().reach_m {
            return None;
        }
        let price = money_text(self.ice_cream_cents());
        Some(if player.inventory.money_cents < self.ice_cream_cents() {
            format!("An ice cream is {price} and you are short")
        } else if !player.inventory.has_room(ICE_CREAM, &self.town.catalogue) {
            format!("An ice cream is {price} and your bag is full")
        } else {
            format!("Press E to buy an ice cream: {price}")
        })
    }

    /// The use control at the window of an ice cream truck. Returns whether the press was
    /// used up.
    pub(in crate::play::server) fn use_ice_cream(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let can_buy = self
            .players
            .get(&peer)
            .and_then(|player| self.ice_cream_ahead_m(player))
            .is_some_and(|away_m| away_m <= self.traffic.ice_cream().reach_m);
        let price_cents = self.ice_cream_cents();
        let Some(player) = self.players.get_mut(&peer).filter(|_| can_buy) else {
            return false;
        };
        // Whoever is short, or has no room, keeps their money.
        let is_short = player.inventory.money_cents < price_cents;
        let catalogue = &self.town.catalogue;
        if is_short || player.inventory.add(ICE_CREAM, 1, catalogue).is_err() {
            return true;
        }
        if player.inventory.pay(price_cents).is_ok() {
            self.traffic.watch.ice_creams += 1;
            let price = money_text(price_cents);
            let line = format!("a player bought an ice cream for {price}");
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        true
    }
}
