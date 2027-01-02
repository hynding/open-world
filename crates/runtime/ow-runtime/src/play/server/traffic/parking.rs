//! Drivers in traffic who park at the kerb, and cars that leave it again.
//!
//! On a street with houses some drivers look for a free place at the kerb ahead. They stop
//! beside the car before it, back in, get out and walk on. And now and then somebody who
//! walks by a parked car gets in, waits for the road behind to be clear and pulls out. While
//! they are at the kerb the cars are the [`Kerb`](super::super::kerb::Kerb)'s; in between
//! they are cars in traffic like any other.

use super::super::PlayServer;
use super::super::kerb::{Parked, PlaceKey};
use super::{
    CarShape, InTheWay, Lane, PutOut, Ride, Traffic, TrafficCar, car_paint, moved_aside, put_out,
    turned_by,
};
use crate::ServerContext;
use crate::play::GroundTiles;
use ow_built::{ParkingPlace, parked_out_m, parking_places_beside};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, SeededRng};
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::ServerArea;
use ow_traffic::RoadClass;

/// How often drivers look for a place, and people for their cars, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How near a player somebody parks or sets off, in metres: farther off nobody sees it.
const SEEN_WITHIN_M: f64 = 130.0;
/// How near the area of another server nobody parks or sets off, in metres: its players see the
/// same kerbs and are not told that a car has come or gone.
const FROM_NEIGHBOURS_M: f64 = 200.0;
/// How far ahead of a driver a place is that they take, in metres.
const LOOKS_AHEAD_M: (f64, f64) = (30.0, 90.0);
/// How far a car goes along the street to come into a place or out of one, for each metre it
/// goes across, and at least, in metres.
const BACKS_IN_ALONG: f64 = 2.0;
const PULLS_OUT_ALONG: f64 = 2.35;
const ALONG_LEAST_M: f64 = 5.0;
/// How far behind the middle of a car its back wheels are, in metres: they follow the way in
/// and the front swings.
const AXLE_BEHIND_M: f64 = 1.35;
/// How fast a car is backed into a place and driven out of one, in metres per second, and how
/// fast it comes to that, in metres per second squared.
const BACKS_M_S: f64 = 1.1;
const PULLS_OUT_M_S: f64 = 2.8;
const EASES_M_S2: f64 = 0.8;
/// How far from where they mean to stop a driver begins to back in, in metres.
const THERE_M: f64 = 0.7;
/// How long a driver stands before they back in, in seconds.
const STANDS_S: f64 = 0.8;
/// How long a driver waits for somebody to clear off before they give the place up, in
/// seconds.
const GIVES_UP_AFTER_S: f64 = 9.0;
/// The room others behind leave a driver who is about to back in, in metres, and how near its
/// stop that driver is by then.
const LEFT_ROOM_M: f64 = 7.5;
const LEAVES_ROOM_WITHIN_M: f64 = 25.0;
/// How near the way of a car at the kerb something may come before it stops, in metres to the
/// side and along.
const CLEAR_M: (f64, f64) = (0.15, 1.0);
/// The clear road behind that somebody wants who pulls out, in metres, and how many seconds
/// of whatever comes on top of it.
const PULLS_OUT_ROOM_M: f64 = 8.0;
const PULLS_OUT_GAP_S: f64 = 4.5;
/// How long somebody sits in their car before they pull out, in seconds.
const SITS_S: f64 = 3.0;
/// How near a place another vehicle may stand for it to count as free, in metres.
const FREE_FROM_M: f64 = 5.6;
/// How far before the end of a lane a car is back on it or still on it, in metres.
const BEFORE_END_M: f64 = 6.0;
/// Mixed into a car's number for whether it parks and for who drives it.
const PARKS_SALT: u64 = 0x7061_726b_7321;
const DRIVER_SALT: u64 = 0x6472_6976_6572;
/// Added to the number of a car that leaves the kerb, once for each that has left: the number
/// of paints a car's number runs through before they come round again, so that it keeps its
/// own.
const SAME_PAINT_EVERY: u64 = 2400 * 27_720;

/// How far somebody is with it.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Driving up to where they stop.
    Comes,
    /// Backing in: the share of the way done.
    Backs(f64),
    /// Pulling out: the share of the way done.
    Leaves(f64),
}

/// A place at the kerb a car goes to or comes from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Parks {
    pub(super) key: PlaceKey,
    place: ParkingPlace,
    /// The lane it is beside.
    lane: (TileId, usize),
    /// How far along the lane it is from where the lane starts, and how far right of the
    /// middle of the lane, in metres.
    at_m: f64,
    aside_m: f64,
    /// How far along the street the car goes on its way in or out, in metres.
    long_m: f64,
    /// How far right of the middle of the lane the car stood when it set off for the place, in
    /// metres: whoever makes way for a crew is over at the side already.
    from_aside_m: f64,
    stage: Stage,
    /// How long it has stood waiting, in seconds, and how fast it goes in or out, in metres
    /// per second.
    waited_s: f64,
    speed_m_s: f64,
}

/// Where a car is on its way between its lane and the kerb: how far along the street from the
/// place, how far right of the middle of the lane, both in metres, and how far it is turned to
/// the right, in radians. `share` is how much of the way in is done, 0 to 1, and the way is
/// `long_m` along and `aside_m` across.
fn on_the_way(long_m: f64, aside_m: f64, share: f64) -> (f64, f64, f64) {
    let share = share.clamp(0.0, 1.0);
    let across = share * share * (3.0 - 2.0 * share);
    let slope = 6.0 * share * (1.0 - share) * aside_m / long_m.max(0.1);
    // The nose is out in the street, whichever way it goes.
    let lean_rad = -slope.atan();
    (
        long_m * (1.0 - share) + AXLE_BEHIND_M * (lean_rad.cos() - 1.0),
        aside_m * across + AXLE_BEHIND_M * lean_rad.sin(),
        lean_rad,
    )
}

impl Parks {
    /// What its driver does at the kerb, for whoever looks at it closely.
    pub(super) fn told(&self) -> &'static str {
        match self.stage {
            Stage::Comes => "is about to park",
            Stage::Backs(_) => "backs into a place at the kerb",
            Stage::Leaves(_) => "pulls out from the kerb",
        }
    }

    /// How far ahead the middle of a car still has to go to where it stops, in metres, for one
    /// that is `gone_m` along the lane.
    fn left_m(&self, gone_m: f64) -> f64 {
        self.at_m + self.long_m - gone_m
    }

    /// Whether the car is on its way in or out, and does not follow its lane.
    pub(super) fn is_at_the_kerb(&self) -> bool {
        self.stage != Stage::Comes
    }
}

impl TrafficCar {
    /// How far the front of the car has to go to where it stops to back into a place, in
    /// metres, if it is on its way to one along `lane`.
    pub(super) fn stops_to_park_m(&self, lane: &Lane) -> Option<f64> {
        let parks = self.parks.filter(|parks| parks.stage == Stage::Comes)?;
        Some(parks.left_m(lane.gone_m(self.driver.along_m)))
    }

    /// The room whoever comes behind leaves beyond the usual, in metres.
    pub(super) fn wants_room_m(&self, lane: Option<&Lane>) -> f64 {
        let backs = match self.parks.map(|parks| parks.stage) {
            None | Some(Stage::Leaves(_)) => false,
            Some(Stage::Backs(_)) => true,
            Some(Stage::Comes) => lane
                .and_then(|lane| self.stops_to_park_m(lane))
                .is_some_and(|left_m| left_m < LEAVES_ROOM_WITHIN_M),
        };
        if backs {
            LEFT_ROOM_M
        } else {
            self.wants_yard_room_m(lane)
        }
    }

    /// Which way they signal at the kerb: whether to the right.
    pub(super) fn signals_at_kerb(&self, lane: &Lane, within_m: f64) -> Option<bool> {
        match self.parks?.stage {
            Stage::Comes => (self.stops_to_park_m(lane)? < within_m).then_some(true),
            Stage::Backs(_) => Some(true),
            Stage::Leaves(_) => Some(false),
        }
    }

    /// Whether it stood at the kerb and has no place on a lane to come from.
    pub(super) fn is_from_the_kerb(&self) -> bool {
        self.ride == Ride::Car && self.home.2 == usize::MAX
    }

    /// Whether this is a car whose driver may look for a place to park.
    fn may_park(&self) -> bool {
        self.ride == Ride::Car
            && !self.kind.is_large()
            && self.parks.is_none()
            && self.turn.is_none()
            && self.errand.is_none()
            && self.wreck_s.is_none()
            && self.halted_s <= 0.0
            && self.health >= 1.0
            && self.fixings.is_none()
            && self.makes_way_s <= 0.0
            && !(self.is_broken || self.is_flat || self.rounding)
            && self.passing.is_none()
            && self.blows == [0.0; 4]
    }
}

/// A car that has come to stand at the kerb.
struct Stood {
    car: TrafficCar,
    parks: Parks,
}

/// Something that may be in the way of a car at the kerb.
pub(super) struct Near {
    pub(super) at: DVec3,
    pub(super) heading_rad: Option<f64>,
    pub(super) half_m: (f64, f64),
    pub(super) speed_m_s: f64,
}

impl Near {
    /// A car of traffic.
    pub(super) fn of(car: &TrafficCar) -> Self {
        Self {
            at: car.place.to_ecef(),
            heading_rad: Some(car.heading_rad + car.lean_rad),
            half_m: car.half_m,
            speed_m_s: car.driver.speed_m_s,
        }
    }

    /// Something else in the way, in Earth-centred metres.
    pub(super) fn other(at: DVec3, thing: &InTheWay) -> Self {
        Self {
            at,
            heading_rad: thing.heading_rad,
            half_m: match (thing.half_m, thing.heading_rad) {
                (Some(half_m), _) => half_m,
                (None, Some(_)) => (1.0, 2.3),
                (None, None) => (0.5, 0.5),
            },
            speed_m_s: thing.speed_m_s,
        }
    }

    /// How far it reaches across a compass direction and along it, in metres.
    pub(super) fn reaches(&self, heading_rad: f64) -> (f64, f64) {
        self.heading_rad.map_or(self.half_m, |heading| {
            turned_by(self.half_m, (heading - heading_rad).sin_cos())
        })
    }

    /// How far ahead of a place it is and how far to its right for somebody who faces a
    /// compass direction, and how far it reaches across and along that, in metres.
    pub(super) fn from(&self, frame: &LocalFrame, heading_rad: f64) -> ((f64, f64), (f64, f64)) {
        let local = frame.to_local(self.at);
        let (sine, cosine) = heading_rad.sin_cos();
        let (east, north) = (local.x, -local.z);
        (
            (east * sine + north * cosine, east * cosine - north * sine),
            self.reaches(heading_rad),
        )
    }
}

impl Traffic {
    /// Has those who are at the kerb go on with it for `dt` seconds. Whoever has come to stand
    /// is handed over by [`Traffic::take_parked`].
    pub(super) fn step_kerb_cars(
        &mut self,
        dt: f64,
        others: &[(DVec3, &InTheWay)],
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        if self.cars.iter().all(|car| car.parks.is_none()) {
            return;
        }
        let near: Vec<Near> = self.cars.iter().map(Near::of).collect();
        let things: Vec<Near> = others
            .iter()
            .map(|(at, thing)| Near::other(*at, thing))
            .collect();
        for index in 0..self.cars.len() {
            let Some(car) = self.cars.get_mut(index) else {
                continue;
            };
            let Some(mut parks) = car.parks else {
                continue;
            };
            let Some(lane) = self
                .lanes
                .get(&parks.lane.0)
                .and_then(|list| list.get(parks.lane.1))
                .filter(|_| parks.lane == (car.tile, car.lane))
            else {
                car.parks = None;
                continue;
            };
            if car.wreck_s.is_some() || car.halted_s > 0.0 {
                // Run into: no longer a car to leave at a kerb.
                parks.stage = match parks.stage {
                    Stage::Comes => {
                        car.parks = None;
                        continue;
                    }
                    Stage::Backs(share) => Stage::Leaves(1.0 - share),
                    leaves @ Stage::Leaves(_) => leaves,
                };
                parks.speed_m_s = 0.0;
                car.parks = Some(parks);
                continue;
            }
            let frame = LocalFrame::at(car.place);
            let facing_rad = car.heading_rad + car.lean_rad;
            let half_m = car.half_m;
            let all = || {
                let cars = near.iter().enumerate();
                let cars = cars.filter(|(other, _)| *other != index);
                cars.map(|(_, near)| near).chain(&things)
            };
            // Whether nothing is in the first metres that way: 1 is ahead, -1 behind.
            let is_clear = |way: f64| {
                !all().any(|thing| {
                    let ((along_m, aside_m), its_half_m) = thing.from(&frame, facing_rad);
                    let on_m = along_m * way;
                    on_m > 0.0
                        && on_m < half_m.1 + its_half_m.1 + CLEAR_M.1
                        && aside_m.abs() < half_m.0 + its_half_m.0 + CLEAR_M.0
                })
            };
            match parks.stage {
                Stage::Comes => {
                    let left_m = parks.left_m(lane.gone_m(car.driver.along_m));
                    if left_m < -THERE_M {
                        car.parks = None;
                        continue;
                    }
                    if left_m > THERE_M || car.driver.speed_m_s > 0.1 {
                        continue;
                    }
                    parks.waited_s += dt;
                    let behind_m = parks.long_m + half_m.1;
                    let has_room = !all().any(|thing| {
                        let ((along_m, aside_m), its_half_m) = thing.from(&frame, car.heading_rad);
                        let far_m = behind_m + its_half_m.1 + thing.speed_m_s;
                        along_m < 0.0
                            && along_m > -far_m
                            && aside_m > -(half_m.0 + its_half_m.0)
                            && aside_m < parks.aside_m + half_m.0
                    });
                    if parks.waited_s > GIVES_UP_AFTER_S {
                        car.parks = None;
                        continue;
                    }
                    if has_room && parks.waited_s > STANDS_S {
                        // From where the car stands to the place, however near it stopped.
                        parks.long_m = lane.gone_m(car.driver.along_m) - parks.at_m;
                        parks.from_aside_m = car.aside_m;
                        parks.stage = Stage::Backs(0.0);
                        parks.waited_s = 0.0;
                        parks.speed_m_s = 0.0;
                    }
                    car.parks = Some(parks);
                    continue;
                }
                Stage::Backs(share) => {
                    if is_clear(-1.0) {
                        let left_m = (1.0 - share) * parks.long_m;
                        let most_m_s = BACKS_M_S.min((2.0 * EASES_M_S2 * left_m).sqrt() + 0.05);
                        parks.speed_m_s = (parks.speed_m_s + EASES_M_S2 * dt).min(most_m_s);
                        parks.waited_s = 0.0;
                    } else {
                        parks.speed_m_s = 0.0;
                        parks.waited_s += dt;
                    }
                    let share = share + parks.speed_m_s * dt / parks.long_m.max(1.0);
                    parks.stage = if parks.waited_s > GIVES_UP_AFTER_S {
                        parks.waited_s = 0.0;
                        Stage::Leaves(1.0 - share)
                    } else {
                        Stage::Backs(share)
                    };
                }
                Stage::Leaves(share) => {
                    // Out into the lane only when nobody comes along it.
                    let lane_aside_m = -parks.aside_m;
                    let may_go = share > 0.0
                        || (parks.waited_s > SITS_S
                            && !all().any(|thing| {
                                let ((along_m, aside_m), its_half_m) =
                                    thing.from(&frame, car.heading_rad);
                                let room_m = PULLS_OUT_ROOM_M + thing.speed_m_s * PULLS_OUT_GAP_S;
                                // Somebody who goes round something may come the other way in
                                // this lane.
                                let faces = thing
                                    .heading_rad
                                    .is_some_and(|heading| (heading - car.heading_rad).cos() < 0.0);
                                let ahead_m = if faces { room_m } else { 0.0 };
                                along_m > -(room_m + its_half_m.1)
                                    && along_m < parks.long_m + half_m.1 + its_half_m.1 + ahead_m
                                    && (aside_m - lane_aside_m).abs() < half_m.0 + its_half_m.0
                            }));
                    parks.waited_s += dt;
                    parks.speed_m_s = if may_go && is_clear(1.0) {
                        (parks.speed_m_s + EASES_M_S2 * dt).min(PULLS_OUT_M_S)
                    } else {
                        0.0
                    };
                    parks.stage = Stage::Leaves(share + parks.speed_m_s * dt / parks.long_m);
                }
            }
            let (in_share, is_done) = match parks.stage {
                Stage::Backs(share) => (share, share >= 1.0),
                Stage::Leaves(share) => (1.0 - share, share >= 1.0),
                Stage::Comes => continue,
            };
            let across_m = parks.aside_m - parks.from_aside_m;
            let (along_m, aside_m, lean_rad) = on_the_way(parks.long_m, across_m, in_share);
            let aside_m = parks.from_aside_m + aside_m;
            let gone_m = parks.at_m + along_m;
            car.driver.along_m = if lane.forward {
                gone_m
            } else {
                lane.length_m - gone_m
            };
            (car.aside_m, car.lean_rad) = (aside_m, lean_rad);
            let pulls_out = matches!(parks.stage, Stage::Leaves(_));
            // Whoever watches for what comes at them does not mind one that backs away.
            car.driver.speed_m_s = if pulls_out { parks.speed_m_s } else { 0.0 };
            car.parks = Some(parks);
            let moved_m = Self::show(car, lane, ground, world, physics);
            self.watch.largest_step_m = self.watch.largest_step_m.max(moved_m);
            if is_done && pulls_out {
                car.parks = None;
                car.lean_rad = 0.0;
                self.watch.left_kerb += 1;
            }
        }
    }

    /// Takes the cars out of traffic that have come to stand at the kerb.
    fn take_parked(&mut self) -> Vec<Stood> {
        let mut stood = Vec::new();
        let mut index = 0;
        while index < self.cars.len() {
            let parks = self.cars.get(index).and_then(|car| car.parks);
            match parks.filter(|parks| matches!(parks.stage, Stage::Backs(share) if share >= 1.0)) {
                Some(parks) => {
                    let car = self.cars.remove(index);
                    self.frees_place_of(&car);
                    self.watch.parked += 1;
                    stood.push(Stood { car, parks });
                }
                None => index += 1,
            }
        }
        stood
    }

    /// The lane beside a place at the kerb with a number in a tile, and where along it the
    /// place is.
    fn beside_kerb(&self, tile: TileId, place: &ParkingPlace) -> Option<(usize, f64, f64)> {
        let at = Geodetic::from_degrees(
            place.point.latitude_deg,
            place.point.longitude_deg,
            place.base_m.into(),
        )
        .to_ecef();
        let lanes = self.lanes.get(&tile)?.iter().enumerate();
        let near = lanes.filter(|(_, lane)| lane.class == RoadClass::Street && lane.of == 1);
        let near = near.filter_map(|(number, lane)| {
            let local = lane.frame.to_local(at);
            let (along_m, right_m) = beside_line(&lane.line, (local.x, -local.z))?;
            let right_m = if lane.forward { right_m } else { -right_m };
            let aside_m = right_m - lane.side_m;
            let off_m = (right_m - parked_out_m(lane.road_wide_m())).abs();
            (off_m < 0.5).then_some((number, lane.gone_m(along_m), aside_m, off_m))
        });
        near.min_by(|a, b| a.3.total_cmp(&b.3))
            .map(|(number, gone_m, aside_m, _)| (number, gone_m, aside_m))
    }
}

/// How far along a line in metres east and north the nearest place on it is, and how far to
/// its right a point is there, in metres. None past either end.
fn beside_line(line: &[(f64, f64)], at: (f64, f64)) -> Option<(f64, f64)> {
    let mut gone_m = 0.0;
    let mut best: Option<(f64, f64)> = None;
    for pair in line.windows(2) {
        let [a, b] = pair else { continue };
        let way = (b.0 - a.0, b.1 - a.1);
        let long_m = ow_math::hypot(way.0, way.1);
        if long_m <= 0.0 {
            continue;
        }
        let from = (at.0 - a.0, at.1 - a.1);
        let along_m = (from.0 * way.0 + from.1 * way.1) / long_m;
        let right_m = (from.0 * way.1 - from.1 * way.0) / long_m;
        if (0.0..=long_m).contains(&along_m)
            && best.is_none_or(|(_, known_m)| right_m.abs() < known_m.abs())
        {
            best = Some((gone_m + along_m, right_m));
        }
        gone_m += long_m;
    }
    best
}

impl Lane {
    /// How wide the road is that it is a lane of, in metres, if it has one lane each way or is
    /// one lane itself.
    fn road_wide_m(&self) -> f64 {
        if self.side_m == 0.0 {
            self.half_wide_m * 2.0
        } else {
            self.half_wide_m * 4.0
        }
    }
}

/// Where somebody goes round a car at the kerb: beside the driver's door, behind the car on
/// the street's side, and behind it on the kerb's.
fn round_the_car(place: Geodetic, heading_rad: f64, half_m: (f64, f64)) -> [Geodetic; 3] {
    let at = |along_m: f64, aside_m: f64| {
        let frame = LocalFrame::at(place);
        let (sine, cosine) = heading_rad.sin_cos();
        let east = along_m * sine + aside_m * cosine;
        let north = along_m * cosine - aside_m * sine;
        let on = Geodetic::from_ecef(frame.to_world(DVec3::new(east, 0.0, -north)));
        Geodetic::new(on.latitude_rad, on.longitude_rad, place.height_m)
    };
    let (beside_m, behind_m) = (half_m.0 + 0.4, half_m.1 + 0.6);
    [
        at(0.3, -beside_m),
        at(-behind_m, -beside_m),
        at(-behind_m, beside_m),
    ]
}

/// Says what has happened at the kerb, and where, in the log.
fn told(context: &mut ServerContext<'_>, what: &str, at: Geodetic) {
    let (north, east) = (at.latitude_rad.to_degrees(), at.longitude_rad.to_degrees());
    let line = format!("{what}, at {north:.6}, {east:.6}");
    context.ports.telemetry.log(Severity::Info, "play", &line);
}

impl PlayServer {
    /// Has drivers find places at the kerb, hands over the cars that have come to stand there
    /// and those somebody has got into, and has people walk to theirs.
    pub(super) fn step_parking(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        for Stood { car, parks } in self.traffic.take_parked() {
            let id = SeededRng::new(car.id).fork(DRIVER_SALT).next_u64();
            let half_m = car.half_m;
            let left = Parked {
                id: car.id,
                kind: car.kind,
                place: parks.place,
                color: car_paint(car.id),
                entity: car.entity,
                body: car.body,
                left: Some(car.energy),
            };
            let made = self.car_rules;
            let stands = self
                .kerb
                .takes(parks.key, left, &made, &self.ground, context);
            if let Some((place, heading_rad)) = stands {
                told(context, "a driver parks at the kerb", place);
                let ways = round_the_car(place, heading_rad, half_m);
                self.town
                    .gets_out(id, ways, heading_rad, &self.ground, context.world);
            }
        }
        for (person, key) in self.town.at_their_cars() {
            let place = self.kerb.stands_at(key);
            let has_gone = !self.pulls_out(key, context);
            if let Some(place) = place.filter(|_| !has_gone) {
                told(context, "somebody gets into a car at the kerb", place);
            }
            let physics = &mut *context.ports.physics;
            self.town.gets_in(person, has_gone, context.world, physics);
        }
        self.traffic.since_parked += 1;
        if self.traffic.since_parked < LOOK_EVERY_TICKS {
            return;
        }
        self.traffic.since_parked = 0;
        self.look_for_places();
        self.traffic.set_off_in_s -= dt * LOOK_EVERY_TICKS as f64;
        if self.traffic.set_off_in_s <= 0.0 {
            let every_s = self.traffic.rules.sets_off_every_s;
            if every_s > 0.0 && self.send_to_a_car() {
                let share = SeededRng::new(self.traffic.left).next_f64();
                self.traffic.set_off_in_s = every_s * (0.5 + share);
            }
        }
    }

    /// Whether somebody near enough sees a place, and no neighbour's players do.
    fn is_seen_here(&self, watchers: &[DVec3], at: DVec3) -> bool {
        let place = Geodetic::from_ecef(at);
        let outside_m = |area: &ServerArea| area.outside_m(place.latitude_rad, place.longitude_rad);
        watchers
            .iter()
            .any(|watcher| watcher.distance(at) < SEEN_WITHIN_M)
            && self
                .ceded
                .iter()
                .all(|area| outside_m(area) > FROM_NEIGHBOURS_M)
    }

    /// Has some of the drivers on streets with houses choose a place ahead of them.
    fn look_for_places(&mut self) {
        let share = self.traffic.rules.parks_share.clamp(0.0, 1.0);
        if share <= 0.0 {
            return;
        }
        let watchers = self.watchers();
        for index in 0..self.traffic.cars.len() {
            let Some(car) = self.traffic.cars.get(index) else {
                continue;
            };
            // Whoever has to charge the car looks all along the street for a post.
            let has_to_charge = car.kind.is_electric() && self.traffic.refuel.is_low(car.energy);
            if !car.may_park() || (car.looked_on == Some(car.lanes_driven) && !has_to_charge) {
                continue;
            }
            let here = (car.tile, car.lane);
            let Some(lane) = self
                .traffic
                .lanes
                .get(&here.0)
                .and_then(|list| list.get(here.1))
                .filter(|lane| lane.class == RoadClass::Street && lane.of == 1)
            else {
                continue;
            };
            if !self.is_seen_here(&watchers, car.place.to_ecef()) {
                continue;
            }
            let seed = car.id ^ PARKS_SALT;
            let parks =
                has_to_charge || SeededRng::new(seed).fork(car.lanes_driven).next_f64() < share;
            let looks = || self.place_ahead(car, lane, here, has_to_charge);
            let found = parks.then(looks).flatten();
            let lanes_driven = car.lanes_driven;
            if let Some(car) = self.traffic.cars.get_mut(index) {
                car.looked_on = Some(lanes_driven);
                car.parks = found;
            }
        }
    }

    /// The first free place at the kerb ahead of a car on its lane, if there is one it has room
    /// to back into. One who `has_to_charge` takes only a place by a charging post.
    fn place_ahead(
        &self,
        car: &TrafficCar,
        lane: &Lane,
        here: (TileId, usize),
        has_to_charge: bool,
    ) -> Option<Parks> {
        let gone_m = lane.gone_m(car.driver.along_m);
        let aside_m = parked_out_m(lane.road_wide_m()) - lane.side_m;
        let long_m = (aside_m * BACKS_IN_ALONG).max(ALONG_LEAST_M);
        let last_m = lane.length_m - lane.end_back_m - long_m - BEFORE_END_M;
        let (from_m, to_m) = (
            gone_m + LOOKS_AHEAD_M.0 - long_m,
            (gone_m + LOOKS_AHEAD_M.1).min(last_m),
        );
        if from_m >= to_m {
            return None;
        }
        let tile = self.ground.built_tile(here.0)?;
        let along = if lane.forward {
            (from_m, to_m)
        } else {
            (lane.length_m - to_m, lane.length_m - from_m)
        };
        let room = self.kerb.room_of(here.0)?;
        let mut places = parking_places_beside(tile, room, (lane.road, lane.forward), along);
        if !lane.forward {
            places.reverse();
        }
        let trucks: Vec<DVec3> = self
            .town
            .truck_places()
            .chain(self.town.mail_truck_places())
            .collect();
        places.into_iter().find_map(|(place, along_m)| {
            let key = (here.0, place.number);
            let at = Geodetic::from_degrees(
                place.point.latitude_deg,
                place.point.longitude_deg,
                place.base_m.into(),
            )
            .to_ecef();
            let is_free = self.kerb.is_free(key, at)
                && self
                    .kerb
                    .rooms()
                    .all(|(tile, room)| tile == here.0 || room.leaves(&place))
                && self
                    .car_spots()
                    .all(|car| car.to_ecef().distance(at) > FREE_FROM_M)
                && trucks
                    .iter()
                    .all(|truck| truck.distance(at) > FREE_FROM_M * 2.0)
                && !self.traffic.is_swept_now(here.0, at)
                && !self.traffic.is_before_a_bay(at, 0.0)
                && !self
                    .traffic
                    .cars
                    .iter()
                    .any(|other| other.parks.is_some_and(|parks| parks.key == key))
                && !self.traffic.is_shut(here)
                && !Traffic::is_closed(&self.traffic.closed, lane, here, along_m);
            let at_m = lane.gone_m(along_m);
            // Nor before a stop, where a bus would have to stand in the street.
            let is_free = is_free
                && lane
                    .bus_stops
                    .iter()
                    .all(|stop_m| (stop_m - at_m).abs() > 14.0);
            let reach_m = self.garage.electric.cable_reach_m;
            let is_free = is_free
                && (!has_to_charge
                    || self
                        .nearest_charger(Geodetic::from_ecef(at))
                        .is_some_and(|(_, away_m)| away_m <= reach_m));
            is_free.then_some(Parks {
                key,
                place,
                lane: here,
                at_m,
                aside_m,
                long_m,
                from_aside_m: 0.0,
                stage: Stage::Comes,
                waited_s: 0.0,
                speed_m_s: 0.0,
            })
        })
    }

    /// Has somebody who walks by a parked car go and get in. Returns whether anyone does.
    fn send_to_a_car(&mut self) -> bool {
        let watchers = self.watchers();
        let mut cars = Vec::new();
        for (key, parked, place, half_m) in self.kerb.ordinary() {
            let at = place.to_ecef();
            if !self.is_seen_here(&watchers, at) || self.traffic.way_out(key.0, parked).is_none() {
                continue;
            }
            cars.push((key, round_the_car(place, parked.heading_rad, half_m)));
        }
        self.town.sends_to_a_car(&cars)
    }

    /// Has a car leave the kerb that somebody gets into. Returns whether it is still there.
    fn pulls_out(&mut self, key: PlaceKey, context: &mut ServerContext<'_>) -> bool {
        let Some(way) = self
            .kerb
            .place_of(key)
            .and_then(|place| self.traffic.way_out(key.0, place))
        else {
            return false;
        };
        let Some(car) = self.kerb.gives(key, context.world) else {
            return false;
        };
        let shape = self.traffic_shapes().of_car(car.id);
        self.traffic.leaves_kerb(
            key,
            car,
            way,
            shape,
            context.world,
            &mut *context.ports.physics,
        );
        true
    }
}

impl Traffic {
    /// The lane a car at a place at the kerb pulls out into, how far along it and how far to
    /// its right the place is, and how far along the street the car goes meanwhile, all in
    /// metres.
    fn way_out(&self, tile: TileId, place: &ParkingPlace) -> Option<(usize, f64, f64, f64)> {
        let (number, at_m, aside_m) = self.beside_kerb(tile, place)?;
        let lane = self.lanes.get(&tile)?.get(number)?;
        let long_m = (aside_m * PULLS_OUT_ALONG).max(ALONG_LEAST_M);
        let has_room = at_m + long_m + BEFORE_END_M < lane.length_m - lane.end_back_m;
        (has_room && !self.is_shut((tile, number))).then_some((number, at_m, aside_m, long_m))
    }

    fn leaves_kerb(
        &mut self,
        key: PlaceKey,
        parked: Parked,
        (number, at_m, aside_m, long_m): (usize, f64, f64, f64),
        shape: CarShape,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let tile = key.0;
        let Some(lane) = self.lanes.get(&tile).and_then(|list| list.get(number)) else {
            return;
        };
        let along_m = if lane.forward {
            at_m
        } else {
            lane.length_m - at_m
        };
        let Some((at, heading_rad)) = lane.place(along_m, lane.height_m(along_m)) else {
            return;
        };
        self.left = self.left.wrapping_add(1);
        let what = PutOut {
            id: parked
                .id
                .wrapping_add(self.left.wrapping_mul(SAME_PAINT_EVERY)),
            home: (tile, number, usize::MAX),
            ride: Ride::Car,
            shape,
            person_m: ow_math::Vec3::ONE,
        };
        let mut car = put_out(
            what,
            lane,
            (along_m, at, heading_rad),
            &self.rules,
            Some((parked.entity, parked.body)),
            world,
            physics,
        );
        car.place = moved_aside(at, heading_rad, aside_m);
        car.aside_m = aside_m;
        car.driver.speed_m_s = 0.0;
        let begins = self.refuel.begins_with(car.id);
        car.energy = parked.left.unwrap_or(begins);
        // Nobody looks for a place who has just left one.
        car.looked_on = Some(0);
        car.parks = Some(Parks {
            key,
            place: parked.place,
            lane: (tile, number),
            at_m,
            aside_m,
            long_m,
            from_aside_m: 0.0,
            stage: Stage::Leaves(0.0),
            waited_s: 0.0,
            speed_m_s: 0.0,
        });
        self.cars.push(car);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_backs_in_with_its_nose_out_and_ends_beside_the_kerb() {
        let (long_m, aside_m) = (6.0, 3.0);
        assert_eq!(on_the_way(long_m, aside_m, 0.0), (6.0, 0.0, 0.0));
        let (along_m, across_m, lean_rad) = on_the_way(long_m, aside_m, 1.0);
        assert!(along_m.abs() < 1e-9 && (across_m - 3.0).abs() < 1e-9 && lean_rad.abs() < 1e-9);
        // Cars stand nose to tail there, 6.5 m apart: neither is touched.
        for (long_m, half_m) in [(6.0, (0.95, 2.3)), (7.05, (0.95, 2.3))] {
            for step in 0..=100 {
                let (along_m, across_m, lean_rad) =
                    on_the_way(long_m, aside_m, f64::from(step) / 100.0);
                for (front, right) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    let (ahead_m, to_right_m) = (front * half_m.1, right * half_m.0);
                    let corner = (
                        along_m + ahead_m * lean_rad.cos() - to_right_m * lean_rad.sin(),
                        across_m + ahead_m * lean_rad.sin() + to_right_m * lean_rad.cos(),
                    );
                    let touches =
                        (corner.0.abs() - 6.5).abs() < 2.3 && (corner.1 - aside_m).abs() < 0.95;
                    assert!(!touches, "{long_m} {step}: {corner:?}");
                    // Nor does it go far up the kerb.
                    assert!(corner.1 < aside_m + 0.95 + 0.25, "{step}: {corner:?}");
                }
            }
        }
    }

    #[test]
    fn a_car_that_leaves_the_kerb_again_and_again_keeps_its_paint() {
        for id in [3_u64, 41, 977, 0x1234_5678_9abc] {
            for left in 1..4 {
                assert_eq!(car_paint(id), car_paint(id + left * SAME_PAINT_EVERY));
            }
        }
    }
}
