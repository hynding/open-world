//! Diving boards at swimming pools: whoever climbs onto one walks out along it, is thrown higher
//! each time they push off with it, leaves it at its tip, turns over in the air and goes into the
//! water cleanly or flat.
//!
//! Which pools have one follows from where they are, so that every server sets up the same. A
//! board is a thing of the world near players; who is on it is at play, as on a swing.

use super::offered::{BOARD_M, Sight};
use super::open_ground::level;
use super::playground::{AtPlay, On};
use super::{PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_bodies::Region;
use ow_character::Mode;
use ow_entity::Entity;
use ow_games::{BOARD_LONG_M, BOARD_ROLLER_M, BoardRider, Dive, DivingRules, EmptyBoard, Entry};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use ow_terrain::DivingSpot;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::FRAC_PI_2;

/// How near a player a board is set up, and beyond which it is taken away, in metres.
const SET_UP_WITHIN_M: f64 = 120.0;
const TAKEN_BEYOND_M: f64 = 150.0;
/// How often what is near players is looked at, in ticks.
const LOOKS_EVERY_TICKS: u64 = 30;
/// How high the top of a board is over the ground it stands on, and how high the ground there
/// may be over the rim of the pool and how low under it, in metres.
const TOP_M: f64 = 0.6;
const OVER_RIM_M: f64 = 0.35;
const UNDER_RIM_M: f64 = 0.3;
/// How far behind the roller the middle of the stand is, in metres.
const STAND_BEHIND_M: f64 = 0.8;
/// How far back from there nothing may stand, and how far to each side, in metres.
const ROOM_BEHIND_M: f64 = 1.2;
const ROOM_ASIDE_M: f64 = 1.3;
/// How near the back end of a board one has to be to climb onto it, in metres.
const REACH_M: f64 = 1.3;
/// Where somebody stands who has just climbed onto it, along it, in metres.
const BEGINS_AT_M: f64 = 0.3;
/// How high the middle of somebody is over their feet, and how near the water it is when they
/// are in it, in metres.
const MIDDLE_M: f64 = 0.95;
const IN_WATER_M: f64 = 0.55;
/// How much of their speed somebody still has under the water who comes in clean.
const GOES_ON: f64 = 0.6;
/// A stick pushed less than this is no push.
const PUSHES_FROM: f32 = 0.2;
/// Whoever is farther than this from where they were put has been taken elsewhere, in metres.
const TAKEN_AWAY_M: f64 = 3.0;
/// The longest anybody is in the air, in seconds.
const LONGEST_S: f64 = 6.0;
/// The pull of the Earth, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;
/// How much a diver weighs, in kilograms, and how fast a board has to throw them up to be heard,
/// in metres per second.
const WEIGHS_KG: f64 = 72.0;
const SPRINGS_FROM_M_S: f64 = 0.8;
/// How long it is told how a dive was, in seconds.
const TOLD_FOR_S: f64 = 5.0;
/// Mixed into a place for whether its pool has a board.
const BOARD_SALT: u64 = 0x6469_7669_6e67;
/// The colours of boards.
const COLORS: [[f32; 4]; 3] = [
    [0.72, 0.74, 0.74, 1.0],
    [0.3, 0.5, 0.62, 1.0],
    [0.68, 0.64, 0.5, 1.0],
];

/// One board: the tile of ground its pool begins in and the number of the pool there.
pub(super) type BoardKey = (TileId, usize);

/// Where somebody is who dives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Diver {
    /// On the board.
    On(BoardRider),
    /// In the air.
    Flies(Flight),
}

/// Somebody in the air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Flight {
    /// Where the middle of their body is, in Earth-centred metres.
    middle: DVec3,
    /// How fast they go out over the water and up, in metres per second.
    out_m_s: f64,
    up_m_s: f64,
    dive: Dive,
    is_tucked: bool,
    for_s: f64,
}

/// Where a board stands.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Laid {
    /// The place under its roller, at the height of the ground it stands on.
    foot: Geodetic,
    /// The way it points, in radians clockwise from north.
    heading_rad: f64,
}

/// A board that is set up.
struct Board {
    laid: Laid,
    plank: Entity,
    stand: Entity,
    body: Option<BodyId>,
    empty: EmptyBoard,
}

/// What goes on at the diving boards near players, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DivingWatch {
    /// The boards that are set up: the place under the roller of each, the compass direction it
    /// points in, and how far down its front is bent, both in radians.
    pub boards: Vec<(Geodetic, f64, f64)>,
    /// How many players are on one or in the air.
    pub divers: usize,
    /// How many times a player came into the water from one in this session.
    pub dives: u32,
    /// How many of them came down flat.
    pub flat: u32,
    /// The most points one was given, 0 to 10.
    pub best_points: f64,
    /// The highest a player's feet were over a board at rest, in metres.
    pub highest_m: f64,
}

/// The diving boards.
pub(super) struct Diving {
    pub(super) rules: DivingRules,
    settled: BTreeSet<TileId>,
    /// The pools that have one, with the edges it may stand at.
    all: Vec<(BoardKey, Vec<DivingSpot>)>,
    /// Those at which there turned out to be no room.
    without: BTreeSet<BoardKey>,
    out: BTreeMap<BoardKey, Board>,
    watch: DivingWatch,
}

impl Diving {
    pub(super) fn new(rules: DivingRules) -> Self {
        Self {
            rules,
            settled: BTreeSet::new(),
            all: Vec::new(),
            without: BTreeSet::new(),
            out: BTreeMap::new(),
            watch: DivingWatch::default(),
        }
    }

    pub(super) fn rule_set(&self) -> ow_rules::RuleSet {
        self.rules.rule_set()
    }
}

impl Laid {
    /// A place so far along the board from its back end and so high over its stand, in metres.
    fn at(&self, along_m: f64, up_m: f64) -> DVec3 {
        let way = ow_character::heading_vector(self.heading_rad) * (along_m - BOARD_ROLLER_M)
            + DVec3::Y * up_m;
        LocalFrame::at(self.foot).to_world(way)
    }

    /// Something there that leans forward by so many radians.
    fn placed(&self, at: DVec3, forward_rad: f64) -> Transform {
        let turned = LocalFrame::at(self.foot).orientation()
            * DQuat::from_rotation_y(-self.heading_rad)
            * DQuat::from_rotation_x(-forward_rad);
        Transform::from_translation(at).with_rotation(turned.as_quat())
    }

    /// Its front half, bent down by so many radians.
    fn plank(&self, bend_rad: f64) -> Transform {
        let size_m = Prop::DivingPlank.size_m();
        let (half_m, thick_m) = (f64::from(size_m.z) * 0.5, f64::from(size_m.y));
        let (sin, cos) = bend_rad.sin_cos();
        let at = self.at(
            BOARD_ROLLER_M + half_m * cos,
            TOP_M - thick_m * 0.5 - half_m * sin,
        );
        self.placed(at, bend_rad)
    }

    fn stand(&self) -> Transform {
        let middle_m = f64::from(Prop::DivingStand.size_m().y) * 0.5;
        self.placed(self.at(BOARD_ROLLER_M - STAND_BEHIND_M, middle_m), 0.0)
    }

    /// Somebody on it, by their feet.
    fn on_it(&self, rider: &BoardRider) -> Transform {
        self.placed(self.at(rider.along_m, TOP_M + rider.up_m), 0.0)
    }

    /// Somebody in the air, who turns about their middle.
    fn in_air(&self, flight: &Flight) -> Transform {
        let turned = self.placed(flight.middle, flight.dive.turned_rad);
        let feet = turned.rotation.as_dquat() * DVec3::new(0.0, -MIDDLE_M, 0.0);
        Transform {
            translation: flight.middle + feet,
            ..turned
        }
    }

    fn solid(&self, physics: &mut dyn PhysicsPort) -> Option<BodyId> {
        let mut at = self.stand();
        let up = LocalFrame::at(self.foot).up;
        at.translation = self.at(BOARD_ROLLER_M - STAND_BEHIND_M, 0.0) + up * (TOP_M * 0.5);
        let body = physics
            .create_body(BodyDesc::new(BodyKind::Static, at))
            .ok()?;
        let half_extents_m = Vec3::new(0.28, TOP_M as f32 * 0.5, 0.8);
        let shape = Shape::Cuboid { half_extents_m };
        if physics.add_collider(body, ColliderDesc::new(shape)).is_ok() {
            Some(body)
        } else {
            let _ = physics.remove_body(body);
            None
        }
    }
}

impl Board {
    fn vanish(self, context: &mut ServerContext<'_>) {
        context.world.despawn(self.plank);
        context.world.despawn(self.stand);
        if let Some(body) = self.body {
            let _ = context.ports.physics.remove_body(body);
        }
    }
}

fn model(prop: Prop, color: [f32; 4]) -> Appearance {
    Appearance::Primitive {
        shape: PrimitiveShape::Prop(prop),
        size: prop.size_m(),
        color,
    }
}

/// A number that belongs to a pool whoever holds its tile.
fn rng_of((tile, number): BoardKey) -> SeededRng {
    SeededRng::new(BOARD_SALT)
        .fork(u64::from(tile.x) << 32 | u64::from(tile.y))
        .fork(number as u64)
}

/// What is said of how somebody came into the water.
fn words_for(entry: &Entry) -> String {
    if entry.is_flat() {
        return "Flat on the water! That stings.".to_owned();
    }
    let what = match entry.half_turns {
        0 => "A jump",
        1 => "A header",
        2 => "A somersault",
        3 => "One and a half somersaults",
        _ => "Two somersaults or more",
    };
    format!("{what}: {:.1} points of 10", entry.points())
}

impl PlayServer {
    /// The board a player stands behind, if nobody is on it.
    fn board_near(&self, player: &Player) -> Option<BoardKey> {
        if self.diving.out.is_empty() || !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        let away_m = |board: &Board| {
            let back = [-0.3, 0.3, 0.9].map(|along_m| board.laid.at(along_m, 0.0).distance(here));
            back.into_iter().fold(f64::MAX, f64::min)
        };
        let (key, _) = (self.diving.out.iter())
            .map(|(key, board)| (*key, away_m(board)))
            .filter(|(_, away_m)| *away_m < REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        self.is_board_free(key).then_some(key)
    }

    fn is_board_free(&self, key: BoardKey) -> bool {
        !self.players.values().any(|player| {
            player
                .at_play
                .is_some_and(|play| matches!(play.on, On::Board(on, Diver::On(_)) if on == key))
        })
    }

    /// The board somebody could climb onto.
    pub(super) fn board_sight(&self, player: &Player) -> Option<Sight> {
        let board = self.diving.out.get(&self.board_near(player)?)?;
        let middle = Geodetic::from_ecef(board.laid.at(BOARD_LONG_M * 0.5, 0.0));
        Some(Sight::spot(middle, board.laid.heading_rad, BOARD_M))
    }

    /// What the use control would do at a diving board.
    pub(super) fn board_prompt(&self, player: &Player) -> Option<String> {
        if let Some(play) = player.at_play {
            let On::Board(_, diver) = play.on else {
                return None;
            };
            let words = match diver {
                Diver::On(rider) if rider.is_at_tip() => {
                    "Hold Space to bounce higher, then push forward too to dive. Press E to get off"
                }
                Diver::On(_) => "Walk to the tip of the board. Press E to get off",
                Diver::Flies(_) => {
                    "Push forward or back to turn over, hold Space to tuck up, let go to stretch"
                }
            };
            return Some(words.to_owned());
        }
        self.board_near(player)
            .map(|_| "Press E to climb onto the diving board".to_owned())
    }

    /// The use control at a diving board. Returns whether the press was used up.
    pub(super) fn use_board(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if let Some(play) = player.at_play {
            let On::Board(key, diver) = play.on else {
                return false;
            };
            if matches!(diver, Diver::On(_)) {
                self.leaves_board(peer, key);
            }
            return true;
        }
        let Some(key) = self.board_near(player) else {
            return false;
        };
        let (Some(board), Some(player)) = (self.diving.out.get(&key), self.players.get_mut(&peer))
        else {
            return false;
        };
        let rider = BoardRider {
            along_m: BEGINS_AT_M,
            ..BoardRider::default()
        };
        player.at_play = Some(AtPlay {
            on: On::Board(key, Diver::On(rider)),
            shown: board.laid.on_it(&rider),
            figure: StandIn::Person,
        });
        player.fighter.bout.call_off();
        player.character.facing_rad = board.laid.heading_rad;
        player.place = Geodetic::from_ecef(board.laid.on_it(&rider).translation);
        context
            .ports
            .telemetry
            .log(Severity::Info, "play", "a player climbed a diving board");
        true
    }

    /// Has somebody on a board get down from it behind it, or drop off where they are.
    fn leaves_board(&mut self, peer: PeerId, key: BoardKey) {
        let (Some(board), Some(player)) = (self.diving.out.get(&key), self.players.get_mut(&peer))
        else {
            return;
        };
        let Some(play) = player.at_play.take() else {
            return;
        };
        player.character.mode = Mode::Falling;
        player.character.velocity = DVec3::ZERO;
        let On::Board(_, Diver::On(rider)) = play.on else {
            return;
        };
        if rider.along_m < BOARD_ROLLER_M {
            let back = Geodetic::from_ecef(board.laid.at(-0.55, 0.0));
            let height_m = self
                .ground
                .surface_m(
                    back.latitude_rad,
                    back.longitude_rad,
                    board.laid.foot.height_m,
                )
                .unwrap_or(board.laid.foot.height_m);
            player.place = Geodetic {
                height_m: height_m + 0.02,
                ..back
            };
        } else {
            // Beside it, so that the board is not in the way.
            let aside = ow_character::heading_vector(board.laid.heading_rad + FRAC_PI_2) * 0.6;
            let frame = LocalFrame::at(board.laid.foot);
            let feet = board.laid.at(rider.along_m, TOP_M) + frame.direction_to_world(aside);
            player.place = Geodetic::from_ecef(feet);
        }
    }

    /// One tick of the diving boards.
    pub(super) fn step_diving(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.diving.rules.enabled < 0.5 {
            return;
        }
        if context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            self.settle_boards();
            self.set_boards_up(context);
        }
        if self.diving.out.is_empty() && self.diving.watch.boards.is_empty() {
            return;
        }
        let divers: Vec<(PeerId, BoardKey, Diver)> = (self.players.iter())
            .filter_map(|(peer, player)| match player.at_play?.on {
                On::Board(key, diver) => Some((*peer, key, diver)),
                _ => None,
            })
            .collect();
        let mut bent: BTreeMap<BoardKey, f64> = BTreeMap::new();
        for (peer, key, diver) in &divers {
            if let Some(bend_rad) = self.dives(*peer, *key, *diver, inputs, dt, context) {
                bent.insert(*key, bend_rad);
            }
        }
        for (key, board) in &mut self.diving.out {
            let was = board.empty;
            match bent.get(key) {
                Some(bend_rad) => {
                    board.empty = EmptyBoard {
                        bend_rad: *bend_rad,
                        turn_rad_s: 0.0,
                    }
                }
                None => board.empty.step(dt),
            }
            if board.empty != was {
                let _ = (context.world).insert(board.plank, board.laid.plank(board.empty.bend_rad));
            }
        }
        self.diving.watch.divers = divers.len();
        self.diving.watch.boards = (self.diving.out.values())
            .map(|board| {
                (
                    board.laid.foot,
                    board.laid.heading_rad,
                    board.empty.bend_rad,
                )
            })
            .collect();
        context.world.insert_resource(self.diving.watch.clone());
    }

    /// One tick of somebody who dives. Returns how far they bend the board, in radians, while
    /// they stand on it.
    fn dives(
        &mut self,
        peer: PeerId,
        key: BoardKey,
        diver: Diver,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) -> Option<f64> {
        let input = inputs.of(peer).copied().unwrap_or_default();
        let ahead = if input.forward.abs() > PUSHES_FROM {
            f64::from(input.forward)
        } else {
            0.0
        };
        let rules = self.diving.rules;
        let player = self.players.get_mut(&peer)?;
        let play = player.at_play.as_mut()?;
        let is_away = player.place.to_ecef().distance(play.shown.translation) > TAKEN_AWAY_M;
        let Some(board) = self.diving.out.get(&key).filter(|_| !is_away) else {
            player.at_play = None;
            return None;
        };
        if player.composure.is_down() || !player.character.is_alive() {
            player.at_play = None;
            player.character.mode = Mode::Falling;
            player.character.velocity = DVec3::ZERO;
            return None;
        }
        player.character.facing_rad = board.laid.heading_rad;
        player.character.velocity = DVec3::ZERO;
        player.above_m = 0.0;
        match diver {
            Diver::On(mut rider) => {
                let was_on = rider.is_on();
                let leaves = rider.step(ahead, input.jump, &rules, dt);
                // It is heard as it throws them up, not as they walk.
                let springs =
                    (was_on && !rider.is_on() || leaves) && rider.up_m_s > SPRINGS_FROM_M_S;
                let highest_m = &mut self.diving.watch.highest_m;
                *highest_m = highest_m.max(rider.up_m);
                let shown = board.laid.on_it(&rider);
                player.speed_m_s = (ahead.abs() * rules.walks_m_s) as f32;
                player.climb_m_s = rider.up_m_s as f32;
                play.shown = shown;
                play.figure = StandIn::Person;
                play.on = if leaves {
                    let up = LocalFrame::at(board.laid.foot).up;
                    On::Board(
                        key,
                        Diver::Flies(Flight {
                            middle: shown.translation + up * MIDDLE_M,
                            out_m_s: rules.leaves_m_s,
                            up_m_s: rider.up_m_s,
                            dive: Dive::default(),
                            is_tucked: false,
                            for_s: 0.0,
                        }),
                    )
                } else {
                    On::Board(key, Diver::On(rider))
                };
                player.place = Geodetic::from_ecef(shown.translation);
                if springs {
                    let energy_j = 0.5 * WEIGHS_KG * rider.up_m_s * rider.up_m_s;
                    let at = shown.translation;
                    self.noise.make(NoiseKind::BoardSprings, at, energy_j);
                }
                rider.is_on().then(|| rider.bends_rad())
            }
            Diver::Flies(mut flight) => {
                flight.is_tucked = input.jump;
                flight.dive.step(ahead, input.jump, &rules, dt);
                flight.for_s += dt;
                flight.up_m_s -= GRAVITY_M_S2 * dt;
                let way = ow_character::heading_vector(board.laid.heading_rad) * flight.out_m_s
                    + DVec3::Y * flight.up_m_s;
                flight.middle += LocalFrame::at(board.laid.foot).direction_to_world(way) * dt;
                play.shown = board.laid.in_air(&flight);
                play.figure = if flight.is_tucked {
                    StandIn::Crouching
                } else {
                    StandIn::OnRings
                };
                play.on = On::Board(key, Diver::Flies(flight));
                player.speed_m_s = flight.out_m_s as f32;
                player.climb_m_s = flight.up_m_s as f32;
                player.place = Geodetic::from_ecef(play.shown.translation);
                self.goes_in(peer, &flight, way, context);
                None
            }
        }
    }

    /// Hands somebody over to the water once they are in it, or to the ground where there is
    /// none.
    fn goes_in(
        &mut self,
        peer: PeerId,
        flight: &Flight,
        way_m_s: DVec3,
        context: &mut ServerContext<'_>,
    ) {
        let middle = Geodetic::from_ecef(flight.middle);
        let water_m = (self.ground)
            .basin_at(middle.latitude_rad, middle.longitude_rad)
            .and_then(|footing| footing.water_m);
        let ground_m = self
            .ground
            .height_m(middle.latitude_rad, middle.longitude_rad);
        let is_in = water_m.is_some_and(|water_m| middle.height_m < water_m + IN_WATER_M);
        let is_missed = water_m.is_none()
            && ground_m.is_none_or(|ground_m| middle.height_m < ground_m + MIDDLE_M + 0.1);
        if !is_in && !is_missed && flight.for_s < LONGEST_S {
            return;
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        player.at_play = None;
        player.character.mode = Mode::Falling;
        player.place = Geodetic {
            height_m: middle.height_m - MIDDLE_M,
            ..middle
        };
        player.character.velocity = way_m_s;
        if !is_in {
            return;
        }
        let entry = flight.dive.entry();
        player.character.velocity = way_m_s * (GOES_ON * entry.clean.max(0.2));
        if entry.is_flat() {
            let hurts = self.diving.rules.flat_hurts.clamp(0.0, 1.0);
            player.fighter.injuries.harm(Region::Torso, hurts);
            let health = &mut player.character.health;
            *health = (*health - hurts * self.character_rules.health).max(health.min(1.0));
            self.diving.watch.flat += 1;
            self.noise.make(NoiseKind::FlatFlop, flight.middle, 0.0);
        }
        let points = entry.points();
        let words = words_for(&entry);
        player.said = Some((
            words.clone(),
            context.clock.simulated_seconds() + TOLD_FOR_S,
        ));
        self.diving.watch.dives += 1;
        self.diving.watch.best_points = self.diving.watch.best_points.max(points);
        (context.ports.telemetry).log(
            Severity::Info,
            "play",
            &format!("a player dived into a pool. {words}"),
        );
    }

    /// Learns of the pools in the tiles of ground that are here.
    fn settle_boards(&mut self) {
        let here: BTreeSet<TileId> = self.ground.terrain_tiles().map(|tile| tile.id()).collect();
        if here == self.diving.settled {
            return;
        }
        self.diving.all.retain(|((tile, _), _)| here.contains(tile));
        self.diving.without.retain(|(tile, _)| here.contains(tile));
        let share = self.diving.rules.share;
        for tile in self.ground.terrain_tiles() {
            if self.diving.settled.contains(&tile.id()) {
                continue;
            }
            let pools = ow_terrain::diving_spots_of(tile).into_iter().enumerate();
            (self.diving.all).extend(
                pools
                    .map(|(number, spots)| ((tile.id(), number), spots))
                    .filter(|(key, _)| rng_of(*key).chance(share)),
            );
        }
        self.diving.settled = here;
    }

    /// Where a board stands at a pool, if there is room behind one of its edges.
    fn board_foot(&self, spots: &[DivingSpot]) -> Option<(Geodetic, f64)> {
        spots.iter().find_map(|spot| {
            let frame = level(spot.rim);
            let clear = self.clear_around(&frame, ROOM_BEHIND_M + 4.0);
            let rim = LocalFrame::at(spot.rim);
            let back = ow_character::heading_vector(spot.heading_rad) * -1.0;
            let behind = |far_m: f64| Geodetic::from_ecef(rim.to_world(back * far_m));
            let stand = behind(STAND_BEHIND_M);
            let has_room = [0.4, STAND_BEHIND_M + ROOM_BEHIND_M]
                .iter()
                .all(|far_m| clear.is_free(&frame, behind(*far_m), ROOM_ASIDE_M));
            let ground_m = self
                .ground
                .height_m(stand.latitude_rad, stand.longitude_rad)?;
            let over_m = ground_m - spot.rim.height_m;
            (has_room && (-UNDER_RIM_M..OVER_RIM_M).contains(&over_m)).then_some((
                Geodetic {
                    height_m: ground_m.max(spot.rim.height_m - 0.05),
                    ..spot.rim
                },
                spot.heading_rad,
            ))
        })
    }

    /// Sets up the boards near players, and takes the rest away.
    fn set_boards_up(&mut self, context: &mut ServerContext<'_>) {
        let watchers = self.watchers();
        let away_m = |at: Geodetic| {
            let at = at.to_ecef();
            let far = watchers.iter().map(|watcher| watcher.distance(at));
            far.fold(f64::MAX, f64::min)
        };
        let gone: Vec<BoardKey> = (self.diving.out.iter())
            .filter(|(key, board)| {
                away_m(board.laid.foot) > TAKEN_BEYOND_M || !self.diving.settled.contains(&key.0)
            })
            .map(|(key, _)| *key)
            .collect();
        for key in gone {
            if let Some(board) = self.diving.out.remove(&key) {
                board.vanish(context);
            }
        }
        let wanted: Vec<(BoardKey, Option<(Geodetic, f64)>)> = (self.diving.all.iter())
            .filter(|(key, _)| {
                !self.diving.out.contains_key(key) && !self.diving.without.contains(key)
            })
            .filter_map(|(key, spots)| {
                let rim = spots.first()?.rim;
                let is_near = away_m(rim) < SET_UP_WITHIN_M
                    && self.ground.is_ready_at(rim.latitude_rad, rim.longitude_rad)
                    && !Self::is_ceded(&self.ceded, rim.to_ecef());
                is_near.then(|| (*key, self.board_foot(spots)))
            })
            .collect();
        for (key, found) in wanted {
            let Some((foot, heading_rad)) = found else {
                self.diving.without.insert(key);
                continue;
            };
            let color = COLORS[rng_of(key).fork(1).index(COLORS.len())];
            let laid = Laid { foot, heading_rad };
            let world = &mut *context.world;
            let (plank, stand) = (
                spawn_replicated(world, laid.plank(0.0), model(Prop::DivingPlank, color)).0,
                spawn_replicated(world, laid.stand(), model(Prop::DivingStand, color)).0,
            );
            let board = Board {
                laid,
                plank,
                stand,
                body: laid.solid(context.ports.physics.as_mut()),
                empty: EmptyBoard::default(),
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a diving board stands at {:.6}, {:.6}, heading {:.0} degrees",
                    foot.latitude_deg(),
                    foot.longitude_deg(),
                    heading_rad.to_degrees()
                ),
            );
            self.diving.out.insert(key, board);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dive_is_told_by_how_often_it_turned_over() {
        let entry = |half_turns, clean| words_for(&Entry { half_turns, clean });
        assert!(entry(1, 1.0).starts_with("A header: 6."));
        assert!(entry(2, 1.0).starts_with("A somersault: 7.5"));
        assert!(entry(9, 1.0).ends_with("10.0 points of 10"));
        assert!(entry(1, 0.1).starts_with("Flat"));
    }
}
