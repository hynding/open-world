//! Holes knocked in the walls of buildings.
//!
//! A car that drives into a wall strikes it with the energy of its speed
//! toward the wall. A wall of a small pitched-roof house is timber and
//! gives way to a car at speed; the wall of anything larger is masonry
//! and takes a good deal more. A section that gives way is written in
//! the [`DamageBook`](ow_destruction::DamageBook) and comes down as
//! rubble outside the hole. The wall stays solid to whatever runs into
//! it afterwards: the rubble is taken to block the gap, until so much of the
//! wall is gone that what stood on it comes down too (see `collapse`).

use super::PlayServer;
use super::collapse::holds_a_wing;
use super::damage::Damage;
use crate::ServerContext;
use ow_built::{Building, BuiltTile, GeoPoint, Roof, WALL_SECTIONS, breach_of, wall_section_near};
use ow_destruction::{
    Condition, Material, ObjectKey, ObjectKind, damage_from, fracture, impact_energy_j,
};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_physics::Shape;
use ow_port_telemetry::Severity;
use ow_session::PrimitiveShape;
use ow_sound::NoiseKind;
use std::collections::BTreeSet;

/// Buildings whose first corner is this near a car are watched for a
/// blow from it, in metres.
const WATCH_WITHIN_M: f64 = 150.0;
/// How near the front of a car must come to a wall to strike it, in
/// metres, over what it covers in a tick.
const STRIKE_MARGIN_M: f64 = 0.45;
/// A car this far from a wall it struck has left it and may strike it
/// again, in metres.
const LEFT_BEYOND_M: f64 = 2.5;
/// A building no taller than this with a pitched roof is taken to be a
/// timber house, in metres.
const TIMBER_UP_TO_M: f32 = 8.0;
/// The thickness of a timber wall and of a masonry one, in metres.
const WALL_THICKNESS_M: (f64, f64) = (0.15, 0.2);
/// How many pieces a knocked-out section comes down in at most.
const MOST_RUBBLE: usize = 8;
/// How far outside the wall the rubble starts, in metres.
const RUBBLE_OUT_M: f64 = 0.4;
/// How fast the rubble is thrown back out and up, in metres per second.
const RUBBLE_THROW_M_S: (f32, f32) = (1.5, 1.5);
/// A blow that takes less than this share of a section's strength is
/// not worth a line in the log.
const WORTH_TELLING: f64 = 0.25;
/// The share of its strength that a building with no wall left still has while it stands, 0
/// to 1.
pub(super) const HOLED_KEEPS: f32 = 0.05;
/// Mixed into a section's place to seed how it breaks.
const BREACH_SALT: u64 = 0x0062_7265_6163_6865;

/// A building: its tile and its place in the tile's list of buildings.
pub(super) type BuildingKey = (TileId, u32);

/// The walls near the cars and what has been done to them.
#[derive(Default)]
pub(super) struct Walls {
    /// The buildings near each car, looked over every so often.
    near: Vec<Vec<BuildingKey>>,
    /// The cars that are against a building: a car strikes once each
    /// time it arrives, not once a tick.
    against: BTreeSet<(usize, BuildingKey)>,
    /// How many wall sections have been knocked out in this session.
    pub(super) breached: u32,
}

/// What a building's walls are taken to be made of, and how thick they
/// are in metres.
pub(super) fn wall_of(building: &Building) -> (Material, f64) {
    let pitched = matches!(building.roof, Roof::Gabled | Roof::Hipped);
    if pitched && building.height_m <= TIMBER_UP_TO_M {
        (Material::Wood, WALL_THICKNESS_M.0)
    } else {
        (Material::Masonry, WALL_THICKNESS_M.1)
    }
}

/// A colour stored as sRGB as the linear colour a renderer lights.
fn lit(color: [u8; 3]) -> [f32; 4] {
    let channel = |value: u8| (f32::from(value) / 255.0).powf(2.2);
    [channel(color[0]), channel(color[1]), channel(color[2]), 1.0]
}

impl Walls {
    /// Looks over which buildings are near each car.
    pub(super) fn look(&mut self, cars: &[Geodetic], tiles: &[&BuiltTile]) {
        self.near.resize(cars.len(), Vec::new());
        for (near, car) in self.near.iter_mut().zip(cars) {
            near.clear();
            let reach_rad = WATCH_WITHIN_M / super::EARTH_RADIUS_M;
            let narrow = car.latitude_rad.cos().max(0.01);
            for tile in tiles {
                let wide = tile.id.bounds().expanded(reach_rad / narrow);
                if !wide.contains(car.latitude_rad, car.longitude_rad) {
                    continue;
                }
                for (index, building) in tile.buildings.iter().enumerate() {
                    let Some(first) = building.footprint.first() else {
                        continue;
                    };
                    let north = (first.latitude_deg.to_radians() - car.latitude_rad).abs();
                    let east =
                        (first.longitude_deg.to_radians() - car.longitude_rad).abs() * narrow;
                    if north < reach_rad && east < reach_rad {
                        near.push((tile.id, index as u32));
                    }
                }
            }
        }
    }
}

/// A car on the move: its number, where its middle is, and how fast it
/// is going, in metres per second in the world's frame.
pub(super) struct Moving {
    pub(super) car: usize,
    pub(super) middle: DVec3,
    pub(super) velocity: Vec3,
}

impl PlayServer {
    /// Blows from the cars on the walls near them.
    pub(super) fn step_walls(
        &mut self,
        dt: f64,
        moving: &[Moving],
        context: &mut ServerContext<'_>,
    ) {
        for car in moving {
            let Some(made) = self.cars.get(car.car).map(|unit| unit.made) else {
                continue;
            };
            let (half_long, car_mass_kg) = (made.length_m * 0.5, made.mass_kg);
            let speed = f64::from(car.velocity.length());
            let Some(near) = self.damage.walls.near.get(car.car) else {
                continue;
            };
            let frame = LocalFrame::at_ecef(car.middle);
            let flat = frame.direction_to_local(car.velocity.as_dvec3());
            // East and north, in metres per second.
            let (east, north) = (flat.x, -flat.z);
            let along = east.hypot(north);
            let front = if along > 1e-3 {
                frame.to_world(DVec3::new(
                    east / along * half_long,
                    0.0,
                    -north / along * half_long,
                ))
            } else {
                car.middle
            };
            let at = Geodetic::from_ecef(front);
            let point = GeoPoint::new(at.longitude_rad.to_degrees(), at.latitude_rad.to_degrees());
            // The nearest wall of the buildings being watched.
            let mut nearest: Option<(BuildingKey, u32, f64)> = None;
            for key in near {
                let Some(building) = self
                    .ground
                    .built_tiles()
                    .find(|tile| tile.id == key.0)
                    .and_then(|tile| tile.buildings.get(key.1 as usize))
                else {
                    continue;
                };
                // A car over the roof or under the foundations is not at
                // the wall.
                let above = at.height_m - f64::from(building.base_m);
                if above < -2.0 || above > f64::from(building.height_m) {
                    continue;
                }
                if let Some((section, away)) = wall_section_near(building, point)
                    && nearest.is_none_or(|(_, _, least)| away < least)
                {
                    nearest = Some((*key, section, away));
                }
            }
            let index = car.car;
            self.damage.walls.against.retain(|(against, key)| {
                *against != index
                    || nearest.is_some_and(|(near, _, away)| near == *key && away < LEFT_BEYOND_M)
            });
            let Some((key, section, away)) = nearest else {
                continue;
            };
            if away > STRIKE_MARGIN_M + speed * dt
                || !self.damage.walls.against.insert((index, key))
            {
                continue;
            }
            let Some(building) = self
                .ground
                .built_tiles()
                .find(|tile| tile.id == key.0)
                .and_then(|tile| tile.buildings.get(key.1 as usize))
                .cloned()
            else {
                continue;
            };
            let Some(hole) = breach_of(&building, section) else {
                continue;
            };
            // Only the speed toward the wall counts: a car scraping
            // along a wall does not go through it.
            let (in_east, in_north) = (hole.inward_rad.sin(), hole.inward_rad.cos());
            let closing = east * in_east + north * in_north;
            let (material, thickness_m) = wall_of(&building);
            let mass_kg = hole.width_m * hole.height_m * thickness_m * material.density_kg_m3();
            let share = damage_from(
                impact_energy_j(car_mass_kg, closing.max(0.0)),
                closing.max(0.0),
                material,
                mass_kg,
                &self.damage.rules,
            );
            if share < WORTH_TELLING {
                continue;
            }
            let object = ObjectKey::new(ObjectKind::Building, key.1);
            if self
                .damage
                .book
                .condition(key.0, object)
                .wall_is_lost(section)
            {
                continue;
            }
            if share < 1.0 {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!("a car at {closing:.0} m/s struck the wall of a building, which held"),
                );
                continue;
            }
            self.bring_down(context, key, &building, section, true);
            let made_of = match material {
                Material::Wood => "timber",
                _ => "masonry",
            };
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!(
                    "a car at {closing:.0} m/s broke through the {made_of} wall of a building; \
                     {} holes knocked in walls in this session",
                    self.damage.walls.breached
                ),
            );
        }
    }
}

impl PlayServer {
    /// Brings a section of a building's wall down: writes it in the
    /// book and, when `rubble` is set, throws the pieces out in front of
    /// the hole. Returns false when the section was down already or the
    /// building has no such wall. What stood on it is seen to a moment later.
    pub(super) fn bring_down(
        &mut self,
        context: &mut ServerContext<'_>,
        key: BuildingKey,
        building: &Building,
        section: u32,
        rubble: bool,
    ) -> bool {
        let is_new = self.lose_section(context, key, building, section, rubble);
        if is_new {
            self.damage.walls.breached += 1;
            self.strain(key, context.clock.simulated_seconds());
            self.creak(key);
            self.burglar_alarm(key, context);
        }
        is_new
    }

    /// Takes a section out of a wall, whatever took it.
    pub(super) fn lose_section(
        &mut self,
        context: &mut ServerContext<'_>,
        key: BuildingKey,
        building: &Building,
        section: u32,
        rubble: bool,
    ) -> bool {
        let Some(hole) = breach_of(building, section) else {
            return false;
        };
        let object = ObjectKey::new(ObjectKind::Building, key.1);
        let mut condition: Condition = self.damage.book.condition(key.0, object);
        let is_gone = condition.wall_is_lost(section) || condition.is_destroyed();
        // A wing with none of its walls left is down, which is for `collapse` to see to.
        if is_gone || holds_a_wing(building, condition.lost_walls as u32, section) {
            return false;
        }
        condition.lose_wall(section);
        condition.hit(1.0 / f64::from(WALL_SECTIONS));
        // Holes alone do not make a heap of it.
        condition.integrity = condition.integrity.max(HOLED_KEEPS);
        self.damage.book.set(key.0, object, condition);
        if rubble {
            // What it falls with, from half its height.
            let (material, thickness_m) = wall_of(building);
            let mass_kg = hole.width_m * hole.height_m * thickness_m * material.density_kg_m3();
            let foot = Geodetic::from_degrees(
                hole.point.latitude_deg,
                hole.point.longitude_deg,
                f64::from(hole.base_m),
            );
            self.noise.make(
                NoiseKind::Broke(material),
                foot.to_ecef(),
                mass_kg * self.nature().gravity_m_s2 * hole.height_m * 0.5,
            );
            let from = (RUBBLE_OUT_M, MOST_RUBBLE);
            self.throw_rubble(context, key, building, section, from);
        }
        true
    }

    /// Throws a section of a building's wall out as rubble that starts so many metres before it,
    /// in so many pieces at most.
    pub(super) fn throw_rubble(
        &mut self,
        context: &mut ServerContext<'_>,
        key: BuildingKey,
        building: &Building,
        section: u32,
        (out_m, most): (f64, usize),
    ) {
        let Some(hole) = breach_of(building, section) else {
            return;
        };
        let (in_east, in_north) = (hole.inward_rad.sin(), hole.inward_rad.cos());
        let (material, thickness_m) = wall_of(building);
        let foot = Geodetic::from_degrees(
            hole.point.latitude_deg,
            hole.point.longitude_deg,
            f64::from(hole.base_m),
        );
        let wall_frame = LocalFrame::at(foot);
        // Turned so that the pieces' width runs along the wall.
        let turn = Quat::from_rotation_y(-hole.inward_rad as f32);
        let rotation = wall_frame.orientation().as_quat() * turn;
        let outward = DVec3::new(-in_east, 0.0, in_north);
        let throw = wall_frame.direction_to_world(outward).as_vec3() * RUBBLE_THROW_M_S.0
            + wall_frame.up.as_vec3() * RUBBLE_THROW_M_S.1;
        let size = Vec3::new(
            hole.width_m as f32,
            hole.height_m as f32,
            thickness_m as f32,
        );
        let seed = BREACH_SALT
            ^ (u64::from(key.0.x) << 32 | u64::from(key.0.y))
            ^ u64::from(key.1).wrapping_mul(0x9e37_79b9_7f4a_7c15)
            ^ u64::from(section);
        let color = lit(building.wall_color);
        for piece in fracture(size, material, seed, most) {
            let offset = turn * piece.centre;
            let middle = wall_frame.to_world(
                DVec3::new(
                    f64::from(offset.x),
                    hole.height_m * 0.5 + f64::from(offset.y),
                    f64::from(offset.z),
                ) + outward * out_m,
            );
            self.damage.throw(
                context,
                Transform::from_translation(middle).with_rotation(rotation),
                Shape::Cuboid {
                    half_extents_m: piece.size * 0.5,
                },
                (PrimitiveShape::Cuboid, piece.size, color),
                (material, material.density_kg_m3() as f32),
                throw,
                Vec3::ZERO,
            );
        }
    }
}

impl Damage {
    /// How many wall sections have been knocked out in this session.
    pub(super) fn breached(&self) -> u32 {
        self.walls.breached
    }
}
