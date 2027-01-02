//! People crossing the roads they walk beside.
//!
//! Where a road ends at a junction, whoever walks beside it crosses it at
//! the line where its cars stop, and goes back along the other side, or goes
//! on along another road (see `onward`). At
//! lights they wait until the road they cross has red for long enough;
//! everywhere they wait for a gap. Someone who has waited too long turns
//! round where they stand.

use super::super::traffic::{Dark, LightsNow, Stop};
use super::super::turns::Turns;
use super::Person;
use ow_agents::{Crossing, Oncoming};
use ow_geo::Geodetic;
use ow_math::hypot;
use ow_traffic::Lamp;

/// How long someone waits to cross before they turn back, in seconds; where there are lights
/// they wait until these have come round.
const PATIENCE_S: f64 = 60.0;
/// The time left over someone wants when they reach the other side before
/// the lights change, in seconds.
const TO_SPARE_S: f64 = 1.0;
/// The farthest from someone a car is that they look at, in metres.
const LOOKS_WITHIN_M: f64 = 120.0;
/// How far ahead in time drivers expect someone who is crossing to be, in
/// seconds.
pub(super) const EXPECTED_AFTER_S: f64 = 1.5;
/// How near the middle of the road someone is for a car close by to count
/// as near them, as a share of the way across from either edge.
const IN_ROAD_SHARE: f64 = 0.15;
/// The speed from which a car counts as moving past someone, in metres per
/// second.
const MOVING_M_S: f64 = 1.0;

/// What people have done about the roads they had to cross, for checks and
/// tools.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossingWatch {
    /// How many people have crossed, those who are out with whoever leads them among them.
    pub crossed: u32,
    /// How many of those crossed where there are lights.
    pub at_lights: u32,
    /// How many were still in the road when its light turned green.
    pub caught: u32,
    /// How many went on along another road.
    pub went_on: u32,
    /// How many gave up and turned back.
    pub gave_up: u32,
    /// How often somebody turned back at a wall that players had built.
    pub turned_at_boards: u32,
    /// How often somebody has turned back at the tape of a crew.
    pub turned_at_tape: u32,
    /// How often somebody has turned back where their road ended.
    pub turned_at_ends: u32,
    /// How many have come down a street from out of sight while somebody else went.
    pub came_in: u32,
    /// How many stand at the edge of a road now.
    pub waiting: usize,
    /// The nearest the middle of a moving car has come to someone in the
    /// road, in metres.
    pub nearest_car_m: f64,
    /// The farthest anyone on their feet has moved in one tick, in metres.
    pub largest_step_m: f64,
    /// The farthest anyone has gone aside from their way to go round water that comes up
    /// out of the ground, in metres.
    pub most_aside_m: f64,
}

impl Default for CrossingWatch {
    fn default() -> Self {
        Self {
            crossed: 0,
            at_lights: 0,
            caught: 0,
            went_on: 0,
            gave_up: 0,
            turned_at_boards: 0,
            turned_at_tape: 0,
            turned_at_ends: 0,
            came_in: 0,
            waiting: 0,
            nearest_car_m: f64::INFINITY,
            largest_step_m: 0.0,
            most_aside_m: 0.0,
        }
    }
}

/// What the streets are like for someone who wants to cross one.
pub(super) struct Streets<'a> {
    /// How the lights are run now.
    pub(super) lights: LightsNow,
    /// Which lights are out.
    pub(super) dark: Dark,
    /// Every car on the road: where it is, the compass direction it goes
    /// in radians, and how fast in metres per second.
    pub(super) cars: &'a [(Geodetic, f64, f64)],
    /// Whose turn it is to walk on.
    pub(super) turns: &'a Turns,
}

impl Streets<'_> {
    /// How long there is to walk across the road that ends at `stop`, in seconds, if there are
    /// lights that work.
    fn walk_left_s(&self, stop: &Stop) -> Option<f64> {
        if self.dark.is_at(stop) || self.lights.rules.junctions <= 0.0 {
            return None;
        }
        stop.walk_left_s(&self.lights)
    }

    /// How long somebody waits to cross there at the most, in seconds.
    fn patience_s(&self, stop: Option<&Stop>) -> f64 {
        match stop {
            Some(stop) if stop.has_lights() => PATIENCE_S.max(self.lights.round_s()),
            _ => PATIENCE_S,
        }
    }

    /// Whether the cars that come to `stop` have a green light.
    fn is_green(&self, stop: &Stop) -> bool {
        !self.dark.is_at(stop)
            && self.lights.rules.junctions > 0.0
            && stop.lamp(&self.lights) == Some(Lamp::Green)
    }
}

/// What came of a step of someone's crossing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Crossed {
    /// They wait or are on the way.
    NotYet,
    /// They have reached the other side.
    Over,
    /// They have had enough of waiting.
    GaveUp,
}

impl Person {
    /// The junction at the end of the road they are walking toward, if
    /// there is one.
    pub(super) fn junction_ahead(&self) -> Option<Stop> {
        if self.walker.forward {
            self.stops.1
        } else {
            self.stops.0
        }
    }

    /// Has them stand at the edge of the road they walk beside, to cross
    /// it. False where it does not end at a junction.
    pub(super) fn come_to_edge(&mut self) -> bool {
        if self.junction_ahead().is_none() {
            return false;
        }
        let mut beyond = self.walker;
        beyond.cross_over();
        let (Some((from, _)), Some((to, _))) =
            (self.walker.place(&self.line), beyond.place(&self.line))
        else {
            return false;
        };
        self.on_pavement = false;
        self.crossing = Some(Crossing::new(from, to));
        true
    }

    /// Goes on with the crossing they are at for `dt` seconds at
    /// `speed_m_s` metres per second. Someone who is `running` for their
    /// life looks at nothing.
    pub(super) fn cross(
        &mut self,
        dt: f64,
        speed_m_s: f64,
        running: bool,
        streets: &Streets<'_>,
        watch: &mut CrossingWatch,
    ) -> Crossed {
        let on_pavement = self.on_pavement;
        let stop = match &self.onward {
            Some(onward) => onward.crosses,
            None => self.junction_ahead(),
        };
        let Some(crossing) = self.crossing.as_mut() else {
            return Crossed::Over;
        };
        let cars: Vec<Oncoming> = streets
            .cars
            .iter()
            .filter(|(at, _, _)| super::is_within(self.place, *at, LOOKS_WITHIN_M))
            .map(|(at, heading_rad, speed_m_s)| {
                let local = self.frame.to_local(at.to_ecef());
                Oncoming {
                    at: (local.x, -local.z),
                    velocity: (heading_rad.sin() * speed_m_s, heading_rad.cos() * speed_m_s),
                }
            })
            .collect();
        if !crossing.walking {
            crossing.waited_s += dt;
            let needed_s = crossing.length_m() / speed_m_s.max(0.1) + TO_SPARE_S;
            let has_time = stop
                .as_ref()
                .and_then(|stop| streets.walk_left_s(stop))
                .is_none_or(|left_s| left_s >= needed_s);
            if running || (has_time && crossing.is_clear(speed_m_s, &cars)) {
                crossing.walking = true;
            } else if crossing.waited_s > streets.patience_s(stop.as_ref()) {
                self.crossing = None;
                watch.gave_up += 1;
                return Crossed::GaveUp;
            } else {
                watch.waiting += 1;
                return Crossed::NotYet;
            }
        }
        let over = crossing.step(dt, speed_m_s);
        let share = crossing.across_m / crossing.length_m().max(1e-9);
        if !on_pavement && (IN_ROAD_SHARE..1.0 - IN_ROAD_SHARE).contains(&share) {
            let at = crossing.place(0.0);
            let nearest_m = cars
                .iter()
                .filter(|car| hypot(car.velocity.0, car.velocity.1) > MOVING_M_S)
                .map(|car| hypot(car.at.0 - at.0, car.at.1 - at.1))
                .fold(f64::INFINITY, f64::min);
            watch.nearest_car_m = watch.nearest_car_m.min(nearest_m);
        }
        if !over {
            return Crossed::NotYet;
        }
        self.crossing = None;
        if let Some(stop) = &stop {
            watch.crossed += 1;
            watch.at_lights += u32::from(stop.has_lights());
            watch.caught += u32::from(!running && streets.is_green(stop));
        }
        Crossed::Over
    }
}
