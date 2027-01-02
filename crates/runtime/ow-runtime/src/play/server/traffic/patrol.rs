//! Police cars on patrol, which drive as everybody else does, and what somebody at the wheel
//! has to mind on the road they are on: how fast it is and where its red light is.

use super::junctions::Stop;
use super::{LEVELS_APART_M, Lane, Traffic};
use ow_geo::{Geodetic, TileId};
use ow_math::SeededRng;
use ow_traffic::Lamp;

/// Sets the draw of who is on patrol apart from the others that are made from a car's number.
const PATROL_SEED: u64 = 0x5061_7472_6f6c_0001;
/// How far to the side of a lane somebody still drives along it, in metres: they may be on
/// the wrong side of the road.
const ALONG_WITHIN_M: f64 = 8.0;
/// How nearly the same way as a lane a car on it faces, as a cosine.
const SAME_WAY: f64 = 0.7;
/// Whoever came to a light this short a time after it turned red is let be, in seconds.
const JUST_TURNED_S: f64 = 0.6;

/// Whether the car made from a number is a police car, when they are `share` of all, 0 to 1.
pub(super) fn is_on_patrol(id: u64, share: f64) -> bool {
    SeededRng::new(id ^ PATROL_SEED).next_f64() < share
}

/// What somebody at the wheel has to mind on the road they are on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct RoadUnder {
    /// The tile, the road's number in it and whether they go from its start to its end.
    pub(in crate::play::server) road: (TileId, usize, bool),
    /// The usual speed on it, in metres per second.
    pub(in crate::play::server) usual_m_s: f64,
    /// How far they have to go to the stop line of the lights at its end, in metres, less
    /// than 0 once they are over it, and whether it is red there.
    pub(in crate::play::server) light: Option<(f64, bool)>,
}

impl Traffic {
    /// The road under a car at `place` that faces a compass direction, in radians, at a time
    /// in seconds, if it is on one.
    pub(in crate::play::server) fn road_under(
        &self,
        (place, heading_rad): (Geodetic, f64),
        seconds: f64,
    ) -> Option<RoadUnder> {
        let at = place.to_ecef();
        let mut nearest: Option<(f64, RoadUnder)> = None;
        for (tile, lanes) in &self.lanes {
            for lane in lanes {
                let Some((off_m, gone_m)) = lane.is_driven_by(place, heading_rad, at) else {
                    continue;
                };
                if nearest
                    .as_ref()
                    .is_some_and(|(least_m, _)| *least_m <= off_m)
                {
                    continue;
                }
                let stop = lane.stop.map(|stop: Stop| stop.run(&self.dark));
                let right_m = lane.beside(at).map_or(off_m, |(_, right_m)| right_m);
                let in_left_lane = lane.is_in_left_lane(gone_m, right_m);
                let is_red = |seconds: f64| {
                    stop.and_then(|stop| stop.lamp_for(in_left_lane, &self.lights_at(seconds)))
                        .map(|lamp| lamp == Lamp::Red)
                };
                let light = is_red(seconds).map(|now| {
                    let was = is_red(seconds - JUST_TURNED_S) == Some(true);
                    (lane.length_m - lane.end_back_m - gone_m, now && was)
                });
                nearest = Some((
                    off_m,
                    RoadUnder {
                        road: (*tile, lane.road, lane.forward),
                        usual_m_s: lane.class.speed_m_s(),
                        light,
                    },
                ));
            }
        }
        nearest.map(|(_, road)| road)
    }
}

impl Lane {
    /// How far a car that drives along the lane is to the side of its middle and how far it
    /// has come, in metres, if it does.
    pub(super) fn is_driven_by(
        &self,
        place: Geodetic,
        heading_rad: f64,
        at: ow_math::DVec3,
    ) -> Option<(f64, f64)> {
        // Most lanes are ruled out by where they are.
        let from_start = self.start.distance(at).min(self.end.distance(at));
        if from_start > self.length_m + ALONG_WITHIN_M * 2.0 {
            return None;
        }
        let (gone_m, right_m) = self.beside(at)?;
        let off_m = (right_m - self.side_m).abs();
        let along_m = if self.forward {
            gone_m
        } else {
            self.length_m - gone_m
        };
        let height_m = self.height_m(along_m);
        let (_, way_rad) = self.place(along_m, height_m)?;
        let is_on = off_m <= ALONG_WITHIN_M
            && (way_rad - heading_rad).cos() >= SAME_WAY
            && (place.height_m - height_m).abs() <= LEVELS_APART_M;
        is_on.then_some((off_m, gone_m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_cars_are_on_patrol_as_the_rules_say() {
        let count = |share: f64| (0..10_000).filter(|id| is_on_patrol(*id, share)).count();
        assert_eq!(count(0.0), 0);
        assert_eq!(count(1.0), 10_000);
        assert!((150..250).contains(&count(0.02)), "{}", count(0.02));
    }
}
