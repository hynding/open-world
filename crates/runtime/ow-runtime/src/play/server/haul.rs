//! Lifting, carrying, stacking, throwing and towing loose things.
//!
//! Something a player lifts stays a body in the physics: arms only push and
//! pull on it, so it has weight, knocks against walls and can be knocked out
//! of their hands. A tow rope pulls on whatever is at its two ends once it is
//! taut, and parts when it is pulled too hard.

use super::{CAR_REACH_M, GRAVITY_M_S2, KICK_REACH_M, PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::{HandlingRules, heading_vector};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PlayerInput, PrimitiveShape};

/// What the catalogue calls a coil of rope.
pub(super) const ROPE: &str = "rope";
/// How far in front of someone the middle of what they carry is, in metres.
const CARRIED_AHEAD_M: f64 = 0.95;
/// How high above their feet they carry it when they look level, in metres.
const CARRIED_UP_M: f64 = 1.0;
/// How much higher they hold it for each radian they look up, in metres.
const HIGHER_PER_RAD: f64 = 1.1;
/// The lowest and the highest they hold it, in metres above their feet.
const HELD_BETWEEN_M: (f64, f64) = (0.4, 1.9);
/// Something farther than this from where it is held has been knocked out of
/// their hands, in metres.
const SLIPS_AT_M: f64 = 1.6;
/// The share of its turning something carried keeps from tick to tick.
const TURNS_ON: f32 = 0.85;
/// How far behind the middle of a car a rope is tied, in metres.
const CAR_HOOK_M: f32 = 2.2;
/// How thick a rope is drawn, in metres.
const ROPE_THICK_M: f32 = 0.035;
const ROPE_COLOR: [f32; 4] = [0.55, 0.42, 0.22, 1.0];
/// How long a player is told something, in seconds.
const TOLD_FOR_S: f64 = 4.0;

/// What has come of loose things in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct HaulWatch {
    /// How many times something has been lifted.
    pub lifted: u32,
    /// How many times something carried was thrown.
    pub thrown: u32,
    /// How many times something was knocked out of someone's hands.
    pub slipped: u32,
    /// How many ropes have been tied between two things.
    pub tied: u32,
    /// How many ropes have parted.
    pub parted: u32,
    /// Where each loose thing is, in the order they were put out.
    pub loose: Vec<Geodetic>,
}

/// Something carried in both arms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Load {
    body: BodyId,
    mass_kg: f64,
    /// The share of their usual speed whoever carries it keeps.
    pub(super) pace: f64,
}

/// One end of a rope: a body, and where on it, in its own frame in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
struct End {
    body: BodyId,
    at_m: Vec3,
    mass_kg: f64,
}

/// A rope between two things.
struct Tow {
    ends: [End; 2],
    entity: Entity,
}

/// Everything carried and towed.
pub(super) struct Haul {
    pub(super) rules: HandlingRules,
    watch: HaulWatch,
    tows: Vec<Tow>,
    /// The first end of a rope a player has begun to tie.
    begun: std::collections::BTreeMap<PeerId, End>,
}

impl Haul {
    pub(super) fn new(rules: HandlingRules) -> Self {
        Self {
            rules,
            watch: HaulWatch::default(),
            tows: Vec::new(),
            begun: std::collections::BTreeMap::new(),
        }
    }
}

/// How a rope between two places is drawn: a thin bar as long as the way.
fn stretched(from: DVec3, to: DVec3) -> Transform {
    let way = to - from;
    let long_m = way.length().max(0.01);
    let along = (way / long_m).as_vec3();
    // The turn that takes -Z to the way.
    let axis = (-Vec3::Z).cross(along);
    let turned = if axis.length() < 1e-4 {
        Quat::IDENTITY
    } else {
        Quat::from_axis_angle(
            axis.normalize_or(Vec3::Y),
            (-Vec3::Z).dot(along).clamp(-1.0, 1.0).acos(),
        )
    };
    Transform {
        translation: from + way * 0.5,
        rotation: turned,
        scale: Vec3::new(1.0, 1.0, long_m as f32),
    }
}

impl End {
    /// Where the end is and how it moves, in the world.
    fn state(&self, physics: &dyn PhysicsPort) -> Option<(DVec3, DVec3)> {
        let state = physics.body_state(self.body).ok()?;
        let arm = state.transform.rotation.rotate(self.at_m);
        let velocity = state.linear_velocity + state.angular_velocity.cross(arm);
        Some((
            state.transform.translation + arm.as_dvec3(),
            velocity.as_dvec3(),
        ))
    }
}

impl PlayServer {
    /// The loose thing nearest a player within `reach_m`: its body and
    /// its weight in kilograms.
    fn loose_near(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
        reach_m: f64,
    ) -> Option<(BodyId, f64)> {
        let here = player.place.to_ecef();
        self.props
            .iter()
            .filter_map(|prop| {
                let at = physics.body_state(prop.body).ok()?.transform.translation;
                let far = at.distance(here);
                (far <= reach_m).then_some((prop.body, f64::from(prop.mass_kg), far))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(body, mass_kg, _)| (body, mass_kg))
    }

    /// The use control where it concerns a load: puts down what is carried,
    /// or lifts what is near when `crouches` says the player is stooping.
    /// Returns whether the press was used up.
    pub(super) fn use_load(
        &mut self,
        peer: PeerId,
        crouches: bool,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if player.lifts.take().is_some() {
            return true;
        }
        let rules = self.haul.rules;
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if !crouches
            || rules.enabled < 0.5
            || !Self::has_hands_free(player)
            || player.holds.is_some()
        {
            return false;
        }
        let Some((body, mass_kg)) =
            self.loose_near(context.ports.physics.as_ref(), player, rules.reach_m)
        else {
            return false;
        };
        let taken = self
            .players
            .values()
            .any(|other| other.lifts.is_some_and(|load| load.body == body));
        let strength = player.fighter.injuries.strength(&self.town.strike);
        let now = context.clock.simulated_seconds();
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if taken || mass_kg > rules.lifts_kg(strength) {
            let why = if taken {
                "Somebody else has that."
            } else {
                "Too heavy for you to lift."
            };
            player.said = Some((why.to_owned(), now + TOLD_FOR_S));
            return true;
        }
        player.fighter.bout.call_off();
        player.lifts = Some(Load {
            body,
            mass_kg,
            pace: rules.pace(mass_kg),
        });
        self.haul.watch.lifted += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player lifted something of {mass_kg:.0} kg"),
        );
        true
    }

    /// The strike control with a load in the arms: throws it where the
    /// player looks. Returns false when nothing is carried.
    pub(super) fn throw_load(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        let Some(load) = player.lifts.take() else {
            return false;
        };
        let pitch = f64::from(input.pitch_rad);
        let aim =
            heading_vector(f64::from(input.heading_rad)) * pitch.cos() + DVec3::Y * pitch.sin();
        let velocity = aim * self.haul.rules.throws_m_s(load.mass_kg) + player.character.velocity;
        let velocity = LocalFrame::at(player.place)
            .direction_to_world(velocity)
            .as_vec3();
        let physics = context.ports.physics.as_mut();
        if physics
            .set_body_velocity(load.body, velocity, Vec3::ZERO)
            .is_ok()
        {
            self.haul.watch.thrown += 1;
        }
        true
    }

    /// What can be done with what is carried.
    pub(super) fn load_prompt(player: &Player) -> Option<String> {
        player
            .lifts
            .is_some()
            .then(|| "Press E to put it down, R to throw it".to_owned())
    }

    /// What can be done with a loose thing at a player's feet.
    pub(super) fn loose_prompt(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
    ) -> Option<String> {
        if !Self::has_hands_free(player) {
            return None;
        }
        let (body, _) = self.loose_near(physics, player, KICK_REACH_M)?;
        if self.tow_of(body).is_some() {
            return Some("Press E to untie the rope".to_owned());
        }
        (self.haul.rules.enabled >= 0.5)
            .then(|| "Press E to kick it, or C with E to lift it".to_owned())
    }

    /// Which rope is tied to a body, if one is.
    fn tow_of(&self, body: BodyId) -> Option<usize> {
        self.haul
            .tows
            .iter()
            .position(|tow| tow.ends.iter().any(|end| end.body == body))
    }

    /// Unties the rope of the loose thing nearest a player and gives it to
    /// them. Returns false when none is tied to it.
    pub(super) fn untie_near(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let index = self
            .players
            .get(&peer)
            .filter(|player| Self::has_hands_free(player))
            .and_then(|player| {
                self.loose_near(context.ports.physics.as_ref(), player, KICK_REACH_M)
            })
            .and_then(|(body, _)| self.tow_of(body));
        let Some(index) = index else {
            return false;
        };
        let tow = self.haul.tows.remove(index);
        context.world.despawn(tow.entity);
        let now = context.clock.simulated_seconds();
        if let Some(player) = self.players.get_mut(&peer) {
            // A rope they cannot carry as well is lost.
            let _ = player.inventory.add(ROPE, 1, &self.town.catalogue);
            player.said = Some(("You untied the rope.".to_owned(), now + TOLD_FOR_S));
        }
        true
    }

    /// Uses a coil of rope: the first use ties one end to what is nearest,
    /// a loose thing or a car, and the second the other end to something
    /// else. Returns what to say about it.
    pub(super) fn tie(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let rules = self.haul.rules;
        let physics = context.ports.physics.as_ref();
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        if rules.enabled < 0.5 || !Self::has_hands_free(player) {
            return "Rope: not here.".to_owned();
        }
        let here = player.place.to_ecef();
        let first = self.haul.begun.get(&peer).copied();
        let loose = self
            .loose_near(physics, player, rules.reach_m)
            .map(|(body, mass_kg)| End {
                body,
                at_m: Vec3::ZERO,
                mass_kg,
            });
        let car = self
            .cars
            .iter()
            .filter(|unit| !unit.gone && unit.place.to_ecef().distance(here) <= CAR_REACH_M)
            .map(|unit| End {
                body: unit.body,
                at_m: Vec3::new(0.0, 0.0, CAR_HOOK_M),
                mass_kg: self.car_rules.mass_kg,
            })
            .next();
        // Something else than the first end, and what is loose before a car.
        let Some(end) = [loose, car]
            .into_iter()
            .flatten()
            .find(|end| first.is_none_or(|first| first.body != end.body))
        else {
            return if first.is_some() {
                "Rope: stand by the other thing to tie it to.".to_owned()
            } else {
                "Rope: stand by something loose, or by a car.".to_owned()
            };
        };
        let Some(first) = first else {
            self.haul.begun.insert(peer, end);
            return "Rope: one end tied. Use it again by the other thing.".to_owned();
        };
        let is_loose = |body| self.props.iter().any(|prop| prop.body == body);
        if !is_loose(first.body) && !is_loose(end.body) {
            return "Rope: one end must be on something loose.".to_owned();
        }
        let (Some((from, _)), Some((to, _))) = (first.state(physics), end.state(physics)) else {
            self.haul.begun.remove(&peer);
            return "Rope: the other end is gone.".to_owned();
        };
        if from.distance(to) > rules.rope_m * 1.25 {
            return format!("Rope: too short. It reaches {:.0} m.", rules.rope_m);
        }
        let Some(player) = self.players.get_mut(&peer) else {
            return String::new();
        };
        if player.inventory.remove(ROPE, 1).is_err() {
            return "Rope: you have none.".to_owned();
        }
        self.haul.begun.remove(&peer);
        let (entity, _) = spawn_replicated(
            context.world,
            stretched(from, to),
            Appearance::Primitive {
                shape: PrimitiveShape::Cuboid,
                size: Vec3::new(ROPE_THICK_M, ROPE_THICK_M, 1.0),
                color: ROPE_COLOR,
            },
        );
        self.haul.tows.push(Tow {
            ends: [first, end],
            entity,
        });
        self.haul.watch.tied += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player tied a rope between two things",
        );
        "Rope: tied.".to_owned()
    }

    /// One tick of everything carried and towed.
    pub(super) fn step_haul(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if dt <= 0.0 {
            return;
        }
        let rules = self.haul.rules;
        let physics = context.ports.physics.as_mut();
        for (peer, player) in &mut self.players {
            let Some(load) = player.lifts else {
                continue;
            };
            let Ok(state) = physics.body_state(load.body) else {
                player.lifts = None;
                continue;
            };
            let input = inputs.of(*peer).copied().unwrap_or_default();
            let facing_rad = f64::from(input.heading_rad);
            let frame = LocalFrame::at(player.place);
            let up_m = (CARRIED_UP_M + f64::from(input.pitch_rad) * HIGHER_PER_RAD)
                .clamp(HELD_BETWEEN_M.0, HELD_BETWEEN_M.1);
            let hands = heading_vector(facing_rad) * CARRIED_AHEAD_M + DVec3::Y * up_m;
            let off = frame.to_world(hands) - state.transform.translation;
            // It may be on the ground still when it has just been lifted.
            let slips = off.length() > SLIPS_AT_M + rules.reach_m * 0.5;
            if slips || !Self::has_hands_free(player) {
                player.lifts = None;
                self.haul.watch.slipped += 1;
                continue;
            }
            player.character.facing_rad = facing_rad;
            let own = frame.direction_to_world(player.character.velocity);
            let force = rules.carries(
                load.mass_kg,
                off,
                state.linear_velocity.as_dvec3() - own,
                (frame.up, GRAVITY_M_S2),
                dt,
            );
            let _ = physics.set_body_velocity(
                load.body,
                state.linear_velocity,
                state.angular_velocity * TURNS_ON,
            );
            let _ = physics.apply_force(load.body, force.as_vec3());
        }

        let world = &mut *context.world;
        let watch = &mut self.haul.watch;
        self.haul.tows.retain(|tow| {
            let [first, second] = tow.ends;
            let states = first.state(physics).zip(second.state(physics));
            let pulled = states.map(|((from, from_v), (to, to_v))| {
                let way = to - from;
                let along = way.normalize_or(DVec3::Y);
                let parting = (to_v - from_v).dot(along);
                let pull =
                    rules.rope_pull_n(way.length(), parting, (first.mass_kg, second.mass_kg));
                (from, to, along, pull)
            });
            let Some((from, to, along, pull)) =
                pulled.filter(|(_, _, _, pull)| *pull <= rules.rope_breaks_n)
            else {
                world.despawn(tow.entity);
                watch.parted += 1;
                return false;
            };
            if pull > 0.0 {
                let force = (along * pull).as_vec3();
                let _ = physics.apply_force_at_point(first.body, force, from);
                let _ = physics.apply_force_at_point(second.body, -force, to);
            }
            if let Some(transform) = world.get_mut::<Transform>(tow.entity) {
                *transform = stretched(from, to);
            }
            true
        });
        let players = &self.players;
        self.haul.begun.retain(|peer, _| players.contains_key(peer));
        self.haul.watch.loose = self
            .props
            .iter()
            .filter_map(|prop| physics.body_state(prop.body).ok())
            .map(|state| Geodetic::from_ecef(state.transform.translation))
            .collect();
        world.insert_resource(self.haul.watch.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rope_is_drawn_from_end_to_end() {
        let from = DVec3::new(1.0, 2.0, 3.0);
        for to in [
            DVec3::new(1.0, 2.0, -1.0),
            DVec3::new(4.0, 6.0, 3.0),
            DVec3::new(1.0, 2.0, 7.0),
        ] {
            let bar = stretched(from, to);
            let half = bar
                .rotation
                .rotate(Vec3::new(0.0, 0.0, -0.5 * bar.scale.z))
                .as_dvec3();
            let ends = [bar.translation + half, bar.translation - half];
            assert!(
                ends.iter().any(|end| end.distance(to) < 1e-3),
                "{bar:?} for {to:?}"
            );
        }
    }
}
