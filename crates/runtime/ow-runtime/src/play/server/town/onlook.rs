//! What people stop in the street to look at: a fire, water that shoots out of a broken
//! hydrant, someone who is helped, police or firefighters at work. They stay some way off,
//! on the side they came from, and some film it with their phones.

use super::Person;
use super::buskers::{Stage, StageKind};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::damage::Damage;
use ow_agents::Seen;
use ow_destruction::ObjectKind;
use ow_geo::Geodetic;
use ow_math::DVec3;
use ow_port_telemetry::Severity;
use std::f64::consts::TAU;

/// How many places there are in a ring round what has happened, and how many rings.
pub(super) const ROUND: usize = 20;
pub(super) const ROWS: usize = 2;
/// How much further off the next ring is, in metres.
const ROW_M: f64 = 1.7;
/// How far off people stay from a fire, from water that shoots up, from someone who is
/// helped, and from those who have come to help, in metres.
const FROM_FIRE_M: u8 = 15;
const FROM_WATER_M: u8 = 9;
const FROM_HURT_M: u8 = 6;
const FROM_HELPERS_M: u8 = 8;
/// The same for two who quarrel.
pub(super) const FROM_QUARREL_M: u8 = 4;
/// Fires nearer each other than this, in metres, are looked at as one.
const ONE_FIRE_M: f64 = 30.0;
/// The most fires that are looked at at once.
const FIRES_MOST: usize = 6;
/// How far off players people still stop, in metres.
const SEEN_WITHIN_M: f64 = 250.0;
/// Mixed into the numbers of each kind, so that no two are the same.
const HURT: u64 = 0x6875_7274 << 32;
const GATE: u64 = 0x6761_7465 << 32;
const HELPERS: u64 = 0x6865_6c70 << 32;
const WATER: u64 = 0x7761_7465 << 32;
const ICE_CREAM: u64 = 0x636f_6e65 << 32;
const FIRE: u64 = 0x6669_7265 << 32;

/// What it is that people look at from so many metres off.
pub(super) fn seen_from(off_m: u8) -> Seen {
    match off_m {
        FROM_FIRE_M => Seen::Fire,
        FROM_WATER_M => Seen::Water,
        FROM_HURT_M => Seen::Hurt,
        FROM_QUARREL_M => Seen::Quarrel,
        _ => Seen::Helpers,
    }
}

/// A place round something, by how far to the side of straight ahead it is, in radians, and
/// how far off, in metres.
pub(super) fn round_it(place: usize, off_m: u8) -> (f64, f64) {
    let (row, number) = (place / ROUND, place % ROUND);
    // Between two of those in front, and nobody quite in line.
    let uneven = ((place * 7) % 5) as f64 / 5.0 - 0.4;
    let turn = (number as f64 + row as f64 * 0.5 + uneven * 0.3) / ROUND as f64;
    (
        turn * TAU,
        f64::from(off_m) + (row as f64 + uneven * 0.5) * ROW_M,
    )
}

/// The number of a place, which stays the same while nothing moves.
fn number_of(at: Geodetic) -> u64 {
    let (north, east) = (at.latitude_deg() * 1e5, at.longitude_deg() * 1e5);
    ((north.round() as i64 as u64) << 24) ^ (east.round() as i64 as u64 & 0xff_ffff)
}

impl PlayServer {
    /// What there is to look at near `players`.
    pub(super) fn sights(&self, players: &[DVec3]) -> Vec<Stage> {
        let sight = |id: u64, at: Geodetic, off_m: u8| Stage {
            id,
            at,
            faces_rad: 0.0,
            kind: StageKind::Sight(off_m),
        };
        let mut sights: Vec<Stage> = Vec::new();
        let hurt = self.medics.lies();
        sights.extend(hurt.map(|(who, at)| sight(HURT ^ who, at, FROM_HURT_M)));
        let helpers = self.traffic.at_errands();
        sights.extend(helpers.map(|(id, at)| sight(HELPERS ^ id, at, FROM_HELPERS_M)));
        let water = self.hydrants.places();
        sights.extend(water.map(|at| sight(WATER ^ number_of(at), at, FROM_WATER_M)));
        let near = |at: Geodetic| {
            let at = at.to_ecef();
            players.iter().any(|eye| eye.distance(at) < SEEN_WITHIN_M)
        };
        sights.extend(self.town.quarrels_to_see());
        sights.retain(|sight| near(sight.at));
        let windows = self.traffic.windows_that_sell();
        sights.extend(windows.map(|(id, at, faces_rad)| Stage {
            id: ICE_CREAM ^ id,
            at,
            faces_rad,
            kind: StageKind::IceCream,
        }));
        let gates = self.traffic.gates().filter(|gate| near(gate.at));
        sights.extend(gates.map(|gate| Stage {
            id: GATE ^ gate.id,
            at: gate.at,
            faces_rad: gate.faces_rad,
            kind: StageKind::Gate,
        }));
        let mut fires: Vec<Stage> = Vec::new();
        for (tile, things) in self.damage.book.tiles() {
            let mut burning = things
                .burning()
                .filter(|key| key.kind == ObjectKind::Tree)
                .peekable();
            if burning.peek().is_none() {
                continue;
            }
            let Some(built) = self.ground.built_tile(tile) else {
                continue;
            };
            let alight = built.trees.iter().enumerate().filter(|(index, _)| {
                let key = Damage::tree_key(*index as u32);
                things.condition(key).burning
            });
            for (_, tree) in alight {
                let at = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    f64::from(tree.base_m),
                );
                let place = at.to_ecef();
                let is_new = fires
                    .iter()
                    .all(|fire| fire.at.to_ecef().distance(place) > ONE_FIRE_M);
                if fires.len() < FIRES_MOST && is_new && near(at) {
                    fires.push(sight(FIRE ^ number_of(at), at, FROM_FIRE_M));
                }
            }
        }
        let cars = self.cars_alight().into_iter();
        let cars = cars.filter(|(_, at)| near(*at)).take(FIRES_MOST);
        sights.extend(cars.map(|(id, at)| sight(FIRE ^ u64::from(id) << 8, at, FROM_FIRE_M)));
        sights.extend(fires);
        sights
    }

    /// Where those from the street who buy from an ice cream truck stand or are to stand, in
    /// Earth-centred metres.
    pub(in crate::play::server) fn who_buys(&self) -> Vec<DVec3> {
        let places = self.town.people.iter().filter_map(Person::buys_at);
        places.map(|at| at.to_ecef()).collect()
    }

    /// Says so when the first of them stands there and looks on.
    pub(super) fn note_onlookers(&mut self, context: &mut ServerContext<'_>) {
        let there = self.town.people.iter().find(|person| person.looks_on());
        let begins = there.filter(|_| !self.town.is_looked_at);
        if let Some(at) = begins.map(|person| person.place) {
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "people stop to look at what has happened, at {:.5}, {:.5}",
                    at.latitude_deg(),
                    at.longitude_deg()
                ),
            );
        }
        self.town.is_looked_at = there.is_some();
        let mut buyers = self.town.people.iter();
        let buyer = buyers.find(|person| person.buys_at().is_some_and(|at| person.is_at(at)));
        if let Some(at) = buyer
            .filter(|_| !self.town.is_bought_from)
            .map(|person| person.place)
        {
            let line = format!(
                "people line up at an ice cream truck, at {:.5}, {:.5}",
                at.latitude_deg(),
                at.longitude_deg()
            );
            let telemetry = &mut context.ports.telemetry;
            telemetry.log(Severity::Info, "play", &line);
        }
        self.town.is_bought_from = buyer.is_some();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_stand_round_it_and_not_in_each_other() {
        let places: Vec<(f64, f64)> = (0..ROUND * ROWS)
            .map(|place| {
                let (aside_rad, away_m) = round_it(place, FROM_HURT_M);
                assert!((5.0..9.0).contains(&away_m), "{away_m}");
                (aside_rad.sin() * away_m, aside_rad.cos() * away_m)
            })
            .collect();
        for (number, a) in places.iter().enumerate() {
            for b in &places[..number] {
                let apart_m = (a.0 - b.0).hypot(a.1 - b.1);
                assert!(apart_m > 0.9, "{apart_m} m apart");
            }
        }
        let middle = places
            .iter()
            .fold((0.0, 0.0), |m, p| (m.0 + p.0, m.1 + p.1));
        assert!(middle.0.hypot(middle.1) / places.len() as f64 <= 0.5);
    }
}
