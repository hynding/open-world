//! Streets that are shut to vehicles, by an experiment or a crew at work.

use super::Ride;
use super::{Lane, Traffic, TrafficCar};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, hypot};
use ow_rules::ChanceRules;
use std::collections::BTreeMap;

/// How far a place is from a line, both in metres east and north.
fn from_line_m(line: &[(f64, f64)], at: (f64, f64)) -> f64 {
    let from_piece_m = |pair: &[(f64, f64)]| {
        let (from, to) = (pair[0], pair[1]);
        let (east, north) = (to.0 - from.0, to.1 - from.1);
        let long = (east * east + north * north).max(1e-12);
        let share = ((at.0 - from.0) * east + (at.1 - from.1) * north) / long;
        let share = share.clamp(0.0, 1.0);
        hypot(from.0 + east * share - at.0, from.1 + north * share - at.1)
    };
    line.windows(2)
        .map(from_piece_m)
        .fold(f64::INFINITY, f64::min)
}

/// Which lanes one of some places is by: each in Earth-centred metres at sea level, and within
/// how many metres of a lane's road. After an earthquake there are hundreds of places and
/// thousands of lanes, and nearly none of them are near each other, so `is_by` is asked only of
/// those that may be: it has the lane, the number of the place, and where that is in metres
/// east and north of where the lane is measured from.
pub(super) fn lanes_by(
    lanes: &BTreeMap<TileId, Vec<Lane>>,
    places: &[(DVec3, f64)],
    is_by: impl Fn(&Lane, usize, (f64, f64)) -> bool,
) -> Vec<(TileId, usize)> {
    let mut found = Vec::new();
    if places.is_empty() {
        return found;
    }
    // The lanes of one road are measured from the same place.
    let mut from: (Option<LocalFrame>, Vec<(f64, f64)>) = (None, Vec::new());
    for (tile, lanes) in lanes {
        for (number, lane) in lanes.iter().enumerate() {
            if from.0 != Some(lane.frame) {
                from.0 = Some(lane.frame);
                from.1.clear();
                from.1.extend(places.iter().map(|(at, _)| {
                    let local = lane.frame.to_local(*at);
                    (local.x, -local.z)
                }));
            }
            let far = (f64::INFINITY, f64::NEG_INFINITY);
            let (mut east, mut north) = (far, far);
            for point in &lane.line {
                east = (east.0.min(point.0), east.1.max(point.0));
                north = (north.0.min(point.1), north.1.max(point.1));
            }
            let mut by = places.iter().zip(&from.1).enumerate();
            let is_near = by.any(|(index, ((_, within_m), at))| {
                at.0 >= east.0 - within_m
                    && at.0 <= east.1 + within_m
                    && at.1 >= north.0 - within_m
                    && at.1 <= north.1 + within_m
                    && is_by(lane, index, *at)
            });
            if is_near {
                found.push((*tile, number));
            }
        }
    }
    found
}

impl Traffic {
    /// Sets which draw of chance puts drivers on the roads.
    pub(in crate::play::server) fn draw_of(&mut self, chance: ChanceRules) {
        self.salt = chance.salt();
    }

    /// Shuts the streets whose middle comes so many metres near to one of some places in
    /// Earth-centred metres at sea level, and opens every other. Whoever is in one drives on
    /// out of it, and nobody sets out there.
    pub(in crate::play::server) fn shut_near(
        &mut self,
        places: impl Iterator<Item = (DVec3, f64)>,
    ) {
        self.shut_by = places.collect();
        self.find_shut_lanes();
        for car in self.cars.iter_mut().filter(|car| car.turn.is_none()) {
            car.next = None;
        }
    }

    /// Whether nobody may drive into a lane, or set out in it.
    pub(super) fn is_shut(&self, lane: (TileId, usize)) -> bool {
        self.shut.contains(&lane)
    }

    /// Finds which of the lanes that are here are shut.
    pub(super) fn find_shut_lanes(&mut self) {
        self.ways_changed();
        self.shut.clear();
        self.find_gaps();
        let shut_by: Vec<(DVec3, f64)> =
            (self.shut_by.iter().copied().chain(self.cordoned_places())).collect();
        let found = lanes_by(&self.lanes, &shut_by, |lane, index, at| {
            (shut_by.get(index))
                .is_some_and(|(_, within_m)| from_line_m(&lane.line, at) <= *within_m)
        });
        self.shut.extend(found);
    }

    /// Everything that drives: its number, whether it is a bicycle, and where it is.
    pub(in crate::play::server) fn by_number(
        &self,
    ) -> impl Iterator<Item = (u64, bool, Geodetic)> + '_ {
        let of = |car: &TrafficCar| (car.id, car.ride == Ride::Bicycle, car.place);
        self.cars.iter().map(of)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_as_far_from_a_line_as_from_its_nearest_piece() {
        let line = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(from_line_m(&line, (5.0, 3.0)), 3.0);
        assert_eq!(from_line_m(&line, (12.0, 5.0)), 2.0);
        assert_eq!(from_line_m(&line, (-3.0, 4.0)), 5.0);
        assert_eq!(from_line_m(&line[..1], (0.0, 0.0)), f64::INFINITY);
    }
}
