//! The turn signals of the cars in traffic.
//!
//! A driver signals from some way before the end of a lane until they have come round the
//! corner, and before they back into a place at the kerb and pull out of one. One whose
//! car has broken down signals to both sides at once. Clients near enough are told which cars do.

use super::super::town::apart_within;
use super::{Traffic, TrafficCar, Way};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_session::{MAX_SIGNALS, Replicated, Signal};

/// How far before the end of a lane a driver begins to signal, in metres: the hundred
/// feet that Californian law asks for.
const SIGNALS_WITHIN_M: f64 = 30.5;
/// How near a car has to be for somebody to be told that it signals, in metres.
const TOLD_WITHIN_M: f64 = 120.0;

impl Traffic {
    /// Which way a car signals, if it does.
    pub(super) fn signals_to(&self, car: &TrafficCar) -> Option<Way> {
        if car.wreck_s.is_some() {
            return None;
        }
        let here = (car.tile, car.lane);
        let at_kerb = self.lanes.get(&here.0).and_then(|list| list.get(here.1));
        if let Some(to_right) = at_kerb.and_then(|lane| car.signals_at_kerb(lane, SIGNALS_WITHIN_M))
        {
            return Some(if to_right { Way::Right } else { Way::Left });
        }
        if car.fills.is_some()
            && let Some(lane) = at_kerb
            && (car.is_at_the_pumps() || car.signals_at_pumps(lane, SIGNALS_WITHIN_M).is_some())
        {
            let to_right = car.signals_at_pumps(lane, SIGNALS_WITHIN_M)?;
            return Some(if to_right { Way::Right } else { Way::Left });
        }
        if car.turn.is_none()
            && at_kerb.is_none_or(|lane| lane.left_m(car.driver.along_m) > SIGNALS_WITHIN_M)
        {
            return None;
        }
        self.way_ahead(car).filter(|way| *way != Way::On)
    }

    /// Which way a car goes on at the end of its lane, or goes now, once its driver knows.
    pub(super) fn way_ahead(&self, car: &TrafficCar) -> Option<Way> {
        let here = (car.tile, car.lane);
        let (from, to) = match car.turn {
            Some(_) => (car.from?, here),
            None => (here, car.next?),
        };
        let lane_at = |(tile, number)| self.lanes.get(&tile)?.get::<usize>(number);
        let (lane, onward) = (lane_at(from)?, lane_at(to)?);
        let ahead = lane.end_direction()?;
        let right = ahead.cross(LocalFrame::at_ecef(onward.start).up);
        let turned_rad = onward
            .start_direction
            .dot(right)
            .atan2(onward.start_direction.dot(ahead));
        Some(Way::of(turned_rad))
    }

    /// The cars near a place that signal, the nearest first.
    pub(in crate::play::server) fn signals_near(
        &self,
        place: Geodetic,
        world: &World,
    ) -> Vec<Signal> {
        let mut near: Vec<(f64, Signal)> = self
            .cars
            .iter()
            .flat_map(|car| {
                let Some((away_m, _)) = apart_within(place, car.place, TOLD_WITHIN_M) else {
                    return [None, None];
                };
                let Some(shown) = world.get::<Replicated>(car.entity) else {
                    return [None, None];
                };
                let id = shown.id;
                // Whoever stands broken down signals to both sides.
                let way = self.signals_to(car);
                [false, true].map(|to_right| {
                    let is_lit =
                        car.is_broken || way.is_some_and(|way| (way == Way::Right) == to_right);
                    is_lit.then_some((away_m, Signal { id, to_right }))
                })
            })
            .flatten()
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(MAX_SIGNALS);
        near.into_iter().map(|(_, signal)| signal).collect()
    }
}
