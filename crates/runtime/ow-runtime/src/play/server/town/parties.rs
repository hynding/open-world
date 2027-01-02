//! People who are out together: couples, families, friends, and visitors with a guide.
//!
//! One of them leads and walks along like anybody else; the others keep their places beside
//! and behind them, along the way the leader has come. Now and then a group stops so that the
//! one who leads takes a picture of the others, and a guide stops to tell the visitors
//! something, which players near by hear too.

use super::buskers::{Music, is_in_building, is_on_road};
use super::homes::Home;
use super::{Person, Slot, Town, apart, is_by_a_car, offset};
use crate::ServerContext;
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use crate::play::server::damage::solid::Large;
use ow_agents::{Composure, Group, GroupKind, GroupRules, Lore, company_line};
use ow_built::RoadKind;
use ow_entity::World;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, hypot};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, VecDeque};

/// How many times as far behind each other as beside each other people walk where there is no
/// room beside.
const BEHIND_TIMES: f64 = 1.4;
/// How much further to the side of a shop's door those wait who are with somebody in it, in
/// metres.
const WAITS_ASIDE_M: f64 = 0.9;
/// How far apart the places are that somebody who leads is known to have come by, in metres,
/// and how many are kept.
const CRUMB_EVERY_M: f64 = 0.4;
const CRUMBS: usize = 20;
/// How much further behind their guide than behind each other the first visitors walk, in
/// metres.
const BEHIND_GUIDE_M: f64 = 0.5;
/// How far off the others stand in a picture, and how far apart, in metres.
const PICTURE_OFF_M: f64 = 2.6;
const PICTURE_APART_M: f64 = 0.72;
/// How far round their guide to either side of straight ahead visitors stand, in radians, and
/// how far off, in metres: in a half circle, and where there is less room in two rows.
const ROUND_GUIDE: [(f64, f64); 2] = [(1.25, 2.5), (0.75, 2.1)];
/// How much further off a second row stands, in metres.
const SECOND_ROW_M: f64 = 0.85;
/// Nearer than this to the middle of a path somebody is on neither side of it, in metres.
const ON_THE_MIDDLE_M: f64 = 0.2;
/// How far above or below whoever leads the ground may be where the others stand, in metres.
const LEVEL_WITHIN_M: f64 = 0.6;
/// How long a group that found no room to stop walks before it looks again, in seconds.
const LOOKS_AGAIN_S: f64 = 8.0;
/// When a guide begins to speak after stopping, and how long they take over one thing, in
/// seconds.
const SPEAKS_AFTER_S: f64 = 3.0;
const SPEAKS_FOR_S: f64 = 9.0;
/// How long what they say is shown, in seconds, and how near somebody has to be to hear it, in
/// metres.
const SHOWN_FOR_S: f64 = 8.0;
const HEARD_WITHIN_M: f64 = 13.0;
/// How far whoever leads is from the door before the next of them comes out, for each of
/// those before, in metres.
const COMES_OUT_EVERY_M: f64 = 1.1;
/// One in so many visitors films what their guide shows them.
const FILMS_ONE_IN: u64 = 3;
/// The most whose names somebody tells.
const TELLS_OF: usize = 3;

/// What somebody says who waits before a school.
const AT_THE_GATE: &str = "I'm here for the school run. It's the busiest part of my day!";

/// A group as whoever leads it has it.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Party {
    pub(super) group: Group,
    /// How long they have walked since they last stood, in seconds, and how many times they
    /// have stood.
    walked_s: f64,
    halts: u32,
    /// How many things a guide has told.
    told: u32,
    /// Where whoever leads has come by, the last first.
    crumbs: VecDeque<Geodetic>,
    /// The door they come out of one after the other, and how many of the others have.
    door: Option<Geodetic>,
    out: usize,
}

impl Party {
    /// A group whose members are all out.
    pub(super) fn of(group: Group) -> Self {
        Self {
            out: group.others.len(),
            group,
            walked_s: 0.0,
            halts: 0,
            told: 0,
            crumbs: VecDeque::new(),
            door: None,
        }
    }

    /// A group that comes out of a door one after the other, after whoever leads it.
    pub(super) fn out_of(group: Group, door: Geodetic) -> Self {
        Self {
            out: 0,
            door: Some(door),
            ..Self::of(group)
        }
    }
}

/// Somebody's walk with somebody else.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Beside {
    /// The number of whoever leads.
    pub(super) who: u64,
    /// Which place in the group is theirs, from 1.
    place: usize,
    kind: GroupKind,
    /// Whether they walk behind each other, where a wall leaves no room beside.
    is_behind: bool,
    /// Whether they stand where the group has stopped and film.
    pub(super) films: bool,
}

/// A group's stop, as whoever leads it has it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Halt {
    /// Which way they look, to the others, as a compass direction in radians.
    pub(super) faces_rad: f64,
    /// Which of the ways to stand it is.
    way: usize,
    /// How long it lasts and how much longer, in seconds.
    for_s: f64,
    pub(super) left_s: f64,
    /// Whether the others are visitors, and how many there are.
    is_tour: bool,
    many: usize,
    /// How many things the guide has said here.
    said: u32,
}

impl Halt {
    /// Where one of the others stands when whoever leads is at a place, and which way they
    /// look, as a compass direction in radians.
    fn spot(&self, at: Geodetic, place: usize) -> (Geodetic, f64) {
        let index = place.saturating_sub(1);
        let is_wide = self.way == 0;
        // With less room they stand in two rows.
        let (index, many, further_m) = if is_wide {
            (index, self.many, 0.0)
        } else {
            let row = index % 2;
            let many = (self.many + 1 - row) / 2;
            (index / 2, many, row as f64 * SECOND_ROW_M)
        };
        let from_middle = index as f64 - (many.max(1) - 1) as f64 * 0.5;
        let (aside_rad, away_m) = if self.is_tour {
            let (round_rad, off_m) = ROUND_GUIDE[usize::from(!is_wide)];
            let step_rad = 2.0 * round_rad / (many.max(2) - 1) as f64;
            (from_middle * step_rad, off_m + further_m)
        } else {
            let (aside_m, ahead_m) = (from_middle * PICTURE_APART_M, PICTURE_OFF_M + further_m);
            (aside_m.atan2(ahead_m), hypot(aside_m, ahead_m))
        };
        let way_rad = self.faces_rad + aside_rad;
        let (east, north) = (way_rad.sin() * away_m, way_rad.cos() * away_m);
        let to = offset(&LocalFrame::at(at), east, north, at.height_m);
        (to, way_rad + std::f64::consts::PI)
    }
}

/// What whoever walks with somebody has to know of them.
#[derive(Debug, Clone, Copy)]
pub(super) struct Ahead {
    /// Where whoever leads is.
    pub(super) place: Geodetic,
    /// Where the one who follows is to be, and which way to look there, as a compass
    /// direction in radians.
    pub(super) to: Geodetic,
    pub(super) faces_rad: f64,
    pub(super) speed_m_s: f64,
    /// Whether the group has stopped there.
    stands: bool,
}

/// How many people are out together, for checks and tools.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GroupWatch {
    /// How many groups there are now of each kind: pairs, families, friends and tours.
    pub now: [usize; 4],
    /// How many are out with somebody who leads.
    pub others: usize,
    /// The most who followed one person at once.
    pub largest: usize,
    /// How far from their places those are in the middle who follow somebody, in metres.
    pub off_m: f64,
    /// How many times somebody has stopped to take a picture of the others.
    pub pictures: u32,
    /// How many times a guide has stopped.
    pub stops: u32,
    /// How many things guides have told.
    pub told: u32,
    /// How many of those were heard by a player.
    pub heard: u32,
    /// How many times somebody has found their group again.
    pub joined: u32,
    /// How many times a group has gone into a house together.
    pub came_home: u32,
    /// How many have come out of a house or a car after somebody.
    pub came_out: u32,
    /// How many wait before a school.
    pub at_gates: usize,
    /// How many carry things into or out of a house.
    pub movers: usize,
    /// How many trucks stand at the kerb for them.
    pub trucks: usize,
    /// How many boxes they have carried.
    pub boxes: u32,
}

/// Which of the counts of a watch a kind of group has.
fn index_of(kind: GroupKind) -> usize {
    match kind {
        GroupKind::Pair => 0,
        GroupKind::Family => 1,
        GroupKind::Friends => 2,
        GroupKind::Tour => 3,
    }
}

/// How far to the side and how far behind whoever leads the one at a place in the group
/// walks, in metres.
fn row_of(with: &Beside, rules: &GroupRules, apart_m: f64) -> (f64, f64) {
    if with.is_behind {
        return (0.0, with.place as f64 * apart_m * BEHIND_TIMES);
    }
    let is_odd = !with.place.is_multiple_of(2);
    if with.kind == GroupKind::Tour {
        let row = with.place.div_ceil(2) as f64;
        let aside_m = if is_odd { 0.55 } else { -0.55 } * apart_m;
        return (aside_m, row * rules.rows_apart_m + BEHIND_GUIDE_M);
    }
    let aside_m = if is_odd { apart_m } else { 0.0 };
    (aside_m, (with.place / 2) as f64 * rules.rows_apart_m)
}

impl Person {
    /// Whether they show visitors round.
    pub(super) fn leads_tour(&self) -> bool {
        let party = self.party.as_ref();
        party.is_some_and(|party| party.group.kind == GroupKind::Tour)
    }

    /// The stop of the group they lead, if it has stopped.
    fn halt(&self) -> Option<&Halt> {
        match &self.music {
            Some(Music::Halts(halt)) => Some(halt),
            _ => None,
        }
    }

    /// Whether they hold their phone up to take a picture of those who are with them.
    pub(super) fn takes_picture(&self) -> bool {
        self.halt().is_some_and(|halt| {
            // They have a look at them first, and at the picture afterwards.
            !halt.is_tour && (1.5..halt.for_s - 1.5).contains(&(halt.for_s - halt.left_s))
        })
    }

    /// The place so many metres behind them on the way they have come, and which way they went
    /// there, as a compass direction in radians.
    fn behind(&self, behind_m: f64) -> ((f64, f64), f64) {
        let frame = LocalFrame::at(self.place);
        let crumbs = self.party.iter().flat_map(|party| &party.crumbs);
        let (mut at, mut heading_rad, mut left_m) = ((0.0, 0.0), self.heading_rad, behind_m);
        for crumb in crumbs {
            let local = frame.to_local(crumb.to_ecef());
            let (east, north) = (local.x, -local.z);
            let step = (at.0 - east, at.1 - north);
            let step_m = hypot(step.0, step.1);
            if step_m < 0.05 {
                continue;
            }
            heading_rad = step.0.atan2(step.1);
            if step_m >= left_m {
                let share = left_m / step_m;
                return ((at.0 - step.0 * share, at.1 - step.1 * share), heading_rad);
            }
            left_m -= step_m;
            at = (east, north);
        }
        // Nobody is behind the door they come out of.
        if self
            .party
            .as_ref()
            .is_some_and(|party| party.door.is_some())
        {
            left_m = 0.0;
        }
        let back = (heading_rad.sin() * left_m, heading_rad.cos() * left_m);
        ((at.0 - back.0, at.1 - back.1), heading_rad)
    }

    /// Where somebody is to be who walks with them, and which way to look there, as a compass
    /// direction in radians.
    fn place_beside(&self, with: &Beside, rules: &GroupRules, apart_m: f64) -> (Geodetic, f64) {
        if let Some(halt) = self.halt() {
            return halt.spot(self.place, with.place);
        }
        // Away from the road, and on a path without cars to its middle.
        let away = if self.on_wide_path { -1.0 } else { 1.0 };
        let side = away * 1.0_f64.copysign(self.walker.side_m);
        let aside = |frame: &LocalFrame, (east, north): (f64, f64), way_rad: f64, aside_m: f64| {
            let (sin, cos) = way_rad.sin_cos();
            let (east, north) = (east + cos * aside_m * side, north - sin * aside_m * side);
            offset(frame, east, north, self.place.height_m)
        };
        if let Some(visit) = self.visit().filter(|visit| visit.is_inside()) {
            // At a door they leave the way free for others.
            let aside_m = apart_m * with.place as f64 + WAITS_ASIDE_M;
            let frame = LocalFrame::at(visit.before());
            return (
                aside(&frame, (0.0, 0.0), self.heading_rad, aside_m),
                self.heading_rad,
            );
        }
        let (aside_m, behind_m) = row_of(with, rules, apart_m);
        let (at, heading_rad) = self.behind(behind_m);
        let frame = LocalFrame::at(self.place);
        (aside(&frame, at, heading_rad, aside_m), heading_rad)
    }
}

/// Nobody walks beside somebody nearer to a large thing than this, in metres, nor within so many
/// metres of coming to one.
const OFF_LARGE_M: f64 = 0.35;
const LOOKS_ON_M: f64 = 1.5;

impl Town {
    /// Where everybody who walks with somebody is to be, by their number.
    pub(super) fn walked_with(&self) -> BTreeMap<u64, Ahead> {
        let following = |person: &Person| match &person.music {
            Some(Music::Beside(with)) => Some((person.id, *with)),
            _ => None,
        };
        let follow: Vec<(u64, Beside)> = self.people.iter().filter_map(following).collect();
        if follow.is_empty() {
            return BTreeMap::new();
        }
        let lead: BTreeMap<u64, &Person> = self
            .people
            .iter()
            .filter(|person| follow.iter().any(|(_, with)| with.who == person.id))
            .map(|person| (person.id, person))
            .collect();
        let apart_m = self.daily.together_apart_m;
        let ahead = follow.iter().filter_map(|(id, with)| {
            let leader = lead.get(&with.who)?;
            let (to, faces_rad) = leader.place_beside(with, &self.groups, apart_m);
            let ahead = Ahead {
                place: leader.place,
                to,
                faces_rad,
                speed_m_s: leader.walker.speed_m_s,
                stands: leader.halt().is_some(),
            };
            Some((*id, ahead))
        });
        ahead.collect()
    }

    /// Has those who walk beside somebody walk behind them where there is a wall beside them
    /// or something large, or the ground falls away.
    pub(super) fn find_room_beside(&mut self, ground: &GroundTiles, large: &[Large]) {
        for person in &mut self.people {
            if let Some(Music::Beside(with)) = &mut person.music {
                with.is_behind = false;
            }
        }
        for (id, ahead) in self.walked_with() {
            let has_room = ahead.stands || is_level(ground, ahead.place, ahead.to);
            let to = ahead.to.to_ecef();
            let (sin, cos) = ahead.faces_rad.sin_cos();
            let soon = LocalFrame::at(ahead.to).direction_to_world(DVec3::new(sin, 0.0, -cos));
            let soon = to + soon * LOOKS_ON_M;
            let mut large = large.iter();
            let is_shut = !ahead.stands
                && large.any(|it| it.is_met(to, OFF_LARGE_M) || it.is_met(soon, OFF_LARGE_M));
            if has_room && !is_shut && !is_in_building(ground, ahead.to) {
                continue;
            }
            let person = self.people.iter_mut().find(|person| person.id == id);
            if let Some(Music::Beside(with)) = person.and_then(|person| person.music.as_mut()) {
                with.is_behind = true;
            }
        }
    }

    /// Where those stand who are in a group that has stopped.
    pub(super) fn stand_in_groups(&self) -> Vec<Geodetic> {
        let halted: Vec<u64> = self
            .people
            .iter()
            .filter(|person| person.halt().is_some())
            .map(|person| person.id)
            .collect();
        if halted.is_empty() {
            return Vec::new();
        }
        let stands = |person: &&Person| {
            let leader = person.beside().unwrap_or(person.id);
            halted.contains(&leader)
        };
        let there = self.people.iter().filter(stands);
        there.map(|person| person.place).collect()
    }

    /// Where those are who are still on a road that whoever leads them has crossed or is
    /// crossing.
    pub(super) fn following_across(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.people
            .iter()
            .filter(|person| person.beside().is_some())
            .map(|person| person.place)
            .filter(|at| is_on_road(&self.stretches, *at))
    }

    /// Puts those who are out with somebody already there into their places round them.
    pub(super) fn bring_company(&mut self, leader: u64, party: Party, world: &mut World) {
        let kind = party.group.kind;
        let others = party.group.others.clone();
        let apart_m = self.daily.together_apart_m;
        let Some(index) = self.people.iter().position(|person| person.id == leader) else {
            return;
        };
        let has_door = party.door.is_some();
        if let Some(person) = self.people.get_mut(index) {
            person.party = Some(party);
        }
        if has_door {
            return;
        }
        for (number, (id, _)) in others.into_iter().enumerate() {
            let Some(person) = self.people.get(index) else {
                return;
            };
            let with = Beside {
                who: leader,
                place: number + 1,
                kind,
                is_behind: false,
                films: false,
            };
            let (at, faces_rad) = person.place_beside(&with, &self.groups, apart_m);
            self.follows(id, with, (at, faces_rad), world);
        }
    }

    /// Puts somebody out who walks with somebody, unless they are about already.
    fn follows(
        &mut self,
        id: u64,
        with: Beside,
        (at, faces_rad): (Geodetic, f64),
        world: &mut World,
    ) -> bool {
        let is_about = self.people.iter().any(|person| person.id == id)
            || self.passengers.iter().any(|along| along.is(id));
        if is_about {
            return false;
        }
        let mut person = self.someone_at(id, at, faces_rad, world);
        person.music = Some(Music::Beside(with));
        self.people.push(person);
        // All go as fast as the slowest of them.
        let speed_m_s = self
            .people
            .last()
            .map_or(f64::MAX, |it| it.walker.speed_m_s);
        if let Some(leader) = self.people.iter_mut().find(|it| it.id == with.who) {
            leader.walker.speed_m_s = leader.walker.speed_m_s.min(speed_m_s);
        }
        true
    }

    /// Has whoever leads a group know the way they came, for `dt` seconds.
    pub(super) fn step_parties(&mut self, dt: f64) {
        for person in &mut self.people {
            let (here, is_free) = (person.place, person.is_walking());
            let Some(party) = &mut person.party else {
                continue;
            };
            if is_free {
                party.walked_s += dt;
            }
            let has_moved = party
                .crumbs
                .front()
                .is_none_or(|last| apart(*last, here).0 > CRUMB_EVERY_M);
            if has_moved {
                party.crumbs.push_front(here);
                party.crumbs.truncate(CRUMBS);
            }
        }
    }

    /// The guides who have come out since this was last asked: how many each shows round, and
    /// where they are.
    pub(super) fn new_tours(&mut self) -> Vec<(usize, Geodetic)> {
        let guides = self.people.iter().filter_map(|person| {
            let party = person.party.as_ref()?;
            let is_tour = party.group.kind == GroupKind::Tour;
            is_tour.then_some((person.id, party.group.others.len(), person.place))
        });
        let guides: Vec<_> = guides.collect();
        let new = guides
            .iter()
            .filter(|(id, ..)| !self.guides_out.contains(id));
        let new = new.map(|(_, many, at)| (*many, *at)).collect();
        self.guides_out = guides.iter().map(|(id, ..)| *id).collect();
        new
    }

    /// Has the groups come out of their doors, find each other again, and stop, looked over
    /// twice a second. Nobody stops who is in `busy`.
    pub(super) fn look_after_parties(
        &mut self,
        busy: &[u64],
        ground: &GroundTiles,
        world: &mut World,
    ) {
        let led: Vec<u64> = self
            .people
            .iter()
            .filter(|person| {
                person.party.is_some()
                    && person.composure == Composure::Calm
                    && person.hired.is_none()
            })
            .map(|person| person.id)
            .collect();
        for leader in led {
            self.come_out_after(leader, ground, world);
            self.find_again(leader);
            if !busy.contains(&leader) {
                self.look_for_halt(leader, ground);
            }
        }
    }

    /// Has the next of a group come out of the door once there is room.
    fn come_out_after(&mut self, leader: u64, ground: &GroundTiles, world: &mut World) {
        let Some(person) = self.people.iter_mut().find(|person| person.id == leader) else {
            return;
        };
        let here = person.place;
        let Some((party, door)) = person
            .party
            .as_mut()
            .and_then(|party| party.door.map(|door| (party, door)))
        else {
            return;
        };
        let Some((id, _)) = party.group.others.get(party.out).copied() else {
            // Once all are out and well away the door is nothing to them.
            if apart(door, here).0 > party.out as f64 * COMES_OUT_EVERY_M + 2.0 {
                party.door = None;
            }
            return;
        };
        if apart(door, here).0 < (party.out + 1) as f64 * COMES_OUT_EVERY_M {
            return;
        }
        party.out += 1;
        let with = Beside {
            who: leader,
            place: party.out,
            kind: party.group.kind,
            is_behind: false,
            films: false,
        };
        let mut at = door;
        if let Some(height_m) = ground.walked_on_m(at.latitude_rad, at.longitude_rad, here.height_m)
        {
            at.height_m = height_m;
        }
        let faces_rad = person.heading_rad;
        let came = self.follows(id, with, (at, faces_rad), world);
        self.group_watch.came_out += u32::from(came);
    }

    /// Has those who lost their group and are near it again join it.
    fn find_again(&mut self, leader: u64) {
        let Some(person) = self.people.iter().find(|person| person.id == leader) else {
            return;
        };
        let (here, height_m) = (person.place, person.place.height_m);
        let Some(party) = person.party.as_ref().filter(|_| person.crossing.is_none()) else {
            return;
        };
        let (kind, out) = (party.group.kind, party.out);
        let theirs: Vec<u64> = party.group.others.iter().map(|(id, _)| *id).collect();
        for (number, id) in theirs.into_iter().enumerate().take(out) {
            let Some(person) = self.people.iter_mut().find(|person| person.id == id) else {
                continue;
            };
            let is_near = apart(here, person.place).0 < self.groups.joins_within_m
                && (height_m - person.place.height_m).abs() < 2.0 * LEVEL_WITHIN_M;
            if person.is_free() && person.home.is_none() && is_near {
                person.music = Some(Music::Beside(Beside {
                    who: leader,
                    place: number + 1,
                    kind,
                    is_behind: false,
                    films: false,
                }));
                self.group_watch.joined += 1;
            }
        }
    }

    /// Has a group stop where there is room, if it is time.
    fn look_for_halt(&mut self, leader: u64, ground: &GroundTiles) {
        let rules = self.groups;
        let many = self
            .people
            .iter()
            .filter(|person| person.beside() == Some(leader))
            .count();
        let Some(index) = self.people.iter().position(|person| person.id == leader) else {
            return;
        };
        let halt = self.people.get(index).and_then(|person| {
            let party = person.party.as_ref()?;
            let kind = party.group.kind;
            let is_due = many > 0
                && person.is_walking()
                && person.home.is_none()
                && rules.halts(person.id, kind, party.walked_s, party.halts);
            // Visitors do not stand across a path that others go along, but beside it.
            let stretch = self.stretches.get(&person.tile)?.get(person.stretch);
            let is_on_path = stretch.is_some_and(|it| it.kind == RoadKind::Path && !it.is_on_foot);
            let faces_rad = if kind == GroupKind::Tour && is_on_path {
                person.off_its_way_rad()
            } else {
                person.heading_rad + std::f64::consts::PI
            };
            is_due.then_some((person.place, faces_rad, kind))
        });
        let Some((at, faces_rad, kind)) = halt else {
            return;
        };
        let for_s = rules.stands_s(kind);
        let fits = (0..ROUND_GUIDE.len()).find_map(|way| {
            let halt = Halt {
                faces_rad,
                way,
                for_s,
                left_s: for_s,
                is_tour: kind == GroupKind::Tour,
                many,
                said: 0,
            };
            let has_room = (1..=many).all(|place| {
                let (spot, _) = halt.spot(at, place);
                is_level(ground, at, spot)
                    && !is_on_road(&self.stretches, spot)
                    && !is_in_building(ground, spot)
                    && !is_by_a_car(&self.parked, spot)
            });
            has_room.then_some(halt)
        });
        let Some(person) = self.people.get_mut(index) else {
            return;
        };
        let Some(party) = &mut person.party else {
            return;
        };
        let Some(halt) = fits else {
            party.walked_s -= LOOKS_AGAIN_S;
            return;
        };
        party.walked_s = 0.0;
        party.halts += 1;
        person.music = Some(Music::Halts(halt));
        // Whoever is missing leaves no gap.
        let mut place = 0;
        for other in &mut self.people {
            if let Some(Music::Beside(with)) = &mut other.music
                && with.who == leader
            {
                place += 1;
                with.place = place;
            }
        }
        if kind == GroupKind::Tour {
            self.group_watch.stops += 1;
        } else {
            self.group_watch.pictures += 1;
        }
    }

    /// Has everybody who is with one of `leaders` go into the same house.
    pub(super) fn come_home_with(&mut self, leaders: &[(u64, Home)]) {
        for (leader, home) in leaders {
            let mut came = false;
            for person in &mut self.people {
                if person.beside() == Some(*leader) {
                    person.home = Some(home.in_the_street());
                    person.music = Some(Music::Leaves);
                    came = true;
                }
            }
            self.group_watch.came_home += u32::from(came);
        }
    }

    /// Counts for checks and tools who is out with whom.
    pub(super) fn note_parties(&mut self) {
        let mut follow: BTreeMap<u64, (GroupKind, usize)> = BTreeMap::new();
        let mut off_m = 0.0;
        let ahead = self.walked_with();
        for person in &self.people {
            let Some(Music::Beside(with)) = &person.music else {
                continue;
            };
            follow.entry(with.who).or_insert((with.kind, 0)).1 += 1;
            if let Some(ahead) = ahead.get(&person.id) {
                off_m += apart(person.place, ahead.to).0;
            }
        }
        self.count_moves();
        let watch = &mut self.group_watch;
        watch.at_gates = self.people.iter().filter(|it| it.waits_at_gate()).count();
        watch.now = [0; 4];
        for (kind, _) in follow.values() {
            if let Some(count) = watch.now.get_mut(index_of(*kind)) {
                *count += 1;
            }
        }
        watch.others = follow.values().map(|(_, many)| many).sum();
        let most = follow.values().map(|(_, many)| *many).max().unwrap_or(0);
        watch.largest = watch.largest.max(most);
        watch.off_m = off_m / watch.others.max(1) as f64;
    }

    /// Notes whether guides are out now. Tours that begin while somebody is
    /// about do so out of sight.
    pub(super) fn set_tours(&mut self, on: bool) {
        if on && !self.tours_are_on && self.has_looked_for_tours {
            let slots = self.stretches.tiles_mut().flat_map(|(_, list)| list);
            for slot in slots.flat_map(|stretch| &mut stretch.slots) {
                slot.has_left |= slot.walk.is_some();
            }
        }
        self.has_looked_for_tours = true;
        self.tours_are_on = on;
    }

    /// Where guides are now.
    pub(super) fn guides_at(&self) -> Vec<Geodetic> {
        let guides = self.people.iter().filter(|person| person.leads_tour());
        guides.map(|person| person.place).collect()
    }

    /// What somebody of a number says of those they are out with, of what brings them here,
    /// or of what has changed in their life lately.
    fn company_of(&self, id: u64) -> Option<String> {
        let person = self.people.iter().find(|person| person.id == id)?;
        if person.waits_at_gate() {
            return Some(AT_THE_GATE.to_owned());
        }
        if let Some(line) = person.speaks_of_moving() {
            return Some(line.to_owned());
        }
        let leader = person.beside().unwrap_or(id);
        let others = self
            .people
            .iter()
            .filter(|other| other.id != id)
            .filter(|other| other.id == leader || other.beside() == Some(leader));
        let names: Vec<&str> = others
            .map(|other| super::given(&other.identity))
            .take(TELLS_OF)
            .collect();
        let lead = self.people.iter().find(|person| person.id == leader);
        let kind = lead.and_then(|lead| Some(lead.party.as_ref()?.group.kind));
        let company = kind.and_then(|kind| company_line(kind, leader == id, &names));
        company.or_else(|| {
            let walks = self.stretches.get(&person.tile);
            let walk = walks.and_then(|walks| walks.get(person.stretch));
            let slot = walk.and_then(|walk| walk.slots.get(person.slot));
            let number = slot.map(|slot| slot.number);
            let change = self.life.changed(id, number, self.today)?;
            Some(change.words().to_owned())
        })
    }

    /// What guides who have stopped say now, where they are, and their names.
    fn guides_speak(&mut self, lore: &Lore) -> Vec<(Geodetic, String)> {
        let mut said = Vec::new();
        for person in &mut self.people {
            let Some(Music::Halts(halt)) = &mut person.music else {
                continue;
            };
            let begins_s = SPEAKS_AFTER_S + f64::from(halt.said) * SPEAKS_FOR_S;
            let has_time = halt.left_s > SPEAKS_FOR_S * 0.5;
            if !halt.is_tour || !has_time || halt.for_s - halt.left_s < begins_s {
                continue;
            }
            halt.said += 1;
            if let Some(party) = &mut person.party
                && let Some(line) =
                    lore.guide_line(&person.identity, party.told, person.place.to_ecef())
            {
                party.told += 1;
                let name = super::given(&person.identity);
                said.push((person.place, format!("{name}: {line}")));
            }
        }
        self.group_watch.told += said.len() as u32;
        said
    }
}

impl Person {
    /// The way straight off the middle of the path they walk, on their side of it, as a compass
    /// direction in radians.
    fn off_its_way_rad(&self) -> f64 {
        let local = self.frame.to_local(self.place.to_ecef());
        let (east, north) = (local.x, -local.z);
        let from_middle = self
            .line
            .windows(2)
            .filter_map(|side| {
                let ((x, y), (to_x, to_y)) = (*side.first()?, *side.last()?);
                let (along_x, along_y) = (to_x - x, to_y - y);
                let square = (along_x * along_x + along_y * along_y).max(f64::MIN_POSITIVE);
                let share = ((east - x) * along_x + (north - y) * along_y) / square;
                let share = share.clamp(0.0, 1.0);
                Some((east - x - along_x * share, north - y - along_y * share))
            })
            .min_by(|a, b| hypot(a.0, a.1).total_cmp(&hypot(b.0, b.1)));
        match from_middle {
            Some((east_m, north_m)) if hypot(east_m, north_m) > ON_THE_MIDDLE_M => {
                east_m.atan2(north_m)
            }
            _ => self.heading_rad + std::f64::consts::FRAC_PI_2,
        }
    }
}

/// Whether the ground at a place is about as high as at another.
fn is_level(ground: &GroundTiles, from: Geodetic, to: Geodetic) -> bool {
    ground
        .surface_m(to.latitude_rad, to.longitude_rad, from.height_m)
        .is_some_and(|height_m| (height_m - from.height_m).abs() < LEVEL_WITHIN_M)
}

impl Slot {
    /// Settles who shows visitors round here on the day of a number, if it is a place for that.
    pub(super) fn settle_tour(&mut self, day: u64, rules: &GroupRules) {
        let Some(walk) = self
            .walk
            .filter(|_| !self.out && self.tour_day != Some(day))
        else {
            return;
        };
        self.tour_day = Some(day);
        self.tour = rules.tour_on(walk, day).map(|(guide, group)| {
            self.id = guide;
            group
        });
    }
}

impl PlayServer {
    /// Has players near a guide who speaks hear it, at so many seconds of play.
    pub(super) fn hear_guides(&mut self, seconds: f64, context: &mut ServerContext<'_>) {
        for (at, line) in self.town.guides_speak(&self.config.lore) {
            self.noise.make(NoiseKind::Says, at.to_ecef(), 0.0);
            for player in self.players.values_mut() {
                let (away_m, up_m) = apart(at, player.place);
                let is_quiet = player
                    .said
                    .as_ref()
                    .is_none_or(|(_, until)| *until < seconds);
                if is_quiet && away_m < HEARD_WITHIN_M && up_m.abs() < HEARD_WITHIN_M * 0.25 {
                    player.said = Some((line.clone(), seconds + SHOWN_FOR_S));
                    self.town.group_watch.heard += 1;
                }
            }
        }
        self.town.note_parties();
        context.world.insert_resource(self.town.group_watch);
    }

    /// What somebody of a number says of whom they are out with or of what is new with them, if
    /// there is anything.
    pub(super) fn company_said_by(&self, id: u64) -> Option<String> {
        self.town.company_of(id)
    }
}

impl Beside {
    /// Whether they film while the group stands at `ahead`, when they have a number.
    pub(super) fn is_to_film(&self, id: u64, ahead: Option<&Ahead>) -> bool {
        self.kind == GroupKind::Tour
            && ahead.is_some_and(|ahead| ahead.stands)
            && id.is_multiple_of(FILMS_ONE_IN)
    }
}

/// Everything people say of those they are out with, of what brings them here, and of what is
/// new with them, for the check of the phrase books. The names are numbers.
#[cfg(test)]
pub(super) fn everything_said_of_company() -> Vec<String> {
    use ow_agents::{Change, Occupation};
    let mut lines: Vec<String> = vec![AT_THE_GATE.to_owned()];
    lines.extend(super::moving::SAID.map(str::to_owned));
    lines.extend(ow_agents::Quarrel::all_lines().map(str::to_owned));
    for kind in [
        GroupKind::Pair,
        GroupKind::Family,
        GroupKind::Friends,
        GroupKind::Tour,
    ] {
        for names in [&["1"][..], &["1", "2"], &["1", "2", "3"]] {
            lines.extend(
                [true, false]
                    .iter()
                    .filter_map(|leads| company_line(kind, *leads, names)),
            );
        }
    }
    let jobs = [
        Occupation::Office,
        Occupation::ShopStaff,
        Occupation::Student,
        Occupation::Outdoor,
    ];
    let changes = jobs.map(Change::NewWork);
    let changes = changes
        .into_iter()
        .chain([Change::Retired, Change::MovedHere]);
    lines.extend(changes.map(|change| change.words().to_owned()));
    lines
}
