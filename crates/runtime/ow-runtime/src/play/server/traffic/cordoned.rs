//! Streets that crews close with tape while they work there.

use super::{Traffic, TrafficCar};
use ow_destruction::comes_to_circle_m;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::DVec3;

/// How far ahead drivers see tape, in metres, and how near those who turn a corner.
const SEEN_WITHIN_M: f64 = 60.0;
const SEEN_TURNING_M: f64 = 8.0;
/// A road this far over or under a place is not closed with it, in metres.
const SAME_LEVEL_M: f64 = 5.0;

/// A place closed off with tape.
pub(super) struct Cordoned {
    frame: LocalFrame,
    at_sea: DVec3,
    radius_m: f64,
    stops_before_m: f64,
}

impl Traffic {
    /// Closes the streets within so many metres of a place for all but crews, under a number
    /// that opens them again. Those who drive up to it stop so many metres before it.
    pub(in crate::play::server) fn close_off(
        &mut self,
        number: u64,
        place: Geodetic,
        (radius_m, stops_before_m): (f64, f64),
    ) {
        let sea = Geodetic::new(place.latitude_rad, place.longitude_rad, 0.0);
        let closed = Cordoned {
            frame: LocalFrame::at(place),
            at_sea: sea.to_ecef(),
            radius_m,
            stops_before_m,
        };
        self.cordons.insert(number, closed);
        self.look_for_ways();
    }

    /// Opens what was closed under a number.
    pub(in crate::play::server) fn open_up(&mut self, number: u64) {
        if self.cordons.remove(&number).is_some() {
            self.look_for_ways();
        }
    }

    /// The places closed off, as the streets there are shut by: in Earth-centred metres at
    /// sea level, and how far from it, in metres.
    pub(super) fn cordoned_places(&self) -> impl Iterator<Item = (DVec3, f64)> + '_ {
        let all = self.cordons.values();
        all.map(|closed| (closed.at_sea, closed.radius_m))
    }

    /// Finds anew which streets are shut, and has drivers choose again where they go.
    fn look_for_ways(&mut self) {
        self.find_shut_lanes();
        for car in self.cars.iter_mut().filter(|car| car.turn.is_none()) {
            car.next = None;
        }
    }

    /// How far ahead of its middle a car has to stop for tape, in metres. Whoever turns round
    /// before it drives on.
    pub(super) fn tape_ahead_m(&self, car: &TrafficCar) -> Option<f64> {
        let turns_back = car.turn.is_some_and(|turn| turn.leads_back());
        if self.cordons.is_empty() || car.errand.is_some() || turns_back {
            return None;
        }
        let (sin, cos) = car.heading_rad.sin_cos();
        let looks_m = if car.turn.is_some() {
            SEEN_TURNING_M
        } else {
            SEEN_WITHIN_M
        };
        let here = car.place.to_ecef();
        self.cordons
            .values()
            .filter_map(|closed| {
                let at = closed.frame.to_local(here);
                let is_level = at.y.abs() < SAME_LEVEL_M;
                let ahead_m = comes_to_circle_m((at.x, -at.z), (sin, cos), closed.radius_m)?;
                let stops_m = ahead_m - closed.stops_before_m;
                (is_level && ahead_m < looks_m).then_some(stops_m)
            })
            .min_by(f64::total_cmp)
    }
}
