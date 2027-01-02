//! Junctions where somebody on foot directs the traffic for a mission.
//!
//! As long as a mission asks for it the lights there are out, and everybody stops and goes in
//! turn, as at any junction whose lights are dark. While a player stands in the middle, those
//! who come from before and from behind them wait, and those from the sides go.

use super::junctions::Stop;
use super::{Lane, Traffic};
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, wrap_angle};
use std::f64::consts::FRAC_PI_4;

/// The most junctions at which traffic is directed at a time.
pub(super) const MOST_DIRECTED: usize = 6;
/// How long nobody new sets off after whoever directs has turned, so that the junction
/// empties, in seconds.
const EMPTIES_FOR_S: f64 = 1.6;

/// How near such a junction the roads are busy, in metres, and the share of the places on the
/// busiest of them that cars then fill at the least, whatever the hour: a quiet street needs
/// nobody to direct it.
const BUSY_WITHIN_M: f64 = 260.0;
const BUSY_SHARE: f64 = 0.8;

/// How far whoever directs may have gone since it was last noted where they stand, in metres.
const STANDS_WITHIN_M: f64 = 0.5;

/// A junction where the traffic is directed, or is to be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Directed {
    pub(super) junction: u64,
    /// The street whoever directs there looks along; `None` while nobody does.
    held: Option<Held>,
    /// Where they stand, in Earth-centred metres.
    stands: Option<DVec3>,
    /// How long ago they turned to let others go, in seconds.
    turned_s: f64,
    /// How many cars have gone through under them and were not told of yet.
    through: u32,
}

/// What a car is told that comes to such a junction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Told {
    Waits,
    Goes,
}

/// How far from the street that whoever directs looks along a car may come and still come from
/// before or behind them, in radians, where no other street is nearer to it.
const ALONG_RAD: f64 = 0.7;
/// Arms of a junction that are less than this apart are one street, in radians.
const ONE_STREET_RAD: f64 = 0.2;

/// How far two streets are from running the same way or against each other, in radians. Both are
/// compass directions in radians.
fn apart_rad(one_rad: f64, other_rad: f64) -> f64 {
    let apart_rad = wrap_angle(one_rad - other_rad).abs();
    apart_rad.min(std::f64::consts::PI - apart_rad)
}

/// The street that is held where somebody directs: its compass direction, and how far from it a
/// car may come and still be on it, both in radians.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Held {
    street_rad: f64,
    within_rad: f64,
}

impl Held {
    /// The one of these streets that somebody who looks a way looks along, one way or the other.
    /// All are compass directions in radians. Some meet at a narrow angle.
    fn of(streets: &[f64], looks_rad: f64) -> Self {
        let nearest = streets.iter().copied().min_by(|one, other| {
            let (one, other) = (apart_rad(*one, looks_rad), apart_rad(*other, looks_rad));
            one.total_cmp(&other)
        });
        // Where cars come by one street alone, whoever looks across it holds nobody.
        let is_one = |street_rad: f64| {
            let apart = streets.iter().map(|other| apart_rad(*other, street_rad));
            apart.fold(0.0, f64::max) <= ONE_STREET_RAD
        };
        let across =
            |street_rad: &f64| apart_rad(*street_rad, looks_rad) > FRAC_PI_4 && is_one(*street_rad);
        let street_rad = nearest.filter(|it| !across(it)).unwrap_or(looks_rad);
        let others = streets.iter().map(|other| apart_rad(*other, street_rad));
        let others = others.filter(|apart_rad| *apart_rad > ONE_STREET_RAD);
        Self {
            street_rad,
            within_rad: others.fold(2.0 * ALONG_RAD, f64::min) * 0.5,
        }
    }

    /// Whether a car that goes this way is on it, and not on one from the side.
    fn is_along(&self, goes_rad: f64) -> bool {
        apart_rad(goes_rad, self.street_rad) < self.within_rad
    }
}

impl Directed {
    /// What a car is told that goes this way, as a compass direction in radians; `None` while
    /// nobody directs it.
    pub(super) fn tells(&self, goes_rad: f64) -> Option<Told> {
        let waits = self.held?.is_along(goes_rad) || self.turned_s < EMPTIES_FOR_S;
        Some(if waits { Told::Waits } else { Told::Goes })
    }
}

impl Lane {
    /// The share of its places that cars fill, where the traffic is directed at these places and
    /// elsewhere `share` of them are filled.
    pub(super) fn share_near(&self, directed_at: &[DVec3], share: f64) -> f64 {
        let near = |at: &DVec3| self.end.distance(*at).min(self.start.distance(*at));
        if directed_at.iter().any(|at| near(at) < BUSY_WITHIN_M) {
            share.max(BUSY_SHARE)
        } else {
            share
        }
    }
}

impl Traffic {
    /// The junction nearest to a place, at most so many metres off, in Earth-centred metres:
    /// its number and its middle.
    pub(in crate::play::server) fn junction_near(
        &self,
        at: DVec3,
        within_m: f64,
    ) -> Option<(u64, Geodetic)> {
        // Roads are kept at height 0, however high the ground is.
        let level = |at: DVec3| Geodetic {
            height_m: 0.0,
            ..Geodetic::from_ecef(at)
        };
        let at = level(at).to_ecef();
        let stops = self.lanes.values().flatten().filter_map(|lane| lane.stop);
        stops
            .map(|stop: Stop| (level(stop.middle()).to_ecef().distance(at), stop))
            .filter(|(away_m, _)| *away_m <= within_m)
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, stop)| (stop.junction, Geodetic::from_ecef(stop.middle())))
    }

    /// The middles of the junctions where the traffic is directed or is to be, in Earth-centred
    /// metres. There are none where there is no traffic at all.
    pub(super) fn directed_at(&self) -> Vec<DVec3> {
        if self.rules.density <= 0.0 || self.directed.is_empty() {
            return Vec::new();
        }
        let stops = self.lanes.values().flatten().filter_map(|lane| lane.stop);
        let stops: Vec<Stop> = stops.collect();
        let middle = |it: &Directed| stops.iter().find(|stop| stop.junction == it.junction);
        let middles = self.directed.iter().filter_map(middle);
        middles.map(Stop::middle).collect()
    }

    /// Whether whoever directs the traffic stands there, in Earth-centred metres.
    pub(super) fn is_director(&self, at: DVec3) -> bool {
        let mut stand = self.directed.iter().filter_map(|it| it.stands);
        stand.any(|stands| stands.distance(at) < STANDS_WITHIN_M)
    }

    /// The first of these lanes that leads to a junction where the traffic is directed.
    pub(super) fn to_directed(
        &self,
        mut lanes: impl Iterator<Item = (TileId, usize)>,
    ) -> Option<(TileId, usize)> {
        if self.directed.is_empty() {
            return None;
        }
        lanes.find(|(tile, number)| {
            let lane = self.lanes.get(tile).and_then(|list| list.get(*number));
            let stop = lane.and_then(|lane| lane.stop);
            stop.is_some_and(|stop| self.directed.iter().any(|it| it.junction == stop.junction))
        })
    }

    /// The compass directions in which cars come to a junction, in radians.
    fn streets_to(&self, junction: u64) -> impl Iterator<Item = f64> {
        let lanes = self.lanes.values().flatten();
        let lanes = lanes.filter(move |lane| lane.stop.is_some_and(|it| it.junction == junction));
        lanes.filter_map(|lane| {
            let (from, to) = match lane.line.as_slice() {
                [.., from, to] if lane.forward => (from, to),
                [to, from, ..] if !lane.forward => (from, to),
                _ => return None,
            };
            Some((to.0 - from.0).atan2(to.1 - from.1))
        })
    }

    /// Has the traffic be directed at these junctions and no others, each with the compass
    /// direction that whoever stands there looks in radians and where they stand in
    /// Earth-centred metres, if anybody does. `dt` is how long
    /// it is since the last time, in seconds. Returns where somebody has just begun to hold a
    /// street, in the same metres: they whistle for those on it to stop.
    pub(in crate::play::server) fn direct_at(
        &mut self,
        asked: &[(u64, Option<(f64, DVec3)>)],
        dt: f64,
    ) -> Vec<DVec3> {
        let mut whistles = Vec::new();
        let before = std::mem::take(&mut self.directed);
        for (junction, director) in asked.iter().take(MOST_DIRECTED).copied() {
            // Streets seldom run where somebody happens to look.
            let held = director.map(|(looks_rad, _)| {
                let streets: Vec<f64> = self.streets_to(junction).collect();
                Held::of(&streets, looks_rad)
            });
            let was = before.iter().find(|it| it.junction == junction);
            let keeps = was.is_some_and(|was| match (was.held, held) {
                (Some(was), Some(now)) => now.is_along(was.street_rad),
                (None, None) => true,
                _ => false,
            });
            whistles.extend(director.filter(|_| !keeps).map(|(_, stands)| stands));
            self.directed.push(Directed {
                junction,
                held,
                stands: director.map(|(_, stands)| stands),
                turned_s: was.filter(|_| keeps).map_or(0.0, |it| it.turned_s + dt),
                through: was.map_or(0, |it| it.through),
            });
        }
        let mut dark = self.directed.iter().map(|it| it.junction);
        self.dark.directed = std::array::from_fn(|_| dark.next());
        whistles
    }

    /// Notes that a car has gone through a junction.
    pub(super) fn note_through(&mut self, junction: Option<u64>) {
        let directed = self.directed.iter_mut();
        for it in directed.filter(|it| it.held.is_some() && Some(it.junction) == junction) {
            it.through += 1;
        }
    }

    /// How many cars have gone through each junction since this was last asked, under somebody
    /// who directed them.
    pub(in crate::play::server) fn take_through(&mut self) -> Vec<(u64, u32)> {
        let directed = self.directed.iter_mut().filter(|it| it.through > 0);
        directed
            .map(|it| (it.junction, std::mem::take(&mut it.through)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    #[test]
    fn whoever_looks_between_two_streets_holds_one_of_them() {
        // Cars come from all four sides, and the streets run from corner to corner.
        let streets = [0.77, 0.77 + FRAC_PI_2, 0.77 + PI, 0.77 - FRAC_PI_2];
        for looks_rad in [0.0, 0.5, FRAC_PI_2, 2.0, PI, -1.0] {
            let held = Held::of(&streets, looks_rad);
            let waits = streets.iter().filter(|it| held.is_along(**it)).count();
            assert_eq!(waits, 2, "{looks_rad}");
        }
        // Two that meet at a narrow angle are still told apart.
        let streets = [2.36, 2.36 - PI, 2.75, 2.75 - PI];
        for (looks_rad, waits, goes) in [(2.36, 2.36, 2.75), (2.91, 2.75, 2.36), (0.0, 2.75, 2.36)]
        {
            let held = Held::of(&streets, looks_rad);
            assert!(
                held.is_along(waits) && held.is_along(waits - PI),
                "{looks_rad}"
            );
            assert!(
                !held.is_along(goes) && !held.is_along(goes - PI),
                "{looks_rad}"
            );
        }
        assert!(Held::of(&[], 1.0).is_along(1.0));
        // Cars that come by one street alone wait or go as well.
        let street = [2.34, 2.34 - PI];
        let waits = |looks_rad| street.map(|it| Held::of(&street, looks_rad).is_along(it));
        assert_eq!(waits(FRAC_PI_2), [true; 2]);
        assert_eq!(waits(0.0), [false; 2]);
    }

    #[test]
    fn those_before_and_behind_wait_and_those_from_the_sides_go() {
        let directed = Directed {
            junction: 1,
            held: Some(Held::of(&[0.0, FRAC_PI_2], 0.2)),
            stands: None,
            turned_s: 5.0,
            through: 0,
        };
        assert_eq!(directed.tells(0.0), Some(Told::Waits));
        assert_eq!(directed.tells(PI), Some(Told::Waits));
        assert_eq!(directed.tells(FRAC_PI_2), Some(Told::Goes));
        let just_turned = Directed {
            turned_s: 0.5,
            ..directed
        };
        assert_eq!(just_turned.tells(FRAC_PI_2), Some(Told::Waits));
        let nobody = Directed {
            held: None,
            ..directed
        };
        assert_eq!(nobody.tells(0.0), None);
    }
}
