//! Nights out: people who stand and talk before the bars while those are open late, and more
//! of them about on the streets near by. What goes on inside is with the tables of a bar.

use super::StreetTurns;
use super::buskers::{Music, Stage, StageKind, is_in_building, is_on_road, number_of};
use super::{APPEAR_WITHIN_M, INDOORS_BEYOND_M, Town, is_by_a_car};
use crate::play::GroundTiles;
use crate::play::server::PlayServer;
use ow_agents::NightRules;
use ow_economy::ShopKind;
use ow_entity::World;
use ow_geo::Geodetic;
use ow_math::{DVec3, SeededRng, hypot};
use ow_session::ServerArea;
use std::collections::BTreeMap;

/// Where the middles of the two groups before a bar are: how far to the right of the middle of
/// them all and how far from the wall, in metres, and how far from it each of them stands.
const GROUPS_M: [(f64, f64); 2] = [(1.0, 1.0), (-1.1, 1.25)];
const ROUND_M: f64 = 0.72;
/// How many stand in one.
const IN_GROUP: usize = 4;
/// How near those who walk by come before they may stop there, in metres.
pub(super) const SEES_WITHIN_M: f64 = 7.0;
/// Mixed into the number of a bar for those who stand before it.
const BAR_SALT: u64 = 0x6261_7273 << 24;

/// What there is of it, kept as a resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NightWatch {
    /// How busy the bars are now, from 0 to 1.
    pub busy: f64,
    /// Where the doors of those are that are open near players.
    pub open: Vec<Geodetic>,
    /// How many people stand before them.
    pub outside: usize,
    /// How many times somebody who walked by has stopped there.
    pub joined: u32,
    /// How many people dance in them.
    pub dancing: usize,
}

/// The bars near the players.
#[derive(Default)]
pub(in crate::play::server) struct Nights {
    pub(in crate::play::server) rules: NightRules,
    /// How busy they are, from 0 to 1.
    pub(super) busy: f64,
    /// The bars that were seen to on a night, by the number of the shop.
    met: BTreeMap<u64, u64>,
    /// Those with people before them now.
    pub(super) on: Vec<Stage>,
    /// Where the doors of the open ones are, in Earth-centred metres.
    doors: Vec<DVec3>,
    pub(super) watch: NightWatch,
}

impl Nights {
    /// Whether somebody who would be out at a busier hour is out on the streets by a bar.
    /// `stays_in_below` is the share of people outdoors under which they stay in, and
    /// `outdoor_share` how many the weather lets out.
    pub(super) fn has_out(&self, stays_in_below: f64, home: DVec3, outdoor_share: f64) -> bool {
        let rules = &self.rules;
        self.busy > 0.0
            && stays_in_below < rules.out_share * self.busy * outdoor_share
            && (self.doors.iter()).any(|door| door.distance(home) < rules.near_within_m)
    }
}

/// Where a place before a bar is: how far to the side of straight ahead it is, in radians, how
/// far off in metres, and which way one looks there, added to the way the bar faces.
pub(super) fn stands_at(place: usize) -> (f64, f64, f64) {
    let (group, number) = (place % GROUPS_M.len(), place / GROUPS_M.len());
    let (right_m, ahead_m) = GROUPS_M[group];
    let uneven = ((place * 7) % 5) as f64 / 5.0 - 0.4;
    let turn = (number as f64 + 0.35 + uneven * 0.25) / IN_GROUP as f64 * std::f64::consts::TAU;
    let (aside_m, on_m) = (
        right_m + turn.sin() * ROUND_M,
        ahead_m + turn.cos() * ROUND_M,
    );
    (
        aside_m.atan2(on_m),
        hypot(aside_m, on_m),
        turn + std::f64::consts::PI,
    )
}

/// How many places there are before a bar.
pub(super) const PLACES: usize = GROUPS_M.len() * IN_GROUP;

impl Town {
    /// When people go out at night.
    pub(in crate::play::server) fn nights_rules(&self) -> &NightRules {
        &self.nights.rules
    }

    /// Has people stand before the bars near `players` that are open on this night, and has the
    /// streets by them busier. Nobody is seen to appear. Returns how many have come where, if
    /// any have.
    pub(super) fn set_bars_out(
        &mut self,
        (local_hours, turns): (f64, &StreetTurns),
        players: &[DVec3],
        ceded: &[ServerArea],
        ground: &GroundTiles,
        world: &mut World,
    ) -> Option<(usize, Geodetic)> {
        let rules = self.nights.rules;
        let busy = rules.busy(local_hours, turns.most_outdoors());
        self.nights.busy = busy;
        let night = rules.night(local_hours);
        let hour = local_hours.rem_euclid(24.0);
        let mut on: Vec<Stage> = Vec::new();
        let mut doors = Vec::new();
        let mut open = Vec::new();
        let mut come: Vec<(Stage, usize)> = Vec::new();
        for unit in &self.shops {
            let is_bar = unit.shop.kind == ShopKind::Bar && unit.is_indoors() && unit.is_set_up();
            if !is_bar {
                continue;
            }
            let door = unit.door.to_ecef();
            let near_m = (players.iter().map(|eye| eye.distance(door))).fold(f64::MAX, f64::min);
            let shop = number_of(unit);
            let was_met = self.nights.met.get(&shop).copied();
            if near_m > APPEAR_WITHIN_M || PlayServer::is_ceded(ceded, door) {
                self.nights.met.remove(&shop);
                continue;
            }
            // It may rain on one bar and not on another.
            let busy = rules.busy(local_hours, turns.at(door).outdoors);
            if busy <= 0.0 || !unit.shop.is_open(hour, &self.economy) {
                // Whoever stands there as they open sees them come one by one.
                self.nights.met.insert(shop, 0);
                continue;
            }
            doors.push(door);
            open.push(unit.door);
            let known = self
                .nights
                .on
                .iter()
                .find(|stage| stage.id == BAR_SALT ^ shop);
            let stage = known.copied().or_else(|| {
                let (at, faces_rad) = self.pitch_by(unit, ground)?;
                Some(Stage {
                    id: BAR_SALT ^ shop,
                    at,
                    faces_rad,
                    kind: StageKind::Bar,
                })
            });
            let Some(stage) = stage else {
                continue;
            };
            on.push(stage);
            if was_met == Some(night) {
                continue;
            }
            self.nights.met.insert(shop, night);
            if was_met.is_none() || near_m > INDOORS_BEYOND_M {
                come.push((stage, rules.crowd(shop, night, busy)));
            }
        }
        self.nights.on = on;
        self.nights.doors = doors;
        self.nights.watch.open = open;
        self.nights.watch.busy = busy;
        let mut came = None;
        for (stage, many) in come {
            let count = self.come_to_bar(&stage, (many, night), ground, world);
            if count > 0 {
                came = Some((count, stage.at));
            }
        }
        let outside = self.people.iter().filter(|person| person.is_at_bar());
        self.nights.watch.outside = outside.count();
        world.insert_resource(self.nights.watch.clone());
        came
    }

    /// Puts those who have come before a bar. Returns how many there are.
    fn come_to_bar(
        &mut self,
        stage: &Stage,
        (many, night): (usize, u64),
        ground: &GroundTiles,
        world: &mut World,
    ) -> usize {
        let mut rng = SeededRng::new(stage.id).fork(night);
        let before = self.people.len();
        for place in 0..many.min(stage.places()) {
            let (id, for_s) = (rng.next_u64(), self.nights.rules.stays(&mut rng));
            let (mut at, faces_rad) = stage.spot(place);
            let height = ground.surface_m(at.latitude_rad, at.longitude_rad, at.height_m);
            let Some(height_m) = height else {
                continue;
            };
            at.height_m = height_m;
            if is_on_road(&self.stretches, at)
                || is_in_building(ground, at)
                || is_by_a_car(&self.parked, at)
                || self.people.iter().any(|person| person.id == id)
            {
                continue;
            }
            let mut person = self.someone_at(id, at, faces_rad, world);
            person.heard = Some(stage.id);
            person.at_market = true;
            person.music = Some(Music::stops(stage, place, (at, faces_rad), for_s, 0));
            self.people.push(person);
        }
        self.people.len() - before
    }
}

impl super::Person {
    /// Whether they stand before a bar, or are on their way to those who do.
    fn is_at_bar(&self) -> bool {
        matches!(
            self.music,
            Some(Music::Stops {
                kind: StageKind::Bar,
                ..
            })
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_stand_in_two_groups_off_the_wall_and_look_at_each_other() {
        let places: Vec<(f64, f64, f64)> = (0..PLACES)
            .map(|place| {
                let (aside_rad, away_m, looks_rad) = stands_at(place);
                let (x, y) = (aside_rad.sin() * away_m, aside_rad.cos() * away_m);
                // They stand between the wall and the kerb.
                assert!((0.2..2.2).contains(&y), "{y}");
                (x, y, looks_rad)
            })
            .collect();
        for (number, a) in places.iter().enumerate() {
            let (right_m, ahead_m) = GROUPS_M[number % 2];
            let to = ((right_m - a.0), (ahead_m - a.1));
            let along = to.0 * a.2.sin() + to.1 * a.2.cos();
            assert!(along > 0.95 * ROUND_M, "{number}: {along}");
            for b in &places[..number] {
                let apart_m = (a.0 - b.0).hypot(a.1 - b.1);
                assert!(apart_m > 0.6, "{apart_m} m apart");
            }
        }
    }
}
