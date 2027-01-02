//! The storm drains and the sewers under the streets: whoever stands on an iron cover lifts it, climbs down
//! the rungs and walks from chamber to chamber, and comes up again under another one.
//!
//! The ground is whole over them: whoever is below is carried through the drains by their own
//! rules, and not by the physics of the world above. What is seen of the drains is there only
//! while somebody is in them.

mod sewers;

use super::offered::{COVER_M, Sight};
use super::playground::{AtPlay, On};
use super::{PlayServer, Player};
use crate::play::near_tiles::NearTiles;
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_assembly::DrainRules;
use ow_assembly::SewerRules;
use ow_built::{CHAMBER_M, DRAIN_HIGH_M, DRAIN_WIDE_M, Drains, MANHOLE_M, MOST_LINKS, Pipe};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, Vec3, hypot, wrap_angle};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, PlayerActivity, StandIn, TakenFrom, TakenPlace};
pub use sewers::BlockSewer;
use sewers::{Inside, Sewers};
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::{PI, TAU};

mod things;

/// How near the middle of a cover somebody stands who can lift it, and how slowly they go, in
/// metres and in metres per second.
const REACH_M: f64 = 1.1;
const STANDS_M_S: f32 = 1.0;
/// How near the middle of a chamber somebody takes hold of its rungs, in metres.
const RUNGS_WITHIN_M: f64 = 1.15;
/// How near what has washed up one has to be to pick it up, and how far from the middle of the
/// chamber it lies, in metres.
const PICKS_WITHIN_M: f64 = 1.45;
const LIES_OUT_M: f64 = 1.05;
/// How near the cover on the rungs somebody is while it lies open, in metres.
const OPEN_WITHIN_M: f64 = 2.6;
/// How high over a cover a car's floor may be that stands on it, and from how high up that is
/// looked for, in metres.
const CAR_OVER_M: f64 = 1.3;
const LOOKS_FROM_M: f64 = 0.12;
/// Whoever is farther than this from where they were put has been taken elsewhere, in metres.
const TAKEN_AWAY_M: f64 = 4.0;
/// How many ways to have the rungs are weighed against each other.
const WAYS: u32 = 24;
/// How long somebody reads what they have found, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// What is said of a cover that cannot be lifted.
const HEAVY: &str = "Something heavy stands on the cover.";
const STOOD_ON: &str = "Somebody is standing on the cover.";
const KNOCKS: &str = "Somebody wants to open the cover you are standing on.";
const ON_RUNGS: &str = "Somebody else is on the rungs. Wait a moment.";
/// How near the middle of a cover somebody stands on it, or goes up or down under it, in metres.
const ON_COVER_M: f64 = 0.65;
/// How many degrees of latitude are a metre, about, for a first look at what is near.
const DEGREES_A_M: f64 = 1.0 / 110_000.0;
const SECONDS_PER_DAY: f64 = 86_400.0;
const CONCRETE: [f32; 4] = [0.5, 0.49, 0.46, 1.0];
/// How large the purse that has washed up is, in metres, and its colour.
const PURSE_M: Vec3 = Vec3::new(0.13, 0.05, 0.1);
const PURSE: [f32; 4] = [0.24, 0.14, 0.08, 1.0];

/// What somebody in the drains does.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    /// They climb down the rungs of a chamber and are so many metres under its cover.
    Down(usize, f64),
    /// They walk about.
    Walks,
    /// They climb up, and have so many metres left to the cover.
    Up(usize, f64),
}

/// Where in the drains a player is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Below {
    /// Which of the drains that are out.
    net: u64,
    phase: Phase,
    /// Whether it is a storm drain or a sewer.
    pipe: Pipe,
    /// The place over their head on the street.
    over: Geodetic,
}

impl Below {
    /// The cover or the piece of street they are under: what is kept of them, so that nobody
    /// comes back inside the ground.
    pub(super) fn over(&self) -> Geodetic {
        self.over
    }

    /// What they are shown to do there.
    pub(super) fn activity(&self) -> PlayerActivity {
        match self.pipe {
            Pipe::Drain => PlayerActivity::InDrain,
            Pipe::Sewer => PlayerActivity::InSewer,
        }
    }
}

/// Drains that somebody is in.
struct Net {
    tile: TileId,
    laid: Drains,
    /// Which way the rungs of each chamber are, as a heading in radians.
    rungs_rad: Vec<f64>,
    parts: Vec<Entity>,
    /// The covers that lie open, by their chambers.
    open: BTreeMap<usize, Entity>,
    /// What has washed up, by its chamber: what it is worth in cents, and where it lies.
    finds: BTreeMap<usize, (i64, Geodetic, Entity)>,
    /// What is in them beside, in sewers.
    inside: Inside,
}

/// What goes on in the drains, kept as a resource of the server's world for checks and tools to
/// read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DrainWatch {
    /// How many players are in them.
    pub below: usize,
    /// How many times a player climbed down in this session, and came up again.
    pub went: (u32, u32),
    /// What the drains that are out are like: the covers over their chambers, the first being
    /// the one that was lifted, and what lies in each, in cents.
    pub chambers: Vec<(Geodetic, i64)>,
    /// How many pieces of them are there to be seen.
    pub pieces: usize,
    /// How many rats are in them.
    pub rats: usize,
    /// How many sewers were blocked in this session, and how many of them players cleared.
    pub blocked: (u32, u32),
    /// The cover that a blocked sewer runs over at, and the one to climb down under to clear it.
    pub runs_over: Option<(Geodetic, Geodetic)>,
}

/// The drains that somebody is in, and what was found there.
pub(super) struct Underground {
    pub(super) rules: DrainRules,
    pub(super) sewers: Sewers,
    out: BTreeMap<u64, Net>,
    next: u64,
    watch: DrainWatch,
}

impl Underground {
    pub(super) fn new(rules: DrainRules, sewers: SewerRules) -> Self {
        Self {
            rules,
            sewers: Sewers::new(sewers),
            out: BTreeMap::new(),
            next: 0,
            watch: DrainWatch::default(),
        }
    }

    /// Whether somebody can climb down into these at all.
    fn is_open(&self, pipe: Pipe) -> bool {
        match pipe {
            Pipe::Drain => self.rules.enabled >= 0.5,
            Pipe::Sewer => self.sewers.rules.enabled >= 0.5,
        }
    }

    /// Whether they are too full of water to climb down into in so much rain.
    fn are_flooded(&self, pipe: Pipe, rain_mm_h: f64) -> bool {
        match pipe {
            Pipe::Drain => self.rules.are_flooded(rain_mm_h),
            Pipe::Sewer => self.sewers.rules.are_flooded(rain_mm_h),
        }
    }
}

/// The chamber under a cover of a tile as a place that things are taken from.
fn chamber_of(tile: TileId, cover: usize) -> TakenPlace {
    TakenPlace::in_tile(TakenFrom::Drain, tile, cover as u64)
}

fn piece(kind: StandIn, size: Vec3, color: [f32; 4], ground_drop: f32) -> Appearance {
    Appearance::Figure {
        kind,
        size,
        color,
        ground_drop,
        dents: Dents::NONE,
    }
}

/// The heading from one place to another, in radians.
fn heading_to(from: Geodetic, to: Geodetic) -> f64 {
    let way = LocalFrame::at(from).to_local(to.to_ecef());
    way.x.atan2(-way.z)
}

/// The place `up_m` metres over one.
fn lifted(at: Geodetic, up_m: f64) -> Geodetic {
    Geodetic {
        height_m: at.height_m + up_m,
        ..at
    }
}

impl Net {
    /// Which ways the drains go off from a chamber, as headings in radians.
    fn goes_off(laid: &Drains, shaft: usize) -> Vec<f64> {
        let ends = laid.legs.iter().filter_map(|leg| {
            let (from, to) = laid.ends(*leg)?;
            match shaft {
                shaft if shaft == leg.from => Some(heading_to(from, to)),
                shaft if shaft == leg.to => Some(heading_to(to, from)),
                _ => None,
            }
        });
        ends.take(MOST_LINKS).collect()
    }

    /// Sets up what is to be seen of some drains.
    fn set_up(
        (tile, laid): (TileId, Drains),
        washed_up: impl Fn(usize) -> Option<i64>,
        world: &mut World,
    ) -> Self {
        let mut net = Self {
            tile,
            rungs_rad: Vec::new(),
            parts: Vec::new(),
            open: BTreeMap::new(),
            finds: BTreeMap::new(),
            inside: Inside::default(),
            laid,
        };
        let (chamber, drain) = match net.laid.pipe {
            Pipe::Drain => (StandIn::DrainChamber, StandIn::Drain),
            Pipe::Sewer => (StandIn::SewerChamber, StandIn::Sewer),
        };
        for (index, shaft) in net.laid.shafts.iter().enumerate() {
            let legs = Self::goes_off(&net.laid, index);
            // The rungs are on the side where there is most wall.
            let rungs_rad = (0..WAYS)
                .map(|way| f64::from(way) / f64::from(WAYS) * TAU)
                .map(|way| {
                    let apart = legs.iter().map(|leg| wrap_angle(leg - way).abs());
                    (way, apart.fold(PI, f64::min))
                })
                .fold(
                    (0.0, -1.0),
                    |best, at| {
                        if at.1 > best.1 + 1e-6 { at } else { best }
                    },
                )
                .0;
            net.rungs_rad.push(rungs_rad);
            let mut color = [0.0, 0.0, 0.0, 1.0];
            for (share, leg) in color.iter_mut().zip(&legs) {
                let left_rad = (rungs_rad - leg).rem_euclid(TAU);
                *share = (left_rad / TAU) as f32;
            }
            let wide_m = (CHAMBER_M * 2.0) as f32;
            let high_m = (shaft.top.height_m - shaft.floor_m) as f32;
            let size = Vec3::new(wide_m, high_m, wide_m);
            let at = PlayServer::person_transform(shaft.floor(), rungs_rad);
            let look = piece(chamber, size, color, 0.0);
            net.parts.push(spawn_replicated(world, at, look).0);
            if let Some(cents) = washed_up(shaft.cover).filter(|_| index > 0) {
                // To the left of the rungs, or to their right where a drain goes off there.
                let aside = [1.1, -1.1, 1.7, -1.7].map(|aside: f64| rungs_rad + aside);
                let is_by_wall = |way: &f64| {
                    let mut apart = legs.iter().map(|leg| wrap_angle(leg - way).abs());
                    apart.all(|apart| apart > 0.8)
                };
                let way = aside.into_iter().find(is_by_wall).unwrap_or(rungs_rad);
                let out = ow_character::heading_vector(way) * LIES_OUT_M;
                let frame = LocalFrame::at(shaft.floor());
                let lies = Geodetic::from_ecef(frame.to_world(out));
                let at = PlayServer::person_transform(lies, way + 0.7);
                let look = piece(StandIn::Wallet, PURSE_M, PURSE, 0.0);
                let entity = spawn_replicated(world, at, look).0;
                net.finds.insert(index, (cents, lies, entity));
            }
        }
        for leg in &net.laid.legs {
            let Some((from, to)) = net.laid.ends(*leg) else {
                continue;
            };
            let way = LocalFrame::at(from).to_local(to.to_ecef());
            let long_m = hypot(way.x, way.z);
            let size = Vec3::new(DRAIN_WIDE_M as f32, DRAIN_HIGH_M as f32, long_m as f32);
            let falls_m = (from.height_m - to.height_m) as f32;
            let at = PlayServer::person_transform(from, heading_to(from, to));
            let look = piece(drain, size, CONCRETE, falls_m);
            net.parts.push(spawn_replicated(world, at, look).0);
        }
        net.put_things(world);
        net
    }

    fn vanish(self, world: &mut World) {
        let finds = self.finds.into_values().map(|(_, _, entity)| entity);
        for entity in self
            .parts
            .into_iter()
            .chain(self.open.into_values())
            .chain(finds)
            .chain(self.inside.entities())
        {
            world.despawn(entity);
        }
    }

    /// Where somebody is who hangs on the rungs of a chamber so many metres under its cover.
    fn on_rungs(&self, shaft: usize, under_m: f64) -> Option<(Geodetic, f64)> {
        let top = self.laid.shafts.get(shaft)?.top;
        let rungs_rad = self.rungs_rad.get(shaft).copied().unwrap_or(0.0);
        Some((lifted(top, -under_m), rungs_rad))
    }

    fn deep_m(&self, shaft: usize) -> f64 {
        let shaft = self.laid.shafts.get(shaft);
        shaft.map_or(0.0, |shaft| shaft.top.height_m - shaft.floor_m)
    }
}

impl PlayServer {
    /// Whether a player can use their hands at a cover.
    fn can_lift_cover(&self, player: &Player) -> bool {
        player.speed_m_s < STANDS_M_S && Self::has_hands_free(player)
    }

    /// The iron cover a player stands on: its tile and its place among the covers there.
    pub(super) fn cover_under(&self, player: &Player) -> Option<(TileId, usize)> {
        if !self.can_lift_cover(player) {
            return None;
        }
        let here = player.place;
        let (latitude_deg, longitude_deg) = (
            here.latitude_rad.to_degrees(),
            here.longitude_rad.to_degrees(),
        );
        // Twice as far to the east, for the meridians draw together.
        let within_deg = REACH_M * 2.0 * DEGREES_A_M;
        let frame = LocalFrame::at(here);
        let mut nearest: Option<(f64, (TileId, usize))> = None;
        let near = NearTiles::new(here, REACH_M);
        let tiles = self.ground.built_worked();
        for (tile, work) in tiles.filter(|(tile, _)| near.has(tile.id)) {
            for (index, cover) in work.manholes.0.iter().enumerate() {
                let point = cover.point;
                if (point.latitude_deg - latitude_deg).abs() > within_deg
                    || (point.longitude_deg - longitude_deg).abs() > within_deg
                {
                    continue;
                }
                let at =
                    Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, here.height_m);
                let off = frame.to_local(at.to_ecef());
                let away_m = hypot(off.x, off.z);
                let is_level = (cover.height_m - here.height_m).abs() < 1.5;
                if away_m < REACH_M
                    && is_level
                    && self.underground.is_open(cover.pipe)
                    && nearest.is_none_or(|(least_m, _)| away_m < least_m)
                {
                    nearest = Some((away_m, (tile.id, index)));
                }
            }
        }
        nearest.map(|(_, cover)| cover)
    }

    /// The cover a player could lift.
    pub(super) fn cover_sight(&self, player: &Player) -> Option<Sight> {
        let (tile, index) = self.cover_under(player)?;
        let mut works = self.ground.built_worked();
        let (_, work) = works.find(|(other, _)| other.id == tile)?;
        let cover = work.manholes.0.get(index)?;
        let (latitude_deg, longitude_deg) = (cover.point.latitude_deg, cover.point.longitude_deg);
        let foot = Geodetic::from_degrees(latitude_deg, longitude_deg, cover.height_m);
        Some(Sight::spot(foot, 0.0, COVER_M))
    }

    /// What the use control would do on an iron cover, or below.
    pub(super) fn drain_prompt(&self, player: &Player) -> Option<String> {
        if let Some(On::Drain(below)) = player.at_play.map(|play| play.on) {
            return Some(self.prompt_below(player, below).to_owned());
        }
        let (tile, cover) = self.cover_under(player)?;
        let pipe = self.pipe_of(tile, cover)?;
        let is_flooded = (self.underground).are_flooded(pipe, player.below.rain_mm_h);
        let words = match pipe {
            _ if self.runs_over(tile, cover) => {
                "Foul water comes up here. Climb down under the next cover"
            }
            Pipe::Drain if is_flooded => "The storm drain is full of rushing water",
            Pipe::Sewer if is_flooded => "The sewer is full of water",
            Pipe::Drain => "Press E to lift the cover and climb down",
            Pipe::Sewer => "Press E to lift the cover and climb down into the sewer",
        };
        Some(words.to_owned())
    }

    /// What lies under a cover.
    fn pipe_of(&self, tile: TileId, cover: usize) -> Option<Pipe> {
        let (_, work) = (self.ground.built_worked()).find(|(built, _)| built.id == tile)?;
        Some(work.manholes.0.get(cover)?.pipe)
    }

    fn prompt_below(&self, player: &Player, below: Below) -> &'static str {
        let Some(net) = self.underground.out.get(&below.net) else {
            return "";
        };
        if below.phase != Phase::Walks {
            return "";
        }
        if Self::purse_near(net, player.place).is_some() {
            return "Press E to pick up the purse";
        }
        if net.inside.is_by_plug(player.place) {
            return "Press E to break up what blocks the sewer";
        }
        if net.laid.shaft_at(player.place, RUNGS_WITHIN_M).is_some() {
            return "Press E to climb up to the street";
        }
        if (self.underground).are_flooded(below.pipe, player.below.rain_mm_h) {
            return "The water is rising. Go to the nearest ladder";
        }
        ""
    }

    /// The chamber with something to pick up within reach.
    fn purse_near(net: &Net, place: Geodetic) -> Option<usize> {
        let here = place.to_ecef();
        let mut finds = net.finds.iter();
        finds
            .find(|(_, (_, lies, _))| lies.to_ecef().distance(here) < PICKS_WITHIN_M)
            .map(|(shaft, _)| *shaft)
    }

    /// Whether something heavy stands or lies on the road over a cover.
    fn is_under_something(
        &self,
        top: Geodetic,
        player: &Player,
        physics: &dyn PhysicsPort,
    ) -> bool {
        let from = lifted(top, LOOKS_FROM_M).to_ecef();
        let up = LocalFrame::at(top).up.as_vec3();
        let people: Vec<_> = self
            .players
            .values()
            .filter_map(|other| other.body)
            .collect();
        physics
            .raycast(from, up, CAR_OVER_M, player.body)
            .is_some_and(|hit| !people.contains(&hit.body))
    }

    /// Whether another player stands on a cover or is on the rungs under it, and tells both so.
    /// Whoever climbed through them would lift them off the street.
    fn is_taken_by_others(&mut self, peer: PeerId, top: Geodetic, seconds: f64) -> bool {
        let at = top.to_ecef();
        let found = (self.players.iter())
            .filter(|(other, _)| **other != peer)
            .find_map(|(other, player)| match player.at_play.map(|play| play.on) {
                Some(On::Drain(below)) => (below.phase != Phase::Walks
                    && below.over.to_ecef().distance(at) < ON_COVER_M)
                    .then_some((*other, ON_RUNGS)),
                _ => {
                    (player.place.to_ecef().distance(at) < ON_COVER_M).then_some((*other, STOOD_ON))
                }
            });
        let Some((other, why)) = found else {
            return false;
        };
        let until_s = seconds + TOLD_FOR_S;
        if why == STOOD_ON
            && let Some(other) = self.players.get_mut(&other)
        {
            other.said = Some((KNOCKS.to_owned(), until_s));
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((why.to_owned(), until_s));
        }
        true
    }

    /// The use control on an iron cover, or below. Returns whether the press was used up.
    pub(super) fn use_drain(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(On::Drain(below)) = player.at_play.map(|play| play.on) {
            self.use_below(peer, below, context);
            return true;
        }
        let Some((tile, cover)) = self.cover_under(player) else {
            return false;
        };
        let physics = context.ports.physics.as_ref();
        let seconds = context.clock.simulated_seconds();
        let Some(pipe) = self.pipe_of(tile, cover) else {
            return false;
        };
        let is_flooded = (self.underground).are_flooded(pipe, player.below.rain_mm_h)
            || self.runs_over(tile, cover);
        let joined = (self.underground.out.iter())
            .filter(|(_, net)| net.tile == tile)
            .find_map(|(id, net)| {
                let shaft = net.laid.shafts.iter().position(|it| it.cover == cover)?;
                Some((*id, shaft))
            });
        let found = joined.or_else(|| {
            let laid = self.lay_drains(tile, cover)?;
            let day = self.day_number(seconds);
            let seed = self.config.weather_seed ^ u64::from(tile.x) << 32 ^ u64::from(tile.y);
            let Underground {
                rules,
                sewers,
                out,
                next,
                ..
            } = &mut self.underground;
            let takings = &self.takings;
            let number = |cover: usize| seed.wrapping_add(cover as u64);
            let finds = match laid.pipe {
                Pipe::Drain => *rules,
                Pipe::Sewer => DrainRules {
                    finds_share: sewers.rules.finds_share,
                    ..*rules
                },
            };
            let washed_up = |cover: usize| {
                let cents = finds.washed_up_cents(number(cover), day);
                cents.filter(|_| takings.on(chamber_of(tile, cover), day as i64) == 0)
            };
            let id = *next;
            *next += 1;
            let mut net = Net::set_up((tile, laid), washed_up, context.world);
            let about = (&sewers.rules, sewers.block);
            net.fill_sewers(about, number, day, context.world);
            out.insert(id, net);
            Some((id, 0))
        });
        let Some((id, shaft)) = found else {
            return false;
        };
        let top = (self.underground.out.get(&id)).and_then(|net| net.laid.shafts.get(shaft));
        let (Some(top), Some(player)) = (top.map(|it| it.top), self.players.get(&peer)) else {
            return false;
        };
        if is_flooded {
            return true;
        }
        if self.is_under_something(top, player, physics) {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((HEAVY.to_owned(), seconds + TOLD_FOR_S));
            }
            return true;
        }
        if self.is_taken_by_others(peer, top, seconds) {
            return true;
        }
        let below = Below {
            net: id,
            phase: Phase::Down(shaft, 0.0),
            pipe,
            over: top,
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.at_play = Some(AtPlay {
                on: On::Drain(below),
                shown: Self::person_transform(top, player.character.facing_rad),
                figure: StandIn::OnLadder,
            });
            player.fighter.bout.call_off();
        }
        self.underground.watch.went.0 += 1;
        let what = match pipe {
            Pipe::Drain => "storm drain",
            Pipe::Sewer => "sewer",
        };
        let told = format!(
            "a player climbed down into a {what} at {:.6}, {:.6}",
            top.latitude_deg(),
            top.longitude_deg()
        );
        context.ports.telemetry.log(Severity::Info, "play", &told);
        true
    }

    /// Which day it is, counted from long ago.
    fn day_number(&self, seconds: f64) -> u64 {
        (self.world_time(seconds).unix_seconds / SECONDS_PER_DAY).max(0.0) as u64
    }

    /// The drains that can be walked from a cover.
    fn lay_drains(&self, tile: TileId, cover: usize) -> Option<Drains> {
        let (_, work) = (self.ground.built_worked()).find(|(built, _)| built.id == tile)?;
        let (covers, links) = &work.manholes;
        let near_m = covers.get(cover)?.height_m;
        let ground_m = |at: Geodetic| self.ground.height_m(at.latitude_rad, at.longitude_rad);
        let is_barred = |at: Geodetic| self.ground.has_tunnel(at.latitude_rad, at.longitude_rad);
        Drains::from_cover(
            covers,
            links,
            (cover, self.underground.rules.reach_m),
            &|at| ground_m(at).filter(|up_m| (up_m - near_m).abs() < 60.0),
            &is_barred,
        )
    }

    /// The use control of somebody who is below.
    fn use_below(&mut self, peer: PeerId, below: Below, context: &mut ServerContext<'_>) {
        let seconds = context.clock.simulated_seconds();
        let day = self.day_number(seconds);
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Some(net) = self.underground.out.get(&below.net) else {
            return;
        };
        if below.phase != Phase::Walks {
            return;
        }
        if let Some(shaft) = Self::purse_near(net, player.place) {
            let (Some((cents, ..)), Some(cover)) = (
                net.finds.get(&shaft).copied(),
                net.laid.shafts.get(shaft).map(|it| it.cover),
            ) else {
                return;
            };
            let tile = net.tile;
            // The drains somebody else went down into may reach the same chamber.
            let of_tile = self
                .underground
                .out
                .values_mut()
                .filter(|net| net.tile == tile);
            for net in of_tile {
                let shafts = net.laid.shafts.iter();
                if let Some(shaft) = shafts.clone().position(|it| it.cover == cover)
                    && let Some((_, _, entity)) = net.finds.remove(&shaft)
                {
                    context.world.despawn(entity);
                }
            }
            self.takings.take(chamber_of(tile, cover), day as i64);
            if let Some(player) = self.players.get_mut(&peer) {
                let money = &mut player.inventory.money_cents;
                *money = money.saturating_add(cents);
                let sum = money_text(cents);
                let said = format!("There is {sum} in the purse.");
                player.said = Some((said, seconds + TOLD_FOR_S));
            }
            return;
        }
        if self.clear_sewer(peer, below, context) {
            return;
        }
        let (Some(net), Some(player)) = (
            self.underground.out.get(&below.net),
            self.players.get(&peer),
        ) else {
            return;
        };
        let Some(shaft) = net.laid.shaft_at(player.place, RUNGS_WITHIN_M) else {
            return;
        };
        let Some(top) = net.laid.shafts.get(shaft).map(|it| it.top) else {
            return;
        };
        let deep_m = net.deep_m(shaft);
        if self.is_under_something(top, player, context.ports.physics.as_ref()) {
            if let Some(player) = self.players.get_mut(&peer) {
                player.said = Some((HEAVY.to_owned(), seconds + TOLD_FOR_S));
            }
            return;
        }
        if self.is_taken_by_others(peer, top, seconds) {
            return;
        }
        if let Some(play) = self
            .players
            .get_mut(&peer)
            .and_then(|it| it.at_play.as_mut())
        {
            play.on = On::Drain(Below {
                phase: Phase::Up(shaft, deep_m),
                over: top,
                ..below
            });
        }
    }

    /// One tick of those who are in the drains.
    pub(super) fn step_drains(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.underground.out.is_empty() {
            return;
        }
        let below: Vec<(PeerId, Below)> = (self.players.iter())
            .filter_map(|(peer, player)| match player.at_play?.on {
                On::Drain(below) => Some((*peer, below)),
                _ => None,
            })
            .collect();
        let mut used = BTreeSet::new();
        let mut open: BTreeSet<(u64, usize)> = BTreeSet::new();
        for (peer, mut at) in below {
            let input = inputs.of(peer).copied().unwrap_or_default();
            let rules = self.character_rules;
            let drains = self.underground.rules;
            let (Some(net), Some(player)) = (
                self.underground.out.get(&at.net),
                self.players.get_mut(&peer),
            ) else {
                continue;
            };
            let rain_mm_h = player.below.rain_mm_h;
            let there = player
                .at_play
                .map_or(DVec3::ZERO, |play| play.shown.translation);
            let is_away = player.place.to_ecef().distance(there) > TAKEN_AWAY_M;
            if is_away || !player.character.is_alive() {
                player.at_play = None;
                if !is_away {
                    player.place = lifted(at.over, 0.02);
                }
                continue;
            }
            used.insert(at.net);
            let (mut facing_rad, mut figure) = (player.character.facing_rad, StandIn::OnLadder);
            let mut place = player.place;
            let mut speed_m_s = 0.0;
            let climbs_m = drains.climb_m_s.max(0.2) * dt;
            match &mut at.phase {
                Phase::Down(shaft, under_m) => {
                    *under_m += climbs_m;
                    let deep_m = net.deep_m(*shaft);
                    if *under_m < OPEN_WITHIN_M {
                        open.insert((at.net, *shaft));
                    }
                    if let Some(on) = net.on_rungs(*shaft, under_m.min(deep_m)) {
                        (place, facing_rad) = on;
                    }
                    if *under_m >= deep_m {
                        at.phase = Phase::Walks;
                    }
                }
                Phase::Up(shaft, under_m) => {
                    *under_m -= climbs_m;
                    let shaft = *shaft;
                    if *under_m < OPEN_WITHIN_M {
                        open.insert((at.net, shaft));
                    }
                    if let Some(on) = net.on_rungs(shaft, under_m.max(0.0)) {
                        (place, facing_rad) = on;
                    }
                    if *under_m <= 0.0 {
                        player.at_play = None;
                        player.character.mode = Mode::Falling;
                        player.character.velocity = DVec3::ZERO;
                        player.character.facing_rad = facing_rad;
                        player.place = lifted(place, 0.05);
                        (player.climb_m_s, player.above_m) = (0.0, 0.0);
                        self.underground.watch.went.1 += 1;
                        continue;
                    }
                }
                Phase::Walks => {
                    let heading_rad = f64::from(input.heading_rad);
                    let (ahead, right) = (f64::from(input.forward), f64::from(input.right));
                    let push = hypot(ahead, right).min(1.0);
                    figure = StandIn::Person;
                    if push > 0.05 && !player.composure.is_down() {
                        let way_rad = heading_rad + right.atan2(ahead);
                        let fast = if input.sprint {
                            rules.run_speed_m_s
                        } else {
                            rules.walk_speed_m_s
                        };
                        let pace = match at.pipe {
                            Pipe::Drain => drains.pace_in(rain_mm_h),
                            Pipe::Sewer => 1.0,
                        };
                        let goes_m = fast * push * pace * dt;
                        let frame = LocalFrame::at(place);
                        let step = ow_character::heading_vector(way_rad) * goes_m;
                        let to = Geodetic::from_ecef(frame.to_world(step));
                        let kept = (net.laid.kept_in(to))
                            .filter(|(kept, _)| !net.inside.is_in_the_way(place, *kept));
                        if let Some((kept, _)) = kept {
                            let gone = frame.to_local(kept.to_ecef());
                            speed_m_s = hypot(gone.x, gone.z) / dt.max(1e-6);
                            place = kept;
                        }
                        facing_rad = way_rad;
                    }
                    at.over = net
                        .laid
                        .shafts
                        .iter()
                        .map(|shaft| shaft.top)
                        .min_by(|a, b| {
                            let away = |top: &Geodetic| top.to_ecef().distance(place.to_ecef());
                            away(a).total_cmp(&away(b))
                        })
                        .unwrap_or(at.over);
                }
            }
            player.place = place;
            player.character.facing_rad = facing_rad;
            player.character.velocity = DVec3::ZERO;
            (player.climb_m_s, player.above_m) = (0.0, 0.0);
            player.speed_m_s = speed_m_s as f32;
            player.at_play = Some(AtPlay {
                on: On::Drain(at),
                shown: Self::person_transform(place, facing_rad),
                figure,
            });
        }
        self.show_drains(&used, &open, context);
    }

    /// Takes away the drains nobody is in any more and lays covers aside or back.
    fn show_drains(
        &mut self,
        used: &BTreeSet<u64>,
        open: &BTreeSet<(u64, usize)>,
        context: &mut ServerContext<'_>,
    ) {
        let Underground {
            out, watch, sewers, ..
        } = &mut self.underground;
        let left: Vec<u64> = out
            .keys()
            .filter(|id| !used.contains(id))
            .copied()
            .collect();
        for id in left {
            if let Some(net) = out.remove(&id) {
                net.vanish(context.world);
            }
        }
        for (id, net) in out.iter_mut() {
            let shut: Vec<usize> = (net.open.keys())
                .filter(|shaft| !open.contains(&(*id, **shaft)))
                .copied()
                .collect();
            for shaft in shut {
                if let Some(entity) = net.open.remove(&shaft) {
                    context.world.despawn(entity);
                }
            }
            for (_, shaft) in open.iter().filter(|(of, _)| of == id) {
                if net.open.contains_key(shaft) {
                    continue;
                }
                let Some(top) = net.laid.shafts.get(*shaft).map(|it| it.top) else {
                    continue;
                };
                let rungs_rad = net.rungs_rad.get(*shaft).copied().unwrap_or(0.0);
                let wide_m = (MANHOLE_M * 2.0) as f32;
                let size = Vec3::new(wide_m, 0.05, wide_m);
                let look = piece(StandIn::OpenManhole, size, [0.2, 0.2, 0.21, 1.0], 0.0);
                let at = Self::person_transform(top, rungs_rad);
                net.open
                    .insert(*shaft, spawn_replicated(context.world, at, look).0);
            }
        }
        watch.below = (self.players.values())
            .filter(|player| player.is_below())
            .count();
        let covers = out.values().flat_map(|net| {
            let shafts = net.laid.shafts.iter().enumerate();
            shafts.map(|(index, shaft)| {
                (
                    shaft.top,
                    net.finds.get(&index).map_or(0, |(cents, ..)| *cents),
                )
            })
        });
        watch.chambers = covers.collect();
        watch.pieces = out.values().map(|net| net.parts.len()).sum();
        watch.rats = out.values().map(|net| net.inside.rats.len()).sum();
        watch.blocked = sewers.blocks;
        context.world.insert_resource(watch.clone());
    }
}

impl Player {
    /// Whether they are in a storm drain, where nothing of the street sees or reaches them.
    pub(super) fn is_below(&self) -> bool {
        self.below().is_some()
    }

    /// Where in the drains they are, if they are.
    pub(super) fn below(&self) -> Option<Below> {
        match self.at_play?.on {
            On::Drain(below) => Some(below),
            _ => None,
        }
    }
}
