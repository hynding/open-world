//! Lifts from the street doors of tall buildings to their roofs and back.
//!
//! Where they are follows from the map's tiles. A ride goes up or down the outside of
//! the wall, as in a cabin of glass, for there is nothing inside these buildings.

use super::PlayServer;
use super::noise::is_said_anew;
use super::offered::Sight;
use crate::{PlayerInputs, ServerContext};
use ow_assembly::lift_share;
use ow_built::Lift;
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_sound::NoiseKind;

/// How far a door may be above or below someone who stands before it, in metres.
const SAME_FLOOR_M: f64 = 2.5;
/// How much farther from the wall than the step before the door the cabin is, in
/// metres.
const CABIN_OUT_M: f64 = 0.6;
/// Sets the numbers drawn for lifts that get stuck apart from other uses of the same seed.
const STUCK_SALT: u64 = 0x11f7_570c;
/// Between which shares of its time a ride gets stuck.
const STUCK_BETWEEN: (f64, f64) = (0.35, 0.65);

/// How far over the roof or the step someone is put down, in metres.
const PUT_DOWN_M: f64 = 0.02;

/// A player's ride in a lift.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct LiftRide {
    lift: Lift,
    is_up: bool,
    /// How long it has gone on and how long it takes, in seconds.
    gone_s: f64,
    takes_s: f64,
    /// How long it has been without power, in seconds, if it is.
    dark_s: Option<f64>,
    /// How it is stuck, or will be further on.
    stuck: Option<Stuck>,
    /// How many ticks its motor has run.
    runs_ticks: u64,
}

/// How a lift gets stuck between floors on one ride.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stuck {
    /// How long the ride has gone on then, in seconds.
    at_s: f64,
    /// How long it still stays there, in seconds.
    left_s: f64,
    /// Whether somebody has rung for help.
    has_rung: bool,
    /// Whether it has been heard to stop.
    is_heard: bool,
}

impl LiftRide {
    /// Where it lets its rider out.
    pub(super) fn ends_at(&self) -> Geodetic {
        let (door, _) = if self.is_up {
            self.lift.roof
        } else {
            self.lift.street
        };
        Geodetic {
            height_m: door.height_m + PUT_DOWN_M,
            ..door
        }
    }

    /// How it is stuck, if it is now.
    fn stuck_now(&mut self) -> Option<&mut Stuck> {
        let gone_s = self.gone_s;
        self.stuck
            .as_mut()
            .filter(|stuck| gone_s >= stuck.at_s && stuck.left_s > 0.0)
    }
}

/// What lifts have done in a session, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LiftWatch {
    /// How many rides have reached a roof.
    pub up: u32,
    /// How many have reached the street.
    pub down: u32,
    /// How many have been stuck between floors and gone on.
    pub stuck: u32,
}

impl PlayServer {
    /// The lift whose door a player on foot stands before, and whether that is the one
    /// on the street.
    fn lift_in_reach(&self, player: &super::Player) -> Option<(Lift, bool)> {
        let on_foot = player.driving.is_none()
            && player.riding.is_none()
            && player.air.is_none()
            && !player.is_carried()
            && player.world_known
            && player.character.mode == Mode::OnFoot
            && player.character.is_alive()
            && !player.composure.is_down();
        // Those in the halls of a building of flats have another lift.
        if !on_foot || self.lift_rules.enabled < 0.5 || self.blocks.holds(player.place) {
            return None;
        }
        let (here, height_m) = (player.place.to_ecef(), player.place.height_m);
        let away = |door: Geodetic| {
            let level = Geodetic::new(door.latitude_rad, door.longitude_rad, height_m);
            let far = (door.height_m - height_m).abs() > SAME_FLOOR_M;
            if far {
                f64::INFINITY
            } else {
                level.to_ecef().distance(here)
            }
        };
        self.ground
            .worked_near(player.place, self.lift_rules.reach_m)
            .flat_map(|worked| worked.lifts.iter())
            .flat_map(|lift| {
                [(lift.street.0, true), (lift.roof.0, false)]
                    .map(|(door, is_up)| (away(door), *lift, is_up))
            })
            .filter(|(away_m, ..)| *away_m <= self.lift_rules.reach_m)
            // Through a door that stands open one walks to the lift: E there would whisk off to
            // the roof somebody who has just asked to go in.
            .filter(|(_, lift, is_up)| !(*is_up && self.blocks.has_roof(lift.roof.0)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, lift, is_up)| (lift, is_up))
    }

    /// The door of the lift a player could take.
    pub(super) fn lift_sight(&self, player: &super::Player) -> Option<Sight> {
        if let Some(sight) = self.block_lift_sight(player) {
            return Some(sight);
        }
        let (lift, is_up) = self.lift_in_reach(player)?;
        let (step, outward_rad) = if is_up { lift.street } else { lift.roof };
        Some(Sight::door(step, outward_rad))
    }

    /// What somebody is told on a ride up or down that has been without power for so long, in
    /// seconds, if it is.
    pub(super) fn on_ride(&self, is_up: bool, dark_s: Option<f64>) -> &'static str {
        match (dark_s, is_up) {
            (Some(dark_s), _) if dark_s < self.lift_rules.standby_after_s => {
                "The power has gone and the lift has stopped"
            }
            (Some(_), true) => "Going up slowly, on standby power",
            (Some(_), false) => "Going down slowly, on standby power",
            (None, true) => "Going up",
            (None, false) => "Going down",
        }
    }

    /// What someone in a lift or before the door of one is told.
    pub(super) fn lift_prompt(&self, player: &super::Player) -> Option<String> {
        if let Some(stuck) = player.hoist.and_then(|mut ride| ride.stuck_now().copied()) {
            return Some(if stuck.has_rung {
                format!(
                    "Help is at work on the lift: it goes on in {:.0} s",
                    stuck.left_s.ceil()
                )
            } else {
                "The lift is stuck between floors. Press E to ring for help".to_owned()
            });
        }
        if let Some(ride) = player.hoist {
            return Some(self.on_ride(ride.is_up, ride.dark_s).to_owned());
        }
        if let Some(prompt) = self.block_lift_prompt(player) {
            return Some(prompt);
        }
        let (lift, is_up) = self.lift_in_reach(player)?;
        if is_up && self.has_flat_bells(player) {
            return None;
        }
        let rise_m = lift.roof.0.height_m - lift.street.0.height_m;
        Some(if !self.has_power_at(player.place) {
            "The lift is dark: there is no power".to_owned()
        } else if is_up {
            format!("Press E to take the lift to the roof, {rise_m:.0} m up")
        } else {
            "Press E to take the lift down to the street".to_owned()
        })
    }

    /// The use key before the door of a lift or in one. Returns whether it was for
    /// that.
    pub(super) fn use_lift(&mut self, peer: PeerId) -> bool {
        self.ring_in_lift(peer);
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.hoist.is_some() {
            return true;
        }
        if self.use_block_lift(peer) {
            return true;
        }
        let player = self.players.get(&peer);
        let Some((lift, is_up)) = player.and_then(|player| self.lift_in_reach(player)) else {
            return false;
        };
        if is_up && player.is_some_and(|player| self.has_flat_bells(player)) {
            return false;
        }
        self.board_lift(peer, lift, is_up);
        true
    }

    /// Rings for help in a lift that is stuck.
    fn ring_in_lift(&mut self, peer: PeerId) {
        let helped_in_s = self.lift_rules.helped_in_s;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let at = player.place.to_ecef();
        if let Some(stuck) = player.hoist.as_mut().and_then(LiftRide::stuck_now) {
            self.noise.make(NoiseKind::LiftAlarm, at, 0.0);
            stuck.has_rung = true;
            stuck.left_s = stuck.left_s.min(helped_in_s);
        }
    }

    /// How the next ride in a lift gets stuck, if it does.
    fn sticks(&self, lift: &Lift, takes_s: f64) -> Option<Stuck> {
        let rides = u64::from(self.lift_watch.up) + u64::from(self.lift_watch.down);
        let mut rng = SeededRng::new(self.config.weather_seed ^ STUCK_SALT)
            .fork(lift.street.0.longitude_rad.to_bits())
            .fork(rides);
        let (from, to) = STUCK_BETWEEN;
        (rng.next_f64() < self.lift_rules.sticks_share).then(|| Stuck {
            at_s: takes_s * (from + (to - from) * rng.next_f64()),
            left_s: self.lift_rules.stuck_s,
            has_rung: false,
            is_heard: false,
        })
    }

    /// The line about the lift behind the same front door as a flat, for a player who
    /// stands there, if the building has one.
    pub(super) fn lift_line(&self, player: &super::Player) -> Option<String> {
        let (lift, _) = self.lift_in_reach(player).filter(|(_, is_up)| *is_up)?;
        let rise_m = lift.roof.0.height_m - lift.street.0.height_m;
        Some(if self.has_power_at(player.place) {
            format!("Take the lift to the roof, {rise_m:.0} m up")
        } else {
            "The lift is dark: there is no power".to_owned()
        })
    }

    /// Takes a player from the front door of a building up in its lift. Returns
    /// whether they are on their way.
    pub(super) fn ride_up(&mut self, peer: PeerId) -> bool {
        let lift = (self.players.get(&peer))
            .filter(|player| player.hoist.is_none())
            .and_then(|player| self.lift_in_reach(player))
            .filter(|(_, is_up)| *is_up);
        lift.is_some_and(|(lift, is_up)| self.board_lift(peer, lift, is_up))
    }

    /// Lets a player into a lift, unless the power is off.
    fn board_lift(&mut self, peer: PeerId, lift: Lift, is_up: bool) -> bool {
        if !self.has_power_at(lift.street.0) {
            return false;
        }
        let rise_m = lift.roof.0.height_m - lift.street.0.height_m;
        let takes_s = self.lift_rules.takes_s(rise_m);
        let stuck = self.sticks(&lift, takes_s);
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        player.hoist = Some(LiftRide {
            lift,
            is_up,
            gone_s: 0.0,
            takes_s,
            dark_s: None,
            stuck,
            runs_ticks: 0,
        });
        player.surf = None;
        self.noise
            .make(NoiseKind::LiftDoors, player.place.to_ecef(), 0.0);
        true
    }

    /// Carries whoever rides a lift, and lets them out.
    pub(super) fn step_lifts(
        &mut self,
        dt: f64,
        inputs: &PlayerInputs,
        context: &mut ServerContext<'_>,
    ) {
        let grid = self.grid();
        for (peer, player) in &mut self.players {
            let Some(ride) = &mut player.hoist else {
                continue;
            };
            let is_dark = !grid.is_on_at(ride.lift.street.0);
            ride.dark_s = is_dark.then(|| ride.dark_s.map_or(0.0, |dark_s| dark_s + dt));
            let at = player.place.to_ecef();
            if let Some(stuck) = ride.stuck_now() {
                if !std::mem::replace(&mut stuck.is_heard, true) {
                    self.noise.make(NoiseKind::Clank, at, 0.0);
                }
                stuck.left_s -= dt;
                if stuck.left_s <= 0.0 {
                    self.lift_watch.stuck += 1;
                }
            } else {
                let goes_on = self.lift_rules.goes_on(ride.dark_s);
                ride.gone_s += dt * goes_on;
                if goes_on > 0.0 {
                    if is_said_anew(ride.runs_ticks) {
                        self.noise.make(NoiseKind::LiftRuns, at, 0.0);
                    }
                    ride.runs_ticks += 1;
                }
            }
            let ride = *ride;
            let (street, out_rad) = ride.lift.street;
            let (roof, roof_rad) = ride.lift.roof;
            if ride.gone_s < ride.takes_s && player.character.is_alive() {
                let share = lift_share(ride.gone_s / ride.takes_s);
                let share = if ride.is_up { share } else { 1.0 - share };
                let out = DVec3::new(out_rad.sin(), 0.0, -out_rad.cos()) * CABIN_OUT_M;
                let beside = Geodetic::from_ecef(LocalFrame::at(street).to_world(out));
                let height_m = street.height_m + (roof.height_m - street.height_m) * share;
                let before_m = player.place.height_m;
                player.place = Geodetic::new(beside.latitude_rad, beside.longitude_rad, height_m);
                player.speed_m_s = ((height_m - before_m) / dt.max(1e-6)) as f32;
                player.climb_m_s = 0.0;
                player.above_m = 0.0;
                player.sprinting = false;
                player.character.position = DVec3::new(0.0, height_m, 0.0);
                player.character.velocity = DVec3::ZERO;
                if let Some(input) = inputs.of(*peer) {
                    player.character.facing_rad = f64::from(input.heading_rad);
                }
                continue;
            }
            let (door, facing_rad) = if ride.is_up {
                (roof, roof_rad)
            } else {
                (street, out_rad)
            };
            player.place = Geodetic::new(
                door.latitude_rad,
                door.longitude_rad,
                door.height_m + PUT_DOWN_M,
            );
            let (health, stamina_s) = (player.character.health, player.character.stamina_s);
            player.character = Character::new(DVec3::ZERO, facing_rad, &self.character_rules);
            player.character.health = health;
            player.character.stamina_s = stamina_s;
            player.speed_m_s = 0.0;
            player.hoist = None;
            for kind in [NoiseKind::LiftBell, NoiseKind::LiftDoors] {
                self.noise.make(kind, player.place.to_ecef(), 0.0);
            }
            let rise_m = roof.height_m - street.height_m;
            let line = if ride.is_up {
                self.lift_watch.up += 1;
                format!("a player took a lift {rise_m:.0} m up to a roof")
            } else {
                self.lift_watch.down += 1;
                "a player took a lift down to the street".to_owned()
            };
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        context.world.insert_resource(self.lift_watch);
    }
}
