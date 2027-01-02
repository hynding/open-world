//! How fast a driver goes where nothing is in the way.

use super::*;
use ow_weather::Weather;

/// What a driver has on the way ahead and minds in how fast they go.
pub(super) struct OnTheWay {
    /// How far the end of the lane is from the middle of the car and from its front, in metres.
    pub left_m: f64,
    pub front_m: f64,
    /// Whether it turns a corner there.
    pub corner: bool,
    /// How fast it may go over the holes in the road, in metres per second.
    pub over_holes_m_s: f64,
    /// Whether it has a siren on and is in a hurry.
    pub hurries: bool,
    /// Whether it stands or pulls over at the side.
    pub stands_aside: bool,
}

impl Traffic {
    /// How fast a car goes on its lane, before one on to the `next`, if nobody is in its way, in
    /// metres per second.
    pub(super) fn pace_m_s(
        &self,
        car: &TrafficCar,
        (lane, next): (&Lane, Option<&Lane>),
        weather: &Weather,
        way: &OnTheWay,
    ) -> f64 {
        let OnTheWay {
            left_m,
            front_m,
            corner,
            over_holes_m_s,
            hurries,
            stands_aside,
        } = *way;
        let turn = car.turn;
        let usual = lane.class.speed_m_s()
            * weather_speed_factor(
                weather.wetness,
                weather.visibility_m,
                lane.class.speed_m_s(),
                self.rules.braking_m_s2,
            )
            * self.pace;
        let usual = if turn.is_some_and(|turn| turn.is_corner()) {
            usual.min(self.rules.corner_m_s)
        } else if corner {
            usual.min(before_corner_m_s(
                left_m,
                self.rules.corner_m_s,
                &self.rules,
            ))
        } else {
            usual
        };
        let usual = match (lane.ring, next.and_then(|next| next.ring)) {
            (Some(ring), _) => usual.min(ring.speed_m_s()),
            (None, Some(ring)) if turn.is_none() => {
                usual.min(before_corner_m_s(left_m, ring.speed_m_s(), &self.rules))
            }
            _ => usual,
        };
        let usual = usual
            .min(car.ride.fastest_m_s(&self.rules))
            .min(self.round_m_s(car, lane))
            .min(over_holes_m_s)
            .min(self.strolls_m_s(car, lane))
            .min(self.sweeps_m_s(car, lane))
            .min(self.past_school_m_s(lane))
            .min(self.past_works_m_s(car.place.to_ecef()))
            .min(car.to_a_pump_m_s(lane, &self.refuel, &self.rules));
        let usual = if car.is_flat {
            usual.min(self.rules.flat_tyres_m_s.max(0.0))
        } else {
            usual
        };
        if stands_aside {
            usual.min(PULLS_OVER_M_S)
        } else if hurries && lane.stop.is_some() && front_m < ACROSS_BEFORE_M {
            usual.min(self.emergency.across_m_s.max(1.0))
        } else if hurries {
            usual * self.emergency.hurry.max(0.1)
        } else {
            usual
        }
    }
}
