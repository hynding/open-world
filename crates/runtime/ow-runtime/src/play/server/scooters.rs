//! Electric scooters on hire.
//!
//! They wait by the bicycle stands of the map. Whoever takes one pays to unlock
//! it and then for each minute begun, and leaves it wherever they like. Which
//! stands have some is worked out from where they are, so everybody finds the
//! same ones. What is left lying about is collected once everybody has gone.

use super::PlayServer;
use super::Player;
use super::craft::Craft;
use super::town::is_clear_footway;
use super::traffic::tile_seed;
use crate::ServerContext;
use ow_built::FittingKind;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_vehicles::{Bike, ScooterRules};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// How near a player comes before the scooters of a stand are put out, in
/// metres.
const PUT_OUT_WITHIN_M: f64 = 120.0;
/// How far everybody has gone before a scooter is collected, in metres.
const COLLECTED_BEYOND_M: f64 = 200.0;
/// The most that are out at once.
const MOST: usize = 24;
/// How often the stands are looked at, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;
/// How far from its stand the first scooter is, and how far apart they stand,
/// in metres.
const FROM_STAND_M: f64 = 1.3;
const APART_M: f64 = 0.65;
/// How many ways out from a stand are tried.
const WAYS: u32 = 8;
/// How much higher or lower than the foot of the stand the ground under a
/// scooter may be, in metres.
const LEVEL_WITHIN_M: f64 = 0.3;
/// How long what is paid for at once lasts, in seconds.
const MINUTE_S: f64 = 60.0;
/// Mixed into a tile's number for its scooters.
const SCOOTER_SALT: u64 = 0x7363_6f6f_7465;

/// A stand by its tile and its place in the tile's list.
type StandId = (TileId, usize);

/// What someone who rides one has paid.
#[derive(Debug, Clone, Copy, Default)]
struct Hire {
    /// How long until the next minute begins, in seconds.
    left_s: f64,
    paid_cents: i64,
}

/// The scooters near the players and who hires them.
#[derive(Default)]
pub(super) struct Scooters {
    settled: BTreeSet<TileId>,
    /// The stands that have scooters, and where each is in Earth-centred
    /// metres.
    stands: BTreeMap<StandId, DVec3>,
    /// The stands whose scooters are out.
    out: BTreeSet<StandId>,
    hires: BTreeMap<PeerId, Hire>,
    ticks: u64,
    watch: ScooterWatch,
}

/// How the scooters on hire do, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScooterWatch {
    /// Where every scooter is.
    pub places: Vec<Geodetic>,
    /// How many times one was hired.
    pub hired: u32,
    /// What has been paid for them, in cents.
    pub paid_cents: i64,
}

fn cents(dollars: f64) -> i64 {
    (dollars.max(0.0) * 100.0).round() as i64
}

/// What unlocking one costs with its first minute, in cents.
fn first_cents(rules: &ScooterRules) -> i64 {
    cents(rules.unlock_price) + cents(rules.minute_price)
}

impl PlayServer {
    /// What the use control would do with a scooter.
    pub(super) fn scooter_prompt(&self, player: &Player) -> String {
        let rules = &self.gear.scooter;
        let (first, minute) = (first_cents(rules), cents(rules.minute_price));
        if player.inventory.money_cents < first {
            return format!("A scooter is {} and you are short", money_text(first));
        }
        format!(
            "Press E to hire the scooter: {} and {} a minute",
            money_text(first - minute),
            money_text(minute)
        )
    }

    /// Has a player pay for a scooter. Returns whether they could.
    pub(super) fn hires_scooter(
        &mut self,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let price_cents = first_cents(&self.gear.scooter);
        let is_paid = self
            .players
            .get_mut(&peer)
            .is_some_and(|player| player.inventory.pay(price_cents).is_ok());
        if !is_paid {
            return false;
        }
        self.scooters.hires.insert(
            peer,
            Hire {
                left_s: MINUTE_S,
                paid_cents: price_cents,
            },
        );
        self.scooters.watch.hired += 1;
        self.scooters.watch.paid_cents += price_cents;
        if let Some(unit) = self.crafts.get_mut(index) {
            unit.fuel = 1.0;
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player hired a scooter");
        true
    }

    /// Runs the meters, and puts scooters out and collects them.
    pub(super) fn step_scooters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.run_meters(dt, context);
        self.scooters.ticks += 1;
        if !self.scooters.ticks.is_multiple_of(LOOKED_AT_EVERY_TICKS) {
            return;
        }
        if self.gear.scooter.present >= 0.5 && !self.scenario_brings_its_own() {
            self.settle_scooters();
            self.collect_scooters(context);
            self.put_scooters_out(context);
        }
        self.scooters.watch.places = self
            .crafts
            .iter()
            .filter(|unit| matches!(unit.craft, Craft::Scooter(_)))
            .map(|unit| unit.place)
            .collect();
        context.world.insert_resource(self.scooters.watch.clone());
    }

    /// Has whoever rides pay for each minute as it begins. A scooter stops for
    /// who cannot.
    fn run_meters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let minute_cents = cents(self.gear.scooter.minute_price);
        let mut riders = BTreeSet::new();
        for unit in &mut self.crafts {
            let (Craft::Scooter(_), Some(peer)) = (&unit.craft, unit.rider) else {
                continue;
            };
            riders.insert(peer);
            // Someone who comes over an edge between servers has none yet.
            let hire = self.scooters.hires.entry(peer).or_default();
            hire.left_s -= dt;
            if hire.left_s > 0.0 {
                continue;
            }
            let is_paid = self
                .players
                .get_mut(&peer)
                .is_some_and(|player| player.inventory.pay(minute_cents).is_ok());
            if is_paid {
                hire.left_s = MINUTE_S;
                hire.paid_cents += minute_cents;
                self.scooters.watch.paid_cents += minute_cents;
            } else {
                hire.left_s = 0.0;
            }
            unit.fuel = if is_paid { 1.0 } else { 0.0 };
        }
        self.scooters.hires.retain(|peer, hire| {
            let rides = riders.contains(peer);
            if !rides {
                let line = format!(
                    "a ride on a scooter came to {}",
                    money_text(hire.paid_cents)
                );
                context.ports.telemetry.log(Severity::Info, "play", &line);
            }
            rides
        });
    }

    /// Learns of the bicycle stands in the tiles that are here.
    fn settle_scooters(&mut self) {
        let here: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        if here == self.scooters.settled {
            return;
        }
        self.scooters
            .stands
            .retain(|(tile, _), _| here.contains(tile));
        for tile in self.ground.built_tiles() {
            if self.scooters.settled.contains(&tile.id) {
                continue;
            }
            for (index, thing) in tile.standing.iter().enumerate() {
                let mut rng = stand_rng((tile.id, index));
                if thing.kind != FittingKind::BicycleStand
                    || rng.next_f64() >= self.gear.scooter.stands_share
                {
                    continue;
                }
                let place = Geodetic::from_degrees(
                    thing.point.latitude_deg,
                    thing.point.longitude_deg,
                    f64::from(thing.base_m),
                );
                self.scooters
                    .stands
                    .insert((tile.id, index), place.to_ecef());
            }
        }
        self.scooters.settled = here;
    }

    /// Takes away the scooters that everybody has left behind.
    fn collect_scooters(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let is_left = |at: DVec3| {
            watchers
                .iter()
                .all(|watcher| watcher.distance(at) > COLLECTED_BEYOND_M)
        };
        let stands = &self.scooters.stands;
        self.scooters
            .out
            .retain(|id| stands.get(id).is_some_and(|at| !is_left(*at)));
        let left: Vec<usize> = (0..self.crafts.len())
            .rev()
            .filter(|index| {
                self.crafts.get(*index).is_some_and(|unit| {
                    matches!(unit.craft, Craft::Scooter(_))
                        && unit.rider.is_none()
                        && is_left(unit.place.to_ecef())
                })
            })
            .collect();
        // From the last on, so that the numbers of those to come stay.
        for index in left {
            self.send_off_craft(index, context);
        }
    }

    /// Puts out the scooters of the stands that players come near.
    fn put_scooters_out(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let near: Vec<(StandId, DVec3)> = self
            .scooters
            .stands
            .iter()
            .filter(|(id, _)| !self.scooters.out.contains(id))
            .filter(|(_, at)| {
                watchers
                    .iter()
                    .any(|watcher| watcher.distance(**at) < PUT_OUT_WITHIN_M)
            })
            .map(|(id, at)| (*id, *at))
            .collect();
        for (id, at) in near {
            let scooters = self
                .crafts
                .iter()
                .filter(|unit| matches!(unit.craft, Craft::Scooter(_)));
            let room = MOST.saturating_sub(scooters.count());
            if room == 0 {
                return;
            }
            self.scooters.out.insert(id);
            let mut rng = stand_rng(id).fork(1);
            let most = self.gear.scooter.at_a_stand.max(1.0);
            let wanted = (rng.range(1.0, most + 1.0) as usize).min(room);
            for (place, heading_rad) in self.beside_stand(at, wanted, rng.range(0.0, TAU)) {
                let craft = Craft::Scooter(Bike::new(heading_rad));
                self.add_craft(context, craft, place, heading_rad);
            }
        }
    }

    /// Places for up to `wanted` scooters side by side near a stand, and how
    /// they face, trying the ways out from it from `first_rad` on.
    fn beside_stand(&self, stand: DVec3, wanted: usize, first_rad: f64) -> Vec<(Geodetic, f64)> {
        let frame = LocalFrame::at_ecef(stand);
        let foot = Geodetic::from_ecef(stand);
        let free = |away: DVec3| {
            let at = Geodetic::from_ecef(frame.to_world(away));
            let height_m =
                self.ground
                    .surface_m(at.latitude_rad, at.longitude_rad, foot.height_m)?;
            let place = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
            let is_free = (height_m - foot.height_m).abs() < LEVEL_WITHIN_M
                && is_clear_footway(&self.town, &self.ground, place);
            is_free.then_some(place)
        };
        let ways = (0..WAYS).map(|way| first_rad + f64::from(way) * TAU / f64::from(WAYS));
        ways.map(|way| {
            let out = ow_character::heading_vector(way);
            (0..wanted)
                .map_while(|number| free(out * (FROM_STAND_M + APART_M * number as f64)))
                .map(|place| (place, way + TAU / 4.0))
                .collect::<Vec<_>>()
        })
        .max_by_key(Vec::len)
        .unwrap_or_default()
    }
}

/// The chances of a stand, the same wherever it is asked.
fn stand_rng((tile, index): StandId) -> SeededRng {
    SeededRng::new(tile_seed(tile) ^ SCOOTER_SALT).fork(index as u64)
}
