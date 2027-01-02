//! The school run: cars that stop before a school's gate in the morning and the afternoon, let
//! somebody out or in, and go on, with more traffic round about, and slower.
//!
//! The gate is where the street nearest to a school's buildings runs past them. Those who
//! wait there are grown up; see `town/gates.rs`.

use super::super::PlayServer;
use super::buses::beside;
use super::{Lane, Ride, Slot, Traffic, TrafficCar};
use ow_built::{BuiltTile, Purpose};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};
use ow_traffic::{DriversDay, RoadClass, SchoolRules};

/// Buildings nearer each other than this are one school, in metres.
const ONE_SCHOOL_M: f64 = 130.0;
/// How far from a street the middle of a school's building may be to have its gate there, in
/// metres.
const GATE_WITHIN_M: f64 = 75.0;
/// The shortest lane that has room for a line of cars, in metres.
const SHORTEST_M: f64 = 70.0;
/// How far from either end of a lane its gate is at least, in metres.
const FROM_START_M: f64 = 34.0;
const FROM_END_M: f64 = 8.0;
/// How far from the edge of the road those stand who wait, in metres: over the planted strip
/// and the pavement.
const WAIT_BESIDE_M: f64 = 4.2;
/// How high over its gate the bell of a school hangs, in metres.
const BELL_UP_M: f64 = 4.0;
/// There is room for one more car in so many metres of a street near a gate.
const MORE_EVERY_M: f64 = 38.0;
/// Mixed into the number of a tile for them, and into that of a gate.
const MORE_SALT: u64 = 0x7363_6872;
/// Days are counted from a Thursday, which is so many after a Monday.
const FIRST_WEEKDAY: i64 = 3;
/// The day of the week, counted from 0 for Monday, that the weekend begins with.
const FIRST_OF_WEEKEND: i64 = 5;

/// Where cars stop before a school.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SchoolStop {
    /// How far from the start of its lane the first of them stands, in metres.
    gone_m: f64,
    gate: Gate,
}

/// Where grown-up people wait before a school.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Gate {
    pub(in crate::play::server) id: u64,
    pub(in crate::play::server) at: Geodetic,
    /// The compass direction from the street to the school, in radians.
    pub(in crate::play::server) faces_rad: f64,
}

/// The middles of a tile's schools, in Earth-centred metres at height 0.
fn schools_of(tile: &BuiltTile) -> Vec<DVec3> {
    let mut schools: Vec<DVec3> = Vec::new();
    let buildings = tile.buildings.iter();
    for building in buildings.filter(|building| building.purpose == Purpose::School) {
        let many = building.footprint.len().max(1) as f64;
        let sum = building.footprint.iter().fold((0.0, 0.0), |sum, corner| {
            (sum.0 + corner.latitude_deg, sum.1 + corner.longitude_deg)
        });
        let at = Geodetic::from_degrees(sum.0 / many, sum.1 / many, 0.0).to_ecef();
        if schools
            .iter()
            .all(|other| other.distance(at) > ONE_SCHOOL_M)
        {
            schools.push(at);
        }
    }
    schools
}

/// Puts the gates of a tile's schools on the streets beside them, and places for more cars to
/// appear at on the streets round about.
pub(super) fn add_gates(tile: &BuiltTile, lanes: &mut [Lane], rules: &SchoolRules, seed: u64) {
    let schools = schools_of(tile);
    let mut gates: Vec<DVec3> = Vec::new();
    for (number, school) in schools.iter().enumerate() {
        let nearest = lanes
            .iter()
            .enumerate()
            .filter(|(_, lane)| {
                matches!(lane.class, RoadClass::Street | RoadClass::Minor)
                    && lane.index + 1 == lane.of
                    && lane.length_m - lane.end_back_m >= SHORTEST_M
                    && lane.school.is_none()
            })
            .filter_map(|(lane_number, lane)| {
                let (gone_m, beside_m) = lane.beside(*school)?;
                (beside_m > 0.0 && beside_m < GATE_WITHIN_M).then_some((
                    lane_number,
                    gone_m,
                    beside_m,
                ))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((lane_number, gone_m, _)) = nearest else {
            continue;
        };
        let Some(lane) = lanes.get_mut(lane_number) else {
            continue;
        };
        let last_m = lane.length_m - lane.end_back_m - FROM_END_M;
        let gone_m = gone_m.clamp(FROM_START_M, last_m);
        let along_m = lane.along_m(gone_m);
        let Some((at, heading_rad)) = lane.place(along_m, lane.height_m(along_m)) else {
            continue;
        };
        let aside_m = lane.half_wide_m + WAIT_BESIDE_M;
        let at = beside(at, heading_rad, 0.0, aside_m);
        gates.push(at.to_ecef());
        lane.school = Some(SchoolStop {
            gone_m,
            gate: Gate {
                id: SeededRng::new(seed ^ MORE_SALT)
                    .fork(number as u64)
                    .next_u64(),
                at,
                faces_rad: heading_rad + std::f64::consts::FRAC_PI_2,
            },
        });
    }
    if gates.is_empty() {
        return;
    }
    for (number, lane) in lanes.iter_mut().enumerate() {
        let is_walked = matches!(lane.class, RoadClass::Street | RoadClass::Minor);
        let near = |gate: &DVec3| {
            let level = |at: DVec3| {
                let to = LocalFrame::at(Geodetic::from_ecef(*gate)).to_local(at);
                hypot(to.x, to.z)
            };
            level(lane.start).min(level(lane.end)) < rules.near_m
        };
        if !is_walked || (lane.school.is_none() && !gates.iter().any(near)) {
            continue;
        }
        lane.is_near_school = true;
        let mut rng = SeededRng::new(seed ^ MORE_SALT).fork(0x1_0000 + number as u64);
        for place in 0..(lane.length_m / MORE_EVERY_M).floor() as usize {
            let id = rng.next_u64();
            let along_m = (place as f64 + rng.next_f64()) * MORE_EVERY_M;
            // Past every hour's share: these come for the school alone.
            let off_below = 1.0 + rng.next_f64();
            let Some((home, _)) = lane.place(along_m, 0.0) else {
                continue;
            };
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

impl Lane {
    /// How far along its line a place is that is so far from where the lane starts, in metres.
    pub(super) fn along_m(&self, gone_m: f64) -> f64 {
        if self.forward {
            gone_m
        } else {
            self.length_m - gone_m
        }
    }

    /// Whether the car of one of its places is out when `share` of those on the busiest roads
    /// are, `more` of those that come for a school, and `guests` of those that come to a hall,
    /// from 0 to 1.
    pub(super) fn is_out(&self, off_below: f64, share: f64, (more, guests): (f64, f64)) -> bool {
        if off_below >= super::galas::OFF_FROM {
            off_below - super::galas::OFF_FROM < guests
        } else if off_below >= 1.0 {
            off_below - 1.0 < more
        } else {
            off_below < share * self.class.busyness()
        }
    }
}

impl Traffic {
    /// Notes whether it is the hour of the school run.
    pub(super) fn set_school_run(&mut self, is_on: bool) {
        self.school_run = is_on;
    }

    /// Where school bells ring now that it is `hour`, 0 to 24, in Earth-centred metres.
    pub(super) fn school_bells(&mut self, hour: f64) -> Vec<DVec3> {
        let before = self.school_hour.replace(hour);
        if !before.is_some_and(|before| self.schools.rings(before, hour)) {
            return Vec::new();
        }
        let above = |gate: Gate| Geodetic {
            height_m: gate.at.height_m + BELL_UP_M,
            ..gate.at
        };
        self.gates().map(|gate| above(gate).to_ecef()).collect()
    }

    /// The share of the places for more cars near schools that have one now, from 0 to 1.
    pub(super) fn more_for_schools(&self) -> f64 {
        if self.school_run {
            self.schools.more_cars * self.rules.density.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Whether a car is one that stops before a school.
    fn brings_somebody(&self, car: &TrafficCar) -> bool {
        self.school_run
            && car.ride == Ride::Car
            && car.parks.is_none()
            && car.fills.is_none()
            && self.schools.stops_for_s(car.id).is_some()
    }

    /// The place before a school a car is to stop at on the lane it is on, and how far the
    /// front of the car has to go to it, in metres.
    pub(super) fn gate_ahead(&self, car: &TrafficCar, lane: &Lane) -> Option<(usize, f64)> {
        if let Some(hall) = self.hall_ahead(car, lane) {
            return Some(hall);
        }
        let stop = lane.school.filter(|_| self.brings_somebody(car))?;
        car.stop_ahead(lane, &[stop.gone_m])
    }

    /// How near a place it is to stop at a car counts as there once it stands, in metres.
    /// Before a school that is anywhere in the line.
    pub(super) fn there_within_m(&self, car: &TrafficCar) -> f64 {
        if car.ride == Ride::Car {
            self.schools.line_m
        } else {
            car.ride.at_stop_m()
        }
    }

    /// The fastest a car goes on a lane because of a school, in metres per second.
    pub(super) fn past_school_m_s(&self, lane: &Lane) -> f64 {
        if self.school_run && lane.is_near_school {
            self.schools.goes_m_s.max(1.0)
        } else {
            f64::MAX
        }
    }

    /// Whether whoever is to stop before a school turns into a lane because it has the gate.
    pub(super) fn leads_to_school(&self, car: &TrafficCar, lane: &Lane) -> bool {
        (lane.school.is_some() && self.brings_somebody(car))
            || (lane.gala.is_some() && self.is_for_gala(car))
    }

    /// The gates of the schools there are, while it is the hour of the school run.
    pub(in crate::play::server) fn gates(&self) -> impl Iterator<Item = Gate> + '_ {
        let lanes = self.lanes.values().flatten().filter(|_| self.school_run);
        lanes.filter_map(|lane| lane.school.map(|stop| stop.gate))
    }

    /// How schools are come to.
    pub(in crate::play::server) fn schools(&self) -> &SchoolRules {
        &self.schools
    }
}

impl PlayServer {
    /// Whether schools are closed for weeks after so many seconds of play.
    pub(in crate::play::server) fn is_school_holiday(&self, seconds: f64) -> bool {
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let rules = self.traffic.schools();
        rules.is_holiday(ow_agents::month_and_day(day))
    }

    /// What sort of day it is for those who drive after so many seconds of play.
    pub(in crate::play::server) fn drivers_day(&self, seconds: f64) -> DriversDay {
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let is_weekend = (day + FIRST_WEEKDAY).rem_euclid(7) >= FIRST_OF_WEEKEND;
        if is_weekend && self.traffic.rules.weekends >= 0.5 {
            DriversDay::Weekend
        } else if self.is_school_holiday(seconds) {
            DriversDay::SchoolHoliday
        } else {
            DriversDay::School
        }
    }

    /// Whether cars bring children to school or fetch them after so many seconds of play.
    pub(in crate::play::server) fn is_school_run(&self, seconds: f64) -> bool {
        let day = (self.local_hours(seconds) / 24.0).floor() as i64;
        let weekday = (day + FIRST_WEEKDAY).rem_euclid(7) as u32;
        let rules = self.traffic.schools();
        rules.is_school_day(weekday, ow_agents::month_and_day(day))
            && rules.is_run(self.hour(seconds))
    }
}
