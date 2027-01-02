//! Which thing somebody looks at.
//!
//! A ray goes out from where they look. Whatever is shown to clients is met as the box it is
//! drawn in; buildings as their outlines, trees as a trunk and a crown, and what stands in the
//! streets as the room it takes up. The nearest counts, unless the ground or a wall is before
//! it. Nothing is kept from one look to the next, so nobody pays for it who does not look.

use super::{subject_of_tile, tile_of};
use crate::ServerContext;
use crate::play::server::PlayServer;
use crate::play::server::damage::Damage;
use crate::play::server::inspect::tell::outline_of;
use crate::play::server::town::inside;
use ow_built::{Building, trunk_of};
use ow_destruction::{ObjectKey, ObjectKind};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inspect::{Subject, TileAt};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_session::{Appearance, Replicated};
use std::collections::BTreeMap;

/// How much larger a thing is to whoever points at it, for every metre it is away.
const EASIER_PER_M: f64 = 0.006;
/// How high the heap of a fallen building is, in metres.
const HEAP_M: f64 = 2.0;
/// How much nearer than a thing a wall or the ground has to be to hide it, in metres: what is
/// solid is not quite as what is drawn.
const HIDES_FROM_M: f64 = 1.2;
/// How far apart the ground is looked at along a ray where nothing solid is known, in metres.
const GROUND_LOOK_M: f64 = 1.0;
/// How much before a player a thing may be for them to look at it, in metres.
const BEFORE_PLAYER_M: f64 = 0.4;
/// The metres in a degree of latitude, a little less than there are.
const LEAST_M_PER_DEGREE: f64 = 110_000.0;

/// A box that stands upright in the frame of a ray.
pub(in crate::play::server) struct Solid {
    /// Its middle.
    pub(in crate::play::server) middle: DVec3,
    /// How it is turned, in radians clockwise from north.
    pub(in crate::play::server) heading_rad: f64,
    /// Half its width, height and depth, in metres.
    pub(in crate::play::server) half_m: DVec3,
}

/// The way somebody looks, in a level frame at their eye.
pub(in crate::play::server) struct Ray {
    frame: LocalFrame,
    eye: Geodetic,
    /// Which way, one metre long: east, up and south.
    along: DVec3,
    /// From where to where along it things count, in metres.
    from_m: f64,
    to_m: f64,
}

/// Where a ray from the middle of a frame is inside a box round that middle, in metres along
/// it, if it is.
fn meets(origin: DVec3, along: DVec3, half_m: DVec3) -> Option<(f64, f64)> {
    let mut within = (f64::NEG_INFINITY, f64::INFINITY);
    for axis in 0..3 {
        let (from, way, half) = (
            origin.to_array()[axis],
            along.to_array()[axis],
            half_m.to_array()[axis],
        );
        if way.abs() < 1e-9 {
            if from.abs() > half {
                return None;
            }
            continue;
        }
        let (one, other) = ((-half - from) / way, (half - from) / way);
        within.0 = within.0.max(one.min(other));
        within.1 = within.1.min(one.max(other));
    }
    (within.0 <= within.1).then_some(within)
}

impl Ray {
    pub(super) fn new(eye: DVec3, along: Vec3, from_m: f64, to_m: f64) -> Option<Self> {
        let frame = LocalFrame::at_ecef(eye);
        let along = along.as_dvec3();
        let is_usable = eye.is_finite() && along.is_finite() && along.length() > 1e-6;
        is_usable.then(|| Self {
            along: frame.direction_to_local(along.normalize_or(DVec3::X)),
            eye: Geodetic::from_ecef(eye),
            frame,
            from_m,
            to_m,
        })
    }

    /// A place in Earth-centred metres in the frame of the ray.
    pub(in crate::play::server) fn local(&self, at: DVec3) -> DVec3 {
        self.frame.to_local(at)
    }

    /// Whether something within so many metres of a place can be met at all.
    fn comes_by(&self, at: DVec3, radius_m: f64) -> bool {
        let along_m = at.dot(self.along);
        let aside = at - self.along * along_m;
        along_m > -radius_m
            && along_m < self.to_m + radius_m
            && aside.length_squared() <= radius_m * radius_m
    }

    /// The first of two distances that counts.
    fn first(&self, (enters, leaves): (f64, f64)) -> Option<f64> {
        if leaves < self.from_m || enters > self.to_m {
            return None;
        }
        Some(enters.max(self.from_m))
    }

    /// How far along it an upright box is met, in metres.
    pub(in crate::play::server) fn meets_box(&self, solid: &Solid) -> Option<f64> {
        let radius_m = solid.half_m.length();
        if !self.comes_by(solid.middle, radius_m) {
            return None;
        }
        let (sin, cos) = solid.heading_rad.sin_cos();
        // East and south as right and back of whoever faces so.
        let turned = |v: DVec3| DVec3::new(v.x * cos + v.z * sin, v.y, v.z * cos - v.x * sin);
        self.first(meets(
            turned(-solid.middle),
            turned(self.along),
            solid.half_m,
        )?)
    }

    /// How far along it an upright egg round a place is met, in metres.
    fn meets_egg(&self, middle: DVec3, (wide_m, high_m): (f64, f64)) -> Option<f64> {
        if wide_m <= 0.0 || high_m <= 0.0 || !self.comes_by(middle, wide_m.max(high_m)) {
            return None;
        }
        let round = |v: DVec3| DVec3::new(v.x / wide_m, v.y / high_m, v.z / wide_m);
        let (from, way) = (round(-middle), round(self.along));
        let (a, b) = (way.length_squared(), from.dot(way));
        let under = b * b - a * (from.length_squared() - 1.0);
        let root = (under >= 0.0).then(|| under.sqrt())?;
        self.first(((-b - root) / a, (-b + root) / a))
    }

    /// How far along it the walls or the roof over an outline are met that go from one height
    /// to another, in metres over the ellipsoid. The outline is in metres east and north of
    /// the eye.
    fn meets_walls(&self, outline: &[(f64, f64)], low_m: f64, high_m: f64) -> Option<f64> {
        let (low_m, high_m) = (low_m - self.eye.height_m, high_m - self.eye.height_m);
        let (east, north, up) = (self.along.x, -self.along.z, self.along.y);
        let mut nearest: Option<f64> = None;
        let mut take = |along_m: f64| {
            let counts = (self.from_m..=self.to_m).contains(&along_m);
            if counts && nearest.is_none_or(|nearest| along_m < nearest) {
                nearest = Some(along_m);
            }
        };
        let ends = outline.iter().copied().cycle().skip(1);
        for (one, other) in outline.iter().copied().zip(ends) {
            let side = (other.0 - one.0, other.1 - one.1);
            let across = east * side.1 - north * side.0;
            if across.abs() < 1e-9 {
                continue;
            }
            let along_m = (one.0 * side.1 - one.1 * side.0) / across;
            let share = (one.0 * north - one.1 * east) / across;
            if (0.0..=1.0).contains(&share) && (low_m..=high_m).contains(&(up * along_m)) {
                take(along_m);
            }
        }
        if up < -1e-9 {
            let along_m = high_m / up;
            if inside(outline, (east * along_m, north * along_m)) {
                take(along_m);
            }
        }
        nearest
    }
}

/// The nearest thing found so far, and how far along the ray it is, in metres.
#[derive(Default)]
struct Nearest(Option<(f64, Subject)>);

impl Nearest {
    fn take(&mut self, at_m: Option<f64>, subject: impl FnOnce() -> Option<Subject>) {
        let Some(at_m) = at_m else {
            return;
        };
        if self.0.is_none_or(|(nearest_m, _)| at_m < nearest_m)
            && let Some(subject) = subject()
        {
            self.0 = Some((at_m, subject));
        }
    }
}

impl PlayServer {
    /// What a player looks at from `eye`, in Earth-centred metres, along a way one metre long,
    /// within so many metres of themselves.
    pub(super) fn aimed_at(
        &self,
        peer: PeerId,
        (eye, along): (DVec3, Vec3),
        reach_m: f64,
        context: &ServerContext<'_>,
    ) -> Option<Subject> {
        let player = self.players.get(&peer)?;
        let to_player = player.place.to_ecef() - eye;
        // A camera stands behind them: what is between it and them they do not look at.
        let past_m = to_player.dot(along.as_dvec3()).max(0.0);
        let from_m = (past_m - BEFORE_PLAYER_M).max(0.0);
        let ray = Ray::new(eye, along, from_m, past_m + reach_m)?;

        let mut nearest = Nearest::default();
        self.meet_shown(peer, &ray, context, &mut nearest);
        self.meet_standing(&ray, &mut nearest);
        self.meet_buildings(&ray, &mut nearest);

        let from = eye + along.as_dvec3() * from_m;
        let most_m = nearest.0.map_or(ray.to_m, |(at_m, _)| at_m) - from_m;
        let physics = &context.ports.physics;
        let hit = physics.raycast(from, along, most_m.max(0.01), player.body);
        if let Some(hit) = hit
            && self.ground.is_fixed(hit.body)
            && nearest
                .0
                .is_none_or(|(at_m, _)| hit.distance_m + from_m < at_m - HIDES_FROM_M)
        {
            return Some(self.ground_at(hit.point));
        }
        if let Some((_, subject)) = nearest.0 {
            return Some(subject);
        }
        // Where the physics knows of nothing solid, the map does.
        let looks = (reach_m / GROUND_LOOK_M) as usize;
        (1..=looks)
            .map(|look| from + along.as_dvec3() * (look as f64 * GROUND_LOOK_M))
            .find(|at| {
                let at = Geodetic::from_ecef(*at);
                let ground_m = self.ground.height_m(at.latitude_rad, at.longitude_rad);
                let sea_m = self.tide_level_m();
                ground_m.is_some_and(|ground_m| at.height_m <= ground_m.max(sea_m))
            })
            .map(|at| self.ground_at(at))
    }

    /// A place on the ground, or the building it is in.
    fn ground_at(&self, at: DVec3) -> Subject {
        let place = Geodetic::from_ecef(at);
        let within = self.ground.built_tiles_near(place, 1.0).find_map(|tile| {
            let mut buildings = tile.buildings.iter().enumerate();
            let (index, _) = buildings.find(|(_, building)| {
                let low_m = f64::from(building.base_m);
                (low_m + 0.3..low_m + f64::from(building.height_m)).contains(&place.height_m)
                    && inside(&outline_of(building, place), (0.0, 0.0))
            })?;
            let index = index as u32;
            let stands = !self.ground.has_fallen(tile.id, index);
            stands.then(|| Subject::Building(tile_of(tile.id), index))
        });
        within.unwrap_or(Subject::Ground(
            place.latitude_deg(),
            place.longitude_deg(),
            place.height_m,
        ))
    }

    /// Everything that clients are shown.
    fn meet_shown(
        &self,
        peer: PeerId,
        ray: &Ray,
        context: &ServerContext<'_>,
        nearest: &mut Nearest,
    ) {
        let world = &*context.world;
        let own = self.players.get(&peer).map(|player| {
            let car = player.driving.and_then(|index| self.cars.get(index));
            let craft = player.riding.and_then(|index| self.crafts.get(index));
            let car = car.map(|unit| unit.entity);
            [Some(player.entity), car, craft.map(|unit| unit.entity)]
        });
        let own = own.unwrap_or_default();
        let mut found: Option<(f64, Entity)> = None;
        for (entity, transform, appearance) in world.iter2::<Transform, Appearance>() {
            let (size, drop_m) = match appearance {
                Appearance::Primitive { size, .. } => (*size, None),
                Appearance::Figure {
                    size, ground_drop, ..
                } => (*size, Some(*ground_drop)),
                _ => continue,
            };
            let at = ray.local(transform.translation);
            let half = size.as_dvec3() * 0.5;
            if !ray.comes_by(at, half.length() * 2.0 + 1.0)
                || own.contains(&Some(entity))
                || self.stage.is_marker(entity)
            {
                continue;
            }
            // A figure stands on what is so far below its balance point.
            let lift = drop_m.map_or(0.0, |drop_m| half.y - f64::from(drop_m));
            let back = transform.rotation.inverse();
            let turned = |v: DVec3| (back * v.as_vec3()).as_dvec3();
            let to_eye = ray.frame.origin - transform.translation;
            let origin = turned(to_eye) - DVec3::Y * lift;
            let way = turned(ray.frame.direction_to_world(ray.along));
            let easier = DVec3::splat(at.length() * EASIER_PER_M);
            // What somebody stands in, such as a tent, is not what they look at.
            let met = meets(origin, way, half + easier)
                .filter(|(enters, _)| *enters >= ray.from_m)
                .and_then(|met| ray.first(met));
            if let Some(met) = met
                && found.is_none_or(|(before, _)| met < before)
            {
                found = Some((met, entity));
            }
        }
        if let Some((at_m, entity)) = found {
            nearest.take(Some(at_m), || self.subject_of(entity, context));
        }
    }

    /// Which thing something clients are shown belongs to.
    pub(super) fn subject_of(
        &self,
        entity: Entity,
        context: &ServerContext<'_>,
    ) -> Option<Subject> {
        let id = context.world.get::<Replicated>(entity)?.id.0;
        let player = self.players.iter().find(|(_, it)| it.entity == entity);
        if let Some((peer, _)) = player {
            return Some(Subject::Player(peer.0));
        }
        if let Some((person, ..)) = self.townspeople().find(|it| it.1 == entity) {
            return Some(Subject::Person(person));
        }
        if let Some((car, ..)) = self.vehicles_in_traffic().find(|it| it.1 == entity) {
            return Some(Subject::Traffic(car));
        }
        if let Some((pet, ..)) = self.pets.about().find(|it| it.1 == entity) {
            return Some(Subject::Pet(pet));
        }
        let is_car = |unit: &crate::play::server::CarUnit| unit.entity == entity && !unit.gone;
        Some(if self.cars.iter().any(is_car) {
            Subject::Car(id)
        } else if self.crafts.iter().any(|unit| unit.entity == entity) {
            Subject::Craft(id)
        } else if self.wildlife.beasts().any(|it| it.0 == entity) {
            Subject::Animal(id)
        } else {
            Subject::Loose(id)
        })
    }

    /// Trees, and what stands along the streets.
    fn meet_standing(&self, ray: &Ray, nearest: &mut Nearest) {
        let (latitude, longitude) = (ray.eye.latitude_deg(), ray.eye.longitude_deg());
        let within = ray.to_m / LEAST_M_PER_DEGREE;
        let aside = within / ray.eye.latitude_rad.cos().max(0.01);
        let is_near = |point: ow_built::GeoPoint| {
            (point.latitude_deg - latitude).abs() < within
                && (point.longitude_deg - longitude).abs() < aside
        };
        for (tile, worked) in self.ground.built_worked() {
            let damage = self.damage.book.tile(tile.id);
            let stands = |key: ObjectKey| damage.is_none_or(|it| !it.condition(key).is_destroyed());
            for (index, tree) in tile.trees.iter().enumerate() {
                if !is_near(tree.point) {
                    continue;
                }
                let Some((trunk_m, bare_m)) = trunk_of(tree) else {
                    continue;
                };
                let foot = Geodetic::from_degrees(
                    tree.point.latitude_deg,
                    tree.point.longitude_deg,
                    tree.base_m.into(),
                );
                let foot = ray.local(foot.to_ecef());
                let (high_m, crown_m) = (f64::from(tree.height_m), f64::from(tree.crown_radius_m));
                if !ray.comes_by(foot + DVec3::Y * (high_m * 0.5), high_m * 0.5 + crown_m) {
                    continue;
                }
                let easier = trunk_m + foot.length() * EASIER_PER_M;
                let trunk = ray.meets_box(&Solid {
                    middle: foot + DVec3::Y * (bare_m * 0.5),
                    heading_rad: 0.0,
                    half_m: DVec3::new(easier, bare_m * 0.5, easier),
                });
                let crown_half_m = ((high_m - bare_m) * 0.5).max(0.3);
                let crown = DVec3::Y * (high_m - crown_half_m);
                let crown = ray.meets_egg(foot + crown, (crown_m, crown_half_m));
                let met = match (trunk, crown) {
                    (Some(one), Some(other)) => Some(one.min(other)),
                    (one, other) => one.or(other),
                };
                let index = index as u32;
                if stands(Damage::tree_key(index)) {
                    nearest.take(met, || Some(Subject::Tree(tile_of(tile.id), index)));
                }
            }
            for post in &worked.posts {
                if is_near(post.1.0) && stands(post.0) {
                    nearest.take(crate::play::server::damage::meets_post(ray, post), || {
                        Some(Subject::Fixed(tile_of(tile.id), post.0.index))
                    });
                }
            }
        }
    }

    fn meet_buildings(&self, ray: &Ray, nearest: &mut Nearest) {
        for (tile, worked) in self.ground.built_worked() {
            for (index, building) in tile.buildings.iter().enumerate() {
                let Some(Some((middle, radius_m))) = worked.reaches.get(index) else {
                    continue;
                };
                // Their walls are so far from there on the level.
                let high_m = f64::from(building.height_m + building.roof_height_m);
                if !ray.comes_by(ray.local(*middle), radius_m + high_m) {
                    continue;
                }
                let index = index as u32;
                let has_fallen = self.ground.has_fallen(tile.id, index);
                let low_m = f64::from(building.base_m);
                let high_m = if has_fallen { HEAP_M } else { high_m.max(0.5) };
                let met = ray.meets_walls(&outline_of(building, ray.eye), low_m, low_m + high_m);
                nearest.take(met, || Some(subject_of_tile(tile.id, index)));
            }
        }
    }

    /// The building that is meant.
    pub(super) fn building_at(&self, tile: TileAt, index: u32) -> Option<&Building> {
        let tile = self.ground.built_tile(super::tile_id(tile))?;
        tile.buildings.get(index as usize)
    }

    /// The thing in a street that is meant.
    pub(super) fn post_at(
        &self,
        tile: TileAt,
        number: u32,
    ) -> Option<&crate::play::server::damage::Post> {
        let id = super::tile_id(tile);
        let (_, worked) = self.ground.built_worked().find(|(it, _)| it.id == id)?;
        let key = ObjectKey::new(ObjectKind::Prop, number);
        worked.posts.iter().find(|post| post.0 == key)
    }

    /// What clients are shown, by its number on the network.
    pub(super) fn shown(id: u64, context: &ServerContext<'_>) -> Option<Entity> {
        let mut all = context.world.iter::<Replicated>();
        all.find(|(_, it)| it.id.0 == id).map(|(entity, _)| entity)
    }

    /// Every player's name, for what is told of others.
    pub(super) fn names(context: &ServerContext<'_>, peers: &[PeerId]) -> BTreeMap<PeerId, String> {
        let name = |peer: &PeerId| {
            let name = crate::play::server::challenges::name_of(*peer, context);
            let name = if name.is_empty() {
                format!("player {}", peer.0)
            } else {
                name
            };
            (*peer, name)
        };
        peers.iter().map(name).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ray(along: Vec3) -> Ray {
        let eye = Geodetic::from_degrees(10.0, 20.0, 100.0);
        let along = LocalFrame::at(eye).direction_to_world(along.as_dvec3());
        Ray::new(eye.to_ecef(), along.as_vec3(), 0.0, 100.0).expect("a way to look")
    }

    fn about(one: Option<f64>, other: f64) {
        let one = one.expect("met");
        assert!((one - other).abs() < 0.01, "{one} is not {other}");
    }

    #[test]
    fn a_box_is_met_as_it_is_turned() {
        let solid = |heading_rad: f64| Solid {
            middle: DVec3::new(0.0, 0.0, -20.0),
            heading_rad,
            half_m: DVec3::new(1.0, 1.0, 5.0),
        };
        let north = ray(Vec3::new(0.0, 0.0, -1.0));
        about(north.meets_box(&solid(0.0)), 15.0);
        about(north.meets_box(&solid(std::f64::consts::FRAC_PI_2)), 19.0);
        let aside = ray(Vec3::new(0.15, 0.0, -1.0));
        assert!(aside.meets_box(&solid(0.0)).is_none());
        assert!(aside.meets_box(&solid(0.6)).is_some());
        // Turned to the left its near end swings over there, and turned to the right its far
        // end, which is not as far aside.
        let farther = ray(Vec3::new(0.19, 0.0, -1.0));
        assert!(farther.meets_box(&solid(-0.6)).is_some());
        assert!(farther.meets_box(&solid(0.6)).is_none());
        assert!(
            ray(Vec3::new(0.0, 0.0, 1.0))
                .meets_box(&solid(0.0))
                .is_none()
        );
    }

    #[test]
    fn walls_are_met_from_outside_from_inside_and_from_above() {
        let outline = [(-5.0, 10.0), (5.0, 10.0), (5.0, 30.0), (-5.0, 30.0)];
        let north = ray(Vec3::new(0.0, 0.0, -1.0));
        about(north.meets_walls(&outline, 95.0, 105.0), 10.0);
        // Over its roof and under its floor.
        assert!(north.meets_walls(&outline, 90.0, 99.0).is_none());
        assert!(north.meets_walls(&outline, 101.0, 110.0).is_none());
        let down = ray(Vec3::new(0.0, -1.0, -2.0));
        about(down.meets_walls(&outline, 80.0, 92.0), 8.0 * 5.0_f64.sqrt());
        let around = [(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)];
        about(north.meets_walls(&around, 99.0, 103.0), 5.0);
    }

    #[test]
    fn a_crown_is_met_on_its_near_side() {
        let north = ray(Vec3::new(0.0, 0.0, -1.0));
        about(
            north.meets_egg(DVec3::new(0.0, 0.0, -30.0), (4.0, 2.0)),
            26.0,
        );
        assert!(
            north
                .meets_egg(DVec3::new(0.0, 2.5, -30.0), (4.0, 2.0))
                .is_none()
        );
    }

    #[test]
    fn what_makes_no_sense_is_no_way_to_look() {
        let eye = Geodetic::from_degrees(10.0, 20.0, 100.0).to_ecef();
        assert!(Ray::new(eye, Vec3::ZERO, 0.0, 10.0).is_none());
        assert!(Ray::new(eye, Vec3::splat(f32::NAN), 0.0, 10.0).is_none());
        assert!(Ray::new(DVec3::splat(f64::INFINITY), Vec3::X, 0.0, 10.0).is_none());
    }
}
