//! Parts of bridges that come down, and are put back.
//!
//! A part of a bridge from one support to the next gives way when the ground shakes hard
//! enough or something large goes off by it. It is heard first, and everybody is told which
//! part it is, so that their maps lose it as the server's does. In its place there are then
//! the pieces it falls in, each as solid as it looks, which carry whatever is on them down.
//! Drivers keep off the gap, and some days later, with nobody near, the part is back.

mod pieces;

use super::PlayServer;
use super::scenes::{ReportScene, SceneKind};
use super::struck::Oncoming;
use crate::bridge_piece_mesh::PARAPET_M;
use crate::{ServerContext, spawn_replicated};
use ow_built::{BridgePart, RoadKind, bridge_parts};
use ow_destruction::{BridgeRules, Quake, blast_kpa, share_failing};
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Transform, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, BridgesDown, Dents, KeptPart, MAX_PARTS_DOWN, StandIn};
use ow_sound::NoiseKind;
use pieces::{Line, Piece, pieces_of};
use std::collections::BTreeSet;

/// The shares of the shaking's time between which bridges give way.
const GO_BETWEEN: (f64, f64) = (0.25, 0.8);
/// Mixed into the seed of which parts do, and of how each comes to lie.
const SALT: u64 = 0x6272_6964_6765;
/// How often it is looked whether what is down can be shown or put back, in ticks.
const LOOK_EVERY_TICKS: u64 = 30;
/// How far over what is under it a part is looked for, in metres: lower than its own deck.
const LOOKS_UNDER_M: f64 = 2.6;
/// How heavy a deck is, in kilograms per cubic metre.
const WEIGHS_KG_M3: f64 = 2_400.0;
/// How near people run away from one that falls, in metres.
const FRIGHTENS_M: f64 = 70.0;
/// How far over and under the road of a part somebody or something is on it, in metres.
const ON_IT_M: (f64, f64) = (2.5, 1.2);
/// How far beside a piece that has come down whoever was under it lands, in metres, and how
/// fast they are thrown, in metres per second.
const THROWN_CLEAR_M: f64 = 1.2;
const THROWN_AT_M_S: f64 = 4.0;
/// How large who is knocked over is taken to be, in metres.
const PERSON_M: f32 = 0.5;
/// How much health falling with a part costs for each metre, and at most, and the same for a
/// car that one falls on.
const LOSES_A_METRE: f64 = 0.03;
const LOSES_MOST: f64 = 0.4;
const CAR_LOSES: f64 = 0.7;
/// How much farther out than a person such a car ends up, in metres.
const CAR_OUT_M: f64 = 1.5;
/// Whoever asks for a bridge to fall means the street, not the footway that has a bridge of its
/// own beside it: a footway counts as so much farther off, in metres.
const FOOTWAY_LATER_M: f64 = 40.0;
/// How far apart the places are that drivers keep off, in metres, and how far before the edge
/// the first is.
const KEEPS_OFF_EVERY_M: f64 = 3.0;
const BEFORE_EDGE_M: f64 = 1.5;
/// A blast is felt by bridges this far off at most, in metres.
const BLASTS_WITHIN_M: f64 = 60.0;

/// A request for the nearest part of a bridge to come down, put in the server's world as a
/// resource by a tool or a check. It is taken on the next tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreakBridge {
    /// Near where.
    pub at: Geodetic,
    /// How near at most, in metres.
    pub within_m: f64,
}

/// A request for every part that is down to be put back at once, whoever is near, put in the
/// server's world in the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MendBridges;

/// What has become of bridges in a session, kept as a resource of the server's world for checks
/// and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BridgeWatch {
    /// The middle of each part that is down or about to fall, on its road as it was.
    pub down: Vec<Geodetic>,
    /// How many have come to lie.
    pub fallen: u32,
    /// How many have been put back.
    pub mended: u32,
    /// How many vehicles in traffic went down with one.
    pub carried: u32,
    /// How many players went down with one on their own feet.
    pub rode: u32,
    /// The middle of the top of each piece that is there, in Earth-centred metres.
    pub pieces: Vec<DVec3>,
}

/// A piece that is there.
struct Lying {
    piece: Piece,
    entity: Entity,
    body: Option<BodyId>,
}

/// A part that is down, or about to be.
struct Down {
    part: BridgePart,
    line: Line,
    /// The moment of the world's clock it gave way, in seconds.
    since_s: f64,
    /// The second of play from which it falls, until it lies.
    falls_at_s: Option<f64>,
    /// Whether it gave way in this session, and is still to be seen to fall.
    is_new: bool,
    pieces: Vec<Lying>,
    /// Where drivers stop for it.
    stops: Vec<Geodetic>,
    /// The vehicles in traffic that go down with it: their numbers, the piece each is on and
    /// how they stand on it.
    aboard: Vec<(u64, usize, Transform)>,
}

/// The parts of bridges that are down.
#[derive(Default)]
pub(super) struct Bridges {
    pub(super) rules: BridgeRules,
    down: Vec<Down>,
    /// Those that the earthquake will bring down, each with the second of play, soonest last.
    due: Vec<(f64, BridgePart)>,
    /// The place near which a script or a tool has asked for the nearest part to fall.
    asked: Option<BreakBridge>,
    /// Whether drivers and the map are to be told of a change.
    is_changed: bool,
    /// Whether what lies somewhere has come to lie there since drivers were told.
    is_moved: bool,
    /// Who has been told which are down.
    told: BTreeSet<PeerId>,
    watch: BridgeWatch,
}

/// How much farther off than it is a bridge counts for whoever asks for the nearest, in metres.
fn later_m(kind: RoadKind) -> f64 {
    match kind {
        RoadKind::Path => FOOTWAY_LATER_M,
        _ => 0.0,
    }
}

impl Bridges {
    pub(super) fn new(rules: BridgeRules, kept: Vec<KeptPart>) -> Self {
        let down = kept.into_iter().map(|KeptPart { part, since_s }| Down {
            line: Line::of(&part),
            part,
            since_s,
            falls_at_s: None,
            is_new: false,
            pieces: Vec::new(),
            stops: Vec::new(),
            aboard: Vec::new(),
        });
        let down: Vec<Down> = down.collect();
        Self {
            rules,
            is_changed: !down.is_empty(),
            down,
            ..Self::default()
        }
    }

    /// Asks for the part nearest to a place to give way on the next tick, if there is one
    /// within so many metres. Returns false when that has been asked for already.
    pub(super) fn ask(&mut self, at: Geodetic, within_m: f64) -> bool {
        let is_free = self.rules.enabled >= 0.5 && self.asked.is_none();
        if is_free {
            self.asked = Some(BreakBridge { at, within_m });
        }
        is_free
    }

    /// The parts that are down.
    pub(super) fn parts(&self) -> Vec<BridgePart> {
        self.down.iter().map(|down| down.part.clone()).collect()
    }

    /// The same as a save keeps them.
    pub(super) fn kept(&self) -> Vec<KeptPart> {
        let kept = self.down.iter().map(|down| KeptPart {
            part: down.part.clone(),
            since_s: down.since_s,
        });
        kept.take(MAX_PARTS_DOWN).collect()
    }

    /// Where drivers stop: across the road at both edges of each gap, and round what lies on
    /// another road.
    pub(super) fn kept_off(&self) -> impl Iterator<Item = Geodetic> + '_ {
        self.down.iter().flat_map(|down| down.stops.iter().copied())
    }
}

/// What a piece looks like.
fn look_of(part: &BridgePart, piece: &Piece) -> Appearance {
    let is_path = part.kind == RoadKind::Path;
    Appearance::Figure {
        kind: if is_path {
            StandIn::FootbridgePiece
        } else {
            StandIn::BridgePiece
        },
        size: Vec3::new(
            part.half_wide_m * 2.0,
            part.thick_m() as f32,
            piece.long_m as f32,
        ),
        color: [1.0; 4],
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}

/// The solid of a piece, moved by hand, where anything is solid.
fn body_of(
    physics: &mut dyn PhysicsPort,
    part: &BridgePart,
    piece: &Piece,
    at: Transform,
) -> Option<BodyId> {
    if !physics.capabilities().collisions {
        return None;
    }
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Kinematic, at))
        .ok()?;
    let (half_wide, thick) = (part.half_wide_m, part.thick_m() as f32);
    let (high, wide) = PARAPET_M;
    let half_long = piece.long_m as f32 * 0.5;
    let wall = |side: f32| {
        (
            Vec3::new(side * (half_wide - wide * 0.5), high * 0.5, 0.0),
            Vec3::new(wide * 0.5, high * 0.5, half_long),
        )
    };
    let deck = (
        Vec3::new(0.0, -thick * 0.5, 0.0),
        Vec3::new(half_wide, thick * 0.5, half_long),
    );
    for (middle, half_extents_m) in [deck, wall(-1.0), wall(1.0)] {
        let mut collider = ColliderDesc::new(Shape::Cuboid { half_extents_m });
        collider.offset_m = middle;
        let _ = physics.add_collider(body, collider);
    }
    Some(body)
}

impl Down {
    /// The number of the piece that so many metres along the part are on.
    fn piece_at(&self, along_m: f64) -> usize {
        let mut left_m = along_m;
        for (number, lying) in self.pieces.iter().enumerate() {
            left_m -= lying.piece.long_m;
            if left_m <= 0.0 {
                return number;
            }
        }
        self.pieces.len().saturating_sub(1)
    }

    /// How far along it a place is that is on its road as it was. `None` for one that is not.
    fn on_it_m(&self, place: Geodetic) -> Option<f64> {
        let (along_m, right_m, road_m) = self.line.beside(place.to_ecef())?;
        let over_m = place.height_m - road_m;
        let is_on = right_m.abs() <= f64::from(self.part.half_wide_m)
            && (-ON_IT_M.1..ON_IT_M.0).contains(&over_m);
        is_on.then_some(along_m)
    }

    /// Where drivers stop for it, when what is under its road is as high as `under_m` has it.
    fn stops(&self, under_m: impl Fn(Geodetic) -> Option<f64>) -> Vec<Geodetic> {
        let line = &self.line;
        // So far to each side of it, at places that are not too far apart.
        let across = |half_m: f64| {
            let count = (half_m * 2.0 / KEEPS_OFF_EVERY_M).ceil().max(1.0) as u32;
            (0..=count)
                .map(move |number| half_m * (2.0 * f64::from(number) / f64::from(count) - 1.0))
        };
        let beside = |along_m: f64, out_m: f64, aside_m: f64| {
            let (at, height_m) = line.at(along_m);
            let way = line.way_at(along_m);
            let right = DVec3::new(-way.z, 0.0, way.x);
            line.on_map(at + way * out_m + right * aside_m, height_m)
        };
        let half_road_m = f64::from(self.part.road_m) * 0.5;
        let edges = [(0.0, -BEFORE_EDGE_M), (line.long_m(), BEFORE_EDGE_M)];
        let mut stops: Vec<Geodetic> = (edges.into_iter())
            .flat_map(|(along_m, out_m)| {
                across(half_road_m).map(move |aside_m| (along_m, out_m, aside_m))
            })
            .map(|(along_m, out_m, aside_m)| beside(along_m, out_m, aside_m))
            .collect();
        if self.falls_at_s.is_none() {
            let count = (line.long_m() / KEEPS_OFF_EVERY_M).ceil().max(1.0) as u32;
            for number in 0..=count {
                let along_m = line.long_m() * f64::from(number) / f64::from(count);
                let places = across(f64::from(self.part.half_wide_m));
                stops.extend(places.filter_map(|aside_m| {
                    let place = beside(along_m, 0.0, aside_m);
                    let height_m = under_m(place)?;
                    Some(Geodetic { height_m, ..place })
                }));
            }
        }
        stops
    }

    fn clear(&mut self, world: &mut World, physics: &mut dyn PhysicsPort) {
        for lying in self.pieces.drain(..) {
            world.despawn(lying.entity);
            if let Some(body) = lying.body {
                let _ = physics.remove_body(body);
            }
        }
        self.aboard.clear();
    }
}

impl PlayServer {
    /// Notes which parts of the bridges around the earthquake brings down, and when.
    pub(super) fn shake_bridges(&mut self, quake: &Quake, peak_m_s: f64, now_s: f64, count: u32) {
        let rules = self.bridges.rules;
        let spread = self.quakes.rules.spread;
        let share = share_failing(peak_m_s, rules.quake_half_m_s, spread);
        if rules.enabled < 0.5 || share <= 0.0 {
            return;
        }
        let rng = SeededRng::new(self.config.weather_seed ^ SALT).fork(u64::from(count));
        let mut due = Vec::new();
        for tile in self.ground.built_tiles() {
            let rng = rng.fork(u64::from(tile.id.x) << 32 | u64::from(tile.id.y));
            for (number, part) in bridge_parts(tile).into_iter().enumerate() {
                let mut rng = rng.fork(number as u64);
                if rng.chance(share) {
                    let after_s = quake.seconds * rng.range(GO_BETWEEN.0, GO_BETWEEN.1);
                    due.push((now_s + after_s, part));
                }
            }
        }
        due.sort_by(|a, b| b.0.total_cmp(&a.0));
        self.bridges.due = due;
    }

    /// Has the parts of bridges give way that a blast is hard enough for.
    pub(super) fn blast_bridges(
        &mut self,
        middle: DVec3,
        energy_j: f64,
        context: &mut ServerContext<'_>,
    ) {
        let least_kpa = self.bridges.rules.blast_kpa;
        if least_kpa <= 0.0 {
            return;
        }
        let about = Geodetic::from_ecef(middle);
        let is_hit = |part: &BridgePart| {
            let line = Line::of(part);
            let mut places = line.places(KEEPS_OFF_EVERY_M);
            places.any(|(at, height_m)| {
                let away_m = line.on_map(at, height_m).to_ecef().distance(middle);
                blast_kpa(energy_j, away_m) >= least_kpa
            })
        };
        let hit: Vec<BridgePart> = self
            .ground
            .built_tiles_near(about, BLASTS_WITHIN_M)
            .flat_map(bridge_parts)
            .filter(is_hit)
            .collect();
        for part in hit {
            self.break_part(part, context);
        }
    }

    /// Has the part of a bridge nearest to a place give way. Returns whether there is one
    /// within so many metres that can fall.
    pub(super) fn break_bridge(
        &mut self,
        at: Geodetic,
        within_m: f64,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let here = at.to_ecef();
        let mut near: Vec<(f64, BridgePart)> = self
            .ground
            .built_tiles_near(at, within_m)
            .flat_map(bridge_parts)
            .map(|part| (Line::of(&part).middle().to_ecef().distance(here), part))
            .filter(|(away_m, _)| *away_m <= within_m)
            .map(|(away_m, part)| (away_m + later_m(part.kind), part))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter()
            .any(|(_, part)| self.break_part(part, context))
    }

    /// The pieces a part falls in, as the ground under it is. `None` while that is not known.
    fn pieces_of(&self, part: &BridgePart, line: &Line) -> Option<Vec<Piece>> {
        let middle = line.middle();
        // The same each time for the same part.
        let place = (middle.latitude_rad * 1e7).round() as i64 as u64
            ^ ((middle.longitude_rad * 1e7).round() as i64 as u64).rotate_left(32);
        let lot = SeededRng::new(SALT).fork(place).next_f64();
        let under = |at: Geodetic| {
            let near_m = at.height_m - LOOKS_UNDER_M;
            (self.ground).surface_m(at.latitude_rad, at.longitude_rad, near_m)
        };
        pieces_of(part, line, &self.bridges.rules, lot, &under)
    }

    /// Has a part give way, if it can and has not yet.
    fn break_part(&mut self, part: BridgePart, context: &mut ServerContext<'_>) -> bool {
        let is_down = self.bridges.down.iter().any(|it| it.part.is_same(&part));
        if is_down || self.bridges.down.len() >= MAX_PARTS_DOWN {
            return false;
        }
        let line = Line::of(&part);
        if self
            .pieces_of(&part, &line)
            .is_none_or(|all| all.is_empty())
        {
            return false;
        }
        let now_s = context.clock.simulated_seconds();
        let at = line.middle();
        self.noise.make(
            NoiseKind::SpanCracks,
            at.to_ecef(),
            self.weight_of(&part, &line) * 4.0,
        );
        Self::log_occasion("a part of a bridge gives way", at, context);
        self.tell_near(at, "The bridge is giving way!", context);
        self.bridges.down.push(Down {
            part,
            line,
            since_s: self.world_time(now_s).unix_seconds,
            falls_at_s: Some(now_s + self.bridges.rules.gives_way_after_s.max(0.0)),
            is_new: true,
            pieces: Vec::new(),
            stops: Vec::new(),
            aboard: Vec::new(),
        });
        self.bridges.is_changed = true;
        true
    }

    /// How much a part comes down with for each metre it falls, in joules.
    fn weight_of(&self, part: &BridgePart, line: &Line) -> f64 {
        let wide_m = f64::from(part.half_wide_m) * 2.0;
        WEIGHS_KG_M3 * wide_m * part.thick_m() * line.long_m() * self.nature().gravity_m_s2
    }

    /// One tick of bridges that come down and are put back.
    pub(super) fn step_bridges(&mut self, context: &mut ServerContext<'_>) {
        let asked = context.world.remove_resource::<BreakBridge>();
        if let Some(asked) = asked.or(self.bridges.asked.take()) {
            self.break_bridge(asked.at, asked.within_m, context);
        }
        let now_s = context.clock.simulated_seconds();
        while let Some((_, part)) = self.bridges.due.pop_if(|(at_s, _)| *at_s <= now_s) {
            self.break_part(part, context);
        }
        if std::mem::take(&mut self.bridges.is_changed) {
            self.bridges.told.clear();
            self.change_map();
            self.shut_gaps();
        }
        self.tell_of_bridges(context);
        if self.bridges.down.is_empty() {
            if !self.bridges.watch.down.is_empty() {
                self.note_bridges(context);
            }
            return;
        }
        let mut down = std::mem::take(&mut self.bridges.down);
        let has_time = context.clock.tick().0.is_multiple_of(LOOK_EVERY_TICKS);
        for it in &mut down {
            if has_time || it.falls_at_s.is_some() {
                self.show_pieces(it, context);
            }
            if it.falls_at_s.is_some_and(|at_s| at_s <= now_s) && !it.pieces.is_empty() {
                self.falls_on(it, now_s, context);
            }
        }
        let at_once = context.world.remove_resource::<MendBridges>().is_some();
        if has_time || at_once {
            self.put_back(&mut down, now_s, at_once, context);
        }
        self.bridges.down = down;
        if std::mem::take(&mut self.bridges.is_moved) {
            self.shut_gaps();
        }
        self.note_bridges(context);
    }

    fn note_bridges(&mut self, context: &mut ServerContext<'_>) {
        let bridges = &mut self.bridges;
        bridges.watch.down = bridges.down.iter().map(|it| it.line.middle()).collect();
        let pieces = bridges.down.iter().flat_map(|it| &it.pieces);
        let places = pieces.filter_map(|it| context.world.get::<Transform>(it.entity));
        bridges.watch.pieces = places.map(|at| at.translation).collect();
        context.world.insert_resource(bridges.watch.clone());
    }

    /// Has the pieces of a part be there as soon as the ground has lost it, and no longer than
    /// its tile is.
    fn show_pieces(&mut self, it: &mut Down, context: &mut ServerContext<'_>) {
        let is_here = {
            let mut tiles = self.ground.built_tiles();
            tiles.any(|tile| tile.is_without(&it.part))
        };
        if is_here != it.pieces.is_empty() {
            return;
        }
        let physics = context.ports.physics.as_mut();
        if !is_here {
            it.clear(context.world, physics);
            return;
        }
        let Some(pieces) = self.pieces_of(&it.part, &it.line) else {
            return;
        };
        let gravity_m_s2 = self.nature().gravity_m_s2;
        let after_s = if it.is_new { 0.0 } else { f64::MAX.sqrt() };
        for piece in pieces {
            let at = piece.at(&it.line.frame, after_s, gravity_m_s2);
            let look = look_of(&it.part, &piece);
            it.pieces.push(Lying {
                entity: spawn_replicated(context.world, at, look).0,
                body: body_of(physics, &it.part, &piece, at),
                piece,
            });
        }
        self.bridges.is_moved |= !it.is_new;
        if it.is_new {
            for (id, place, entity) in self.traffic.shown_at() {
                let Some(along_m) = it.on_it_m(place) else {
                    continue;
                };
                let number = it.piece_at(along_m);
                let on = it.pieces.get(number);
                let Some(on) = on.and_then(|it| context.world.get::<Transform>(it.entity)) else {
                    continue;
                };
                let Some(at) = context.world.get::<Transform>(entity) else {
                    continue;
                };
                let back = on.rotation.inverse();
                let stands = (at.translation - on.translation).as_vec3();
                let stands = Transform::from_translation((back * stands).as_dvec3())
                    .with_rotation(back * at.rotation);
                it.aboard.push((id, number, stands));
            }
            let aboard: BTreeSet<u64> = it.aboard.iter().map(|(id, ..)| *id).collect();
            self.bridges.watch.carried += aboard.len() as u32;
            self.traffic.strand(&aboard);
        }
    }

    /// Lets the pieces of a part fall on by a tick.
    fn falls_on(&mut self, it: &mut Down, now_s: f64, context: &mut ServerContext<'_>) {
        let Some(began_s) = it.falls_at_s else {
            return;
        };
        let gravity_m_s2 = self.nature().gravity_m_s2;
        let after_s = now_s - began_s;
        let physics = context.ports.physics.as_mut();
        for lying in &it.pieces {
            let at = lying.piece.at(&it.line.frame, after_s, gravity_m_s2);
            if let Some(shown) = context.world.get_mut::<Transform>(lying.entity) {
                *shown = at;
            }
            if let Some(body) = lying.body {
                let _ = physics.set_body_transform(body, at);
            }
        }
        for (id, number, stands) in &it.aboard {
            let Some(lying) = it.pieces.get(*number) else {
                continue;
            };
            let on = lying.piece.at(&it.line.frame, after_s, gravity_m_s2);
            let place = on.translation + (on.rotation * stands.translation.as_vec3()).as_dvec3();
            let at =
                Transform::from_translation(place).with_rotation(on.rotation * stands.rotation);
            self.traffic.put_at(*id, at, context.world, physics);
        }
        let pieces = it.pieces.iter();
        let takes_s = pieces
            .map(|it| it.piece.takes_s(gravity_m_s2))
            .fold(0.0, f64::max);
        if after_s >= takes_s {
            it.falls_at_s = None;
            it.is_new = false;
            self.has_landed(it, context);
        }
    }

    /// What a part does to who and what was on it and under it as it comes to lie.
    fn has_landed(&mut self, it: &Down, context: &mut ServerContext<'_>) {
        let now_s = context.clock.simulated_seconds();
        let falls_m = (it.pieces.iter().map(|it| it.piece.falls_m())).fold(0.0, f64::max);
        let middle = it.line.middle();
        let lies = Geodetic {
            height_m: middle.height_m - falls_m * 0.6,
            ..middle
        };
        let energy_j = self.weight_of(&it.part, &it.line) * falls_m * 0.5;
        self.noise
            .make(NoiseKind::SpanFalls, lies.to_ecef(), energy_j);
        self.bridges.watch.fallen += 1;
        let asked = ReportScene {
            place: lies,
            reaches_m: f64::from(it.part.half_wide_m),
            kind: SceneKind::Bridge,
        };
        self.report_scene(asked, context);
        let loses = (falls_m * LOSES_A_METRE).min(LOSES_MOST);
        let half_m = f64::from(it.part.half_wide_m);
        // Beside it, at the height of the ground there, for what was under it: where it is
        // moved to, and which way that is.
        let clear = |place: Geodetic| {
            let (along_m, right_m, road_m) = it.line.beside(place.to_ecef())?;
            let is_under = right_m.abs() < half_m + PERSON_M_OVER
                && place.height_m < road_m - ON_IT_M.1
                && place.height_m > road_m - falls_m - 4.0;
            is_under.then(|| {
                let way = it.line.way_at(along_m);
                let side = if right_m < 0.0 { -1.0 } else { 1.0 };
                let out = DVec3::new(-way.z, 0.0, way.x) * side;
                let to = it.line.at(along_m).0 + out * (half_m + THROWN_CLEAR_M);
                (
                    it.line.on_map(to, place.height_m),
                    it.line.frame.direction_to_world(out),
                )
            })
        };
        // Whoever stands on a piece as it strikes the ground goes down.
        let tops: Vec<(Transform, f32)> = (it.pieces.iter())
            .filter_map(|lying| {
                let at = context.world.get::<Transform>(lying.entity)?;
                Some((*at, lying.piece.long_m as f32 * 0.5))
            })
            .collect();
        let is_on = |place: Geodetic| {
            tops.iter().any(|(at, half_long)| {
                let local = at.rotation.inverse() * (place.to_ecef() - at.translation).as_vec3();
                local.x.abs() < it.part.half_wide_m
                    && local.z.abs() < *half_long
                    && (-0.5..1.5).contains(&local.y)
            })
        };
        let mut thrown: Vec<(Geodetic, DVec3)> = Vec::new();
        for place in self.town.on_their_feet() {
            if let Some((_, way)) = clear(place) {
                thrown.push((place, way));
            } else if it.on_it_m(place).is_some() || is_on(place) {
                thrown.push((place, LocalFrame::at(place).up));
            }
        }
        let conflict = self.town.conflict;
        let ground = &self.ground;
        for (who, player) in (0_u64..).zip(self.players.values_mut()) {
            if !player.is_in_the_open() || player.air.is_some() {
                continue;
            }
            if is_on(player.place) {
                self.bridges.watch.rode += 1;
                player.character.health = (player.character.health - loses).max(0.0);
                if player.composure.fall(&conflict) {
                    player.fall = Some(super::town::stumble(
                        &LocalFrame::at(player.place),
                        player.character.facing_rad,
                        who,
                    ));
                }
            } else if let Some((to, way)) = clear(player.place) {
                let height_m = ground.surface_m(to.latitude_rad, to.longitude_rad, to.height_m);
                if let Some(height_m) = height_m {
                    player.place = Geodetic { height_m, ..to };
                }
                thrown.push((player.place, way));
            }
        }
        for (place, way) in thrown {
            self.blasts.push(Oncoming {
                by: None,
                name: "a falling bridge",
                in_traffic: false,
                middle: place.to_ecef(),
                rotation: LocalFrame::at(place).orientation().as_quat(),
                velocity: (way * THROWN_AT_M_S).as_vec3(),
                half_m: (PERSON_M, PERSON_M),
            });
        }
        let physics = context.ports.physics.as_mut();
        for unit in self.cars.iter_mut().filter(|unit| !unit.gone) {
            let Some((to, _)) = clear(unit.place) else {
                continue;
            };
            let height_m = ground.surface_m(to.latitude_rad, to.longitude_rad, to.height_m);
            if let (Some(height_m), Ok(state)) = (height_m, physics.body_state(unit.body)) {
                let at = Geodetic {
                    height_m: height_m.max(unit.place.height_m),
                    ..to
                };
                let out = (to.to_ecef() - it.line.middle().to_ecef()).normalize_or(DVec3::ZERO);
                let at = at.to_ecef() + out * CAR_OUT_M;
                let _ = physics.set_body_transform(
                    unit.body,
                    Transform {
                        translation: at,
                        ..state.transform
                    },
                );
            }
            unit.health = (unit.health - CAR_LOSES).max(0.0);
            unit.mending = false;
            super::damage::struck(&mut unit.blows, -Vec3::Z, CAR_LOSES);
        }
        let under: Vec<u64> = (self.traffic.shown_at())
            .filter(|(id, place, _)| {
                clear(*place).is_some() && it.aboard.iter().all(|(other, ..)| other != id)
            })
            .map(|(id, ..)| id)
            .collect();
        let crushed = self.traffic.crush(&under, context.world, physics);
        let ran = self.town.frighten(lies, FRIGHTENS_M);
        self.tell_near(middle, "The bridge has come down!", context);
        self.bridges.is_moved = true;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a part of a bridge {:.0} m long fell {falls_m:.1} m in {} at {now_s:.1} s with \
                 {} vehicles on it, {crushed} were under it, and {ran} people ran",
                it.line.long_m(),
                match it.pieces.len() {
                    1 => "one piece".to_owned(),
                    count => format!("{count} pieces"),
                },
                it.aboard.len(),
            ),
        );
    }

    /// Has what has been down for long enough be put back where nobody is near.
    /// Everything is where that is asked for.
    fn put_back(
        &mut self,
        down: &mut Vec<Down>,
        now_s: f64,
        at_once: bool,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.bridges.rules;
        let lasts_s = rules.lasts_s().unwrap_or(f64::INFINITY);
        let world_s = self.world_time(now_s).unix_seconds;
        let watchers = self.watchers();
        let before = down.len();
        down.retain_mut(|it| {
            let middle = it.line.middle().to_ecef();
            let is_over = it.falls_at_s.is_none()
                && (at_once
                    || world_s - it.since_s >= lasts_s
                        && (watchers.iter()).all(|at| at.distance(middle) > rules.mended_beyond_m));
            if is_over {
                let aboard: Vec<u64> = it.aboard.iter().map(|(id, ..)| *id).collect();
                let physics = context.ports.physics.as_mut();
                self.traffic.crush(&aboard, context.world, physics);
                it.clear(context.world, physics);
                Self::log_occasion("a bridge has been mended", it.line.middle(), context);
            }
            !is_over
        });
        if down.len() < before {
            self.bridges.watch.mended += (before - down.len()) as u32;
            self.bridges.is_changed = true;
        }
    }

    /// Has nobody drive where a part of a bridge is missing or lies.
    fn shut_gaps(&mut self) {
        let mut gaps: Vec<(Geodetic, f64)> = Vec::new();
        let ground = &self.ground;
        let under_m = |at: Geodetic| {
            let near_m = at.height_m - LOOKS_UNDER_M;
            ground.surface_m(at.latitude_rad, at.longitude_rad, near_m)
        };
        for it in &mut self.bridges.down {
            it.stops = it.stops(under_m);
            let half_m = f64::from(it.part.half_wide_m);
            for (at, height_m) in it.line.places(half_m.max(1.0)) {
                let place = it.line.on_map(at, height_m);
                gaps.push((place, 1.0));
                gaps.extend(
                    under_m(place).map(|height_m| (Geodetic { height_m, ..place }, half_m)),
                );
            }
        }
        self.traffic.keep_off(gaps);
    }

    /// Tells every player which parts are down who has not been told.
    fn tell_of_bridges(&mut self, context: &mut ServerContext<'_>) {
        let here = &self.players;
        let bridges = &mut self.bridges;
        bridges.told.retain(|peer| here.contains_key(peer));
        // A recording that is played back has nobody to tell.
        if self.playback.is_some() || here.len() == bridges.told.len() {
            return;
        }
        let new = here.keys().filter(|peer| !bridges.told.contains(peer));
        let new: Vec<PeerId> = new.copied().collect();
        let down = bridges.parts();
        let told = BridgesDown { down }.encode();
        for peer in new {
            let ports = &mut *context.ports;
            match ports
                .net
                .send(peer, Delivery::ReliableOrdered, told.clone())
            {
                Ok(()) => {
                    self.bridges.told.insert(peer);
                }
                Err(error) => ports.telemetry.log(
                    Severity::Warning,
                    "play",
                    &format!(
                        "which bridges are down not sent to peer {}: {error}",
                        peer.0
                    ),
                ),
            }
        }
    }
}

/// How far beside a piece somebody is still hit by it, in metres.
const PERSON_M_OVER: f64 = 0.4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_street_falls_before_the_footway_beside_it() {
        let (street, footway) = (RoadKind::Major, RoadKind::Path);
        assert!(39.5 + later_m(street) < 39.0 + later_m(footway));
        // One that is alone near the player still does.
        assert!(5.0 + later_m(footway) < 200.0 + later_m(street));
    }
}
