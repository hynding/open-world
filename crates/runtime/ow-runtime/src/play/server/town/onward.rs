//! People going on along the next road.
//!
//! Where the road someone walks beside ends, they may turn the corner onto
//! the next one, or go straight on over the road across, as well as cross
//! their own and come back. Whoever comes to where a road is cut between
//! two tiles just walks on.

use super::super::traffic::Stop;
use super::bounds::{is_off_roads, way_m};
use super::streets::StreetMap;
use super::{Person, Stretch};
use ow_agents::Walker;
use ow_built::RoadKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, hypot, wrap_angle};

/// How near each other the ends of two roads that meet are, in metres.
const MEET_WITHIN_M: f64 = 0.7;
/// The most the same road turns where it is cut between tiles, in radians.
const SAME_ROAD_RAD: f64 = 0.09;
/// The most a road turns from the one before it and is straight on, in
/// radians, and the most it turns and is still round the corner: 45 and 150
/// degrees.
const STRAIGHT_ON_RAD: f64 = 0.79;
const CORNER_RAD: f64 = 2.62;
/// How many times as likely someone is to go straight on as to turn the
/// corner, or to cross and come back.
const STRAIGHT_ON_TIMES: usize = 2;
/// How much longer a way counts for somebody who is going somewhere than it is, in metres: one
/// with a road to cross, the other side of their own road, and one they have just come from.
const CROSSES_M: f64 = 9.0;
const OTHER_SIDE_M: f64 = 14.0;
const CAME_FROM_M: f64 = 160.0;
/// By how much of a way people misjudge it.
const MISJUDGES: f64 = 0.12;
/// How near the end of a path or a pavement another one is that people step over to, in metres,
/// and how long it is at least.
const JOINS_WITHIN_M: f64 = 14.0;
const JOINS_LEAST_M: f64 = 12.0;
/// The shortest way between two roads that is walked and not just gone, in
/// metres.
const STEP_M: f64 = 0.05;

/// The next road someone goes on along, from where they step up.
#[derive(Debug, Clone)]
pub(super) struct Onward {
    frame: LocalFrame,
    line: Vec<(f64, f64)>,
    walker: Walker,
    stops: (Option<Stop>, Option<Stop>),
    on_wide_path: bool,
    /// Whether it is a path and not a walk beside a street.
    on_path: bool,
    /// How cars come to the junction by the road that is crossed on the
    /// way, if one is.
    pub(super) crosses: Option<Stop>,
}

/// A road that begins where another ends.
struct Way<'a> {
    stretch: &'a Stretch,
    /// Whether it is walked from the start of its line to the end.
    forward: bool,
    /// How far it turns from the road before, in radians: positive toward
    /// the side the walker is on.
    turn_rad: f64,
}

impl Stretch {
    /// Where one end of its line is, in Earth-centred metres.
    fn end(&self, at_end: bool) -> Option<DVec3> {
        let (east, north) = *if at_end {
            self.line.last()
        } else {
            self.line.first()
        }?;
        Some(self.frame.to_world(DVec3::new(east, 0.0, -north)))
    }
}

impl Person {
    /// Whether they walk on a wide path that does not end at a road here.
    pub(super) fn is_on_a_long_path(&self) -> bool {
        self.on_wide_path && self.junction_ahead().is_none()
    }

    /// Comes to the end of the road they walk beside, and settles where to
    /// go from there. False where there is nothing to do but turn round.
    pub(super) fn come_to_end(&mut self, stretches: &StreetMap) -> bool {
        self.onward = None;
        let ways = self.ways_on(stretches);
        // A road cut between two tiles, and no junction.
        if self.junction_ahead().is_none()
            && let [way] = ways.as_slice()
            && way.turn_rad.abs() < SAME_ROAD_RAD
        {
            return self.set_out(self.along(way, None), true);
        }
        let straight = ways
            .iter()
            .filter(|way| way.turn_rad.abs() < STRAIGHT_ON_RAD)
            .min_by(|a, b| a.turn_rad.abs().total_cmp(&b.turn_rad.abs()));
        // The road on their own side: it is round the corner, and across
        // the way of whoever goes straight on.
        let corner = ways
            .iter()
            .filter(|way| (STRAIGHT_ON_RAD..CORNER_RAD).contains(&way.turn_rad))
            .max_by(|a, b| a.turn_rad.total_cmp(&b.turn_rad));
        if let Some(goes) = self.toward_goal(&ways, straight, corner, stretches) {
            return goes;
        }
        let mut choices: Vec<(Onward, bool)> = Vec::new();
        if let Some(way) = straight {
            let across = corner.and_then(|way| way.near_stop());
            // Most people who are going somewhere go straight on.
            for _ in 0..STRAIGHT_ON_TIMES {
                choices.push((self.along(way, across), corner.is_none()));
            }
        }
        if let Some(way) = corner {
            choices.push((self.along(way, None), true));
        }
        let own_road = usize::from(self.junction_ahead().is_some());
        let many = choices.len() + own_road;
        if many == 0 {
            return false;
        }
        self.ends_met += 1;
        let choice = SeededRng::new(self.id).fork(self.ends_met).next_u64() as usize % many;
        match choices.into_iter().nth(choice) {
            Some((onward, free)) => self.set_out(onward, free),
            None => self.come_to_edge(),
        }
    }

    /// Goes on along whichever road leads somebody who is going somewhere nearer to it. `None`
    /// for whoever is not.
    fn toward_goal(
        &mut self,
        ways: &[Way<'_>],
        straight: Option<&Way<'_>>,
        corner: Option<&Way<'_>>,
        stretches: &StreetMap,
    ) -> Option<bool> {
        let goal = self.ways.bound.as_ref().map(|bound| bound.at)?;
        let (from, _) = self.walker.place(&self.line)?;
        let here = self.frame.to_world(DVec3::new(from.0, 0.0, -from.1));
        self.ways.ends_at(here);
        self.ends_met += 1;
        let mut rng = SeededRng::new(self.id).fork(self.ends_met);
        let side = 1.0_f64.copysign(self.walker.side_m);
        let knows = |way: &Way<'_>| {
            let end = way.stretch.end(way.forward);
            f64::from(u8::from(end.is_some_and(|at| self.ways.knows_end(at))))
        };
        let of_way = |way: &Way<'_>| {
            let local = way.stretch.frame.to_local(goal);
            let side_m = way.stretch.side_m * side;
            way_m(&way.stretch.line, way.forward, side_m, (local.x, -local.z))
                + CAME_FROM_M * knows(way)
        };
        let mut choices: Vec<(f64, Onward, bool)> = Vec::new();
        if let Some(way) = straight {
            let across = corner.and_then(|way| way.near_stop());
            let crosses_m = if corner.is_some() { CROSSES_M } else { 0.0 };
            let onward = self.along(way, across);
            choices.push((of_way(way) + crosses_m, onward, corner.is_none()));
        }
        if let Some(way) = corner {
            choices.push((of_way(way), self.along(way, None), true));
        }
        if ways.is_empty() || self.on_path {
            choices.extend(self.joins(goal, stretches));
        }
        for (long_m, ..) in &mut choices {
            *long_m *= 1.0 + rng.range(-MISJUDGES, MISJUDGES);
        }
        let local = self.frame.to_local(goal);
        let goal_here = (local.x, -local.z);
        // Back along the other side of their own road.
        let (forward, side_m) = (!self.walker.forward, self.walker.side_m);
        let other_side_m = (self.junction_ahead().is_some())
            .then(|| way_m(&self.line, forward, side_m, goal_here) + OTHER_SIDE_M);
        let best = choices.into_iter().min_by(|a, b| a.0.total_cmp(&b.0));
        Some(match (best, other_side_m) {
            (Some((long_m, onward, free)), other_m) if other_m.is_none_or(|it| long_m <= it) => {
                self.set_out(onward, free)
            }
            (_, Some(_)) => self.come_to_edge(),
            _ => false,
        })
    }

    /// Other roads and paths near the end of one that leads on into none, with how long the way
    /// along each is to a goal, in metres.
    fn joins(&self, goal: DVec3, stretches: &StreetMap) -> Vec<(f64, Onward, bool)> {
        let Some((from, _)) = self.walker.place(&self.line) else {
            return Vec::new();
        };
        let here = self.frame.to_world(DVec3::new(from.0, 0.0, -from.1));
        let mut found = Vec::new();
        for (_, _, stretch) in stretches.by(Geodetic::from_ecef(here)) {
            let is_own = stretch.line == self.line && stretch.end(false) == self.start();
            let length_m = ow_traffic::length_of(&stretch.line);
            if is_own || length_m < JOINS_LEAST_M || self.races {
                continue;
            }
            let local = stretch.frame.to_local(here);
            let Some((along_m, right_m)) = beside(&stretch.line, (local.x, -local.z)) else {
                continue;
            };
            let off_m = (right_m.abs() - stretch.side_m).abs();
            if off_m > JOINS_WITHIN_M {
                continue;
            }
            for forward in [true, false] {
                let is_right = (right_m >= 0.0) == forward;
                let side = if is_right { 1.0 } else { -1.0 };
                let way = Way {
                    stretch,
                    forward,
                    turn_rad: 0.0,
                };
                let mut onward = self.along(&way, None);
                onward.walker.side_m = stretch.side_m * side;
                onward.walker.along_m = along_m;
                let Some(((east, north), _)) = onward.walker.place(&onward.line) else {
                    continue;
                };
                let to = stretch.frame.to_world(DVec3::new(east, 0.0, -north));
                // Nobody steps over to where the way ends at once, or across a road.
                let left_m = if forward { length_m - along_m } else { along_m };
                if left_m < JOINS_LEAST_M * 0.5 || !is_off_roads(stretches, here, to) {
                    continue;
                }
                let local = stretch.frame.to_local(goal);
                let end = stretch.end(forward);
                let known = end.is_some_and(|at| self.ways.knows_end(at));
                let back_m = if forward { along_m } else { length_m - along_m };
                let long_m = way_m(
                    &stretch.line,
                    forward,
                    onward.walker.side_m,
                    (local.x, -local.z),
                );
                let long_m = (long_m - back_m).max(0.0) + off_m;
                found.push((
                    long_m + CAME_FROM_M * f64::from(u8::from(known)),
                    onward,
                    true,
                ));
            }
        }
        found
    }

    /// Where the line they walk along starts, in Earth-centred metres.
    fn start(&self) -> Option<DVec3> {
        let (east, north) = *self.line.first()?;
        Some(self.frame.to_world(DVec3::new(east, 0.0, -north)))
    }

    /// The other roads that begin where the one they walk beside ends.
    fn ways_on<'a>(&self, stretches: &'a StreetMap) -> Vec<Way<'a>> {
        let side = 1.0_f64.copysign(self.walker.side_m);
        let end = if self.walker.forward {
            self.line.last()
        } else {
            self.line.first()
        };
        let (Some((east, north)), Some((_, heading_rad))) = (end, self.walker.place(&self.line))
        else {
            return Vec::new();
        };
        let end = self.frame.to_world(DVec3::new(*east, 0.0, -north));
        let mut ways = Vec::new();
        for (_, _, stretch) in stretches.by(Geodetic::from_ecef(end)) {
            let is_way = if stretch.kind == RoadKind::Path {
                // Paths are laid to the middle of the road they come to, but wide ones
                // lead on into each other.
                self.on_wide_path && stretch.is_wide_path()
            } else {
                // A race keeps off the roads.
                !self.races
            };
            if !is_way {
                continue;
            }
            for forward in [true, false] {
                let begins = stretch.end(!forward);
                if begins.is_none_or(|at| at.distance(end) > MEET_WITHIN_M) {
                    continue;
                }
                let Some((_, onward_rad)) = stretch.walker(forward, 1.0, 0.0).place(&stretch.line)
                else {
                    continue;
                };
                let turn_rad = wrap_angle(onward_rad - heading_rad) * side;
                // Straight back is the road they came by.
                if turn_rad.abs() < CORNER_RAD {
                    ways.push(Way {
                        stretch,
                        forward,
                        turn_rad,
                    });
                }
            }
        }
        ways
    }

    /// The walk along `way` on the side they are on, over the road that
    /// cars come by to `crosses`.
    fn along(&self, way: &Way<'_>, crosses: Option<Stop>) -> Onward {
        let side = 1.0_f64.copysign(self.walker.side_m);
        let mut walker = way.stretch.walker(way.forward, side, self.walker.speed_m_s);
        if self.races {
            walker.side_m = self.walker.side_m;
        }
        Onward {
            frame: way.stretch.frame,
            line: way.stretch.line.clone(),
            walker,
            stops: way.stretch.stops,
            on_wide_path: way.stretch.is_wide_path(),
            on_path: way.stretch.kind == RoadKind::Path,
            crosses,
        }
    }

    /// Sets out for where `onward` begins. Whoever is `free` to go has no
    /// road to cross on the way.
    fn set_out(&mut self, onward: Onward, free: bool) -> bool {
        let (Some((from, _)), Some(((east, north), _))) = (
            self.walker.place(&self.line),
            onward.walker.place(&onward.line),
        ) else {
            return false;
        };
        let at = onward.frame.to_world(DVec3::new(east, 0.0, -north));
        let to = self.frame.to_local(at);
        let mut crossing = ow_agents::Crossing::new(from, (to.x, -to.z));
        crossing.walking = free;
        self.on_pavement = free;
        self.onward = Some(onward);
        if free && crossing.length_m() < STEP_M {
            self.go_on();
        } else {
            self.crossing = Some(crossing);
        }
        true
    }

    /// Is on the other side of what they crossed: at the beginning of the
    /// next road, or back along their own.
    pub(super) fn go_on(&mut self) {
        match self.onward.take() {
            Some(onward) => {
                self.frame = onward.frame;
                self.line = onward.line;
                self.walker = onward.walker;
                self.stops = onward.stops;
                self.on_wide_path = onward.on_wide_path;
                self.on_path = onward.on_path;
            }
            None => self.walker.cross_over(),
        }
    }
}

/// How far along a line a place beside it is, and how far to the right of it, in metres. `None`
/// for one that is beside no part of it.
fn beside(line: &[(f64, f64)], (east, north): (f64, f64)) -> Option<(f64, f64)> {
    let mut gone_m = 0.0;
    let mut best: Option<(f64, f64)> = None;
    for pair in line.windows(2) {
        let [a, b] = pair else { continue };
        let way = (b.0 - a.0, b.1 - a.1);
        let long_m = hypot(way.0, way.1);
        if long_m <= 0.0 {
            continue;
        }
        let from = (east - a.0, north - a.1);
        let along_m = (from.0 * way.0 + from.1 * way.1) / long_m;
        let right_m = (from.0 * way.1 - from.1 * way.0) / long_m;
        let is_nearer = best.is_none_or(|(_, known_m)| right_m.abs() < known_m.abs());
        if (-0.5..=long_m + 0.5).contains(&along_m) && is_nearer {
            best = Some((gone_m + along_m.clamp(0.0, long_m), right_m));
        }
        gone_m += long_m;
    }
    best
}

impl Way<'_> {
    /// How cars come to the junction where it begins.
    fn near_stop(&self) -> Option<Stop> {
        if self.forward {
            self.stretch.stops.0
        } else {
            self.stretch.stops.1
        }
    }
}
