//! Crowds on paths: people spread over the width and go slower the closer together they
//! are. The rule `street.crowding` turns it on.

use super::Person;
use ow_agents::{crowd_pace, room_round_m2};
use ow_geo::LocalFrame;
use ow_math::{SeededRng, hypot};
use std::collections::BTreeMap;

/// How near others are who count as the crowd round somebody, in metres.
const ROUND_M: f64 = 2.5;
/// Whoever is higher or lower than this, in metres, is on another level.
const SAME_LEVEL_M: f64 = 2.5;
/// How much wider a path is, to each side, than where people who keep to its edge walk, in metres.
const EDGE_M: f64 = 0.5;
/// How near the middle of a path, as a share of the way to its edge, people keep at the nearest.
const MIDDLE: f64 = 0.05;
/// Mixed into somebody's number for where across a path they walk.
const SPREAD_SALT: u64 = 0x0063_726f_7764;

/// Metres east, north and up.
type At = (f64, f64, f64);

/// Everybody who is on a path, by where they are.
pub(super) struct Crowd {
    frame: LocalFrame,
    squares: BTreeMap<(i64, i64), Vec<(u64, At)>>,
}

/// Which square of the ground a place is in.
fn square(at: At) -> (i64, i64) {
    let of = |m: f64| (m / ROUND_M).floor() as i64;
    (of(at.0), of(at.1))
}

/// Whether somebody walks in the crowd of a path.
fn is_in_it(person: &Person) -> bool {
    person.on_path && person.crossing.is_none() && !person.races && !person.runs
}

/// How far to the left of where they would keep to the edge somebody walks, as metres to the
/// right, in a crowd on a path.
pub(super) fn keeps_in_m(person: &Person) -> f64 {
    if !is_in_it(person) {
        return 0.0;
    }
    let keeps = SeededRng::new(person.id)
        .fork(SPREAD_SALT)
        .range(MIDDLE, 1.0);
    (keeps - 1.0) * person.walker.side_m
}

impl Crowd {
    /// Everybody in the crowds, if the rule `street.crowding` has there be any.
    pub(super) fn among(people: &[Person], crowding: f64) -> Option<Self> {
        let first = people.first().filter(|_| crowding >= 0.5)?;
        let mut crowd = Self {
            frame: LocalFrame::at(first.place),
            squares: BTreeMap::new(),
        };
        for person in people.iter().filter(|person| person.on_path) {
            let at = crowd.at(person);
            let there = crowd.squares.entry(square(at)).or_default();
            there.push((person.id, at));
        }
        Some(crowd)
    }

    fn at(&self, person: &Person) -> At {
        let local = self.frame.to_local(person.place.to_ecef());
        (local.x, -local.z, person.place.height_m)
    }

    /// How fast somebody gets on for those round them, as a share of how fast they walk alone.
    pub(super) fn pace(&self, person: &Person) -> f64 {
        if !is_in_it(person) {
            return 1.0;
        }
        let at = self.at(person);
        let (east, north) = square(at);
        let squares =
            (east - 1..=east + 1).flat_map(|e| (north - 1..=north + 1).map(move |n| (e, n)));
        let round = squares
            .filter_map(|square| self.squares.get(&square))
            .flatten()
            .filter(|(id, other)| {
                *id != person.id
                    && hypot(other.0 - at.0, other.1 - at.1) <= ROUND_M
                    && (other.2 - at.2).abs() <= SAME_LEVEL_M
            })
            .count();
        let side_m = person.walker.side_m;
        let aside_m = side_m + person.aside_m;
        let room_m2 = room_round_m2(ROUND_M, side_m.abs() + EDGE_M, aside_m);
        crowd_pace(round as f64 / room_m2.max(1.0))
    }
}
