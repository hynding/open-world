//! Lines shot from a launcher.
//!
//! The first shot hooks one end to whatever it meets: the ground, a wall, a tree, a car or
//! something loose. The second hooks the other end to something else, and the line is out
//! between the two. A winch in it takes it in when its owner says so, so that a car comes to a
//! wall, two cars come to each other or a crate goes up to a roof. From then on it is a rope
//! like any other: what it pulls with is in [`super::haul`].

use super::craft::{GRIP_HEIGHT_M, RAY_STEP_M, frame_under};
use super::haul::{End, Hold, Shot, TOLD_FOR_S, Tow, stretched};
use super::lifters::Head;
use super::{PlayServer, Player, terrain_at};
use crate::{ServerContext, spawn_replicated};
use ow_character::{HOLDS_FAST_KG, Line, LineRules, heading_vector};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::Effect;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, PlayerInput, PrimitiveShape, Throws};
use ow_sound::NoiseKind;
use std::collections::BTreeMap;

/// How fast a hook flies as far as showing where it goes is concerned, in metres per second:
/// so fast that its way is straight.
const FLIES_M_S: f32 = 400.0;
/// How thick a line is drawn, in metres.
const THICK_M: f32 = 0.025;
const COLOR: [f32; 4] = [0.09, 0.1, 0.11, 1.0];
/// A line whose ends are nearer to each other than this holds nothing, in metres.
const LEAST_M: f64 = 0.3;

/// The line of somebody who has hooked one end of it: where that is, and the line as it is
/// drawn from there to their hand.
struct Cast {
    end: End,
    entity: Entity,
}

/// What a hook meets.
pub(super) struct Met {
    /// Whose body it is, if it is one.
    pub(super) body: Option<BodyId>,
    /// Where, in Earth-centred metres.
    pub(super) at: DVec3,
    /// Which way the surface there looks, a unit direction in the world.
    pub(super) normal: Vec3,
}

/// The lines that hang from the launchers of players.
pub(super) struct Lines {
    pub(super) rules: LineRules,
    cast: BTreeMap<PeerId, Cast>,
}

impl Lines {
    pub(super) fn new(rules: LineRules) -> Self {
        Self {
            rules,
            cast: BTreeMap::new(),
        }
    }
}

fn drawn(from: DVec3, to: DVec3) -> (Transform, Appearance) {
    let look = Appearance::Primitive {
        shape: PrimitiveShape::Cuboid,
        size: Vec3::new(THICK_M, THICK_M, 1.0),
        color: COLOR,
    };
    (stretched(from, to), look)
}

/// Which way a player looks, a unit direction in the world.
pub(super) fn aim_of(player: &Player, input: &PlayerInput) -> DVec3 {
    let pitch = f64::from(input.pitch_rad);
    let ahead = heading_vector(f64::from(input.heading_rad));
    let aim = ahead * pitch.cos() + DVec3::Y * pitch.sin();
    frame_under(player.place).direction_to_world(aim)
}

/// Where the hand of a player is, in Earth-centred metres.
fn hand_of(player: &Player) -> DVec3 {
    let up = DVec3::new(0.0, player.place.height_m + GRIP_HEIGHT_M, 0.0);
    frame_under(player.place).to_world(up)
}

impl PlayServer {
    /// Whether a player has a launcher ready in the hand.
    pub(super) fn has_launcher(&self, player: &Player) -> bool {
        let held = player.inventory.held(&self.town.catalogue);
        self.lines.rules.enabled >= 0.5
            && held.is_some_and(|item| item.effect == Effect::Line)
            && Self::has_hands_free(player)
            && player.holds.is_none()
            && !player.fighter.bout.is_guarding()
    }

    /// Where the hook of a launcher in the hand would go, for the ring that shows it.
    pub(super) fn line_throws(&self, player: &Player) -> Option<Throws> {
        self.has_launcher(player).then_some(Throws {
            speed_m_s: FLIES_M_S,
            holds_m2_kg: 0.0,
            from_m: GRIP_HEIGHT_M as f32,
        })
    }

    /// What can be done with a launcher in the hand.
    pub(super) fn line_prompt(&self, peer: PeerId, name: &str) -> String {
        if let Some(prompt) = self.lifter_prompt(peer, name) {
            return prompt;
        }
        if self.lines.cast.contains_key(&peer) {
            return format!("{name}. R hooks the other end. C with R lets it go");
        }
        let mut own = self.haul.tows.iter().filter_map(|tow| tow.shot);
        let out = own.clone().filter(|shot| shot.by == peer).count();
        if out == 0 {
            return if self.lifters.rules.enabled >= 0.5 {
                format!("{name}. R hooks a line where you look. Q with C: balloons and thrusters")
            } else {
                format!("{name}. R hooks one end of a line where you look")
            };
        }
        let reels = own.any(|shot| shot.by == peer && shot.line.reels);
        let winch = if reels {
            "Q stops the winch"
        } else {
            "Q takes them in"
        };
        format!("{name}: {out} out. {winch}. C with R lets them go")
    }

    /// The strike control with a launcher in the hand: hooks an end of a line, or hangs a
    /// balloon or a thruster, where the player looks, or lets go of all they have out of that
    /// kind when they stoop. Returns whether the press was
    /// used up.
    pub(super) fn shoot_line(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if !self.has_launcher(player) {
            return false;
        }
        let head = self.lifters.head_of(peer);
        let said = match (head, input.crouch) {
            (Head::Line, true) => self.let_lines_go(peer, context),
            (Head::Line, false) => self.hook_end(peer, input, context),
            (_, true) => self.let_go_said(peer, head, context),
            (_, false) => self.hang_lifter(peer, input, context),
        };
        let now = context.clock.simulated_seconds();
        if let Some(player) = self.players.get_mut(&peer)
            && !said.is_empty()
        {
            player.said = Some((said, now + TOLD_FOR_S));
        }
        true
    }

    /// The push control with a launcher in the hand: has the winches of the player's lines take
    /// them in, or stops them. Returns whether the press was used up.
    pub(super) fn turn_winches(&mut self, peer: PeerId) -> bool {
        let is_ready = self
            .players
            .get(&peer)
            .is_some_and(|player| self.has_launcher(player));
        if !is_ready {
            return false;
        }
        let place = self.players.get(&peer).map(hand_of);
        let own = |shot: &&mut Shot| shot.by == peer;
        let shots = || self.haul.tows.iter().filter_map(|tow| tow.shot);
        let reels = !shots().any(|shot| shot.by == peer && shot.line.reels);
        let mut turned = false;
        for shot in self
            .haul
            .tows
            .iter_mut()
            .filter_map(|tow| tow.shot.as_mut())
        {
            if own(&shot) {
                shot.line.reels = reels;
                turned = true;
            }
        }
        if let Some(place) = place.filter(|_| turned) {
            self.noise.make(NoiseKind::Ratchet, place, 0.0);
        }
        // With no line out a push is a push.
        turned
    }

    /// Lets go of everything a player has shot. Returns what to say about it.
    fn let_lines_go(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let mut gone = 0;
        if let Some(cast) = self.lines.cast.remove(&peer) {
            context.world.despawn(cast.entity);
            gone += 1;
        }
        self.haul.tows.retain(|tow| {
            let goes = tow.shot.is_some_and(|shot| shot.by == peer);
            if goes {
                context.world.despawn(tow.entity);
                gone += 1;
            }
            !goes
        });
        if gone == 0 {
            "You have no line out.".to_owned()
        } else {
            "You let your lines go.".to_owned()
        }
    }

    /// What a hook that is shot from a hand along `aim`, a unit direction in the world, meets
    /// first within the length of a line.
    fn hook_meets(
        &self,
        (hand, aim): (DVec3, DVec3),
        own: Option<BodyId>,
        physics: &dyn PhysicsPort,
    ) -> Option<Met> {
        let range_m = self.lines.rules.range_m;
        let hit = physics.raycast(hand, aim.as_vec3(), range_m, own);
        let until_m = hit.as_ref().map_or(range_m, |hit| hit.distance_m);
        // The terrain from its own data, as everything that is thrown meets it.
        let mut along_m = RAY_STEP_M;
        while along_m < until_m {
            let at = hand + aim * along_m;
            let place = Geodetic::from_ecef(at);
            let is_under = terrain_at(&self.ground, place)
                .is_some_and(|(height_m, _)| place.height_m < height_m);
            if is_under {
                return Some(Met {
                    body: None,
                    at,
                    normal: LocalFrame::at(place).up.as_vec3(),
                });
            }
            along_m += RAY_STEP_M;
        }
        hit.map(|hit| Met {
            body: Some(hit.body),
            at: hand + aim * hit.distance_m,
            normal: hit.normal,
        })
    }

    /// Turns a player to where they look and shoots a hook that way. Returns what it meets.
    pub(super) fn hook_along(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &ServerContext<'_>,
    ) -> Option<Met> {
        let player = self.players.get_mut(&peer)?;
        player.character.facing_rad = f64::from(input.heading_rad);
        let (hand, own) = (hand_of(player), player.body);
        let aim = aim_of(player, input);
        self.noise.make(NoiseKind::Hook, hand, 0.0);
        self.hook_meets((hand, aim), own, context.ports.physics.as_ref())
    }

    /// The end of a line that holds a body at a place in the world, and what the law says to it.
    /// None for whoever is alive.
    pub(super) fn end_on(
        &mut self,
        peer: PeerId,
        body: BodyId,
        at: DVec3,
        context: &mut ServerContext<'_>,
    ) -> Option<(End, &'static str)> {
        let is_alive = self.wildlife.is_an_animal(body)
            || self
                .players
                .values()
                .any(|player| player.body == Some(body));
        if is_alive {
            return None;
        }
        let mut law = "";
        let mut held = body;
        if let Some(key) = self.kerb.key_of(body) {
            let index = self.wake(key, context)?;
            held = self.cars.get(index)?.body;
            law = self.offend_if_seen(peer, ow_agents::Offence::TakeCar, context);
        }
        let physics = context.ports.physics.as_ref();
        let prop = self.props.iter().find(|prop| prop.body == held);
        let car = self
            .cars
            .iter()
            .find(|unit| !unit.gone && unit.body == held);
        let mass_kg = if let Some(prop) = prop {
            f64::from(prop.mass_kg)
        } else if let Some(car) = car {
            car.made.mass_kg
        } else if self.damage.loose().any(|loose| loose == held) {
            f64::from(physics.body_mass(held).ok()?.mass_kg)
        } else {
            HOLDS_FAST_KG
        };
        let state = physics.body_state(held).ok()?;
        let arm = (at - state.transform.translation).as_vec3();
        let at_m = state.transform.rotation.inverse().rotate(arm);
        Some((End::on(held, at_m, mass_kg), law))
    }

    /// Hooks the next end of a player's line where they look. Returns what to say about it.
    fn hook_end(
        &mut self,
        peer: PeerId,
        input: &PlayerInput,
        context: &mut ServerContext<'_>,
    ) -> String {
        let rules = self.lines.rules;
        let Some(hand) = self.players.get(&peer).map(hand_of) else {
            return String::new();
        };
        let Some(Met { body, at, .. }) = self.hook_along(peer, input, context) else {
            return format!("Nothing to hook there within {:.0} m.", rules.range_m);
        };
        let ground = End {
            hold: Hold::Ground(at),
            mass_kg: HOLDS_FAST_KG,
        };
        let end = match body {
            Some(body) => self.end_on(peer, body, at, context),
            None => Some((ground, "")),
        };
        let Some((end, law)) = end else {
            return "The hook finds no hold there.".to_owned();
        };
        let physics = context.ports.physics.as_ref();
        let Some(cast) = self.lines.cast.get(&peer) else {
            let (place, look) = drawn(at, hand);
            let (entity, _) = spawn_replicated(context.world, place, look);
            self.lines.cast.insert(peer, Cast { end, entity });
            return format!("One end holds. Now shoot the other.{law}");
        };
        let (first, entity) = (cast.end, cast.entity);
        let Some((from, _)) = first.state(physics) else {
            context.world.despawn(entity);
            self.lines.cast.remove(&peer);
            return "What the other end held is gone.".to_owned();
        };
        if first.mass_kg >= HOLDS_FAST_KG && end.mass_kg >= HOLDS_FAST_KG {
            return "Neither of the two would move. Hook something that can.".to_owned();
        }
        let long_m = from.distance(at);
        if first.body().is_some() && first.body() == end.body() || long_m < LEAST_M {
            return "Hook the other end to something else.".to_owned();
        }
        if long_m > rules.range_m {
            return format!(
                "That is too far from the other end. A line is {:.0} m.",
                rules.range_m
            );
        }
        self.lines.cast.remove(&peer);
        self.haul.tows.push(Tow {
            ends: [first, end],
            entity,
            shot: Some(Shot {
                by: peer,
                line: Line {
                    long_m,
                    reels: false,
                },
            }),
        });
        self.haul.watch.lines_shot += 1;
        self.drop_oldest(peer, context);
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player shot a line of {long_m:.0} m between two things"),
        );
        format!("The line is out. Q takes it in.{law}")
    }

    /// Lets go of a player's oldest line when they have more out than anyone may.
    fn drop_oldest(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let is_own = |tow: &Tow| tow.shot.is_some_and(|shot| shot.by == peer);
        let most = self.lines.rules.most.max(1.0) as usize;
        if self.haul.tows.iter().filter(|tow| is_own(tow)).count() > most
            && let Some(index) = self.haul.tows.iter().position(is_own)
        {
            context.world.despawn(self.haul.tows.remove(index).entity);
        }
    }

    /// One tick of the lines that have one end hooked, and of those whose owner has gone.
    pub(super) fn step_lines(&mut self, context: &mut ServerContext<'_>) {
        let players = &self.players;
        let physics = context.ports.physics.as_ref();
        let world = &mut *context.world;
        let range_m = self.lines.rules.range_m;
        self.lines.cast.retain(|peer, cast| {
            let ends = players
                .get(peer)
                .filter(|player| Self::has_hands_free(player))
                .map(hand_of)
                .zip(cast.end.state(physics))
                .map(|(hand, (at, _))| (at, hand))
                .filter(|(at, hand)| at.distance(*hand) <= range_m);
            let Some((at, hand)) = ends else {
                world.despawn(cast.entity);
                return false;
            };
            if let Some(transform) = world.get_mut::<Transform>(cast.entity) {
                *transform = stretched(at, hand);
            }
            true
        });
        self.haul.tows.retain(|tow| {
            let stays = tow.shot.is_none_or(|shot| players.contains_key(&shot.by));
            if !stays {
                world.despawn(tow.entity);
            }
            stays
        });
    }
}
