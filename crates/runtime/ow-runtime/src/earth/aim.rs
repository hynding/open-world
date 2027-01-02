//! Where something thrown or fired would land, shown before it is, and help with aiming
//! for whoever wants it.
//!
//! The client works out the flight as the server will: the server says how fast the thing
//! in the hand goes off and how the air holds it back. A ring lies where it comes down or
//! meets a wall, and changes colour when it meets somebody. With the help on, a throw that
//! would pass close by somebody goes to them.

use crate::ClientPorts;
use ow_flight::{Shot, hits_person};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, hypot, wrap_angle};
use ow_nature::NatureRules;
use ow_port_render::{
    InstanceDesc, InstanceHandle, MaterialDesc, MaterialHandle, MeshData, MeshHandle,
};
use ow_session::{Appearance, NetId, PlayerInput, ReplicatedEntity, StandIn, Throws};
use std::f64::consts::TAU;

/// How long a piece of the flight is that is looked along at once, in seconds, and how
/// long a flight is followed.
const PIECE_S: f64 = 1.0 / 30.0;
const FOLLOWED_S: f64 = 6.0;
/// How far off somebody is looked at, in metres.
const PEOPLE_WITHIN_M: f64 = 60.0;
/// The help turns a throw by no more than this to a side, and up or down, in radians. The
/// camera looks down on the player, and a throw has to go over what is looked at.
const HELPS_WITHIN_RAD: (f64, f64) = (0.09, 0.3);
/// How much a turn up or down counts beside one to a side.
const UP_COUNTS: f64 = 0.3;
/// How far off somebody may be to be helped to, in metres.
const HELPS_WITHIN_M: f64 = 40.0;
/// How often the aim is put right to meet somebody, and how high up them it goes, as a
/// share of their height.
const TRIES: usize = 6;
const AIMS_AT: f64 = 0.62;
/// How long the helped aim is kept after the control is pressed, in seconds, so that a
/// message that is lost does not lose it.
const KEEPS_S: f64 = 0.3;
/// How quickly the walk of the player is taken in, as a share of what is new.
const SMOOTHS: f64 = 0.35;
/// The steepest a throw goes, in radians.
const STEEPEST_RAD: f64 = 1.5;
/// How large the ring is, as a share of how far off it is, and at least, in metres.
const RING_SHARE: f64 = 0.014;
const RING_LEAST_M: f64 = 0.05;
/// The thickness of the ring and the size of the dot in it, as shares of its radius.
const RING_THICK: f64 = 0.3;
const DOT: f64 = 0.24;
/// How many pieces the ring is made of.
const RING_PIECES: usize = 24;
/// How much nearer the eye than it is the ring is drawn, in metres.
const NEARER_M: f64 = 0.35;
/// The colour of the ring over nobody and over somebody: linear red, green, blue, and how
/// much of what is behind it it hides.
const OVER_NOBODY: [f32; 4] = [0.95, 0.95, 0.95, 0.75];
const OVER_SOMEBODY: [f32; 4] = [1.0, 0.3, 0.02, 0.9];

/// Something a throw can meet.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Body {
    id: NetId,
    /// The ground under them, in metres in the player's frame.
    feet: DVec3,
    high_m: f64,
    radius_m: f64,
    /// A person or an animal rather than a vehicle.
    is_alive: bool,
}

/// Where a flight ends.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lands {
    /// The place, in metres in the player's frame.
    at: DVec3,
    /// Whom it meets.
    on: Option<Body>,
}

/// What stands round the player: the height of the ground at a place, and how far along
/// from one place to another a wall is, in metres.
pub(super) struct Around<'a> {
    pub ground_m: &'a dyn Fn(Geodetic) -> Option<f64>,
    pub wall_m: &'a dyn Fn(Geodetic, Geodetic) -> Option<f64>,
    /// How the wind blows, in metres per second east and north.
    pub wind_m_s: (f64, f64),
    /// What the world is like.
    pub nature: NatureRules,
}

/// Whoever throws, as they are now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Thrower {
    pub id: NetId,
    /// Where their feet are.
    pub place: Geodetic,
    /// How far from over their feet their hand is who leans out from behind something, in
    /// Earth-centred metres.
    pub leans_m: DVec3,
    /// What is in their hand.
    pub throws: Throws,
    /// Whether their aim is helped.
    pub is_helped: bool,
}

/// The mark of the aim, and the help with it.
#[derive(Debug, Default)]
pub(super) struct Aim {
    /// The way looked: compass direction and pitch, in radians.
    looks_rad: (f64, f64),
    /// The way that meets somebody near the one looked, the same.
    helped_rad: Option<(f64, f64)>,
    /// For how long the helped way is still sent, in seconds.
    keeps: Option<((f64, f64), f64)>,
    presses: Option<u32>,
    /// Where the player was, and how fast they move, in metres per second over the Earth.
    was: Option<(DVec3, DVec3)>,
    /// Where it lands in the world, and whether that is on somebody.
    mark: Option<(DVec3, bool)>,
    material: Option<MaterialHandle>,
    drawn: Option<(MeshHandle, InstanceHandle)>,
}

/// Whether a figure can be met by a throw, and whether it is alive.
fn kind_of(kind: StandIn) -> Option<bool> {
    match kind {
        StandIn::Person
        | StandIn::Striking
        | StandIn::Guarding
        | StandIn::Sitting
        | StandIn::Kneeling
        | StandIn::Dancing
        | StandIn::Filming
        | StandIn::Directing
        | StandIn::Startled
        | StandIn::Covering
        | StandIn::Cheering
        | StandIn::Clapping
        | StandIn::Pointing
        | StandIn::Gasping
        | StandIn::Waving
        | StandIn::Drumming
        | StandIn::BearingFlag
        | StandIn::Placard
        | StandIn::Beekeeper
        | StandIn::Gowned
        | StandIn::Ghost
        | StandIn::Witch
        | StandIn::Strumming
        | StandIn::Hosing
        | StandIn::Jetpacker
        | StandIn::Riding
        | StandIn::Dog
        | StandIn::Deer
        | StandIn::Coyote
        | StandIn::Rabbit
        | StandIn::Raccoon
        | StandIn::Bobcat
        | StandIn::MountainLion
        | StandIn::Skunk
        | StandIn::Opossum
        | StandIn::Rat
        | StandIn::SeaLion
        | StandIn::HarbourSeal
        | StandIn::Horse => Some(true),
        StandIn::Car
        | StandIn::Bus
        | StandIn::GarbageTruck
        | StandIn::GarbageTruckReaching
        | StandIn::GarbageTruckTipping
        | StandIn::Sweeper
        | StandIn::MailTruck
        | StandIn::IceCreamTruck
        | StandIn::IceCreamTruckSelling
        | StandIn::Ambulance
        | StandIn::PoliceCar
        | StandIn::FireEngine
        | StandIn::Stall
        | StandIn::YardSale
        | StandIn::Float
        | StandIn::CleanUpTent
        | StandIn::Wedding
        | StandIn::FoodTruck => Some(false),
        _ => None,
    }
}

fn body_of(entity: &ReplicatedEntity, frame: &LocalFrame) -> Option<Body> {
    let Appearance::Figure {
        kind,
        size,
        ground_drop,
        ..
    } = entity.appearance
    else {
        return None;
    };
    let is_alive = kind_of(kind)?;
    let at = frame.to_local(entity.transform.translation);
    (at.length() < PEOPLE_WITHIN_M).then(|| Body {
        id: entity.id,
        feet: at - DVec3::Y * f64::from(ground_drop),
        high_m: f64::from(size.y).max(0.2),
        radius_m: (f64::from(size.x) + f64::from(size.z)) * 0.25,
        is_alive,
    })
}

/// The unit vector of a compass direction and a pitch, in a frame with Y up.
fn way_of((heading_rad, pitch_rad): (f64, f64)) -> DVec3 {
    let (sin, cos) = heading_rad.sin_cos();
    DVec3::new(sin, 0.0, -cos) * pitch_rad.cos() + DVec3::Y * pitch_rad.sin()
}

/// One throw: from the hand, with the walk of whoever throws, among what stands round.
struct Throw<'a> {
    frame: LocalFrame,
    throws: Throws,
    walks: DVec3,
    around: &'a Around<'a>,
    bodies: &'a [Body],
}

impl Throw<'_> {
    fn shot(&self, looks_rad: (f64, f64)) -> Shot {
        Shot::held_back(
            DVec3::Y * f64::from(self.throws.from_m),
            way_of(looks_rad) * f64::from(self.throws.speed_m_s) + self.walks,
            f64::from(self.throws.holds_m2_kg),
        )
    }

    fn step(&self, shot: &mut Shot) {
        let wind = DVec3::new(self.around.wind_m_s.0, 0.0, -self.around.wind_m_s.1);
        let height_m = Geodetic::from_ecef(self.frame.origin).height_m;
        shot.step(PIECE_S, &self.around.nature.aloft(wind, height_m));
    }

    /// Where it lands.
    fn lands(&self, looks_rad: (f64, f64)) -> Option<Lands> {
        let mut shot = self.shot(looks_rad);
        for _ in 0..(FOLLOWED_S / PIECE_S) as usize {
            let from = shot.position;
            self.step(&mut shot);
            let to = shot.position;
            let long_m = to.distance(from);
            let global = |at: DVec3| Geodetic::from_ecef(self.frame.to_world(at));
            let over_m = |at: DVec3| {
                let at = global(at);
                (self.around.ground_m)(at).map(|ground_m| at.height_m - ground_m)
            };
            // The nearest of a body, a wall and the ground, as a share of the piece.
            let body = self
                .bodies
                .iter()
                .filter_map(|body| {
                    hits_person(from, to, body.feet, body.high_m, body.radius_m)
                        .map(|(share, _)| (share, Some(*body)))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let wall = (self.around.wall_m)(global(from), global(to))
                .map(|far_m| (far_m / long_m.max(1e-6), None));
            let ground = match (over_m(from), over_m(to)) {
                (Some(before), Some(after)) if after <= 0.0 => {
                    let share = before / (before - after).max(1e-6);
                    Some((share.clamp(0.0, 1.0), None))
                }
                _ => None,
            };
            let first = [body, wall, ground]
                .into_iter()
                .flatten()
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((share, on)) = first {
                let at = from + (to - from) * share;
                return Some(Lands { at, on });
            }
        }
        None
    }

    /// The way to throw that meets `body`, from about the way looked.
    fn way_to(&self, body: &Body, looks_rad: (f64, f64)) -> Option<(f64, f64)> {
        let goal = body.feet + DVec3::Y * (body.high_m * AIMS_AT);
        let far_m = hypot(goal.x, goal.z);
        let mut way = looks_rad;
        for _ in 0..TRIES {
            let mut shot = self.shot(way);
            let mut before = shot.position;
            let mut left = (FOLLOWED_S / PIECE_S) as usize;
            while hypot(shot.position.x, shot.position.z) < far_m {
                left = left.checked_sub(1)?;
                before = shot.position;
                self.step(&mut shot);
            }
            let (a, b) = (
                hypot(before.x, before.z),
                hypot(shot.position.x, shot.position.z),
            );
            let share = ((far_m - a) / (b - a).max(1e-6)).clamp(0.0, 1.0);
            let at = before + (shot.position - before) * share;
            let turn_rad = wrap_angle(goal.x.atan2(-goal.z) - at.x.atan2(-at.z));
            way.0 += turn_rad;
            way.1 = (way.1 + (goal.y - at.y) / far_m.max(1.0)).clamp(-STEEPEST_RAD, STEEPEST_RAD);
        }
        let meets = self.lands(way)?.on?.id == body.id;
        meets.then_some(way)
    }

    /// The way that meets whoever is nearest to the way looked, when that would miss.
    fn helped(&self, looks_rad: (f64, f64)) -> Option<(f64, f64)> {
        let hand = DVec3::Y * f64::from(self.throws.from_m);
        let mut near: Vec<(f64, &Body)> = self
            .bodies
            .iter()
            .filter(|body| body.is_alive)
            .filter_map(|body| {
                let to = body.feet + DVec3::Y * (body.high_m * AIMS_AT) - hand;
                let far_m = to.length();
                let aside_rad = wrap_angle(to.x.atan2(-to.z) - looks_rad.0).abs();
                let up_rad = (to.y.atan2(hypot(to.x, to.z)) - looks_rad.1).abs();
                // Somebody near takes up more of what is seen.
                let wide_rad = (body.radius_m / far_m.max(0.5)).atan();
                (far_m < HELPS_WITHIN_M
                    && aside_rad < HELPS_WITHIN_RAD.0 + wide_rad
                    && up_rad < HELPS_WITHIN_RAD.1)
                    .then_some((aside_rad + up_rad * UP_COUNTS, body))
            })
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.iter()
            .find_map(|(_, body)| self.way_to(body, looks_rad))
    }
}

impl Aim {
    /// Has the message for the server throw where the help says, from the press of the
    /// control on.
    pub fn send(&mut self, input: &mut PlayerInput, elapsed_s: f64) {
        self.looks_rad = (f64::from(input.heading_rad), f64::from(input.pitch_rad));
        let is_pressed = self
            .presses
            .replace(input.strike_presses)
            .is_some_and(|before| before != input.strike_presses);
        if is_pressed {
            self.keeps = self.helped_rad.map(|way| (way, KEEPS_S));
        }
        if let Some(((heading_rad, pitch_rad), left_s)) = self.keeps {
            input.heading_rad = heading_rad as f32;
            input.pitch_rad = pitch_rad as f32;
            let left_s = left_s - elapsed_s.max(0.0);
            self.keeps = (left_s > 0.0).then_some(((heading_rad, pitch_rad), left_s));
        }
    }

    /// Works out where what is in the hand would land. `elapsed_s` seconds have passed.
    pub fn look(
        &mut self,
        thrower: Option<&Thrower>,
        entities: &[ReplicatedEntity],
        around: &Around<'_>,
        elapsed_s: f64,
    ) {
        self.mark = None;
        self.helped_rad = None;
        let Some(thrower) = thrower else {
            self.was = None;
            return;
        };
        let here = thrower.place.to_ecef();
        let walks = match self.was {
            Some((was, walked)) if elapsed_s > 0.0 && here.distance(was) < 5.0 => {
                walked + ((here - was) / elapsed_s - walked) * SMOOTHS
            }
            Some((_, walked)) if elapsed_s <= 0.0 => walked,
            _ => DVec3::ZERO,
        };
        self.was = Some((here, walks));
        let reaches = Geodetic::from_ecef(here + thrower.leans_m);
        let frame = LocalFrame::at(Geodetic::new(
            reaches.latitude_rad,
            reaches.longitude_rad,
            thrower.place.height_m,
        ));
        let bodies: Vec<Body> = entities
            .iter()
            .filter(|entity| entity.id != thrower.id)
            .filter_map(|entity| body_of(entity, &frame))
            .collect();
        let throw = Throw {
            throws: thrower.throws,
            walks: frame.direction_to_local(walks),
            around,
            bodies: &bodies,
            frame,
        };
        if thrower.is_helped {
            self.helped_rad = throw.helped(self.looks_rad);
        }
        let lands = throw.lands(self.helped_rad.unwrap_or(self.looks_rad));
        self.mark = lands.map(|lands| {
            let on_somebody = lands.on.is_some_and(|body| body.is_alive);
            (throw.frame.to_world(lands.at), on_somebody)
        });
    }

    /// Draws the ring, turned to the eye. It is hidden while `is_hidden`.
    pub fn draw(&mut self, ports: &mut ClientPorts, eye: DVec3, is_hidden: bool) {
        let render = ports.render.as_mut();
        if let Some((mesh, instance)) = self.drawn.take() {
            let _ = render.despawn_instance(instance);
            let _ = render.destroy_mesh(mesh);
        }
        let Some((at, on_somebody)) = self.mark.filter(|_| !is_hidden) else {
            return;
        };
        let material = match self.material {
            Some(material) => material,
            None => {
                let made = render.create_material(MaterialDesc {
                    base_color: [1.0; 4],
                    unlit: true,
                    alpha_blend: true,
                    double_sided: true,
                    ..MaterialDesc::default()
                });
                let Ok(made) = made else {
                    return;
                };
                *self.material.insert(made)
            }
        };
        let color = if on_somebody {
            OVER_SOMEBODY
        } else {
            OVER_NOBODY
        };
        let Ok(mesh) = render.create_mesh(ring(eye, at, color)) else {
            return;
        };
        let place = Transform::from_translation(at);
        match render.spawn_instance(InstanceDesc::new(mesh, material, place)) {
            Ok(instance) => self.drawn = Some((mesh, instance)),
            Err(_) => {
                let _ = render.destroy_mesh(mesh);
            }
        }
    }
}

/// A ring with a dot in it at `at`, square to who looks from `eye`: places in metres from
/// `at`.
fn ring(eye: DVec3, at: DVec3, color: [f32; 4]) -> MeshData {
    let far_m = eye.distance(at);
    let toward = (eye - at) / far_m.max(1e-6);
    let up = at / at.length().max(1.0);
    let right = up.cross(toward);
    let right = right / right.length().max(1e-6);
    let up = toward.cross(right);
    let radius_m = (far_m * RING_SHARE).max(RING_LEAST_M);
    let nearer = toward * NEARER_M.min(far_m * 0.5);
    let mut mesh = MeshData::default();
    let mut band = |inner_m: f64, outer_m: f64| {
        let base = mesh.positions.len() as u32;
        for piece in 0..RING_PIECES {
            let (sin, cos) = (piece as f64 / RING_PIECES as f64 * TAU).sin_cos();
            for out_m in [inner_m, outer_m] {
                let place = nearer + (right * cos + up * sin) * out_m;
                mesh.positions.push(place.as_vec3().to_array());
                mesh.normals.push(toward.as_vec3().to_array());
                mesh.colors.push(color);
            }
        }
        let count = RING_PIECES as u32;
        for piece in 0..count {
            let (a, b) = (piece * 2, (piece + 1) % count * 2);
            mesh.indices
                .extend([a, a + 1, b + 1, a, b + 1, b].map(|corner| base + corner));
        }
    };
    band(radius_m * (1.0 - RING_THICK), radius_m);
    band(0.0, radius_m * DOT);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    const THROWS: Throws = Throws {
        speed_m_s: 17.0,
        holds_m2_kg: 0.015,
        from_m: 1.4,
    };

    fn body(id: u64, east_m: f64, north_m: f64) -> Body {
        Body {
            id: NetId(id),
            feet: DVec3::new(east_m, 0.0, -north_m),
            high_m: 1.75,
            radius_m: 0.25,
            is_alive: true,
        }
    }

    fn lands(
        bodies: &[Body],
        wall_at_m: f64,
        looks_rad: (f64, f64),
    ) -> (Option<Lands>, Option<(f64, f64)>) {
        let place = Geodetic::from_degrees(34.02, -118.5, 10.0);
        let frame = LocalFrame::at(place);
        let wall = |from: Geodetic, to: Geodetic| {
            let north = |at: Geodetic| -frame.to_local(at.to_ecef()).z;
            let (a, b) = (north(from), north(to));
            (a < wall_at_m && b >= wall_at_m).then_some(wall_at_m - a)
        };
        let around = Around {
            ground_m: &|_| Some(10.0),
            wall_m: &wall,
            wind_m_s: (0.0, 0.0),
            nature: NatureRules::default(),
        };
        let throw = Throw {
            frame,
            throws: THROWS,
            walks: DVec3::ZERO,
            around: &around,
            bodies,
        };
        (throw.lands(looks_rad), throw.helped(looks_rad))
    }

    #[test]
    fn a_throw_comes_down_where_it_should_or_meets_a_wall() {
        let level = lands(&[], 1e9, (0.0, 0.0)).0.unwrap().at;
        // From 1.4 m a level throw falls for 0.53 s: 9 m, less what the air takes.
        assert!((8.0..9.1).contains(&-level.z), "{level:?}");
        assert!(level.y.abs() < 0.02 && level.x.abs() < 0.01);
        let up = lands(&[], 1e9, (0.0, 0.7)).0.unwrap().at;
        assert!(-up.z > 20.0, "{up:?}");
        let wall = lands(&[], 5.0, (0.0, 0.0)).0.unwrap().at;
        assert!((-wall.z - 5.0).abs() < 0.05 && wall.y > 0.5, "{wall:?}");
    }

    #[test]
    fn help_turns_a_near_miss_into_a_hit_and_leaves_the_rest() {
        let people = [body(1, 1.0, 14.0), body(2, 9.0, 12.0)];
        let ahead = (0.0, 0.05);
        assert!(lands(&people, 1e9, ahead).0.unwrap().on.is_none());
        let helped = lands(&people, 1e9, ahead).1.unwrap();
        assert!((0.03..0.12).contains(&helped.0), "{helped:?}");
        let met = lands(&people, 1e9, helped).0.unwrap().on.unwrap();
        assert_eq!(met.id, NetId(1));
        // The camera looks down a little, as it does at first.
        let helped = lands(&people, 1e9, (0.0, -0.15)).1.unwrap();
        let met = lands(&people, 1e9, helped).0.unwrap().on.unwrap();
        assert_eq!(met.id, NetId(1));
        // Nobody is met through a wall, or far from where the player looks.
        assert_eq!(lands(&people, 6.0, ahead).1, None);
        assert_eq!(lands(&people, 1e9, (-0.5, 0.05)).1, None);
    }

    #[test]
    fn the_helped_way_is_sent_from_the_press_on_and_not_for_long() {
        let mut aim = Aim {
            helped_rad: Some((0.2, 0.1)),
            ..Aim::default()
        };
        let mut sent = |strike_presses: u32| {
            let mut input = PlayerInput {
                strike_presses,
                ..PlayerInput::default()
            };
            aim.send(&mut input, 0.1);
            input.heading_rad
        };
        assert_eq!(sent(4), 0.0);
        assert_eq!((sent(5), sent(5), sent(5)), (0.2, 0.2, 0.2));
        assert_eq!((0..3).map(|_| sent(5)).last(), Some(0.0));
    }
}
