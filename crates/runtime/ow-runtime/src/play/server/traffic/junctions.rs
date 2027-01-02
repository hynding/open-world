//! Where roads meet: the lights and stop lines there, who may go, and the
//! way a car takes round a corner.

use super::super::supply::Grid;
use super::director::{Directed, MOST_DIRECTED, Told};
use super::left_lanes::{End, lay_left_lanes};
use super::lefts::left_gap_s;
use super::timing::{LightsNow, Lit};
use super::{IN_THE_WAY_M, Lane, STANDING_M_S, Traffic, TrafficCar, Way};
use crate::play::GroundTiles;
use crate::play::lamps::{Shows, lamp_color};
use crate::spawn_replicated;
use ow_built::{BuiltTile, LeftLane, RoadMark, Ways};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, Quarter, TileId};
use ow_math::{DQuat, DVec3, Transform, Vec3, hypot};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_session::{Appearance, StandIn};
use ow_traffic::{
    Arm, Control, Lamp, Movement, RoadClass, SignalFaultRules, TrafficRules, controls, length_of,
    place_on,
};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// How far along a road its direction out of a junction is taken, in
/// metres.
const HEADING_AT_M: f64 = 6.0;
/// How much time a driver wants before the next car on a roundabout comes to where they
/// drive onto it, in seconds, and the least room, in metres.
const RING_GAP_S: f64 = 2.2;
const RING_NEAR_M: f64 = 6.5;
/// How far past that place a car on it is no longer in the way, in metres.
const RING_PAST_M: f64 = 5.0;
/// How far from the middle of the road round it a car on it is at most, in metres.
const RING_HALF_M: f64 = 4.0;
/// How long before they have to brake for it a driver decides whether to go on, in metres.
const RING_LOOKS_M: f64 = 4.0;
/// The share of the way it takes to stop that a driver must still have to do so.
const RING_COMMITS_SHARE: f64 = 0.6;
/// The share of the way round that a driver on it minds ahead of them.
const RING_AHEAD_SHARE: f64 = 0.6;
/// How hard those who go round are pulled outward, in metres per second squared.
const RING_PULL_M_S2: f64 = 2.0;
/// How far past the end of a way onto or off a roundabout a driver looks, in metres.
const RING_LOOK_PAST_M: f64 = 2.0;
/// Two places on a roundabout nearer than this are one, in metres.
const SAME_JOINT_M: f64 = 1.0;
/// The room for people to cross between a stop line and the road across,
/// in metres.
const CROSSWALK_M: f64 = 2.5;
/// How far before a junction a driver begins to mind it, in metres.
const MINDS_WITHIN_M: f64 = 80.0;
/// How long something stands within a junction before the others go on round it as they can, in
/// seconds: it may be they whom it waits for.
const STUCK_FROM_S: f64 = 8.0;
/// How much of its way through a junction a car has behind it when others no longer wait for it,
/// as a share, and how fast it has to go for that, in metres per second.
const OUT_OF_THE_WAY_SHARE: f64 = 0.6;
const LEAVES_FROM_M_S: f64 = 2.0;
/// How near the stop line a stopped driver's bumper is for them to count as
/// first in line, in metres.
const FIRST_WITHIN_M: f64 = 4.5;
/// How long somebody has waited at a sign when those who crawl along the main road and turn left
/// let them go first, in seconds, and how fast they go at most, in metres per second.
const LETS_IN_AFTER_S: f64 = 30.0;
const CRAWLS_M_S: f64 = 5.0;
/// How alike two compass directions are of cars on the same road.
const SAME_ROAD_COS: f64 = 0.9;
/// How far from the stop line a driver turning left decides whether there
/// is room to, in metres.
const DECIDES_AT_M: f64 = 15.0;
/// The speed below which a driver at a green light is only setting off, in
/// metres per second.
const SETTING_OFF_M_S: f64 = 1.0;
/// How long a driver giving way waits before they settle for the smallest
/// gap, in seconds.
const EAGER_AFTER_S: f64 = 30.0;
/// How long a driver stands at a red light before they turn right there, in seconds.
const STOPS_FOR_RED_S: f64 = 1.2;
/// The smallest gap on the main road a waiting driver takes, in seconds.
const GAP_LEAST_S: f64 = 2.5;
/// How far apart the places are at which a way round a corner is looked
/// along, in metres.
const LOOK_EVERY_M: f64 = 1.5;
/// How far past a corner a driver taking it looks, in metres.
const LOOK_PAST_M: f64 = 12.0;
/// More than straight up is ever out by when it is taken to be straight away
/// from the Earth's middle, in radians.
const UP_IS_OUT_BY: f64 = 0.004;
/// How far a car turning right round swings out, in metres.
const SWING_M: f64 = 7.0;
/// A change of direction greater than this is a corner, in radians.
const CORNER_FROM_RAD: f64 = 0.5;
/// One greater than this leads back.
const LEADS_BACK_RAD: f64 = 2.6;
/// A way from one lane to the next goes straight on if neither its line nor
/// either lane is off the others by more than this, in radians.
pub(super) const GOES_ON_RAD: f64 = 0.35;
/// How near a player's light must be to be put up, in metres, and how far
/// from every player it is taken down.
const LIGHT_WITHIN_M: (f64, f64) = (230.0, 300.0);
/// The width, height and depth of the pole of a traffic light, in metres. Its arm reaches
/// farther.
const LIGHT_SIZE_M: Vec3 = Vec3::new(0.4, 5.6, 0.4);
/// How far beyond the edge of the road a light stands, and how far past
/// the stop line, in metres.
const LIGHT_ASIDE_M: f64 = 0.8;
const LIGHT_PAST_M: f64 = 1.0;
/// How far back a light is moved at a time, in metres, and how many times at the most, where it
/// would stand on another street.
const LIGHT_BACK_STEP_M: f64 = 2.0;
const LIGHT_BACK_STEPS: u32 = 7;
/// How long before the cars have green again people on foot are told to set off no more, in
/// seconds. A street 12 m wide takes about nine to cross.
const WALK_ENDS_BEFORE_S: f64 = 10.0;
/// How thick a light's post is, in metres.
const POST_M: f32 = 0.24;

/// A road's end where it meets others.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::play::server) struct Stop {
    /// The junction's own number.
    pub(super) junction: u64,
    /// Its middle, in Earth-centred metres.
    middle: DVec3,
    /// The quarter its power comes from.
    quarter: Quarter,
    pub(super) control: Control,
    /// How far from the middle the stop line is, in metres.
    pub(super) back_m: f64,
    /// The roundabout it leads onto, if it does.
    pub(super) ring: Option<Ring>,
    /// Which ways cars may go on from it, and from where they turn left.
    pub(super) ways: Ways,
    pub(super) left: LeftLane,
    /// How far left of the middle of the road there is room for whoever waits there to turn
    /// left, in metres: those who come the other way go by beyond it.
    pub(super) faces_m: f64,
    /// How its lights are run, if it has any.
    pub(super) lit: Lit,
}

impl Stop {
    /// Whether its cars go first and do not stop.
    pub(super) fn goes_first(&self) -> bool {
        self.control == Control::Free
    }

    /// The middle of the junction, in Earth-centred metres.
    pub(super) fn middle(&self) -> DVec3 {
        self.middle
    }

    /// How the junction is run now: one whose lights are out or fail is one where everyone
    /// stops.
    pub(super) fn run(mut self, dark: &Dark) -> Self {
        if dark.is_at(&self) && matches!(self.control, Control::Lights(_)) {
            self.control = Control::AllStop;
        }
        if let Some(called) = dark.arrows.get(&self.junction) {
            self.lit.site.called = *called;
        }
        self
    }

    /// How far from the end of the road people cross it, in metres:
    /// between the stop line and the road across.
    pub(in crate::play::server) fn crosswalk_m(&self) -> f64 {
        self.back_m - CROSSWALK_M * 0.5
    }

    /// Whether there are lights here.
    pub(in crate::play::server) fn has_lights(&self) -> bool {
        matches!(self.control, Control::Lights(_))
    }
}

/// Which traffic lights do not run the junctions they stand at, and which show arrows.
#[derive(Debug, Clone, PartialEq, Default)]
pub(in crate::play::server) struct Dark {
    /// Where the power is out, and every one is dark.
    pub(super) grid: Grid,
    /// The junction whose lights fail, if any do, and how.
    fails: Option<(u64, SignalFaultRules)>,
    /// The junctions where somebody on foot directs the traffic, or is to.
    pub(super) directed: [Option<u64>; MOST_DIRECTED],
    /// The junctions where enough wait for an arrow, each with from which of its two streets.
    pub(super) arrows: BTreeMap<u64, [bool; 2]>,
}

impl Dark {
    /// Whether the lights do not run the junction of a stop.
    pub(in crate::play::server) fn is_at(&self, stop: &Stop) -> bool {
        !self.grid.is_on_in(stop.quarter)
            || self.directed.contains(&Some(stop.junction))
            || self
                .fails
                .is_some_and(|(junction, _)| junction == stop.junction)
    }
}

/// A traffic light: what it obeys and where it stands.
#[derive(Debug, Clone, Copy)]
pub(super) struct Light {
    stop: Stop,
    place: Geodetic,
    /// The compass direction it faces, in radians.
    heading_rad: f64,
    /// What is put up for it, with the lamp that is lit, if any is.
    shown: Option<(Entity, Option<BodyId>, Shows)>,
}

impl Light {
    /// What it shows at a moment. People may set off while the cars whose way they cross have
    /// red for long enough: those that come to this light, or, while these go, the ones of the
    /// road across.
    fn shows(&self, now: &LightsNow) -> Shows {
        let lamp = self.stop.lamp(now);
        let left_s = match lamp {
            Some(Lamp::Red) => self.stop.walk_left_s(now),
            Some(Lamp::Green) => self.stop.walk_beside_s(now),
            _ => None,
        };
        let walk = left_s.is_some_and(|left_s| left_s > WALK_ENDS_BEFORE_S);
        Shows::new(lamp, walk).with_arrow(self.stop.arrow(now))
    }
}

/// A roundabout, gone round against the clock as seen from above.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Ring {
    /// Its middle, in Earth-centred metres.
    middle: DVec3,
    /// How far from there the middle of the road round it is, in metres.
    pub(super) radius_m: f64,
}

impl Ring {
    pub(super) fn of(round: &ow_built::Round) -> Self {
        let (latitude, longitude) = (round.center.latitude_deg, round.center.longitude_deg);
        Self {
            middle: Geodetic::from_degrees(latitude, longitude, 0.0).to_ecef(),
            radius_m: f64::from(round.radius_m).max(1.0),
        }
    }

    /// How long the way once round is, in metres.
    fn length_m(&self) -> f64 {
        self.radius_m * TAU
    }

    /// The angle of a place round the middle, against the clock from east, in radians, and how
    /// far from the middle of the road it is, in metres, more being out.
    fn about(&self, at: DVec3) -> (f64, f64) {
        let local = LocalFrame::at_ecef(self.middle).to_local(at);
        let (east, north) = (local.x, -local.z);
        (north.atan2(east), hypot(east, north) - self.radius_m)
    }

    /// How far on round it `to` is from something at `from`, in metres, if that is on the
    /// road round it.
    fn on_to_m(&self, from: DVec3, to: DVec3) -> Option<f64> {
        let ((from_rad, out_m), (to_rad, _)) = (self.about(from), self.about(to));
        (out_m.abs() < RING_HALF_M).then(|| (to_rad - from_rad).rem_euclid(TAU) * self.radius_m)
    }

    /// How far on round it from `from` something is, in metres, if it is no more than
    /// `reach_m` from the way a car there takes and not behind it.
    pub(super) fn ahead_m(&self, from: DVec3, at: DVec3, reach_m: f64) -> Option<f64> {
        let ((from_rad, own_m), (at_rad, out_m)) = (self.about(from), self.about(at));
        let on_m = (at_rad - from_rad).rem_euclid(TAU) * self.radius_m;
        // One on its way onto it is out from the road still.
        let is_near = (out_m - own_m.clamp(-reach_m, reach_m)).abs() < reach_m;
        (is_near && on_m > 0.0 && on_m < self.length_m() * RING_AHEAD_SHARE).then_some(on_m)
    }

    /// How fast it is gone round, in metres per second.
    pub(super) fn speed_m_s(&self) -> f64 {
        (RING_PULL_M_S2 * self.radius_m).sqrt()
    }
}

/// One end of a road: the road's number in its tile and whether it is
/// the road's last point.
pub(in crate::play::server) type RoadEnd = (usize, bool);

/// How a class of road is drawn from the map, if cars drive on it.
pub(super) fn class_of(kind: ow_built::RoadKind) -> Option<RoadClass> {
    match kind {
        ow_built::RoadKind::Motorway => Some(RoadClass::Motorway),
        ow_built::RoadKind::Major => Some(RoadClass::Major),
        ow_built::RoadKind::Minor => Some(RoadClass::Minor),
        ow_built::RoadKind::Residential => Some(RoadClass::Street),
        _ => None,
    }
}

/// Finds where the roads of a tile meet and how each end there is run.
pub(in crate::play::server) fn stops_of(tile: &BuiltTile) -> BTreeMap<RoadEnd, Stop> {
    let quarter = Quarter::of(tile.id);
    // A place on the map to about a tenth of a metre. Roads that meet
    // share the very point.
    let key = |point: &ow_built::RoadPoint| {
        (
            (point.point.latitude_deg * 1.0e6).round() as i64,
            (point.point.longitude_deg * 1.0e6).round() as i64,
        )
    };
    /// Road ends that share a point.
    #[derive(Default)]
    struct Meeting {
        ends: Vec<End>,
        /// The widest road that goes straight through here, in metres.
        through_m: f64,
        /// The roundabout it is on, with how wide the road round it is, in metres.
        ring: Option<(Ring, f64)>,
    }
    let mut meetings: BTreeMap<(i64, i64), Meeting> = BTreeMap::new();
    for (number, road) in tile.roads.iter().enumerate() {
        let (Some(class), Some(first)) = (class_of(road.kind), road.points.first()) else {
            continue;
        };
        let place = |point: &ow_built::RoadPoint| {
            Geodetic::from_degrees(point.point.latitude_deg, point.point.longitude_deg, 0.0)
        };
        let frame = LocalFrame::at(place(first));
        let line: Vec<(f64, f64)> = road
            .points
            .iter()
            .map(|point| {
                let local = frame.to_local(place(point).to_ecef());
                (local.x, -local.z)
            })
            .collect();
        let length_m = length_of(&line);
        let last = road.points.len().saturating_sub(1);
        for (index, point) in road.points.iter().enumerate() {
            let meeting = meetings.entry(key(point)).or_default();
            if let Some(ring) = road.round.as_ref().map(Ring::of) {
                meeting.ring = Some((ring, f64::from(road.width_m)));
            }
            if index != 0 && index != last {
                meeting.through_m = meeting.through_m.max(f64::from(road.width_m));
                continue;
            }
            let at_end = index == last;
            let along_m = if at_end {
                (length_m - HEADING_AT_M).max(0.0)
            } else {
                HEADING_AT_M.min(length_m)
            };
            // Out of the junction: on from the first point, or back from
            // the last.
            let Some((_, heading_rad)) = place_on(&line, along_m, !at_end, 0.0) else {
                continue;
            };
            let is_one_way = road.goes_one_way();
            meeting.ends.push(End {
                end: (number, at_end),
                arm: Arm { heading_rad, class },
                width_m: f64::from(road.width_m),
                length_m,
                comes: !is_one_way || at_end,
                leaves: !is_one_way || !at_end,
            });
        }
    }
    let mut stops = BTreeMap::new();
    for ((latitude, longitude), mut meeting) in meetings {
        if meeting.ring.is_some() {
            // Whoever is on a roundabout has nothing to stop for.
            meeting.ends.retain(|end| {
                tile.roads
                    .get(end.end.0)
                    .is_some_and(|road| road.round.is_none())
            });
        }
        let arms: Vec<Arm> = meeting.ends.iter().map(|end| end.arm).collect();
        if arms.iter().all(|arm| arm.class == RoadClass::Motorway) {
            // Nobody stops on a motorway: ramps run into it.
            continue;
        }
        let ways: Vec<(bool, bool)> = (meeting.ends.iter())
            .map(|end| (end.comes, end.leaves))
            .collect();
        if meeting.ring.is_none() && meeting.through_m == 0.0 && nobody_crosses(&ways) {
            continue;
        }
        let run = if meeting.ring.is_some() {
            vec![Control::Round; arms.len()]
        } else if meeting.through_m > 0.0 {
            // A road that is not cut here goes first.
            vec![Control::GiveWay; arms.len()]
        } else if let Some(run) = controls(&arms) {
            run
        } else {
            continue;
        };
        let middle = Geodetic::from_degrees(latitude as f64 / 1.0e6, longitude as f64 / 1.0e6, 0.0)
            .to_ecef();
        let junction = ow_math::SeededRng::new(latitude as u64)
            .fork(longitude as u64)
            .next_u64();
        let mut met: Vec<Stop> = Vec::new();
        for (index, control) in run.iter().enumerate() {
            let widest_m = meeting
                .ends
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, end)| end.width_m)
                .fold(meeting.through_m, f64::max);
            let widest_m = meeting.ring.map_or(widest_m, |(_, wide_m)| wide_m);
            met.push(Stop {
                junction,
                middle,
                quarter,
                control: *control,
                back_m: widest_m * 0.5 + CROSSWALK_M,
                ring: meeting.ring.map(|(ring, _)| ring),
                ways: Ways::default(),
                left: LeftLane::Shared,
                faces_m: 0.0,
                lit: Lit::default(),
            });
        }
        if met.iter().any(Stop::has_lights) {
            let road = |number: usize| tile.roads.get(number);
            lay_left_lanes(&mut met, &meeting.ends, road, (tile.id, middle));
        }
        stops.extend(meeting.ends.iter().map(|end| end.end).zip(met));
    }
    stops
}

/// Whether no two cars can want the same road out of a place where roads
/// meet, by whether cars come to it and leave it along each. So it is where
/// a road divides into one for each way, and wherever cars come by one road
/// alone.
fn nobody_crosses(ways: &[(bool, bool)]) -> bool {
    let count = |wanted: (bool, bool)| ways.iter().filter(|way| **way == wanted).count();
    let (both, only_in, only_out) = (
        count((true, true)),
        count((true, false)),
        count((false, true)),
    );
    both + only_in <= 1 || (both, only_in, only_out) == (1, 1, 1)
}

/// What is painted at the ends of a tile's roads: a line wherever cars
/// stop, and bars to cross on where there are lights.
pub(crate) fn road_marks(tile: &BuiltTile) -> Vec<RoadMark> {
    stops_of(tile)
        .into_iter()
        .filter(|(_, stop)| stop.control != Control::Free)
        .map(|((road, at_end), stop)| RoadMark {
            road,
            at_end,
            back_m: stop.back_m,
            crossing: stop.has_lights(),
            gives_way: stop.control == Control::Round,
            ways: stop.ways,
            left: stop.left,
        })
        .collect()
}

/// Where the streets of a tile are, to ask whether something would stand on one.
pub(super) struct Roadway {
    /// Each straight piece: its ends, as longitude and latitude in degrees, and half the width
    /// of the road, in metres.
    pieces: Vec<([(f64, f64); 2], f64)>,
}

impl Roadway {
    pub(super) fn of(tile: &BuiltTile) -> Self {
        let roads = tile.roads.iter();
        let streets = roads.filter(|road| class_of(road.kind).is_some());
        let pieces = streets.flat_map(|road| {
            let half_m = f64::from(road.width_m) * 0.5;
            let at =
                |point: &ow_built::RoadPoint| (point.point.longitude_deg, point.point.latitude_deg);
            let pairs = road.points.windows(2);
            pairs.filter_map(move |pair| match pair {
                [a, b] => Some(([at(a), at(b)], half_m)),
                _ => None,
            })
        });
        Self {
            pieces: pieces.collect(),
        }
    }

    /// Whether a place is on one of them.
    fn has(&self, place: Geodetic) -> bool {
        let (east, north) = (
            place.longitude_rad.to_degrees(),
            place.latitude_rad.to_degrees(),
        );
        let north_m = ow_geo::MEAN_RADIUS_M.to_radians();
        let east_m = north_m * place.latitude_rad.cos();
        self.pieces.iter().any(|([a, b], half_m)| {
            let (beyond_east, beyond_north) = (half_m / east_m, half_m / north_m);
            if east < a.0.min(b.0) - beyond_east
                || east > a.0.max(b.0) + beyond_east
                || north < a.1.min(b.1) - beyond_north
                || north > a.1.max(b.1) + beyond_north
            {
                return false;
            }
            let metres = |at: &(f64, f64)| ((at.0 - east) * east_m, (at.1 - north) * north_m);
            let (from, to) = (metres(a), metres(b));
            let along = (to.0 - from.0, to.1 - from.1);
            let square = (along.0 * along.0 + along.1 * along.1).max(1e-9);
            let share = (-(from.0 * along.0 + from.1 * along.1) / square).clamp(0.0, 1.0);
            let off = (from.0 + along.0 * share, from.1 + along.1 * share);
            off.0 * off.0 + off.1 * off.1 < half_m * half_m
        })
    }
}

/// The light for cars coming to `stop` along `line`, if it has one. Where roads meet at a
/// slant the place for it beside its own road may be in the middle of another: then it stands
/// farther back, or on the left, and there is none where it could only stand on a street.
pub(super) fn light_for(
    stop: &Stop,
    frame: &LocalFrame,
    line: &[(f64, f64)],
    length_m: f64,
    forward: bool,
    width_m: f64,
    streets: &Roadway,
) -> Option<Light> {
    if !stop.has_lights() {
        return None;
    }
    let aside_m = width_m * 0.5 + LIGHT_ASIDE_M;
    let (place, heading) = [aside_m, -aside_m].into_iter().find_map(|side_m| {
        (0..=LIGHT_BACK_STEPS).find_map(|step| {
            let back_m = stop.back_m - LIGHT_PAST_M + f64::from(step) * LIGHT_BACK_STEP_M;
            let left_m = back_m.clamp(0.0, length_m);
            let along_m = if forward { length_m - left_m } else { left_m };
            let ((east, north), heading) = place_on(line, along_m, forward, side_m)?;
            let place = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
            (!streets.has(place)).then_some((place, heading))
        })
    })?;
    Some(Light {
        stop: *stop,
        place,
        heading_rad: heading + PI,
        shown: None,
    })
}

/// The way a car takes from the end of one lane to the start of another.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Turn {
    /// The junction it crosses, if the lane ended at one.
    pub(super) junction: Option<u64>,
    from: DVec3,
    by: DVec3,
    to: DVec3,
    /// The way's length and how far along it the car is, in metres.
    length_m: f64,
    pub(super) at_m: f64,
    /// How far it turns the car, in radians, either way.
    turned_rad: f64,
    /// How far the line from its start to its end is off the direction the
    /// car faces at either, in radians.
    skewed_rad: f64,
    /// How far right of the middle of the next lane it ends, in metres.
    pub(super) ends_aside_m: f64,
    /// How far past its end a driver looks for what is in the way, in metres.
    looks_past_m: f64,
}

impl Turn {
    /// The same way, onto or off a roundabout, where what is straight on past its end is
    /// not where the car goes.
    pub(super) fn of_a_ring(mut self) -> Self {
        self.looks_past_m = RING_LOOK_PAST_M;
        self
    }

    /// The way from one place and compass direction to another, which is
    /// `ends_aside_m` right of the middle of the lane there.
    pub(super) fn between(
        junction: Option<u64>,
        from: (Geodetic, f64),
        to: (Geodetic, f64),
        ends_aside_m: f64,
    ) -> Self {
        let frame = LocalFrame::at(from.0);
        let local = frame.to_local(to.0.to_ecef());
        let to_m = DVec3::new(local.x, 0.0, local.z);
        let ahead = |heading: f64| DVec3::new(heading.sin(), 0.0, -heading.cos());
        let (out, into) = (ahead(from.1), ahead(to.1));
        // The corner is where the line out meets the line in. Lines that
        // run nearly the same way are joined through the middle, and a
        // car turning right round swings out.
        let cross = out.x * into.z - out.z * into.x;
        let corner = if cross.abs() > 0.2 {
            let reach = (to_m.x * into.z - to_m.z * into.x) / cross;
            let back = (out.x * to_m.z - out.z * to_m.x) / cross;
            (reach > 0.0 && back > 0.0).then(|| out * reach)
        } else {
            None
        };
        let by_m = corner.unwrap_or_else(|| {
            if out.dot(into) < 0.0 {
                to_m * 0.5 + out * SWING_M
            } else {
                to_m * 0.5
            }
        });
        let mut turn = Self {
            junction,
            from: frame.origin,
            by: frame.to_world(by_m),
            to: frame.to_world(to_m),
            length_m: 0.0,
            at_m: 0.0,
            turned_rad: ow_math::wrap_angle(to.1 - from.1).abs(),
            skewed_rad: {
                let off = |heading: f64| ow_math::wrap_angle(to_m.x.atan2(-to_m.z) - heading).abs();
                off(from.1).max(off(to.1))
            },
            ends_aside_m,
            looks_past_m: LOOK_PAST_M,
        };
        turn.length_m = turn.measured_m();
        turn
    }

    /// How long the way is, in metres.
    fn measured_m(&self) -> f64 {
        const PIECES: u32 = 16;
        let share = |of: u32| f64::from(of) / f64::from(PIECES);
        (0..PIECES)
            .map(|piece| self.at(share(piece)).distance(self.at(share(piece + 1))))
            .sum::<f64>()
            .max(0.1)
    }

    /// Bends what is left of the way aside from somebody at `at`, in Earth-centred metres, by
    /// so many metres at the most, as long as it goes by them nearer than `clear_m` metres.
    pub(super) fn gives_room(&mut self, at: DVec3, clear_m: f64, by_m: f64) {
        const PIECES: u32 = 12;
        let frame = LocalFrame::at_ecef(at);
        let flat = |place: DVec3| {
            let place = frame.to_local(place);
            DVec3::new(place.x, 0.0, place.z)
        };
        let gone = (self.at_m / self.length_m).clamp(0.0, 1.0);
        let places = (0..=PIECES).map(|piece| {
            let share = gone + (1.0 - gone) * f64::from(piece) / f64::from(PIECES);
            flat(self.at(share))
        });
        let nearest = places.min_by(|one, other| one.length().total_cmp(&other.length()));
        let Some(nearest) = nearest.filter(|nearest| nearest.length() < clear_m) else {
            return;
        };
        // Whoever would go right over them cuts the corner, or keeps to the right.
        let (from, to) = (flat(self.from), flat(self.to));
        let short = (from + to) * 0.5 - flat(self.by);
        let way = to - from;
        let right = DVec3::new(-way.z, 0.0, way.x).normalize_or(DVec3::X);
        let aside = if self.is_corner() && short.length() > 1.0 {
            short.normalize_or(right)
        } else {
            nearest.normalize_or(right)
        };
        self.by = frame.to_world(frame.to_local(self.by) + aside * by_m);
        self.length_m = self.measured_m();
        self.at_m = gone * self.length_m;
    }

    /// The place a share of the way along, in Earth-centred metres.
    fn at(&self, share: f64) -> DVec3 {
        let left = 1.0 - share;
        self.from * (left * left) + self.by * (2.0 * left * share) + self.to * (share * share)
    }

    pub(super) fn length_m(&self) -> f64 {
        self.length_m
    }

    /// Whether the car is so far along it that nobody who crosses it has to wait any more.
    fn is_past_the_middle(&self) -> bool {
        self.at_m > self.length_m * OUT_OF_THE_WAY_SHARE
    }

    /// Whether it leads back the way the car came.
    pub(super) fn leads_back(&self) -> bool {
        self.turned_rad > LEADS_BACK_RAD
    }

    pub(super) fn is_corner(&self) -> bool {
        self.turned_rad > CORNER_FROM_RAD
    }

    /// Whether it carries straight on, so that what is ahead is seen and gone
    /// round as on a lane.
    pub(super) fn goes_on(&self) -> bool {
        self.skewed_rad < GOES_ON_RAD
    }

    /// Where the car is on its way, and the compass direction it faces.
    pub(super) fn place(&self) -> (Geodetic, f64) {
        let share = (self.at_m / self.length_m).clamp(0.0, 1.0);
        let place = Geodetic::from_ecef(self.at(share));
        let way = (self.by - self.from) * (1.0 - share) + (self.to - self.by) * share;
        let facing = LocalFrame::at(place).direction_to_local(way);
        (place, facing.x.atan2(-facing.z))
    }

    /// Whether nothing at any of these places, in Earth-centred metres, is in the
    /// way or close beyond its end.
    pub(super) fn is_clear(&self, places: impl IntoIterator<Item = DVec3>) -> bool {
        places.into_iter().all(|at| self.ahead_m(at).is_none())
    }

    /// How far on along the way something at `at` is, in metres, if it is
    /// in the way or close beyond its end.
    pub(super) fn ahead_m(&self, at: DVec3) -> Option<f64> {
        self.ahead_within_m(at, IN_THE_WAY_M)
    }

    /// The same for what is in the way only within so many metres of the line it takes.
    pub(super) fn ahead_within_m(&self, at: DVec3, within_m: f64) -> Option<f64> {
        let near = |place: DVec3| {
            // Straight up is nearly straight away from the Earth's middle.
            // What is too far off however that errs needs no frame.
            let way = at - place;
            let up_m = way.dot(place.normalize_or(DVec3::Y));
            let flat_m = (way.length_squared() - up_m * up_m).max(0.0).sqrt();
            if flat_m - way.length() * UP_IS_OUT_BY > within_m {
                return false;
            }
            // Heights differ on a slope, and the way is drawn flat.
            let away = LocalFrame::at_ecef(place).to_local(at);
            hypot(away.x, away.z) < within_m
        };
        let past = (self.to - self.by).normalize_or(DVec3::ZERO);
        let mut on_m = LOOK_EVERY_M;
        while self.at_m + on_m <= self.length_m + self.looks_past_m {
            let along_m = self.at_m + on_m;
            let place = if along_m <= self.length_m {
                self.at(along_m / self.length_m)
            } else {
                self.to + past * (along_m - self.length_m)
            };
            if near(place) {
                return Some(on_m);
            }
            on_m += LOOK_EVERY_M;
        }
        None
    }
}

/// A car coming up to a junction.
#[derive(Debug, Clone, Copy)]
struct Coming {
    id: u64,
    control: Control,
    /// The compass direction it comes in, in radians.
    heading_rad: f64,
    /// How it goes through the junction, once its driver knows.
    goes: Option<Movement>,
    /// Whether there is no room for it beyond the junction, so that it lets others go.
    has_no_room: bool,
    /// How far its front bumper is from the stop line, in metres.
    front_m: f64,
    speed_m_s: f64,
    waited_s: f64,
}

/// Who is at and near every junction this tick.
#[derive(Debug, Default)]
pub(super) struct Junctions {
    coming: BTreeMap<u64, Vec<Coming>>,
    /// The cars crossing, or let go to cross.
    crossing: BTreeMap<u64, Vec<Crossing>>,
    /// The cars on roundabouts, or on the way onto one.
    going_round: Vec<GoingRound>,
    /// Those where somebody on foot directs the traffic.
    pub(super) directed: Vec<Directed>,
}

/// A car that crosses a junction, or has been let go to.
#[derive(Debug, Clone, Copy)]
pub(super) struct Crossing {
    id: u64,
    control: Control,
    pub(super) goes: Option<Movement>,
    /// Whether it stands in the junction.
    pub(super) stands: bool,
    /// Whether it turns left and is past the place where it would wait.
    turns_in: bool,
}

/// Whether two cars are in each other's way in a junction. One whose way is not known is in
/// everybody's.
fn in_each_others_way(one: Option<Movement>, other: Option<Movement>) -> bool {
    match (one, other) {
        (Some(one), Some(other)) => one.conflicts(&other),
        _ => true,
    }
}

/// A car on a roundabout.
#[derive(Debug, Clone, Copy)]
struct GoingRound {
    id: u64,
    /// Where it is, in Earth-centred metres.
    at: DVec3,
    speed_m_s: f64,
    /// Where it leaves the roundabout, in the same way, if it does so next.
    leaves: Option<DVec3>,
}

impl TrafficCar {
    /// How it goes through the junction at the end of its lane, once its driver knows.
    fn goes_by(&self, lanes: &BTreeMap<TileId, Vec<Lane>>) -> Option<Movement> {
        let (tile, number) = self.next?;
        let next = lanes.get(&tile)?.get(number)?;
        let (_, to_rad) = next.place(next.entry_m(), 0.0)?;
        Some(Movement {
            from_rad: self.heading_rad,
            to_rad,
        })
    }

    /// Whether it turns left and has gone past the place where it waits for those who come.
    fn turns_in(&self) -> bool {
        self.turn
            .zip(self.waits_at_m)
            .is_some_and(|(turn, waits_at_m)| turn.at_m > waits_at_m + 0.5)
            && (self.goes).is_some_and(|goes| is_left(goes.from_rad, goes.to_rad))
    }
}

impl Junctions {
    /// Notes where the cars are. `dark` is whether the lights are out.
    pub(super) fn of(
        cars: &[TrafficCar],
        lanes: &BTreeMap<TileId, Vec<Lane>>,
        dark: &Dark,
    ) -> Self {
        let mut found = Self::default();
        let lane_of = |(tile, number): (TileId, usize)| lanes.get(&tile)?.get(number);
        for car in cars.iter().filter(|car| !car.is_off_the_lanes()) {
            if let Some(lane) = lane_of((car.tile, car.lane)).filter(|lane| lane.ring.is_some()) {
                let goes_off = car
                    .next
                    .and_then(lane_of)
                    .is_some_and(|next| next.ring.is_none());
                found.going_round.push(GoingRound {
                    id: car.id,
                    at: car.place.to_ecef(),
                    speed_m_s: car.driver.speed_m_s,
                    leaves: goes_off.then_some(lane.ends),
                });
            }
            if car.turn.is_some() {
                let is_out = car.turn.is_some_and(|turn| turn.is_past_the_middle())
                    && car.driver.speed_m_s > LEAVES_FROM_M_S;
                let stop = car.came_by;
                if let Some(stop) = stop.filter(|_| !is_out && car.stuck_s < STUCK_FROM_S) {
                    let crossing = Crossing {
                        id: car.id,
                        control: stop.run(dark).control,
                        goes: car.goes,
                        stands: car.driver.speed_m_s < STANDING_M_S,
                        turns_in: car.turns_in(),
                    };
                    found.crosses(stop.junction, crossing);
                }
                continue;
            }
            let Some((lane, stop)) = lanes
                .get(&car.tile)
                .and_then(|list| list.get(car.lane))
                .and_then(|lane| Some((lane, lane.stop?)))
            else {
                continue;
            };
            let stop = stop.run(dark);
            if car.let_go {
                if car.stuck_s >= STUCK_FROM_S {
                    // It cannot get in. Nobody waits for it, or nobody would ever go.
                    continue;
                }
                found.let_go(&stop, car.id, car.goes_by(lanes));
            }
            let left_m = lane.left_m(car.driver.along_m);
            if left_m < MINDS_WITHIN_M && car.wreck_s.is_none() && !car.at_stop() {
                found.coming.entry(stop.junction).or_default().push(Coming {
                    id: car.id,
                    control: stop.control,
                    heading_rad: car.heading_rad,
                    goes: car.goes_by(lanes),
                    has_no_room: car.has_no_room,
                    front_m: left_m - car.half_m.1,
                    speed_m_s: car.driver.speed_m_s,
                    waited_s: car.waited_s,
                });
            }
        }
        found
    }

    /// Whether anyone is crossing a junction in the way of the car `id`, which `goes` so.
    fn is_taken(&self, junction: u64, id: u64, goes: Option<Movement>) -> bool {
        let crossing = self.crossing.get(&junction).into_iter().flatten();
        crossing
            .filter(|other| other.id != id)
            .any(|other| in_each_others_way(goes, other.goes))
    }

    /// Notes that a car has been let go, so that nobody else is.
    pub(super) fn let_go(&mut self, stop: &Stop, id: u64, goes: Option<Movement>) {
        self.crosses(
            stop.junction,
            Crossing {
                id,
                control: stop.control,
                goes,
                stands: false,
                turns_in: false,
            },
        );
    }

    /// Notes a car that crosses a junction.
    fn crosses(&mut self, junction: u64, car: Crossing) {
        self.crossing.entry(junction).or_default().push(car);
    }

    /// Those who cross a junction, or are let go to.
    pub(super) fn crossing_of(&self, junction: u64) -> impl Iterator<Item = &Crossing> {
        self.crossing.get(&junction).into_iter().flatten()
    }

    /// Whether somebody who came the other way still crosses where the car `id` turns left, which
    /// `goes` so from `stop`.
    pub(super) fn comes_across(&self, stop: &Stop, id: u64, goes: Movement) -> bool {
        self.crossing_of(stop.junction).any(|other| {
            other.id != id
                && other.control == stop.control
                && other.goes.is_some_and(|its| {
                    (its.from_rad - goes.from_rad).cos() < 0.0
                        && !is_left(its.from_rad, its.to_rad)
                        && its.conflicts(&goes)
                })
        })
    }

    /// Whether someone from the road across is still crossing a junction with lights, or
    /// somebody who has begun to turn left across the way that `goes` leads.
    fn is_not_clear(&self, stop: &Stop, goes: Movement) -> bool {
        self.crossing_of(stop.junction).any(|other| {
            other.control != stop.control
                || (other.turns_in && in_each_others_way(Some(goes), other.goes))
        })
    }

    /// Whether a car coming to `stop` in the direction `heading_rad` may
    /// turn left across those who come the other way. `ending` is whether
    /// the light is about to be red, when those who stand will stay.
    pub(super) fn may_turn_left(
        &self,
        stop: &Stop,
        heading_rad: f64,
        gap_s: f64,
        ending: bool,
    ) -> bool {
        !self
            .coming
            .get(&stop.junction)
            .map(Vec::as_slice)
            .unwrap_or_default()
            .iter()
            .any(|other| {
                let standing = other.speed_m_s <= STANDING_M_S;
                other.control == stop.control
                    && !other.has_no_room
                    && (other.heading_rad - heading_rad).cos() < 0.0
                    && !other
                        .goes
                        .is_some_and(|goes| is_left(goes.from_rad, goes.to_rad))
                    && if standing {
                        !ending && other.front_m < DECIDES_AT_M
                    } else {
                        other.front_m < (other.speed_m_s * gap_s).max(DECIDES_AT_M)
                    }
            })
    }

    /// Whether somebody who has begun to turn left from the other way goes into the road that
    /// `goes` leads to as well. Whoever turns right into it lets them get round first.
    fn turns_in_before(&self, stop: &Stop, goes: Movement) -> bool {
        self.crossing_of(stop.junction).any(|other| {
            other.turns_in
                && !other.stands
                && other.goes.is_some_and(|its| {
                    its.conflicts(&goes) && (its.to_rad - goes.to_rad).cos() > SAME_ROAD_COS
                })
        })
    }

    /// Whether the car `id`, which `goes` from the main road and crawls in a queue, lets somebody
    /// go first who has waited long at a sign, and who has nobody else to wait for.
    fn lets_in(&self, stop: &Stop, id: u64, goes: Movement) -> bool {
        let coming = self.coming.get(&stop.junction).into_iter().flatten();
        let has_waited = |other: &&Coming| {
            other.control == Control::GiveWay
                && other.waited_s > LETS_IN_AFTER_S
                && !other.has_no_room
                && in_each_others_way(Some(goes), other.goes)
        };
        let goes_by = |waits: &Coming| {
            self.coming
                .get(&stop.junction)
                .into_iter()
                .flatten()
                .any(|other| {
                    let crawls = other.speed_m_s < CRAWLS_M_S
                        && (other.heading_rad - goes.from_rad).cos() > SAME_ROAD_COS;
                    other.id != id
                        && other.control == Control::Free
                        && !crawls
                        && other.speed_m_s > STANDING_M_S
                        && other.front_m < other.speed_m_s * GAP_LEAST_S
                        && in_each_others_way(waits.goes, other.goes)
                })
        };
        let is_let_in = |other: &Crossing| {
            other.control == Control::GiveWay
                && !other.stands
                && in_each_others_way(Some(goes), other.goes)
        };
        self.crossing_of(stop.junction).any(is_let_in)
            || coming.filter(has_waited).any(|waits| !goes_by(waits))
    }

    /// Whether a player drives up to a junction who will be there within `gap_s` seconds.
    fn player_comes(stop: &Stop, gap_s: f64, players: &[(DVec3, f64)]) -> bool {
        // A player is minded wherever they are going.
        let frame = LocalFrame::at_ecef(stop.middle);
        players.iter().any(|(at, speed_m_s)| {
            let from_middle = frame.to_local(*at);
            let away_m = (hypot(from_middle.x, from_middle.z) - stop.back_m).max(0.0);
            *speed_m_s > STANDING_M_S && away_m < speed_m_s * gap_s
        })
    }

    /// Whether a car that has stopped at a red light may turn right: nobody is in the
    /// junction, and nobody comes along the road across.
    fn may_turn_right(
        &self,
        stop: &Stop,
        (id, goes): (u64, Option<Movement>),
        gap_s: f64,
        players: &[(DVec3, f64)],
        now: &LightsNow,
    ) -> bool {
        let coming = self.coming.get(&stop.junction).into_iter().flatten();
        // Those from the other way may have an arrow to turn left while it is red here.
        let lefts_go = stop.lefts_go(now);
        let mut across = coming.filter(|other| {
            (other.control != stop.control || lefts_go) && in_each_others_way(goes, other.goes)
        });
        !self.is_taken(stop.junction, id, goes)
            && !Self::player_comes(stop, gap_s, players)
            && !across.any(|other| {
                other.speed_m_s > STANDING_M_S
                    && other.front_m < (other.speed_m_s * gap_s).max(DECIDES_AT_M)
            })
    }

    /// Whether the car `id` may drive onto the roundabout that `stop` leads onto: nobody on
    /// it comes round to there soon, or is right there. Whoever leaves before is not minded.
    fn may_go_round(&self, stop: &Stop, id: u64, players: &[(DVec3, f64)]) -> bool {
        let Some(ring) = stop.ring else {
            return true;
        };
        let is_clear = |at: DVec3, speed_m_s: f64, leaves: Option<DVec3>| {
            let Some(to_here_m) = ring.on_to_m(at, stop.middle) else {
                return true;
            };
            let past_m = ring.length_m() - to_here_m;
            if past_m < RING_PAST_M {
                return false;
            }
            let goes_off = leaves
                .and_then(|leaves| ring.on_to_m(at, leaves))
                .is_some_and(|off_m| off_m < to_here_m + SAME_JOINT_M);
            goes_off || to_here_m > (speed_m_s * RING_GAP_S).max(RING_NEAR_M)
        };
        let others = self.going_round.iter().filter(|other| other.id != id);
        others
            .into_iter()
            .all(|other| is_clear(other.at, other.speed_m_s, other.leaves))
            && players
                .iter()
                .all(|(at, speed_m_s)| is_clear(*at, *speed_m_s, None))
    }

    /// Whether a car that has stopped at a sign may go when its driver wants `gap_s` seconds
    /// clear on the main road. `players` are the places of what players are driving, in
    /// Earth-centred metres, with how fast each goes in metres per second.
    pub(super) fn may_go(
        &self,
        stop: &Stop,
        (id, goes): (u64, Option<Movement>),
        waited_s: f64,
        gap_s: f64,
        players: &[(DVec3, f64)],
    ) -> bool {
        if self.is_taken(stop.junction, id, goes) {
            return false;
        }
        let eager = (waited_s / EAGER_AFTER_S).clamp(0.0, 1.0);
        let wanted_s = gap_s.max(GAP_LEAST_S);
        let gap_s = wanted_s + (GAP_LEAST_S - wanted_s) * eager;
        if Self::player_comes(stop, gap_s, players) {
            return false;
        }
        let coming = self
            .coming
            .get(&stop.junction)
            .map(Vec::as_slice)
            .unwrap_or_default();
        !coming.iter().any(|other| {
            if other.id == id || !in_each_others_way(goes, other.goes) {
                return false;
            }
            match other.control {
                Control::Free => {
                    other.speed_m_s > STANDING_M_S && other.front_m < other.speed_m_s * gap_s
                }
                // Whoever came first, and of two who came at once the
                // one with the lower number.
                Control::AllStop => {
                    !other.has_no_room
                        && (other.waited_s > waited_s
                            || (other.waited_s == waited_s && other.id < id))
                }
                Control::GiveWay | Control::Lights(_) | Control::Round => false,
            }
        })
    }
}

/// What a driver coming to a junction does about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Order {
    /// Drive on.
    Go,
    /// Stop at the line.
    Stop,
    /// They had stopped, and it is their turn.
    LetGo,
}

/// What the driver of a car does whose bumper is `front_m` from a stop
/// line, and who `goes` on from there so.
#[allow(clippy::too_many_arguments)]
pub(super) fn order(
    car: &TrafficCar,
    stop: &Stop,
    front_m: f64,
    goes: Movement,
    now: &LightsNow,
    junctions: &Junctions,
    players: &[(DVec3, f64)],
) -> Order {
    let rules = &now.rules;
    let way = Way::of(ow_math::wrap_angle(goes.to_rad - goes.from_rad));
    if rules.junctions <= 0.0 || car.let_go || front_m > MINDS_WITHIN_M {
        return Order::Go;
    }
    let directed = junctions.directed.iter();
    let directed = directed.filter(|it| it.junction == stop.junction);
    if let Some(told) = directed.filter_map(|it| it.tells(car.heading_rad)).next() {
        let to_stop_m = car.driver.speed_m_s.powi(2) / (2.0 * rules.braking_m_s2.max(0.1));
        let can_stop = front_m > to_stop_m * RING_COMMITS_SHARE && front_m > 0.0;
        return match told {
            Told::Waits if can_stop => Order::Stop,
            Told::Waits => Order::Go,
            // They turn left after those who come the other way.
            Told::Goes
                if way == Way::Left
                    && front_m > 0.0
                    && !junctions.may_turn_left(
                        stop,
                        car.heading_rad,
                        rules.gap_wanted_s,
                        false,
                    ) =>
            {
                Order::Stop
            }
            Told::Goes => Order::Go,
        };
    }
    let left = way == Way::Left;
    let who = (car.id, Some(goes));
    // The careful wait for more room than others.
    let gap_s = rules.gap_wanted_s * car.driver.manner.headway;
    // Someone turning left lets those who come the other way go first. The first of them waits
    // for that out in the junction, the next one at the line.
    let blocked = |ending: bool| {
        left && front_m > 0.0
            && front_m < DECIDES_AT_M
            && (ending || junctions.left_waits(stop, car.heading_rad))
            && !junctions.may_turn_left(stop, car.heading_rad, left_gap_s(gap_s), ending)
    };
    let to_stop_m = car.driver.speed_m_s.powi(2) / (2.0 * rules.braking_m_s2.max(0.1));
    let can_stop = front_m > to_stop_m * RING_COMMITS_SHARE && front_m > 0.0;
    let lets_round = way == Way::Right
        && can_stop
        && front_m < DECIDES_AT_M
        && junctions.turns_in_before(stop, goes);
    let lets_in = left
        && can_stop
        && front_m < FIRST_WITHIN_M
        && car.driver.speed_m_s < CRAWLS_M_S
        && junctions.lets_in(stop, car.id, goes);
    match stop.control {
        Control::Free if blocked(false) || lets_round || lets_in => Order::Stop,
        Control::Free => Order::Go,
        Control::Lights(_) => {
            let lamp = stop.lamp_for(left, now).unwrap_or(Lamp::Red);
            // Nobody comes the other way while the arrow is green.
            let has_arrow = left && stop.arrow(now) == Some(Lamp::Green);
            let blocked = |ending: bool| !has_arrow && blocked(ending);
            let speed_m_s = car.driver.speed_m_s;
            let waited_to_turn =
                left && lamp == Lamp::Yellow && front_m < FIRST_WITHIN_M && !blocked(true);
            let stops = rules.stops_for(lamp, speed_m_s, front_m) && !waited_to_turn;
            let waits = lamp == Lamp::Green
                && front_m > 0.0
                && speed_m_s < SETTING_OFF_M_S
                && junctions.is_not_clear(stop, goes);
            let turns_on_red = way == Way::Right
                && lamp == Lamp::Red
                && rules.right_on_red > 0.5
                && car.waited_s >= STOPS_FOR_RED_S
                && is_first(car, front_m)
                && junctions.may_turn_right(stop, who, gap_s, players, now);
            if turns_on_red {
                Order::LetGo
            } else if stops || waits || (lamp == Lamp::Green && (blocked(false) || lets_round)) {
                Order::Stop
            } else {
                Order::Go
            }
        }
        Control::Round => {
            // One who can no longer stop with ease goes on.
            let speed_m_s = car.driver.speed_m_s;
            let to_stop_m = speed_m_s * speed_m_s / (2.0 * rules.braking_m_s2.max(0.1));
            let is_past = front_m < to_stop_m * RING_COMMITS_SHARE;
            if front_m > RING_LOOKS_M + to_stop_m || is_past {
                Order::Go
            } else if !junctions.may_go_round(stop, car.id, players) {
                Order::Stop
            } else if car.waited_s > 0.0 {
                Order::LetGo
            } else {
                Order::Go
            }
        }
        Control::GiveWay | Control::AllStop => {
            if car.waited_s > 0.0 && junctions.may_go(stop, who, car.waited_s, gap_s, players) {
                Order::LetGo
            } else {
                Order::Stop
            }
        }
    }
}

/// Whether a car has stopped first in line at a sign.
pub(super) fn is_first(car: &TrafficCar, front_m: f64) -> bool {
    car.driver.speed_m_s < STANDING_M_S && front_m < FIRST_WITHIN_M
}

/// The speed to hold `left_m` before a corner taken at `corner_m_s`, in
/// metres per second.
pub(super) fn before_corner_m_s(left_m: f64, corner_m_s: f64, rules: &TrafficRules) -> f64 {
    let braking = rules.braking_m_s2.max(0.1) * 0.6;
    (corner_m_s * corner_m_s + 2.0 * braking * left_m.max(0.0)).sqrt()
}

/// Whether going from one compass direction to another is a corner.
pub(super) fn is_corner(from_rad: f64, to_rad: f64) -> bool {
    ow_math::wrap_angle(to_rad - from_rad).abs() > CORNER_FROM_RAD
}

/// Whether going from one compass direction to another is a turn to the
/// left.
pub(super) fn is_left(from_rad: f64, to_rad: f64) -> bool {
    ow_math::wrap_angle(to_rad - from_rad) < -CORNER_FROM_RAD
}

impl Traffic {
    /// Has the lights of a junction fail from now on, or those that did work again.
    pub(in crate::play::server) fn lights_fail_at(
        &mut self,
        fails: Option<(u64, SignalFaultRules)>,
    ) {
        self.dark.fails = fails;
    }

    /// The junction with lights that is nearest to one of some places in Earth-centred metres,
    /// at most so many metres off: its number and where it is.
    pub(in crate::play::server) fn lights_near(
        &self,
        players: &[DVec3],
        within_m: f64,
    ) -> Option<(u64, Geodetic)> {
        let lights = self.lights.values().flatten();
        lights
            .filter(|light| light.shown.is_some())
            .map(|light| {
                let at = light.place.to_ecef();
                let away_m = players.iter().map(|player| player.distance(at));
                (away_m.fold(f64::INFINITY, f64::min), light)
            })
            .filter(|(away_m, _)| *away_m <= within_m)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, light)| (light.stop.junction, light.place))
    }

    /// Puts up the lights near `players`, takes down those far from all
    /// of them, and has every one show what it should.
    pub(super) fn step_lights(
        &mut self,
        players: &[DVec3],
        seconds: f64,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let (rules, now) = (self.rules, self.lights_at(seconds));
        let with_bodies = physics.capabilities().collisions;
        let mut up = 0;
        for light in self.lights.values_mut().flatten() {
            let at = light.place.to_ecef();
            let away_m = players
                .iter()
                .map(|player| player.distance(at))
                .fold(f64::MAX, f64::min);
            let is_directed = self.dark.directed.contains(&Some(light.stop.junction));
            let arrow = light.stop.arrow(&now).map(|_| Lamp::Red);
            let shows = if is_directed || !self.dark.grid.is_on_in(light.stop.quarter) {
                Shows::default().with_arrow(arrow)
            } else if let Some((_, faults)) =
                self.dark.fails.filter(|_| self.dark.is_at(&light.stop))
            {
                Shows::new(faults.flashes(seconds), false).with_arrow(arrow)
            } else {
                light.shows(&now)
            };
            match &mut light.shown {
                Some(_) if away_m > LIGHT_WITHIN_M.1 || rules.junctions <= 0.0 => {
                    take_down(light, world, physics);
                }
                Some((entity, _, showing)) => {
                    up += 1;
                    if *showing != shows {
                        *showing = shows;
                        if let Some(Appearance::Figure { color, .. }) =
                            world.get_mut::<Appearance>(*entity)
                        {
                            *color = lamp_color(shows);
                        }
                    }
                }
                None if away_m <= LIGHT_WITHIN_M.0 && rules.junctions > 0.0 => {
                    let Some(height_m) =
                        ground.height_m(light.place.latitude_rad, light.place.longitude_rad)
                    else {
                        continue;
                    };
                    let half_m = LIGHT_SIZE_M.y * 0.5;
                    let frame = LocalFrame::at(Geodetic::new(
                        light.place.latitude_rad,
                        light.place.longitude_rad,
                        height_m + f64::from(half_m),
                    ));
                    let turned = frame.orientation() * DQuat::from_rotation_y(-light.heading_rad);
                    let transform =
                        Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
                    let body = if with_bodies {
                        post_body(physics, transform, half_m)
                    } else {
                        None
                    };
                    let (entity, _) = spawn_replicated(
                        world,
                        transform,
                        Appearance::Figure {
                            kind: StandIn::TrafficLight,
                            size: LIGHT_SIZE_M,
                            color: lamp_color(shows),
                            ground_drop: half_m,
                            dents: ow_session::Dents::NONE,
                        },
                    );
                    light.shown = Some((entity, body, shows));
                    up += 1;
                }
                None => {}
            }
        }
        self.watch.lights = up;
    }

    /// Takes down every light of a tile that has gone.
    pub(super) fn lights_go(
        &mut self,
        tile: TileId,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        for mut light in self.lights.remove(&tile).unwrap_or_default() {
            take_down(&mut light, world, physics);
        }
    }
}

fn take_down(light: &mut Light, world: &mut World, physics: &mut dyn PhysicsPort) {
    if let Some((entity, body, _)) = light.shown.take() {
        world.despawn(entity);
        if let Some(body) = body {
            let _ = physics.remove_body(body);
        }
    }
}

/// The solid post of a light whose middle is at `transform`.
fn post_body(
    physics: &mut dyn PhysicsPort,
    transform: Transform,
    half_height_m: f32,
) -> Option<BodyId> {
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, transform))
        .ok()?;
    let collider = ColliderDesc::new(Shape::Cuboid {
        half_extents_m: Vec3::new(POST_M * 0.5, half_height_m, POST_M * 0.5),
    });
    let _ = physics.add_collider(body, collider);
    Some(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_traffic::SignalPlan;
    use std::f64::consts::FRAC_PI_2;

    /// A place this far east and north of a crossing, in metres.
    fn place(east_m: f64, north_m: f64) -> Geodetic {
        let frame = LocalFrame::at(Geodetic::from_degrees(34.01, -118.49, 0.0));
        Geodetic::from_ecef(frame.to_world(DVec3::new(east_m, 0.0, -north_m)))
    }

    #[test]
    fn the_way_across_a_junction_bends_aside_from_whoever_directs_there() {
        use std::f64::consts::FRAC_PI_2;
        let middle = place(0.0, 0.0).to_ecef();
        let clear_m = 1.35;
        // A turn to the left whose way leads over the middle, and a way straight over it.
        let ways = [
            ((1.9, -5.7), (-5.7, 1.9), -FRAC_PI_2),
            ((0.1, -6.0), (0.1, 6.0), 0.0),
        ];
        for (from, to, heading_rad) in ways {
            let (from, to) = (place(from.0, from.1), place(to.0, to.1));
            let mut turn = Turn::between(Some(1), (from, 0.0), (to, heading_rad), 0.0);
            assert!(turn.ahead_within_m(middle, clear_m).is_some());
            let mut steps = 0;
            while turn.ahead_within_m(middle, clear_m).is_some() && steps < 200 {
                turn.gives_room(middle, clear_m + 0.1, 0.05);
                steps += 1;
            }
            assert!(steps < 200, "{heading_rad}");
            turn.at_m = turn.length_m();
            assert!(turn.place().0.to_ecef().distance(to.to_ecef()) < 0.01);
        }
    }

    #[test]
    fn a_light_stands_beside_its_own_street_and_on_no_other() {
        let stop = Stop {
            junction: 77,
            middle: DVec3::ZERO,
            quarter: Quarter::at(Geodetic::new(0.0, 0.0, 0.0)),
            control: Control::Lights(0),
            back_m: 9.0,
            ring: None,
            ways: Ways::default(),
            left: LeftLane::Shared,
            faces_m: 1.2,
            lit: Lit::default(),
        };
        let width_m = 10.0;
        let frame = LocalFrame::at(place(0.0, 0.0));
        let degrees = |(east_m, north_m): (f64, f64)| {
            let at = place(east_m, north_m);
            (at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees())
        };
        // One street comes up from the south; the other meets it square, or at a slant from
        // where the light of the first would be.
        let own = [(0.0, -60.0), (0.0, 0.0)];
        for (other, as_usual) in [((60.0, 0.0), true), ((14.0, -28.0), false)] {
            let pieces = [own, [(0.0, 0.0), other]];
            let streets = Roadway {
                pieces: pieces
                    .map(|ends| (ends.map(degrees), width_m * 0.5))
                    .to_vec(),
            };
            let light = light_for(&stop, &frame, &own, 60.0, true, width_m, &streets).unwrap();
            assert!(!streets.has(light.place));
            let usual = place(width_m * 0.5 + LIGHT_ASIDE_M, LIGHT_PAST_M - stop.back_m);
            let moved_m = usual.to_ecef().distance(light.place.to_ecef());
            assert_eq!(moved_m < 0.05, as_usual, "{moved_m} m");
        }
    }

    #[test]
    fn people_are_told_to_walk_only_while_the_cars_they_cross_have_red_for_long() {
        let stop = |group: u8| Stop {
            junction: 77,
            middle: DVec3::ZERO,
            quarter: Quarter::at(Geodetic::new(0.0, 0.0, 0.0)),
            control: Control::Lights(group),
            back_m: 9.0,
            ring: None,
            ways: Ways::default(),
            left: LeftLane::Shared,
            faces_m: 1.2,
            lit: Lit {
                site: ow_traffic::SignalSite {
                    lefts: [true, false],
                    called: [true, false],
                    ..Default::default()
                },
                has_arrow: group == 0,
                goes_with_lefts: false,
            },
        };
        let plans = [SignalPlan::Quiet, SignalPlan::Usual, SignalPlan::Busy];
        for (plan, group) in plans.into_iter().flat_map(|plan| [(plan, 0), (plan, 1)]) {
            let light = Light {
                stop: stop(group),
                place: place(0.0, 0.0),
                heading_rad: 0.0,
                shown: None,
            };
            let mut now = LightsNow {
                rules: TrafficRules::default(),
                signals: ow_traffic::Signals::default(),
                seconds: 0.0,
            };
            now.signals.go_over_to(plan, 0.0, &now.rules);
            let mut walks = [0; 3];
            for _ in 0..(now.round_s() * 10.0) as u32 {
                now = now.later(0.1);
                let shows = light.shows(&now);
                assert_eq!(shows.arrow.is_some(), group == 0);
                if !shows.walk {
                    continue;
                }
                let lamp = shows.lamp.unwrap();
                walks[lamp as usize] += 1;
                let left_s = match lamp {
                    Lamp::Red => light.stop.walk_left_s(&now),
                    _ => light.stop.walk_beside_s(&now),
                };
                assert!(left_s.unwrap() > WALK_ENDS_BEFORE_S);
                assert_ne!(shows.arrow, Some(Lamp::Green));
            }
            // Either road can be crossed for some seconds of each round.
            let [red, yellow, green] = walks;
            assert!(red > 50 && yellow == 0 && green > 50, "{walks:?}");
        }
    }

    #[test]
    fn a_way_round_a_corner_begins_and_ends_in_line_with_the_lanes() {
        // Coming north, then west, east, and straight on.
        for (to, heading) in [
            ((-8.0, 2.0), -FRAC_PI_2),
            ((8.0, -2.0), FRAC_PI_2),
            ((2.0, 8.0), 0.0),
        ] {
            let from = (place(2.0, -8.0), 0.0);
            let mut turn = Turn::between(None, from, (place(to.0, to.1), heading), 0.0);
            let (at, faces) = turn.place();
            assert!(at.to_ecef().distance(from.0.to_ecef()) < 0.01);
            assert!(ow_math::wrap_angle(faces).abs() < 0.01, "{faces}");
            turn.at_m = turn.length_m();
            let (at, faces) = turn.place();
            assert!(at.to_ecef().distance(place(to.0, to.1).to_ecef()) < 0.01);
            assert!(ow_math::wrap_angle(faces - heading).abs() < 0.01, "{faces}");
            assert!(turn.length_m() < 20.0, "{}", turn.length_m());
        }
    }

    #[test]
    fn only_a_way_between_lanes_in_line_goes_straight_on() {
        let from = (place(0.0, 0.0), 0.0);
        let to =
            |east, north, heading| Turn::between(None, from, (place(east, north), heading), 0.0);
        assert!(to(1.0, 15.0, 0.1).goes_on());
        assert!(!to(8.0, 8.0, FRAC_PI_2).goes_on());
        // Over to a lane well to the side, though it runs the same way.
        assert!(!to(3.0, 3.0, 0.0).goes_on());
    }

    #[test]
    fn a_driver_in_a_corner_minds_the_way_round_it_and_not_the_other_lane() {
        let from = (place(2.0, -8.0), 0.0);
        let turn = Turn::between(None, from, (place(-8.0, 2.0), -FRAC_PI_2), 0.0);
        assert!(turn.ahead_m(place(-14.0, 2.0).to_ecef()).is_some());
        assert_eq!(turn.ahead_m(place(-12.0, -2.0).to_ecef()), None);
        assert_eq!(turn.ahead_m(place(2.0, 8.0).to_ecef()), None);
    }

    #[test]
    fn a_way_is_not_clear_with_somebody_standing_on_it() {
        // Coming north, then east.
        let from = (place(2.0, -8.0), 0.0);
        let turn = Turn::between(None, from, (place(8.0, -2.0), FRAC_PI_2), 0.0);
        let clear = |east_m, north_m| turn.is_clear([place(east_m, north_m).to_ecef()]);
        assert!(!clear(8.0, -2.0), "at its end");
        assert!(!clear(13.0, -2.0), "just beyond it");
        assert!(clear(-8.0, 2.0), "on the other side of the junction");
        assert!(clear(8.0, 2.0), "in the lane that comes the other way");
        assert!(turn.is_clear([]));
    }

    #[test]
    fn the_signs_along_a_road_have_the_speed_that_its_traffic_keeps() {
        use ow_built::RoadKind::{Major, Minor, Motorway};
        const M_S_PER_MPH: f64 = 0.44704;
        for kind in [Motorway, Major, Minor] {
            let mph = ow_built::speed_limit_mph(kind).map(f64::from).unwrap();
            let drives_mph = class_of(kind).unwrap().speed_m_s() / M_S_PER_MPH;
            assert!((mph - drives_mph).abs() < 2.5, "{kind:?}: {drives_mph}");
        }
    }
}
