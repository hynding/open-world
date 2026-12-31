//! Ways through tracks that trains run along both ways: which track is on
//! the right hand, where tracks cross, the ways from one place to every end
//! of the track, and which way the points ahead are set.

use super::{Consist, Leg, Piece, PieceId, Rails};
use ow_math::DVec3;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap};

/// How far beyond the end of a straight part of a track it still counts as
/// there, in metres.
const SAME_PLACE_M: f64 = 0.3;
/// How far apart the middles of two tracks are where trains on them do not
/// touch, in metres.
const CLEAR_M: f64 = 3.4;
/// How far from where two tracks part it is looked for such a place, and in
/// what steps, in metres.
const CLEAR_WITHIN_M: f64 = 120.0;
const CLEAR_STEP_M: f64 = 4.0;
/// How far apart two tracks that belong together lie, in metres.
const BESIDE_M: (f64, f64) = (2.8, 9.0);
/// How alike the ways two such tracks run are, as the cosine of the angle.
const ALIKE_COS: f64 = 0.96;
/// How much higher one of two tracks that cross may be, in metres. One that
/// is higher goes over the other on a bridge.
const LEVEL_M: f64 = 2.5;
/// How far on from the points it is judged which way each leads, in metres.
const LEADS_AFTER_M: f64 = 30.0;

/// A way along the track.
#[derive(Debug, Clone, PartialEq)]
pub struct Route<K> {
    /// The legs of it in order, the one it starts from first.
    pub legs: Vec<Leg<K>>,
    /// How long they are together, in metres.
    pub length_m: f64,
    /// The price of it: its metres, each as dear as it was said to be.
    pub price: f64,
}

/// A place ahead of a train where it may go on along one of several tracks.
#[derive(Debug, Clone, PartialEq)]
pub struct PointsAhead<K> {
    /// How far ahead of its nose they are, in metres.
    pub ahead_m: f64,
    /// The legs up to them from the one after its nose's.
    before: Vec<Leg<K>>,
    /// The legs that lead on, from the left to the right.
    pub options: Vec<Leg<K>>,
    /// The number among them of the one it is to take.
    pub set: usize,
}

/// The place of a number among the prices, for the heap: prices are never
/// not a number, and thousandths of a metre are near enough.
fn in_order(price: f64) -> u64 {
    (price.max(0.0) * 1000.0) as u64
}

/// The way up at a place, in Earth-centred metres.
fn up_at(at: DVec3) -> DVec3 {
    at.normalize_or(DVec3::Y)
}

/// Whether two straight stretches cross, seen from above, and are level.
fn cross((a, b): (DVec3, DVec3), (c, d): (DVec3, DVec3)) -> bool {
    let up = up_at(a);
    let (one, other) = (b - a, d - c);
    let turn = one.cross(other).dot(up);
    if turn.abs() < 1e-6 {
        return false;
    }
    let along_one = (c - a).cross(other).dot(up) / turn;
    let along_other = (c - a).cross(one).dot(up) / turn;
    // Most tracks that cross have a point in common there, where rounding must
    // not put the crossing just beyond both.
    let is_on = |along: f64, way: DVec3| {
        let slack = SAME_PLACE_M / way.length();
        (-slack..=1.0 + slack).contains(&along)
    };
    if !is_on(along_one, one) || !is_on(along_other, other) {
        return false;
    }
    let apart = (a + one * along_one) - (c + other * along_other);
    apart.dot(up).abs() < LEVEL_M
}

impl Piece {
    /// The middle of the ball around it and how far that reaches, in metres.
    fn around(&self) -> (DVec3, f64) {
        let (low, high) = self.points.iter().fold(
            (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)),
            |(low, high), at| (low.min(*at), high.max(*at)),
        );
        ((low + high) * 0.5, low.distance(high) * 0.5)
    }

    fn straights(&self) -> impl Iterator<Item = (DVec3, DVec3)> + '_ {
        self.points.windows(2).filter_map(|pair| match pair {
            [a, b] => Some((*a, *b)),
            _ => None,
        })
    }
}

impl<K: Copy + Ord> Rails<K> {
    /// Works out which tracks lie on the left of another and which cross.
    /// To be called once whenever track has been laid or lifted.
    pub fn sort_out(&mut self) {
        let around: Vec<(PieceId<K>, &Piece, (DVec3, f64))> = self
            .pieces
            .iter()
            .map(|(id, piece)| (*id, piece, piece.around()))
            .collect();
        let mut left_hand = BTreeSet::new();
        let mut across: BTreeMap<PieceId<K>, Vec<PieceId<K>>> = BTreeMap::new();
        for (id, piece, (middle, reach_m)) in &around {
            let (at, way) = piece.at(piece.length_m() * 0.5);
            for (other_id, other, (other_middle, other_reach_m)) in &around {
                let apart_m = middle.distance(*other_middle) - reach_m - other_reach_m;
                if other_id == id || apart_m > BESIDE_M.1 {
                    continue;
                }
                if piece.main && other.main {
                    let (along_m, off_m) = other.nearest(at);
                    let (there, its_way) = other.at(along_m);
                    let is_beside = (BESIDE_M.0..BESIDE_M.1).contains(&off_m)
                        && its_way.dot(way).abs() > ALIKE_COS;
                    if is_beside {
                        let right = way.cross(up_at(at));
                        let forward = (there - at).dot(right) > 0.0;
                        left_hand.insert(Leg {
                            piece: *id,
                            forward,
                        });
                    }
                }
                let meet = piece
                    .straights()
                    .any(|one| other.straights().any(|other| cross(one, other)));
                if other_id > id && meet && !self.is_joined(*id, *other_id) {
                    across.entry(*id).or_default().push(*other_id);
                    across.entry(*other_id).or_default().push(*id);
                }
            }
        }
        self.left_hand = left_hand;
        self.across = across;
        let mut clear: BTreeMap<Leg<K>, f64> = BTreeMap::new();
        for parting in self.onward.values().filter(|legs| legs.len() > 1) {
            for one in parting {
                let others = parting.iter().filter(|other| *other != one);
                let far_m = others
                    .map(|other| self.parts_after_m(*one, *other))
                    .fold(0.0, f64::max);
                let known_m = clear.entry(*one).or_default();
                *known_m = known_m.max(far_m);
            }
        }
        self.clear = clear;
    }

    /// How far from where two legs begin together trains on them no longer
    /// touch, in metres.
    fn parts_after_m(&self, one: Leg<K>, other: Leg<K>) -> f64 {
        let mut gone_m = CLEAR_STEP_M;
        while gone_m < CLEAR_WITHIN_M {
            let places = self.on_from(one, gone_m).zip(self.on_from(other, gone_m));
            // One that ends before is no longer beside the other.
            if places.is_none_or(|(a, b)| a.distance(b) >= CLEAR_M) {
                break;
            }
            gone_m += CLEAR_STEP_M;
        }
        gone_m
    }

    /// The place so far from the start of a leg, straight on over others.
    fn on_from(&self, mut leg: Leg<K>, mut gone_m: f64) -> Option<DVec3> {
        loop {
            let length_m = self.length_m(leg.piece);
            if gone_m <= length_m {
                return self.at(leg, gone_m).map(|(at, _)| at);
            }
            gone_m -= length_m;
            leg = *self.onward(leg).first()?;
        }
    }

    /// How far from the start of a leg a train on it is clear of those on the
    /// tracks that begin there with it, in metres; 0 if none do.
    pub fn clear_after_m(&self, leg: Leg<K>) -> f64 {
        self.clear.get(&leg).copied().unwrap_or(0.0)
    }

    /// Whether two pieces meet at an end of both.
    fn is_joined(&self, one: PieceId<K>, other: PieceId<K>) -> bool {
        let ends = |id| {
            let piece = self.pieces.get(&id);
            let ends = piece.map(|piece| [piece.points.first(), piece.points.last()]);
            ends.into_iter().flatten().flatten().copied()
        };
        ends(one).any(|one| ends(other).any(|other| one.distance(other) < super::JOIN_M))
    }

    /// Whether a piece is part of a main line.
    pub fn is_main(&self, piece: PieceId<K>) -> bool {
        self.pieces.get(&piece).is_some_and(|piece| piece.main)
    }

    /// Whether another main line lies on the right of a leg, so that this
    /// one is for trains that come the other way.
    pub fn is_left_hand(&self, leg: Leg<K>) -> bool {
        self.left_hand.contains(&leg)
    }

    /// The pieces that one crosses without a way from it to them.
    pub fn crossed_by(&self, piece: PieceId<K>) -> &[PieceId<K>] {
        self.across.get(&piece).map_or(&[], Vec::as_slice)
    }

    /// Every piece there is.
    pub fn pieces(&self) -> impl Iterator<Item = PieceId<K>> + '_ {
        self.pieces.keys().copied()
    }

    /// The legs that nothing leads on to, whichever way they are gone along.
    pub fn starts(&self) -> Vec<Leg<K>> {
        self.pieces
            .keys()
            .flat_map(|piece| {
                [true, false].map(|forward| Leg {
                    piece: *piece,
                    forward,
                })
            })
            .filter(|leg| self.onward(leg.back()).is_empty())
            .collect()
    }

    /// The best way from a leg to every other from which the track leads no
    /// farther. `price` is what a metre of a leg costs, 1 or more, or
    /// nothing for a leg that is not to be gone along.
    pub fn routes(&self, from: Leg<K>, price: impl Fn(Leg<K>) -> Option<f64>) -> Vec<Route<K>> {
        let mut best: BTreeMap<Leg<K>, (f64, Option<Leg<K>>)> = BTreeMap::new();
        let mut done: BTreeSet<Leg<K>> = BTreeSet::new();
        let mut heap = BinaryHeap::new();
        best.insert(from, (0.0, None));
        heap.push(Reverse((0, from)));
        let mut ends = Vec::new();
        while let Some(Reverse((_, leg))) = heap.pop() {
            if !done.insert(leg) {
                continue;
            }
            let so_far = best.get(&leg).map_or(0.0, |(price, _)| *price);
            if self.onward(leg).is_empty() {
                ends.push(leg);
            }
            for next in self.onward(leg) {
                let Some(each) = price(*next) else {
                    continue;
                };
                let total = so_far + self.length_m(next.piece) * each.max(1.0);
                if best.get(next).is_none_or(|(known, _)| total < *known) {
                    best.insert(*next, (total, Some(leg)));
                    heap.push(Reverse((in_order(total), *next)));
                }
            }
        }
        ends.into_iter()
            .filter_map(|end| {
                let mut legs = vec![end];
                let mut at = end;
                while let Some((_, Some(before))) = best.get(&at) {
                    legs.push(*before);
                    at = *before;
                }
                legs.reverse();
                let pieces: BTreeSet<PieceId<K>> = legs.iter().map(|leg| leg.piece).collect();
                // A way that comes back over itself is none for a train.
                (pieces.len() == legs.len()).then(|| Route {
                    length_m: legs.iter().map(|leg| self.length_m(leg.piece)).sum(),
                    price: best.get(&end).map_or(0.0, |(price, _)| *price),
                    legs,
                })
            })
            .collect()
    }

    /// The place so far on from the start of a leg, straight on along the
    /// track, or beyond its end.
    fn leads_to(&self, leg: Leg<K>, for_m: f64) -> Option<DVec3> {
        let length_m = self.length_m(leg.piece);
        if for_m > length_m
            && let Some(next) = self.onward(leg).first()
            && let Some((at, way)) = self.at(*next, for_m - length_m)
        {
            let beyond_m = for_m - length_m - self.length_m(next.piece);
            return Some(at + way * beyond_m.max(0.0));
        }
        let (at, way) = self.at(leg, for_m)?;
        Some(at + way * (for_m - length_m).max(0.0))
    }
}

impl<K> Leg<K> {
    /// The same piece gone along the other way.
    pub fn back(self) -> Self {
        Self {
            forward: !self.forward,
            ..self
        }
    }
}

impl<K: Copy + Ord> Consist<K> {
    /// The first points ahead within `for_m` metres.
    pub fn points_ahead(&self, rails: &Rails<K>, for_m: f64) -> Option<PointsAhead<K>> {
        let (legs, _) = self.ahead(rails, for_m);
        let mut before = Vec::new();
        for (index, (leg, start_m)) in legs.iter().enumerate() {
            if index > 0 {
                before.push(*leg);
            }
            let ahead_m = start_m + rails.length_m(leg.piece);
            let onward = rails.onward(*leg);
            if onward.len() < 2 {
                continue;
            }
            if ahead_m > for_m {
                return None;
            }
            let (from, way) = rails.at(*leg, rails.length_m(leg.piece))?;
            let right = way.cross(up_at(from));
            let mut options: Vec<(f64, Leg<K>)> = onward
                .iter()
                .filter_map(|next| {
                    let to = rails.leads_to(*next, LEADS_AFTER_M)?;
                    Some(((to - from).dot(right), *next))
                })
                .collect();
            options.sort_by(|a, b| a.0.total_cmp(&b.0));
            let takes = self.after(rails, *leg, index);
            let options: Vec<Leg<K>> = options.into_iter().map(|(_, leg)| leg).collect();
            let set = options.iter().position(|leg| Some(*leg) == takes);
            return Some(PointsAhead {
                ahead_m,
                before,
                options,
                set: set.unwrap_or(0),
            });
        }
        None
    }

    /// Sets the points ahead so that it takes the track of a number.
    pub fn take(&mut self, points: &PointsAhead<K>, number: usize) {
        if let Some(leg) = points.options.get(number) {
            let legs = points.before.iter().copied().chain([*leg]);
            self.go_by(legs.collect::<Vec<_>>(), false);
        }
    }

    /// The pieces of track that its last car still touches what goes along
    /// them, though its tail has left them.
    pub fn just_left(&self, rails: &Rails<K>) -> BTreeSet<PieceId<K>> {
        let mut found = BTreeSet::new();
        let mut before = Vec::new();
        if let Some((piece, from_m, to_m)) = self.over(rails).last().copied()
            && let Some(leg) = self.lies_on().find(|leg| leg.piece == piece)
        {
            let gone_m = if leg.forward {
                from_m
            } else {
                rails.length_m(piece) - to_m
            };
            before.push((leg.back(), rails.clear_after_m(leg) - gone_m));
        }
        while let Some((back, left_m)) = before.pop() {
            if left_m <= 0.0 {
                continue;
            }
            for next in rails.onward(back) {
                if found.insert(next.piece) {
                    before.push((*next, left_m - rails.length_m(next.piece)));
                }
            }
        }
        found
    }

    /// How long it is, in metres.
    pub fn length_m(&self) -> f64 {
        self.length_m
    }
}

#[cfg(test)]
mod tests {
    use super::super::TrackLine;
    use super::*;

    /// Up here, so that up is up.
    const HIGH_M: f64 = 6_371_000.0;

    fn line(points: &[(f64, f64)], main: bool) -> TrackLine {
        let points = points
            .iter()
            .map(|(east, north)| DVec3::new(*east, HIGH_M, -*north))
            .collect();
        TrackLine {
            points,
            one_way: false,
            main,
        }
    }

    /// Two main lines 5 m apart from west to east with a way from the
    /// southern to the northern, a siding off the southern that ends, and a
    /// line that crosses both.
    fn rails() -> Rails<u8> {
        let mut rails = Rails::default();
        rails.lay(
            0,
            &[
                line(&[(0.0, 0.0), (300.0, 0.0), (1000.0, 0.0)], true),
                line(&[(0.0, 5.0), (400.0, 5.0), (1000.0, 5.0)], true),
                line(&[(300.0, 0.0), (400.0, 5.0)], false),
                line(&[(300.0, 0.0), (340.0, -5.0), (600.0, -8.0)], false),
                line(&[(800.0, -200.0), (800.0, 200.0)], true),
            ],
            &[DVec3::new(150.0, HIGH_M, 0.0)],
        );
        rails.sort_out();
        rails
    }

    fn train(rails: &Rails<u8>) -> Consist<u8> {
        let from_west = rails
            .starts()
            .into_iter()
            .find(|leg| {
                let (at, way) = rails.at(*leg, 0.0).unwrap();
                at.x < 1.0 && at.z.abs() < 1.0 && way.x > 0.9
            })
            .unwrap();
        Consist::new(from_west, 20.0, 100.0)
    }

    #[test]
    fn trains_keep_right() {
        let rails = rails();
        for leg in rails
            .pieces()
            .flat_map(|piece| [true, false].map(|forward| Leg { piece, forward }))
        {
            let (at, way) = rails.at(leg, 1.0).unwrap();
            if way.x.abs() < 0.9 || !rails.is_main(leg.piece) {
                assert!(!rails.is_left_hand(leg));
                continue;
            }
            // East on the southern track, west on the northern.
            assert_eq!(rails.is_left_hand(leg), (way.x > 0.0) == (at.z < -2.0));
        }
    }

    #[test]
    fn a_train_finds_its_way_to_every_end_and_no_way_back_over_itself() {
        let rails = rails();
        let train = train(&rails);
        let (from, _) = train.nose().unwrap();
        let price = |leg: Leg<u8>| Some(if rails.is_main(leg.piece) { 1.0 } else { 4.0 });
        let mut ends: Vec<(i64, i64)> = rails
            .routes(from, price)
            .iter()
            .map(|route| {
                let last = *route.legs.last().unwrap();
                let (at, _) = rails.at(last, rails.length_m(last.piece)).unwrap();
                (at.x.round() as i64, -at.z.round() as i64)
            })
            .collect();
        ends.sort();
        assert_eq!(ends, [(600, -8), (1000, 0), (1000, 5)]);
        let barred = rails.routes(from, |leg| rails.is_main(leg.piece).then_some(1.0));
        assert_eq!(barred.len(), 1);
        assert!((barred[0].length_m - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn a_driver_sets_the_points_from_left_to_right() {
        let rails = rails();
        let mut train = train(&rails);
        let points = train.points_ahead(&rails, 400.0).unwrap();
        assert!((points.ahead_m - 280.0).abs() < 1e-6);
        assert_eq!((points.options.len(), points.set), (3, 1), "straight on");
        assert!(train.points_ahead(&rails, 200.0).is_none());
        for (number, north) in [(0, 5.0), (1, 0.0), (2, -5.5)] {
            let mut train = train.clone();
            train.take(&points, number);
            assert_eq!(train.points_ahead(&rails, 400.0).unwrap().set, number);
            train.advance(&rails, 390.0);
            let (at, _) = train.at(&rails, 0.0).unwrap();
            assert!((-at.z - north).abs() < 0.6, "{number}: {}", -at.z);
        }
        train.turn_back(&rails);
        assert_eq!(train.way().count(), 0);
    }

    #[test]
    fn a_train_that_keeps_to_its_way_ends_with_it() {
        let rails = rails();
        let mut train = train(&rails);
        train.go_by([], true);
        assert_eq!(train.ahead(&rails, 900.0).1, Some(280.0));
        assert!(train.advance(&rails, 500.0));
        let (at, _) = train.at(&rails, 0.0).unwrap();
        assert!((at.x - 300.0).abs() < 1e-6);
    }

    #[test]
    fn tracks_that_cross_are_known_and_stops_stay_on_two_way_tracks() {
        let rails = rails();
        let crossing = rails
            .pieces()
            .filter(|piece| !rails.crossed_by(*piece).is_empty())
            .count();
        assert_eq!(crossing, 3);
        let train = train(&rails);
        assert_eq!(train.stop_ahead_m(&rails, 0.0, 500.0), Some(130.0));
    }

    #[test]
    fn tracks_cross_where_they_have_a_point_in_common() {
        let mut rails = Rails::default();
        rails.lay(
            0u8,
            &[
                line(&[(0.0, 0.0), (100.0, 0.0), (200.0, 0.0)], true),
                line(&[(60.0, -30.0), (100.0, 1e-7), (140.0, 30.0)], true),
            ],
            &[],
        );
        rails.sort_out();
        assert!(
            rails
                .pieces()
                .all(|piece| rails.crossed_by(piece).len() == 1)
        );
    }

    #[test]
    fn a_train_that_has_just_left_the_points_still_holds_them() {
        let rails = rails();
        let mut train = train(&rails);
        // Its tail is 10 m beyond the points at 300 m.
        train.advance(&rails, 390.0);
        let (on, _) = train.nose().unwrap();
        let clear_m = rails.clear_after_m(on);
        assert!((60.0..80.0).contains(&clear_m), "{clear_m}");
        assert_eq!(rails.clear_after_m(on.back()), 0.0);
        let left = train.just_left(&rails);
        assert!(!left.contains(&on.piece) && !left.is_empty(), "{left:?}");
        train.advance(&rails, clear_m);
        assert!(train.just_left(&rails).is_empty());
    }

    #[test]
    fn a_train_leaves_car_by_car() {
        let rails = rails();
        let mut train = train(&rails);
        train.advance(&rails, 290.0);
        let (was, nose_m) = train.nose().unwrap();
        assert!((nose_m - 10.0).abs() < 1e-6);
        train.shorten(&rails, 25.0);
        let (now, nose_m) = train.nose().unwrap();
        assert!(now != was && (nose_m - 285.0).abs() < 1e-6, "{nose_m}");
        assert!((train.length_m() - 75.0).abs() < 1e-6);
    }
}
