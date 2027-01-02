//! What the use control would do something with just now, for a client to draw a frame round.
//!
//! The words of a prompt say what would happen; this says with which of the things about. It
//! asks the same questions in the same order as [`PlayServer::prompt`] does and stops at the
//! one whose words were said, so that the frame can never stand round anything else.

use super::uses;
use super::{CAR_REACH_M, PlayServer, Player};
use ow_entity::{Entity, World};
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_session::{NetId, Offered, OfferedPlace, Replicated};

/// How wide, how high and how deep something is, in metres.
pub(super) type Size = (f64, f64, f64);

/// What takes two or more to fill it, and what seats one.
pub(super) const BENCH_M: Size = (1.7, 0.9, 0.6);
pub(super) const CHAIR_M: Size = (0.55, 0.95, 0.55);
/// People as they stand, sit and lie.
pub(super) const PERSON_M: Size = (0.75, 1.85, 0.6);
pub(super) const SITTING_M: Size = (0.75, 1.4, 0.9);
pub(super) const LYING_M: Size = (1.8, 0.45, 1.8);
/// The things of a playground.
pub(super) const SWINGS_M: Size = (3.6, 2.5, 1.6);
pub(super) const SLIDE_M: Size = (0.9, 2.6, 4.2);
pub(super) const SEESAW_M: Size = (3.4, 1.0, 0.6);
pub(super) const BARS_M: Size = (1.2, 2.3, 3.4);
pub(super) const DOME_M: Size = (3.6, 1.7, 3.6);
pub(super) const BOARD_M: Size = (0.8, 1.3, 3.4);
/// What one plays at on the pier.
pub(super) const MACHINE_M: Size = (0.9, 1.9, 0.9);
pub(super) const STALL_M: Size = (3.2, 2.6, 1.6);
pub(super) const COVER_M: Size = (0.8, 0.12, 0.8);
pub(super) const FLOWERS_M: Size = (0.45, 0.5, 0.45);
pub(super) const MOD_PLACE_M: Size = (1.2, 1.8, 1.2);
pub(super) const RIDE_DOOR_M: Size = (1.0, 2.0, 1.0);
pub(super) const BUS_DOOR_M: Size = (1.1, 2.1, 0.3);
pub(super) const TAP_M: Size = (0.3, 0.3, 0.3);
pub(super) const BED_M: Size = (1.6, 0.8, 2.1);
pub(super) const THING_M: Size = (0.6, 0.5, 0.6);
/// A front door, and how far behind the step before it that is, in metres.
/// What somebody mends who has walked up to it.
const SUPPLY_SIGHT_M: Size = (0.9, 1.6, 0.9);
const DOOR_M: Size = (1.05, 2.15, 0.2);
const DOOR_BEHIND_STEP_M: f64 = 0.75;

/// What a player could use, as the server knows it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sight {
    /// Something clients are shown, by its place in the world.
    Entity(Entity),
    /// The same by its number on the network.
    Net(NetId),
    /// A part of what always stands there: the middle of its foot, the compass direction it
    /// faces in radians, and how large it is.
    Spot(Geodetic, f64, Size),
}

impl Sight {
    pub(super) fn spot(foot: Geodetic, heading_rad: f64, size_m: Size) -> Self {
        Self::Spot(foot, heading_rad, size_m)
    }

    /// The front door behind a step that somebody stands on who comes out, looking so.
    pub(super) fn door(step: Geodetic, outward_rad: f64) -> Self {
        let frame = ow_geo::LocalFrame::at(step);
        let behind = ow_character::heading_vector(outward_rad) * -DOOR_BEHIND_STEP_M;
        let foot = Geodetic::from_ecef(frame.to_world(behind));
        Self::Spot(foot, outward_rad, DOOR_M)
    }

    /// The same as a client is told it.
    fn told(self, world: &World) -> Option<Offered> {
        Some(match self {
            Self::Net(id) => Offered::Thing(id),
            Self::Entity(entity) => Offered::Thing(world.get::<Replicated>(entity)?.id),
            Self::Spot(foot, heading_rad, (wide_m, high_m, deep_m)) => {
                Offered::Place(OfferedPlace {
                    foot: foot.to_ecef(),
                    heading_rad: heading_rad as f32,
                    size_m: [wide_m as f32, high_m as f32, deep_m as f32],
                })
            }
        })
    }
}

impl PlayServer {
    /// What the use control would do something with when a player's prompt is this, if it is
    /// one thing that can be pointed at.
    pub(super) fn offered(
        &self,
        (world, physics): (&World, &dyn PhysicsPort),
        (peer, player): (PeerId, &Player),
        (hour, seconds): (f64, f64),
        prompt: &str,
    ) -> Option<Offered> {
        // Only what E would do, and only to somebody who is not at something already.
        let is_idle = player.is_on_own_feet()
            && player.character.is_alive()
            && player.sits.is_none()
            && player.looks.is_none()
            && player.at_play.is_none()
            && player.at_pier.is_none()
            && player.at_chess.is_none()
            && player.on_rings.is_none()
            && player.along.is_none()
            && !player.is_below();
        // At a machine: what its hook or its forks would take.
        if let Some(sight) = self.machine_load_sight(physics, player) {
            return sight.told(world);
        }
        if !is_idle || !prompt.contains("Press E") {
            return None;
        }
        self.sight(physics, (peer, player), (hour, seconds), prompt)?
            .told(world)
    }

    fn sight(
        &self,
        physics: &dyn PhysicsPort,
        (peer, player): (PeerId, &Player),
        (hour, seconds): (f64, f64),
        prompt: &str,
    ) -> Option<Sight> {
        let is = |words: Option<String>| words.is_some_and(|words| words == prompt);
        if is(self.rescue_prompt(peer, player))
            || is(self.friend_line_prompt(peer, player, physics))
            || is(self.far_prompt(peer, player))
        {
            return None;
        }
        if is(self.lift_prompt(player)) {
            return self.lift_sight(player);
        }
        if is(self.mission_prompt(player)) {
            return self.mission_sight(player);
        }
        if is(self.offer_prompt(peer, player)) {
            return self.giver_sight(peer, player);
        }
        if is(self.bus_prompt(player, peer)) {
            return self.bus_sight(player);
        }
        if is(self.aid_prompt(player)) {
            return self.aid_sight(player);
        }
        if is(self.meter_prompt(peer, player, seconds)) {
            return self.meter_sight(peer, player, seconds);
        }
        if is(self.fixture_prompt(player, hour)) {
            return self.fixture_sight(player);
        }
        if is(self.craft_prompt(physics, player)) {
            return self.craft_sight(player);
        }
        if is(self.hitch_prompt(player).map(str::to_owned)) {
            return self.hitch_sight(player);
        }
        if prompt.starts_with("Press E to drive") || prompt.starts_with("Press E to look over") {
            return self.car_sight(player);
        }
        self.small_sight(physics, (peer, player), seconds, prompt)
    }

    /// The car a player could drive.
    fn car_sight(&self, player: &Player) -> Option<Sight> {
        let here = player.place.to_ecef();
        self.cars
            .iter()
            .filter(|unit| !unit.gone && unit.driver.is_none())
            .filter(|unit| !player.behind_walls.has(unit.net_id))
            .map(|unit| (unit.away_m(here), unit.net_id))
            .filter(|(away_m, _)| *away_m <= CAR_REACH_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, net_id)| Sight::Net(net_id))
    }

    /// What is about besides vehicles and doors.
    fn small_sight(
        &self,
        physics: &dyn PhysicsPort,
        (peer, player): (PeerId, &Player),
        seconds: f64,
        prompt: &str,
    ) -> Option<Sight> {
        let is = |words: Option<String>| words.is_some_and(|words| words == prompt);
        if is(self.ride_prompt(peer)) || is(self.breakdown_prompt(peer, player)) {
            return None;
        }
        if is(self.occasion_prompt(peer, player)) {
            return self.occasion_sight(peer, player);
        }
        if is(self.surprise_prompt(player)) {
            return self.surprise_sight(player);
        }
        if is(self.supply_prompt(peer, player)) {
            let at = self.supply_place(player)?;
            return Some(Sight::spot(at, 0.0, SUPPLY_SIGHT_M));
        }
        if is(self.lying_prompt(player)) {
            return self.lying_sight(player);
        }
        if is(self.mod_prompt(player)) {
            return self.mod_place_sight(player);
        }
        if is(self.placed_person_prompt(player)) {
            return self.placed_person_sight(player);
        }
        if is(self.train_prompt(player, seconds)) {
            return self.train_sight(player);
        }
        if is(self.ice_cream_prompt(player)) {
            return None;
        }
        if is(self.town_prompt(peer, player, (self.hour(seconds), seconds))) {
            return self.town_sight(peer, player, prompt);
        }
        if is(self.pet_prompt(player, peer)) {
            return self.pet_sight(player, peer, false);
        }
        if is(self.telescope_prompt(player)) {
            return self.telescope_sight(player);
        }
        if is(self.pier_prompt(player, self.hour(seconds))) {
            return self.pier_sight(player);
        }
        if is(self.chess_prompt(player)) {
            return self.chess_sight(player);
        }
        if is(self.rings_prompt(player)) {
            return self.ring_sight(player);
        }
        if is(self.playground_prompt(player)) {
            return self.playground_sight(player);
        }
        if is(self.board_prompt(player)) {
            return self.board_sight(player);
        }
        if is(self.exercise_prompt(player)) {
            return self.exercise_sight(player);
        }
        if is(self.drain_prompt(player)) {
            return self.cover_sight(player);
        }
        if is(self.tent_prompt(peer, player)) {
            return self.tent_sight(player);
        }
        if is(self.drink_prompt(player)) {
            return self.drink_sight(player);
        }
        if is(self.usable_prompt(player, uses::Before::Meant)) {
            return self.usable_sight(player, uses::Before::Meant);
        }
        if is(self.bench_prompt(player)) {
            return self.bench_sight(player);
        }
        if is(self.fruit_prompt(player, seconds)) {
            return self.fruit_sight(player, seconds);
        }
        if is(self.bed_prompt(peer, player)) {
            return self.bed_sight(peer, player);
        }
        if is(self.flower_prompt(peer, player)) {
            return self.flower_sight(peer);
        }
        if is(self.usable_prompt(player, uses::Before::Near)) {
            return self.usable_sight(player, uses::Before::Near);
        }
        if is(self.friend_prompt(peer, player)) {
            return self.friend_sight(peer, player);
        }
        if is(self.company_prompt(peer, player)) {
            return self.company_sight(peer, player);
        }
        if is(self.loose_prompt(physics, player)) {
            return self.loose_sight(physics, player);
        }
        if is(self.own_pet_prompt(player, peer, true)) {
            return self.pet_sight(player, peer, true);
        }
        None
    }
}
