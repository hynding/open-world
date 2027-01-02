//! What is special to the sewers under the larger streets: foul air that stands in some of the
//! chambers, rats that run from whoever comes, and a main that is blocked, so that what it
//! carries comes up through a cover in the street until somebody clears it or the city does.

use super::{Below, Net, Phase, TOLD_FOR_S, Underground, heading_to, piece};
use crate::play::server::PlayServer;
use crate::play::server::beast::beast_transform;
use crate::play::server::hydrants::{IRON, Jet};
use crate::play::server::playground::On;
use crate::{ServerContext, spawn_replicated};
use ow_assembly::SewerRules;
use ow_built::{DRAIN_HIGH_M, DRAIN_WIDE_M, Pipe};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_inventory::money_text;
use ow_math::{DVec3, SeededRng, Transform, Vec3, hypot};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// How far off a player a cover is that runs over, in metres, and how near at the least.
const RUNS_OVER_M: (f64, f64) = (18.0, 160.0);
/// How far from the next chamber what blocks a main lies, in metres, and how long it is.
const LIES_IN_M: f64 = 7.0;
const LONG_M: f64 = 1.6;
/// How near it somebody comes, and how near they have to be to go at it, in metres.
const KEEPS_OFF_M: f64 = 1.25;
const GOES_AT_IT_M: f64 = 2.3;
const FAT: [f32; 4] = [0.36, 0.34, 0.26, 1.0];
/// How wide the hole in the cover is that the water wells up through, and how long and thick
/// the foul patch about it, in metres.
const SPILLS_M: f32 = 0.5;
const PATCH_M: Vec3 = Vec3::new(3.2, 0.04, 7.5);
const PATCH_UP_M: f64 = 0.01;
const FOUL: [f32; 4] = [0.03, 0.032, 0.014, 1.0];
/// How large a rat is, in metres, and its colour.
const RAT_M: Vec3 = Vec3::new(0.08, 0.104, 0.312);
const RAT: [f32; 4] = [0.13, 0.095, 0.065, 1.0];
/// How far from the middle of its chamber a rat sits, in metres, at the most.
const SITS_OUT_M: f64 = 7.0;
/// How often somebody in foul air is told of it, in seconds.
const TOLD_AGAIN_S: f64 = 5.0;
/// Mixed into the numbers of the session for what happens by itself.
const BLOCKS_SALT: u64 = 0x0062_6c6f_636b;
const RATS_SALT: u64 = 0x0072_6174_7321;

/// A request for a sewer near the first player to be blocked, put in the server's world as a
/// resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockSewer;

/// A main that is blocked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Block {
    tile: TileId,
    /// The covers at its two ends, by their places among those of the tile: the one it runs
    /// over at, and the one that what blocks it lies near.
    over: usize,
    by: usize,
    /// The cover it comes up through.
    place: Geodetic,
    /// The cover at the other end.
    down: Geodetic,
    /// How much of it is left, as a share.
    left: f64,
    until_s: f64,
}

/// What the sewers of a session are like.
pub(in crate::play::server) struct Sewers {
    pub(in crate::play::server) rules: SewerRules,
    is_asked: bool,
    hour: Option<i64>,
    pub(super) block: Option<Block>,
    /// How many pieces of what blocks it each player has broken away.
    broke: BTreeMap<PeerId, u32>,
    /// How long each player has been in foul air, and when they are told of it again, in
    /// seconds.
    breathes: BTreeMap<PeerId, (f64, f64)>,
    /// How many mains were blocked, and cleared by players.
    pub(super) blocks: (u32, u32),
}

impl Sewers {
    pub(super) fn new(rules: SewerRules) -> Self {
        Self {
            rules,
            is_asked: false,
            hour: None,
            block: None,
            broke: BTreeMap::new(),
            breathes: BTreeMap::new(),
            blocks: (0, 0),
        }
    }

    /// Asks for one to be blocked. Returns false when one is, or the rules allow none.
    pub(in crate::play::server) fn ask(&mut self) -> bool {
        let may = self.rules.enabled >= 0.5 && self.block.is_none() && !self.is_asked;
        self.is_asked |= may;
        may
    }
}

/// A rat in the sewers.
pub(super) struct Rat {
    at: Geodetic,
    heading_rad: f64,
    entity: Entity,
}

/// What is in some sewers beside the walls.
#[derive(Default)]
pub(super) struct Inside {
    /// The chambers that foul air stands in.
    foul: Vec<usize>,
    pub(super) rats: Vec<Rat>,
    /// What blocks them, and where it lies.
    plug: Option<(Geodetic, Entity)>,
}

impl Inside {
    /// Every entity of it.
    pub(super) fn entities(self) -> impl Iterator<Item = Entity> {
        let plug = self.plug.map(|(_, entity)| entity);
        self.rats.into_iter().map(|rat| rat.entity).chain(plug)
    }

    /// Whether what blocks the main keeps somebody from going from one place to another.
    pub(super) fn is_in_the_way(&self, from: Geodetic, to: Geodetic) -> bool {
        let Some((lies, _)) = self.plug else {
            return false;
        };
        let [lies, from, to] = [lies, from, to].map(|at| at.to_ecef());
        lies.distance(to) < KEEPS_OFF_M && lies.distance(to) < lies.distance(from)
    }

    /// Whether what blocks the main is within reach.
    pub(super) fn is_by_plug(&self, place: Geodetic) -> bool {
        let here = place.to_ecef();
        (self.plug).is_some_and(|(lies, _)| lies.to_ecef().distance(here) < GOES_AT_IT_M)
    }
}

/// The place so far along the way from one to another, in metres, level with the floor there.
fn along(from: Geodetic, to: Geodetic, gone_m: f64) -> Geodetic {
    let frame = LocalFrame::at(from);
    let way = frame.to_local(to.to_ecef());
    let share = gone_m / hypot(way.x, way.z).max(0.1);
    let level = frame.to_world(DVec3::new(way.x * share, 0.0, way.z * share));
    Geodetic {
        height_m: from.height_m + (to.height_m - from.height_m) * share,
        ..Geodetic::from_ecef(level)
    }
}

impl Net {
    /// Has the rats, the foul air and what blocks a main in some sewers. `number` tells their
    /// chambers from all others.
    pub(super) fn fill_sewers(
        &mut self,
        (rules, block): (&SewerRules, Option<Block>),
        number: impl Fn(usize) -> u64,
        day: u64,
        world: &mut World,
    ) {
        if self.laid.pipe != Pipe::Sewer {
            return;
        }
        for (index, shaft) in self.laid.shafts.iter().enumerate() {
            let number = number(shaft.cover);
            // Whoever lifts a cover lets the air in.
            if index > 0 && rules.is_foul(number, day) {
                self.inside.foul.push(index);
            }
            let mut rng = SeededRng::new(number ^ RATS_SALT).fork(day);
            for _ in 0..rules.rats(number) {
                let way = rng.range(0.0, std::f64::consts::TAU);
                let out = ow_character::heading_vector(way) * rng.range(0.5, SITS_OUT_M);
                let at = Geodetic::from_ecef(LocalFrame::at(shaft.floor()).to_world(out));
                let Some((at, _)) = self.laid.kept_in(at) else {
                    continue;
                };
                let look = piece(StandIn::Rat, RAT_M, RAT, 0.0);
                let (entity, _) = spawn_replicated(world, beast_transform(at, way, 0.0), look);
                self.inside.rats.push(Rat {
                    at,
                    heading_rad: way,
                    entity,
                });
            }
        }
        if let Some(block) = block.filter(|block| block.tile == self.tile) {
            self.put_plug(block, world);
        }
    }

    /// Puts what blocks a main where it lies, if that main is one of these.
    fn put_plug(&mut self, block: Block, world: &mut World) {
        let floor = |cover: usize| {
            let mut shafts = self.laid.shafts.iter();
            shafts.find(|it| it.cover == cover).map(|it| it.floor())
        };
        let (Some(by), Some(over)) = (floor(block.by), floor(block.over)) else {
            return;
        };
        let lies = along(by, over, LIES_IN_M);
        let size = Vec3::new(DRAIN_WIDE_M as f32, DRAIN_HIGH_M as f32, LONG_M as f32);
        let at = PlayServer::person_transform(lies, heading_to(by, over));
        let look = piece(StandIn::Blockage, size, FAT, 0.0);
        let (entity, _) = spawn_replicated(world, at, look);
        self.inside.plug = Some((lies, entity));
    }

    /// Has the rats run from some people, `dt` seconds later.
    fn run_rats(&mut self, people: &[DVec3], rules: &SewerRules, dt: f64, world: &mut World) {
        for rat in &mut self.inside.rats {
            let here = rat.at.to_ecef();
            let nearest = people
                .iter()
                .map(|at| (at.distance(here), at))
                .filter(|(away_m, _)| *away_m < rules.rats_wary_m)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, from)) = nearest else { continue };
            let frame = LocalFrame::at(rat.at);
            let off = frame.to_local(*from);
            let away = DVec3::new(-off.x, 0.0, -off.z).normalize_or(-DVec3::Z);
            let step = away * (rules.rats_run_m_s.max(0.0) * dt);
            let to = Geodetic::from_ecef(frame.to_world(step));
            let Some((kept, _)) = self.laid.kept_in(to) else {
                continue;
            };
            let gone = frame.to_local(kept.to_ecef());
            if hypot(gone.x, gone.z) < 1e-4 {
                continue;
            }
            rat.heading_rad = gone.x.atan2(-gone.z);
            rat.at = kept;
            let _ = world.insert(rat.entity, beast_transform(rat.at, rat.heading_rad, 0.0));
        }
    }
}

impl PlayServer {
    /// Whether the cover at the top of some rungs is the one that a blocked main runs over at.
    pub(super) fn runs_over(&self, tile: TileId, cover: usize) -> bool {
        (self.underground.sewers.block)
            .is_some_and(|block| block.tile == tile && block.over == cover)
    }

    /// One tick of the sewers.
    pub(in crate::play::server) fn step_sewers(
        &mut self,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if context.world.remove_resource::<BlockSewer>().is_some() {
            self.underground.sewers.ask();
        }
        let now_s = context.clock.simulated_seconds();
        self.draw_for_blocks(now_s);
        if std::mem::take(&mut self.underground.sewers.is_asked) {
            self.block_sewer(now_s, context);
        }
        if (self.underground.sewers.block).is_some_and(|block| block.until_s <= now_s) {
            self.unblock(context);
        }
        let below: Vec<(PeerId, Below, Geodetic)> = (self.players.iter())
            .filter_map(|(peer, player)| match player.at_play?.on {
                On::Drain(below) => Some((*peer, below, player.place)),
                _ => None,
            })
            .collect();
        let rules = self.underground.sewers.rules;
        for (id, net) in &mut self.underground.out {
            let here = below.iter().filter(|(_, below, _)| below.net == *id);
            let people: Vec<DVec3> = here.map(|(.., place)| place.to_ecef()).collect();
            net.run_rats(&people, &rules, dt, context.world);
        }
        self.breathe(&below, now_s, dt);
    }

    /// Draws each hour of the world whether a main gets blocked by itself.
    fn draw_for_blocks(&mut self, now_s: f64) {
        let hour = (self.world_time(now_s).julian_day() * 24.0).floor() as i64;
        let last = self.underground.sewers.hour.replace(hour);
        if last.is_none_or(|last| last == hour) || self.scenario_brings_its_own() {
            return;
        }
        let seed = self.config.weather_seed ^ BLOCKS_SALT;
        let mut rng = SeededRng::new(seed).fork(hour.unsigned_abs());
        let share = self.underground.sewers.rules.blocks_a_day / 24.0;
        if rng.chance(share.clamp(0.0, 1.0)) {
            self.underground.sewers.ask();
        }
    }

    /// Hurts whoever stays where the air is foul.
    fn breathe(&mut self, below: &[(PeerId, Below, Geodetic)], now_s: f64, dt: f64) {
        let Self {
            underground,
            players,
            character_rules,
            ..
        } = self;
        let (out, sewers) = (&underground.out, &mut underground.sewers);
        let rules = sewers.rules;
        sewers.breathes.retain(|peer, _| {
            let mut those = below.iter();
            those.any(|(other, ..)| other == peer)
        });
        for (peer, below, place) in below {
            let here = place.to_ecef();
            let is_foul = out.get(&below.net).is_some_and(|net| {
                let foul = net.inside.foul.iter();
                let mut foul = foul.filter_map(|index| net.laid.shafts.get(*index));
                foul.any(|it| it.floor().to_ecef().distance(here) < rules.foul_within_m)
            });
            let (been_s, told_s) = sewers.breathes.entry(*peer).or_default();
            if !is_foul {
                // They get their breath back.
                *been_s = (*been_s - dt).max(0.0);
                continue;
            }
            *been_s += dt;
            let Some(player) = players.get_mut(peer) else {
                continue;
            };
            let harm = rules.harm(*been_s, dt) * character_rules.health;
            player.character.health = (player.character.health - harm).max(0.0);
            if now_s >= *told_s {
                *told_s = now_s + TOLD_AGAIN_S;
                let says = if harm > 0.0 {
                    "You can hardly breathe. Get out of here"
                } else {
                    "The air is foul here. Do not stay"
                };
                player.said = Some((says.to_owned(), now_s + TOLD_AGAIN_S));
            }
        }
    }

    /// Blocks a main near a player, whose water then comes up in the street.
    fn block_sewer(&mut self, now_s: f64, context: &mut ServerContext<'_>) {
        let players = self.watchers();
        let (least_m, most_m) = RUNS_OVER_M;
        let mut nearest: Option<(f64, Block, f64)> = None;
        for (tile, work) in self.ground.built_worked() {
            let (covers, links) = &work.manholes;
            for (a, b) in links {
                let (Some(one), Some(other)) = (covers.get(*a), covers.get(*b)) else {
                    continue;
                };
                if one.pipe != Pipe::Sewer {
                    continue;
                }
                let at = |cover: &ow_built::Manhole| {
                    let point = cover.point;
                    let height_m = cover.height_m;
                    Geodetic::from_degrees(point.latitude_deg, point.longitude_deg, height_m)
                };
                let long_m = at(one).to_ecef().distance(at(other).to_ecef());
                for (over, by, cover, down) in [(*a, *b, one, other), (*b, *a, other, one)] {
                    let place = at(cover);
                    let away = players.iter().map(|it| it.distance(place.to_ecef()));
                    let away_m = away.fold(f64::INFINITY, f64::min);
                    if !(least_m..most_m).contains(&away_m)
                        || long_m < LIES_IN_M * 2.0 + LONG_M
                        || nearest.is_some_and(|(best_m, ..)| best_m <= away_m)
                    {
                        continue;
                    }
                    let block = Block {
                        tile: tile.id,
                        over,
                        by,
                        place,
                        down: at(down),
                        left: 1.0,
                        until_s: now_s + self.underground.sewers.rules.cleared_after_s,
                    };
                    nearest = Some((away_m, block, cover.heading_rad));
                }
            }
        }
        // Nobody is under there, or they would be walled in.
        let is_free = |block: &Block| {
            let mut nets = self.underground.out.values();
            !nets.any(|net| net.tile == block.tile)
        };
        let Some((away_m, block, heading_rad)) = nearest.filter(|(_, block, _)| is_free(block))
        else {
            return;
        };
        let rules = self.underground.sewers.rules;
        let frame = LocalFrame::at(block.place);
        let turned = PlayServer::person_transform(block.place, heading_rad).rotation;
        let lies = |up_m: f64| {
            Transform::from_translation(frame.origin + frame.up * up_m).with_rotation(turned)
        };
        let high_m = rules.spills_up_m.max(0.1);
        let water = Appearance::Figure {
            kind: StandIn::BrokenHydrant,
            size: Vec3::new(SPILLS_M, high_m as f32, SPILLS_M),
            color: IRON,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let patch = Appearance::Primitive {
            shape: PrimitiveShape::Cuboid,
            size: PATCH_M,
            color: FOUL,
        };
        let (water, _) = spawn_replicated(context.world, lies(0.0), water);
        let patch_m = PATCH_UP_M - f64::from(PATCH_M.y) * 0.5;
        let (patch, _) = spawn_replicated(context.world, lies(patch_m), patch);
        let runs_s = rules.cleared_after_s + 1.0;
        let jet = Jet::new(vec![water, patch], block.place, high_m, runs_s);
        self.hydrants.run(jet.in_the_road());
        self.underground.sewers.block = Some(block);
        self.underground.sewers.broke.clear();
        self.underground.sewers.blocks.0 += 1;
        self.show_blocks(context);
        self.tell_everyone(
            "A sewer is blocked and runs over in the street. The city pays whoever clears it.",
            now_s + TOLD_FOR_S,
        );
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a blocked sewer runs over {away_m:.0} m from a player, at {:.6}, {:.6}",
                block.place.latitude_deg(),
                block.place.longitude_deg()
            ),
        );
    }

    /// Shows checks and tools which main is blocked.
    fn show_blocks(&mut self, context: &mut ServerContext<'_>) {
        let Underground { sewers, watch, .. } = &mut self.underground;
        watch.blocked = sewers.blocks;
        watch.runs_over = sewers.block.map(|block| (block.place, block.down));
        context.world.insert_resource(watch.clone());
    }

    /// Has the blocked main run again.
    fn unblock(&mut self, context: &mut ServerContext<'_>) {
        let Some(block) = self.underground.sewers.block.take() else {
            return;
        };
        self.hydrants.stop_at(block.place);
        self.show_blocks(context);
        for net in self.underground.out.values_mut() {
            if let Some((_, entity)) = net.inside.plug.take() {
                context.world.despawn(entity);
            }
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a blocked sewer has been cleared and runs again",
        );
    }

    /// The use control of somebody who stands by what blocks a main.
    pub(super) fn clear_sewer(
        &mut self,
        peer: PeerId,
        below: Below,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let below_at = player.place;
        let net = self.underground.out.get(&below.net);
        let is_by = below.phase == Phase::Walks
            && net.is_some_and(|net| net.inside.is_by_plug(player.place));
        let sewers = &mut self.underground.sewers;
        let blow = sewers.rules.blow();
        let (true, Some(block)) = (is_by, sewers.block.as_mut()) else {
            return false;
        };
        block.left -= blow;
        let is_clear = block.left < blow * 0.5;
        *sewers.broke.entry(peer).or_default() += 1;
        let until_s = context.clock.simulated_seconds() + TOLD_FOR_S;
        let cents = (sewers.rules.pays_dollars.max(0.0) * 100.0) as i64;
        if !is_clear && let Some(player) = self.players.get_mut(&peer) {
            player.said = Some(("A piece of it comes away.".to_owned(), until_s));
        }
        let here = below_at.to_ecef();
        self.noise.make(NoiseKind::ClogGives, here, 0.0);
        if is_clear {
            self.noise.make(NoiseKind::MainRuns, here, 0.0);
            // Each who went at it has a share by how much they broke away, wherever they are now.
            let mut broke = std::mem::take(&mut sewers.broke);
            broke.retain(|one, _| self.players.contains_key(one));
            let pieces: u32 = broke.values().sum();
            for (one, count) in broke {
                let Some(player) = self.players.get_mut(&one) else {
                    continue;
                };
                let share = cents * i64::from(count) / i64::from(pieces.max(1));
                let money = &mut player.inventory.money_cents;
                *money = money.saturating_add(share);
                let paid = money_text(share);
                let said = format!("It gives, and the water runs. The city pays you {paid}.");
                player.said = Some((said, until_s));
            }
            self.underground.sewers.blocks.1 += 1;
            self.unblock(context);
        }
        true
    }
}
