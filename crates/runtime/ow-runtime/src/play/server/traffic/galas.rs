//! The dark cars that bring guests to a hall on an evening of the awards season, let them out
//! at its carpet and go on, and fetch them again after it.
//!
//! They are cars of the traffic that are out on such evenings alone. What goes on before the
//! hall is in `server/gala.rs`.

use super::super::hurt::Refuge;
use super::buses::beside;
use super::{Lane, Ride, Slot, Traffic, TrafficCar};
use ow_agents::{GalaPhase, GalaRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};
use ow_traffic::RoadClass;
use ow_vehicles::CarKind;

/// How far from the street the door of a hall may be, in metres.
const HALL_WITHIN_M: f64 = 90.0;
/// The shortest lane that has room for a line of cars, and how far from either end of it the
/// carpet is at least, in metres.
const SHORTEST_M: f64 = 50.0;
const FROM_START_M: f64 = 22.0;
const FROM_END_M: f64 = 8.0;
/// How far from the edge of the road the carpet begins, in metres.
const KERB_M: f64 = 1.0;
/// There is room for one more car in so many metres of a street near a hall.
const MORE_EVERY_M: f64 = 30.0;
/// Mixed into the number of a tile for them.
const GALA_SALT: u64 = 0x6761_6C61;
/// No channel of the paint of their cars is brighter than this, as a linear share.
const DARK: f32 = 0.1;
/// How many numbers are looked at for that of a dark car.
const TRIES: usize = 400;
/// How long the line before the hall is in which cars let people out, in metres.
const LINE_M: f64 = 20.0;
/// Places of their own are out from this on; see [`Lane::is_out`].
pub(super) const OFF_FROM: f64 = 2.0;

/// Where cars stop before a hall.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct GalaStop {
    /// How far from the start of its lane the first of them stands, in metres.
    gone_m: f64,
    kerb: Kerbside,
}

/// Where guests get out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Kerbside {
    /// The number of the hall among those there are.
    pub(in crate::play::server) hall: usize,
    pub(in crate::play::server) at: Geodetic,
}

/// What the traffic knows of such evenings.
#[derive(Default)]
pub(super) struct Galas {
    pub(super) halls: Vec<Refuge>,
    pub(super) rules: GalaRules,
    pub(super) phase: Option<GalaPhase>,
}

/// The number of a dark car with room behind, from a source of numbers.
fn dark_car(rng: &mut SeededRng) -> u64 {
    let is_dark = |id: &u64| {
        let [red, green, blue, _] = Ride::Car.paint(*id);
        let kind = Ride::Car.car_kind(*id);
        red.max(green).max(blue) < DARK && matches!(kind, CarKind::Estate | CarKind::Saloon)
    };
    let first = rng.next_u64();
    (0..TRIES)
        .map(|_| rng.next_u64())
        .find(is_dark)
        .unwrap_or(first)
}

/// Puts the places where guests get out on the streets before the halls of a tile, and those
/// where their cars come from on the streets round about.
pub(super) fn add_halls(lanes: &mut [Lane], galas: &Galas, seed: u64) {
    for (hall, place) in galas.halls.iter().enumerate() {
        let door = Geodetic {
            height_m: 0.0,
            ..place.place
        }
        .to_ecef();
        let nearest = lanes
            .iter()
            .enumerate()
            .filter(|(_, lane)| {
                !matches!(lane.class, RoadClass::Motorway)
                    && lane.index + 1 == lane.of
                    && lane.length_m - lane.end_back_m >= SHORTEST_M
                    && lane.gala.is_none()
            })
            .filter_map(|(number, lane)| {
                let (gone_m, beside_m) = lane.beside(door)?;
                (beside_m > 0.0 && beside_m < HALL_WITHIN_M).then_some((number, gone_m, beside_m))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((number, gone_m, _)) = nearest else {
            continue;
        };
        let Some(lane) = lanes.get_mut(number) else {
            continue;
        };
        let last_m = lane.length_m - lane.end_back_m - FROM_END_M;
        let gone_m = gone_m.clamp(FROM_START_M, last_m);
        let along_m = lane.along_m(gone_m);
        let Some((at, heading_rad)) = lane.place(along_m, lane.height_m(along_m)) else {
            continue;
        };
        let at = beside(at, heading_rad, 0.0, lane.half_wide_m + KERB_M);
        lane.gala = Some(GalaStop {
            gone_m,
            kerb: Kerbside { hall, at },
        });
        let frame = LocalFrame::at(at);
        let away = |end: DVec3| {
            let to = frame.to_local(end);
            hypot(to.x, to.z)
        };
        let mut rng = SeededRng::new(seed ^ GALA_SALT).fork(hall as u64);
        for lane in lanes.iter_mut() {
            let is_near = away(lane.start).min(away(lane.end)) < galas.rules.near_m;
            if !is_near || matches!(lane.class, RoadClass::Motorway) {
                continue;
            }
            for place in 0..(lane.length_m / MORE_EVERY_M).floor() as usize {
                let id = dark_car(&mut rng);
                let along_m = (place as f64 + rng.next_f64()) * MORE_EVERY_M;
                let off_below = OFF_FROM + rng.next_f64();
                if let Some((home, _)) = lane.place(along_m, 0.0) {
                    lane.slots.push(Slot {
                        id,
                        along_m,
                        home: home.to_ecef(),
                        off_below,
                        out: false,
                        ride: Ride::Car,
                    });
                }
            }
        }
    }
}

impl Galas {
    fn has_guests(&self) -> bool {
        matches!(self.phase, Some(GalaPhase::Arrivals | GalaPhase::Leaving))
    }
}

impl Traffic {
    /// Tells the traffic where the halls are, and how such evenings are kept.
    pub(in crate::play::server) fn know_halls(&mut self, halls: Vec<Refuge>, rules: GalaRules) {
        (self.galas.halls, self.galas.rules) = (halls, rules);
    }

    /// Notes what goes on before the halls.
    pub(in crate::play::server) fn set_gala(&mut self, phase: Option<GalaPhase>) {
        self.galas.phase = phase;
    }

    /// The share of the places for the cars of guests that have one now, from 0 to 1.
    pub(super) fn more_for_galas(&self) -> f64 {
        if self.galas.has_guests() {
            self.galas.rules.cars * self.rules.density.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Whether a car is one of those of the guests, and there are guests.
    pub(super) fn is_for_gala(&self, car: &TrafficCar) -> bool {
        let slot = || {
            let lane = self.lanes.get(&car.home.0)?.get(car.home.1)?;
            lane.slots.get(car.home.2)
        };
        self.galas.has_guests()
            && car.ride == Ride::Car
            && car.parks.is_none()
            && car.fills.is_none()
            && slot().is_some_and(|slot| slot.id == car.id && slot.off_below >= OFF_FROM)
    }

    /// The place before a hall a car is to stop at on the lane it is on, and how far its front
    /// has to go to it, in metres.
    pub(super) fn hall_ahead(&self, car: &TrafficCar, lane: &Lane) -> Option<(usize, f64)> {
        let stop = lane.gala.filter(|_| self.is_for_gala(car))?;
        car.stop_ahead(lane, &[stop.gone_m])
    }

    /// How long a car of theirs stands there, in seconds.
    pub(super) fn guests_take_s(&self, car: &TrafficCar) -> Option<f64> {
        let share = || SeededRng::new(car.id ^ GALA_SALT).range(0.7, 1.3);
        self.is_for_gala(car)
            .then(|| self.galas.rules.stands_s.max(0.0) * share())
    }

    /// How long the line is that counts as before the hall, for a car of theirs, in metres.
    pub(super) fn hall_line_m(&self, car: &TrafficCar) -> Option<f64> {
        self.is_for_gala(car).then_some(LINE_M)
    }

    /// How many times a car has let guests out or taken them in.
    pub(in crate::play::server) fn hall_stops(&self) -> u32 {
        self.watch.hall_stops
    }

    /// Where guests get out, in the tiles that are here.
    pub(in crate::play::server) fn kerbsides(&self) -> impl Iterator<Item = Kerbside> + '_ {
        let lanes = self.lanes.values().flatten();
        lanes.filter_map(|lane| lane.gala.map(|stop| stop.kerb))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guests_come_in_dark_cars() {
        let mut rng = SeededRng::new(5);
        for _ in 0..40 {
            let [red, green, blue, _] = Ride::Car.paint(dark_car(&mut rng));
            assert!(red.max(green).max(blue) < DARK);
        }
    }
}
