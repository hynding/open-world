//! The arms across the ways into car parks: they go up for whoever drives up to one, come down
//! behind them, and break off when somebody will not wait.
//!
//! Where they stand follows from the built tiles ([`ow_built::car_park_gates`]). They are put up
//! near players only. Whoever is on foot walks round the end of one.

use super::PlayServer;
use super::struck::Oncoming;
use super::traffic::car_transform;
use crate::play::ground::BuiltWork;
use crate::{ServerContext, spawn_replicated};
use ow_built::BuiltTile;
use ow_destruction::Material;
use ow_entity::{Entity, World};
use ow_geo::{Geodetic, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_rules::rule_struct;
use ow_session::{Appearance, Dents, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
use std::collections::{BTreeMap, BTreeSet};

rule_struct! {
    /// The arms across the ways into car parks.
    pub struct ArmRules under "car_park" {
        /// 1 has arms; 0 has none.
        arms: 1.0,
        /// How near a vehicle comes before one goes up, in metres.
        opens_within_m: 11.0,
        /// How long one takes to go up or come down, in seconds.
        takes_s: 1.3,
        /// How long one stays up once nobody is at it, in seconds.
        stays_s: 2.0,
        /// How many hours of the world pass before one that broke off is put right, once nobody
        /// is near.
        mended_after_h: 6.0,
    }
}

/// How near to a player one is put up, and how far from all of them it is taken down again, in
/// metres.
const SHOWN_WITHIN_M: (f64, f64) = (220.0, 280.0);
/// How often the tiles are looked at for more of them, in ticks.
const LOOKED_AT_EVERY_TICKS: u64 = 30;
/// The box that turns the arm: width, height and depth, in metres, and its colour, linear.
const BOX_M: Vec3 = Vec3::new(0.34, 1.05, 0.36);
const BOX_COLOR: [f32; 4] = [0.72, 0.45, 0.03, 1.0];
/// How high the arm turns, how thick it is, and how far ahead of where it turns it hangs, in
/// metres.
const TURNS_AT_M: f64 = 0.92;
/// How deep its foot is in the ground, so that none of it stands off a slope, in metres.
const SUNK_M: f64 = 0.03;
const ARM_THICK_M: (f32, f32) = (0.1, 0.05);
const ARM_AHEAD_M: f64 = 0.36;
/// How far off the level it stands when it is up, in radians.
const UP_RAD: f64 = 1.45;
/// A vehicle is under an arm that is no higher than this, as a share of the whole way up.
const OVERHEAD_FROM: f64 = 0.45;
/// How much farther than the arm to both sides somebody is at it, in metres, and how far up or
/// down.
const ASIDE_M: f64 = 0.6;
const LEVEL_M: f64 = 2.5;
/// How near before and behind it a vehicle keeps it up, moving or not, in metres.
const KEEPS_UP_M: f64 = 2.6;
/// A vehicle slower than this pushes against an arm and does not break it, in metres per
/// second: the arm gives way.
const BREAKS_FROM_M_S: f64 = 1.5;
/// How hard the blow is that breaks it, in joules.
const BREAK_J: f64 = 2_000.0;
/// How heavy the arm is for its size, in kilograms per cubic metre, and how much of a
/// vehicle's speed a piece takes along.
const DENSE_KG_M3: f32 = 240.0;
const TAKES_SHARE: f32 = 0.7;
/// The colours of the two pieces it breaks into, linear.
const PIECE_COLORS: [[f32; 4]; 2] = [[0.7, 0.04, 0.03, 1.0], [0.88, 0.88, 0.85, 1.0]];
const SECONDS_PER_HOUR: f64 = 3_600.0;

/// One arm.
struct Arm {
    /// The foot of its box.
    place: Geodetic,
    /// The compass direction of whoever drives in, in radians.
    heading_rad: f64,
    long_m: f64,
    /// How far up it is, 0 to 1.
    up: f64,
    /// How long nobody has been at it, in seconds.
    alone_s: f64,
    /// When it broke off, in seconds of the world, if it did.
    broke_s: Option<f64>,
    shown: Option<Shown>,
}

struct Shown {
    post: Entity,
    /// Nothing once it has broken off.
    arm: Option<Entity>,
    body: Option<BodyId>,
}

/// How a vehicle is to an arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Comes {
    /// Far off, or beside it.
    Elsewhere,
    /// Up to it, or under it.
    Near,
    /// Through it while it is down.
    Through,
}

/// Every arm that is known of.
pub(super) struct Arms {
    rules: ArmRules,
    by_tile: BTreeMap<TileId, Vec<Arm>>,
    watch: ArmWatch,
}

/// What there has been of arms in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ArmWatch {
    /// How many there are in the tiles that are here.
    pub known: usize,
    /// How many of them are up now.
    pub up: usize,
    /// How often one has gone up for somebody.
    pub opened: u32,
    /// How many have been broken off.
    pub broken: u32,
}

impl Arm {
    fn new(gate: &ow_built::CarParkGate) -> Self {
        Self {
            place: Geodetic::from_degrees(
                gate.point.latitude_deg,
                gate.point.longitude_deg,
                f64::from(gate.base_m),
            ),
            heading_rad: gate.heading_rad,
            long_m: gate.arm_m,
            up: 0.0,
            alone_s: f64::MAX,
            broke_s: None,
            shown: None,
        }
    }

    /// Where its box stands and how that is turned.
    fn stands(&self) -> Transform {
        car_transform(self.place, self.heading_rad, 0.0)
    }

    /// Where the arm turns and how it is turned.
    fn turned(&self) -> Transform {
        let over = Geodetic {
            height_m: self.place.height_m + TURNS_AT_M,
            ..self.place
        };
        let mut transform = car_transform(over, self.heading_rad, 0.0);
        let turned = Quat::from_rotation_z((-UP_RAD * self.up) as f32);
        transform.rotation = transform.rotation * turned;
        transform
    }

    /// How a vehicle is to it, which will have gone on for `dt` seconds.
    fn meets(&self, vehicle: &Oncoming, opens_within_m: f64, dt: f64) -> Comes {
        let stands = self.stands();
        let own = stands.rotation.inverse();
        let at = own.rotate((vehicle.middle - stands.translation).as_vec3());
        let goes = own.rotate(vehicle.velocity);
        let half_m = f64::from(vehicle.half_m.1);
        // How far before or behind the arm its middle is, and how far to the left of the box.
        let (ahead_m, left_m) = (f64::from(-at.z) - ARM_AHEAD_M, f64::from(-at.x));
        let is_across = (-ASIDE_M..self.long_m + ASIDE_M).contains(&left_m);
        if !is_across || f64::from(at.y).abs() > LEVEL_M {
            return Comes::Elsewhere;
        }
        let gap_m = ahead_m.abs() - half_m;
        let nears_m_s = f64::from(goes.z) * ahead_m.signum();
        if gap_m < nears_m_s.max(0.0) * dt && f64::from(goes.z).abs() >= BREAKS_FROM_M_S {
            return Comes::Through;
        }
        if gap_m < KEEPS_UP_M || (gap_m < opens_within_m && nears_m_s > 0.2) {
            Comes::Near
        } else {
            Comes::Elsewhere
        }
    }

    /// Goes up or down for `dt` seconds. Returns whether it has just begun to go up.
    fn step(&mut self, is_wanted: bool, rules: &ArmRules, dt: f64) -> bool {
        self.alone_s = if is_wanted { 0.0 } else { self.alone_s + dt };
        let goes_up = self.alone_s < rules.stays_s.max(0.0);
        let begins = goes_up && self.up <= 0.0;
        let by = dt / rules.takes_s.max(0.1);
        self.up = (self.up + if goes_up { by } else { -by }).clamp(0.0, 1.0);
        begins
    }

    fn put_up(&mut self, world: &mut World, physics: &mut dyn PhysicsPort) {
        let stands = self.stands();
        let half_m = BOX_M * 0.5;
        let mut middle = stands;
        middle.translation += stands
            .rotation
            .rotate(Vec3::new(0.0, half_m.y, 0.0))
            .as_dvec3();
        let (post, _) = spawn_replicated(
            world,
            middle,
            Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: BOX_M,
                color: BOX_COLOR,
            },
        );
        let arm = self.broke_s.is_none().then(|| {
            let look = Appearance::Figure {
                kind: StandIn::CrossingArm,
                size: Vec3::new(self.long_m as f32, ARM_THICK_M.0, ARM_THICK_M.1),
                color: [0.8, 0.8, 0.8, 1.0],
                ground_drop: 0.0,
                dents: Dents::NONE,
            };
            spawn_replicated(world, self.turned(), look).0
        });
        let body = physics
            .capabilities()
            .collisions
            .then(|| physics.create_body(BodyDesc::new(BodyKind::Static, middle)))
            .and_then(Result::ok);
        if let Some(body) = body {
            let shape = Shape::Cuboid {
                half_extents_m: half_m,
            };
            let _ = physics.add_collider(body, ColliderDesc::new(shape));
        }
        self.shown = Some(Shown { post, arm, body });
    }

    fn take_down(&mut self, world: &mut World, physics: &mut dyn PhysicsPort) {
        let Some(shown) = self.shown.take() else {
            return;
        };
        world.despawn(shown.post);
        if let Some(arm) = shown.arm {
            world.despawn(arm);
        }
        if let Some(body) = shown.body {
            let _ = physics.remove_body(body);
        }
    }

    /// The two pieces it breaks into: where the middle of each is, and how long.
    fn pieces(&self) -> [(Transform, f32); 2] {
        let turned = self.turned();
        let long_m = self.long_m as f32 * 0.5;
        [0.5, 1.5].map(|half: f32| {
            let middle = Vec3::new(-long_m * half, 0.0, -ARM_AHEAD_M as f32);
            let at = turned.translation + turned.rotation.rotate(middle).as_dvec3();
            let place = Transform::from_translation(at).with_rotation(turned.rotation);
            (place, long_m * 0.98)
        })
    }
}

impl Arms {
    pub(super) fn new(rules: ArmRules) -> Self {
        Self {
            rules,
            by_tile: BTreeMap::new(),
            watch: ArmWatch::default(),
        }
    }

    /// Learns of the arms in the tiles that are here, and forgets those of tiles that have gone.
    fn settle<'a>(
        &mut self,
        tiles: impl Iterator<Item = (&'a BuiltTile, &'a BuiltWork)> + Clone,
        world: &mut World,
        physics: &mut dyn PhysicsPort,
    ) {
        let here: BTreeSet<TileId> = tiles.clone().map(|(tile, _)| tile.id).collect();
        self.by_tile.retain(|tile, arms| {
            let stays = here.contains(tile);
            if !stays {
                arms.iter_mut()
                    .for_each(|arm| arm.take_down(world, physics));
            }
            stays
        });
        for (tile, work) in tiles {
            self.by_tile
                .entry(tile.id)
                .or_insert_with(|| work.gates_of(tile).iter().map(Arm::new).collect());
        }
        self.watch.known = self.by_tile.values().map(Vec::len).sum();
    }
}

impl PlayServer {
    /// The vehicles somebody is in, moving or not.
    fn driven(&self, physics: &dyn PhysicsPort) -> Vec<Oncoming> {
        let all = self.every_vehicle(physics);
        all.filter(|vehicle| vehicle.in_traffic || vehicle.by.is_some())
            .collect()
    }

    /// Raises and lowers the arms of car parks, breaks those that are driven through, and puts
    /// up the ones near players.
    pub(super) fn step_car_park_arms(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let rules = self.car_park_arms.rules;
        if rules.arms < 0.5 {
            return;
        }
        let physics = context.ports.physics.as_mut();
        if context.clock.tick().0.is_multiple_of(LOOKED_AT_EVERY_TICKS) {
            let tiles: Vec<(&BuiltTile, &BuiltWork)> = self.ground.built_worked().collect();
            let tiles = tiles.iter().copied();
            self.car_park_arms.settle(tiles, context.world, physics);
        }
        if self.car_park_arms.watch.known == 0 {
            return;
        }
        let watchers = self.watchers();
        let vehicles = self.driven(physics);
        let seconds = context.clock.simulated_seconds();
        let mut broken: Vec<([(Transform, f32); 2], Vec3)> = Vec::new();
        let mut up = 0;
        for arm in self.car_park_arms.by_tile.values_mut().flatten() {
            let at = arm.place.to_ecef();
            let away_m = watchers
                .iter()
                .map(|eye| eye.distance(at))
                .fold(f64::MAX, f64::min);
            if arm.shown.is_some() && away_m > SHOWN_WITHIN_M.1 {
                arm.take_down(context.world, physics);
            }
            if arm.shown.is_none() {
                let mended_s = rules.mended_after_h * SECONDS_PER_HOUR;
                arm.broke_s = arm.broke_s.filter(|broke_s| seconds - broke_s < mended_s);
                if away_m >= SHOWN_WITHIN_M.0 {
                    continue;
                }
                let (latitude_rad, longitude_rad) =
                    (arm.place.latitude_rad, arm.place.longitude_rad);
                let on_m = self
                    .ground
                    .surface_m(latitude_rad, longitude_rad, arm.place.height_m);
                arm.place.height_m = on_m.map_or(arm.place.height_m, |on_m| on_m - SUNK_M);
                arm.put_up(context.world, physics);
            }
            let near = vehicles.iter().filter(|vehicle| {
                vehicle.middle.distance(at) < rules.opens_within_m + arm.long_m + KEEPS_UP_M + 6.0
            });
            let met: Vec<(Comes, Vec3)> = near
                .map(|vehicle| {
                    (
                        arm.meets(vehicle, rules.opens_within_m, dt),
                        vehicle.velocity,
                    )
                })
                .collect();
            let was = arm.up;
            let is_wanted = met.iter().any(|(comes, _)| *comes != Comes::Elsewhere);
            let begins = arm.step(is_wanted, &rules, dt);
            up += usize::from(arm.up > 0.0);
            let Some(entity) = arm.shown.as_ref().and_then(|shown| shown.arm) else {
                continue;
            };
            self.car_park_arms.watch.opened += u32::from(begins);
            let through = met.iter().find(|(comes, _)| *comes == Comes::Through);
            if let Some((_, velocity)) = through.filter(|_| was < OVERHEAD_FROM) {
                broken.push((arm.pieces(), *velocity));
                arm.broke_s = Some(seconds);
                context.world.despawn(entity);
                if let Some(shown) = &mut arm.shown {
                    shown.arm = None;
                }
                continue;
            }
            if arm.up != was
                && let Some(transform) = context.world.get_mut::<Transform>(entity)
            {
                *transform = arm.turned();
            }
        }
        self.car_park_arms.watch.up = up;
        self.car_park_arms.watch.broken += broken.len() as u32;
        for (pieces, velocity) in broken {
            self.break_arm(pieces, velocity, context);
        }
        context.world.insert_resource(self.car_park_arms.watch);
    }

    /// Has the pieces of an arm fly off as a vehicle goes through it.
    fn break_arm(
        &mut self,
        pieces: [(Transform, f32); 2],
        velocity: Vec3,
        context: &mut ServerContext<'_>,
    ) {
        let at = pieces[0].0.translation;
        self.noise
            .make(NoiseKind::Broke(Material::Wood), at, BREAK_J);
        let place = Geodetic::from_ecef(at);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "the arm of a car park breaks off at {:.5}, {:.5}",
                place.latitude_rad.to_degrees(),
                place.longitude_rad.to_degrees()
            ),
        );
        let up = at.normalize_or(DVec3::Y).as_vec3();
        for ((place, long_m), color) in pieces.into_iter().zip(PIECE_COLORS) {
            let size = Vec3::new(long_m, ARM_THICK_M.0, ARM_THICK_M.1);
            self.damage.throw(
                context,
                place,
                Shape::Cuboid {
                    half_extents_m: size * 0.5,
                },
                (PrimitiveShape::Cuboid, size, color),
                (Material::Wood, DENSE_KG_M3),
                velocity * TAKES_SHARE + up * 2.0,
                up * 3.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm() -> Arm {
        Arm::new(&ow_built::CarParkGate {
            point: ow_built::GeoPoint::new(-118.49, 34.01),
            base_m: 20.0,
            heading_rad: 0.7,
            arm_m: 4.4,
        })
    }

    /// A car so far before the arm, and so far to the left of its box, in metres, at so many
    /// metres per second.
    fn car(arm: &Arm, before_m: f32, left_m: f32, speed_m_s: f32) -> Oncoming {
        let stands = arm.stands();
        let own = Vec3::new(-left_m, 0.6, before_m - ARM_AHEAD_M as f32);
        Oncoming {
            by: None,
            name: "a car",
            in_traffic: true,
            middle: stands.translation + stands.rotation.rotate(own).as_dvec3(),
            rotation: stands.rotation,
            velocity: stands.rotation.rotate(Vec3::new(0.0, 0.0, -speed_m_s)),
            half_m: (0.9, 2.2),
        }
    }

    const DT: f64 = 1.0 / 60.0;

    /// Drives up to the arm from 20 m off and through it at one speed. Returns whether the car
    /// met it while it was down, and how far up the arm is some seconds after.
    fn drives(speed_m_s: f32) -> (bool, f64) {
        let (mut arm, rules) = (arm(), ArmRules::default());
        let mut hit = false;
        let mut before_m = 20.0;
        for _ in 0..2_400 {
            let meets = arm.meets(
                &car(&arm, before_m, 2.3, speed_m_s),
                rules.opens_within_m,
                DT,
            );
            hit |= meets == Comes::Through && arm.up < OVERHEAD_FROM;
            arm.step(meets != Comes::Elsewhere, &rules, DT);
            before_m -= speed_m_s * DT as f32;
        }
        (hit, arm.up)
    }

    #[test]
    fn an_arm_goes_up_for_a_car_that_comes_slowly_and_is_down_again_after() {
        assert_eq!(drives(3.0), (false, 0.0));
        assert_eq!(drives(6.0), (false, 0.0));
    }

    #[test]
    fn whoever_races_at_it_meets_it_while_it_is_down() {
        assert!(drives(22.0).0);
    }

    #[test]
    fn a_car_beside_the_way_or_that_drives_off_does_not_open_it() {
        let arm = arm();
        let meets = |car: &Oncoming| arm.meets(car, 11.0, DT);
        assert_eq!(meets(&car(&arm, 6.0, 7.5, 3.0)), Comes::Elsewhere);
        assert_eq!(meets(&car(&arm, 8.0, 2.0, -3.0)), Comes::Elsewhere);
        assert_eq!(meets(&car(&arm, 8.0, 2.0, 3.0)), Comes::Near);
        // From the other side it opens as well.
        assert_eq!(meets(&car(&arm, -8.0, 2.0, -3.0)), Comes::Near);
        assert_eq!(meets(&car(&arm, 1.0, 2.0, 0.0)), Comes::Near);
    }

    #[test]
    fn the_pieces_lie_end_to_end_where_the_arm_was() {
        let arm = arm();
        let [near, far] = arm.pieces();
        let box_at = arm.stands().translation;
        assert!(near.0.translation.distance(box_at) < far.0.translation.distance(box_at));
        let apart_m = near.0.translation.distance(far.0.translation);
        assert!((apart_m - arm.long_m * 0.5).abs() < 1e-3);
    }
}
