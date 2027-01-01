//! Rows of rings on the beach, to be swung along by hand: anybody may take hold of one and
//! go on from ring to ring, and by day people of the town do.

use super::offered::Sight;
use super::town::market::solid_of;
use super::{PlayServer, Player};
use crate::ring_mesh::{BEAM_UP_M, HAND_RING_M, HAND_UP_M, RING_FRAME_M, ring_frame_solids};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{RING_HANGS_M, RINGS, RINGS_APART_M, RingSwing, RingSwinger, RingsRules};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// How near a player a row is set up, and beyond which it is taken away, in metres.
const SET_UP_WITHIN_M: f64 = 220.0;
const TAKEN_BEYOND_M: f64 = 260.0;
/// How near a player has to be for those who swing to stay on after hours, in metres.
const STAY_WITHIN_M: f64 = 60.0;
/// How near the place under a ring one has to be to take hold of it, in metres.
const REACH_M: f64 = 1.1;
/// How far to the left of the right hand the middle of the body is, in metres.
const HAND_ASIDE_M: f64 = 0.18;
/// How far somebody lies under the hand for the row's own height, in metres: a ring's lowest
/// point is under the hand.
const RING_UNDER_M: f64 = 0.09;
/// Rain above this has nobody swing there, in millimetres an hour.
const RAINED_OFF_MM_H: f64 = 0.3;
/// Somebody of the town who has not come further for so long gets down, in seconds.
const STUCK_S: f64 = 25.0;
/// How long a player reads that they did it, in seconds.
const TOLD_S: f64 = 6.0;
/// Mixed into the session's number for who swings and when.
const RINGS_SALT: u64 = 0x0072_696e_6773;
/// The colours those who swing wear.
const COATS: [[f32; 4]; 4] = [
    [0.7, 0.2, 0.12, 1.0],
    [0.12, 0.3, 0.5, 1.0],
    [0.6, 0.55, 0.1, 1.0],
    [0.1, 0.1, 0.12, 1.0],
];

/// Where a row of rings stands in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedRings {
    /// The place under the middle of the row. Its height does not count.
    pub at: Geodetic,
    /// The compass direction the row runs, in radians.
    pub along_rad: f64,
}

/// How a player hangs from a row of rings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct OnRings {
    row: usize,
    swinger: RingSwinger,
    /// Which way they face: 1 up the row and -1 down it.
    faces: f64,
    /// Where their body is and how it leans.
    pub(super) hangs: Transform,
}

/// Somebody of the town who swings along a row.
struct Visitor {
    entity: Entity,
    color: [f32; 4],
    on: Option<RingSwinger>,
    /// The ring they stand under or came from last, and which way they go next: 1 up the row
    /// and -1 down it.
    ring: usize,
    way: f64,
    /// How long they still rest, or how long they have held a ring, in seconds.
    waits_s: f64,
}

/// A row that is set up.
struct Row {
    foot: Geodetic,
    along_rad: f64,
    frame: Entity,
    rings: [(Entity, RingSwing); RINGS],
    solid: Option<BodyId>,
    visitor: Option<Visitor>,
    /// The number of the day somebody was last looked for.
    day: i64,
}

/// The rows of rings near players, by their places in the configuration.
pub(super) struct Rows {
    pub(super) rules: RingsRules,
    out: BTreeMap<usize, Row>,
    watch: RingsWatch,
}

/// What goes on at the rows of rings, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RingsWatch {
    /// The rows that are set up: the place under the first ring of each, and how far off
    /// straight down each of its rings is, in radians.
    pub rows: Vec<(Geodetic, [f64; RINGS])>,
    /// How many times somebody of the town took another ring in this session.
    pub taken_by_town: u32,
    /// How many times a player swung along a whole row without touching the ground.
    pub whole_rows: u32,
}

impl Rows {
    pub(super) fn new(rules: RingsRules) -> Self {
        Self {
            rules,
            out: BTreeMap::new(),
            watch: RingsWatch::default(),
        }
    }
}

impl Row {
    /// The place under a ring, on the level of the row's foot.
    fn under(&self, ring: usize) -> Geodetic {
        let along_m = (ring as f64 - (RINGS - 1) as f64 * 0.5) * RINGS_APART_M;
        let way = ow_character::heading_vector(self.along_rad);
        let at = Geodetic::from_ecef(LocalFrame::at(self.foot).to_world(way * along_m));
        Geodetic::new(at.latitude_rad, at.longitude_rad, self.foot.height_m)
    }

    /// How something hangs `under_m` metres under the beam on the chain of a ring that is so
    /// many radians off straight down. It faces up the row for a `faces` of 1 and down it for
    /// -1, and is `aside_m` metres to its left.
    fn hangs(
        &self,
        ring: usize,
        angle_rad: f64,
        under_m: f64,
        (faces, aside_m): (f64, f64),
    ) -> Transform {
        let frame = LocalFrame::at(self.under(ring));
        let heading_rad = self.along_rad + if faces < 0.0 { PI } else { 0.0 };
        let leans = DQuat::from_rotation_y(-heading_rad)
            * DQuat::from_rotation_x(angle_rad * faces.signum());
        let low = leans * DVec3::new(-aside_m, -under_m, 0.0) + DVec3::Y * BEAM_UP_M;
        Transform::from_translation(frame.to_world(low))
            .with_rotation((frame.orientation() * leans).as_quat())
    }

    /// Where the body of somebody who swings is and how it leans.
    fn body(&self, swinger: &RingSwinger, faces: f64) -> Transform {
        let under_m = RING_HANGS_M + HAND_UP_M;
        let turned = (faces, HAND_ASIDE_M);
        self.hangs(swinger.ring, swinger.swing.angle_rad, under_m, turned)
    }

    fn vanish(self, world: &mut World, physics: &mut dyn PhysicsPort) {
        world.despawn(self.frame);
        for (ring, _) in self.rings {
            world.despawn(ring);
        }
        if let Some(visitor) = self.visitor {
            world.despawn(visitor.entity);
        }
        if let Some(body) = self.solid {
            let _ = physics.remove_body(body);
        }
    }
}

impl PlayServer {
    /// The ring a player could take hold of: which row and which of its rings.
    fn ring_near(&self, player: &Player) -> Option<(usize, usize)> {
        if !Self::has_hands_free(player) || player.character.mode != Mode::OnFoot {
            return None;
        }
        let here = player.place.to_ecef();
        let half_m = RINGS as f64 * RINGS_APART_M * 0.5 + REACH_M;
        let mut nearest: Option<(f64, (usize, usize))> = None;
        for (index, row) in &self.rings.out {
            if row.foot.to_ecef().distance(here) > half_m {
                continue;
            }
            for ring in 0..RINGS {
                let away_m = row.under(ring).to_ecef().distance(here);
                if away_m < REACH_M
                    && nearest.is_none_or(|(least, _)| away_m < least)
                    && !self.is_held(*index, ring, None)
                {
                    nearest = Some((away_m, (*index, ring)));
                }
            }
        }
        nearest.map(|(_, ring)| ring)
    }

    /// The ring a player could take hold of.
    pub(super) fn ring_sight(&self, player: &Player) -> Option<Sight> {
        let (index, ring) = self.ring_near(player)?;
        let (entity, _) = self.rings.out.get(&index)?.rings.get(ring)?;
        Some(Sight::Entity(*entity))
    }

    /// Whether somebody but `but` holds a ring.
    fn is_held(&self, row: usize, ring: usize, but: Option<PeerId>) -> bool {
        let by_town = self
            .rings
            .out
            .get(&row)
            .and_then(|row| row.visitor.as_ref())
            .and_then(|visitor| visitor.on)
            .is_some_and(|on| on.ring == ring);
        by_town
            || self.players.iter().any(|(peer, player)| {
                Some(*peer) != but
                    && player
                        .on_rings
                        .is_some_and(|on| (on.row, on.swinger.ring) == (row, ring))
            })
    }

    /// What the use control would do at a row of rings.
    pub(super) fn rings_prompt(&self, player: &Player) -> Option<String> {
        if player.on_rings.is_some() {
            return Some(
                "Keep going forward to swing to the next ring. Press E to let go".to_owned(),
            );
        }
        self.ring_near(player)
            .map(|_| "Press E to take hold of the ring".to_owned())
    }

    /// The use control at a row of rings. Returns whether the press was used up.
    pub(super) fn use_rings(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.on_rings.is_some() {
            self.lets_go(peer);
            return true;
        }
        let Some((index, ring)) = self.ring_near(player) else {
            return false;
        };
        let Some(row) = self.rings.out.get(&index) else {
            return false;
        };
        let faces = if (player.character.facing_rad - row.along_rad).cos() < 0.0 {
            -1.0
        } else {
            1.0
        };
        let swinger = RingSwinger::on(ring);
        let hangs = row.body(&swinger, faces);
        if let Some(player) = self.players.get_mut(&peer) {
            player.on_rings = Some(OnRings {
                row: index,
                swinger,
                faces,
                hangs,
            });
            player.fighter.bout.call_off();
        }
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player took hold of a ring");
        true
    }

    /// Has a player let go of the ring they hold: they fly on as they swung.
    fn lets_go(&mut self, peer: PeerId) {
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let Some(on) = player.on_rings.take() else {
            return;
        };
        let Some(row) = self.rings.out.get(&on.row) else {
            return;
        };
        let (along_m_s, up_m_s) = on.swinger.speed_m_s();
        player.character.velocity =
            ow_character::heading_vector(row.along_rad) * along_m_s + DVec3::Y * up_m_s;
        player.character.mode = Mode::Falling;
    }

    /// One tick of the rows of rings.
    pub(super) fn step_rings(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.config.rings.is_empty() || self.rings.rules.enabled < 0.5 {
            return;
        }
        self.set_rings_up(context);
        let on: Vec<PeerId> = self
            .players
            .iter()
            .filter(|(_, player)| player.on_rings.is_some())
            .map(|(peer, _)| *peer)
            .collect();
        for peer in on {
            self.step_on_rings(peer, inputs, dt, context);
        }
        let used: Vec<usize> = self
            .players
            .values()
            .filter_map(|player| player.on_rings)
            .map(|on| on.row)
            .collect();
        let rows: Vec<usize> = self.rings.out.keys().copied().collect();
        for index in rows {
            self.step_visitor(index, used.contains(&index), dt, context);
            self.step_loose_rings(index, dt, context);
        }
        self.rings.watch.rows = self
            .rings
            .out
            .values()
            .map(|row| (row.under(0), row.rings.map(|(_, swing)| swing.angle_rad)))
            .collect();
        context.world.insert_resource(self.rings.watch.clone());
    }

    /// One tick of a player who hangs from a ring.
    fn step_on_rings(
        &mut self,
        peer: PeerId,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        /// A stick pushed less than this is no push.
        const PUSHES_FROM: f32 = 0.2;
        let input = inputs.of(peer).copied().unwrap_or_default();
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let Some(mut on) = player.on_rings else {
            return;
        };
        let falls = player.composure.is_down() || !player.character.is_alive();
        if falls || input.jump || !self.rings.out.contains_key(&on.row) {
            self.lets_go(peer);
            return;
        }
        let Some(row) = self.rings.out.get(&on.row) else {
            return;
        };
        // Forward is the way of the row that is nearer to where they look.
        let looks = (f64::from(input.heading_rad) - row.along_rad)
            .cos()
            .signum();
        let push = if input.forward.abs() > PUSHES_FROM {
            on.faces = looks;
            f64::from(input.forward) * looks
        } else {
            0.0
        };
        let free = |ring| !self.is_held(on.row, ring, Some(peer));
        let left = on.swinger.step(push, free, &self.rings.rules, dt);
        on.hangs = row.body(&on.swinger, on.faces);
        let heading_rad = row.along_rad + if on.faces < 0.0 { PI } else { 0.0 };
        let is_whole = left.is_some()
            && on.swinger.taken as usize == RINGS - 1
            && [0, RINGS - 1].contains(&on.swinger.ring);
        if let Some((ring, swing)) = left
            && let Some(row) = self.rings.out.get_mut(&on.row)
        {
            row.rings[ring].1 = swing;
        }
        let (along_m_s, up_m_s) = on.swinger.speed_m_s();
        let until_s = context.clock.simulated_seconds() + TOLD_S;
        if let Some(player) = self.players.get_mut(&peer) {
            player.on_rings = Some(on);
            player.place = Geodetic::from_ecef(on.hangs.translation);
            player.character.facing_rad = heading_rad;
            player.character.velocity = DVec3::ZERO;
            player.speed_m_s = along_m_s.hypot(up_m_s) as f32;
            player.climb_m_s = 0.0;
            player.above_m = 0.0;
            if is_whole {
                player.said = Some((format!("All {RINGS} rings in one go!"), until_s));
            }
        }
        if is_whole {
            self.rings.watch.whole_rows += 1;
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                "a player swung along a whole row of rings",
            );
        }
    }

    /// One tick of whoever of the town swings along a row. While a player is on it they wait
    /// on the ground.
    fn step_visitor(
        &mut self,
        index: usize,
        is_used: bool,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let rules = self.rings.rules;
        let held: Vec<usize> = (0..RINGS)
            .filter(|ring| is_used && self.is_held(index, *ring, None))
            .collect();
        let person_m = self.person_size();
        let tick = context.clock.tick().0;
        let seed = self.config.weather_seed ^ RINGS_SALT;
        let Some(row) = self.rings.out.get_mut(&index) else {
            return;
        };
        let Some(mut visitor) = row.visitor.take() else {
            return;
        };
        if let Some(mut on) = visitor.on {
            visitor.waits_s += dt;
            let free = |ring: usize| !held.contains(&ring);
            if let Some((ring, swing)) = on.step(visitor.way, free, &rules, dt) {
                row.rings[ring].1 = swing;
                visitor.waits_s = 0.0;
                self.rings.watch.taken_by_town += 1;
            }
            visitor.ring = on.ring;
            let last = if visitor.way > 0.0 { RINGS - 1 } else { 0 };
            // At the end they get down when they hang nearly straight.
            let ends = on.ring == last && on.swing.angle_rad * visitor.way > 0.0;
            if ends || visitor.waits_s > STUCK_S {
                if ends {
                    visitor.way = -visitor.way;
                }
                let mut rng = SeededRng::new(seed).fork(index as u64).fork(tick);
                let more_s = (rules.rests_most_s - rules.rests_least_s).max(0.0);
                visitor.waits_s = rules.rests_least_s + more_s * rng.next_f64();
                visitor.on = None;
                row.rings[on.ring].1 = on.swing;
                let look = figure(StandIn::Person, person_m, visitor.color);
                let _ = context.world.insert(visitor.entity, look);
                let facing_rad = row.along_rad + if visitor.way < 0.0 { PI } else { 0.0 };
                let stands = Self::person_transform(row.under(on.ring), facing_rad);
                let _ = context.world.insert(visitor.entity, stands);
            } else {
                visitor.on = Some(on);
                let _ = context
                    .world
                    .insert(visitor.entity, row.body(&on, visitor.way));
            }
        } else {
            visitor.waits_s -= dt;
            if visitor.waits_s <= 0.0 && !is_used {
                visitor.waits_s = 0.0;
                visitor.on = Some(RingSwinger::on(visitor.ring));
                let look = figure(StandIn::OnRings, person_m, visitor.color);
                let _ = context.world.insert(visitor.entity, look);
            }
        }
        row.visitor = Some(visitor);
    }

    /// Moves the rings of a row: those that are held go with the hand, and the others swing
    /// until they hang still.
    fn step_loose_rings(&mut self, index: usize, dt: f64, context: &mut ServerContext<'_>) {
        let mut held: BTreeMap<usize, RingSwing> = self
            .players
            .values()
            .filter_map(|player| player.on_rings)
            .filter(|on| on.row == index)
            .map(|on| (on.swinger.ring, on.swinger.swing))
            .collect();
        let Some(row) = self.rings.out.get_mut(&index) else {
            return;
        };
        if let Some(on) = row.visitor.as_ref().and_then(|visitor| visitor.on) {
            held.insert(on.ring, on.swing);
        }
        for ring in 0..RINGS {
            let (entity, before) = row.rings[ring];
            let mut now = before;
            match held.get(&ring) {
                Some(swing) => now = *swing,
                None => now.step_loose(dt),
            }
            if now == before {
                continue;
            }
            row.rings[ring].1 = now;
            let hangs = row.hangs(ring, now.angle_rad, RING_HANGS_M + RING_UNDER_M, (1.0, 0.0));
            let _ = context.world.insert(entity, hangs);
        }
    }

    /// Sets up the rows near players, has people come to them and go home, and takes the
    /// others away.
    fn set_rings_up(&mut self, context: &mut ServerContext<'_>) {
        /// How often it is looked, in ticks.
        const LOOKS_EVERY_TICKS: u64 = 30;
        if !context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        let local_hours = self.local_hours(context.clock.simulated_seconds());
        let day = (local_hours / 24.0).floor() as i64;
        let rules = self.rings.rules;
        let is_open = (rules.from_hour..rules.until_hour).contains(&local_hours.rem_euclid(24.0))
            && self.weather.rain_mm_h < RAINED_OFF_MM_H;
        let watchers = self.watchers();
        let away_m = |at: Geodetic| {
            let at = at.to_ecef();
            watchers
                .iter()
                .map(|watcher| watcher.distance(at))
                .fold(f64::MAX, f64::min)
        };
        let physics = context.ports.physics.as_mut();
        let far: Vec<usize> = self
            .rings
            .out
            .iter()
            .filter(|(_, row)| away_m(row.foot) > TAKEN_BEYOND_M)
            .map(|(index, _)| *index)
            .collect();
        for index in far {
            if let Some(row) = self.rings.out.remove(&index) {
                row.vanish(context.world, physics);
            }
        }
        for (index, placed) in self.config.rings.iter().enumerate() {
            let at = placed.at;
            if self.rings.out.contains_key(&index)
                || away_m(at) > SET_UP_WITHIN_M
                || Self::is_ceded(&self.ceded, at.to_ecef())
                || !self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
            {
                continue;
            }
            let under = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, 0.0);
            let Some(height_m) = under else {
                continue;
            };
            let foot = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
            let stands = Self::person_transform(foot, placed.along_rad);
            let look = figure(StandIn::RingFrame, RING_FRAME_M, [1.0; 4]);
            let frame = spawn_replicated(context.world, stands, look).0;
            let mut row = Row {
                foot,
                along_rad: placed.along_rad,
                frame,
                rings: [(frame, RingSwing::default()); RINGS],
                solid: solid_of(physics, foot, placed.along_rad, &ring_frame_solids()),
                visitor: None,
                day: day - 1,
            };
            for ring in 0..RINGS {
                let hangs = row.hangs(ring, 0.0, RING_HANGS_M + RING_UNDER_M, (1.0, 0.0));
                let look = figure(StandIn::HandRing, HAND_RING_M, [1.0; 4]);
                row.rings[ring].0 = spawn_replicated(context.world, hangs, look).0;
            }
            self.rings.out.insert(index, row);
        }
        let person_m = self.person_size();
        let seed = self.config.weather_seed ^ RINGS_SALT;
        for (index, row) in &mut self.rings.out {
            let rests = row.visitor.as_ref().is_some_and(|one| one.on.is_none());
            if !is_open
                && rests
                && away_m(row.foot) > STAY_WITHIN_M
                && let Some(visitor) = row.visitor.take()
            {
                context.world.despawn(visitor.entity);
            }
            if !is_open || row.day == day || row.visitor.is_some() {
                continue;
            }
            row.day = day;
            let mut rng = SeededRng::new(seed).fork(*index as u64).fork(day as u64);
            if !rng.chance(rules.used_share) {
                continue;
            }
            let color = COATS[rng.index(COATS.len())];
            let stands = Self::person_transform(row.under(0), row.along_rad);
            let look = figure(StandIn::Person, person_m, color);
            row.visitor = Some(Visitor {
                entity: spawn_replicated(context.world, stands, look).0,
                color,
                on: None,
                ring: 0,
                way: 1.0,
                waits_s: rules.rests_least_s,
            });
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "somebody has come to swing along the rings at {:.6}, {:.6}",
                    row.foot.latitude_deg(),
                    row.foot.longitude_deg()
                ),
            );
        }
    }
}

fn figure(kind: StandIn, size: Vec3, color: [f32; 4]) -> Appearance {
    Appearance::Figure {
        kind,
        size,
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}
