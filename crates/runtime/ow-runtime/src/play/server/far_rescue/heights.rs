//! People who are stuck high up on a building: on a roof whose door has fallen shut behind
//! them, or at a window of a room they cannot get out of.

use super::super::open_ground::level;
use super::super::town::{apart, inside};
use super::super::{PlayServer, Player};
use super::crew::bearing_rad;
use super::spots::aside;
use crate::ServerContext;
use ow_built::{Building, GeoPoint, Roof, WindowPane, window_panes};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot};

/// How high over the ground somebody is who cannot just climb down, at least and at most, in
/// metres.
const HIGH_M: (f64, f64) = (3.6, 21.0);
/// How far in from the edge of a roof somebody stands, in metres.
const IN_FROM_EDGE_M: f64 = 1.1;
/// How long the wall under them is at least, in metres.
const WALL_M: f64 = 4.0;
/// How far outside a wall it has to be free of other buildings, in metres.
const FREE_OUTSIDE_M: f64 = 2.5;
/// How far over the edge of a roof or the sill of a window the tip of a ladder is, in metres.
const TIP_OVER_M: f64 = 0.35;
/// How far outside the wall the tip stays, in metres.
const TIP_OUTSIDE_M: f64 = 0.15;
/// How much the height of somebody may differ from that of the roof they stand on, in metres.
const ON_IT_M: f64 = 0.7;
/// The size of a window people lean out of: half of how wide and half of how high it is at
/// least, in metres.
const WINDOW_HALF_M: (f64, f64) = (0.3, 0.45);
/// How far below the lower edge of a window the feet of somebody are who leans out of it, and
/// how far outside the wall their middle is, in metres.
const SILL_OVER_FEET_M: f64 = 1.0;
const LEANS_OUT_M: f64 = 0.12;
/// Nobody gets stuck nearer to a player than this, in metres.
const LEAST_AWAY_M: f64 = 18.0;
/// How many buildings and how many places on each are tried at once.
const BUILDINGS_TRIED: usize = 8;
const PLACES_TRIED: usize = 2;
/// How far along the road a fire engine may stop from the place right below somebody, in
/// metres, which its ladder has to make up for.
const STOPS_OFF_M: f64 = 11.0;
/// How high the foot of its ladder is over the road, in metres.
pub(super) const TURNTABLE_UP_M: f64 = 3.2;

/// Somebody high up, and how a ladder gets to them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct HighPlace {
    /// Where they stand.
    pub(super) feet: Geodetic,
    /// The way out from the wall, as a compass direction in radians.
    pub(super) outward_rad: f64,
    /// Where the tip of a ladder comes to.
    pub(super) tip: Geodetic,
}

/// A wall of a building in metres east and north: its two ends, and the way out from it.
struct Wall {
    from: (f64, f64),
    to: (f64, f64),
    outward: (f64, f64),
}

/// The walls of an outline, whichever way round it goes.
fn walls(corners: &[(f64, f64)]) -> Vec<Wall> {
    let next = || corners.iter().zip(corners.iter().cycle().skip(1));
    let twice_m2: f64 = next().map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    let side = if twice_m2 > 0.0 { 1.0 } else { -1.0 };
    next()
        .filter_map(|(from, to)| {
            let (east, north) = (to.0 - from.0, to.1 - from.1);
            let long_m = hypot(east, north);
            (long_m >= WALL_M).then(|| Wall {
                from: *from,
                to: *to,
                outward: (north / long_m * side, -east / long_m * side),
            })
        })
        .collect()
}

fn corners_of(building: &Building, frame: &LocalFrame) -> Vec<(f64, f64)> {
    let flat = |corner: &GeoPoint| super::super::open_ground::flat(frame, *corner);
    building.footprint.iter().map(flat).collect()
}

fn at_height(place: Geodetic, height_m: f64) -> Geodetic {
    Geodetic { height_m, ..place }
}

impl PlayServer {
    /// How high a place is over the ground under it, in metres.
    fn over_ground_m(&self, place: Geodetic) -> Option<f64> {
        let ground_m = self
            .ground
            .height_m(place.latitude_rad, place.longitude_rad)?;
        Some(place.height_m - ground_m)
    }

    /// Whether a player stands on the roof of a building they cannot just climb down from.
    pub(super) fn is_on_high_roof(&self, player: &Player) -> bool {
        player.below().is_none()
            && self
                .over_ground_m(player.place)
                .is_some_and(|over_m| over_m >= HIGH_M.0)
            && self.roof_under(player.place).is_some()
    }

    /// The corners of the building whose roof is right under a place, in a level frame there.
    fn roof_under(&self, place: Geodetic) -> Option<(LocalFrame, Vec<(f64, f64)>)> {
        let frame = level(place);
        self.ground.built_tiles().find_map(|tile| {
            let mut buildings = (0_u32..).zip(&tile.buildings);
            buildings.find_map(|(number, building)| {
                let walls_m = f64::from(building.base_m + building.height_m);
                let rises_m = match building.roof {
                    Roof::Flat => 0.0,
                    Roof::Deck => return None,
                    _ => f64::from(building.roof_height_m),
                };
                let is_level =
                    (walls_m - ON_IT_M..walls_m + rises_m + ON_IT_M).contains(&place.height_m);
                if !is_level || self.ground.has_fallen(tile.id, number) {
                    return None;
                }
                let corners = corners_of(building, &frame);
                inside(&corners, (0.0, 0.0)).then_some((frame, corners))
            })
        })
    }

    /// Whether a place is on the roof somebody else stands on, or in the air over it.
    pub(super) fn is_over_roof_of(&self, stands: Geodetic, other: Geodetic) -> bool {
        self.roof_under(stands).is_some_and(|(frame, corners)| {
            let at = frame.to_local(other.to_ecef());
            inside(&corners, (at.x, -at.z))
        })
    }

    /// Whether a place is on the roof of a building, however high that is.
    pub(super) fn is_on_a_roof(&self, place: Geodetic) -> bool {
        self.roof_under(place).is_some()
    }

    /// Whether the ladder of a fire engine on the nearest road gets to a place, clear of
    /// other buildings, trees and whatever else is solid.
    fn ladder_reaches(
        &self,
        high: &HighPlace,
        clear: impl Fn(Geodetic) -> bool,
        context: &ServerContext<'_>,
    ) -> bool {
        let (sin, cos) = high.outward_rad.sin_cos();
        let outside = aside(high.tip, sin * FREE_OUTSIDE_M, cos * FREE_OUTSIDE_M);
        if !clear(outside) {
            return false;
        }
        let Some(up_m) = self.over_ground_m(outside) else {
            return false;
        };
        let up_m = (up_m - TURNTABLE_UP_M).max(0.0);
        let reach_m = self.far.rules.ladder_m;
        let level_m = (reach_m * reach_m - up_m * up_m).max(0.0).sqrt();
        let beside_m = (level_m * level_m - STOPS_OFF_M * STOPS_OFF_M)
            .max(0.0)
            .sqrt();
        let Some(stop) = self.traffic.stops_near(high.tip, beside_m) else {
            return false;
        };
        let way = LocalFrame::at(high.tip).to_local(stop.to_ecef());
        let (east, north) = (way.x, -way.z);
        // From before the wall, and not over the roof from behind.
        if east * sin + north * cos < 1.0 {
            return false;
        }
        let from = super::crew::raised(stop, TURNTABLE_UP_M + 0.4).to_ecef();
        let to = super::crew::raised(high.tip, 0.5).to_ecef() - from;
        let far_m = to.length().max(1e-6);
        let physics = &context.ports.physics;
        physics
            .raycast(from, (to / far_m).as_vec3(), far_m, None)
            .is_none()
    }

    /// Where a ladder would get to a player on a roof: at the nearest edge that a fire engine
    /// gets to.
    pub(super) fn ladder_to(
        &self,
        place: Geodetic,
        context: &ServerContext<'_>,
    ) -> Option<HighPlace> {
        let (frame, corners) = self.roof_under(place)?;
        let free = self.clear_around(&frame, self.far.rules.ladder_m * 3.0);
        let clear = |at: Geodetic| !free.is_indoors(&frame, at.to_ecef());
        let mut edges: Vec<(f64, HighPlace)> = walls(&corners)
            .iter()
            .flat_map(|wall| {
                let long = (wall.to.0 - wall.from.0, wall.to.1 - wall.from.1);
                let long_m = hypot(long.0, long.1);
                let nearest = -(wall.from.0 * long.0 + wall.from.1 * long.1) / (long_m * long_m);
                let margin = (1.0 / long_m).min(0.5);
                [nearest.clamp(margin, 1.0 - margin), 0.5].map(|share| {
                    let edge = (wall.from.0 + long.0 * share, wall.from.1 + long.1 * share);
                    let high = on_edge(place, edge, wall.outward);
                    (hypot(edge.0, edge.1), high)
                })
            })
            .collect();
        edges.sort_by(|a, b| a.0.total_cmp(&b.0));
        edges
            .into_iter()
            .map(|(_, high)| high)
            .find(|high| self.ladder_reaches(high, clear, context))
    }

    /// Somewhere high up on a building near a player where somebody can be stuck: on its roof,
    /// or at a window.
    pub(super) fn high_near(
        &self,
        near: Geodetic,
        at_window: bool,
        rng: &mut SeededRng,
        context: &ServerContext<'_>,
    ) -> Option<HighPlace> {
        let within_m = self.far.rules.high_within_m.max(LEAST_AWAY_M);
        let frame = level(near);
        let mut found: Vec<_> = self
            .ground
            .built_tiles()
            .flat_map(|tile| (0_u32..).zip(&tile.buildings).map(move |it| (tile, it)))
            .filter(|(tile, (number, building))| {
                let over_m = f64::from(building.height_m);
                let is_right = building.stilts.is_none()
                    && building.courts.is_empty()
                    && (HIGH_M.0..HIGH_M.1 + 3.0).contains(&over_m)
                    && (at_window || building.roof == Roof::Flat);
                let away_m = building.footprint.first().map_or(f64::INFINITY, |corner| {
                    let (east, north) = super::super::open_ground::flat(&frame, *corner);
                    hypot(east, north)
                });
                is_right
                    && (LEAST_AWAY_M..within_m).contains(&away_m)
                    && !self.ground.has_fallen(tile.id, *number)
            })
            .collect();
        let free = self.clear_around(&frame, within_m + 60.0);
        let clear = |at: Geodetic| !free.is_indoors(&frame, at.to_ecef());
        for _ in 0..BUILDINGS_TRIED.min(found.len()) {
            let (tile, (number, building)) = found.swap_remove(rng.index(found.len()));
            let mut places: Vec<HighPlace> = if at_window {
                window_panes(tile, number)
                    .iter()
                    .filter_map(at_window_of)
                    .collect()
            } else {
                let top_m = f64::from(building.base_m + building.height_m);
                let middle = at_height(near, top_m);
                walls(&corners_of(building, &frame))
                    .iter()
                    .map(|wall| {
                        let edge = (
                            f64::midpoint(wall.from.0, wall.to.0),
                            f64::midpoint(wall.from.1, wall.to.1),
                        );
                        on_edge(middle, edge, wall.outward)
                    })
                    .collect()
            };
            places.retain(|high| {
                let (sin, cos) = high.outward_rad.sin_cos();
                let outside = aside(high.tip, sin * FREE_OUTSIDE_M, cos * FREE_OUTSIDE_M);
                self.over_ground_m(outside)
                    .is_some_and(|over_m| (HIGH_M.0..HIGH_M.1).contains(&over_m))
            });
            for _ in 0..PLACES_TRIED.min(places.len()) {
                let high = places.swap_remove(rng.index(places.len()));
                if self.ladder_reaches(&high, clear, context) {
                    return Some(high);
                }
            }
        }
        None
    }
}

/// The place by an edge of a roof, which is so far east and north of a place as high as the
/// roof, with the way out from its wall.
fn on_edge(from: Geodetic, edge: (f64, f64), outward: (f64, f64)) -> HighPlace {
    let at = |out_m: f64| aside(from, edge.0 + outward.0 * out_m, edge.1 + outward.1 * out_m);
    let tip = at(TIP_OUTSIDE_M);
    HighPlace {
        feet: at(-IN_FROM_EDGE_M),
        outward_rad: outward.0.atan2(outward.1),
        tip: at_height(tip, from.height_m + TIP_OVER_M),
    }
}

/// The place of somebody who leans out of a window, if it is large enough.
fn at_window_of(pane: &WindowPane) -> Option<HighPlace> {
    if pane.right.length() < WINDOW_HALF_M.0 || pane.up.length() < WINDOW_HALF_M.1 {
        return None;
    }
    let outward = pane.right.cross(pane.up).try_normalize()?;
    let middle = Geodetic::from_ecef(pane.middle);
    let out = Geodetic::from_ecef(pane.middle + outward);
    let at = |out_m: f64, up: DVec3| Geodetic::from_ecef(pane.middle + outward * out_m + up);
    let sill = at(TIP_OUTSIDE_M, pane.up * -1.0);
    let feet = at(LEANS_OUT_M, pane.up * -1.0);
    Some(HighPlace {
        feet: at_height(feet, feet.height_m - SILL_OVER_FEET_M),
        outward_rad: bearing_rad(middle, out),
        tip: sill,
    })
}

/// Whether two places are as high as each other, more or less.
pub(super) fn is_level_with(a: Geodetic, b: Geodetic) -> bool {
    apart(a, b).1.abs() < HIGH_M.0 * 0.6
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_look_out_whichever_way_round_the_outline_goes() {
        let mut corners = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 6.0), (0.0, 6.0)];
        for _ in 0..2 {
            for wall in walls(&corners) {
                let middle = (
                    f64::midpoint(wall.from.0, wall.to.0),
                    f64::midpoint(wall.from.1, wall.to.1),
                );
                let beside = |far_m: f64| {
                    let to = (
                        middle.0 + wall.outward.0 * far_m,
                        middle.1 + wall.outward.1 * far_m,
                    );
                    inside(&corners, to)
                };
                assert!(!beside(0.5) && beside(-0.5));
            }
            corners.reverse();
        }
    }

    #[test]
    fn somebody_at_an_edge_stands_in_from_it_and_the_ladder_comes_from_outside() {
        let from = Geodetic::from_degrees(34.01, -118.49, 20.0);
        let high = on_edge(from, (8.0, 0.0), (1.0, 0.0));
        let (feet_m, tip_m) = (apart(from, high.feet).0, apart(from, high.tip).0);
        assert!(feet_m < 7.0 && tip_m > 8.0, "{feet_m} {tip_m}");
        assert!((high.outward_rad.to_degrees() - 90.0).abs() < 1e-6);
        assert!((high.tip.height_m - 20.35).abs() < 1e-6);
    }
}
