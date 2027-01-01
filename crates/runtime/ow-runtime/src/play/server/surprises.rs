//! What happens near a player that nobody planned: a walker who has lost their way in the
//! hills, bees that have left their hive, an aeroplane that has to come down where there is
//! room, a road that falls in, a tree that is blown down over one, traffic lights that fail,
//! a driver who comes the wrong way, and one who runs from the police.
//!
//! There is one of each at the most at a time, and any player can take part. A tool or a check
//! has one happen by putting a [`Surprise`] in the server's world.

mod astray;
mod bees;
mod getaway;
mod hiker;
mod landing;
mod signals;
mod sinkhole;
mod windfall;

use super::offered::Sight;
use super::{PlayServer, Player};
use crate::ServerContext;
use ow_agents::{GetawayRules, LostHikerRules, WrongWayRules};
use ow_character::Mode;
use ow_destruction::{SinkholeRules, WindfallRules};
use ow_flight::{AirShowRules, ForcedLandingRules};
use ow_geo::Geodetic;
use ow_math::SeededRng;
use ow_port_net::PeerId;
use ow_traffic::SignalFaultRules;
use ow_weather::Weather;
use ow_wildlife::{BeeMood, BeeRules};

/// How often it is looked whether something is to happen, in ticks.
const LOOK_EVERY_TICKS: u64 = 60;
/// How often a place is looked for that was asked for, before nothing comes of it.
const MOST_LOOKS: u32 = 60;
/// Mixed into the session's seed for when things happen and where.
const SURPRISE_SALT: u64 = 0x7375_7270_7269_7365;

/// A request for something to happen near the first player who is where it can, put in the
/// server's world as a resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surprise {
    /// A walker is missing.
    LostHiker,
    /// Bees hang in a tree.
    Bees,
    /// An aeroplane comes down on a beach.
    Landing,
    /// An aeroplane comes down in the water.
    Ditching,
    /// A road falls in.
    Sinkhole,
    /// A driver comes along a street the wrong way.
    WrongWay,
    /// A tree is blown down over a road.
    Windfall,
    /// The traffic lights of a junction fail.
    FailingLights,
    /// A driver runs from the police.
    Getaway,
}

/// What there is of all this in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SurpriseWatch {
    /// Where somebody waits for a walker who is missing.
    pub friend: Option<Geodetic>,
    /// Where that walker is.
    pub hiker: Option<Geodetic>,
    /// Whether they go with a player.
    pub hiker_follows: bool,
    /// How many of them players have brought back, and how many a crew has fetched.
    pub hikers_back: (u32, u32),
    /// Where bees are and what they are doing.
    pub bees: Option<(Geodetic, BeeMood)>,
    /// How many times bees have stung somebody.
    pub stings: u32,
    /// Where whoever fetches bees is.
    pub beekeeper: Option<Geodetic>,
    /// How many swarms they have taken away.
    pub swarms_boxed: u32,
    /// Where an aeroplane in trouble is, and how fast it goes, in metres per second.
    pub aeroplane: Option<(Geodetic, f64)>,
    /// Where its pilot stands.
    pub pilot: Option<Geodetic>,
    /// How many aeroplanes have come down on a beach, and how many in the water.
    pub came_down: (u32, u32),
    /// How many times a player has asked a pilot how they are.
    pub pilots_asked: u32,
    /// Where a road sags or has fallen in, how far across that is, in metres, and whether the
    /// hole is open.
    pub sinkhole: Option<(Geodetic, f64, bool)>,
    /// How many roads have fallen in.
    pub sinkholes: u32,
    /// Where a driver is who came the wrong way, which way they face, in radians, how fast they
    /// go, in metres per second, and whether they have noticed.
    pub wrong_way: Option<(Geodetic, f64, f64, bool)>,
    /// How many of them have turned round.
    pub turned_round: u32,
    /// Where a tree falls or lies over a road, and whether it lies.
    pub fallen_tree: Option<(Geodetic, bool)>,
    /// Where a driver is who runs from the police, and whether they are held.
    pub getaway: Option<(Geodetic, bool)>,
    /// How many police cars are after them.
    pub chasing: usize,
    /// How many have run, how many of them were stopped, how many got away, and how many a
    /// player has stopped.
    pub getaways: u32,
    /// See `getaways`.
    pub getaways_stopped: u32,
    /// See `getaways`.
    pub getaways_lost: u32,
    /// See `getaways`.
    pub getaways_by_players: u32,
    /// Where the traffic lights of a junction fail.
    pub failing_lights: Option<Geodetic>,
    /// How many trees the wind has brought down over roads, and how many of them have been
    /// cleared away by somebody.
    pub trees_down: u32,
    /// See `trees_down`.
    pub trees_cleared: u32,
}

/// The rules of all of them.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Rules {
    pub(super) hiker: LostHikerRules,
    pub(super) bees: BeeRules,
    pub(super) landing: ForcedLandingRules,
    pub(super) sinkhole: SinkholeRules,
    pub(super) wrong_way: WrongWayRules,
    pub(super) windfall: WindfallRules,
    pub(super) signals: SignalFaultRules,
    pub(super) getaway: GetawayRules,
    pub(super) air_show: AirShowRules,
}

/// Everything there is of it.
pub(super) struct Surprises {
    pub(super) rules: Rules,
    rng: SeededRng,
    ticks: u64,
    /// What was asked for and has found no place yet, and how often that was still looked for.
    wanted: Option<(Surprise, u32)>,
    search: hiker::Searches,
    bees: bees::Swarms,
    landing: landing::Landings,
    holes: sinkhole::Sinkholes,
    astray: astray::Astray,
    windfalls: windfall::Windfalls,
    failing: signals::Failing,
    getaways: getaway::Getaways,
    watch: SurpriseWatch,
}

impl Surprises {
    pub(super) fn new(rules: Rules, seed: u64) -> Self {
        Self {
            rules,
            rng: SeededRng::new(seed ^ SURPRISE_SALT),
            ticks: 0,
            wanted: None,
            search: hiker::Searches::default(),
            bees: bees::Swarms::default(),
            landing: landing::Landings::default(),
            holes: sinkhole::Sinkholes::default(),
            astray: astray::Astray::default(),
            windfalls: windfall::Windfalls::default(),
            failing: signals::Failing::default(),
            getaways: getaway::Getaways::default(),
            watch: SurpriseWatch::default(),
        }
    }

    /// Has one happen near the first player who is where it can.
    pub(super) fn want(&mut self, surprise: Surprise) {
        self.wanted = Some((surprise, 0));
    }

    /// Whether there is one of a kind.
    fn has_one(&self, surprise: Surprise) -> bool {
        match surprise {
            Surprise::LostHiker => self.search.has_one(),
            Surprise::Bees => self.bees.has_one(),
            Surprise::Landing | Surprise::Ditching => self.landing.has_one(),
            Surprise::Sinkhole => self.holes.has_one(),
            Surprise::WrongWay => self.astray.has_one(),
            Surprise::Windfall => self.windfalls.has_one(),
            Surprise::FailingLights => self.failing.has_one(),
            Surprise::Getaway => self.getaways.has_one(),
        }
    }

    /// How long it is until something happens that does about every so many seconds: never if
    /// that is 0.
    fn waits_s(&mut self, every_s: f64) -> f64 {
        if every_s > 0.0 {
            every_s * self.rng.range(0.5, 1.5)
        } else {
            f64::INFINITY
        }
    }
}

/// When something is due that happens every so often while somebody is where it can.
#[derive(Default)]
struct Due {
    in_s: Option<f64>,
}

impl Due {
    /// Lets `dt` seconds go by in which it can happen. Returns whether it is time. The first
    /// is after `not_before_s` and some of the time between two, by a lot from 0 to 1.
    fn step(&mut self, dt: f64, (every_s, not_before_s): (f64, f64), lot: f64) -> bool {
        let left_s = self.in_s.get_or_insert(not_before_s + lot * every_s * 0.5);
        if every_s <= 0.0 {
            return false;
        }
        *left_s -= dt;
        *left_s <= 0.0
    }
}

/// What the use control would do about one of these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offer {
    /// Ask whoever waits for a walker who is missing.
    AskFriend,
    /// Help a walker up who is lost.
    HelpHiker,
    /// Call somebody who fetches bees.
    CallKeeper,
    /// Ask a pilot how they are.
    AskPilot,
}

impl PlayServer {
    /// One tick of what nobody planned.
    pub(super) fn step_surprises(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.surprises.ticks += 1;
        if let Some(asked) = context.world.remove_resource::<Surprise>() {
            self.surprises.wanted = Some((asked, 0));
        }
        let asked = self.surprises.wanted.map(|(surprise, _)| surprise);
        if self.surprises.wanted.is_some_and(|(_, looks)| looks == 0)
            || self.surprises.ticks % LOOK_EVERY_TICKS == 1
        {
            let looked_s = dt * LOOK_EVERY_TICKS as f64;
            // What a scenario is about comes undisturbed.
            if asked.is_some() || !self.scenario_brings_its_own() {
                self.look_for_hikers(asked, looked_s, context);
                self.look_for_bees(asked, context);
                self.look_for_landings(asked, looked_s, context);
                self.look_for_sinkholes(asked, looked_s, context);
                self.look_for_the_astray(asked, looked_s, context);
                self.look_for_windfalls(asked, looked_s, context);
                self.look_for_failing_lights(asked, looked_s, context);
                self.look_for_getaways(asked, looked_s, context);
            }
            self.surprises.wanted = self
                .surprises
                .wanted
                .filter(|(surprise, looks)| {
                    *looks < MOST_LOOKS && !self.surprises.has_one(*surprise)
                })
                .map(|(surprise, looks)| (surprise, looks + 1));
        }
        self.search_goes_on(dt, context);
        self.bees_go_on(dt, context);
        self.landing_goes_on(dt, context);
        self.sinkhole_goes_on(dt, context);
        self.astray_goes_on(dt, context);
        self.windfall_goes_on(dt, context);
        self.getaway_goes_on(dt, context);
        context.world.insert_resource(self.surprises.watch.clone());
    }

    /// Whether aeroplanes show figures over the sea after so many seconds of play, in such
    /// weather.
    pub(super) fn has_air_show(&self, seconds: f64, weather: &Weather) -> bool {
        let wind_m_s = weather.wind_east_m_s.hypot(weather.wind_north_m_s);
        self.surprises.rules.air_show.is_on(
            self.local_hours(seconds),
            wind_m_s,
            weather.cloud_cover,
        ) && weather.rain_mm_h <= 0.0
    }

    /// One of the places where something could happen, so that not everything does near whoever
    /// came first.
    fn place_among(&mut self, places: &[Geodetic]) -> Option<Geodetic> {
        match places {
            [] | [_] => places.first().copied(),
            _ => places.get(self.surprises.rng.index(places.len())).copied(),
        }
    }

    /// Whether a player stands or walks somewhere outside with nothing else to do.
    fn is_about(player: &Player) -> bool {
        player.world_known && player.is_on_own_feet() && player.character.mode == Mode::OnFoot
    }

    fn surprise_offer(&self, player: &Player) -> Option<Offer> {
        if !Self::is_about(player) || !player.character.is_alive() {
            return None;
        }
        self.hiker_offer(player)
            .or_else(|| self.pilot_offer(player))
            .or_else(|| self.bee_offer(player))
    }

    /// What the use control would do about one of these, in words.
    pub(super) fn surprise_prompt(&self, player: &Player) -> Option<String> {
        Some(
            match self.surprise_offer(player)? {
                Offer::AskFriend => "Press E to ask who is missing",
                Offer::HelpHiker => "Press E to help them up",
                Offer::CallKeeper => "Press E to call a beekeeper",
                Offer::AskPilot => "Press E to ask the pilot if they are hurt",
            }
            .to_owned(),
        )
    }

    /// Whom those words are about.
    pub(super) fn surprise_sight(&self, player: &Player) -> Option<Sight> {
        let now = &self.surprises;
        let entity = match self.surprise_offer(player)? {
            Offer::AskFriend => now.search.now.as_ref()?.friend.entity,
            Offer::HelpHiker => now.search.now.as_ref()?.hiker.entity,
            Offer::AskPilot => now.landing.now.as_ref()?.pilot.as_ref()?.entity,
            Offer::CallKeeper => return None,
        };
        Some(Sight::Entity(entity))
    }

    /// The use control about one of these. Returns whether the press was used up.
    pub(super) fn use_surprise(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(offer) = self
            .players
            .get(&peer)
            .and_then(|player| self.surprise_offer(player))
        else {
            return false;
        };
        let said = match offer {
            Offer::AskFriend => self.ask_friend(),
            Offer::HelpHiker => self.help_hiker(peer),
            Offer::CallKeeper => self.call_keeper(),
            Offer::AskPilot => self.ask_pilot(),
        };
        self.tell_of_occasion(peer, said, context);
        true
    }
}
