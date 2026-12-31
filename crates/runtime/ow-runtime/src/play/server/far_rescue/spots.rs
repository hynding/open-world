//! Where people get stuck, and where they can be brought to.

use super::super::PlayServer;
use super::super::open_ground::Clear;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{SeededRng, hypot};
use std::f64::consts::TAU;

/// Over how far the slope of the ground is taken, in metres each way.
const SLOPE_OVER_M: f64 = 4.0;
/// How far below somebody who is stuck the ground falls away and how far above them it
/// climbs at least, in metres, and how far from them that is looked for.
const DROPS_M: f64 = 6.0;
const CLIMBS_M: f64 = 3.0;
const LOOKS_ROUND_M: f64 = 22.0;
/// How many places are tried each time.
const TRIES: u32 = 48;
/// Nobody gets stuck nearer to a player than this, in metres.
const LEAST_AWAY_M: f64 = 35.0;
/// How far people who are stuck are from buildings, trees and roads, in metres.
const CLEAR_M: f64 = 4.0;
/// How many ways round are looked, and how far apart the places looked at are, in metres.
const WAYS: u32 = 24;
const EVERY_M: f64 = 8.0;
/// How far from level ground is looked for, in metres, how much room there must be, and how
/// much it may rise or fall over [`SLOPE_OVER_M`], as a slope in radians.
const LANDS_WITHIN_M: f64 = 260.0;
const LANDING_CLEAR_M: f64 = 5.0;
const LEVEL_RAD: f64 = 0.12;
/// How far the shore may be, in metres.
const SHORE_WITHIN_M: f64 = 560.0;
/// How deep the water is a boat keeps to, in metres, and how high over the sea sand is dry.
const KEEL_M: f64 = 0.9;
const DRY_M: f64 = 0.3;
/// In how much water somebody gets out of a boat, and how far from it at most, in metres.
const WADES_M: f64 = 0.8;
const WADES_AT_MOST_M: u32 = 20;
/// How far everything on the water stays from piers and buildings, in metres.
const PIER_CLEAR_M: f64 = 6.0;
/// How far out a boat's way is looked at from its start, in metres.
const DEEP_M: f64 = 1.6;

/// The place so far east and north of another, in metres, at the same height.
pub(in crate::play::server) fn aside(place: Geodetic, east_m: f64, north_m: f64) -> Geodetic {
    super::super::medics::from_here(place, east_m, north_m)
}

/// Where somebody is brought ashore.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Shore {
    /// Dry sand.
    pub(super) dry: Geodetic,
    /// How far that is, in metres.
    pub(super) away_m: f64,
    /// As near as a boat comes.
    pub(super) shallow: Geodetic,
}

fn way(number: u32, of: u32) -> (f64, f64) {
    (f64::from(number) / f64::from(of) * TAU).sin_cos()
}

impl PlayServer {
    /// The height of the ground beside a place, in metres.
    fn ground_beside_m(&self, place: Geodetic, east_m: f64, north_m: f64) -> Option<f64> {
        let at = aside(place, east_m, north_m);
        self.ground.height_m(at.latitude_rad, at.longitude_rad)
    }

    /// How steep the ground is at a place, in radians.
    pub(in crate::play::server) fn slope_rad(&self, place: Geodetic) -> Option<f64> {
        let over = |east: f64, north: f64| {
            let up = self.ground_beside_m(place, east, north)?;
            let down = self.ground_beside_m(place, -east, -north)?;
            Some((up - down) / (2.0 * SLOPE_OVER_M))
        };
        let (east, north) = (over(SLOPE_OVER_M, 0.0)?, over(0.0, SLOPE_OVER_M)?);
        Some(hypot(east, north).atan())
    }

    /// How far the sea stands over the ground at a place, in metres; less than nothing over
    /// dry land.
    pub(in crate::play::server) fn sea_over_m(&self, place: Geodetic) -> Option<f64> {
        let floor_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)?;
        Some(self.config.ocean.level_m() - floor_m)
    }

    /// Whether a place is on the face of a cliff: steep, with a drop below and more above.
    pub(in crate::play::server) fn is_on_cliff(&self, place: Geodetic) -> bool {
        let steep = self.far.rules.steep_rad;
        if self.slope_rad(place).is_none_or(|slope| slope < steep) {
            return false;
        }
        let Some(here_m) = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)
        else {
            return false;
        };
        let around = (0..8).filter_map(|number| {
            let (east, north) = way(number, 8);
            self.ground_beside_m(place, east * LOOKS_ROUND_M, north * LOOKS_ROUND_M)
        });
        let (least_m, most_m) = around.fold((f64::MAX, f64::MIN), |(least, most), at| {
            (least.min(at), most.max(at))
        });
        here_m - least_m >= DROPS_M && most_m - here_m >= CLIMBS_M && !self.is_wet(place)
    }

    fn is_wet(&self, place: Geodetic) -> bool {
        self.sea_over_m(place).is_none_or(|deep_m| deep_m > -DRY_M)
    }

    /// Somewhere on a cliff near a player where somebody can be stuck.
    pub(in crate::play::server) fn cliff_near(
        &self,
        near: Geodetic,
        rng: &mut SeededRng,
    ) -> Option<Geodetic> {
        let mut clear: Option<(LocalFrame, Clear)> = None;
        let within_m = self.far.rules.within_m.max(LEAST_AWAY_M);
        (0..TRIES).find_map(|_| {
            let (sin, cos) = (rng.next_f64() * TAU).sin_cos();
            let away_m = LEAST_AWAY_M + (within_m - LEAST_AWAY_M) * rng.next_f64();
            let at = aside(near, sin * away_m, cos * away_m);
            if !self.is_on_cliff(at) {
                return None;
            }
            let (frame, clear) = clear.get_or_insert_with(|| {
                let frame = LocalFrame::at(Geodetic {
                    height_m: 0.0,
                    ..near
                });
                let clear = self.clear_around(&frame, within_m + CLEAR_M);
                (frame, clear)
            });
            let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
            clear
                .is_free(frame, at, CLEAR_M)
                .then_some(Geodetic { height_m, ..at })
        })
    }

    /// The nearest level ground with room round it that is dry, where somebody who was
    /// stuck is put down.
    pub(in crate::play::server) fn level_ground_near(&self, near: Geodetic) -> Option<Geodetic> {
        let frame = LocalFrame::at(Geodetic {
            height_m: 0.0,
            ..near
        });
        let clear = self.clear_around(&frame, LANDS_WITHIN_M + LANDING_CLEAR_M);
        let steps = (LANDS_WITHIN_M / EVERY_M) as u32;
        (1..=steps).find_map(|step| {
            (0..WAYS).find_map(|number| {
                let (east, north) = way(number, WAYS);
                let away_m = f64::from(step) * EVERY_M;
                let at = aside(near, east * away_m, north * away_m);
                let is_level = self.slope_rad(at).is_some_and(|slope| slope < LEVEL_RAD);
                if !is_level
                    || !self.is_dry(at)
                    || !self.is_in_area(at)
                    || !clear.is_free(&frame, at, LANDING_CLEAR_M)
                {
                    return None;
                }
                let height_m = self.ground.height_m(at.latitude_rad, at.longitude_rad)?;
                Some(Geodetic { height_m, ..at })
            })
        })
    }

    fn is_in_area(&self, at: Geodetic) -> bool {
        self.config
            .area
            .is_none_or(|area| area.contains(at.latitude_rad, at.longitude_rad))
    }

    /// The nearest dry sand from somewhere on the water, straight over water that is deep
    /// enough for a boat until just before it.
    pub(in crate::play::server) fn shore_near(&self, at: Geodetic) -> Option<Shore> {
        let frame = LocalFrame::at(Geodetic {
            height_m: 0.0,
            ..at
        });
        let clear = self.clear_around(&frame, SHORE_WITHIN_M + PIER_CLEAR_M);
        let steps = (SHORE_WITHIN_M / EVERY_M) as u32;
        let mut nearest: Option<Shore> = None;
        for number in 0..WAYS {
            let (east, north) = way(number, WAYS);
            let (mut shallow, mut shallow_m) = (at, 0.0);
            let mut is_deep = true;
            for step in 1..=steps {
                let away_m = f64::from(step) * EVERY_M;
                if nearest.is_some_and(|known| known.away_m <= away_m) {
                    break;
                }
                let on = aside(at, east * away_m, north * away_m);
                let Some(deep_m) = self.sea_over_m(on) else {
                    break;
                };
                if !clear.is_free(&frame, on, PIER_CLEAR_M) {
                    break;
                }
                is_deep &= deep_m > KEEL_M;
                if is_deep {
                    shallow = on;
                    shallow_m = away_m;
                }
                if deep_m < -DRY_M {
                    if self.is_in_area(on) {
                        // On from the last place looked at, as far as the boat floats.
                        while shallow_m + 1.0 < away_m {
                            shallow_m += 1.0;
                            let next = aside(at, east * shallow_m, north * shallow_m);
                            if self.sea_over_m(next).is_none_or(|deep_m| deep_m <= KEEL_M) {
                                break;
                            }
                            shallow = next;
                        }
                        nearest = Some(Shore {
                            dry: on,
                            away_m,
                            shallow,
                        });
                    }
                    break;
                }
            }
        }
        nearest
    }

    /// Where somebody who gets out of a boat over its bow can stand, given the compass
    /// direction the shore is in, in radians.
    pub(in crate::play::server) fn wades_from(&self, boat: Geodetic, shore_rad: f64) -> Geodetic {
        let (sin, cos) = shore_rad.sin_cos();
        let on = |number: u32| {
            let away_m = f64::from(number);
            aside(boat, sin * away_m, cos * away_m)
        };
        (0..WADES_AT_MOST_M)
            .map(on)
            .find(|at| self.sea_over_m(*at).is_some_and(|deep_m| deep_m < WADES_M))
            .unwrap_or(boat)
    }

    /// Water near a player where somebody can have been carried out to.
    pub(in crate::play::server) fn far_out_near(
        &self,
        near: Geodetic,
        rng: &mut SeededRng,
    ) -> Option<(Geodetic, Shore)> {
        let rules = self.far.rules;
        let deep = |at: Geodetic| self.sea_over_m(at).is_some_and(|deep_m| deep_m > DEEP_M);
        let at = (0..TRIES).find_map(|_| {
            let (sin, cos) = (rng.next_f64() * TAU).sin_cos();
            let away_m = rules.within_m * rng.next_f64().sqrt();
            let at = aside(near, sin * away_m, cos * away_m);
            // Far enough out, as well as it can be told from so few places.
            let is_far = deep(at)
                && (0..16).all(|number| {
                    let (east, north) = way(number, 16);
                    [0.5, 1.0].into_iter().all(|share| {
                        let far_m = rules.out_from_m * share;
                        self.sea_over_m(aside(at, east * far_m, north * far_m))
                            .is_none_or(|deep_m| deep_m > 0.0)
                    })
                });
            is_far.then_some(at)
        })?;
        Some((at, self.shore_near(at)?))
    }

    /// Where a boat comes into view that comes to a place from a compass direction, as
    /// nearly as there is water for it.
    pub(in crate::play::server) fn boat_comes_from(
        &self,
        to: Geodetic,
        from_rad: f64,
    ) -> Option<Geodetic> {
        let frame = LocalFrame::at(Geodetic {
            height_m: 0.0,
            ..to
        });
        let far_m = self.far.rules.boat_from_m.max(EVERY_M);
        let clear = self.clear_around(&frame, far_m + PIER_CLEAR_M);
        let steps = (far_m / EVERY_M) as u32;
        // Straight from there first, then more and more to either side.
        (0..WAYS).find_map(|number| {
            let turns = f64::from(number.div_ceil(2)) / f64::from(WAYS) * TAU;
            let from_rad = if number % 2 == 0 {
                from_rad + turns
            } else {
                from_rad - turns
            };
            let (east, north) = from_rad.sin_cos();
            let on = |step: u32| {
                let away_m = f64::from(step) * EVERY_M;
                aside(to, east * away_m, north * away_m)
            };
            let is_open = (1..=steps).all(|step| {
                self.sea_over_m(on(step))
                    .is_some_and(|deep_m| deep_m > DEEP_M)
                    && clear.is_free(&frame, on(step), PIER_CLEAR_M)
            });
            is_open.then(|| on(steps))
        })
    }

    /// How high a helicopter stands over somebody, in metres above the ellipsoid, so that
    /// its rotor is clear of the slope.
    pub(in crate::play::server) fn hovers_at_m(&self, over: Geodetic) -> f64 {
        let reach_m = self.gear.helicopter.rotor_radius_m + 3.0;
        let around_m = (0..12)
            .filter_map(|number| {
                let (east, north) = way(number, 12);
                self.ground_beside_m(over, east * reach_m, north * reach_m)
            })
            .fold(f64::MIN, f64::max);
        (over.height_m + self.far.rules.hovers_m).max(around_m + 6.0)
    }
}

/// A direction from one place to another in words.
pub(in crate::play::server) fn direction_words(bearing_rad: f64) -> &'static str {
    const WORDS: [&str; 8] = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    let number = (bearing_rad.rem_euclid(TAU) / TAU * 8.0).round() as usize % WORDS.len();
    WORDS.get(number).copied().unwrap_or("north")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directions_are_named_all_the_way_round() {
        assert_eq!(direction_words(0.0), "north");
        assert_eq!(direction_words(-0.1), "north");
        assert_eq!(direction_words(TAU * 0.25), "east");
        assert_eq!(direction_words(-TAU * 0.125), "north-west");
    }
}
