//! People going on along the next road.
//!
//! Where the road someone walks beside ends, they may turn the corner onto
//! the next one, or go straight on over the road across, as well as cross
//! their own and come back. Whoever comes to where a road is cut between
//! two tiles just walks on.

use super::super::traffic::Stop;
use super::streets::StreetMap;
use super::{Person, Stretch};
use ow_agents::Walker;
use ow_built::RoadKind;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, wrap_angle};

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
