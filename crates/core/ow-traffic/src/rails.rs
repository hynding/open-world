//! Tracks and the trams on them.
//!
//! Tracks come in pieces, a tile's at a time, and join where their ends
//! meet or where one ends on another. A [`Consist`] is a tram as long as it
//! is: it knows the pieces its length lies over, so that every part of it
//! follows the track, and it can be driven off again the way it came.

use ow_math::DVec3;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod routes;

pub use routes::{PointsAhead, Route};

/// How near two ends of track are to be one, in metres.
const JOIN_M: f64 = 0.6;
/// The side of the cubes that ends are found in, in metres.
const CUBE_M: f64 = 2.0;
/// How far a stop may be from the track it is on, in metres.
const ON_TRACK_M: f64 = 1.5;
/// How much a tram may turn from one piece to the next, as the cosine of
/// the angle.
const TURN_COS: f64 = 0.8;
/// Points of a line nearer each other than this are one, in metres.
const SAME_POINT_M: f64 = 0.01;

/// The cube of space a place is in.
fn cube(at: DVec3) -> [i64; 3] {
    [at.x, at.y, at.z].map(|metres| (metres / CUBE_M).floor() as i64)
}

/// A stretch of track as the map has it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TrackLine {
    /// Its points in order, in Earth-centred metres.
    pub points: Vec<DVec3>,
    /// Whether trams run along it the way its points do. Others only join
    /// one track to another.
    pub one_way: bool,
    /// Whether it is a main line, which trains run along either way. The
    /// others, unless they are one way, are sidings and yards.
    pub main: bool,
}

/// The name of a piece of track: whose it is and its number among theirs.
pub type PieceId<K> = (K, usize);

/// A piece of track between two places where it may join others.
#[derive(Debug, Clone, PartialEq)]
struct Piece {
    points: Vec<DVec3>,
    /// How far along it each point is, in metres.
    alongs: Vec<f64>,
    one_way: bool,
    main: bool,
    /// How far along it trams stop, in metres, in order.
    stops: Vec<f64>,
}

/// A piece of track and which way it is gone along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Leg<K> {
    /// The piece.
    pub piece: PieceId<K>,
    /// Whether it is gone along the way its points run.
    pub forward: bool,
}

/// Where a leg starts and which way it goes there.
type Start<K> = (DVec3, DVec3, Leg<K>);

/// All the track there is, by who brought it.
#[derive(Debug, Clone, PartialEq)]
pub struct Rails<K> {
    pieces: BTreeMap<PieceId<K>, Piece>,
    /// The legs that lead on from the end of each, the straightest first.
    onward: BTreeMap<Leg<K>, Vec<Leg<K>>>,
    /// The legs of main lines that another main line lies beside on the
    /// right: a train that keeps right takes that one.
    left_hand: BTreeSet<Leg<K>>,
    /// The pieces that each crosses without a way from one to the other.
    across: BTreeMap<PieceId<K>, Vec<PieceId<K>>>,
    /// How far from its start a leg is clear of those that begin with it, in
    /// metres.
    clear: BTreeMap<Leg<K>, f64>,
}

impl<K> Default for Rails<K> {
    fn default() -> Self {
        Self {
            pieces: BTreeMap::new(),
            onward: BTreeMap::new(),
            left_hand: BTreeSet::new(),
            across: BTreeMap::new(),
            clear: BTreeMap::new(),
        }
    }
}

impl Piece {
    fn new(points: Vec<DVec3>, (one_way, main): (bool, bool)) -> Option<Self> {
        let mut kept: Vec<DVec3> = Vec::with_capacity(points.len());
        let mut alongs = Vec::with_capacity(points.len());
        let mut gone_m = 0.0;
        for at in points {
            if let Some(last) = kept.last() {
                let step_m = last.distance(at);
                if step_m < SAME_POINT_M {
                    continue;
                }
                gone_m += step_m;
            }
            kept.push(at);
            alongs.push(gone_m);
        }
        (kept.len() >= 2).then_some(Self {
            points: kept,
            alongs,
            one_way,
            main,
            stops: Vec::new(),
        })
    }

    fn length_m(&self) -> f64 {
        self.alongs.last().copied().unwrap_or(0.0)
    }

    /// The place so far along it and the way it runs there.
    fn at(&self, along_m: f64) -> (DVec3, DVec3) {
        let next = self
            .alongs
            .partition_point(|along| *along <= along_m)
            .clamp(1, self.points.len().max(2) - 1);
        let ends = (
            self.points.get(next - 1).zip(self.alongs.get(next - 1)),
            self.points.get(next).zip(self.alongs.get(next)),
        );
        let (Some((a, from_m)), Some((b, to_m))) = ends else {
            return (DVec3::ZERO, DVec3::X);
        };
        let share = ((along_m - from_m) / (to_m - from_m)).clamp(0.0, 1.0);
        (*a + (*b - *a) * share, (*b - *a).normalize_or(DVec3::X))
    }

    /// How far along it the nearest place to `at` is, and how far off that
    /// is, in metres.
    fn nearest(&self, at: DVec3) -> (f64, f64) {
        let mut best = (0.0, f64::MAX);
        for (pair, along) in self.points.windows(2).zip(self.alongs.windows(2)) {
            let ([a, b], [from_m, to_m]) = (pair, along) else {
                continue;
            };
            let way = *b - *a;
            let share = ((at - *a).dot(way) / way.dot(way)).clamp(0.0, 1.0);
            let off_m = (*a + way * share).distance(at);
            if off_m < best.1 {
                best = (from_m + (to_m - from_m) * share, off_m);
            }
        }
        best
    }
}

impl<K: Copy + Ord> Rails<K> {
    /// Lays the track that `by` brings, with the places where trams stop on
    /// it. A line on which another of them ends is cut there.
    pub fn lay(&mut self, by: K, lines: &[TrackLine], stops: &[DVec3]) {
        self.pieces.retain(|(whose, _), _| *whose != by);
        let ends: Vec<DVec3> = lines
            .iter()
            .flat_map(|line| [line.points.first(), line.points.last()])
            .flatten()
            .copied()
            .collect();
        let mut pieces: Vec<Piece> = Vec::new();
        for line in lines {
            let last = line.points.len().saturating_sub(1);
            let mut part: Vec<DVec3> = Vec::new();
            for (index, at) in line.points.iter().enumerate() {
                part.push(*at);
                let cut =
                    index > 0 && index < last && ends.iter().any(|end| end.distance(*at) < JOIN_M);
                if cut || index == last {
                    pieces.extend(Piece::new(
                        std::mem::take(&mut part),
                        (line.one_way, line.main),
                    ));
                    part.push(*at);
                }
            }
        }
        // Trams stop where they run, not on the tracks that join two others.
        let some_run = pieces.iter().any(|piece| piece.one_way);
        for stop in stops {
            let nearest = pieces
                .iter_mut()
                .filter(|piece| piece.one_way || !some_run)
                .map(|piece| (piece.nearest(*stop), piece))
                .min_by(|a, b| a.0.1.total_cmp(&b.0.1));
            if let Some(((along_m, off_m), piece)) = nearest
                && off_m < ON_TRACK_M
            {
                piece.stops.push(along_m);
                piece.stops.sort_by(f64::total_cmp);
            }
        }
        let numbered = pieces.into_iter().enumerate();
        self.pieces
            .extend(numbered.map(|(number, piece)| ((by, number), piece)));
        self.join();
    }

    /// Takes away the track that `by` brought.
    pub fn lift(&mut self, by: K) {
        self.pieces.retain(|(whose, _), _| *whose != by);
        self.join();
    }

    /// Whether there is no track.
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    /// Whether a piece is there.
    pub fn has(&self, piece: PieceId<K>) -> bool {
        self.pieces.contains_key(&piece)
    }

    /// How long a piece is, in metres; 0 for one that is not there.
    pub fn length_m(&self, piece: PieceId<K>) -> f64 {
        self.pieces.get(&piece).map_or(0.0, Piece::length_m)
    }

    /// Whether trams run a leg the way it is gone along.
    pub fn runs(&self, leg: Leg<K>) -> bool {
        self.pieces
            .get(&leg.piece)
            .is_some_and(|piece| piece.one_way && leg.forward)
    }

    /// The place so far from the start of a leg, and the way it goes there
    /// as a unit vector.
    pub fn at(&self, leg: Leg<K>, gone_m: f64) -> Option<(DVec3, DVec3)> {
        let piece = self.pieces.get(&leg.piece)?;
        if leg.forward {
            return Some(piece.at(gone_m));
        }
        let (at, way) = piece.at(piece.length_m() - gone_m);
        Some((at, -way))
    }

    /// How far from the start of a leg the stops on it are, in metres, in
    /// the order they come.
    pub fn stops(&self, leg: Leg<K>) -> Vec<f64> {
        let Some(piece) = self.pieces.get(&leg.piece) else {
            return Vec::new();
        };
        if leg.forward {
            return piece.stops.clone();
        }
        let length_m = piece.length_m();
        piece.stops.iter().rev().map(|at| length_m - at).collect()
    }

    /// Works out which legs lead on from which.
    fn join(&mut self) {
        let legs = || {
            self.pieces.keys().flat_map(|piece| {
                [true, false].map(|forward| Leg {
                    piece: *piece,
                    forward,
                })
            })
        };
        // The legs that start in each cube of space, so that not every end
        // is held against every other.
        let mut starts: BTreeMap<[i64; 3], Vec<Start<K>>> = BTreeMap::new();
        for leg in legs() {
            if let Some((start, way)) = self.at(leg, 0.0) {
                starts
                    .entry(cube(start))
                    .or_default()
                    .push((start, way, leg));
            }
        }
        let onward = legs()
            .filter_map(|leg| {
                let (end, way) = self.at(leg, self.length_m(leg.piece))?;
                let [x, y, z] = cube(end);
                let mut found: Vec<(f64, Leg<K>)> = Vec::new();
                for near in 0..27 {
                    let near = [x + near % 3 - 1, y + near / 3 % 3 - 1, z + near / 9 - 1];
                    for (start, on, next) in starts.get(&near).into_iter().flatten() {
                        if next.piece != leg.piece
                            && start.distance(end) < JOIN_M
                            && on.dot(way) > TURN_COS
                        {
                            found.push((on.dot(way), *next));
                        }
                    }
                }
                found.sort_by(|a, b| b.0.total_cmp(&a.0));
                Some((leg, found.into_iter().map(|(_, leg)| leg).collect()))
            })
            .collect();
        self.onward = onward;
    }

    /// The legs that lead on from the end of one, the straightest first.
    pub fn onward(&self, leg: Leg<K>) -> &[Leg<K>] {
        self.onward.get(&leg).map_or(&[], Vec::as_slice)
    }

    /// The leg a tram goes on to from the end of one: along the track it is
    /// on, and never against the way that one runs, except for a tram that
    /// is already going against it. That one takes the first track that
    /// leads across to another.
    pub fn next(&self, leg: Leg<K>) -> Option<Leg<K>> {
        let onward = self.onward(leg);
        let joins = |next: &Leg<K>| {
            self.pieces
                .get(&next.piece)
                .is_some_and(|piece| !piece.one_way)
        };
        let runs = onward.iter().find(|next| self.runs(**next));
        let across = onward.iter().find(|next| joins(next));
        let is_against = !self.runs(leg) && !joins(&leg);
        if is_against {
            return across.or(runs).or(onward.first()).copied();
        }
        runs.or(across).copied()
    }

    /// The legs that trams run along and nothing leads on to.
    pub fn entries(&self) -> Vec<Leg<K>> {
        self.pieces
            .iter()
            .filter(|(_, piece)| piece.one_way)
            .map(|(id, _)| Leg {
                piece: *id,
                forward: true,
            })
            .filter(|leg| {
                let back = Leg {
                    forward: false,
                    ..*leg
                };
                // Whatever leads away behind it, gone along the other way,
                // leads on to it.
                !self.onward(back).iter().any(|from| {
                    let on = Leg {
                        forward: !from.forward,
                        ..*from
                    };
                    self.runs(on)
                })
            })
            .collect()
    }
}

/// A tram on the track, however many pieces of it that is.
#[derive(Debug, Clone, PartialEq)]
pub struct Consist<K> {
    /// The legs it lies over, the one its tail is on first.
    legs: VecDeque<Leg<K>>,
    /// How far its nose is from the start of the last of them, in metres.
    nose_m: f64,
    /// How long it is, in metres.
    length_m: f64,
    /// The legs it is to go to from the last of those, in order.
    way: VecDeque<Leg<K>>,
    /// Whether it goes no farther than that.
    keeps_to_way: bool,
}

impl<K: Copy + Ord> Consist<K> {
    /// A tram with its nose `nose_m` metres along a leg. Its tail may reach
    /// back beyond the start of it: it is not on the track yet.
    pub fn new(leg: Leg<K>, nose_m: f64, length_m: f64) -> Self {
        Self {
            legs: VecDeque::from([leg]),
            nose_m,
            length_m,
            way: VecDeque::new(),
            keeps_to_way: false,
        }
    }

    /// Has it go by these legs from the one its nose is on. It goes no
    /// farther than the last of them if it `keeps_to` them, and otherwise
    /// wherever the track leads from there.
    pub fn go_by(&mut self, legs: impl IntoIterator<Item = Leg<K>>, keeps_to: bool) {
        self.way = legs.into_iter().collect();
        self.keeps_to_way = keeps_to;
    }

    /// The legs it is to go to from the one its nose is on.
    pub fn way(&self) -> impl Iterator<Item = Leg<K>> + '_ {
        self.way.iter().copied()
    }

    /// The legs it lies over, the one its nose is on last, the way it goes.
    pub fn lies_on(&self) -> impl Iterator<Item = Leg<K>> + '_ {
        self.legs.iter().copied()
    }

    /// The leg after `leg`, which is `index` legs on from its nose.
    fn after(&self, rails: &Rails<K>, leg: Leg<K>, index: usize) -> Option<Leg<K>> {
        match self.way.get(index) {
            Some(next) => rails.onward(leg).contains(next).then_some(*next),
            None if self.keeps_to_way => None,
            None => rails.next(leg),
        }
    }

    /// The leg its nose is on and how far along that it is, in metres.
    pub fn nose(&self) -> Option<(Leg<K>, f64)> {
        self.legs.back().map(|leg| (*leg, self.nose_m))
    }

    /// Forgets the pieces under it that are gone. Returns whether the one
    /// its nose is on is still there: if not, it has nowhere to be.
    pub fn stays_on(&mut self, rails: &Rails<K>) -> bool {
        while self.legs.iter().any(|leg| !rails.has(leg.piece)) {
            self.legs.pop_front();
        }
        !self.legs.is_empty()
    }

    /// The stretch of each piece that it lies over, in metres along the way
    /// the piece's points run.
    pub fn over(&self, rails: &Rails<K>) -> Vec<(PieceId<K>, f64, f64)> {
        let mut found = Vec::new();
        let mut end_m = self.nose_m;
        let mut left_m = self.length_m;
        for leg in self.legs.iter().rev() {
            let start_m = (end_m - left_m).max(0.0);
            let length_m = rails.length_m(leg.piece);
            found.push(if leg.forward {
                (leg.piece, start_m, end_m)
            } else {
                (leg.piece, length_m - end_m, length_m - start_m)
            });
            left_m -= end_m - start_m;
            if left_m <= 0.0 {
                break;
            }
            if let Some(before) = self.leg_before(leg) {
                end_m = rails.length_m(before.piece);
            }
        }
        found
    }

    fn leg_before(&self, leg: &Leg<K>) -> Option<&Leg<K>> {
        let at = self.legs.iter().position(|other| other == leg)?;
        self.legs.get(at.checked_sub(1)?)
    }

    /// How far ahead of its nose another tram is on the way it goes, in
    /// metres, if that is within `for_m` metres.
    pub fn gap_to(&self, rails: &Rails<K>, other: &Self, for_m: f64) -> Option<f64> {
        let over = other.over(rails);
        let (legs, _) = self.ahead(rails, for_m);
        legs.into_iter()
            .flat_map(|(leg, start_m)| {
                let length_m = rails.length_m(leg.piece);
                over.iter()
                    .filter(move |(piece, ..)| *piece == leg.piece)
                    .map(move |(_, from_m, to_m)| {
                        start_m
                            + if leg.forward {
                                *from_m
                            } else {
                                length_m - to_m
                            }
                    })
            })
            .filter(|gap_m| (0.0..for_m).contains(gap_m))
            .fold(None, |least: Option<f64>, gap_m| {
                Some(least.map_or(gap_m, |least| least.min(gap_m)))
            })
    }

    /// The place so far behind its nose, and the way it is going there.
    /// Behind the end of the track that is straight on from it.
    pub fn at(&self, rails: &Rails<K>, behind_m: f64) -> Option<(DVec3, DVec3)> {
        let mut at_m = self.nose_m - behind_m;
        let mut legs = self.legs.iter().rev();
        let mut leg = *legs.next()?;
        for before in legs {
            if at_m >= 0.0 {
                break;
            }
            leg = *before;
            at_m += rails.length_m(leg.piece);
        }
        let (at, way) = rails.at(leg, at_m.max(0.0))?;
        Some((at + way * at_m.min(0.0), way))
    }

    /// Moves it on. Returns whether it came to the end of the track.
    pub fn advance(&mut self, rails: &Rails<K>, moved_m: f64) -> bool {
        self.nose_m += moved_m.max(0.0);
        let mut at_end = false;
        while let Some(leg) = self.legs.back().copied() {
            let length_m = rails.length_m(leg.piece);
            if self.nose_m <= length_m {
                break;
            }
            let Some(next) = self.after(rails, leg, 0) else {
                self.nose_m = length_m;
                at_end = true;
                break;
            };
            self.way.pop_front();
            self.nose_m -= length_m;
            self.legs.push_back(next);
        }
        // The legs its tail has left are forgotten.
        while self.legs.len() > 1 {
            let after_first_m: f64 = self
                .legs
                .iter()
                .skip(1)
                .rev()
                .skip(1)
                .map(|leg| rails.length_m(leg.piece))
                .sum::<f64>()
                + self.nose_m;
            if after_first_m < self.length_m {
                break;
            }
            self.legs.pop_front();
        }
        at_end
    }

    /// Takes so many metres off its front, as if its first car were no longer
    /// there.
    pub fn shorten(&mut self, rails: &Rails<K>, by_m: f64) {
        self.length_m = (self.length_m - by_m).max(0.0);
        self.nose_m -= by_m;
        while self.nose_m < 0.0 && self.legs.len() > 1 {
            self.legs.pop_back();
            self.nose_m += self
                .legs
                .back()
                .map_or(0.0, |leg| rails.length_m(leg.piece));
            self.way.clear();
        }
        self.nose_m = self.nose_m.max(0.0);
    }

    /// Has it go back the way it came: its tail becomes its nose.
    pub fn turn_back(&mut self, rails: &Rails<K>) {
        let on_track_m: f64 = self
            .legs
            .iter()
            .rev()
            .skip(1)
            .map(|leg| rails.length_m(leg.piece))
            .sum::<f64>()
            + self.nose_m;
        let first_m = self
            .legs
            .front()
            .map_or(0.0, |leg| rails.length_m(leg.piece));
        // How far the tail is from the start of the first leg.
        let tail_m = (on_track_m - self.length_m).max(0.0);
        self.legs = self
            .legs
            .iter()
            .rev()
            .map(|leg| Leg {
                forward: !leg.forward,
                ..*leg
            })
            .collect();
        self.nose_m = first_m - tail_m;
        self.way.clear();
        self.keeps_to_way = false;
    }

    /// The legs before its nose for so many metres, each with how far ahead
    /// of the nose it starts: the first starts behind it. With them, how far
    /// ahead the track ends, if it does.
    pub fn ahead(&self, rails: &Rails<K>, for_m: f64) -> (Vec<(Leg<K>, f64)>, Option<f64>) {
        let Some((mut leg, nose_m)) = self.nose() else {
            return (Vec::new(), Some(0.0));
        };
        let mut found = vec![(leg, -nose_m)];
        let mut start_m = -nose_m;
        loop {
            start_m += rails.length_m(leg.piece);
            if start_m > for_m {
                return (found, None);
            }
            let Some(next) = self.after(rails, leg, found.len() - 1) else {
                return (found, Some(start_m));
            };
            found.push((next, start_m));
            leg = next;
        }
    }

    /// How far ahead of its nose the next stop is, in metres, if one is
    /// within `for_m` metres and farther than `beyond_m`.
    pub fn stop_ahead_m(&self, rails: &Rails<K>, beyond_m: f64, for_m: f64) -> Option<f64> {
        let (legs, _) = self.ahead(rails, for_m);
        legs.into_iter()
            .flat_map(|(leg, start_m)| {
                let stops = rails.stops(leg);
                stops.into_iter().map(move |at_m| start_m + at_m)
            })
            .find(|at_m| (beyond_m..for_m).contains(at_m))
    }

    /// Whether it goes the way trams run where its nose is, or on a track
    /// that joins two others.
    pub fn is_on_its_side(&self, rails: &Rails<K>) -> bool {
        self.legs.back().is_none_or(|leg| {
            rails.runs(*leg)
                || rails
                    .pieces
                    .get(&leg.piece)
                    .is_none_or(|piece| !piece.one_way)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(points: &[(f64, f64)], one_way: bool) -> TrackLine {
        TrackLine {
            points: points
                .iter()
                .map(|(x, y)| DVec3::new(*x, *y, 0.0))
                .collect(),
            one_way,
            main: false,
        }
    }

    /// Two tracks 4 metres apart, west along the northern one and east
    /// along the southern, from a terminus at 0 with a track across near it,
    /// brought in two parts that meet at 500.
    fn rails() -> Rails<u8> {
        let mut rails = Rails::default();
        rails.lay(
            0,
            &[
                line(&[(500.0, 4.0), (100.0, 4.0), (0.0, 4.0)], true),
                line(&[(0.0, 0.0), (120.0, 0.0), (500.0, 0.0)], true),
                line(&[(100.0, 4.0), (120.0, 0.0)], false),
            ],
            &[DVec3::new(50.0, 4.0, 0.0), DVec3::new(300.0, 0.5, 0.0)],
        );
        rails.lay(
            1,
            &[
                line(&[(900.0, 4.0), (500.0, 4.0)], true),
                line(&[(500.0, 0.0), (900.0, 0.0)], true),
            ],
            &[],
        );
        rails
    }

    fn tram(rails: &Rails<u8>) -> Consist<u8> {
        let entry = rails
            .entries()
            .into_iter()
            .find(|leg| leg.piece.0 == 1)
            .unwrap();
        Consist::new(entry, 10.0, 50.0)
    }

    #[test]
    fn trams_come_in_where_nothing_leads_on_to_a_track() {
        let rails = rails();
        let entries = rails.entries();
        let places: Vec<f64> = entries
            .iter()
            .map(|leg| rails.at(*leg, 0.0).unwrap().0.x)
            .collect();
        assert_eq!(places, [0.0, 900.0]);
    }

    #[test]
    fn a_tram_runs_to_the_end_and_goes_back_on_the_other_track() {
        let rails = rails();
        let mut tram = tram(&rails);
        // Its tail is not on the track yet.
        assert!((tram.at(&rails, 50.0).unwrap().0.x - 940.0).abs() < 1e-9);
        assert_eq!(tram.stop_ahead_m(&rails, 0.0, 2000.0), Some(840.0));
        assert!(!tram.advance(&rails, 600.0));
        let (nose, way) = tram.at(&rails, 0.0).unwrap();
        assert!((nose.x - 290.0).abs() < 1e-9 && way.x < -0.99);
        assert!(tram.is_on_its_side(&rails));
        assert!(tram.advance(&rails, 600.0));
        assert!(tram.at(&rails, 0.0).unwrap().0.x.abs() < 1e-9);

        tram.turn_back(&rails);
        let (nose, way) = tram.at(&rails, 0.0).unwrap();
        assert!((nose.x - 50.0).abs() < 1e-9 && way.x > 0.99, "{nose:?}");
        assert!(tram.at(&rails, 50.0).unwrap().0.x.abs() < 1e-9);
        assert!(!tram.is_on_its_side(&rails));
        // Over the track across, and on along the southern one.
        assert!(!tram.advance(&rails, 200.0));
        let (nose, _) = tram.at(&rails, 0.0).unwrap();
        assert!(nose.y.abs() < 1e-9 && (240.0..260.0).contains(&nose.x));
        assert!(tram.is_on_its_side(&rails));
        assert!(tram.advance(&rails, 2000.0));
        assert!((tram.at(&rails, 0.0).unwrap().0.x - 900.0).abs() < 1e-9);
    }

    #[test]
    fn every_part_of_a_tram_follows_the_track() {
        let rails = rails();
        let mut tram = tram(&rails);
        for _ in 0..200 {
            tram.advance(&rails, 7.0);
            let (nose, _) = tram.at(&rails, 0.0).unwrap();
            for behind in [10.0, 30.0, 50.0] {
                let (at, _) = tram.at(&rails, behind).unwrap();
                assert!((at.distance(nose) - behind).abs() < 0.5);
            }
            assert!(tram.stays_on(&rails));
        }
    }

    #[test]
    fn a_tram_is_lost_with_the_track_it_is_on() {
        let mut rails = rails();
        let mut tram = tram(&rails);
        tram.advance(&rails, 410.0);
        // Its nose is on the part near the terminus and its tail is not.
        rails.lift(1);
        assert!(tram.stays_on(&rails));
        assert!((tram.at(&rails, 40.0).unwrap().0.x - 520.0).abs() < 1e-9);
        rails.lift(0);
        assert!(!tram.stays_on(&rails));
        assert!(rails.is_empty());
    }

    #[test]
    fn a_tram_knows_how_far_ahead_another_is() {
        let rails = rails();
        let (mut first, second) = (tram(&rails), tram(&rails));
        assert_eq!(second.gap_to(&rails, &first, 900.0), None);
        first.advance(&rails, 450.0);
        // From 890 to the other's tail at 490.
        let gap_m = second.gap_to(&rails, &first, 900.0).unwrap();
        assert!((gap_m - 400.0).abs() < 1e-9, "{gap_m}");
        assert_eq!(second.gap_to(&rails, &first, 300.0), None);
        assert_eq!(first.gap_to(&rails, &second, 900.0), None);
    }
}
