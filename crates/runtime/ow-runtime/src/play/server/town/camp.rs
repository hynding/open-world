//! Sleeping out: in a tent of one's own on open ground, or in a car that stands still.
//!
//! A tent is an item. Using it from the bag pitches it just ahead, and it stays in the bag's
//! list all the while, so that nobody loses it who leaves the game with it up.

use super::Bed;
use crate::drain_mesh::TENT_M;
use crate::play::server::offered::Sight;
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_entity::Entity;
use ow_geo::{Geodetic, LocalFrame};
use ow_inventory::Effect;
use ow_math::DVec3;
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// How far ahead of whoever pitches it the middle of a tent is, in metres.
const AHEAD_M: f64 = 2.3;
/// How much room there has to be round its middle, in metres, and how much higher one of its
/// corners may be than another.
const CLEAR_M: f64 = 1.5;
const UNEVEN_M: f64 = 0.55;
/// How near its middle one can use it, in metres.
const REACH_M: f64 = 2.4;
/// How far from its middle the feet of whoever sleeps there are, toward its way in, and how far
/// to its right they lie, in metres.
const FEET_AT_M: (f64, f64) = (0.85, 0.27);
/// How fast a car may still roll for somebody to go to sleep in it, in metres per second.
const STANDS_M_S: f32 = 0.2;
/// From which hour until which a driver is told that they could, 0 to 24.
const NIGHT_H: (f64, f64) = (20.0, 6.0);
/// How long somebody reads what came of it, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// The colours tents are sewn in.
const CLOTH: [[f32; 4]; 4] = [
    [0.55, 0.17, 0.04, 1.0],
    [0.09, 0.24, 0.13, 1.0],
    [0.07, 0.2, 0.4, 1.0],
    [0.62, 0.45, 0.06, 1.0],
];

/// A tent that is up.
struct Tent {
    entity: Entity,
    body: Option<BodyId>,
    /// The ground under its middle.
    place: Geodetic,
    /// Which way its way in faces, in radians.
    faces_rad: f64,
}

/// The tents that are up, and who sleeps out, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CampWatch {
    /// Where the tents are.
    pub tents: Vec<Geodetic>,
    /// How many times somebody went to sleep in one, and in a car.
    pub slept: (u32, u32),
}

/// The tents that are up, each by whose it is.
#[derive(Default)]
pub(in crate::play::server) struct Camp {
    tents: BTreeMap<PeerId, Tent>,
    watch: CampWatch,
}

impl Tent {
    fn away_m(&self, place: Geodetic) -> f64 {
        self.place.to_ecef().distance(place.to_ecef())
    }

    /// Where somebody in it lies: their feet, and the way from their head to them.
    fn bed(&self) -> Bed {
        let ahead = ow_character::heading_vector(self.faces_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let out = ahead * FEET_AT_M.0 + right * FEET_AT_M.1;
        let frame = LocalFrame::at(self.place);
        Bed::Seen(Geodetic::from_ecef(frame.to_world(out)), self.faces_rad)
    }

    fn vanish(self, context: &mut ServerContext<'_>) {
        context.world.despawn(self.entity);
        if let Some(body) = self.body {
            let _ = context.ports.physics.remove_body(body);
        }
    }
}

fn solid(physics: &mut dyn PhysicsPort, place: Geodetic, faces_rad: f64) -> Option<BodyId> {
    let mut at = PlayServer::person_transform(place, faces_rad);
    let up = LocalFrame::at(place).up;
    at.translation += up * f64::from(TENT_M.y) * 0.35;
    let body = physics
        .create_body(BodyDesc::new(BodyKind::Static, at))
        .ok()?;
    // The walls lean in, so what one runs into is narrower than the ground it covers.
    let half_extents_m = ow_math::Vec3::new(TENT_M.x * 0.32, TENT_M.y * 0.35, TENT_M.z * 0.47);
    let shape = Shape::Cuboid { half_extents_m };
    if physics.add_collider(body, ColliderDesc::new(shape)).is_ok() {
        Some(body)
    } else {
        let _ = physics.remove_body(body);
        None
    }
}

impl PlayServer {
    /// Pitches a player's tent just ahead of them, or takes it down where it stands near them.
    /// Returns what to say about it.
    pub(super) fn pitch_tent(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> String {
        let Some(player) = self
            .players
            .get(&peer)
            .filter(|it| Self::has_hands_free(it))
        else {
            return "There is no room for a tent here.".to_owned();
        };
        if let Some(tent) = self.camp.tents.get(&peer) {
            return if tent.away_m(player.place) < REACH_M {
                self.packs_up(peer, context);
                "You pack up your tent.".to_owned()
            } else {
                "Your tent is up somewhere else. Go there to pack it up.".to_owned()
            };
        }
        let (here, facing_rad) = (player.place, player.character.facing_rad);
        let frame = LocalFrame::at(here);
        let ahead = ow_character::heading_vector(facing_rad);
        let right = DVec3::new(-ahead.z, 0.0, ahead.x);
        let middle = ahead * AHEAD_M;
        let (half_w, half_l) = (f64::from(TENT_M.x) * 0.5, f64::from(TENT_M.z) * 0.5);
        let corners = [
            (0.0, 0.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ];
        let mut heights = (f64::MAX, f64::MIN);
        let mut stands = None;
        for (aside, along) in corners {
            let at = middle + right * (aside * half_w) + ahead * (along * half_l);
            let Some(ground) = self.soft_ground_at(&frame, at, here.height_m) else {
                return "A tent needs open ground: grass, earth or sand.".to_owned();
            };
            stands = stands.or(Some(ground));
            heights = (
                heights.0.min(ground.height_m),
                heights.1.max(ground.height_m),
            );
        }
        let Some(place) = stands else {
            return "There is no room for a tent here.".to_owned();
        };
        if heights.1 - heights.0 > UNEVEN_M {
            return "The ground is too steep for a tent here.".to_owned();
        }
        let is_crowded = (self.camp.tents.values()).any(|tent| tent.away_m(place) < AHEAD_M);
        if is_crowded || !self.is_open(place, CLEAR_M) {
            return "There is no room for a tent here.".to_owned();
        }
        // On a slope it sits into the ground rather than over it.
        let place = Geodetic {
            height_m: place.height_m.min((heights.0 + heights.1) * 0.5),
            ..place
        };
        // Its way in faces whoever pitched it.
        let faces_rad = facing_rad + PI;
        let color = CLOTH[(peer.0 % CLOTH.len() as u64) as usize];
        let look = Appearance::Figure {
            kind: StandIn::Tent,
            size: TENT_M,
            color,
            ground_drop: 0.0,
            dents: Dents::NONE,
        };
        let at = Self::person_transform(place, faces_rad);
        let tent = Tent {
            entity: spawn_replicated(context.world, at, look).0,
            body: solid(context.ports.physics.as_mut(), place, faces_rad),
            place,
            faces_rad,
        };
        self.camp.tents.insert(peer, tent);
        let told = "a player pitched a tent";
        context.ports.telemetry.log(Severity::Info, "play", told);
        "You pitch your tent. Press E by it to sleep.".to_owned()
    }

    fn packs_up(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        if let Some(tent) = self.camp.tents.remove(&peer) {
            tent.vanish(context);
        }
    }

    /// Whose tent a player stands by.
    fn tent_by(&self, player: &Player) -> Option<PeerId> {
        if !Self::has_hands_free(player) {
            return None;
        }
        let tents = self.camp.tents.iter();
        tents
            .map(|(peer, tent)| (*peer, tent.away_m(player.place)))
            .filter(|(_, away_m)| *away_m < REACH_M)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(peer, _)| peer)
    }

    /// Whether a player stands by a tent that is up.
    pub(in crate::play::server) fn stands_by_a_tent(&self, player: &Player) -> bool {
        self.tent_by(player).is_some()
    }

    /// What the use control would do by a tent.
    pub(in crate::play::server) fn tent_prompt(
        &self,
        peer: PeerId,
        player: &Player,
    ) -> Option<String> {
        let whose = self.tent_by(player)?;
        let words = if whose == peer {
            "Press E to sleep in your tent, or C with E to pack it up"
        } else {
            "Press E to sleep in this tent"
        };
        Some(words.to_owned())
    }

    /// The tent those words are about.
    pub(in crate::play::server) fn tent_sight(&self, player: &Player) -> Option<Sight> {
        let tent = self.camp.tents.get(&self.tent_by(player)?)?;
        Some(Sight::Entity(tent.entity))
    }

    /// The use control by a tent, `crouches` if they stoop. Returns whether the press was used
    /// up.
    pub(in crate::play::server) fn use_tent(
        &mut self,
        peer: PeerId,
        crouches: bool,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let found = self.players.get(&peer).and_then(|it| self.tent_by(it));
        let Some(whose) = found else {
            return false;
        };
        if crouches {
            if whose == peer {
                self.packs_up(peer, context);
            }
            return whose == peer;
        }
        let bed = self.camp.tents.get(&whose).map_or(Bed::None, Tent::bed);
        let sleeps = self.lies_down_outside(peer, bed, context);
        self.camp.watch.slept.0 += u32::from(sleeps);
        true
    }

    /// Whether a player sits at the wheel of a car one can sleep in, and it stands.
    fn could_sleep_in_car(&self, player: &Player) -> bool {
        let unit = player.driving.and_then(|index| self.cars.get(index));
        player.asleep.is_none()
            && self.has_nights()
            && unit.is_some_and(|unit| {
                !unit.kind.is_open() && unit.car.speed_m_s.abs() < STANDS_M_S && !unit.gone
            })
    }

    /// What somebody is told at night who sits in a car that stands.
    pub(in crate::play::server) fn car_bed_prompt(
        &self,
        player: &Player,
        hour: f64,
    ) -> Option<&'static str> {
        let is_night = hour > NIGHT_H.0 || hour < NIGHT_H.1;
        (is_night && self.could_sleep_in_car(player))
            .then_some("Press E to get out, or C with E to sleep in the car")
    }

    /// The use control of somebody who stoops at the wheel. Returns whether they went to sleep.
    pub(in crate::play::server) fn sleeps_in_car(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let could = (self.players.get(&peer)).is_some_and(|it| self.could_sleep_in_car(it));
        if !could {
            return false;
        }
        if self.lies_down_outside(peer, Bed::None, context) {
            self.camp.watch.slept.1 += 1;
        }
        true
    }

    /// Has a player go to sleep away from home. Where the night cannot pass it only rests them.
    /// Returns whether they sleep.
    fn lies_down_outside(
        &mut self,
        peer: PeerId,
        bed: Bed,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let now_s = context.clock.simulated_seconds();
        let said = if self.has_nights() {
            let until = self.sleeps_until(self.hour(now_s));
            self.falls_asleep(peer, until, bed)
        } else {
            self.rest_up(peer);
            Some("You rest for a while and feel better.".to_owned())
        };
        let Some(said) = said else {
            return true;
        };
        if let Some(player) = self.players.get_mut(&peer) {
            player.said = Some((said, now_s + TOLD_FOR_S));
        }
        false
    }

    /// One tick of the tents: those whose owner has left, or has sold theirs, are taken down.
    pub(in crate::play::server) fn step_camp(&mut self, context: &mut ServerContext<'_>) {
        let left: Vec<PeerId> = (self.camp.tents.keys().copied())
            .filter(|peer| !self.has_one_that(*peer, Effect::Tent))
            .collect();
        for peer in left {
            self.packs_up(peer, context);
        }
        let tents = self.camp.tents.values();
        self.camp.watch.tents = tents.map(|tent| tent.place).collect();
        context.world.insert_resource(self.camp.watch.clone());
    }
}
