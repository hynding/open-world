//! Lifting, carrying, stacking, throwing and towing loose things.
//!
//! Something a player lifts stays a body in the physics: arms only push and
//! pull on it, so it has weight, knocks against walls and can be knocked out
//! of their hands. A tow rope pulls on whatever is at its two ends once it is
//! taut, and parts when it is pulled too hard. The lines of a launcher are
//! pulled here too: how they are shot is in [`super::lines`].

use super::kerb::PlaceKey;
use super::offered::Sight;
use super::{CAR_REACH_M, KICK_REACH_M, PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_character::{HandlingRules, Line, heading_vector};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PlayerInput, PrimitiveShape};
use ow_sound::NoiseKind;
use ow_vehicles::CarControls;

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
/// The brake a car in tow is held with while its rope hangs slack, 0 to 1, so
/// that it does not roll into the car ahead.
const SLACK_BRAKE: f32 = 0.35;
/// A rope shorter than this share of its length hangs slack.
const SLACK_BELOW: f64 = 0.9;
/// How far a car in tow turns its wheel for each radian its rope is to one
/// side of straight ahead.
const STEERS_PER_RAD: f32 = 1.8;
/// How thick a rope is drawn, in metres.
const ROPE_THICK_M: f32 = 0.035;
const ROPE_COLOR: [f32; 4] = [0.55, 0.42, 0.22, 1.0];
/// How long a player is told something, in seconds.
pub(super) const TOLD_FOR_S: f64 = 4.0;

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
    /// Where the two ends of each rope and each line are.
    pub ropes: Vec<[Geodetic; 2]>,
    /// How many lines have been shot between two things.
    pub lines_shot: u32,
    /// How many of the lines that are out are being taken in.
    pub lines_reeling: usize,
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

/// What one end of a rope holds on to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Hold {
    /// A body, and where on it, in its own frame in metres.
    On(BodyId, Vec3),
    /// A place on the ground, in Earth-centred metres.
    Ground(DVec3),
}

/// One end of a rope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct End {
    pub(super) hold: Hold,
    pub(super) mass_kg: f64,
}

/// What a player may tie a rope to: something loose or a car, or a car that
/// stands at the kerb and has yet to be woken.
enum Post {
    End(End),
    Kerb(PlaceKey),
}

/// A line from a launcher: whose it is, and how much of it is out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Shot {
    pub(super) by: PeerId,
    pub(super) line: Line,
}

/// A rope between two things.
pub(super) struct Tow {
    pub(super) ends: [End; 2],
    pub(super) entity: Entity,
    /// What it is if it is no coil of rope.
    pub(super) shot: Option<Shot>,
}

impl Tow {
    /// How long it is, in metres.
    fn long_m(&self, rules: &HandlingRules) -> f64 {
        self.shot.map_or(rules.rope_m, |shot| shot.line.long_m)
    }

    fn reels(&self) -> bool {
        self.shot.is_some_and(|shot| shot.line.reels)
    }
}

/// Everything carried and towed.
pub(super) struct Haul {
    pub(super) rules: HandlingRules,
    pub(super) watch: HaulWatch,
    pub(super) tows: Vec<Tow>,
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
pub(super) fn stretched(from: DVec3, to: DVec3) -> Transform {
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
    /// The end that holds a body at a place on it, in its own frame in metres.
    pub(super) fn on(body: BodyId, at_m: Vec3, mass_kg: f64) -> Self {
        Self {
            hold: Hold::On(body, at_m),
            mass_kg,
        }
    }

    /// The body it holds, if it is one.
    pub(super) fn body(&self) -> Option<BodyId> {
        match self.hold {
            Hold::On(body, _) => Some(body),
            Hold::Ground(_) => None,
        }
    }

    /// Whether it holds a car by its front half.
    fn is_ahead(&self) -> bool {
        matches!(self.hold, Hold::On(_, at_m) if at_m.z < 0.0)
    }

    /// Where the end is and how it moves, in the world.
    pub(super) fn state(&self, physics: &dyn PhysicsPort) -> Option<(DVec3, DVec3)> {
        let (body, at_m) = match self.hold {
            Hold::On(body, at_m) => (body, at_m),
            Hold::Ground(at) => return Some((at, DVec3::ZERO)),
        };
        let state = physics.body_state(body).ok()?;
        let arm = state.transform.rotation.rotate(at_m);
        let velocity = state.linear_velocity + state.angular_velocity.cross(arm);
        Some((
            state.transform.translation + arm.as_dvec3(),
            velocity.as_dvec3(),
        ))
    }

    /// Pulls on what it holds with a force in newtons.
    pub(super) fn pull(&self, force: Vec3, at: DVec3, physics: &mut dyn PhysicsPort) {
        if let Some(body) = self.body() {
            // What nothing moves takes no notice.
            let _ = physics.apply_force_at_point(body, force, at);
        }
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

    /// The loose thing a player could kick or lift.
    pub(super) fn loose_sight(&self, physics: &dyn PhysicsPort, player: &Player) -> Option<Sight> {
        let (body, _) = self.loose_near(physics, player, KICK_REACH_M)?;
        let prop = self.props.iter().find(|prop| prop.body == body)?;
        Some(Sight::Entity(prop.entity))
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
        // Stooping by a car reaches the rope that is tied to it.
        if crouches && self.untie_car(peer, context) {
            return true;
        }
        if crouches && self.stop_alarm(peer, context) {
            return true;
        }
        if crouches && (self.sleeps_in_car(peer, context) || self.use_tent(peer, true, context)) {
            return true;
        }
        if crouches && self.jumps_out(peer, context) {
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
        let velocity = aim * self.haul.rules.throws_m_s(load.mass_kg)
            + player.character.velocity_over_ground();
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
    pub(super) fn tow_of(&self, body: BodyId) -> Option<usize> {
        self.haul
            .tows
            .iter()
            .position(|tow| tow.ends.iter().any(|end| end.body() == Some(body)))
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
        index.is_some_and(|index| self.untie(peer, index, context))
    }

    /// Unties the rope of the car a player stands by. Returns false when
    /// none is tied to it.
    fn untie_car(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let index = self
            .players
            .get(&peer)
            .and_then(|player| self.car_tow_near(player));
        index.is_some_and(|index| self.untie(peer, index, context))
    }

    /// The rope of the nearest car that a player on foot can reach.
    pub(super) fn car_tow_near(&self, player: &Player) -> Option<usize> {
        if !Self::has_hands_free(player) {
            return None;
        }
        let here = player.place.to_ecef();
        self.cars
            .iter()
            .filter(|unit| !unit.gone)
            .filter_map(|unit| {
                let far = unit.place.to_ecef().distance(here);
                (far <= CAR_REACH_M).then_some((self.tow_of(unit.body)?, far))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Unties a rope and gives it to a player.
    fn untie(&mut self, peer: PeerId, index: usize, context: &mut ServerContext<'_>) -> bool {
        if index >= self.haul.tows.len() {
            return false;
        }
        let tow = self.haul.tows.remove(index);
        context.world.despawn(tow.entity);
        let now = context.clock.simulated_seconds();
        if let Some(player) = self.players.get_mut(&peer) {
            if tow.shot.is_none() {
                // A rope they cannot carry as well is lost.
                let _ = player.inventory.add(ROPE, 1, &self.town.catalogue);
            }
            player.said = Some(("You untied the rope.".to_owned(), now + TOLD_FOR_S));
        }
        true
    }

    /// The end of a car nearer to a place, as somewhere to tie a rope.
    fn hook(&self, body: BodyId, here: DVec3, physics: &dyn PhysicsPort) -> Option<End> {
        let state = physics.body_state(body).ok()?;
        let ahead = state.transform.rotation.rotate(-Vec3::Z).as_dvec3();
        let is_ahead = (here - state.transform.translation).dot(ahead) > 0.0;
        let made = self
            .cars
            .iter()
            .find(|unit| !unit.gone && unit.body == body)
            .map_or(self.car_rules, |unit| unit.made);
        let hook_m = made.length_m as f32 * 0.5;
        let at_m = Vec3::new(0.0, 0.0, if is_ahead { -hook_m } else { hook_m });
        Some(End::on(body, at_m, made.mass_kg))
    }

    /// What a player would tie a rope to, other than `first`: what is loose
    /// before a car, and the nearest car, by its end nearer `toward`.
    fn post_near(
        &self,
        physics: &dyn PhysicsPort,
        player: &Player,
        first: Option<End>,
        toward: DVec3,
    ) -> Option<Post> {
        let here = player.place.to_ecef();
        let is_other = |body| first.is_none_or(|first| first.body() != Some(body));
        let loose = self
            .loose_near(physics, player, self.haul.rules.reach_m)
            .filter(|(body, _)| is_other(*body));
        if let Some((body, mass_kg)) = loose {
            return Some(Post::End(End::on(body, Vec3::ZERO, mass_kg)));
        }
        let car = self
            .cars
            .iter()
            .filter(|unit| !unit.gone && is_other(unit.body))
            .map(|unit| (unit.body, unit.place.to_ecef().distance(here)))
            .filter(|(_, far)| *far <= CAR_REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let parked = self.kerb.in_reach(here);
        match (car, parked) {
            (Some((_, far)), Some((key, parked_far))) if parked_far < far => Some(Post::Kerb(key)),
            (Some((body, _)), _) => self.hook(body, toward, physics).map(Post::End),
            (None, parked) => parked.map(|(key, _)| Post::Kerb(key)),
        }
    }

    /// Uses a coil of rope: the first use ties one end to what is nearest,
    /// a loose thing or a car, and the second the other end to something
    /// else. Returns what to say about it.
    pub(super) fn tie(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let rules = self.haul.rules;
        let Some(player) = self.players.get(&peer) else {
            return String::new();
        };
        if rules.enabled < 0.5 || !Self::has_hands_free(player) {
            return "Rope: not here.".to_owned();
        }
        let here = player.place.to_ecef();
        let first = self.haul.begun.get(&peer).copied();
        // The first end goes where the player stands, and the second to the
        // end of a car that is nearer the first.
        let toward = first
            .and_then(|first| first.state(context.ports.physics.as_ref()))
            .map_or(here, |(at, _)| at);
        let post = self.post_near(context.ports.physics.as_ref(), player, first, toward);
        let mut law = "";
        let end = match post {
            Some(Post::End(end)) => Some(end),
            // Whoever ties a rope to someone's car means to move it.
            Some(Post::Kerb(key)) => {
                let body = self
                    .wake(key, context)
                    .and_then(|index| self.cars.get(index))
                    .map(|unit| unit.body);
                law = self.offend_if_seen(peer, ow_agents::Offence::TakeCar, context);
                body.and_then(|body| self.hook(body, toward, context.ports.physics.as_ref()))
            }
            None => None,
        };
        let physics = context.ports.physics.as_ref();
        let Some(end) = end else {
            return if first.is_some() {
                "Rope: stand by the other thing to tie it to.".to_owned()
            } else {
                "Rope: stand by something loose, or by a car.".to_owned()
            };
        };
        let Some(first) = first else {
            self.haul.begun.insert(peer, end);
            return format!("Rope: one end tied. Use it again by the other thing.{law}");
        };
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
            shot: None,
        });
        self.haul.watch.tied += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player tied a rope between two things",
        );
        format!("Rope: tied.{law}")
    }

    /// What the wheel and the brake of each car do that a driven one has in
    /// tow, by its body, and of each that a winch takes in. Whoever is towed steers after the
    /// rope.
    pub(super) fn towed_cars(&self, physics: &dyn PhysicsPort) -> Vec<(BodyId, CarControls)> {
        let car_of = |body| {
            self.cars
                .iter()
                .find(|unit| unit.body == body && !unit.gone)
        };
        self.haul
            .tows
            .iter()
            .flat_map(|tow| {
                let [first, second] = tow.ends;
                [(tow, first, second), (tow, second, first)]
            })
            .filter_map(|(tow, behind, ahead)| {
                let towed = car_of(behind.body()?)?;
                if towed.driver.is_some() {
                    return None;
                }
                if tow.reels() {
                    // It rolls or slides whichever way it is pulled.
                    return Some((towed.body, CarControls::default()));
                }
                car_of(ahead.body()?)?.driver?;
                let (from, _) = behind.state(physics)?;
                let (to, _) = ahead.state(physics)?;
                let rotation = physics.body_state(towed.body).ok()?.transform.rotation;
                let way = rotation.inverse().rotate((to - from).as_vec3());
                // One that is towed by its tail only rolls.
                let steer = if behind.is_ahead() {
                    (way.x.atan2(-way.z) * STEERS_PER_RAD).clamp(-1.0, 1.0)
                } else {
                    0.0
                };
                let is_slack = from.distance(to) < tow.long_m(&self.haul.rules) * SLACK_BELOW;
                Some((
                    towed.body,
                    CarControls {
                        steer,
                        brake: if is_slack { SLACK_BRAKE } else { 0.0 },
                        ..CarControls::default()
                    },
                ))
            })
            .collect()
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
        let gravity_m_s2 = self.nature().gravity_m_s2;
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
            let own = frame.direction_to_world(player.character.velocity_over_ground());
            let force = rules.carries(
                load.mass_kg,
                off,
                state.linear_velocity.as_dvec3() - own,
                (frame.up, gravity_m_s2),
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
        let line_rules = self.lines.rules;
        self.haul.tows.retain_mut(|tow| {
            let [first, second] = tow.ends;
            let states = first.state(physics).zip(second.state(physics));
            let pulled = states.and_then(|((from, from_v), (to, to_v))| {
                let way = to - from;
                let along = way.normalize_or(DVec3::Y);
                let ends = (way.length(), (to_v - from_v).dot(along));
                let masses_kg = (first.mass_kg, second.mass_kg);
                let pull = match &mut tow.shot {
                    Some(shot) => shot.line.step(dt, ends, masses_kg, &line_rules),
                    None => Some(rules.rope_pull_n(ends.0, ends.1, masses_kg))
                        .filter(|pull| *pull <= rules.rope_breaks_n),
                };
                Some((from, to, along, pull?))
            });
            let Some((from, to, along, pull)) = pulled else {
                world.despawn(tow.entity);
                watch.parted += 1;
                return false;
            };
            if pull > 0.0 {
                let force = (along * pull).as_vec3();
                first.pull(force, from, physics);
                second.pull(-force, to, physics);
            }
            if let Some(transform) = world.get_mut::<Transform>(tow.entity) {
                *transform = stretched(from, to);
            }
            true
        });
        let players = &self.players;
        self.haul.begun.retain(|peer, _| players.contains_key(peer));
        self.haul.watch.ropes = self
            .haul
            .tows
            .iter()
            .filter_map(|tow| {
                let [first, second] = tow.ends;
                let (from, _) = first.state(physics)?;
                let (to, _) = second.state(physics)?;
                Some([Geodetic::from_ecef(from), Geodetic::from_ecef(to)])
            })
            .collect();
        if super::noise::winches_sound(context.clock) {
            for tow in self.haul.tows.iter().filter(|tow| tow.reels()) {
                if let Some((at, _)) = tow.ends[0].state(physics) {
                    self.noise.make(NoiseKind::Winch, at, 0.0);
                }
            }
        }
        self.haul.watch.lines_reeling = self.haul.tows.iter().filter(|tow| tow.reels()).count();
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
