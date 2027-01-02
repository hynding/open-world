//! Friends taken up on the line of a helicopter that one of them flies.
//!
//! Whoever stands, swims or holds on to a cliff under the helicopter of a friend, which hangs
//! nearly still over them, can take its line with the use control. They come up on it wherever
//! the helicopter goes meanwhile, and then ride along like anybody who got in on the ground.
//! It is theirs to say, not the pilot's: nobody is lifted away who did not ask for it. In the
//! same way whoever rides along goes down on the line, to the ground, a roof or the water.

use super::super::craft::{Craft, CraftUnit};
use super::super::noise::winches_sound;
use super::super::town::{Panel, apart};
use super::super::{PlayServer, Player};
use super::crew::{HELD_UP_M, HOOK_DOWN_M, Line, raised};
use super::helper::{LINE_M, SLOW_M_S};
use super::{ABOARD_AT_M, Fetched};
use crate::ServerContext;
use ow_character::Mode;
use ow_entity::Entity;
use ow_geo::Geodetic;
use ow_math::{Transform, hypot};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, NetId, StandIn};
use ow_sound::NoiseKind;

/// How far over the feet of somebody it is clear of their own head, and how far short of the
/// helicopter, in metres, that nothing may be in the way of the line.
const OVER_HEAD_M: f64 = 2.1;
const SHORT_OF_IT_M: f64 = 2.5;

/// Somebody on their way up.
pub(super) struct Haul {
    peer: PeerId,
    /// The helicopter, and the seat that is kept for them.
    vehicle: NetId,
    seat: usize,
    line: Line,
    /// Whether they are on their way down.
    is_down: bool,
}

/// How near to what is under them somebody steps off the line, in metres.
const STEPS_OFF_M: f64 = 0.15;

/// A helicopter that is in the air, and could be hung from.
fn flies(unit: &CraftUnit) -> bool {
    matches!(
        unit.craft,
        Craft::Helicopter {
            on_ground: false,
            wrecked: false,
            ..
        }
    )
}

/// Whether somebody is on their way down on a line.
fn hauls_down(hauls: &[Haul], peer: PeerId) -> bool {
    let mut hauls = hauls.iter();
    hauls.any(|haul| haul.peer == peer && haul.is_down)
}

impl PlayServer {
    /// The seats of a vehicle kept for those who are on their way up to it.
    pub(in crate::play::server) fn seats_kept(
        &self,
        vehicle: NetId,
    ) -> impl Iterator<Item = usize> + '_ {
        let hauls = self.far.hauls.iter();
        hauls
            .filter(move |haul| haul.vehicle == vehicle)
            .map(|haul| haul.seat)
    }

    /// The friend over a player whose line they could take: their helicopter, the seat that is
    /// free in it, and who flies it.
    fn line_over(&self, peer: PeerId, player: &Player) -> Option<(NetId, usize, PeerId)> {
        let may = player.is_on_own_feet()
            && player.hurt.is_none()
            && player.asleep.is_none()
            && player.world_known
            && player.character.is_alive()
            && player.holds.is_none()
            && player.lifts.is_none()
            && player.panel == Panel::Closed
            && player.character.mode != Mode::Falling;
        if !may {
            return None;
        }
        self.friends.of(peer).iter().find_map(|(friend, _)| {
            let unit = self.ridden(self.players.get(friend)?)?;
            let (over_m, up_m) = apart(player.place, unit.place);
            let velocity = unit.craft.velocity();
            let is_over = flies(unit)
                && over_m <= self.far.rules.craft_reach_m
                && (LINE_M.0..=LINE_M.1).contains(&up_m)
                && hypot(velocity.x, velocity.z) < SLOW_M_S
                && !self.has_line_taken(unit.entity);
            let seat = is_over.then(|| self.free_seat_of(*friend, unit.net_id))??;
            Some((unit.net_id, seat, *friend))
        })
    }

    /// Whether a roof, a deck or a tree is between somebody and what hangs over them.
    fn is_roofed(from: Geodetic, to: Geodetic, physics: &dyn PhysicsPort) -> bool {
        let from = raised(from, OVER_HEAD_M).to_ecef();
        let way = to.to_ecef() - from;
        let far_m = way.length() - SHORT_OF_IT_M;
        far_m > 0.0
            && physics
                .raycast(from, way.normalize_or(way).as_vec3(), far_m, None)
                .is_some()
    }

    /// Whether somebody goes up or down on the line of a helicopter, which then lifts nothing
    /// else with it.
    pub(in crate::play::server) fn has_somebody_on_line(&self, helicopter: NetId) -> bool {
        let mut hauls = self.far.hauls.iter();
        hauls.any(|haul| haul.vehicle == helicopter)
    }

    /// Whether a load or the water bucket hangs on the line of a helicopter.
    fn has_line_taken(&self, helicopter: Entity) -> bool {
        self.slings.carries(helicopter) || self.buckets.hangs_under(helicopter)
    }

    /// What somebody under or over a friend with a line, or on it, is told.
    pub(in crate::play::server) fn friend_line_prompt(
        &self,
        peer: PeerId,
        player: &Player,
        physics: &dyn PhysicsPort,
    ) -> Option<String> {
        if self.far.hauls.iter().any(|haul| haul.peer == peer) {
            let goes_down = hauls_down(&self.far.hauls, peer);
            return Some(
                if goes_down {
                    "You are going down on the line. Press E to let go"
                } else {
                    "You are coming up on the line. Press E to let go"
                }
                .to_owned(),
            );
        }
        if let Some(unit) = self.ridden(player).filter(|unit| flies(unit)) {
            let mut hauls = self.far.hauls.iter();
            if let Some(haul) = hauls.find(|haul| haul.vehicle == unit.net_id) {
                let name = self.friends.name(peer, haul.peer);
                return Some(if haul.is_down {
                    format!("{name} is going down on the line. Hold still")
                } else {
                    format!("{name} is coming up on the line. Hold still")
                });
            }
            return self.friends.of(peer).iter().find_map(|(friend, _)| {
                let below = self.players.get(friend)?;
                let (vehicle, ..) = self.line_over(*friend, below)?;
                let is_mine = vehicle == unit.net_id;
                (is_mine && !Self::is_roofed(below.place, unit.place, physics)).then(|| {
                    let name = self.friends.name(peer, *friend);
                    format!("{name} can take your line. Hold still")
                })
            });
        }
        let (vehicle, _, friend) = self.line_over(peer, player)?;
        let unit = self.crafts.iter().find(|unit| unit.net_id == vehicle)?;
        if Self::is_roofed(player.place, unit.place, physics) {
            return None;
        }
        let name = self.friends.name(peer, friend);
        Some(format!("Press E to go up on the line to {name}"))
    }

    /// The use control under the helicopter of a friend, or on its line. Returns whether it was
    /// for that.
    pub(in crate::play::server) fn use_friend_line(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        if let Some(index) = self.far.hauls.iter().position(|haul| haul.peer == peer) {
            let haul = self.far.hauls.remove(index);
            self.lets_go_of_line(haul, context);
            return true;
        }
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let Some((vehicle, seat, _)) = self.line_over(peer, player) else {
            return false;
        };
        let feet = player.place;
        let Some(over) = self.crafts.iter().find(|unit| unit.net_id == vehicle) else {
            return false;
        };
        let over = over.place;
        if Self::is_roofed(feet, over, context.ports.physics.as_ref()) {
            return false;
        }
        // A crew that was on its way to them is not needed.
        self.call_off(peer, context);
        self.let_go_of(peer, context);
        let hook = raised(over, -HOOK_DOWN_M);
        let out_m = (hook.height_m - feet.height_m - HELD_UP_M).max(ABOARD_AT_M);
        let line = Line::from(hook, out_m, context.world);
        if let Some(player) = self.players.get_mut(&peer) {
            player.fetched = Some(Fetched { from: feet });
        }
        self.far.hauls.push(Haul {
            peer,
            vehicle,
            seat,
            line,
            is_down: false,
        });
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            "a player took the line of a friend's helicopter",
        );
        true
    }

    /// The helicopter on whose line a player who rides along could go down, their seat, and how
    /// high what is under it is, in metres.
    pub(in crate::play::server) fn could_go_down(
        &self,
        peer: PeerId,
    ) -> Option<(NetId, usize, f64)> {
        let along = self.players.get(&peer)?.along?;
        let mut crafts = self.crafts.iter();
        let unit = crafts.find(|unit| unit.net_id == along.vehicle && flies(unit))?;
        let velocity = unit.craft.velocity();
        let under_m = self.under_m(unit.place)?;
        let up_m = unit.place.height_m - under_m;
        let may = (LINE_M.0..=LINE_M.1).contains(&up_m)
            && hypot(velocity.x, velocity.z) < SLOW_M_S
            && !self.has_somebody_on_line(unit.net_id)
            && !self.has_line_taken(unit.entity);
        may.then_some((unit.net_id, along.seat, under_m))
    }

    /// How high the ground, a roof or the water under a place is, in metres.
    fn under_m(&self, at: Geodetic) -> Option<f64> {
        let (latitude, longitude) = (at.latitude_rad, at.longitude_rad);
        let ground_m = self.ground.surface_m(latitude, longitude, at.height_m);
        ground_m.map(|ground_m| ground_m.max(self.config.ocean.level_m()))
    }

    /// Has a player who rides along go down on the line of a helicopter that hangs nearly
    /// still. Returns whether they do.
    pub(in crate::play::server) fn goes_down(
        &mut self,
        peer: PeerId,
        context: &mut ServerContext<'_>,
    ) -> bool {
        let Some((vehicle, seat, _)) = self.could_go_down(peer) else {
            return false;
        };
        let Some(over) = self.crafts.iter().find(|unit| unit.net_id == vehicle) else {
            return false;
        };
        let hook = raised(over.place, -HOOK_DOWN_M);
        let line = Line::from(hook, ABOARD_AT_M, context.world);
        self.is_put_out(peer);
        if let Some(player) = self.players.get_mut(&peer) {
            let from = raised(hook, -ABOARD_AT_M - HELD_UP_M);
            player.place = from;
            player.world_known = true;
            player.fetched = Some(Fetched { from });
        }
        self.far.hauls.push(Haul {
            peer,
            vehicle,
            seat,
            line,
            is_down: true,
        });
        let log = &mut context.ports.telemetry;
        log.log(
            Severity::Info,
            "play",
            "a player goes down on the line of a friend's helicopter",
        );
        true
    }

    /// Has somebody drop from the line they are on.
    fn lets_go_of_line(&mut self, haul: Haul, context: &mut ServerContext<'_>) {
        haul.line.take_in(context.world);
        let is_on = |player: &Player| player.fetched.is_some();
        if self.players.get(&haul.peer).is_some_and(is_on) {
            if let Some(player) = self.players.get_mut(&haul.peer) {
                player.fetched = None;
            }
            self.is_put_out(haul.peer);
        }
    }

    /// Winds in those who are on the line of a friend for `dt` seconds.
    pub(super) fn step_hauls(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        for mut haul in std::mem::take(&mut self.far.hauls) {
            // Whoever was put somewhere else meanwhile is no longer on it.
            let is_on = (self.players.get(&haul.peer)).is_some_and(|it| it.fetched.is_some());
            let unit = self.crafts.iter().find(|unit| unit.net_id == haul.vehicle);
            let over = unit
                .filter(|unit| is_on && flies(unit) && unit.rider.is_some())
                .map(|unit| (unit.place, unit.craft.heading_rad()));
            let Some((over, facing_rad)) = over else {
                self.lets_go_of_line(haul, context);
                continue;
            };
            let winds_m = self.far.rules.winch_m_s * dt;
            haul.line.out_m += if haul.is_down { winds_m } else { -winds_m };
            if winches_sound(context.clock) {
                self.noise.make(NoiseKind::Winch, over.to_ecef(), 0.0);
            }
            if !haul.is_down && haul.line.out_m <= ABOARD_AT_M {
                haul.line.take_in(context.world);
                if let Some(player) = self.players.get_mut(&haul.peer) {
                    player.fetched = None;
                }
                self.seat_along(haul.peer, haul.vehicle, haul.seat, context);
                continue;
            }
            let hook = raised(over, -HOOK_DOWN_M);
            haul.line.show(hook, context.world);
            let feet = raised(hook, -haul.line.out_m - HELD_UP_M);
            self.is_carried_to(haul.peer, feet, dt);
            let under_m = self.under_m(over).unwrap_or(f64::MIN);
            if haul.is_down && feet.height_m <= under_m + STEPS_OFF_M {
                self.lets_go_of_line(haul, context);
                continue;
            }
            self.show_on_line(haul.peer, feet, facing_rad, context);
            self.far.hauls.push(haul);
        }
    }

    /// Draws a player who hangs on a line.
    fn show_on_line(
        &self,
        peer: PeerId,
        feet: Geodetic,
        facing_rad: f64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let mut look = self.dressed(self.color_of(player, context.clock.simulated_seconds()));
        if let Appearance::Figure { kind, .. } = &mut look {
            *kind = StandIn::Person;
        }
        if let Some(at) = context.world.get_mut::<Transform>(player.entity) {
            *at = Self::person_transform(feet, facing_rad);
        }
        if let Some(shown) = context.world.get_mut::<Appearance>(player.entity)
            && *shown != look
        {
            *shown = look;
        }
    }
}
