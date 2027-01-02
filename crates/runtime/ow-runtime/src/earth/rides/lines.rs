//! Which lines lead from one place to another, and where one changes between them.
//!
//! Where two lines meet follows from the lines alone, so it is worked out once. Only which of
//! those places is on the way is asked while somebody is guided.

use super::{Ride, Takes, level};
use crate::earth::guide::flat_distance_m;
use ow_built::Crossroads;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, wrap_angle};
use ow_traffic::{BusLine, corner_name};

/// How much longer a walk through the streets is than the straight line, as a share, and how
/// fast somebody walks, in metres per second.
const ROUND_CORNERS: f64 = 1.25;
const WALKS_M_S: f64 = 1.4;
/// The farthest somebody walks to a stop or from one, in metres.
const WALKS_TO_STOP_M: f64 = 1_200.0;
/// How fast a bus and a tram get on, stops and all, in metres per second, and how long
/// somebody waits for either, in seconds.
const BUS: (f64, f64) = (5.5, 90.0);
const TRAM: (f64, f64) = (11.0, 150.0);
/// A ride is named if the way takes less than this share of the time on foot, and no less than
/// so much is saved, in seconds.
const QUICKER: f64 = 0.8;
const SAVES_S: f64 = 180.0;
/// How much quicker a way with a change has to be than the best without one, in seconds, for
/// nobody likes to change.
const CHANGE_SAVES_S: f64 = 240.0;
/// How far from its line a stop of a bus is at most, and how far to one side of it a stop has
/// to be to belong to the buses of that side only, in metres.
const BY_LINE_M: f64 = 28.0;
const ON_A_SIDE_M: f64 = 3.0;
/// How far from a stop the corner is that it is named after, at most, in metres.
const NAMED_WITHIN_M: f64 = 110.0;
/// How far apart the places of a line are that are looked at for another line, in metres.
const LOOKS_EVERY_M: f64 = 50.0;
/// The farthest somebody walks from one line to another, and how far from where two lines meet
/// the stop to change at is at most, in metres.
const WALKS_BETWEEN_M: f64 = 250.0;
const CHANGES_WITHIN_M: f64 = 300.0;

/// What is known of buses and trams where a way begins.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Lines {
    buses: Vec<BusLine>,
    /// What the stations of the trams are called, where they are, and how far each is from the
    /// first along the line, in metres.
    trams: Vec<(String, Geodetic, f64)>,
    meets: Vec<Meet>,
}

/// One line: a bus line by its place among them, or the trams.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Bus(usize),
    Tram,
}

/// A place where two lines meet: how far along each it is, in metres, and where that is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Meet {
    lines: [Which; 2],
    along_m: [f64; 2],
    at: [Geodetic; 2],
}

/// A stop of a line: where it is, how far along the line and how far to the right of it as its
/// vehicles go onward, in metres.
struct Stop {
    at: Geodetic,
    along_m: f64,
    right_m: f64,
}

impl Stop {
    /// Whether those stop here who go this way along the line.
    fn is_for(&self, onward: bool) -> bool {
        let side = if onward { 1.0 } else { -1.0 };
        self.right_m * side > -ON_A_SIDE_M
    }
}

/// An end of a ride before it is named: where it is, how far along the line, in metres, and
/// whether a stop is known there.
#[derive(Debug, Clone, Copy)]
struct End {
    at: Geodetic,
    along_m: f64,
    is_known: bool,
}

/// A ride with one line before its stops are named.
#[derive(Debug, Clone, Copy)]
struct Leg {
    which: Which,
    onward: bool,
    on: End,
    off: End,
}

/// How long a walk takes somebody, in seconds.
fn walks_s(from: Geodetic, to: Geodetic) -> f64 {
    flat_distance_m(from, to) * ROUND_CORNERS / WALKS_M_S
}

/// The stop nearest a place, if one is near enough to walk.
fn nearest<'a>(stops: impl Iterator<Item = &'a Stop>, to: Geodetic) -> Option<&'a Stop> {
    stops
        .map(|stop| (flat_distance_m(stop.at, to), stop))
        .filter(|(away_m, _)| *away_m <= WALKS_TO_STOP_M)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, stop)| stop)
}

/// The longest a ride may take, in seconds, to be worth it to somebody who walks the same way
/// in so many seconds.
fn worth_s(on_foot_s: f64) -> f64 {
    (on_foot_s * QUICKER).min(on_foot_s - SAVES_S)
}

/// The places where two bus lines meet. Where they share a street that is where they come
/// together, where they are nearest and where they part.
fn meets_of(places: [usize; 2], [one, other]: [&BusLine; 2]) -> Vec<Meet> {
    let mut found = Vec::new();
    // The first, the nearest with how far apart the lines are there, and the last.
    let mut stretch: Option<(Meet, (Meet, f64), Meet)> = None;
    let mut ends = |stretch: Option<(Meet, (Meet, f64), Meet)>| {
        if let Some((first, (nearest, _), last)) = stretch {
            found.extend([first, nearest, last]);
        }
    };
    let steps = (one.length_m() / LOOKS_EVERY_M).ceil().max(1.0) as u32;
    for step in 0..=steps {
        let along_m = one.length_m() * f64::from(step) / f64::from(steps);
        let met = one.at(along_m).and_then(|(here, _)| {
            let (other_m, off_m) = other.beside(here);
            let (there, _) = other.at(other_m).filter(|_| off_m <= WALKS_BETWEEN_M)?;
            let meet = Meet {
                lines: places.map(Which::Bus),
                along_m: [along_m, other_m],
                at: [here, there].map(Geodetic::from_ecef),
            };
            Some((meet, off_m))
        });
        stretch = match (stretch.take(), met) {
            (Some((first, nearest, _)), Some(now)) => {
                let nearest = if now.1 < nearest.1 { now } else { nearest };
                Some((first, nearest, now.0))
            }
            (None, Some(now)) => Some((now.0, now, now.0)),
            (gone, None) => {
                ends(gone);
                None
            }
        };
    }
    ends(stretch);
    found.dedup();
    found
}

/// What a stop is called beside a street that runs a compass direction in radians: the corner it
/// is by, as its buses call it. Empty where there is none.
fn named_after(stop: Geodetic, runs_rad: f64, corners: &[&Crossroads]) -> String {
    let here = level(stop);
    let away = |corner: &Crossroads| {
        let at = Geodetic::from_degrees(corner.point.latitude_deg, corner.point.longitude_deg, 0.0);
        at.to_ecef().distance(here)
    };
    let near = corners
        .iter()
        .map(|corner| (away(corner), corner))
        .filter(|(away_m, _)| *away_m <= NAMED_WITHIN_M)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, corner)) = near else {
        return String::new();
    };
    let [one, other] = &corner.names;
    // How nearly a street runs the way the line does, either way along it.
    let off = |way_rad: f64| wrap_angle((way_rad - runs_rad) * 2.0).abs();
    if off(one.1) <= off(other.1) {
        corner_name(&one.0, &other.0)
    } else {
        corner_name(&other.0, &one.0)
    }
}

impl Lines {
    /// The bus lines, and what the stations of the trams are called and where they are, in their
    /// order along the line.
    pub fn new(buses: Vec<BusLine>, trams: Vec<(String, Geodetic)>) -> Self {
        let mut gone_m = 0.0;
        let mut last = None;
        let trams: Vec<(String, Geodetic, f64)> = trams
            .into_iter()
            .map(|(name, at)| {
                gone_m += last.map_or(0.0, |last| flat_distance_m(last, at));
                last = Some(at);
                (name, at, gone_m)
            })
            .collect();
        let mut meets = Vec::new();
        for (index, one) in buses.iter().enumerate() {
            for (after, other) in buses.iter().enumerate().skip(index + 1) {
                meets.extend(meets_of([index, after], [one, other]));
            }
            for (_, at, station_m) in &trams {
                let (along_m, off_m) = one.beside(level(*at));
                let there = one.at(along_m).filter(|_| off_m <= WALKS_BETWEEN_M);
                meets.extend(there.map(|(there, _)| Meet {
                    lines: [Which::Bus(index), Which::Tram],
                    along_m: [along_m, *station_m],
                    at: [Geodetic::from_ecef(there), *at],
                }));
            }
        }
        let turned: Vec<Meet> = meets
            .iter()
            .map(|meet| {
                let Meet { lines, along_m, at } = *meet;
                Meet {
                    lines: [lines[1], lines[0]],
                    along_m: [along_m[1], along_m[0]],
                    at: [at[1], at[0]],
                }
            })
            .collect();
        meets.extend(turned);
        Self {
            buses,
            trams,
            meets,
        }
    }

    /// Every line there is.
    fn all(&self) -> Vec<Which> {
        let buses = (0..self.buses.len()).map(Which::Bus);
        buses
            .chain((!self.trams.is_empty()).then_some(Which::Tram))
            .collect()
    }

    /// The stops of a line, of those of buses that are known.
    fn stops_on(&self, which: Which, stops: &[Geodetic]) -> Vec<Stop> {
        let Which::Bus(index) = which else {
            return self
                .trams
                .iter()
                .map(|(_, at, along_m)| Stop {
                    at: *at,
                    along_m: *along_m,
                    right_m: 0.0,
                })
                .collect();
        };
        let Some(line) = self.buses.get(index) else {
            return Vec::new();
        };
        let of = |stop: &Geodetic| {
            let at = level(*stop);
            let (along_m, off_m) = line.beside(at);
            if off_m > BY_LINE_M {
                return None;
            }
            let (on, way) = line.at(along_m)?;
            let right = way.cross(at.normalize_or(DVec3::ZERO));
            Some(Stop {
                at: *stop,
                along_m,
                right_m: (at - on).dot(right),
            })
        };
        stops.iter().filter_map(of).collect()
    }

    /// How fast those of a line get on, in metres per second, and how long one waits for them,
    /// in seconds.
    fn pace(which: Which) -> (f64, f64) {
        match which {
            Which::Bus(_) => BUS,
            Which::Tram => TRAM,
        }
    }

    /// The best stop to get on at for somebody at `from` who goes to so many metres along a
    /// line.
    fn gets_on(
        (which, onward): (Which, bool),
        known: &[Stop],
        from: Geodetic,
        to_m: f64,
    ) -> Option<End> {
        let takes_s = |stop: &Stop| {
            let ride_m = BusLine::left_m(onward, stop.along_m, to_m).abs();
            walks_s(from, stop.at) + ride_m / Self::pace(which).0
        };
        known
            .iter()
            .filter(|stop| stop.is_for(onward))
            .filter(|stop| flat_distance_m(from, stop.at) <= WALKS_TO_STOP_M)
            .min_by(|a, b| takes_s(a).total_cmp(&takes_s(b)))
            .map(End::of)
    }

    /// The best stop to get off at for somebody who goes to `target` and got on so many metres
    /// along a line.
    fn gets_off(
        &self,
        (which, onward): (Which, bool),
        known: &[Stop],
        from_m: f64,
        target: Geodetic,
    ) -> Option<End> {
        let ahead = known
            .iter()
            .filter(|stop| stop.is_for(onward))
            .filter(|stop| BusLine::left_m(onward, from_m, stop.along_m) > 0.0);
        if let Some(stop) = nearest(ahead, target) {
            return Some(End::of(stop));
        }
        // So far off no stop may be known yet. There will be one near where the line comes
        // nearest to the place.
        let Which::Bus(index) = which else {
            return None;
        };
        let line = self.buses.get(index)?;
        let (along_m, off_m) = line.beside(level(target));
        let (at, _) = line.at(along_m).filter(|_| off_m <= WALKS_TO_STOP_M)?;
        (BusLine::left_m(onward, from_m, along_m) > 0.0).then_some(End {
            at: Geodetic::from_ecef(at),
            along_m,
            is_known: false,
        })
    }

    /// The stop of a line to change at where it meets another, so many metres along it and at a
    /// place, or that place where no stop is known.
    fn changes_at(onward: bool, known: &[Stop], (along_m, at): (f64, Geodetic)) -> End {
        let away_m = |stop: &Stop| flat_distance_m(stop.at, at);
        known
            .iter()
            .filter(|stop| stop.is_for(onward) && away_m(stop) <= CHANGES_WITHIN_M)
            .min_by(|a, b| away_m(a).total_cmp(&away_m(b)))
            .map_or(
                End {
                    at,
                    along_m,
                    is_known: false,
                },
                End::of,
            )
    }

    /// The best way with one ride, and how long it takes, in seconds.
    fn direct(
        &self,
        known: &[(Which, Vec<Stop>)],
        (from, target): (Geodetic, Geodetic),
    ) -> Option<(f64, Vec<Leg>)> {
        let ways = known.iter().flat_map(|(which, stops)| {
            [true, false].into_iter().filter_map(move |onward| {
                let course = (*which, onward);
                // Where it comes nearest to the place settles where it is best to get on.
                let there_m = match *which {
                    Which::Bus(index) => self.buses.get(index)?.beside(level(target)).0,
                    Which::Tram => nearest(stops.iter(), target)?.along_m,
                };
                let on = Self::gets_on(course, stops, from, there_m)?;
                let off = self.gets_off(course, stops, on.along_m, target)?;
                let leg = Leg::new(course, on, off)?;
                let seconds = walks_s(from, on.at) + leg.takes_s() + walks_s(off.at, target);
                Some((seconds, vec![leg]))
            })
        });
        ways.min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The best way with two rides, each of which is worth it, and how long it takes, in
    /// seconds.
    fn with_a_change(
        &self,
        known: &[(Which, Vec<Stop>)],
        (from, target): (Geodetic, Geodetic),
    ) -> Option<(f64, Vec<Leg>)> {
        let stops_of = |which: Which| {
            let of = known.iter().find(|(known, _)| *known == which);
            of.map_or(&[][..], |(_, stops)| stops.as_slice())
        };
        // Lines nobody can get on at, or that go nowhere near the place, are soon left out.
        let (mut is_near_from, mut is_near_target) = (Vec::new(), Vec::new());
        for (which, stops) in known {
            let near = |to: Geodetic| nearest(stops.iter(), to).is_some();
            if near(from) {
                is_near_from.push(*which);
            }
            let passes = match *which {
                Which::Bus(index) => self
                    .buses
                    .get(index)
                    .is_some_and(|line| line.beside(level(target)).1 <= WALKS_TO_STOP_M),
                Which::Tram => near(target),
            };
            if passes {
                is_near_target.push(*which);
            }
        }
        let mut best: Option<(f64, Vec<Leg>)> = None;
        for meet in &self.meets {
            let [first, second] = meet.lines;
            if !is_near_from.contains(&first) || !is_near_target.contains(&second) {
                continue;
            }
            for (out, back) in [(true, true), (true, false), (false, true), (false, false)] {
                let way = || {
                    let (stops, course) = (stops_of(first), (first, out));
                    let off = Self::changes_at(out, stops, (meet.along_m[0], meet.at[0]));
                    let on = Self::gets_on(course, stops, from, off.along_m)?;
                    let one = Leg::new(course, on, off)?;
                    let (stops, course) = (stops_of(second), (second, back));
                    let on = Self::changes_at(back, stops, (meet.along_m[1], meet.at[1]));
                    let off = self.gets_off(course, stops, on.along_m, target)?;
                    let other = Leg::new(course, on, off)?;
                    let gets_there_s = walks_s(from, one.on.at) + one.takes_s();
                    if gets_there_s > worth_s(walks_s(from, one.off.at)) {
                        return None;
                    }
                    let then_s = walks_s(one.off.at, other.on.at)
                        + other.takes_s()
                        + walks_s(other.off.at, target);
                    if then_s > worth_s(walks_s(one.off.at, target)) {
                        return None;
                    }
                    Some((gets_there_s + then_s, vec![one, other]))
                };
                if let Some(way) = way()
                    && best.as_ref().is_none_or(|best| way.0 < best.0)
                {
                    best = Some(way);
                }
            }
        }
        best
    }

    /// What an end of a ride is called, or nothing where no stop is known.
    fn name(&self, which: Which, end: End, corners: &[&Crossroads]) -> String {
        match which {
            _ if !end.is_known => String::new(),
            Which::Tram => {
                let station = self.trams.iter().find(|(_, at, _)| *at == end.at);
                station.map_or_else(String::new, |(name, _, _)| name.clone())
            }
            Which::Bus(index) => {
                let on = self.buses.get(index).and_then(|line| line.at(end.along_m));
                on.map_or_else(String::new, |(at, way)| {
                    let way = LocalFrame::at_ecef(at).direction_to_local(way);
                    named_after(end.at, way.x.atan2(-way.z), corners)
                })
            }
        }
    }

    /// The bus or the tram that is a good way from one place to another, which takes so many
    /// seconds on foot, and what to change to. `stops` are the stops of buses that are known, and
    /// `corners` what they are named after.
    pub fn ride<'a>(
        &self,
        stops: &[Geodetic],
        corners: impl Iterator<Item = &'a Crossroads>,
        (from, target): (Geodetic, Geodetic),
        on_foot_s: f64,
    ) -> Option<Ride> {
        let most_s = worth_s(on_foot_s);
        if most_s <= 0.0 {
            return None;
        }
        let known: Vec<(Which, Vec<Stop>)> = self
            .all()
            .into_iter()
            .map(|which| (which, self.stops_on(which, stops)))
            .collect();
        let direct = self.direct(&known, (from, target));
        let least_s = direct.as_ref().map_or(f64::INFINITY, |way| way.0);
        let changing = self
            .with_a_change(&known, (from, target))
            .filter(|way| way.0 + CHANGE_SAVES_S <= least_s);
        let (seconds, legs) = changing.or(direct).filter(|way| way.0 <= most_s)?;
        let corners: Vec<&Crossroads> = corners.collect();
        // From the last back, so that each has what it is changed to.
        legs.into_iter().rev().fold(None, |then, leg| {
            let (takes, towards) = match leg.which {
                Which::Bus(index) => {
                    let line = self.buses.get(index)?;
                    (Takes::Bus(line.number), line.towards(leg.onward).to_owned())
                }
                Which::Tram => {
                    let end = if leg.onward {
                        self.trams.last()
                    } else {
                        self.trams.first()
                    };
                    (Takes::Tram, end?.0.clone())
                }
            };
            Some(Ride {
                takes,
                towards,
                from: (self.name(leg.which, leg.on, &corners), leg.on.at),
                to: (self.name(leg.which, leg.off, &corners), leg.off.at),
                seconds,
                then: then.map(Box::new),
            })
        })
    }

    /// Names the stops to get off at of a ride that was planned before they were known, for
    /// somebody on board.
    pub fn name_again<'a>(
        &self,
        ride: &mut Ride,
        stops: &[Geodetic],
        corners: impl Iterator<Item = &'a Crossroads>,
    ) {
        let Takes::Bus(number) = ride.takes else {
            return;
        };
        let line = self.buses.iter().position(|line| line.number == number);
        let Some(index) = line.filter(|_| ride.to.0.is_empty()) else {
            return;
        };
        let Some(line) = self.buses.get(index) else {
            return;
        };
        let onward = line.towards(true) == ride.towards;
        let known = self.stops_on(Which::Bus(index), stops);
        let there = (line.beside(level(ride.to.1)).0, ride.to.1);
        let end = Self::changes_at(onward, &known, there);
        let corners: Vec<&Crossroads> = corners.collect();
        ride.to = (self.name(Which::Bus(index), end, &corners), end.at);
    }
}

impl End {
    fn of(stop: &Stop) -> Self {
        Self {
            at: stop.at,
            along_m: stop.along_m,
            is_known: true,
        }
    }
}

impl Leg {
    /// A ride from one stop to another, if that is the way the line goes.
    fn new((which, onward): (Which, bool), on: End, off: End) -> Option<Self> {
        (BusLine::left_m(onward, on.along_m, off.along_m) > 0.0).then_some(Self {
            which,
            onward,
            on,
            off,
        })
    }

    /// How long the wait and the ride take, in seconds.
    fn takes_s(&self) -> f64 {
        let (speed_m_s, waits_s) = Lines::pace(self.which);
        waits_s + (self.off.along_m - self.on.along_m).abs() / speed_m_s
    }
}
