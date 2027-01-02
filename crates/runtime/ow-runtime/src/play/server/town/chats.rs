//! People who know each other and stop to talk when they meet.
//! What one of two who talk has seen, and who did it, the other one knows afterwards.

use super::buskers::{Music, is_in_building, is_on_road};
use super::doings::TALK;
use super::parties::Ahead;
use super::riders::nearest_path;
use super::streets::StreetMap;
use super::visits::is_clear_way;
use super::{Person, Town, apart, is_by_a_car, offset};
use crate::play::GroundTiles;
use crate::play::server::traffic::PATH_WITHIN_M;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};

/// How far apart two people stand who talk, and how far to the side of their way, in metres.
const STAND_APART_M: f64 = 1.15;
const OUT_OF_THE_WAY_M: [f64; 3] = [0.9, 0.45, 0.0];
/// How much longer they stay than they talk, for the way to where they stand, in seconds.
const MEETS_S: f64 = 2.0;
/// How far above or below each other two may be who meet, in metres.
const LEVEL_WITHIN_M: f64 = 0.6;
/// How far whoever walks with somebody may fall behind before they go their own way, in
/// metres.
const LOSES_BEYOND_M: f64 = 25.0;
/// How far off their place they are when they begin to catch up, in metres, and how many times as
/// fast as they walk they do.
const CATCHES_UP_FROM_M: f64 = 0.8;
const CATCHES_UP_TIMES: f64 = 1.7;
/// Nearer than this to where they are to be they turn as the other one does, in metres.
const BESIDE_WITHIN_M: f64 = 0.15;

/// Two people's talk, as one of them has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Chat {
    /// The number of the other one.
    pub(super) with: u64,
    at: Geodetic,
    /// Which way they look, as a compass direction in radians.
    faces_rad: f64,
    /// How much longer they talk, in seconds.
    left_s: f64,
}

impl Chat {
    /// Why they talk, for whoever looks at them closely.
    pub(super) fn told(&self) -> String {
        format!(
            "they know each other and talk for {:.0} s more",
            self.left_s.max(0.0)
        )
    }
}

impl Person {
    /// The number of whom they walk with, if they walk beside somebody.
    pub(super) fn beside(&self) -> Option<u64> {
        match self.music {
            Some(Music::Beside(with)) => Some(with.who),
            _ => None,
        }
    }

    /// Whom they talk with, if they do.
    pub(super) fn chats_with(&self) -> Option<u64> {
        match self.music {
            Some(Music::Chats(chat)) => Some(chat.with),
            _ => None,
        }
    }

    /// Goes on talking for `dt` seconds. Returns whether that is over.
    pub(super) fn chats(&mut self, dt: f64, ground: &GroundTiles, world: &mut World) -> bool {
        let Some(Music::Chats(mut chat)) = self.music else {
            return true;
        };
        chat.left_s -= dt;
        if self.go_toward(chat.at, dt, ground, world) && self.heading_rad != chat.faces_rad {
            self.heading_rad = chat.faces_rad;
            self.show(world);
        }
        self.music = Some(Music::Chats(chat));
        chat.left_s <= 0.0
    }

    /// Keeps beside whoever they walk with for `dt` seconds. Returns whether they still do.
    pub(super) fn keeps_beside(
        &mut self,
        ahead: Option<&Ahead>,
        dt: f64,
        ground: &GroundTiles,
        world: &mut World,
    ) -> bool {
        let Some(ahead) = ahead.filter(|ahead| apart(self.place, ahead.place).0 < LOSES_BEYOND_M)
        else {
            return false;
        };
        let left_m = apart(self.place, ahead.to).0;
        // In step while they are beside each other, and faster when they are not.
        let pace = (ahead.speed_m_s / self.walker.speed_m_s.max(0.1)).max(1.0)
            * if left_m > CATCHES_UP_FROM_M {
                CATCHES_UP_TIMES
            } else {
                1.05
            };
        self.go_toward(ahead.to, dt * pace, ground, world);
        if left_m < BESIDE_WITHIN_M && self.heading_rad != ahead.faces_rad {
            self.heading_rad = ahead.faces_rad;
            self.show(world);
        }
        true
    }

    /// Finds the path beside a road nearest to where they are, to go on along by themselves.
    pub(super) fn finds_path(&mut self, stretches: &StreetMap) {
        let near = nearest_path(stretches, self.place.to_ecef(), PATH_WITHIN_M);
        let found = near.and_then(|(tile, number, along_m, forward)| {
            let stretch = stretches.get(&tile)?.get(number)?;
            Some((tile, number, along_m, forward, stretch))
        });
        let Some((tile, number, along_m, forward, stretch)) = found else {
            return;
        };
        self.tile = tile;
        self.stretch = number;
        self.slot = usize::MAX;
        self.frame = stretch.frame;
        self.line.clone_from(&stretch.line);
        self.stops = stretch.stops;
        self.on_wide_path = stretch.is_wide_path();
        self.on_path = stretch.kind == ow_built::RoadKind::Path;
        self.walker = stretch.walker(forward, 1.0, self.walker.speed_m_s);
        self.walker.along_m = along_m;
    }
}

impl Town {
    /// Those who walk or talk with any of `people`: they stay while one of them is held up.
    pub(super) fn with_any_of(&self, people: &[u64]) -> Vec<u64> {
        let mut with = Vec::new();
        for person in &self.people {
            let other = person.beside().or_else(|| person.chats_with());
            let Some(other) = other else {
                continue;
            };
            if people.contains(&person.id) {
                with.push(other);
            } else if people.contains(&other) {
                with.push(person.id);
            }
        }
        with
    }

    /// Has those who know each other and have come near each other stop and talk. Nobody does
    /// who is in `busy`.
    pub(super) fn look_for_chats(&mut self, busy: &[u64], ground: &GroundTiles) {
        let rules = self.daily;
        if rules.chats < 0.5 {
            return;
        }
        let free: Vec<(usize, u64, DVec3)> = self
            .people
            .iter()
            .enumerate()
            .filter(|(_, person)| person.is_free() && !busy.contains(&person.id))
            .map(|(index, person)| (index, person.id, person.place.to_ecef()))
            .collect();
        let mut meet: Vec<(usize, usize, f64)> = Vec::new();
        for (number, (one, _, at)) in free.iter().enumerate() {
            if meet.iter().any(|(a, b, _)| a == one || b == one) {
                continue;
            }
            let other = free[number + 1..]
                .iter()
                .filter(|(other, _, there)| {
                    at.distance(*there) < rules.chats_within_m
                        && !meet.iter().any(|(a, b, _)| a == other || b == other)
                })
                .find_map(|(other, ..)| {
                    let (one, them) = (self.people.get(*one)?, self.people.get(*other)?);
                    // They had their talk.
                    if one.met.has(them.id) || them.met.has(one.id) {
                        return None;
                    }
                    Some((*other, self.talks_for_s(one, them)?))
                });
            if let Some((other, for_s)) = other {
                meet.push((*one, other, for_s));
            }
        }
        for (one, other, for_s) in meet {
            let (Some(a), Some(b)) = (self.people.get(one), self.people.get(other)) else {
                continue;
            };
            let who = [a.id, b.id];
            let Some(at) = self.meet((one, other), for_s, ground) else {
                continue;
            };
            self.begin_talk(who, for_s);
            for index in [one, other] {
                if let Some(person) = self.people.get_mut(index) {
                    person.waves();
                }
            }
            self.daily_watch.chats += 1;
            self.begun.push((TALK, at));
        }
    }

    /// Has the two people of these places in the list stand before each other and talk for
    /// `for_s` seconds. Returns where the first of them stands, if there is room.
    pub(super) fn meet(
        &mut self,
        (one, other): (usize, usize),
        for_s: f64,
        ground: &GroundTiles,
    ) -> Option<Geodetic> {
        let (a, b) = (self.people.get(one)?, self.people.get(other)?);
        let (a_id, b_id) = (a.id, b.id);
        let (a_at, b_at) = self.stand_at(a, b, ground)?;
        let toward = |from: Geodetic, to: Geodetic| {
            let local = LocalFrame::at(from).to_local(to.to_ecef());
            local.x.atan2(-local.z)
        };
        for (index, with, at, there) in [(one, b_id, a_at, b_at), (other, a_id, b_at, a_at)] {
            if let Some(person) = self.people.get_mut(index) {
                person.met.note(with);
                person.music = Some(Music::Chats(Chat {
                    with,
                    at,
                    faces_rad: toward(at, there),
                    left_s: for_s + MEETS_S,
                }));
            }
        }
        Some(a_at)
    }

    /// Where two who have met stand to talk: beside their way if there is room.
    fn stand_at(
        &self,
        a: &Person,
        b: &Person,
        ground: &GroundTiles,
    ) -> Option<(Geodetic, Geodetic)> {
        if (a.place.height_m - b.place.height_m).abs() > LEVEL_WITHIN_M {
            return None;
        }
        let frame = LocalFrame::at(a.place);
        let to = frame.to_local(b.place.to_ecef());
        let (east, north) = (to.x, -to.z);
        let away_m = hypot(east, north);
        // Along the way of the one if they stand in one spot.
        let along = if away_m > 0.3 {
            (east / away_m, north / away_m)
        } else {
            (a.heading_rad.sin(), a.heading_rad.cos())
        };
        // To the right of one who walks with the road on their left, and the other way round.
        let side = 1.0_f64.copysign(a.walker.side_m);
        let out = (a.heading_rad.cos() * side, -a.heading_rad.sin() * side);
        OUT_OF_THE_WAY_M.into_iter().find_map(|out_m| {
            let middle = (east * 0.5 + out.0 * out_m, north * 0.5 + out.1 * out_m);
            let half_m = STAND_APART_M * 0.5;
            let at = |way: f64| {
                let (east, north) = (middle.0 + along.0 * way, middle.1 + along.1 * way);
                offset(&frame, east, north, a.place.height_m)
            };
            let spots = (at(-half_m), at(half_m));
            let is_fit = |from: Geodetic, at: Geodetic| {
                !is_on_road(&self.stretches, at)
                    && !is_in_building(ground, at)
                    && !is_by_a_car(&self.parked, at)
                    && is_clear_way(&self.stretches, ground, from, at)
            };
            (is_fit(a.place, spots.0) && is_fit(b.place, spots.1)).then_some(spots)
        })
    }
}
