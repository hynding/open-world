//! How high the ways of a tile are that lie above the ground: bridges, the slabs that lead onto
//! them, and flights of steps.
//!
//! This is asked for everybody who walks and drives, in every step of a session, and nearly
//! always the answer is that there is none. So where they are is worked out once for a tile, each
//! in a box, and a place outside all boxes costs next to nothing.

use crate::bridge::{APPROACH_M, Lies, TAIL_DOWN_M, TAIL_M, approaches, bridge_ends, lies};
use crate::deck_half_width_m;
use crate::steps::{CHEEK_M, step_height_on};
use crate::tile::{BuiltTile, GeoPoint};
use ow_math::length_2d;

/// How far from the line of its road the widest deck goes, in metres.
const WIDEST_HALF_M: f64 = 20.0;
/// The earth's mean radius in metres, to measure a few metres by.
const EARTH_RADIUS_M: f64 = 6_371_009.0;
/// Less than there are metres in a degree of latitude anywhere.
const LEAST_METRES_A_DEGREE: f64 = 110_000.0;
/// Room for what the ways of measuring differ by, in metres.
const ROOM_M: f64 = 1.0;
/// How much more of a slab is kept than is asked about, as a share, for the same reason.
const SPARE: f64 = 1.01;

/// A part of the map that looks north, in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Box2 {
    least: GeoPoint,
    most: GeoPoint,
}

impl Box2 {
    /// What lies within so many metres of some points.
    fn round(points: impl Iterator<Item = GeoPoint> + Clone, within_m: f64) -> Option<Self> {
        let first = points.clone().next()?;
        let mut all = Self {
            least: first,
            most: first,
        };
        for point in points {
            all = all.with(&Self {
                least: point,
                most: point,
            });
        }
        let north_deg = (within_m + ROOM_M) / LEAST_METRES_A_DEGREE;
        let farthest_deg = all
            .least
            .latitude_deg
            .abs()
            .max(all.most.latitude_deg.abs());
        let narrow = (farthest_deg + north_deg).to_radians().cos().max(0.01);
        let east_deg = north_deg / narrow;
        all.least.latitude_deg -= north_deg;
        all.most.latitude_deg += north_deg;
        all.least.longitude_deg -= east_deg;
        all.most.longitude_deg += east_deg;
        Some(all)
    }

    /// Both.
    fn with(self, other: &Self) -> Self {
        let (a, b) = (self, other);
        Self {
            least: GeoPoint::new(
                a.least.longitude_deg.min(b.least.longitude_deg),
                a.least.latitude_deg.min(b.least.latitude_deg),
            ),
            most: GeoPoint::new(
                a.most.longitude_deg.max(b.most.longitude_deg),
                a.most.latitude_deg.max(b.most.latitude_deg),
            ),
        }
    }

    fn has(&self, at: GeoPoint) -> bool {
        at.latitude_deg >= self.least.latitude_deg
            && at.latitude_deg <= self.most.latitude_deg
            && at.longitude_deg >= self.least.longitude_deg
            && at.longitude_deg <= self.most.longitude_deg
    }
}

/// What a way is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Way {
    /// A straight piece of the deck of a bridge.
    Deck,
    /// A slab that leads onto a bridge, from the end of that on.
    Slab,
    /// The road of this number, which is a flight of steps.
    Steps(usize),
}

/// One of them, in the box that it is in.
#[derive(Debug, Clone, PartialEq)]
struct Raised {
    within: Box2,
    way: Way,
    /// How far from its line it goes on each side, in metres, and its line. Steps have none.
    half_m: f64,
    line: Vec<Lies>,
}

/// The ways of a tile that lie above the ground.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RaisedWays {
    /// The box that all are in.
    within: Option<Box2>,
    ways: Vec<Raised>,
}

/// What a straight piece of deck or slab has to say about a place.
struct Asked {
    at: GeoPoint,
    /// How many metres east a radian of longitude is there.
    narrow: f64,
    below_m: f64,
    highest: Option<f64>,
}

impl Asked {
    /// Metres to the east and north of the place.
    fn metres(&self, point: GeoPoint) -> (f64, f64) {
        let north = (point.latitude_deg - self.at.latitude_deg).to_radians() * EARTH_RADIUS_M;
        let east = (point.longitude_deg - self.at.longitude_deg).to_radians()
            * EARTH_RADIUS_M
            * self.narrow;
        (east, north)
    }

    /// Takes a straight piece of deck, and says how long it is. Of a slab, it is so many metres
    /// from the end of the bridge that the piece begins.
    fn take(&mut self, half_m: f64, a: Lies, b: Lies, slab_m: Option<f64>) -> f64 {
        let (from, to) = (self.metres(a.0), self.metres(b.0));
        let along = (to.0 - from.0, to.1 - from.1);
        let length_m = length_2d(along.0, along.1);
        if length_m < 1e-3 {
            return 0.0;
        }
        let share = -(from.0 * along.0 + from.1 * along.1) / (length_m * length_m);
        let gone_m = slab_m.map_or(0.0, |slab_m| slab_m + share * length_m);
        if gone_m > APPROACH_M + TAIL_M {
            // Beyond the far end of a slab.
            return length_m;
        }
        let share = share.clamp(0.0, 1.0);
        let away_m = length_2d(from.0 + along.0 * share, from.1 + along.1 * share);
        let down_m = ((gone_m - APPROACH_M) / TAIL_M).max(0.0) * TAIL_DOWN_M;
        let height_m = f64::from(a.1) + f64::from(b.1 - a.1) * share - down_m;
        if away_m <= half_m
            && height_m <= self.below_m
            && self.highest.is_none_or(|other_m| height_m > other_m)
        {
            self.highest = Some(height_m);
        }
        length_m
    }

    /// Takes a slab that begins at the end of a bridge.
    fn take_slab(&mut self, half_m: f64, line: &[Lies]) {
        let Some((end, _)) = line.first() else { return };
        let (east, north) = self.metres(*end);
        if length_2d(east, north) >= APPROACH_M + TAIL_M + WIDEST_HALF_M {
            return;
        }
        let mut gone_m = 0.0;
        for pair in line.windows(2) {
            if gone_m >= APPROACH_M + TAIL_M {
                break;
            }
            if let [a, b] = pair {
                gone_m += self.take(half_m, *a, *b, Some(gone_m));
            }
        }
    }
}

impl RaisedWays {
    /// Those of a tile.
    pub fn of(tile: &BuiltTile) -> Self {
        let mut ways: Vec<Raised> = Vec::new();
        let mut add = |way: Way, half_m: f64, line: Vec<Lies>| {
            if let Some(within) = Box2::round(line.iter().map(|lies| lies.0), half_m) {
                ways.push(Raised {
                    within,
                    way,
                    half_m,
                    line,
                });
            }
        };
        let ends: Vec<Lies> = bridge_ends(&tile.roads).collect();
        for (number, road) in tile.roads.iter().enumerate() {
            if road.steps {
                let line = (0..road.points.len()).filter_map(|index| lies(road, index));
                let half_m = f64::from(road.width_m) * 0.5 + CHEEK_M.0;
                add(Way::Steps(number), half_m, line.collect());
            }
            if ends.is_empty() {
                continue;
            }
            let half_m = deck_half_width_m(road);
            for (first, last) in &road.bridges {
                let points = road.points.get(usize::from(*first)..=usize::from(*last));
                for pair in points.unwrap_or_default().windows(2) {
                    let line = pair.iter().map(|point| (point.point, point.height_m));
                    add(Way::Deck, half_m, line.collect());
                }
            }
            for (index, runs_on) in approaches(road, &ends) {
                let last = road.points.len();
                let onward: Vec<usize> = if runs_on {
                    (index..last).collect()
                } else {
                    (0..=index).rev().collect()
                };
                let mut line: Vec<Lies> = Vec::new();
                let mut gone_m = 0.0;
                for next in onward {
                    if gone_m >= (APPROACH_M + TAIL_M) * SPARE {
                        break;
                    }
                    let Some(to) = lies(road, next) else { break };
                    if let Some(from) = line.last() {
                        gone_m += metres_between(from.0, to.0);
                    }
                    line.push(to);
                }
                add(Way::Slab, half_m, line);
            }
        }
        let mut boxes = ways.iter().map(|raised| raised.within);
        let first = boxes.next();
        let within = first.map(|first| boxes.fold(first, |all, one| all.with(&one)));
        Self { within, ways }
    }

    /// The height of the highest of them over a place of `tile`, which they are of, in metres
    /// above the ellipsoid, that is no higher than `below_m`. `None` where none is.
    pub fn height_m(&self, tile: &BuiltTile, at: GeoPoint, below_m: f64) -> Option<f64> {
        if !self.within.is_some_and(|within| within.has(at)) {
            return None;
        }
        let mut asked: Option<Asked> = None;
        for raised in self.ways.iter().filter(|raised| raised.within.has(at)) {
            let asked = asked.get_or_insert_with(|| Asked {
                at,
                narrow: at.latitude_deg.to_radians().cos(),
                below_m,
                highest: None,
            });
            match raised.way {
                Way::Deck => {
                    if let [a, b] = raised.line.as_slice() {
                        let _ = asked.take(raised.half_m, *a, *b, None);
                    }
                }
                Way::Slab => asked.take_slab(raised.half_m, &raised.line),
                Way::Steps(number) => {
                    let road = tile.roads.get(number);
                    let step_m = road.and_then(|road| step_height_on(road, at, below_m));
                    asked.highest = match (asked.highest, step_m) {
                        (Some(a), Some(b)) => Some(a.max(b)),
                        (a, b) => a.or(b),
                    };
                }
            }
        }
        asked?.highest
    }
}

/// How far apart two places are, in metres.
fn metres_between(a: GeoPoint, b: GeoPoint) -> f64 {
    let north = (b.latitude_deg - a.latitude_deg).to_radians() * EARTH_RADIUS_M;
    let east = (b.longitude_deg - a.longitude_deg).to_radians()
        * EARTH_RADIUS_M
        * a.latitude_deg.to_radians().cos();
    length_2d(east, north)
}
