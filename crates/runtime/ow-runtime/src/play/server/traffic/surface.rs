//! What the surface of a street does to those who drive on it: they lean with its crown and with
//! the tilt of a bend, steer round its holes or slow down for them, and dip where they do not.

use super::{Lane, TrafficCar};
use ow_built::{Pothole, ROAD_LIFT_M, Road};
use ow_traffic::height_on;

/// How far from the middle of a car its wheels run, how wide one is with room to spare, and how
/// far before and behind the middle they are as a share of half the car, all but the last in
/// metres.
const WHEELS_OUT_M: f64 = 0.76;
const WHEEL_WIDE_M: f64 = 0.16;
const WHEELS_FORE: f64 = 0.62;
/// How far ahead a driver sees a hole, in metres and in seconds.
const SEES_M: f64 = 9.0;
const SEES_S: f64 = 2.2;
/// How far to a side they go for one at most, in metres, and how near the side of a car comes to
/// the edge of its lane then.
const MOST_ASIDE_M: f64 = 0.75;
const EDGE_ROOM_M: f64 = 0.1;
/// How fast they go through one they cannot go round, in metres per second.
const THROUGH_M_S: f64 = 4.0;
/// How gently they slow down for it, in metres per second squared.
const SLOWS_M_S2: f64 = 1.5;
/// Of so many drivers one sees no hole.
const CARELESS_ONE_IN: u64 = 6;
/// How fast a car comes to lean with the road, in radians per second.
const LEANS_RAD_S: f64 = 0.12;

/// A hole in a lane.
#[derive(Debug, Clone, Copy)]
pub(super) struct Hole {
    /// How far from where the lane starts it is, and how far right of the middle of the lane, in
    /// metres.
    gone_m: f64,
    aside_m: f64,
    hole: Pothole,
}

/// How a lane lies from side to side.
#[derive(Debug, Clone, Default)]
pub(super) struct Surface {
    /// How much the road rises to the left of the way its line runs, and how much it falls from
    /// its middle, at each point of the line, both as metres for each metre; empty for none.
    leans: Vec<f64>,
    crowns: Vec<f64>,
    /// How far the road goes to either side of its middle, in metres.
    half_road_m: f64,
    /// The holes in reach of the wheels of cars on it, from its start on.
    holes: Vec<Hole>,
}

impl Surface {
    /// That of a road for a lane `side_m` metres to the right of its middle.
    pub(super) fn of(
        (number, road): (usize, &Road),
        length_m: f64,
        (forward, side_m, half_wide_m): (bool, f64, f64),
        holes: &[Pothole],
    ) -> Self {
        let wide = |list: &[f32]| list.iter().copied().map(f64::from).collect();
        let way = if forward { 1.0 } else { -1.0 };
        let mut holes: Vec<Hole> = holes
            .iter()
            .filter(|hole| hole.road == number)
            .map(|hole| Hole {
                gone_m: if forward {
                    hole.along_m
                } else {
                    length_m - hole.along_m
                },
                aside_m: -hole.left_m * way - side_m,
                hole: *hole,
            })
            .filter(|hole| hole.aside_m.abs() < half_wide_m + hole.hole.half_m.1)
            .collect();
        holes.sort_by(|a, b| a.gone_m.total_cmp(&b.gone_m));
        Self {
            leans: wide(&road.leans),
            crowns: wide(&road.crowns),
            half_road_m: f64::from(road.width_m) * 0.5,
            holes,
        }
    }
}

impl Surface {
    /// How much higher than the middle of the map's line the asphalt is drawn, `along_m` metres
    /// along that and so many to the left of it, in metres.
    fn over_m(&self, line: &[(f64, f64)], along_m: f64, left_m: f64) -> f64 {
        let of = |list: &[f64]| height_on(line, list, along_m).unwrap_or(0.0);
        let to_edge_m = (self.half_road_m - left_m.abs()).max(0.0);
        ROAD_LIFT_M + of(&self.leans) * left_m + of(&self.crowns) * to_edge_m
    }
}

/// How deep the holes of a lane are for a wheel, in metres.
fn depth_m(holes: &[Hole], gone_m: f64, aside_m: f64) -> f64 {
    holes
        .iter()
        .map(|hole| {
            let (ahead_m, over_m) = (gone_m - hole.gone_m, aside_m - hole.aside_m);
            hole.hole.depth_at_m(ahead_m, over_m)
        })
        .fold(0.0, f64::max)
}

impl Lane {
    /// Whether there is a hole in the lane between two places, in metres from where it starts.
    pub(super) fn has_hole_between(&self, from_m: f64, to_m: f64) -> bool {
        self.surface.holes.iter().any(|hole| {
            hole.gone_m + hole.hole.half_m.0 > from_m && hole.gone_m - hole.hole.half_m.0 < to_m
        })
    }

    /// How the road leans to the right of the way the lane goes, in radians, `aside_m` metres
    /// right of its middle.
    pub(super) fn leans_right_rad(&self, along_m: f64, aside_m: f64) -> f64 {
        let of = |list: &[f64]| height_on(&self.line, list, along_m).unwrap_or(0.0);
        let way = if self.forward { 1.0 } else { -1.0 };
        let right_m = self.side_m + aside_m;
        // Astride of the middle it is level.
        let side = (right_m / WHEELS_OUT_M).clamp(-1.0, 1.0);
        (of(&self.surface.leans) * way + of(&self.surface.crowns) * side).atan()
    }

    /// How high the asphalt is that is drawn `aside_m` metres right of the middle of the lane, in
    /// metres.
    pub(super) fn asphalt_m(&self, along_m: f64, aside_m: f64) -> f64 {
        let right_m = self.side_m + aside_m;
        let left_m = if self.forward { -right_m } else { right_m };
        self.height_m(along_m) + self.surface.over_m(&self.line, along_m, left_m)
    }
}

impl TrafficCar {
    /// How far from the middle its wheels run, in metres: 0 for what has one after the other.
    fn wheels_out_m(&self) -> f64 {
        if self.half_m.0 < WHEELS_OUT_M {
            0.0
        } else {
            WHEELS_OUT_M
        }
    }

    /// Where in its lane its driver keeps for the next hole, who else would keep `keeps_m`
    /// metres right of the middle, and the fastest they go for one that they cannot go round, in
    /// metres per second. Holes are `much` times as deep as they are drawn.
    pub(super) fn minds_holes(&self, lane: &Lane, keeps_m: f64, much: f64) -> (f64, f64) {
        let is_careless = self.id.is_multiple_of(CARELESS_ONE_IN);
        if lane.surface.holes.is_empty() || much <= 0.0 || is_careless || self.turn.is_some() {
            return (keeps_m, f64::MAX);
        }
        let gone_m = lane.gone_m(self.driver.along_m);
        let sees_m = self.half_m.1 + SEES_M + self.driver.speed_m_s * SEES_S;
        let out_m = self.wheels_out_m();
        // Those it is not past yet.
        let next = lane.surface.holes.iter().find(|hole| {
            let ahead_m = hole.gone_m - gone_m;
            let is_near = ahead_m > -(self.half_m.1 + hole.hole.half_m.0) && ahead_m < sees_m;
            let clear_m = hole.hole.half_m.1 + WHEEL_WIDE_M;
            is_near
                && [-out_m, out_m]
                    .iter()
                    .any(|wheel| (keeps_m + wheel - hole.aside_m).abs() < clear_m)
        });
        let Some(hole) = next else {
            return (keeps_m, f64::MAX);
        };
        let clear_m = hole.hole.half_m.1 + WHEEL_WIDE_M;
        let room_m = (lane.half_wide_m - self.half_m.0 - EDGE_ROOM_M).max(0.0);
        let ways = [-out_m, out_m].into_iter().flat_map(|wheel| {
            // Just past it with this wheel, on either side of it.
            [-clear_m, clear_m].map(|past_m| hole.aside_m + past_m - wheel)
        });
        let is_clear = |keeps: &f64| {
            [-out_m, out_m]
                .iter()
                .all(|wheel| (keeps + wheel - hole.aside_m).abs() > clear_m - 1e-6)
        };
        let best = ways
            .filter(is_clear)
            .filter(|to_m| to_m.abs() <= room_m && (to_m - keeps_m).abs() <= MOST_ASIDE_M)
            .min_by(|a, b| (a - keeps_m).abs().total_cmp(&(b - keeps_m).abs()));
        match best {
            Some(to_m) => (to_m, f64::MAX),
            None => {
                let left_m = (hole.gone_m - gone_m - self.half_m.1).max(0.0);
                let most = (THROUGH_M_S * THROUGH_M_S + 2.0 * SLOWS_M_S2 * left_m).sqrt();
                (keeps_m, most)
            }
        }
    }

    /// Leans it with the road for `dt` seconds, and has it dip where its wheels are in a hole.
    /// Holes are `much` times as deep as they are drawn.
    pub(super) fn lie_on(&mut self, lane: &Lane, dt: f64, much: f64) {
        let is_on_it = self.turn.is_none() && self.fills.is_none();
        let wanted = if is_on_it {
            lane.leans_right_rad(self.driver.along_m, self.aside_m)
        } else {
            0.0
        };
        let step = LEANS_RAD_S * dt;
        self.roll_rad += (wanted - self.roll_rad).clamp(-step, step);
        let holes = &lane.surface.holes;
        if !is_on_it || holes.is_empty() || much <= 0.0 {
            self.lies = ((self.roll_rad, 0.0), 0.0);
            return;
        }
        let (gone_m, out_m) = (lane.gone_m(self.driver.along_m), self.wheels_out_m());
        let fore_m = self.half_m.1 * WHEELS_FORE;
        let wheel = |ahead_m: f64, right_m: f64| {
            depth_m(holes, gone_m + ahead_m, self.aside_m + right_m) * much
        };
        let [fl, fr, bl, br] = [
            wheel(fore_m, -out_m),
            wheel(fore_m, out_m),
            wheel(-fore_m, -out_m),
            wheel(-fore_m, out_m),
        ];
        let right = (fr + br - fl - bl) * 0.5 / (2.0 * WHEELS_OUT_M);
        let back = (bl + br - fl - fr) * 0.5 / (2.0 * fore_m.max(0.5));
        self.lies = ((self.roll_rad + right, back), (fl + fr + bl + br) * 0.25);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_built::{GeoPoint, RoadPoint};

    #[test]
    fn what_is_laid_on_a_street_lies_as_high_as_the_street_is_drawn() {
        let point = |height_m: f32| RoadPoint {
            point: GeoPoint::new(0.0, 0.0),
            height_m,
        };
        let road = Road {
            points: vec![point(0.0), point(0.0)],
            width_m: 12.0,
            leans: vec![0.04, 0.08],
            crowns: vec![0.02, 0.01],
            ..Road::default()
        };
        let surface = Surface::of((0, &road), 20.0, (true, 3.0, 1.5), &[]);
        let line = [(0.0, 0.0), (0.0, 20.0)];
        for (along_m, left_m) in [(0.0, -3.0), (5.0, 3.0), (20.0, -6.0), (10.0, 0.0)] {
            let share = along_m / 20.0;
            let drawn_m =
                ROAD_LIFT_M + road.surface_m(0, share, left_m) + road.crown_m(0, share, left_m);
            let over_m = surface.over_m(&line, along_m, left_m);
            assert!((over_m - drawn_m).abs() < 1e-6, "{over_m} {drawn_m}");
        }
    }
}
