//! The turn signals of the cars in traffic.
//!
//! A driver signals from some way before the end of a lane until they have come round the
//! corner, and one whose car has broken down to both sides at once. Clients near enough are told which cars do.

use super::super::town::apart;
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
    fn signals_to(&self, car: &TrafficCar) -> Option<Way> {
        if car.wreck_s.is_some() {
            return None;
        }
        let here = (car.tile, car.lane);
        let (from, to) = match car.turn {
            Some(_) => (car.from?, here),
            None => (here, car.next?),
        };
        let lane_at = |(tile, number)| self.lanes.get(&tile)?.get::<usize>(number);
        let (lane, onward) = (lane_at(from)?, lane_at(to)?);
        if car.turn.is_none() && lane.left_m(car.driver.along_m) > SIGNALS_WITHIN_M {
            return None;
        }
        let ahead = lane.end_direction()?;
        let right = ahead.cross(LocalFrame::at_ecef(onward.start).up);
        let turned_rad = onward
            .start_direction
            .dot(right)
            .atan2(onward.start_direction.dot(ahead));
        Some(Way::of(turned_rad)).filter(|way| *way != Way::On)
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
                let away_m = apart(place, car.place).0;
                if away_m > TOLD_WITHIN_M {
                    return [None, None];
                }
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
