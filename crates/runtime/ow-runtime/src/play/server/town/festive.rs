//! What the streets have for days that are not like others: houses to go to, a street without
//! cars for a parade, and somebody who drops something.

use super::market::is_by_tree;
use super::{Town, apart, buskers, given, offset};
use crate::play::GroundTiles;
use ow_agents::{Composure, Walker, identity};
use ow_built::RoadKind;
use ow_geo::Geodetic;
use ow_math::{DVec3, hypot};
use ow_traffic::{height_on, length_of};

/// The shortest part of a street a parade goes along and the longest, in metres.
const PARADE_LEAST_M: f64 = 60.0;
const PARADE_MOST_M: f64 = 132.0;
/// How far to the side of its middle people walk at least on a path that is as wide as a
/// street, in metres.
const PLAZA_SIDE_M: f64 = 4.0;
/// How far from its ends a parade turns, in metres.
const FROM_ENDS_M: f64 = 6.0;
/// How far apart the places are at which it is seen whether there is room, in metres.
const LOOKED_EVERY_M: f64 = 4.0;
/// How far from the middle of the street the two ways of a parade are, the first choice
/// first, and how far from them trees have to be, in metres.
const LANES_M: [f64; 5] = [3.4, 2.7, 4.3, 5.2, 2.1];
const CLEAR_OF_TREES_M: f64 = 1.5;

/// A house as somebody sees it who goes to its door.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Front {
    /// The number of its building.
    pub(in crate::play::server) building: u64,
    /// Just before its door, and the end of its path at the street. The height is only about
    /// that of the ground.
    pub(in crate::play::server) door: Geodetic,
    pub(in crate::play::server) gate: Geodetic,
}

/// Where a parade can go: up one side of a street without cars and down the other.
#[derive(Debug, Clone, PartialEq)]
pub(in crate::play::server) struct Route {
    /// The middle of the street from end to end.
    pub(in crate::play::server) middle: Vec<Geodetic>,
    /// How far to its sides the two ways are, in metres.
    pub(in crate::play::server) lane_m: f64,
    /// Whether nothing is in the way of what is as wide as a car.
    pub(in crate::play::server) is_clear: bool,
}

/// How far apart places on a path are looked at, in metres.
const PATH_STEP_M: f64 = 9.0;

impl Town {
    /// The houses whose doors are within so many metres of a place.
    pub(in crate::play::server) fn fronts_near(&self, at: DVec3, within_m: f64) -> Vec<Front> {
        self.doors
            .values()
            .flatten()
            .filter(|house| house.gate.distance(at) < within_m)
            .map(|house| Front {
                building: house.building,
                door: house.home.door(),
                gate: house.home.gate(),
            })
            .collect()
    }

    /// Whether a place is on the part of a road that cars use.
    pub(in crate::play::server) fn is_driven(&self, at: Geodetic) -> bool {
        buskers::is_on_road(&self.stretches, at)
    }

    /// The part nearest to a player of the longest street without cars that is within so many
    /// metres of one, between two streets that cars cross it on.
    pub(in crate::play::server) fn parade_street(
        &self,
        players: &[DVec3],
        within_m: f64,
        ground: &GroundTiles,
    ) -> Option<Route> {
        let away_m = |at: DVec3| {
            let away = players.iter().map(|player| player.distance(at));
            away.fold(f64::MAX, f64::min)
        };
        let streets = self.stretches.values().flatten().filter(|stretch| {
            let is_wide = stretch.is_on_foot
                || (stretch.kind == RoadKind::Path && stretch.side_m >= PLAZA_SIDE_M);
            is_wide
                && stretch
                    .slots
                    .iter()
                    .any(|slot| away_m(slot.home) < within_m)
        });
        let (stretch, long_m) = streets
            .map(|stretch| (stretch, length_of(&stretch.line)))
            .filter(|(_, long_m)| *long_m > PARADE_LEAST_M)
            .max_by(|a, b| a.1.total_cmp(&b.1))?;
        let point = |along_m: f64, side_m: f64| {
            let walker = Walker {
                along_m,
                forward: true,
                side_m,
                short_m: (0.0, 0.0),
                speed_m_s: 0.0,
            };
            let ((east, north), _) = walker.place(&stretch.line)?;
            let height_m = height_on(&stretch.line, &stretch.heights, along_m)?;
            Some(offset(&stretch.frame, east, north, height_m))
        };
        let steps = ((long_m - 2.0 * FROM_ENDS_M) / LOOKED_EVERY_M).floor() as u32;
        let along = |step: u32| FROM_ENDS_M + f64::from(step) * LOOKED_EVERY_M;
        let middle: Vec<Geodetic> = (0..=steps)
            .map(|step| point(along(step), 0.0))
            .collect::<Option<_>>()?;
        // Where there is room at each step for each distance between the two ways.
        let free: Vec<[bool; LANES_M.len()]> = (0..=steps)
            .map(|step| {
                LANES_M.map(|lane_m| {
                    [-1.0, 1.0].into_iter().all(|side| {
                        point(along(step), side * lane_m).is_some_and(|at| {
                            !is_by_tree(ground, at, CLEAR_OF_TREES_M)
                                && !buskers::is_in_building(ground, at)
                        })
                    })
                })
            })
            .collect();
        let near_m: Vec<f64> = middle.iter().map(|at| away_m(at.to_ecef())).collect();
        let (least, most) = (
            (PARADE_LEAST_M / LOOKED_EVERY_M) as usize,
            (PARADE_MOST_M / LOOKED_EVERY_M) as usize,
        );
        let driven = |at: &Geodetic| self.is_driven(*at);
        // Every part between two crossings, cut to the longest a parade goes. Those with room
        // for floats come first, and then the one a player is nearest to the middle of.
        let mut parts: Vec<(bool, f64, usize, usize, f64)> = Vec::new();
        let mut from = 0;
        while from < middle.len() {
            let long = middle[from..].iter().take_while(|at| !driven(at)).count();
            let steps = long.min(most);
            for first in from..=(from + long).saturating_sub(steps) {
                if steps < least {
                    break;
                }
                let part = first..first + steps;
                let lane = (0..LANES_M.len())
                    .find(|lane| free[part.clone()].iter().all(|free| free[*lane]));
                parts.push((
                    lane.is_none(),
                    near_m[first + steps / 2],
                    first,
                    steps,
                    LANES_M[lane.unwrap_or(0)],
                ));
            }
            from += long + 1;
        }
        let (is_blocked, _, first, steps, lane_m) = parts
            .into_iter()
            .filter(|(_, away_m, ..)| *away_m < within_m)
            .min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)))?;
        Some(Route {
            middle: middle[first..first + steps].to_vec(),
            lane_m,
            is_clear: !is_blocked,
        })
    }

    /// Somebody who walks along by themselves, between so many metres of a place, with their
    /// name and where they are: the one nearest to the first of the two.
    pub(in crate::play::server) fn passer_by(
        &self,
        near: Geodetic,
        (from_m, to_m): (f64, f64),
    ) -> Option<(u64, String, Geodetic)> {
        let walking = self.people.iter().filter(|person| {
            person.composure == Composure::Calm
                && person.hired.is_none()
                && person.music.is_none()
                && !person.runs
                && person.rest.is_none()
                && person.crossing.is_none()
                && !buskers::is_on_road(&self.stretches, person.place)
        });
        let (_, person) = walking
            .map(|person| (apart(near, person.place), person))
            .filter(|((away_m, up_m), _)| (from_m..to_m).contains(away_m) && up_m.abs() < 3.0)
            .min_by(|a, b| a.0.0.total_cmp(&b.0.0))?;
        Some((person.id, identity(person.id).name, person.place))
    }

    /// Where somebody is, if they are out on their feet.
    pub(in crate::play::server) fn whereabouts(&self, id: u64) -> Option<Geodetic> {
        let person = self.people.iter().find(|person| person.id == id)?;
        (!person.composure.is_down()).then_some(person.place)
    }

    /// Places people walk by that are between so many metres of a place, off every road.
    pub(in crate::play::server) fn footways_near(
        &self,
        near: Geodetic,
        (from_m, to_m): (f64, f64),
    ) -> Vec<Geodetic> {
        let at = near.to_ecef();
        self.stretches
            .values()
            .flatten()
            .flat_map(|stretch| &stretch.slots)
            .filter(|slot| (from_m..to_m).contains(&slot.home.distance(at)))
            .map(|slot| Geodetic::from_ecef(slot.home))
            .filter(|place| !buskers::is_on_road(&self.stretches, *place))
            .collect()
    }

    /// Places on the paths between so many metres from one, also where nobody lives near.
    pub(in crate::play::server) fn on_paths_near(
        &self,
        near: Geodetic,
        (from_m, to_m): (f64, f64),
    ) -> Vec<Geodetic> {
        let at = near.to_ecef();
        let mut places = Vec::new();
        for stretch in self.stretches.values().flatten() {
            let local = stretch.frame.to_local(at);
            if stretch.kind != RoadKind::Path || !stretch.may_be_near((local.x, -local.z), to_m) {
                continue;
            }
            for (ends, heights) in stretch.line.windows(2).zip(stretch.heights.windows(2)) {
                let ([a, b], [low, high]) = (ends, heights) else {
                    continue;
                };
                let steps = ((b.0 - a.0).hypot(b.1 - a.1) / PATH_STEP_M).ceil().max(1.0);
                places.extend((0..steps as u32).map(|step| {
                    let share = f64::from(step) / steps;
                    let part = |from: f64, to: f64| from + (to - from) * share;
                    let (east, north) = (part(a.0, b.0), part(a.1, b.1));
                    offset(&stretch.frame, east, north, part(*low, *high))
                }));
            }
        }
        places.retain(|place| (from_m..to_m).contains(&place.to_ecef().distance(at)));
        places
    }
}

/// The given name of somebody, by their number.
pub(in crate::play::server) fn given_name(id: u64) -> String {
    given(&identity(id)).to_owned()
}

/// A place a distance east and north of another, at its height, in metres.
pub(in crate::play::server) fn beside(at: Geodetic, east_m: f64, north_m: f64) -> Geodetic {
    offset(&ow_geo::LocalFrame::at(at), east_m, north_m, at.height_m)
}

/// How far it is from one place to another over the ground, in metres, and which way, as a
/// compass direction in radians.
pub(in crate::play::server) fn way_to(from: Geodetic, to: Geodetic) -> (f64, f64) {
    let way = ow_geo::LocalFrame::at(from).to_local(to.to_ecef());
    (hypot(way.x, way.z), way.x.atan2(-way.z))
}
