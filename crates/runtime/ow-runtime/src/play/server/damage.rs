//! Damage to the world.
//!
//! The trees near the players and their cars are given trunks to run
//! into. A car that reaches one strikes it with the energy it was
//! carrying; the blow takes a share of the tree's strength, and a tree
//! with none left comes down as loose lengths of trunk and a crown, with
//! a stump where it stood. What is not as built is written in a
//! [`DamageBook`] by tile and by the thing's place in the tile's list,
//! not in the tile itself, so it is still true when the tile has been
//! dropped and read again, and it is sent to every player and kept in
//! the session's [`SaveGame`].

use super::PlayServer;
use crate::{ServerContext, spawn_replicated};
use ow_built::{Tree, TreeKind, trunk_of};
use ow_destruction::{
    Condition, DamageBook, Debris, DebrisStage, DestructionRules, FireRules, Material, ObjectKey,
    ObjectKind, damage_from, impact_energy_j, lengths,
};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::{Delivery, PeerId};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PrimitiveShape, SaveGame};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// How often the trees around the players are looked over, in ticks.
const LOOK_EVERY_TICKS: u64 = 10;
/// Trees this near a player or a car are given trunks, in metres.
const TRUNKS_WITHIN_M: f64 = 30.0;
/// Trunks this far from every player and car are taken away, in metres.
const TRUNKS_DROP_BEYOND_M: f64 = 45.0;
/// How near a car's side must come to a trunk to strike it, in metres:
/// a little more than a car covers in one tick at speed, so the blow is
/// counted with the speed the car had before the trunk stopped it.
const STRIKE_MARGIN_M: f64 = 0.45;
/// How far above and below its middle a car reaches, in metres.
const CAR_REACH_UP_DOWN_M: (f32, f32) = (1.0, 0.5);
/// How many lengths a felled trunk comes down in.
const TRUNK_LENGTHS: usize = 3;
/// The share of the car's speed the pieces of a felled tree leave with.
const PIECES_KEEP_SPEED: f32 = 0.5;
/// How fast a felled trunk's lengths are thrown upward, in metres per second.
const PIECES_LIFT_M_S: f32 = 1.5;
/// How fast a felled tree topples, in radians per second.
const TOPPLE_RAD_S: f32 = 1.2;
/// The crown that comes down is this share of the standing crown's radius:
/// the branches fold as they land.
const FALLEN_CROWN_SHARE: f32 = 0.5;
/// How heavy a fallen crown is for its size, in kilograms per cubic metre:
/// leaves and twigs with air between them.
const CROWN_DENSITY_KG_M3: f32 = 8.0;
/// The colour of bark.
const BARK_COLOR: [f32; 4] = [0.106, 0.065, 0.036, 1.0];
/// The colour of leaves.
const LEAF_COLOR: [f32; 4] = [0.05, 0.12, 0.03, 1.0];
/// How often the session's save is brought up to date, in ticks.
const SAVE_EVERY_TICKS: u64 = 60;
/// Mixed into a tree's place to seed how its trunk is cut.
const FELLING_SALT: u64 = 0x0066_656c_6c69_6e67;

/// What the damage part of a session holds at the moment, kept as a
/// resource of the server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DamageWatch {
    /// How many trees near the players have trunks to run into.
    pub trunks: usize,
    /// How many loose pieces of broken things are in the world.
    pub pieces: usize,
    /// How many trees have come down in this session.
    pub felled: u32,
    /// How many holes have been knocked in walls in this session.
    pub breached: u32,
    /// How many things are on fire.
    pub burning: usize,
    /// How many things have burnt out.
    pub burnt_out: usize,
    /// The tiles of buildings and trees the session holds.
    pub tiles_held: Vec<TileId>,
}

/// A tree: its tile and its place in the tile's list of trees.
type TreeKey = (TileId, u32);

/// A standing tree near enough to be run into.
struct Trunk {
    body: Option<BodyId>,
    /// The foot of the tree.
    foot: Geodetic,
    /// The foot of the tree in Earth-centred metres.
    foot_ecef: DVec3,
    /// The trunk's radius at the foot, in metres.
    radius_m: f64,
    /// The height of bare trunk under the crown, in metres.
    bare_m: f64,
    /// The whole tree's height, in metres.
    height_m: f64,
    /// The radius of the crown, in metres.
    crown_m: f64,
    kind: TreeKind,
}

impl Trunk {
    /// The mass of the trunk, in kilograms.
    fn mass_kg(&self) -> f64 {
        std::f64::consts::PI
            * self.radius_m
            * self.radius_m
            * self.height_m
            * Material::Plant.density_kg_m3()
    }
}

/// A loose piece of something broken.
struct PieceUnit {
    body: Option<BodyId>,
    entity: Entity,
    life: Debris,
}

/// The damage done in a session and the things it has left lying about.
pub(super) struct Damage {
    pub(super) walls: super::breach::Walls,
    pub(super) rules: DestructionRules,
    pub(super) fire_rules: FireRules,
    pub(super) book: DamageBook,
    /// How many times fire has been stepped.
    pub(super) fire_steps: u64,
    /// How many things were burning and how many had burnt out when the
    /// log was last told.
    pub(super) fire_told: (usize, usize),
    trunks: BTreeMap<TreeKey, Trunk>,
    pieces: VecDeque<PieceUnit>,
    /// The cars that are against a trunk: a car strikes once each time it
    /// arrives, not once a tick.
    against: BTreeSet<(usize, TreeKey)>,
    /// How fast each car was going a tick ago, in metres per second.
    car_velocity: Vec<Vec3>,
    ticks: u64,
    /// The change of the book each player was last sent.
    told: BTreeMap<PeerId, u64>,
    /// How many trees have come down in this session.
    felled: u32,
}

impl Damage {
    pub(super) fn new(rules: DestructionRules, fire_rules: FireRules, book: DamageBook) -> Self {
        Self {
            walls: super::breach::Walls::default(),
            rules,
            fire_rules,
            book,
            fire_steps: 0,
            fire_told: (0, 0),
            trunks: BTreeMap::new(),
            pieces: VecDeque::new(),
            against: BTreeSet::new(),
            car_velocity: Vec::new(),
            ticks: 0,
            told: BTreeMap::new(),
            felled: 0,
        }
    }

    pub(super) fn tree_key(index: u32) -> ObjectKey {
        ObjectKey::new(ObjectKind::Tree, index)
    }

    /// Gives trunks to the standing trees near `places` and takes away
    /// the trunks that are near none of them.
    fn look(
        &mut self,
        places: &[Geodetic],
        tiles: &[(TileId, &[Tree])],
        physics: &mut dyn PhysicsPort,
    ) {
        let solid = physics.capabilities().collisions;
        let spots: Vec<DVec3> = places.iter().map(Geodetic::to_ecef).collect();
        let nearest = |at: DVec3| {
            spots
                .iter()
                .map(|spot| spot.distance(at))
                .fold(f64::INFINITY, f64::min)
        };
        let far: Vec<TreeKey> = self
            .trunks
            .iter()
            .filter(|(_, trunk)| nearest(trunk.foot_ecef) > TRUNKS_DROP_BEYOND_M)
            .map(|(key, _)| *key)
            .collect();
        for key in far {
            self.drop_trunk(key, physics);
        }
        for (tile, trees) in tiles {
            // A tile none of whose corners or middle is in reach has no
            // tree in reach either; its trees are not looked at one by one.
            let bounds = tile.bounds();
            let reach_rad = (TRUNKS_WITHIN_M + 1.0) / super::EARTH_RADIUS_M;
            let wide = bounds.expanded(reach_rad / bounds.center().latitude_rad.cos().max(0.01));
            if !places
                .iter()
                .any(|place| wide.contains(place.latitude_rad, place.longitude_rad))
            {
                continue;
            }
            for (index, tree) in trees.iter().enumerate() {
                let key = (*tile, index as u32);
                if self.trunks.contains_key(&key)
                    || self
                        .book
                        .condition(*tile, Self::tree_key(index as u32))
                        .is_destroyed()
                {
                    continue;
                }
                let Some((radius_m, bare_m)) = trunk_of(tree) else {
                    continue;
                };
                let foot = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    f64::from(tree.base_m),
                );
                let foot_ecef = foot.to_ecef();
                if nearest(foot_ecef) > TRUNKS_WITHIN_M {
                    continue;
                }
                let body = solid
                    .then(|| {
                        let frame = LocalFrame::at(Geodetic::new(
                            foot.latitude_rad,
                            foot.longitude_rad,
                            foot.height_m + bare_m * 0.5,
                        ));
                        let transform = Transform::from_translation(frame.origin)
                            .with_rotation(frame.orientation().as_quat());
                        let body = physics
                            .create_body(BodyDesc::new(BodyKind::Static, transform))
                            .ok()?;
                        let collider = ColliderDesc::new(Shape::Capsule {
                            half_height_m: (bare_m * 0.5 - radius_m).max(0.05) as f32,
                            radius_m: radius_m as f32,
                        });
                        match physics.add_collider(body, collider) {
                            Ok(_) => Some(body),
                            Err(_) => {
                                let _ = physics.remove_body(body);
                                None
                            }
                        }
                    })
                    .flatten();
                self.trunks.insert(
                    key,
                    Trunk {
                        body,
                        foot,
                        foot_ecef,
                        radius_m,
                        bare_m,
                        height_m: f64::from(tree.height_m),
                        crown_m: f64::from(tree.crown_radius_m),
                        kind: tree.kind,
                    },
                );
            }
        }
    }

    /// Takes away a tree's trunk when the tree is no longer something
    /// to run into.
    pub(super) fn forget_trunk(&mut self, key: (TileId, u32), physics: &mut dyn PhysicsPort) {
        let _ = self.drop_trunk(key, physics);
    }

    fn drop_trunk(&mut self, key: TreeKey, physics: &mut dyn PhysicsPort) -> Option<Trunk> {
        let trunk = self.trunks.remove(&key)?;
        if let Some(body) = trunk.body {
            let _ = physics.remove_body(body);
        }
        self.against.retain(|(_, against)| *against != key);
        Some(trunk)
    }

    /// How many trees near the players have trunks to run into.
    pub(super) fn trunk_count(&self) -> usize {
        self.trunks.len()
    }

    /// How many loose pieces are lying about or still falling.
    pub(super) fn piece_count(&self) -> usize {
        self.pieces.len()
    }

    /// Puts one loose piece into the world.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn throw(
        &mut self,
        context: &mut ServerContext<'_>,
        transform: Transform,
        shape: Shape,
        look: (PrimitiveShape, Vec3, [f32; 4]),
        density_kg_m3: f32,
        velocity: Vec3,
        spin: Vec3,
    ) {
        let physics = context.ports.physics.as_mut();
        let mut desc = BodyDesc::new(BodyKind::Dynamic, transform);
        desc.linear_velocity = velocity;
        desc.angular_velocity = spin;
        desc.angular_damping = 0.6;
        let body = physics.create_body(desc).ok().and_then(|body| {
            let mut collider = ColliderDesc::new(shape);
            collider.density_kg_m3 = density_kg_m3;
            collider.friction = 0.8;
            match physics.add_collider(body, collider) {
                Ok(_) => Some(body),
                Err(_) => {
                    let _ = physics.remove_body(body);
                    None
                }
            }
        });
        let (shape, size, color) = look;
        let (entity, _) = spawn_replicated(
            context.world,
            transform,
            Appearance::Primitive { shape, size, color },
        );
        self.pieces.push_back(PieceUnit {
            body,
            entity,
            life: Debris::new(),
        });
    }

    /// Brings a tree down: its trunk in lengths and its crown, moving
    /// the way the car that felled it was going.
    fn fell(
        &mut self,
        key: TreeKey,
        trunk: &Trunk,
        struck_at: Vec3,
        context: &mut ServerContext<'_>,
    ) {
        let frame = LocalFrame::at(trunk.foot);
        let rotation = frame.orientation().as_quat();
        let up = frame.up.as_vec3();
        let along = struck_at - up * struck_at.dot(up);
        let way = along.normalize_or(Vec3::ZERO);
        let velocity = along * PIECES_KEEP_SPEED + up * PIECES_LIFT_M_S;
        let spin = up.cross(way) * TOPPLE_RAD_S;
        let seed = FELLING_SALT
            ^ (u64::from(key.0.x) << 32 | u64::from(key.0.y))
            ^ u64::from(key.1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        let across = (trunk.radius_m * 2.0) as f32;
        let whole = Vec3::new(across, trunk.bare_m as f32, across);
        for log in lengths(whole, seed, TRUNK_LENGTHS) {
            let middle = frame.to_world(DVec3::new(
                f64::from(log.centre.x),
                trunk.bare_m * 0.5 + f64::from(log.centre.y),
                f64::from(log.centre.z),
            ));
            self.throw(
                context,
                Transform::from_translation(middle).with_rotation(rotation),
                Shape::Cuboid {
                    half_extents_m: log.size * 0.5,
                },
                (PrimitiveShape::Cuboid, log.size, BARK_COLOR),
                Material::Plant.density_kg_m3() as f32,
                velocity,
                spin,
            );
        }
        let crown_m = trunk.crown_m as f32 * FALLEN_CROWN_SHARE;
        let crown_at = match trunk.kind {
            TreeKind::Palm => trunk.height_m * 0.9,
            TreeKind::Broadleaf | TreeKind::Conifer => (trunk.bare_m + trunk.height_m) * 0.5,
        };
        if crown_m > 0.0 {
            self.throw(
                context,
                Transform::from_translation(frame.to_world(DVec3::new(0.0, crown_at, 0.0)))
                    .with_rotation(rotation),
                Shape::Sphere { radius_m: crown_m },
                (
                    PrimitiveShape::Sphere,
                    Vec3::splat(crown_m * 2.0),
                    LEAF_COLOR,
                ),
                CROWN_DENSITY_KG_M3,
                velocity,
                Vec3::ZERO,
            );
        }
        self.felled += 1;
    }

    /// Moves the loose pieces with their bodies, lets the ones at rest
    /// lie still, and clears away the old.
    fn step_pieces(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let physics = context.ports.physics.as_mut();
        for piece in &mut self.pieces {
            let mut speed = 0.0;
            if let Some(body) = piece.body
                && let Ok(state) = physics.body_state(body)
            {
                speed = f64::from(state.linear_velocity.length());
                if let Some(transform) = context.world.get_mut::<Transform>(piece.entity) {
                    transform.translation = state.transform.translation;
                    transform.rotation = state.transform.rotation;
                }
            }
            let stage = piece.life.step(dt, speed, &self.rules);
            if stage != DebrisStage::Free
                && let Some(body) = piece.body.take()
            {
                // At rest: it lies where it is and costs the physics nothing.
                let _ = physics.remove_body(body);
            }
        }
        let most = self.rules.most_pieces.max(0.0) as usize;
        while self.pieces.len() > most
            || self
                .pieces
                .front()
                .is_some_and(|piece| piece.life.stage == DebrisStage::Cleared)
        {
            let Some(piece) = self.pieces.pop_front() else {
                break;
            };
            if let Some(body) = piece.body {
                let _ = physics.remove_body(body);
            }
            context.world.despawn(piece.entity);
        }
        // Pieces are cleared oldest first, but one in the middle may have
        // lain still longer than the one at the front.
        let mut kept = VecDeque::with_capacity(self.pieces.len());
        for piece in self.pieces.drain(..) {
            if piece.life.stage == DebrisStage::Cleared {
                if let Some(body) = piece.body {
                    let _ = physics.remove_body(body);
                }
                context.world.despawn(piece.entity);
            } else {
                kept.push_back(piece);
            }
        }
        self.pieces = kept;
    }
}

impl PlayServer {
    /// Everything in the world that is not as built.
    pub fn damage(&self) -> &DamageBook {
        &self.damage.book
    }

    /// How many trees near the players have trunks to run into, and how
    /// many loose pieces of broken things are in the world.
    pub fn trunks_and_pieces(&self) -> (usize, usize) {
        (self.damage.trunk_count(), self.damage.piece_count())
    }

    /// The session as it would be saved now, for the first player.
    pub fn save_game(&self, simulated_seconds: f64) -> Option<SaveGame> {
        let player = self.players.values().next()?;
        Some(SaveGame {
            world_seconds: self.world_time(simulated_seconds).unix_seconds,
            weather_seed: self.config.weather_seed,
            state: self.config.state.clone(),
            latitude_rad: player.place.latitude_rad,
            longitude_rad: player.place.longitude_rad,
            height_m: player.world_known.then_some(player.place.height_m),
            facing_rad: player.character.facing_rad,
            health: (player.character.health / self.character_rules.health.max(1.0)).clamp(0.0, 1.0)
                as f32,
            money_cents: player.inventory.money_cents,
            belongings: player
                .inventory
                .stacks()
                .iter()
                .map(|stack| (stack.item.clone(), stack.count))
                .collect(),
            damage: self.damage.book.clone(),
            car: self
                .cars
                .iter()
                .find(|unit| !unit.gone)
                .map(|unit| ow_session::SavedCar {
                    latitude_rad: unit.place.latitude_rad,
                    longitude_rad: unit.place.longitude_rad,
                    height_m: Some(unit.place.height_m - f64::from(unit.car.rest_height_m())),
                    heading_rad: unit.heading_rad,
                    health: unit.health.clamp(0.0, 1.0) as f32,
                }),
        })
    }

    /// Notes the speed a car was put down with, in metres per second,
    /// so that being put down moving is not taken for a crash.
    pub(super) fn car_put_down_going(&mut self, index: usize, velocity: Vec3) {
        if self.damage.car_velocity.len() <= index {
            self.damage.car_velocity.resize(index + 1, Vec3::ZERO);
        }
        if let Some(slot) = self.damage.car_velocity.get_mut(index) {
            *slot = velocity;
        }
    }

    /// One tick of damage: trunks for the trees in reach, blows from the
    /// cars, the loose pieces, and telling the players and the save.
    pub(super) fn step_damage(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        self.damage.ticks += 1;
        if self.damage.ticks % LOOK_EVERY_TICKS == 1 {
            let mut places: Vec<Geodetic> =
                self.players.values().map(|player| player.place).collect();
            places.extend(self.car_spots());
            let tiles: Vec<(TileId, &[Tree])> = self
                .ground
                .built_tiles()
                .filter(|tile| !tile.trees.is_empty())
                .map(|tile| (tile.id, tile.trees.as_slice()))
                .collect();
            self.damage
                .look(&places, &tiles, context.ports.physics.as_mut());
            let cars: Vec<Geodetic> = self.cars.iter().map(|unit| unit.place).collect();
            let built: Vec<&ow_built::BuiltTile> = self.ground.built_tiles().collect();
            self.damage.walls.look(&cars, &built);
        }

        // Blows from the cars.
        let half_wide = self.car_rules.width_m * 0.5;
        let half_long = self.car_rules.length_m * 0.5;
        let car_mass_kg = self.car_rules.mass_kg;
        self.damage.car_velocity.resize(self.cars.len(), Vec3::ZERO);
        // Each car's loss of speed this tick and the speed it had, in
        // metres per second.
        let mut crashes: Vec<(usize, f64, f64)> = Vec::new();
        let mut moving: Vec<super::breach::Moving> = Vec::new();
        for (index, unit) in self.cars.iter().enumerate() {
            if unit.gone {
                continue;
            }
            let Ok(state) = context.ports.physics.body_state(unit.body) else {
                continue;
            };
            let before = self
                .damage
                .car_velocity
                .get(index)
                .copied()
                .unwrap_or(Vec3::ZERO);
            if let Some(slot) = self.damage.car_velocity.get_mut(index) {
                *slot = state.linear_velocity;
            }
            // A car that lost speed faster than brakes can take it off
            // has hit something: it and whoever is in it are the worse
            // for it. A tree brought down counts further on.
            crashes.push((
                index,
                f64::from((before - state.linear_velocity).length()),
                f64::from(before.length()),
            ));
            // The faster of now and a tick ago: the trunk may already have
            // taken the speed off.
            let mut struck_at = if before.length() > state.linear_velocity.length() {
                before
            } else {
                state.linear_velocity
            };
            if f64::from(struck_at.length()) >= self.damage.rules.least_speed_m_s {
                moving.push(super::breach::Moving {
                    car: index,
                    middle: state.transform.translation,
                    velocity: struck_at,
                });
            }
            let to_car = state.transform.rotation.inverse();
            let reached: Vec<TreeKey> = self
                .damage
                .trunks
                .iter()
                .filter(|(_, trunk)| {
                    let offset = to_car * (trunk.foot_ecef - state.transform.translation).as_vec3();
                    let reach = trunk.radius_m + STRIKE_MARGIN_M;
                    f64::from(offset.x.abs()) < half_wide + reach
                        && f64::from(offset.z.abs()) < half_long + reach
                        && offset.y < CAR_REACH_UP_DOWN_M.0
                        && offset.y + trunk.bare_m as f32 > -CAR_REACH_UP_DOWN_M.1
                })
                .map(|(key, _)| *key)
                .collect();
            self.damage
                .against
                .retain(|(car, key)| *car != index || reached.contains(key));
            let mut felled_before = false;
            for key in reached {
                if !self.damage.against.insert((index, key)) {
                    continue;
                }
                let Some(trunk) = self.damage.trunks.get(&key) else {
                    continue;
                };
                let speed = f64::from(struck_at.length());
                let energy_j = impact_energy_j(car_mass_kg, speed);
                let tree_mass_kg = trunk.mass_kg();
                let share = damage_from(
                    energy_j,
                    speed,
                    Material::Plant,
                    tree_mass_kg,
                    &self.damage.rules,
                );
                if share <= 0.0 {
                    continue;
                }
                let object = Damage::tree_key(key.1);
                let mut condition: Condition = self.damage.book.condition(key.0, object);
                let had = f64::from(condition.integrity);
                let felled = condition.hit(share);
                self.damage.book.set(key.0, object, condition);
                let height_m = trunk.height_m;
                if felled {
                    // What breaking the tree took is gone from the car.
                    let to_fell_j = had
                        * Material::Plant.break_energy_j_kg()
                        * tree_mass_kg
                        * self.damage.rules.strength_scale.max(1e-6)
                        / self.damage.rules.energy_share.clamp(1e-6, 1.0);
                    let spent = (to_fell_j / energy_j.max(1e-6)).clamp(0.0, 1.0);
                    let keeps = (1.0 - spent).max(0.0).sqrt() as f32;
                    let _ = context.ports.physics.set_body_velocity(
                        unit.body,
                        struck_at * keeps,
                        state.angular_velocity,
                    );
                    if let Some(slot) = self.damage.car_velocity.get_mut(index) {
                        *slot = struck_at * keeps;
                    }
                    // The trunk gave way before it could stop the car, so
                    // this tick's count of the crash is replaced by what
                    // bringing the tree down took off.
                    let lost_m_s = speed * f64::from(1.0 - keeps);
                    match crashes.iter_mut().find(|(car, _, _)| *car == index) {
                        Some(crash) if felled_before => crash.1 += lost_m_s,
                        Some(crash) => crash.1 = lost_m_s,
                        None => crashes.push((index, lost_m_s, speed)),
                    }
                    felled_before = true;
                    // A second tree in the same tick is struck with what
                    // the first left.
                    struck_at *= keeps;
                    if let Some(trunk) = self.damage.drop_trunk(key, context.ports.physics.as_mut())
                    {
                        self.damage.fell(key, &trunk, struck_at, context);
                    }
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a car at {speed:.0} m/s brought down a {height_m:.0} m tree; \
                             {} down in this session",
                            self.damage.felled
                        ),
                    );
                } else {
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        &format!(
                            "a car at {speed:.0} m/s struck a {height_m:.0} m tree, which has \
                             {:.0}% of its strength left",
                            condition.integrity * 100.0
                        ),
                    );
                }
            }
        }

        self.step_walls(dt, &moving, context);

        for (index, lost_m_s, from_m_s) in crashes {
            let (share, harm) = ow_destruction::crash(lost_m_s, dt, &self.damage.rules);
            let Some(unit) = self.cars.get_mut(index) else {
                continue;
            };
            if share <= 0.0 {
                continue;
            }
            let was = unit.health;
            unit.health = (unit.health - share).max(0.0);
            unit.mending = false;
            if let Some(player) = unit.driver.and_then(|peer| self.players.get_mut(&peer)) {
                player.character.health = (player.character.health - harm).max(0.0);
            }
            // Scrapes are not worth a line; a real crash is.
            if was - unit.health >= 0.02 {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "a car going {from_m_s:.0} m/s lost {lost_m_s:.0} m/s in a crash and has \
                         {:.0}% of its strength left",
                        unit.health * 100.0
                    ),
                );
            }
        }
        // A car being mended gets its strength back while nobody drives it.
        let mend_s = self.damage.rules.repair_seconds.max(1e-3);
        for unit in &mut self.cars {
            if unit.mending && unit.driver.is_none() {
                unit.health = (unit.health + dt / mend_s).min(1.0);
                if unit.health >= 1.0 {
                    unit.mending = false;
                    context.ports.telemetry.log(
                        Severity::Info,
                        "play",
                        "a car has been mended and is as good as new",
                    );
                }
            }
        }

        self.damage.step_pieces(dt, context);
        if self
            .damage
            .ticks
            .is_multiple_of(super::fire::FIRE_EVERY_TICKS)
        {
            self.step_fire(dt * super::fire::FIRE_EVERY_TICKS as f64, context);
        }
        // Blows are counted above from where things are, the same on every
        // adapter. Nothing reads the adapter's own list of contacts yet;
        // taking it each tick keeps it from growing for ever.
        let _ = context.ports.physics.drain_contacts();

        // Tell each player what is not as built, whole, whenever it has
        // changed and once when they join.
        let change = self.damage.book.revision();
        self.damage
            .told
            .retain(|peer, _| self.players.contains_key(peer));
        for peer in self.players.keys() {
            if self.damage.told.get(peer) == Some(&change) {
                continue;
            }
            if context
                .ports
                .net
                .send(*peer, Delivery::ReliableOrdered, self.damage.book.encode())
                .is_ok()
            {
                self.damage.told.insert(*peer, change);
            }
        }

        if self.damage.ticks.is_multiple_of(SAVE_EVERY_TICKS) {
            if let Some(save) = self.save_game(context.clock.simulated_seconds()) {
                context.world.insert_resource(save);
            }
            context.world.insert_resource(DamageWatch {
                trunks: self.damage.trunk_count(),
                pieces: self.damage.piece_count(),
                felled: self.damage.felled,
                breached: self.damage.breached(),
                burning: self.damage.fire_told.0,
                burnt_out: self.damage.fire_told.1,
                tiles_held: self.ground.built_tiles().map(|tile| tile.id).collect(),
            });
        }
    }
}
