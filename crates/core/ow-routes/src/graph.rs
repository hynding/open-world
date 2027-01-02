//! The road graph and the quickest way through it.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};
use std::f64::consts::SQRT_2;

/// Points nearer than this are one junction, in metres.
const JOIN_WITHIN_M: f64 = 1.5;
/// How far from a place a way to it may end where the road beside it joins nothing, in metres.
const JOINS_WITHIN_M: f64 = 80.0;
/// How much nearer roads that end before a place have to lead to it to be a way, in metres.
const LEADS_NEARER_M: f64 = 200.0;
/// The size of the squares used to find lines and junctions near a point,
/// in metres.
const CELL_M: f64 = 40.0;
/// Ways further apart than this in height where they cross do not meet, in
/// metres.
const OVER_OR_UNDER_M: f64 = 2.5;
/// How much further off a junction counts for each metre it is higher or lower than wanted, beyond
/// what lies between two ways that do not meet.
const PER_METRE_UP: f64 = 20.0;
/// How fast a person walks a route, in metres per second.
const WALKING_M_S: f64 = 1.4;

/// How a route is travelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Travel {
    /// On foot.
    Walk,
    /// By car.
    Drive,
}

/// What may use a way, and how fast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WayClass {
    /// People may walk along it.
    pub walk: bool,
    /// Cars may drive along it.
    pub drive: bool,
    /// The speed cars travel on it, in metres per second.
    pub drive_m_s: f64,
    /// Whether cars may only go the way it was given, from its first point
    /// to its last.
    pub one_way: bool,
}

impl WayClass {
    /// A street for cars and people, driven at `drive_m_s` metres per
    /// second.
    pub const fn street(drive_m_s: f64) -> Self {
        Self {
            walk: true,
            drive: true,
            drive_m_s,
            one_way: false,
        }
    }

    /// A path for people only.
    pub const fn path() -> Self {
        Self {
            walk: true,
            drive: false,
            drive_m_s: 0.0,
            one_way: false,
        }
    }

    /// A road for cars only, such as a motorway.
    pub const fn cars_only(drive_m_s: f64) -> Self {
        Self {
            walk: false,
            drive: true,
            drive_m_s,
            one_way: false,
        }
    }

    /// The same, for cars going one way only.
    pub const fn one_way(self) -> Self {
        Self {
            one_way: true,
            ..self
        }
    }

    /// The time to cover `length_m` metres this way, in seconds, or
    /// `None` when this way may not be used so.
    fn seconds(&self, length_m: f64, travel: Travel) -> Option<f64> {
        match travel {
            Travel::Walk if self.walk => Some(length_m / WALKING_M_S),
            Travel::Drive if self.drive && self.drive_m_s > 0.0 => Some(length_m / self.drive_m_s),
            _ => None,
        }
    }
}

/// A way found between two points.
#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// The line to follow, in metres east and north on the graph's plane,
    /// from the junction nearest the start to the one nearest the end.
    pub points: Vec<(f64, f64)>,
    /// How high the ways are at each of those points, in metres.
    pub heights: Vec<f64>,
    /// The length of that line, in metres.
    pub length_m: f64,
    /// The time it takes, in seconds.
    pub seconds: f64,
}

#[derive(Debug, Clone, Copy)]
struct Link {
    to: u32,
    length_m: f64,
    class: WayClass,
    /// Whether it goes back along a one-way road.
    backwards: bool,
}

/// One straight piece of a way, as it was given.
#[derive(Debug, Clone, Copy)]
struct Piece {
    a: (f64, f64),
    b: (f64, f64),
    /// The height at each end, in metres.
    heights: (f64, f64),
    way: u32,
    class: WayClass,
}

/// Roads and paths as junctions and the stretches between them.
///
/// Add every way with [`RoadGraph::add_way`], then ask for routes. Ways
/// that touch or cross are joined where they do, unless one passes well over
/// the other on a bridge.
#[derive(Debug, Clone, Default)]
pub struct RoadGraph {
    pieces: Vec<Piece>,
    ways: u32,
    nodes: Vec<(f64, f64)>,
    /// The height of each junction or bend, in metres.
    heights: Vec<f64>,
    links: Vec<Vec<Link>>,
    near: BTreeMap<(i64, i64), Vec<u32>>,
    built: bool,
}

fn cell(point: (f64, f64)) -> (i64, i64) {
    (
        (point.0 / CELL_M).floor() as i64,
        (point.1 / CELL_M).floor() as i64,
    )
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Piece {
    /// How high it is a share of the way along, in metres.
    fn height_m(&self, share: f64) -> f64 {
        self.heights.0 + (self.heights.1 - self.heights.0) * share
    }
}

/// Where two straight pieces meet, as the share of the way along each, if
/// they cross or one ends on the other.
fn meeting(p: &Piece, q: &Piece) -> Option<(f64, f64)> {
    let (r, s) = (
        (p.b.0 - p.a.0, p.b.1 - p.a.1),
        (q.b.0 - q.a.0, q.b.1 - q.a.1),
    );
    let cross = r.0 * s.1 - r.1 * s.0;
    let between = (q.a.0 - p.a.0, q.a.1 - p.a.1);
    if cross.abs() > 1e-9 {
        let t = (between.0 * s.1 - between.1 * s.0) / cross;
        let u = (between.0 * r.1 - between.1 * r.0) / cross;
        // A little past the ends still counts, by the joining distance.
        let slack_p = JOIN_WITHIN_M / r.0.hypot(r.1).max(1e-9);
        let slack_q = JOIN_WITHIN_M / s.0.hypot(s.1).max(1e-9);
        if (-slack_p..=1.0 + slack_p).contains(&t) && (-slack_q..=1.0 + slack_q).contains(&u) {
            return Some((t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)));
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Reached {
    seconds: f64,
    node: u32,
}

impl Eq for Reached {}

impl Ord for Reached {
    fn cmp(&self, other: &Self) -> Ordering {
        // The heap gives the greatest first; the soonest is wanted.
        other
            .seconds
            .total_cmp(&self.seconds)
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl RoadGraph {
    /// An empty graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a way along `points`, in metres east and north. Points that
    /// are not finite end the way there.
    pub fn add_way(&mut self, points: &[(f64, f64)], class: WayClass) {
        self.add_way_at(points, &[], class);
    }

    /// Adds a way along `points` with the height of each in metres, so that
    /// a bridge is told from the road under it. A height that is missing is
    /// taken as zero.
    pub fn add_way_at(&mut self, points: &[(f64, f64)], heights: &[f64], class: WayClass) {
        let height = |index: usize| heights.get(index).copied().unwrap_or(0.0);
        let way = self.ways;
        self.ways += 1;
        self.built = false;
        for (index, pair) in points.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            if ![a.0, a.1, b.0, b.1].iter().all(|v| v.is_finite()) {
                break;
            }
            if distance(a, b) > 1e-6 {
                self.pieces.push(Piece {
                    a,
                    b,
                    heights: (height(index), height(index + 1)),
                    way,
                    class,
                });
            }
        }
    }

    /// True when no way has been added.
    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    fn node_at(&mut self, point: (f64, f64), height_m: f64) -> u32 {
        let home = cell(point);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(found) = self
                    .near
                    .get(&(home.0 + dx, home.1 + dy))
                    .and_then(|nodes| {
                        nodes.iter().copied().find(|node| {
                            let index = *node as usize;
                            distance(self.nodes[index], point) <= JOIN_WITHIN_M
                                && (self.heights[index] - height_m).abs() < OVER_OR_UNDER_M
                        })
                    })
                {
                    return found;
                }
            }
        }
        let node = self.nodes.len() as u32;
        self.nodes.push(point);
        self.heights.push(height_m);
        self.links.push(Vec::new());
        self.near.entry(home).or_default().push(node);
        node
    }

    /// Joins the pieces into junctions and stretches. Done once, on the
    /// first route after ways were added.
    fn build(&mut self) {
        self.nodes.clear();
        self.heights.clear();
        self.links.clear();
        self.near.clear();
        // Which pieces pass through each square.
        let mut squares: BTreeMap<(i64, i64), Vec<u32>> = BTreeMap::new();
        for (index, piece) in self.pieces.iter().enumerate() {
            let (low, high) = (
                cell((piece.a.0.min(piece.b.0), piece.a.1.min(piece.b.1))),
                cell((piece.a.0.max(piece.b.0), piece.a.1.max(piece.b.1))),
            );
            for x in low.0..=high.0 {
                for y in low.1..=high.1 {
                    squares.entry((x, y)).or_default().push(index as u32);
                }
            }
        }
        // Where each piece is met by a piece of another way.
        let mut cuts: Vec<Vec<f64>> = vec![Vec::new(); self.pieces.len()];
        for indices in squares.values() {
            for (position, first) in indices.iter().enumerate() {
                for second in &indices[position + 1..] {
                    let (p, q) = (
                        &self.pieces[*first as usize],
                        &self.pieces[*second as usize],
                    );
                    if p.way == q.way {
                        continue;
                    }
                    if let Some((t, u)) = meeting(p, q)
                        && (p.height_m(t) - q.height_m(u)).abs() < OVER_OR_UNDER_M
                    {
                        cuts[*first as usize].push(t);
                        cuts[*second as usize].push(u);
                    }
                }
            }
        }
        let pieces = std::mem::take(&mut self.pieces);
        for (piece, mut shares) in pieces.iter().zip(cuts) {
            shares.push(0.0);
            shares.push(1.0);
            shares.sort_by(f64::total_cmp);
            let at = |share: f64| {
                (
                    piece.a.0 + (piece.b.0 - piece.a.0) * share,
                    piece.a.1 + (piece.b.1 - piece.a.1) * share,
                )
            };
            let mut from = self.node_at(at(0.0), piece.height_m(0.0));
            for share in shares.into_iter().skip(1) {
                let to = self.node_at(at(share), piece.height_m(share));
                if to == from {
                    continue;
                }
                let length_m = distance(self.nodes[from as usize], self.nodes[to as usize]);
                self.links[from as usize].push(Link {
                    to,
                    length_m,
                    class: piece.class,
                    backwards: false,
                });
                self.links[to as usize].push(Link {
                    to: from,
                    length_m,
                    class: piece.class,
                    backwards: piece.class.one_way,
                });
                from = to;
            }
        }
        self.pieces = pieces;
        self.built = true;
    }

    /// The junction or bend nearest a point that `travel` can leave by. Where the height of the
    /// point is known, one that is as high goes before one over or under it.
    /// With a list that says so of each, only one of those that are `among` them.
    fn nearest(
        &self,
        (point, height_m): ((f64, f64), Option<f64>),
        travel: Travel,
        among: Option<&[bool]>,
    ) -> Option<u32> {
        let home = cell(point);
        let usable = |node: u32| {
            among.is_none_or(|among| among[node as usize])
                && self.links[node as usize]
                    .iter()
                    .any(|link| link.class.seconds(1.0, travel).is_some())
        };
        // Look in widening rings of squares; once something is found, one
        // more ring makes sure nothing nearer was just over an edge.
        let mut best: Option<(f64, u32)> = None;
        let mut found_at = None;
        for ring in 0..=64_i64 {
            if found_at.is_some_and(|at| ring > at + 1) {
                break;
            }
            for dx in -ring..=ring {
                for dy in -ring..=ring {
                    if dx.abs() != ring && dy.abs() != ring {
                        continue;
                    }
                    for node in self
                        .near
                        .get(&(home.0 + dx, home.1 + dy))
                        .into_iter()
                        .flatten()
                    {
                        let index = *node as usize;
                        let off_m = height_m.map_or(0.0, |height_m| {
                            ((self.heights[index] - height_m).abs() - OVER_OR_UNDER_M).max(0.0)
                        });
                        let d = distance(self.nodes[index], point) + off_m * PER_METRE_UP;
                        if usable(*node) && best.is_none_or(|(least, _)| d < least) {
                            best = Some((d, *node));
                        }
                    }
                }
            }
            // One that is too high or too low is only taken when none as near fits better.
            let is_near = |(least, _): (f64, u32)| least <= (ring + 1) as f64 * CELL_M * SQRT_2;
            if best.is_some_and(is_near) && found_at.is_none() {
                found_at = Some(ring);
            }
        }
        best.map(|(_, node)| node)
    }

    /// The quickest way from near `from` to near `to`, in metres east and
    /// north, or `None` when there is no way between them. The route
    /// starts and ends on the graph; getting to it from `from`, and from
    /// it to `to`, is left to the traveller.
    pub fn route(&mut self, from: (f64, f64), to: (f64, f64), travel: Travel) -> Option<Route> {
        self.route_at((from, None), (to, None), travel)
    }

    /// The same between two places whose heights in metres may be known, so that a place on a
    /// deck or a bridge is not taken for the one under it.
    pub fn route_at(
        &mut self,
        (from, from_m): ((f64, f64), Option<f64>),
        (to, to_m): ((f64, f64), Option<f64>),
        travel: Travel,
    ) -> Option<Route> {
        self.leads((from, from_m), (to, to_m), travel, JOINS_WITHIN_M)
    }

    /// The same, or where the roads known end before they come to `to`, the way along them to
    /// where they are nearest it, if that is a good deal nearer.
    pub fn route_towards(
        &mut self,
        from: ((f64, f64), Option<f64>),
        to: ((f64, f64), Option<f64>),
        travel: Travel,
    ) -> Option<Route> {
        let ends_within_m = distance(from.0, to.0) - LEADS_NEARER_M;
        self.leads(from, to, travel, ends_within_m.max(JOINS_WITHIN_M))
    }

    /// The quickest way between two places that ends no farther from `to` than `ends_within_m`.
    fn leads(
        &mut self,
        (from, from_m): ((f64, f64), Option<f64>),
        (to, to_m): ((f64, f64), Option<f64>),
        travel: Travel,
        ends_within_m: f64,
    ) -> Option<Route> {
        if !self.built {
            self.build();
        }
        let start = self.nearest((from, from_m), travel, None)?;
        let goal = self.nearest((to, to_m), travel, None)?;
        // Where the ways known stop short, one-way roads may lead nowhere:
        // a way against one is better than none.
        let with_the_traffic = travel == Travel::Drive;
        let way = |start, goal| {
            self.quickest(start, goal, travel, with_the_traffic)
                .or_else(|| {
                    with_the_traffic
                        .then(|| self.quickest(start, goal, travel, false))
                        .flatten()
                })
        };
        way(start, goal).or_else(|| {
            // One end is at a piece of road that joins nothing, such as the far side of a car
            // park. It is left for the nearest that the other end can be reached from.
            let (here, there) = (self.joined_to(start, travel), self.joined_to(goal, travel));
            let count = |joined: &[bool]| joined.iter().filter(|it| **it).count();
            let other = |at: (f64, f64), height_m, among: &[bool], within_m: f64| {
                self.nearest((at, height_m), travel, Some(among))
                    .filter(|node| distance(self.nodes[*node as usize], at) <= within_m)
            };
            let from_there = || way(other(from, from_m, &there, JOINS_WITHIN_M)?, goal);
            let to_here = || way(start, other(to, to_m, &here, ends_within_m)?);
            if count(&here) < count(&there) {
                from_there().or_else(to_here)
            } else {
                to_here()
            }
        })
    }

    /// Which junctions and bends are joined to one by ways that `travel` can take, whichever
    /// way the traffic goes on them.
    fn joined_to(&self, node: u32, travel: Travel) -> Vec<bool> {
        let mut joined = vec![false; self.nodes.len()];
        joined[node as usize] = true;
        let mut open = vec![node];
        while let Some(node) = open.pop() {
            for link in &self.links[node as usize] {
                if link.class.seconds(1.0, travel).is_some() && !joined[link.to as usize] {
                    joined[link.to as usize] = true;
                    open.push(link.to);
                }
            }
        }
        joined
    }

    /// The quickest way from one junction to another, keeping to the way
    /// the traffic goes on one-way roads or not.
    fn quickest(
        &self,
        start: u32,
        goal: u32,
        travel: Travel,
        with_the_traffic: bool,
    ) -> Option<Route> {
        let goal_at = self.nodes[goal as usize];
        // The fastest anything goes, so the guess of what is left never
        // overshoots.
        let fastest = match travel {
            Travel::Walk => WALKING_M_S,
            Travel::Drive => self
                .links
                .iter()
                .flatten()
                .map(|link| link.class.drive_m_s)
                .fold(1.0, f64::max),
        };
        let mut best = vec![f64::INFINITY; self.nodes.len()];
        let mut came_from = vec![u32::MAX; self.nodes.len()];
        let mut open = BinaryHeap::new();
        best[start as usize] = 0.0;
        open.push(Reached {
            seconds: distance(self.nodes[start as usize], goal_at) / fastest,
            node: start,
        });
        while let Some(Reached { node, .. }) = open.pop() {
            if node == goal {
                break;
            }
            let so_far = best[node as usize];
            for link in &self.links[node as usize] {
                if link.backwards && with_the_traffic {
                    continue;
                }
                let Some(seconds) = link.class.seconds(link.length_m, travel) else {
                    continue;
                };
                let total = so_far + seconds;
                if total < best[link.to as usize] {
                    best[link.to as usize] = total;
                    came_from[link.to as usize] = node;
                    open.push(Reached {
                        seconds: total + distance(self.nodes[link.to as usize], goal_at) / fastest,
                        node: link.to,
                    });
                }
            }
        }
        if !best[goal as usize].is_finite() {
            return None;
        }
        let mut points = vec![goal_at];
        let mut heights = vec![self.heights[goal as usize]];
        let mut node = goal;
        while node != start {
            node = came_from[node as usize];
            if node == u32::MAX {
                return None;
            }
            points.push(self.nodes[node as usize]);
            heights.push(self.heights[node as usize]);
        }
        points.reverse();
        heights.reverse();
        let length_m = points
            .windows(2)
            .map(|pair| distance(pair[0], pair[1]))
            .sum();
        Some(Route {
            points,
            heights,
            length_m,
            seconds: best[goal as usize],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of streets 100 m apart, five each way, with a fast avenue
    /// along the north edge and a footpath cutting the corner.
    fn town() -> RoadGraph {
        let mut graph = RoadGraph::new();
        for i in 0..5 {
            let at = f64::from(i) * 100.0;
            let class = if i == 4 {
                WayClass::street(25.0)
            } else {
                WayClass::street(8.0)
            };
            // East-west streets are given whole; they cross the others
            // between their own points.
            graph.add_way(&[(0.0, at), (400.0, at)], class);
            graph.add_way(
                &[(at, 0.0), (at, 150.0), (at, 400.0)],
                WayClass::street(8.0),
            );
        }
        graph.add_way(&[(0.0, 0.0), (100.0, 100.0)], WayClass::path());
        graph
    }

    #[test]
    fn streets_that_cross_are_joined_and_the_way_is_found() {
        let mut graph = town();
        let route = graph
            .route((2.0, -3.0), (300.0, 200.0), Travel::Walk)
            .unwrap();
        // On foot the path across the first block is used: 141 m, then
        // 200 m east and 100 m north.
        assert!((route.length_m - (141.42 + 300.0)).abs() < 0.5, "{route:?}");
        assert!((route.seconds - route.length_m / 1.4).abs() < 1e-6);
        assert_eq!(route.points.first(), Some(&(0.0, 0.0)));
        assert_eq!(route.points.last(), Some(&(300.0, 200.0)));
        // Every step of the line is along a way: no step is longer than a block.
        assert!(
            route
                .points
                .windows(2)
                .all(|pair| distance(pair[0], pair[1]) <= 141.5)
        );
    }

    #[test]
    fn a_piece_of_road_that_joins_nothing_is_left_for_the_next() {
        let mut graph = town();
        graph.add_way(&[(40.0, 30.0), (60.0, 30.0)], WayClass::street(5.0));
        let (car_park, corner) = ((50.0, 32.0), (300.0, 200.0));
        let route = graph.route(car_park, corner, Travel::Drive).unwrap();
        assert_eq!(route.points.last(), Some(&corner));
        let back = graph.route(corner, car_park, Travel::Drive).unwrap();
        assert_eq!(back.points.last(), route.points.first());
        // Towards what lies beyond the roads that are known they are kept to as far as they go.
        graph.add_way(&[(690.0, 400.0), (710.0, 400.0)], WayClass::street(8.0));
        let (from, to) = (((0.0, 0.0), None), ((700.0, 400.0), None));
        assert_eq!(graph.route(from.0, to.0, Travel::Drive), None);
        let towards = graph.route_towards(from, to, Travel::Drive).unwrap();
        assert_eq!(towards.points.last(), Some(&(400.0, 400.0)));
    }

    #[test]
    fn a_bridge_is_not_joined_to_the_road_under_it() {
        let mut graph = RoadGraph::new();
        let street = WayClass::street(8.0);
        graph.add_way_at(&[(0.0, -100.0), (0.0, 100.0)], &[6.0, 6.0], street);
        graph.add_way_at(&[(-100.0, 0.0), (100.0, 0.0)], &[0.0, 0.0], street);
        let (from, to) = ((0.0, -100.0), (100.0, 0.0));
        assert_eq!(graph.route(from, to, Travel::Walk), None);
        // Level with each other they are.
        let mut graph = RoadGraph::new();
        graph.add_way_at(&[(0.0, -100.0), (0.0, 100.0)], &[1.0, 1.0], street);
        graph.add_way_at(&[(-100.0, 0.0), (100.0, 0.0)], &[0.0, 0.0], street);
        let route = graph.route(from, to, Travel::Walk).unwrap();
        assert_eq!(route.heights.len(), route.points.len());
        assert!((route.length_m - 200.0).abs() < 0.5, "{route:?}");
    }

    #[test]
    fn a_place_on_a_deck_is_reached_up_its_ramp_and_not_from_under_it() {
        let mut graph = RoadGraph::new();
        // A path along the sand, right under one along the deck, and a ramp at the far end.
        graph.add_way_at(&[(0.0, 0.0), (300.0, 0.0)], &[3.0, 3.0], WayClass::path());
        graph.add_way_at(&[(0.0, 0.0), (300.0, 0.0)], &[7.5, 7.5], WayClass::path());
        let ramp = [(300.0, 0.0), (300.0, 60.0), (290.0, 60.0), (290.0, 0.0)];
        graph.add_way_at(&ramp, &[7.5, 5.0, 5.0, 3.0], WayClass::path());
        let (from, to) = ((10.0, 1.0), (0.0, 1.0));
        let under = graph.route(from, to, Travel::Walk).unwrap();
        assert!(under.length_m < 12.0, "{under:?}");
        let up = graph
            .route_at((from, Some(3.0)), (to, Some(7.5)), Travel::Walk)
            .unwrap();
        assert!(up.length_m > 580.0, "{up:?}");
        assert!((up.heights.last().unwrap() - 7.5).abs() < 1e-9);
    }

    #[test]
    fn a_car_goes_round_rather_than_against_a_one_way_road() {
        let mut graph = RoadGraph::new();
        let street = WayClass::street(8.0);
        // Given from east to west.
        graph.add_way(&[(100.0, 0.0), (0.0, 0.0)], street.one_way());
        let (from, to) = ((0.0, 0.0), (100.0, 0.0));
        // With no other way it is better than none.
        assert!((graph.route(from, to, Travel::Drive).unwrap().length_m - 100.0).abs() < 0.5);
        graph.add_way(
            &[(0.0, 0.0), (0.0, 50.0), (100.0, 50.0), (100.0, 0.0)],
            street,
        );
        assert!((graph.route(from, to, Travel::Drive).unwrap().length_m - 200.0).abs() < 0.5);
        assert!((graph.route(to, from, Travel::Drive).unwrap().length_m - 100.0).abs() < 0.5);
        assert!((graph.route(from, to, Travel::Walk).unwrap().length_m - 100.0).abs() < 0.5);
    }

    #[test]
    fn a_car_keeps_off_the_path_and_takes_the_fast_road_when_it_pays() {
        let mut graph = town();
        let short = graph
            .route((0.0, 0.0), (100.0, 100.0), Travel::Drive)
            .unwrap();
        assert!((short.length_m - 200.0).abs() < 0.5, "{short:?}");
        // Corner to corner along the bottom is 400 m at 8 m/s. From the
        // south-west to the north-east, the avenue on the north edge is
        // taken for the eastward part.
        let far = graph
            .route((0.0, 0.0), (400.0, 400.0), Travel::Drive)
            .unwrap();
        assert!((far.length_m - 800.0).abs() < 0.5);
        assert!(
            (far.seconds - (400.0 / 8.0 + 400.0 / 25.0)).abs() < 0.01,
            "{far:?}"
        );
        assert!(far.points.contains(&(0.0, 400.0)));
    }

    #[test]
    fn places_with_no_way_between_them_have_no_route() {
        let mut graph = town();
        graph.add_way(&[(2_000.0, 0.0), (2_100.0, 0.0)], WayClass::street(8.0));
        assert_eq!(graph.route((0.0, 0.0), (2_050.0, 5.0), Travel::Walk), None);
        // A motorway is no use on foot.
        let mut graph = RoadGraph::new();
        graph.add_way(&[(0.0, 0.0), (500.0, 0.0)], WayClass::cars_only(30.0));
        assert_eq!(graph.route((0.0, 0.0), (500.0, 0.0), Travel::Walk), None);
        assert!(
            graph
                .route((0.0, 0.0), (500.0, 0.0), Travel::Drive)
                .is_some()
        );
        assert_eq!(
            RoadGraph::new().route((0.0, 0.0), (1.0, 1.0), Travel::Walk),
            None
        );
    }

    #[test]
    fn pieces_cut_at_a_tile_edge_join_up() {
        let mut graph = RoadGraph::new();
        graph.add_way(&[(0.0, 0.0), (50.0, 0.0)], WayClass::street(8.0));
        // The next piece starts a few centimetres from where the last ended.
        graph.add_way(&[(50.02, 0.01), (120.0, 0.0)], WayClass::street(8.0));
        let route = graph
            .route((0.0, 0.0), (120.0, 0.0), Travel::Drive)
            .unwrap();
        assert!((route.length_m - 120.0).abs() < 0.1);
    }
}
