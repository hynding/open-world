//! People who take the bus and the tram.
//!
//! Some of the people who walk past a bus stop wait there. Others who come
//! near a tram stop walk over to where it is waited for, if no road, track or
//! house is between. When a bus or a tram stands
//! with a door near them they walk to it and get on, and are out of the
//! world until the bus has stood at a few more stops. Then they step off and
//! walk on along the nearest road.

use super::super::traffic::OpenBus;
use super::buskers::{is_in_building, is_on_road};
use super::drivers::RoundCar;
use super::streets::StreetMap;
use super::{Person, Town, apart, apart_within, offset};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_agents::{Composure, Walker};
use ow_entity::World;
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, Transform, hypot};
use ow_port_physics::PhysicsPort;
use ow_session::Appearance;

/// One in this many of the people on the streets takes the bus.
const RIDERS_ONE_IN: u64 = 3;
/// How near a stop someone comes before they wait at it, at least, in metres,
/// and how much further off each of a few others stands.
const WAIT_WITHIN_M: f64 = 2.5;
const WAIT_APART_M: f64 = 0.9;
const WAIT_PLACES: u64 = 5;
/// How long someone waits before they walk on, in seconds.
const PATIENCE_S: f64 = 300.0;
/// How far from a stop someone who has had enough of it or has just come from
/// it must be before they wait at one again, in metres.
const DONE_WITHIN_M: f64 = 30.0;
/// How far from the door of a bus someone waiting sees it as theirs, in
/// metres.
const DOOR_WITHIN_M: f64 = 9.0;
/// How near a place someone is to have come to it, in metres.
const THERE_M: f64 = 0.25;
/// How far apart in time people get off, in seconds, and how many moments
/// they are spread over.
const OFF_EVERY_S: f64 = 1.2;
const OFF_MOMENTS: u64 = 5;
/// How near a tram stop someone comes before they walk over to it, in metres.
const SEES_TRAMS_WITHIN_M: f64 = 22.0;
/// How far apart the places are at which the way there is looked at, in
/// metres.
const LOOK_STEP_M: f64 = 1.5;

/// What someone is doing about a bus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum AtStop {
    /// Walking over to where trams are waited for.
    Coming(Geodetic),
    /// Waiting at a stop for so many seconds.
    Waiting(f64),
    /// Going back to the path they walk along.
    Leaving,
    /// Going round a car at the kerb, from it or to it.
    Round(RoundCar),
}

/// Someone on a bus.
pub(super) struct Rider {
    person: Person,
    /// Which bus.
    bus: u64,
    /// How many more times it stands before they get off.
    stops_left: u64,
    /// Whether it stood the last time they looked.
    stood: bool,
    /// How long until they are through the door, in seconds, once they are to
    /// get off.
    off_in_s: f64,
}

/// What people have done about buses in a session, for checks and tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RiderWatch {
    /// How many people wait at stops now.
    pub waiting: usize,
    /// How many are on buses now.
    pub aboard: usize,
    /// How many times someone has got on.
    pub got_on: u32,
    /// How many times someone has got off.
    pub got_off: u32,
}

/// Whether the person of a number is somebody who takes the bus.
pub(super) fn takes_buses(id: u64) -> bool {
    (id >> 8).is_multiple_of(RIDERS_ONE_IN)
}

impl Person {
    /// Whether they are somebody who takes the bus.
    fn takes_buses(&self) -> bool {
        takes_buses(self.id)
    }

    /// Goes straight toward a place for `dt` seconds. Returns whether they
    /// have come to it.
    pub(super) fn go_toward(
        &mut self,
        to: Geodetic,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) -> bool {
        let local = self.frame.to_local(self.place.to_ecef());
        let goal = self.frame.to_local(to.to_ecef());
        let (east, north) = (goal.x - local.x, local.z - goal.z);
        let left_m = hypot(east, north);
        if left_m > 1e-3 {
            let step_m = (self.walker.speed_m_s * dt).min(left_m);
            let share = step_m / left_m;
            self.heading_rad = east.atan2(north);
            self.place = offset(
                &self.frame,
                local.x + east * share,
                -local.z + north * share,
                self.place.height_m,
            );
            self.stand_on(ground);
        }
        self.show(world);
        left_m <= THERE_M
    }

    /// Turns toward a place.
    fn look_toward(&mut self, to: Geodetic, world: &mut World) {
        let goal = self.frame.to_local(to.to_ecef());
        let at = self.frame.to_local(self.place.to_ecef());
        let (east, north) = (goal.x - at.x, at.z - goal.z);
        if hypot(east, north) > THERE_M {
            self.heading_rad = east.atan2(north);
        }
        self.show(world);
    }

    /// Turns toward a place by at most so much, in radians.
    pub(super) fn turn_toward(&mut self, to: Geodetic, most_rad: f64, world: &mut World) {
        let goal = self.frame.to_local(to.to_ecef());
        let at = self.frame.to_local(self.place.to_ecef());
        let (east, north) = (goal.x - at.x, at.z - goal.z);
        if hypot(east, north) > THERE_M {
            let off_rad = ow_math::wrap_angle(east.atan2(north) - self.heading_rad);
            self.heading_rad += off_rad.clamp(-most_rad, most_rad);
            self.show(world);
        }
    }

    /// Puts their feet on the ground where they are.
    pub(super) fn stand_on(&mut self, ground: &GroundTiles) {
        let at = self.place;
        if let Some(height_m) = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m) {
            self.place.height_m = height_m;
        }
    }

    /// Shows them where they are.
    pub(super) fn show(&self, world: &mut World) {
        if let Some(transform) = world.get_mut::<Transform>(self.entity) {
            *transform = PlayServer::person_transform(self.place, self.heading_rad);
        }
    }

    /// Where the path they walk along is, beside the road.
    pub(super) fn on_path(&self) -> Option<Geodetic> {
        let ((east, north), _) = self.walker.place(&self.line)?;
        Some(offset(&self.frame, east, north, self.place.height_m))
    }
}

/// No path is farther from the middle of its road than this, in metres.
const WIDEST_SIDE_M: f64 = 60.0;

/// The path beside a road nearest a place and no farther from it than
/// `within_m` metres: which it is, and how far along it and which way to walk.
pub(super) fn nearest_path(
    stretches: &StreetMap,
    at: DVec3,
    within_m: f64,
) -> Option<(TileId, usize, f64, bool)> {
    let mut best: Option<(f64, (TileId, usize, f64, bool))> = None;
    for (tile, list) in stretches.tiles_near(at, within_m + WIDEST_SIDE_M) {
        for (number, stretch) in list.iter().enumerate() {
            let local = stretch.frame.to_local(at);
            let (east, north) = (local.x, -local.z);
            let mut gone_m = 0.0;
            for pair in stretch.line.windows(2) {
                let [a, b] = pair else { continue };
                let way = (b.0 - a.0, b.1 - a.1);
                let length_m = hypot(way.0, way.1);
                if length_m <= 0.0 {
                    continue;
                }
                let from = (east - a.0, north - a.1);
                let along_m = (from.0 * way.0 + from.1 * way.1) / length_m;
                let right_m = (from.0 * way.1 - from.1 * way.0) / length_m;
                let off_m = (right_m.abs() - stretch.side_m).abs();
                if (0.0..=length_m).contains(&along_m)
                    && off_m < within_m
                    && best.as_ref().is_none_or(|(known_m, _)| off_m < *known_m)
                {
                    let place = (*tile, number, gone_m + along_m, right_m > 0.0);
                    best = Some((off_m, place));
                }
                gone_m += length_m;
            }
        }
    }
    best.map(|(_, place)| place)
}

/// The place a share of the way from one to another.
fn between(from: Geodetic, to: Geodetic, share: f64) -> Geodetic {
    let at = from.to_ecef().lerp(to.to_ecef(), share);
    Geodetic::from_ecef(at)
}

/// Where someone with a number who comes to a tram stop from a place waits:
/// each a little shorter of it than the last, so that they do not stand in
/// one spot.
fn beside_others(from: Geodetic, stop: Geodetic, number: u64) -> Geodetic {
    let away_m = apart(from, stop).0;
    let short_m = WAIT_APART_M * (number % WAIT_PLACES) as f64;
    between(stop, from, (short_m / away_m.max(1.0)).min(1.0))
}

impl Town {
    /// Has people wait at `stops`, get on the buses that stand open and get
    /// off again, for `dt` seconds, and likewise with `tram_stops` and trams.
    /// `is_running` says whether a bus or a tram is still out, and
    /// `is_on_track` whether a place is in the way of trams.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_riders(
        &mut self,
        dt: f64,
        stops: &[Geodetic],
        tram_stops: &[Geodetic],
        open: &[OpenBus],
        is_running: impl Fn(u64) -> bool,
        is_on_track: impl Fn(Geodetic) -> bool,
        ground: &GroundTiles,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let stretches = &self.stretches;
        let is_clear = |from: Geodetic, to: Geodetic| {
            let steps = (apart(from, to).0 / LOOK_STEP_M).ceil().max(1.0);
            (0..=steps as usize).all(|step| {
                let at = between(from, to, step as f64 / steps);
                !is_on_road(stretches, at) && !is_on_track(at) && !is_in_building(ground, at)
            })
        };
        let mut boards: Vec<(usize, OpenBus)> = Vec::new();
        for (index, person) in self.people.iter_mut().enumerate() {
            let calm = person.composure == Composure::Calm
                && person.hired.is_none()
                && !person.runs
                && !person.leads_tour()
                && person.music.is_none()
                && person.rest.is_none();
            if !calm || person.crossing.is_some() {
                person.at_stop = None;
                continue;
            }
            match person.at_stop {
                Some(AtStop::Waiting(waited_s)) => {
                    let door = open
                        .iter()
                        .filter_map(|bus| {
                            Some((apart_within(person.place, bus.door, DOOR_WITHIN_M)?, bus))
                        })
                        .filter(|((away_m, up_m), _)| {
                            *away_m < DOOR_WITHIN_M && up_m.abs() < DOOR_WITHIN_M
                        })
                        .min_by(|((one, _), _), ((other, _), _)| one.total_cmp(other));
                    if let Some((_, bus)) = door {
                        if person.go_toward(bus.door, dt, ground, world) {
                            boards.push((index, *bus));
                        }
                    } else if waited_s > PATIENCE_S {
                        person.at_stop = Some(AtStop::Leaving);
                    } else {
                        person.at_stop = Some(AtStop::Waiting(waited_s + dt));
                    }
                }
                Some(AtStop::Coming(to)) => {
                    if person.go_toward(to, dt, ground, world) {
                        person.at_stop = Some(AtStop::Waiting(0.0));
                        if let Some(stop) = person.done_with {
                            person.look_toward(stop, world);
                        }
                    }
                }
                Some(AtStop::Round(round)) => match round.next() {
                    Some(to) => {
                        if person.go_toward(to, dt, ground, world) {
                            person.at_stop = Some(AtStop::Round(round.onward()));
                        }
                    }
                    // At the door of their car, until it is known that it is still there.
                    None if round.gets_in() => {}
                    None => {
                        person.done_with = Some(person.place);
                        person.at_stop = Some(AtStop::Leaving);
                    }
                },
                Some(AtStop::Leaving) => {
                    let path = person.on_path();
                    if path.is_none_or(|path| person.go_toward(path, dt, ground, world)) {
                        person.at_stop = None;
                    }
                }
                None if person.takes_buses() => {
                    let here = person.place;
                    if person
                        .done_with
                        .is_some_and(|stop| apart(here, stop).0 > DONE_WITHIN_M)
                    {
                        person.done_with = None;
                    }
                    let within_m = WAIT_WITHIN_M + WAIT_APART_M * (person.id % WAIT_PLACES) as f64;
                    let stop = stops.iter().find(|stop| {
                        apart_within(here, **stop, within_m).is_some_and(|(away_m, up_m)| {
                            away_m < within_m && up_m.abs() < DOOR_WITHIN_M
                        })
                    });
                    if let Some(stop) = stop.filter(|_| person.done_with.is_none()) {
                        person.at_stop = Some(AtStop::Waiting(0.0));
                        person.done_with = Some(*stop);
                        // Facing the road, to see what comes.
                        person.look_toward(*stop, world);
                    } else if person.done_with.is_none() {
                        let near = tram_stops
                            .iter()
                            .filter_map(|stop| {
                                Some((apart_within(here, *stop, SEES_TRAMS_WITHIN_M)?, stop))
                            })
                            .filter(|((away_m, up_m), _)| {
                                *away_m < SEES_TRAMS_WITHIN_M && up_m.abs() < DOOR_WITHIN_M
                            })
                            .min_by(|((one, _), _), ((other, _), _)| one.total_cmp(other));
                        if let Some((_, stop)) = near {
                            // Whether they go there or not, they do not ask
                            // again until they are well past it.
                            person.done_with = Some(*stop);
                            let to = beside_others(here, *stop, person.id);
                            if is_clear(here, to) {
                                person.at_stop = Some(AtStop::Coming(to));
                            }
                        }
                    }
                }
                None => {}
            }
        }
        for (index, bus) in boards.into_iter().rev() {
            let person = self.people.remove(index);
            if let Some(appearance) = world.get_mut::<Appearance>(person.entity) {
                *appearance = Appearance::Hidden;
            }
            self.rider_watch.got_on += 1;
            self.riders.push(Rider {
                bus: bus.id,
                stops_left: 1 + (person.id >> 16) % bus.rides_most.max(1),
                stood: true,
                off_in_s: OFF_EVERY_S * (1 + (person.id >> 24) % OFF_MOMENTS) as f64,
                person,
            });
        }

        // Off, for those whose stop it is.
        let mut gone = Vec::new();
        for mut rider in std::mem::take(&mut self.riders) {
            if !is_running(rider.bus) {
                gone.push(rider.person);
                continue;
            }
            let doors: Vec<&OpenBus> = open.iter().filter(|bus| bus.id == rider.bus).collect();
            if !doors.is_empty() && !rider.stood {
                rider.stops_left = rider.stops_left.saturating_sub(1);
            }
            rider.stood = !doors.is_empty();
            if doors.is_empty() || rider.stops_left > 0 {
                self.riders.push(rider);
                continue;
            }
            rider.off_in_s -= dt;
            if rider.off_in_s > 0.0 {
                self.riders.push(rider);
                continue;
            }
            // By a door from which they can walk on, not always the first.
            let first = (rider.person.id >> 32) as usize % doors.len();
            let way = (0..doors.len()).find_map(|number| {
                let door = doors.get((first + number) % doors.len())?;
                let within_m = door.path_within_m;
                let (tile, number, along_m, forward) =
                    nearest_path(stretches, door.door.to_ecef(), within_m)?;
                let stretch = stretches.get(&tile)?.get(number)?;
                let walker = Walker {
                    along_m,
                    forward,
                    side_m: stretch.side_m,
                    short_m: stretch.short_m(),
                    speed_m_s: rider.person.walker.speed_m_s,
                };
                let ((east, north), _) = walker.place(&stretch.line)?;
                let path = offset(&stretch.frame, east, north, door.door.height_m);
                let is_open = apart(door.door, path).0 < DOOR_WITHIN_M || is_clear(door.door, path);
                is_open.then_some((door.door, tile, stretch, walker))
            });
            let Some((door, tile, stretch, walker)) = way else {
                // Nowhere to walk: they stay on for another stop.
                rider.stops_left = 1;
                self.riders.push(rider);
                continue;
            };
            let person = &mut rider.person;
            if !self.stretches.contains_key(&person.tile) {
                // Where they set out from is out of sight by now.
                person.tile = tile;
                person.slot = usize::MAX;
            }
            person.frame = stretch.frame;
            person.line.clone_from(&stretch.line);
            person.stops = stretch.stops;
            person.walker = walker;
            person.place = door;
            person.stand_on(ground);
            person.at_stop = Some(AtStop::Leaving);
            person.done_with = Some(door);
            person.trail = super::Trail::default();
            person.show(world);
            if let Some(appearance) = world.get_mut::<Appearance>(person.entity) {
                *appearance = super::on_the_street(person.id, self.person_size);
            }
            self.rider_watch.got_off += 1;
            self.people.push(rider.person);
        }
        for mut person in gone {
            self.goes_home(&mut person, world, physics);
        }
        self.rider_watch.aboard = self.riders.len();
        self.rider_watch.waiting = self
            .people
            .iter()
            .filter(|person| matches!(person.at_stop, Some(AtStop::Waiting(_))))
            .count();
    }

    /// Takes someone away for good, and frees the place they came from.
    pub(super) fn goes_home(
        &mut self,
        person: &mut Person,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        person.vanish(physics, world);
        if let Some(slot) = self
            .stretches
            .get_mut(&person.tile)
            .and_then(|list| list.get_mut(person.stretch))
            .and_then(|stretch| stretch.slots.get_mut(person.slot))
        {
            slot.out = false;
            slot.has_left = true;
        }
    }
}
