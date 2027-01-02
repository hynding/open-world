//! Power, water and the telephone fail by quarter, and come back when somebody has mended
//! what is wrong.
//!
//! What brings them stands in the streets ([`ow_built::lay_supplies`]) beside what the map has
//! of the kind. A car, a blast or a wrench that breaks one of these things takes what it
//! brought from its quarter; lightning, a storm, an earthquake, a burst pipe and old age do
//! so too. A crew walks up after a while and mends it. A player with a wrench can do it
//! before them, and is paid. Whoever plays in a quarter is told what is gone from it and
//! where it is to be mended.

mod crew;

use super::damage::{StandingKey, Top};
use super::far_rescue::spots::direction_words;
use super::noise::is_said_anew;
use super::town::festive::way_to;
use super::{PlayServer, Player};
use crate::ServerContext;
use crew::Crew;
use ow_assembly::{Cause, Fault, Masts, Utilities, UtilityRules};
use ow_built::Supply;
use ow_destruction::{Condition, ObjectKind};
use ow_geo::{Geodetic, Quarter, TileId};
use ow_inventory::Effect;
use ow_math::{DVec3, SeededRng};
use ow_port_net::{Delivery, PeerId};
use ow_port_telemetry::Severity;
use ow_session::{KeptFault, SupplyNews};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How often it is looked what is broken, in ticks.
const LOOK_EVERY_TICKS: u64 = 12;
/// How often a storm and old age are given a chance, in ticks.
const CHANCE_EVERY_TICKS: u64 = 60;
/// How near to a fault a player has to stand to mend it, in metres.
const REACH_M: f64 = 3.5;
/// How near somebody stands who has just put a thing together that was down, in metres.
const PUT_TOGETHER_WITHIN_M: f64 = 4.0;
/// How near somebody is led the rest of the way to what is broken, in metres.
const LED_TO_WITHIN_M: f64 = 25.0;
/// How long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 7.0;
/// In what steps they are told how far away something is, in metres.
const TOLD_IN_STEPS_OF_M: f64 = 10.0;
/// How near somebody has to be to be given the work, in metres.
const KNOWN_WITHIN_M: f64 = 900.0;
/// How far from where lightning strikes what it puts out may be, in metres.
const STRIKES_WITHIN_M: f64 = 1_200.0;
/// How often what has failed sparks, in ticks: every four seconds.
const SPARKS_EVERY_TICKS: u64 = 240;
const SUPPLY_SALT: u64 = 0x0073_7570_706c_7965;

/// A fault that a tool or a check asks for where the first player is, put in the server's
/// world as a resource. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FailSupply {
    /// What is to fail.
    pub supply: Supply,
    /// Why.
    pub cause: Cause,
}

/// What has failed in a session, kept as a resource of the server's world for checks and tools
/// to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SupplyWatch {
    /// What has failed and is not mended.
    pub faults: Vec<Fault>,
    /// How many there have been.
    pub failed: u32,
    /// How many a crew has mended, or a switch.
    pub by_crews: u32,
    /// How many players have mended.
    pub by_hand: u32,
    /// Where crews are, in Earth-centred metres, and whether they work.
    pub crews: Vec<(DVec3, bool)>,
}

/// Where the power is on at a moment, to be looked at while other things change.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Grid {
    /// Whether the whole map has none.
    is_all_dark: bool,
    /// The quarters that have none.
    dark: Arc<BTreeSet<Quarter>>,
}

impl Grid {
    /// Whether the power is on at a place.
    pub(super) fn is_on_at(&self, place: Geodetic) -> bool {
        !self.is_all_dark && (self.dark.is_empty() || !self.dark.contains(&Quarter::at(place)))
    }

    /// Whether the power is on in a quarter.
    pub(super) fn is_on_in(&self, quarter: Quarter) -> bool {
        !self.is_all_dark && !self.dark.contains(&quarter)
    }
}

/// What is done about a fault.
#[derive(Default)]
struct Job {
    crew: Option<Crew>,
    /// Who mends it, and how long they have, in seconds.
    by_hand: Option<(PeerId, f64)>,
    /// Who has been told of it.
    told: BTreeSet<PeerId>,
    /// How long ago it failed, in seconds.
    since_s: f64,
}

impl Job {
    /// Whether somebody is at it now.
    fn is_worked_at(&self) -> bool {
        self.by_hand.is_some() || self.crew.as_ref().is_some_and(Crew::is_at_work)
    }
}

/// A thing that brings something to a quarter.
#[derive(Debug, Clone, Copy)]
struct Gear {
    quarter: Quarter,
    supply: Supply,
    foot: Geodetic,
}

type Which = (Quarter, Supply);

/// What the quarters are supplied with.
pub(super) struct Supplies {
    pub(super) rules: UtilityRules,
    utilities: Utilities,
    jobs: BTreeMap<Which, Job>,
    /// The crews that are done and walk away.
    leaving: Vec<Crew>,
    /// The masts of the quarters somebody has been in.
    masts: BTreeMap<Quarter, Masts>,
    /// What is broken of what brings something.
    broken: BTreeMap<StandingKey, Gear>,
    /// The tiles that have been looked through, and how often the record of damage had changed.
    looked: (BTreeSet<TileId>, Option<u64>),
    rng: SeededRng,
    /// The quarters without power.
    dark: Arc<BTreeSet<Quarter>>,
    news: SupplyNews,
    /// Who has heard the news.
    heard: BTreeSet<PeerId>,
    watch: SupplyWatch,
    /// What scripts have asked to fail, and where: taken on the next tick.
    asked: Vec<(Geodetic, Supply)>,
}

impl Supplies {
    /// What a session begins with, and what had failed in the save it is carried on from.
    pub(super) fn new(rules: UtilityRules, seed: u64, kept: &[KeptFault]) -> Self {
        let mut utilities = Utilities::default();
        for fault in kept {
            let _ = utilities.fail(fault.fault, &rules);
            utilities.was_dark(fault.fault.quarter, fault.dark_s);
        }
        let jobs = utilities.faults().map(|it| (which(it), Job::default()));
        Self {
            rules,
            jobs: jobs.collect(),
            utilities,
            leaving: Vec::new(),
            masts: BTreeMap::new(),
            broken: BTreeMap::new(),
            looked: (BTreeSet::new(), None),
            rng: SeededRng::new(seed ^ SUPPLY_SALT),
            dark: Arc::default(),
            news: SupplyNews::default(),
            heard: BTreeSet::new(),
            watch: SupplyWatch::default(),
            asked: Vec::new(),
        }
    }

    /// What a save keeps.
    pub(super) fn kept(&self) -> Vec<KeptFault> {
        let faults = self.utilities.faults();
        faults
            .map(|fault| KeptFault {
                fault: *fault,
                dark_s: self.utilities.dark_s(fault.quarter),
            })
            .collect()
    }

    /// Whether nothing has failed in any quarter.
    fn all_is_well(&self) -> bool {
        self.jobs.is_empty()
    }

    /// The ground has moved at up to so many metres per second.
    pub(super) fn shaken(&mut self, peak_m_s: f64, rules: &ow_assembly::SignalRules) {
        for masts in self.masts.values_mut() {
            masts.shaken(peak_m_s, rules);
        }
    }
}

fn which(fault: &Fault) -> Which {
    (fault.quarter, fault.supply)
}

/// What it is that is gone and comes back, as it is told.
fn gone_words(supply: Supply) -> &'static str {
    match supply {
        Supply::Power => "The power has gone out in this quarter.",
        Supply::Water => "There is no water in this quarter.",
        Supply::Phone => "The telephone is down in this quarter.",
    }
}

fn back_words(supply: Supply) -> &'static str {
    match supply {
        Supply::Power => "The power is back in this quarter.",
        Supply::Water => "The water runs again in this quarter.",
        Supply::Phone => "The telephone works again in this quarter.",
    }
}

/// What a player does who mends it.
fn mends_words(supply: Supply) -> &'static str {
    match supply {
        Supply::Power => "the power line",
        Supply::Water => "the water pump",
        Supply::Phone => "the telephone",
    }
}

/// What somebody who does it knows of why it failed.
fn cause_words(cause: Cause) -> &'static str {
    match cause {
        Cause::Broken => "something is broken",
        Cause::Lightning => "lightning struck",
        Cause::Storm => "the storm did it",
        Cause::Quake => "the earthquake did it",
        Cause::Burst => "a pipe has burst",
        Cause::Worn => "something has worn out",
    }
}

/// Whether what is on a post brings something, and what.
fn brings(top: Top) -> Option<Supply> {
    match top {
        Top::Fitting(kind, _) => kind.supplies(),
        Top::Wires => Some(Supply::Power),
        _ => None,
    }
}

impl PlayServer {
    /// Whether the power is on at a place.
    pub(super) fn has_power_at(&self, place: Geodetic) -> bool {
        self.grid().is_on_at(place)
    }

    /// Where the power is on now.
    pub(super) fn grid(&self) -> Grid {
        Grid {
            is_all_dark: !self.power.is_on(),
            dark: Arc::clone(&self.supplies.dark),
        }
    }

    /// Whether water comes out of the taps at a place.
    pub(super) fn has_water_at(&self, place: Geodetic) -> bool {
        let supplies = &self.supplies;
        (self.power.is_on() && supplies.all_is_well())
            || (supplies.utilities).has_water(Quarter::at(place), &supplies.rules)
    }

    /// Whether the masts of a place can be talked to.
    pub(super) fn has_masts_at(&self, place: Geodetic) -> bool {
        let quarter = Quarter::at(place);
        let masts = self.supplies.masts.get(&quarter);
        let works = masts.is_none_or(|masts| masts.has_signal(&self.signal_rules));
        let is_down = self.signal_rules.can_fail >= 0.5
            && (self.supplies.utilities)
                .fault(quarter, Supply::Phone)
                .is_some();
        works && !is_down
    }

    /// All that brings something in the tiles held now, with its key and whether it stands.
    fn gear(&self) -> impl Iterator<Item = (StandingKey, Gear, bool)> + '_ {
        let (tiles, book) = (self.ground.built_worked(), &self.damage.book);
        let tiles = tiles.filter(|(tile, _)| tile.id.level >= Quarter::LEVEL);
        tiles.flat_map(move |(tile, worked)| {
            let quarter = Quarter::of(tile.id);
            worked.posts.iter().filter_map(move |post| {
                let (key, (point, base_m), _, top) = post;
                let supply = brings(*top)?;
                let foot = Geodetic::from_degrees(
                    point.latitude_deg,
                    point.longitude_deg,
                    f64::from(*base_m),
                );
                let gear = Gear {
                    quarter,
                    supply,
                    foot,
                };
                let is_down = book.condition(tile.id, *key).is_destroyed();
                Some(((tile.id, *key), gear, !is_down))
            })
        })
    }

    /// Has something fail in the quarter of a place: at what is nearest to the place of what
    /// stands there to bring it. Returns whether it is news.
    pub(super) fn fail_supply(
        &mut self,
        near: Geodetic,
        supply: Supply,
        cause: Cause,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let quarter = Quarter::at(near);
        let gear = self.gear().filter(|(_, gear, stands)| {
            *stands && (gear.quarter, gear.supply) == (quarter, supply)
        });
        let at = gear
            .map(|(_, gear, _)| (way_to(near, gear.foot).0, gear.foot))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, foot)| foot);
        let left_s = self.supplies.rules.reset_s;
        self.begins_to_fail(
            Fault {
                quarter,
                supply,
                cause,
                at,
                left_s,
            },
            context,
        )
    }

    fn begins_to_fail(&mut self, fault: Fault, context: &mut ServerContext<'_>) -> bool {
        let supplies = &mut self.supplies;
        if !supplies.utilities.fail(fault, &supplies.rules) {
            return false;
        }
        supplies.watch.failed += 1;
        supplies.jobs.insert(which(&fault), Job::default());
        let at = fault.at.unwrap_or_else(|| fault.quarter.middle());
        if fault.supply == Supply::Power {
            self.power.count_cut();
        }
        self.is_heard_to_fail(&fault, at);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "{:?} fails in a quarter ({:?}), to be mended at {:.6}, {:.6} within {:.0} s",
                fault.supply,
                fault.cause,
                at.latitude_deg(),
                at.longitude_deg(),
                fault.left_s
            ),
        );
        true
    }

    /// What is heard the moment a supply goes: a fuse where the power failed, and the phone of
    /// each player whose masts have gone. Water is heard as long as it runs out.
    fn is_heard_to_fail(&mut self, fault: &Fault, at: Geodetic) {
        match fault.supply {
            Supply::Power if fault.at.is_some() => {
                self.noise.make(NoiseKind::FuseBlows, at.to_ecef(), 0.0);
            }
            Supply::Phone => {
                for player in self.players.values() {
                    if Quarter::at(player.place) == fault.quarter {
                        let at = player.place.to_ecef();
                        self.noise.make(NoiseKind::NoService, at, 0.0);
                    }
                }
            }
            Supply::Power | Supply::Water => {}
        }
    }

    /// What is heard of what has failed until somebody is at work on it: sparks now and then
    /// where the power went, and water that runs out of its pipe.
    fn sound_faults(&mut self, ticks: u64) {
        if !is_said_anew(ticks) {
            return;
        }
        let sparks = ticks.is_multiple_of(SPARKS_EVERY_TICKS);
        for fault in self.supplies.utilities.faults() {
            let Some(at) = fault.at else {
                continue;
            };
            let job = self.supplies.jobs.get(&which(fault));
            if job.is_some_and(Job::is_worked_at) {
                // They have shut it off first.
                continue;
            }
            match fault.supply {
                Supply::Power if sparks => self.noise.make(NoiseKind::Arcs, at.to_ecef(), 0.0),
                Supply::Water => self.noise.make(NoiseKind::Leaks, at.to_ecef(), 0.0),
                _ => {}
            }
        }
    }

    /// Has something fail in the quarter of a place on the next tick. Returns whether it will.
    pub(super) fn asks_to_fail(&mut self, place: Geodetic, supply: Supply) -> bool {
        let supplies = &mut self.supplies;
        let is_gone = supplies
            .utilities
            .fault(Quarter::at(place), supply)
            .is_some();
        let may = supplies.rules.enabled >= 0.5 && !is_gone;
        if may {
            supplies.asked.push((place, supply));
        }
        may
    }

    /// A pipe has burst at a place, which takes the water of its quarter for as long as it runs.
    pub(super) fn bursts_supply(
        &mut self,
        at: Geodetic,
        runs_s: f64,
        context: &mut ServerContext<'_>,
    ) {
        let fault = Fault {
            quarter: Quarter::at(at),
            supply: Supply::Water,
            cause: Cause::Burst,
            at: None,
            left_s: runs_s,
        };
        self.begins_to_fail(fault, context);
    }

    /// Lightning has struck at a place, and into what brings power near there, if there is any.
    pub(super) fn strikes_supply(&mut self, at: Geodetic, context: &mut ServerContext<'_>) -> bool {
        let gear = self.gear().filter(|(_, gear, stands)| {
            *stands && gear.supply == Supply::Power && at.latitude_rad.is_finite()
        });
        let nearest = gear
            .map(|(_, gear, _)| (way_to(at, gear.foot).0, gear.foot))
            .filter(|(away_m, _)| *away_m < STRIKES_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let struck = nearest.map_or(at, |(_, foot)| foot);
        self.fail_supply(struck, Supply::Power, Cause::Lightning, context)
    }

    /// An earthquake moves the ground at up to so many metres per second. Each thing may go in
    /// each quarter whose ground is held.
    pub(super) fn quake_supply(&mut self, peak_m_s: f64, context: &mut ServerContext<'_>) {
        let share = Utilities::quake_share(peak_m_s, &self.supplies.rules);
        if share <= 0.0 {
            return;
        }
        let tiles = self.ground.built_tiles().map(|tile| tile.id);
        let quarters: BTreeSet<Quarter> = tiles
            .filter(|id| id.level >= Quarter::LEVEL)
            .map(Quarter::of)
            .collect();
        for quarter in quarters {
            for supply in Supply::ALL {
                if self.supplies.rng.chance(share) {
                    self.fail_supply(quarter.middle(), supply, Cause::Quake, context);
                }
            }
        }
    }

    /// Finds what has been broken or put together since the last look.
    fn look_what_is_broken(&mut self, context: &mut ServerContext<'_>) {
        let revision = self.damage.book.revision();
        let here: BTreeSet<TileId> = self.ground.built_tiles().map(|tile| tile.id).collect();
        if self.supplies.looked.1 == Some(revision) && self.supplies.looked.0 == here {
            return;
        }
        let before = std::mem::replace(&mut self.supplies.looked, (here, Some(revision))).0;
        let has_damage = |key: &StandingKey| self.damage.book.tile(key.0).is_some();
        let down: BTreeMap<StandingKey, Gear> = (self.gear())
            .filter(|(key, _, stands)| !stands && has_damage(key))
            .map(|(key, gear, _)| (key, gear))
            .collect();
        for (key, gear) in &down {
            if self.supplies.broken.insert(*key, *gear).is_some() {
                continue;
            }
            let is_known = (self.supplies.utilities)
                .fault(gear.quarter, gear.supply)
                .is_some();
            if !before.contains(&key.0) && !is_known {
                // It was broken before this tile came, and its crew has long been there.
                self.make_whole(*key, context);
                continue;
            }
            // A line over the street is soon tied up again.
            let is_pole = key.1.kind == ObjectKind::Prop && self.is_pole(*key);
            let left_s = if is_pole {
                self.power.rules.pole_cut_s
            } else {
                self.supplies.rules.crew_s
            };
            let fault = Fault {
                quarter: gear.quarter,
                supply: gear.supply,
                cause: Cause::Broken,
                at: Some(gear.foot),
                left_s,
            };
            self.begins_to_fail(fault, context);
        }
        // What somebody has put together again.
        let whole: Vec<(StandingKey, Gear)> = (self.supplies.broken.iter())
            .filter(|(key, _)| !down.contains_key(key) && self.supplies.looked.0.contains(&key.0))
            .map(|(key, gear)| (*key, *gear))
            .collect();
        for (key, gear) in whole {
            self.supplies.broken.remove(&key);
            let is_left = (self.supplies.broken.values())
                .any(|other| (other.quarter, other.supply) == (gear.quarter, gear.supply));
            let fault = self.supplies.utilities.fault(gear.quarter, gear.supply);
            if is_left || fault.is_none_or(|fault| fault.cause != Cause::Broken) {
                continue;
            }
            let by = (self.players.iter())
                .map(|(peer, player)| (way_to(player.place, gear.foot).0, *peer))
                .filter(|(away_m, _)| *away_m < PUT_TOGETHER_WITHIN_M)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            self.is_mended(
                (gear.quarter, gear.supply),
                by.map(|(_, peer)| peer),
                context,
            );
        }
    }

    fn is_pole(&self, key: StandingKey) -> bool {
        let tiles = self.ground.built_worked();
        let mut posts = tiles
            .filter(|(tile, _)| tile.id == key.0)
            .flat_map(|(_, worked)| &worked.posts);
        posts.any(|post| post.0 == key.1 && matches!(post.3, Top::Wires))
    }

    /// Puts something that is down up again.
    fn make_whole(&mut self, key: StandingKey, context: &mut ServerContext<'_>) {
        self.damage.book.set(key.0, key.1, Condition::AS_BUILT);
        self.damage.sweep(key, context);
        self.supplies.broken.remove(&key);
    }

    /// What has failed works again: a player has mended it, or a crew or a switch.
    fn is_mended(
        &mut self,
        (quarter, supply): Which,
        by: Option<PeerId>,
        context: &mut ServerContext<'_>,
    ) {
        let fault = self.supplies.utilities.mend(quarter, supply);
        let keys: Vec<StandingKey> = (self.supplies.broken.iter())
            .filter(|(_, gear)| (gear.quarter, gear.supply) == (quarter, supply))
            .map(|(key, _)| *key)
            .collect();
        for key in keys {
            self.make_whole(key, context);
        }
        let job = (self.supplies.jobs.remove(&(quarter, supply))).unwrap_or_default();
        self.supplies.leaving.extend(job.crew);
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let words = back_words(supply);
        for player in self.players.values_mut() {
            if Quarter::at(player.place) == quarter {
                player.said = Some((words.to_owned(), until_s));
            }
        }
        if let (Some(peer), Some(fault)) = (by, fault) {
            self.supplies.watch.by_hand += 1;
            let rules = &self.supplies.rules;
            let is_paid = fault.cause != Cause::Broken || job.since_s >= rules.pays_after_s;
            let cents = rules.pays_cents.max(0.0).round() as i64;
            if let Some(player) = self.players.get_mut(&peer).filter(|_| is_paid) {
                player.inventory.money_cents += cents;
                player.said = Some((
                    format!("{words} {} for your work", ow_inventory::money_text(cents)),
                    until_s,
                ));
            }
            if let Some(at) = fault.at {
                self.noise.make(NoiseKind::Ratchet, at.to_ecef(), 0.0);
            }
        } else {
            self.supplies.watch.by_crews += 1;
        }
        let who = if by.is_some() { "a player" } else { "a crew" };
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("{who} has mended {supply:?} in a quarter"),
        );
    }

    /// One tick of what the quarters are supplied with.
    pub(super) fn step_supply(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let ticks = context.clock.tick().0;
        if let Some(asked) = context.world.remove_resource::<FailSupply>()
            && let Some(place) = self.players.values().next().map(|player| player.place)
        {
            self.fail_supply(place, asked.supply, asked.cause, context);
        }
        for (place, supply) in std::mem::take(&mut self.supplies.asked) {
            self.fail_supply(place, supply, Cause::Worn, context);
        }
        if ticks.is_multiple_of(LOOK_EVERY_TICKS) {
            self.look_what_is_broken(context);
        }
        if ticks.is_multiple_of(CHANCE_EVERY_TICKS) {
            self.chances_of_failing(dt * CHANCE_EVERY_TICKS as f64, context);
        }
        self.step_masts(dt, context.clock.simulated_seconds());
        self.step_crews(dt, context);
        let is_on = self.power.is_on();
        for fault in self.supplies.utilities.step(dt, is_on) {
            self.is_mended(which(&fault), None, context);
        }
        for job in self.supplies.jobs.values_mut() {
            job.since_s += dt;
        }
        self.step_by_hand(dt, context);
        self.sound_faults(ticks);
        self.tell_who_is_without(context);
        self.send_supply_news(context);
        let watch = &mut self.supplies.watch;
        watch.faults = self.supplies.utilities.faults().copied().collect();
        let crews = (self.supplies.jobs.values()).filter_map(|job| job.crew.as_ref());
        watch.crews = crews.map(Crew::seen).collect();
        context.world.insert_resource(watch.clone());
    }

    /// Gives a storm and old age their chance about each player. Players of one quarter share it.
    fn chances_of_failing(&mut self, looked_s: f64, context: &mut ServerContext<'_>) {
        if self.scenario_brings_its_own() {
            return;
        }
        let rules = self.supplies.rules;
        let players = self.players.values().filter(|player| player.world_known);
        let quarters: BTreeMap<Quarter, (Geodetic, f64)> = players
            .map(|player| {
                let gust_m_s = self.weather_near(player.place.to_ecef()).gust_m_s;
                (Quarter::at(player.place), (player.place, gust_m_s))
            })
            .collect();
        let has_begun = context.clock.simulated_seconds() > rules.fails_not_before_s;
        for (place, gust_m_s) in quarters.into_values() {
            let trips = rules.gusts_trip_per_min * looked_s / 60.0;
            if gust_m_s >= rules.gust_m_s && self.supplies.rng.chance(trips.clamp(0.0, 1.0)) {
                self.fail_supply(place, Supply::Power, Cause::Storm, context);
            }
            let wears = looked_s / rules.fails_every_s.max(looked_s);
            if has_begun && rules.fails_every_s > 0.0 && self.supplies.rng.chance(wears) {
                let supply = if self.supplies.rng.chance(0.6) {
                    Supply::Power
                } else {
                    Supply::Water
                };
                self.fail_supply(place, supply, Cause::Worn, context);
            }
        }
    }

    /// Has the masts of the quarters players are in go on, and fail each on its own.
    fn step_masts(&mut self, dt: f64, seconds: f64) {
        let here = self.players.values().filter(|player| player.world_known);
        let gusts: BTreeMap<Quarter, f64> = here
            .map(|player| (Quarter::at(player.place), player.below.gust_m_s))
            .collect();
        for (quarter, gust_m_s) in gusts {
            let masts = self.supplies.masts.entry(quarter).or_default();
            masts.blown(gust_m_s, &self.signal_rules);
            let seed = self.config.weather_seed ^ quarter.number();
            if Masts::fails_at(seconds, seed, &self.signal_rules) {
                masts.failed();
            }
        }
        let (is_on, utilities) = (self.power.is_on(), &self.supplies.utilities);
        for (quarter, masts) in &mut self.supplies.masts {
            masts.step(dt, is_on && utilities.has_power(*quarter));
        }
    }

    /// Tells each player once what the quarter they are in is without, and where it is to be
    /// mended.
    fn tell_who_is_without(&mut self, context: &ServerContext<'_>) {
        if self.supplies.all_is_well() {
            return;
        }
        let seconds = context.clock.simulated_seconds();
        let here = &self.players;
        for job in self.supplies.jobs.values_mut() {
            job.told.retain(|peer| here.contains_key(peer));
        }
        for (peer, player) in self.players.iter_mut().filter(|(_, it)| it.world_known) {
            let quarter = Quarter::at(player.place);
            for supply in Supply::ALL {
                let key = (quarter, supply);
                let Some(fault) = self.supplies.utilities.fault(quarter, supply) else {
                    continue;
                };
                let Some(job) = self.supplies.jobs.get_mut(&key) else {
                    continue;
                };
                let is_told_else = player.said.as_ref().is_some_and(|said| seconds < said.1);
                if job.told.contains(peer) || is_told_else {
                    // Something else is being told: this comes right after it.
                    continue;
                }
                job.told.insert(*peer);
                player.said = Some((fault_words(fault, player.place), seconds + TOLD_FOR_S));
            }
        }
    }

    /// Sends who is without what to whoever has not heard.
    fn send_supply_news(&mut self, context: &mut ServerContext<'_>) {
        let supplies = &mut self.supplies;
        let utilities = &supplies.utilities;
        let is_on = self.power.is_on();
        let of = |supply: Supply| {
            let faults = utilities.faults().filter(move |it| it.supply == supply);
            faults.map(|fault| fault.quarter)
        };
        let dark: BTreeSet<Quarter> = of(Supply::Power).collect();
        // A quarter that is dark for long runs dry.
        let dry = (dark.iter().copied()).filter(|it| !utilities.has_water(*it, &supplies.rules));
        let news = SupplyNews {
            is_all_dark: !is_on,
            dry: of(Supply::Water).chain(dry).collect(),
            dark,
        };
        if *supplies.dark != news.dark {
            supplies.dark = Arc::new(news.dark.clone());
        }
        if news != supplies.news {
            supplies.news = news;
            supplies.heard.clear();
        }
        let here = &self.players;
        supplies.heard.retain(|peer| here.contains_key(peer));
        let new: Vec<PeerId> = (here.keys())
            .filter(|peer| !supplies.heard.contains(peer))
            .copied()
            .collect();
        // A recording that is played back has nobody to tell.
        if new.is_empty() || self.playback.is_some() {
            return;
        }
        let bytes = supplies.news.encode();
        for peer in new {
            let ports = &mut *context.ports;
            match (ports.net).send(peer, Delivery::ReliableOrdered, bytes.clone()) {
                Ok(()) => {
                    supplies.heard.insert(peer);
                }
                Err(error) => ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!(
                        "where there is no power not sent to peer {}: {error}",
                        peer.0
                    ),
                ),
            }
        }
    }

    /// The fault a player stands at, if they can lay hands on it.
    fn fault_by(&self, player: &Player) -> Option<&Fault> {
        if self.supplies.all_is_well() || !Self::has_hands_free(player) {
            return None;
        }
        let faults = self.supplies.utilities.faults();
        faults
            .filter_map(|fault| {
                let (away_m, up_m) = super::town::apart(player.place, fault.at?);
                (away_m < REACH_M && up_m.abs() < 1.5).then_some((away_m, fault))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, fault)| fault)
    }

    fn has_wrench(&self, player: &Player) -> bool {
        let catalogue = &self.town.catalogue;
        let mut held = player.inventory.everything().into_iter();
        held.any(|(id, count)| {
            let item = catalogue.get(&id);
            count > 0 && item.is_some_and(|item| item.effect == Effect::Unbolt)
        })
    }

    /// What a player is offered where something is to be mended.
    pub(super) fn supply_prompt(&self, peer: PeerId, player: &Player) -> Option<String> {
        let fault = self.fault_by(player)?;
        let what = mends_words(fault.supply);
        let job = self.supplies.jobs.get(&which(fault))?;
        Some(match job.by_hand {
            Some((by, left_s)) if by == peer => {
                format!("Mending {what}: {:.0} s. Stay here", left_s.ceil().max(1.0))
            }
            Some(_) => format!("Somebody is mending {what}"),
            None if self.has_wrench(player) => {
                format!("Press E to mend {what}: {}", cause_words(fault.cause))
            }
            None => {
                format!("You need a wrench to mend {what}. A hardware shop sells one")
            }
        })
    }

    /// The way to what is broken near by, for whoever has nothing else to be told.
    pub(super) fn supply_way(&self, player: &Player) -> Option<String> {
        if self.supplies.all_is_well() || !Self::has_hands_free(player) {
            return None;
        }
        let faults = self.supplies.utilities.faults();
        let (away_m, fault) = faults
            .filter_map(|fault| Some((super::town::apart(player.place, fault.at?).0, fault)))
            .filter(|(away_m, _)| *away_m < LED_TO_WITHIN_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        let (_, way) = way_words(fault, player.place)?;
        // Close by, every metre counts.
        let told_m = away_m.ceil();
        Some(format!("It is to be mended {told_m:.0} m to the {way}"))
    }

    /// Where what a player could mend is, for the mark on it.
    pub(super) fn supply_place(&self, player: &Player) -> Option<Geodetic> {
        self.fault_by(player)?.at
    }

    /// Has a player who stands at a fault set to work. Returns whether they do.
    pub(super) fn use_supply(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some(key) = self.fault_by(player).map(which) else {
            return false;
        };
        if !self.has_wrench(player) {
            return false;
        }
        let takes_s = self.supplies.rules.by_hand_s.max(0.0);
        let Some(job) = self.supplies.jobs.get_mut(&key) else {
            return false;
        };
        if job.by_hand.is_none() {
            job.by_hand = Some((peer, takes_s));
            let line = "a player begins to mend what a quarter is supplied with";
            context.ports.telemetry.log(Severity::Info, "play", line);
        }
        true
    }

    /// Whoever mends something goes on as long as they stay at it.
    fn step_by_hand(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let at_work: Vec<(Which, PeerId, f64)> = (self.supplies.jobs.iter())
            .filter_map(|(key, job)| {
                let (peer, left_s) = job.by_hand?;
                Some((*key, peer, left_s - dt))
            })
            .collect();
        for (key, peer, left_s) in at_work {
            let player = self.players.get(&peer);
            let stays = player
                .and_then(|player| self.fault_by(player))
                .is_some_and(|fault| which(fault) == key);
            if stays && left_s <= 0.0 {
                self.is_mended(key, Some(peer), context);
                continue;
            }
            let at = self.supplies.utilities.fault(key.0, key.1);
            let at = at.and_then(|fault| fault.at);
            if let Some(at) = at.filter(|_| stays && left_s.fract() < dt) {
                self.noise.make(NoiseKind::Ratchet, at.to_ecef(), 0.0);
            }
            if let Some(job) = self.supplies.jobs.get_mut(&key) {
                job.by_hand = stays.then_some((peer, left_s));
            }
        }
    }

    /// What the phone of a player says of what their quarter is without, and until when.
    pub(super) fn supply_lines(&self, player: &Player) -> Vec<String> {
        if self.supplies.all_is_well() {
            return Vec::new();
        }
        let quarter = Quarter::at(player.place);
        let faults = Supply::ALL.into_iter().filter_map(|supply| {
            let fault = self.supplies.utilities.fault(quarter, supply)?;
            let what = match supply {
                Supply::Power => "No power here",
                Supply::Water => "No water here",
                Supply::Phone => "No telephone here",
            };
            let minutes = (fault.left_s / 60.0).ceil().max(1.0);
            Some(match way_words(fault, player.place) {
                Some((away_m, way)) => {
                    format!("{what}. Mended in about {minutes:.0} min, {away_m:.0} m to the {way}")
                }
                None => format!("{what}. Mended in about {minutes:.0} min"),
            })
        });
        faults.collect()
    }
}

/// How far a fault is from a place, in metres, and which way, where that is worth telling.
fn way_words(fault: &Fault, from: Geodetic) -> Option<(f64, &'static str)> {
    let (away_m, way_rad) = way_to(from, fault.at?);
    let told_m = (away_m / TOLD_IN_STEPS_OF_M).round() * TOLD_IN_STEPS_OF_M;
    (away_m < KNOWN_WITHIN_M).then_some((told_m.max(TOLD_IN_STEPS_OF_M), direction_words(way_rad)))
}

/// What somebody is told of a fault in the quarter they are in.
fn fault_words(fault: &Fault, from: Geodetic) -> String {
    let gone = gone_words(fault.supply);
    match way_words(fault, from) {
        Some((away_m, way)) => {
            format!("{gone} It is to be mended {away_m:.0} m to the {way}.")
        }
        None => gone.to_owned(),
    }
}
