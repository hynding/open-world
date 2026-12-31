//! People in their homes while somebody visits: the one who opened the door, on the couch, at the
//! kitchen counter, before the bookcase or in bed; and what they do when somebody breaks in.

use super::buskers::Music;
use super::flats::HomeKey;
use super::{Person, Town, apart, offset};
use crate::play::GroundTiles;
use ow_agents::Composure;
use ow_built::{HomeInside, HomeSpotKind};
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::polygon::holds_point;
use ow_math::{SeededRng, hypot};
use ow_port_net::PeerId;
use std::collections::VecDeque;
use std::f64::consts::PI;

/// How long whoever opened the door stands by it while nobody comes in, in seconds.
const HOLDS_DOOR_S: f64 = 25.0;
/// How long people stay in one place of their home, in seconds: the least and the most.
const STAYS_S: (f64, f64) = (18.0, 50.0);
/// How far before the door somebody has got out of their home, in metres.
const OUT_M: f64 = 4.0;
/// How near somebody comes to whoever broke in, in metres.
const FACES_WITHIN_M: f64 = 1.9;
/// How far up and down somebody is on another floor, in metres.
const FLOOR_APART_M: f64 = 1.5;
/// How far below the floor and over it somebody is still taken to be on it, in metres.
const UNDER_FLOOR_M: f64 = 1.6;
/// How far apart two people lie in one bed, in metres.
const IN_BED_APART_M: f64 = 0.66;

/// What somebody in their home is about.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum About {
    /// Going from one place of it to another.
    AtHome,
    /// Standing up to a player who broke in.
    Faces(PeerId),
    /// Leaving it for good.
    Leaves,
}

/// Where somebody in their home is.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Whereabouts {
    /// By the front door.
    Hall,
    /// In the place of a number.
    Spot(usize),
    /// Somewhere between.
    Between,
}

/// Somebody's time at home.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stay {
    pub(super) key: HomeKey,
    pub(super) about: About,
    at: Whereabouts,
    /// Where they are going, and where they turn on the way there.
    to: Whereabouts,
    way: VecDeque<Geodetic>,
    /// How much longer they stay where they are, in seconds.
    left_s: f64,
    /// How many places they have been to.
    moves: u64,
    /// Whether they are asleep.
    pub(super) sleeps: bool,
    /// Which side of the bed is theirs, in metres to the right of its middle.
    aside_m: f64,
    /// What the place they are in has them do.
    does: Option<HomeSpotKind>,
}

impl Stay {
    /// For somebody who stands in the open door.
    fn at_the_door(key: HomeKey) -> Self {
        Self {
            key,
            about: About::AtHome,
            at: Whereabouts::Hall,
            to: Whereabouts::Hall,
            way: VecDeque::new(),
            left_s: HOLDS_DOOR_S,
            moves: 0,
            sleeps: false,
            aside_m: 0.0,
            does: None,
        }
    }
}

/// A home as those in it go about it.
pub(super) struct Rooms<'a> {
    pub(super) key: HomeKey,
    pub(super) inside: &'a HomeInside,
    /// Whether a visitor has come in.
    pub(super) has_guest: bool,
    /// Where the players in it are.
    pub(super) players: &'a [(PeerId, Geodetic)],
}

/// Whether a place is within the rooms of a home.
pub(super) fn is_within(inside: &HomeInside, at: Geodetic) -> bool {
    let local = LocalFrame::at_ecef(inside.door).to_local(at.to_ecef());
    (-UNDER_FLOOR_M..inside.high_m).contains(&local.y)
        && holds_point(&inside.outline, (local.x, -local.z))
}

impl Rooms<'_> {
    /// Whether a place is within the rooms.
    pub(super) fn holds(&self, at: Geodetic) -> bool {
        is_within(self.inside, at)
    }

    fn floor_m(&self) -> f64 {
        Geodetic::from_ecef(self.inside.door).height_m
    }

    /// The way from one place to another, through the hall.
    fn way(&self, from: Whereabouts, to: Whereabouts) -> VecDeque<Geodetic> {
        let turns = |at: Whereabouts| match at {
            Whereabouts::Spot(spot) => {
                let spot = self.inside.spots.get(spot);
                spot.and_then(|spot| spot.way.clone()).unwrap_or_default()
            }
            Whereabouts::Hall | Whereabouts::Between => Vec::new(),
        };
        let back = turns(from).into_iter().rev();
        let mut way: VecDeque<Geodetic> = back
            .chain([self.inside.hub])
            .chain(turns(to))
            .map(Geodetic::from_ecef)
            .collect();
        if let Whereabouts::Spot(spot) = to {
            let at = self.inside.spots.get(spot).map(|spot| spot.at);
            way.extend(at.map(Geodetic::from_ecef));
        }
        way
    }

    /// Where somebody has got out of the home.
    fn outside(&self) -> Geodetic {
        let frame = LocalFrame::at_ecef(self.inside.door);
        let (east, north) = (self.inside.inward_rad + PI).sin_cos();
        offset(&frame, east * OUT_M, north * OUT_M, self.floor_m())
    }
}

impl Person {
    /// Their time at home, if they are there.
    pub(super) fn stay(&self) -> Option<&Stay> {
        match &self.music {
            Some(Music::AtHome(stay)) => Some(stay),
            _ => None,
        }
    }

    fn stay_mut(&mut self) -> Option<&mut Stay> {
        match &mut self.music {
            Some(Music::AtHome(stay)) => Some(stay),
            _ => None,
        }
    }

    /// Whether they are in the home of a building.
    pub(super) fn is_at_home_in(&self, key: HomeKey) -> bool {
        self.stay().is_some_and(|stay| stay.key == key)
    }

    /// Whether they sleep.
    pub(super) fn is_asleep(&self) -> bool {
        self.stay().is_some_and(|stay| stay.sleeps)
    }

    /// Whether they are where nobody on the street sees them, nor they anybody.
    pub(super) fn is_indoors(&self) -> bool {
        self.is_in_shop() || self.stay().is_some()
    }

    /// Whether they sit at home.
    pub(super) fn sits_at_home(&self) -> bool {
        self.composure == Composure::Calm
            && self
                .stay()
                .is_some_and(|stay| stay.does == Some(HomeSpotKind::Couch))
    }

    /// Whether they lie in their bed.
    pub(super) fn lies_in_bed(&self) -> bool {
        self.composure == Composure::Calm
            && self
                .stay()
                .is_some_and(|stay| stay.does == Some(HomeSpotKind::Bed))
    }

    /// Has them get up, if they sleep, and be about something.
    pub(super) fn is_about(&mut self, about: About) {
        if let Some(stay) = self.stay_mut() {
            stay.sleeps = false;
            stay.about = about;
            stay.left_s = 0.0;
        }
    }

    /// Goes on along their way for `dt` seconds, that may lead over stairs. Returns whether they have come to its end.
    fn goes_on(
        &mut self,
        stay: &mut Stay,
        dt: f64,
        has_stairs: bool,
        (ground, world): (&GroundTiles, &mut World),
    ) -> bool {
        let Some(next) = stay.way.front().copied() else {
            return true;
        };
        (stay.at, stay.does) = (Whereabouts::Between, None);
        let (from, to_m) = (self.place.height_m, apart(self.place, next).0);
        let is_there = self.go_toward(next, dt, ground, world);
        // Up and down stairs they go as fast as they go along them.
        let left_m = apart(self.place, next).0;
        let share = if to_m > 1e-3 {
            (1.0 - left_m / to_m).clamp(0.0, 1.0)
        } else {
            1.0
        };
        if has_stairs {
            self.place.height_m = from + (next.height_m - from) * share;
        }
        if is_there {
            stay.way.pop_front();
        }
        stay.way.is_empty()
    }

    /// Puts them in the place of a number, as it has them.
    fn settles(&mut self, stay: &mut Stay, rooms: &Rooms<'_>, spot: usize) {
        let Some(place) = rooms.inside.spots.get(spot) else {
            return;
        };
        let at = Geodetic::from_ecef(place.at);
        let (east, north) = (place.heading_rad.cos(), -place.heading_rad.sin());
        let frame = LocalFrame::at(at);
        let aside_m = if place.kind == HomeSpotKind::Bed {
            stay.aside_m
        } else {
            0.0
        };
        self.place = offset(&frame, east * aside_m, north * aside_m, at.height_m);
        self.heading_rad = place.heading_rad;
        (stay.at, stay.does) = (Whereabouts::Spot(spot), Some(place.kind));
    }

    /// Goes on with their time at home for `dt` seconds. Returns whether they have left it.
    fn stays_home(
        &mut self,
        dt: f64,
        rooms: &Rooms<'_>,
        taken: &[usize],
        is_talking: bool,
        (ground, world): (&GroundTiles, &mut World),
    ) -> bool {
        let Some(mut stay) = self.stay().cloned() else {
            return true;
        };
        let floor_m = rooms.floor_m();
        let has_stairs = !rooms.inside.way_out.is_empty();
        let is_upstairs = self.place.height_m - floor_m > FLOOR_APART_M;
        let is_calm = self.composure == Composure::Calm;
        let mut has_left = false;
        if self.composure.is_down() || self.composure.is_held() || self.composure.is_fighting() {
            // The blow, or whoever holds them, says where they are.
            (stay.at, stay.does) = (Whereabouts::Between, None);
            stay.way.clear();
        } else if self.composure.is_fleeing() || stay.about == About::Leaves {
            stay.sleeps = false;
            // From another floor nobody finds the way down.
            if !is_upstairs {
                if stay.to != Whereabouts::Hall || stay.way.is_empty() {
                    stay.way = rooms.way(stay.at, Whereabouts::Hall);
                    stay.way.push_back(Geodetic::from_ecef(rooms.inside.door));
                    let down = rooms.inside.way_out.iter();
                    stay.way.extend(down.map(|at| Geodetic::from_ecef(*at)));
                    if rooms.inside.way_out.is_empty() {
                        stay.way.push_back(rooms.outside());
                    }
                    stay.to = Whereabouts::Hall;
                }
                has_left = self.goes_on(&mut stay, dt * 2.0, has_stairs, (ground, &mut *world));
            } else if matches!(stay.does, Some(HomeSpotKind::Bed)) {
                stay.does = None;
            }
        } else if let About::Faces(peer) = stay.about {
            let foe = rooms.players.iter().find(|(other, _)| *other == peer);
            let foe = foe.map(|(_, at)| *at);
            (stay.at, stay.does) = (Whereabouts::Between, None);
            if let Some(foe) = foe {
                let (away_m, up_m) = apart(self.place, foe);
                let to = LocalFrame::at(self.place).to_local(foe.to_ecef());
                if up_m.abs() < FLOOR_APART_M && away_m > FACES_WITHIN_M {
                    let _ = self.go_toward(foe, dt, ground, world);
                } else if hypot(to.x, to.z) > 0.1 {
                    self.heading_rad = to.x.atan2(-to.z);
                }
            }
        } else if is_calm && is_talking {
            // They stand and listen.
        } else if is_calm && !stay.way.is_empty() {
            if self.goes_on(&mut stay, dt, has_stairs, (ground, &mut *world)) {
                stay.at = stay.to;
                if let Whereabouts::Spot(spot) = stay.to {
                    self.settles(&mut stay, rooms, spot);
                }
            }
        } else if is_calm {
            stay.left_s -= dt;
            if stay.at == Whereabouts::Hall && rooms.has_guest {
                stay.left_s = stay.left_s.min(2.0);
            }
            if stay.left_s <= 0.0 && !stay.sleeps && !is_upstairs {
                let mut rng = SeededRng::new(self.id).fork(stay.moves);
                stay.moves += 1;
                stay.left_s = rng.range(STAYS_S.0, STAYS_S.1);
                let free: Vec<usize> = (rooms.inside.spots.iter().enumerate())
                    .filter(|(index, spot)| {
                        spot.way.is_some()
                            && spot.kind != HomeSpotKind::Bed
                            && !taken.contains(index)
                    })
                    .map(|(index, _)| index)
                    .collect();
                if let Some(spot) = free.get(rng.index(free.len().max(1))) {
                    stay.way = rooms.way(stay.at, Whereabouts::Spot(*spot));
                    stay.to = Whereabouts::Spot(*spot);
                }
            }
        }
        // They stand on the floor of the house and not on the ground under it.
        if self.ragdoll.is_none()
            && self.thrown.is_none()
            && !is_upstairs
            && stay.does != Some(HomeSpotKind::Bed)
            && rooms.holds(self.place)
        {
            self.place.height_m = floor_m;
        }
        self.music = Some(Music::AtHome(Box::new(stay)));
        self.draw(world);
        has_left
    }
}

impl Town {
    /// Has the people of these numbers be in their home: the first in the open door if `opens`,
    /// the others where there is room for them, and in bed if they sleep.
    pub(super) fn are_at_home(
        &mut self,
        who: &[(u64, bool)],
        opens: Option<u64>,
        rooms: &Rooms<'_>,
        world: &mut World,
    ) {
        let spots = &rooms.inside.spots;
        let bed = spots.iter().position(|spot| spot.kind == HomeSpotKind::Bed);
        let mut free: Vec<usize> = (0..spots.len())
            .filter(|index| {
                let spot = spots.get(*index);
                spot.is_some_and(|spot| spot.way.is_some() && spot.kind != HomeSpotKind::Bed)
            })
            .collect();
        let sleepers = who.iter().filter(|(_, sleeps)| *sleeps).count();
        for (index, (id, sleeps)) in who.iter().enumerate() {
            if self.people.iter().any(|person| person.id == *id) {
                continue;
            }
            let hub = Geodetic::from_ecef(rooms.inside.hub);
            let outward_rad = rooms.inside.inward_rad + PI;
            let mut person = self.someone_at(*id, hub, outward_rad, world);
            let mut stay = Stay::at_the_door(rooms.key);
            if opens != Some(*id) {
                let mut rng = SeededRng::new(*id);
                stay.left_s = rng.range(STAYS_S.0, STAYS_S.1);
                stay.sleeps = *sleeps && bed.is_some();
                if sleepers > 1 {
                    let side = if index == 0 { -0.5 } else { 0.5 };
                    stay.aside_m = side * IN_BED_APART_M;
                }
                let spot = if stay.sleeps {
                    bed
                } else if free.is_empty() {
                    None
                } else {
                    Some(free.remove(rng.index(free.len())))
                };
                if let Some(spot) = spot {
                    person.settles(&mut stay, rooms, spot);
                    stay.to = stay.at;
                }
            }
            person.music = Some(Music::AtHome(Box::new(stay)));
            person.draw(world);
            self.people.push(person);
        }
    }

    /// One step of `dt` seconds of the people in a home. Those who are `talking` stay where they
    /// are.
    pub(super) fn step_residents(
        &mut self,
        dt: f64,
        rooms: &Rooms<'_>,
        talking: &[u64],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let mut taken: Vec<usize> = self
            .people
            .iter()
            .filter(|person| person.is_at_home_in(rooms.key))
            .filter_map(|person| match person.stay()?.to {
                Whereabouts::Spot(spot) => Some(spot),
                _ => None,
            })
            .collect();
        let conflict = self.conflict;
        for person in &mut self.people {
            if !person.is_at_home_in(rooms.key) {
                continue;
            }
            let is_talking = talking.contains(&person.id);
            if person.stays_home(dt, rooms, &taken, is_talking, (ground, world)) {
                let is_frightened = person.composure.is_fleeing();
                person.music = Some(Music::Leaves);
                if is_frightened {
                    let _ = person.composure.frighten(&conflict);
                }
                continue;
            }
            if let Some(Whereabouts::Spot(spot)) = person.stay().map(|stay| stay.to)
                && !taken.contains(&spot)
            {
                taken.push(spot);
            }
        }
    }
}
