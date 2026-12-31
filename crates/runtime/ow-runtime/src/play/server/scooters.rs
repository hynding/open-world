//! Electric scooters and bicycles on hire.
//!
//! They wait by the bicycle stands of the map. Whoever takes a scooter pays to
//! unlock it and then for each minute begun, and leaves it wherever they like. A
//! bicycle is paid for by the half hour and goes back to a stand that is a dock;
//! to leave it elsewhere costs more. Which stands have which is worked out from
//! where they are, so everybody finds the same ones. What is left lying about is
//! collected once everybody has gone.

use super::PlayServer;
use super::Player;
use super::craft::Craft;
use super::town::is_clear_footway;
use super::traffic::tile_seed;
use crate::ServerContext;
use ow_built::{FittingKind, TakenKind};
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
/// How far from where the map has a stand it may be drawn, in metres: on the pavement beside.
const DRAWN_WITHIN_M: f64 = 8.0;
/// Mixed into a tile's number for its scooters.
const SCOOTER_SALT: u64 = 0x7363_6f6f_7465;

/// A stand by its tile and its place in the tile's list.
type StandId = (TileId, usize);

/// What someone who rides one has paid.
#[derive(Debug, Clone, Copy)]
struct Hire {
    kind: OnHire,
    /// How long until the next stretch begins, in seconds.
    left_s: f64,
    paid_cents: i64,
}

/// The scooters and bicycles on hire near the players and who hires them.
#[derive(Default)]
pub(super) struct Scooters {
    settled: BTreeSet<TileId>,
    /// The stands that have any, which, and where each stand is in
    /// Earth-centred metres.
    stands: BTreeMap<StandId, (OnHire, DVec3)>,
    /// The stands whose scooters or bicycles are out.
    out: BTreeSet<StandId>,
    hires: BTreeMap<PeerId, Hire>,
    ticks: u64,
    watch: ScooterWatch,
}

impl Scooters {
    /// Has the stands of a tile be looked for again.
    pub(super) fn forget(&mut self, tile: TileId) {
        self.settled.remove(&tile);
        self.stands.retain(|(of, _), _| *of != tile);
    }
}

/// How the scooters and bicycles on hire do, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScooterWatch {
    /// Where every scooter is.
    pub places: Vec<Geodetic>,
    /// How many times a scooter was hired.
    pub hired: u32,
    /// Where every bicycle on hire is.
    pub bicycles: Vec<Geodetic>,
    /// How many times a bicycle was hired.
    pub bicycles_hired: u32,
    /// How many times one was given back at a dock.
    pub bicycles_returned: u32,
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

/// What can be hired by the bicycle stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum OnHire {
    /// An electric scooter, left anywhere.
    Scooter,
    /// A bicycle, which goes back to a dock.
    Bicycle,
}

impl OnHire {
    /// Which of them a vehicle is, if it is on hire.
    pub(super) fn of(craft: &Craft) -> Option<Self> {
        match craft {
            Craft::Scooter(_) => Some(Self::Scooter),
            Craft::DockCycle(_) => Some(Self::Bicycle),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Scooter => "scooter",
            Self::Bicycle => "bicycle",
        }
    }
}

impl PlayServer {
    /// What hiring one costs at first, and what each stretch after costs, both in cents,
    /// and how long a stretch is, in seconds.
    fn prices_of(&self, kind: OnHire) -> (i64, i64, f64) {
        match kind {
            OnHire::Scooter => (
                first_cents(&self.gear.scooter),
                cents(self.gear.scooter.minute_price),
                MINUTE_S,
            ),
            OnHire::Bicycle => {
                let price = cents(self.gear.dock.ride_price);
                let stretch_s = self.gear.dock.ride_minutes.max(1.0) * MINUTE_S;
                (price, price, stretch_s)
            }
        }
    }

    /// What the use control would do with something on hire.
    pub(super) fn hire_prompt(&self, kind: OnHire, player: &Player) -> String {
        let (first, next, stretch_s) = self.prices_of(kind);
        if player.inventory.money_cents < first {
            return format!(
                "A {} is {} and you are short",
                kind.name(),
                money_text(first)
            );
        }
        match kind {
            OnHire::Scooter => format!(
                "Press E to hire the scooter: {} and {} a minute",
                money_text(first - next),
                money_text(next)
            ),
            OnHire::Bicycle => format!(
                "Press E to hire the bicycle: {} for {:.0} minutes",
                money_text(first),
                stretch_s / MINUTE_S
            ),
        }
    }

    /// What getting off a bicycle on hire here would do.
    pub(super) fn dock_prompt(&self, place: Geodetic) -> String {
        if self.is_by_a_dock(place) {
            return "Press E to give the bicycle back".to_owned();
        }
        format!(
            "Press E to leave the bicycle here for {}, or take it to a dock",
            money_text(cents(self.gear.dock.away_price))
        )
    }

    /// Whether a place is near enough to a dock to give a bicycle back.
    fn is_by_a_dock(&self, place: Geodetic) -> bool {
        let at = place.to_ecef();
        self.scooters.stands.values().any(|(kind, stand)| {
            *kind == OnHire::Bicycle && stand.distance(at) <= self.gear.dock.within_m
        })
    }

    /// Has a player pay for something on hire. Returns whether they could.
    pub(super) fn hires(
        &mut self,
        kind: OnHire,
        peer: PeerId,
        index: usize,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let (price_cents, _, stretch_s) = self.prices_of(kind);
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
                kind,
                left_s: stretch_s,
                paid_cents: price_cents,
            },
        );
        match kind {
            OnHire::Scooter => self.scooters.watch.hired += 1,
            OnHire::Bicycle => self.scooters.watch.bicycles_hired += 1,
        }
        self.scooters.watch.paid_cents += price_cents;
        if let Some(unit) = self.crafts.get_mut(index) {
            unit.fuel = 1.0;
        }
        let line = format!("a player hired a {}", kind.name());
        context.ports.telemetry.log(Severity::Info, "play", &line);
        true
    }

    /// Runs the meters, and puts scooters and bicycles out and collects them.
    pub(super) fn step_scooters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.run_meters(dt, context);
        self.scooters.ticks += 1;
        if !self.scooters.ticks.is_multiple_of(LOOKED_AT_EVERY_TICKS) {
            return;
        }
        let has_any = self.gear.scooter.present >= 0.5 || self.gear.dock.present >= 0.5;
        if has_any && !self.scenario_brings_its_own() {
            self.settle_scooters();
            self.collect_scooters(context);
            self.put_scooters_out(context);
        }
        let places = |kind: OnHire| {
            self.crafts
                .iter()
                .filter(|unit| OnHire::of(&unit.craft) == Some(kind))
                .map(|unit| unit.place)
                .collect()
        };
        (self.scooters.watch.places, self.scooters.watch.bicycles) =
            (places(OnHire::Scooter), places(OnHire::Bicycle));
        context.world.insert_resource(self.scooters.watch.clone());
    }

    /// Has whoever rides pay for each stretch as it begins. What they ride
    /// stops for who cannot.
    fn run_meters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut riders = BTreeSet::new();
        for index in 0..self.crafts.len() {
            let unit = &self.crafts[index];
            let (Some(kind), Some(peer)) = (OnHire::of(&unit.craft), unit.rider) else {
                continue;
            };
            let (_, next_cents, stretch_s) = self.prices_of(kind);
            riders.insert(peer);
            // Someone who comes over an edge between servers has none yet.
            let hire = self.scooters.hires.entry(peer).or_insert(Hire {
                kind,
                left_s: 0.0,
                paid_cents: 0,
            });
            hire.left_s -= dt;
            if hire.left_s > 0.0 {
                continue;
            }
            let is_paid = self
                .players
                .get_mut(&peer)
                .is_some_and(|player| player.inventory.pay(next_cents).is_ok());
            if is_paid {
                hire.left_s = stretch_s;
                hire.paid_cents += next_cents;
                self.scooters.watch.paid_cents += next_cents;
            } else {
                hire.left_s = 0.0;
            }
            self.crafts[index].fuel = if is_paid { 1.0 } else { 0.0 };
        }
        let over: Vec<(PeerId, Hire)> = self
            .scooters
            .hires
            .iter()
            .filter(|(peer, _)| !riders.contains(peer))
            .map(|(peer, hire)| (*peer, *hire))
            .collect();
        for (peer, hire) in over {
            self.scooters.hires.remove(&peer);
            let paid_cents = hire.paid_cents + self.ends_hire(peer, hire.kind);
            let line = format!(
                "a ride on a {} came to {}",
                hire.kind.name(),
                money_text(paid_cents)
            );
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
    }

    /// Has a player who got off a bicycle on hire away from every dock pay for that, as far
    /// as their money goes. Returns what they paid, in cents. Someone who rode on to another
    /// server pays nothing here.
    fn ends_hire(&mut self, peer: PeerId, kind: OnHire) -> i64 {
        if kind != OnHire::Bicycle {
            return 0;
        }
        let Some(place) = self.players.get(&peer).map(|player| player.place) else {
            return 0;
        };
        if self.is_by_a_dock(place) {
            self.scooters.watch.bicycles_returned += 1;
            return 0;
        }
        let away_cents = cents(self.gear.dock.away_price);
        let paid_cents = self.players.get_mut(&peer).map_or(0, |player| {
            let pays = away_cents.min(player.inventory.money_cents).max(0);
            if player.inventory.pay(pays).is_ok() {
                pays
            } else {
                0
            }
        });
        self.scooters.watch.paid_cents += paid_cents;
        paid_cents
    }

    /// What waits at a stand, if anything does.
    fn waits_at(&self, id: StandId) -> Option<OnHire> {
        let mut rng = stand_rng(id);
        let (scooter, dock) = (&self.gear.scooter, &self.gear.dock);
        if rng.next_f64() < scooter.stands_share && scooter.present >= 0.5 {
            return Some(OnHire::Scooter);
        }
        let is_dock = rng.next_f64() < dock.stands_share && dock.present >= 0.5;
        is_dock.then_some(OnHire::Bicycle)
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
                let kind = TakenKind::Fitting(FittingKind::BicycleStand);
                if thing.kind != FittingKind::BicycleStand
                    || (tile.changed).has_taken_near(kind, thing.point, DRAWN_WITHIN_M)
                {
                    continue;
                }
                let Some(kind) = self.waits_at((tile.id, index)) else {
                    continue;
                };
                let place = Geodetic::from_degrees(
                    thing.point.latitude_deg,
                    thing.point.longitude_deg,
                    f64::from(thing.base_m),
                );
                self.scooters
                    .stands
                    .insert((tile.id, index), (kind, place.to_ecef()));
            }
        }
        self.scooters.settled = here;
    }

    /// Takes away the scooters and bicycles that everybody has left behind.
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
            .retain(|id| stands.get(id).is_some_and(|(_, at)| !is_left(*at)));
        let left: Vec<usize> = (0..self.crafts.len())
            .rev()
            .filter(|index| {
                self.crafts.get(*index).is_some_and(|unit| {
                    OnHire::of(&unit.craft).is_some()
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

    /// Puts out the scooters and bicycles of the stands that players come near.
    fn put_scooters_out(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let near: Vec<(StandId, OnHire, DVec3)> = self
            .scooters
            .stands
            .iter()
            .filter(|(id, _)| !self.scooters.out.contains(id))
            .filter(|(_, (_, at))| {
                watchers
                    .iter()
                    .any(|watcher| watcher.distance(*at) < PUT_OUT_WITHIN_M)
            })
            .map(|(id, (kind, at))| (*id, *kind, *at))
            .collect();
        for (id, kind, at) in near {
            let hired = self
                .crafts
                .iter()
                .filter(|unit| OnHire::of(&unit.craft).is_some());
            let room = MOST.saturating_sub(hired.count());
            if room == 0 {
                return;
            }
            self.scooters.out.insert(id);
            let mut rng = stand_rng(id).fork(1);
            let most = match kind {
                OnHire::Scooter => self.gear.scooter.at_a_stand,
                OnHire::Bicycle => self.gear.dock.at_a_stand,
            }
            .max(1.0);
            let wanted = (rng.range(1.0, most + 1.0) as usize).min(room);
            for (place, heading_rad) in self.beside_stand(at, wanted, rng.range(0.0, TAU)) {
                let bike = Bike::new(heading_rad);
                let craft = match kind {
                    OnHire::Scooter => Craft::Scooter(bike),
                    OnHire::Bicycle => Craft::DockCycle(bike),
                };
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
