//! The big wheels, and the players riding them.
//!
//! The server turns each wheel (`ow_assembly::BigWheel`) and tells every
//! player where it is in its turn. Whoever asks at the foot of one is
//! given the next car that can be stopped, waits for it to come down and
//! is put in it; whoever asks to get off is let out when their car is
//! next at the bottom. The legs are solid. The cars are not: they pass
//! over the heads of people standing by.

use super::PlayServer;
use crate::pieces::pieces_mesh;
use crate::{PlacedWheel, PlayerInputs, ServerContext};
use ow_assembly::{BigWheel, WheelParties, WheelRules, WheelState, riders_share};
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyDesc, BodyId, BodyKind, ColliderDesc, PhysicsPort, Shape};
use ow_port_telemetry::Severity;

/// How near a player must come for a wheel's legs to be made solid, in
/// metres.
const SOLID_WITHIN_M: f64 = 600.0;
/// From how far off a player is told who is on a wheel, in metres.
const PEOPLE_WITHIN_M: f64 = 300.0;
/// How far to the side of the wheel someone getting off is put, in
/// metres along the axle.
const OFF_ASIDE_M: f32 = 4.2;
/// Someone who asked for a car and walks off further than this many
/// times the reach no longer waits for it.
const WAITS_WITHIN: f64 = 2.0;

/// What the wheels have done in a session, kept as a resource of the
/// server's world for checks and tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct WheelWatch {
    /// How each wheel stands.
    pub wheels: Vec<WheelState>,
    /// How many times someone has got on.
    pub got_on: u32,
    /// How many times someone has got off.
    pub got_off: u32,
    /// How many players are aboard now.
    pub aboard: usize,
    /// How many players are waiting for a car.
    pub waiting: usize,
}

/// A place in a car of a wheel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seat {
    /// Which wheel.
    wheel: usize,
    /// Which of its cars.
    car: usize,
    /// Whether the rider has asked to get off.
    leaving: bool,
}

/// One wheel being run.
struct Running {
    placed: PlacedWheel,
    wheel: BigWheel,
    /// The body of its legs, and whether making it was tried.
    legs: Option<BodyId>,
    legs_tried: bool,
}

impl Running {
    /// Where somebody getting off is put, to the side on the ground there, in Earth-centred
    /// metres.
    fn lets_out_at(&self) -> DVec3 {
        let aside = Vec3::Z * OFF_ASIDE_M;
        self.placed.place(aside, Quat::IDENTITY).translation
    }
}

/// The big wheels of a session.
pub(super) struct Rides {
    pub(super) rules: WheelRules,
    wheels: Vec<Running>,
    /// Who waits at the foot of which wheel for which car.
    waiting: Vec<(PeerId, usize, usize)>,
    watch: WheelWatch,
}

impl Rides {
    pub(super) fn new(rules: WheelRules, wheels: &[PlacedWheel]) -> Self {
        Self {
            rules,
            wheels: wheels
                .iter()
                .map(|placed| Running {
                    placed: placed.clone(),
                    wheel: BigWheel::new(placed.shape.clone()),
                    legs: None,
                    legs_tried: false,
                })
                .collect(),
            waiting: Vec::new(),
            watch: WheelWatch::default(),
        }
    }

    /// How each wheel stands, in the order they were given.
    pub(super) fn states(&self) -> Vec<WheelState> {
        self.wheels
            .iter()
            .map(|running| running.wheel.state())
            .collect()
    }

    /// How each wheel stands, for a player at a place: they are told who is on those near
    /// enough to make out people.
    pub(super) fn states_for(&self, place: Geodetic) -> Vec<WheelState> {
        let here = place.to_ecef();
        self.wheels
            .iter()
            .map(|running| {
                let mut state = running.wheel.state();
                if running.placed.foot.to_ecef().distance(here) > PEOPLE_WITHIN_M {
                    state.parties = WheelParties::default();
                }
                state
            })
            .collect()
    }

    /// Where whoever sits in a car is let out.
    pub(super) fn foot_of(&self, seat: Seat) -> Option<Geodetic> {
        let running = self.wheels.get(seat.wheel)?;
        Some(Geodetic::from_ecef(running.lets_out_at()))
    }

    /// The wheel whose foot is within reach of a place, if there is one.
    fn in_reach(&self, here: DVec3) -> Option<usize> {
        if self.rules.enabled < 0.5 {
            return None;
        }
        self.wheels
            .iter()
            .position(|running| running.placed.foot.to_ecef().distance(here) <= self.rules.reach_m)
    }
}

/// Makes a wheel's legs solid.
fn legs_body(physics: &mut dyn PhysicsPort, running: &Running) -> Option<BodyId> {
    if !physics.capabilities().triangle_meshes {
        return None;
    }
    let machine = running.wheel.assembly();
    let mesh = pieces_mesh(&machine.parts().first()?.pieces);
    let body = physics
        .create_body(BodyDesc::new(
            BodyKind::Static,
            running.placed.place(Vec3::ZERO, Quat::IDENTITY),
        ))
        .ok()?;
    let collider = ColliderDesc::new(Shape::TriangleMesh {
        vertices: mesh.positions,
        indices: mesh.indices,
    });
    if physics.add_collider(body, collider).is_err() {
        let _ = physics.remove_body(body);
        return None;
    }
    Some(body)
}

impl PlayServer {
    /// Whether a player is aboard a wheel.
    pub(super) fn is_aboard(&self, peer: PeerId) -> bool {
        self.players
            .get(&peer)
            .is_some_and(|player| player.seat.is_some())
    }

    /// What a player at the foot of a wheel or aboard one is told.
    pub(super) fn ride_prompt(&self, peer: PeerId) -> Option<String> {
        let player = self.players.get(&peer)?;
        if let Some(seat) = player.seat {
            return Some(
                if seat.leaving {
                    "Your car is being brought down"
                } else {
                    "Press E to get off"
                }
                .to_owned(),
            );
        }
        if self.rides.waiting.iter().any(|(who, ..)| *who == peer) {
            return Some("Wait here: your car is coming down".to_owned());
        }
        if player.character.mode != Mode::OnFoot {
            return None;
        }
        let running = self
            .rides
            .in_reach(player.place.to_ecef())
            .and_then(|index| self.rides.wheels.get(index))?;
        Some(if running.wheel.state().powered {
            format!("Press E to ride the {}", running.placed.name)
        } else {
            format!("The {} has no power", running.placed.name)
        })
    }

    /// The use key at the foot of a wheel or aboard one. Returns whether
    /// it was for the wheel.
    pub(super) fn use_ride(&mut self, peer: PeerId) -> bool {
        let Some(player) = self.players.get_mut(&peer) else {
            return false;
        };
        if let Some(seat) = &mut player.seat {
            seat.leaving = true;
            if let Some(running) = self.rides.wheels.get_mut(seat.wheel) {
                running.wheel.call(seat.car);
            }
            return true;
        }
        if player.character.mode != Mode::OnFoot || !player.character.is_alive() {
            return false;
        }
        let here = player.place.to_ecef();
        let Some(index) = self.rides.in_reach(here) else {
            return false;
        };
        if self.rides.waiting.iter().any(|(who, ..)| *who == peer) {
            return true;
        }
        let taken = self.cars_of_players(index);
        let rules = self.rides.rules;
        if let Some(running) = self.rides.wheels.get_mut(index)
            && running.wheel.state().powered
            && let Some(car) = running.wheel.next_car(&rules, |car| {
                taken.contains(&car) || running.wheel.is_townspeoples(car)
            })
        {
            running.wheel.call(car);
            self.rides.waiting.push((peer, index, car));
        }
        true
    }

    /// The cars of a wheel that players sit in or wait for.
    fn cars_of_players(&self, index: usize) -> Vec<usize> {
        let seated = self.players.values().filter_map(|player| player.seat);
        let seated = seated.map(|seat| (seat.wheel, seat.car));
        let waiting = self.rides.waiting.iter();
        seated
            .chain(waiting.map(|(_, wheel, car)| (*wheel, *car)))
            .filter(|(wheel, _)| *wheel == index)
            .map(|(_, car)| car)
            .collect()
    }

    /// One tick of the wheels: turns them, lets people on and off and
    /// carries whoever is aboard.
    pub(super) fn step_rides(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.rides.wheels.is_empty() {
            return;
        }
        let rules = self.rides.rules;
        let grid = self.grid();
        let share = riders_share(self.hour(context.clock.simulated_seconds()));
        for index in 0..self.rides.wheels.len() {
            let kept = self.cars_of_players(index);
            let is_busy = self
                .rides
                .waiting
                .iter()
                .any(|(_, wheel, _)| *wheel == index)
                || (self.players.values().filter_map(|player| player.seat))
                    .any(|seat| seat.wheel == index && seat.leaving);
            let Some(running) = self.rides.wheels.get_mut(index) else {
                continue;
            };
            let powered = grid.is_on_at(running.placed.foot);
            let stopped = running.wheel.step(dt, &rules, powered);
            running
                .wheel
                .serve_townspeople(dt, &rules, share, stopped, is_busy, |car| {
                    kept.contains(&car)
                });
            if !running.legs_tried {
                let foot = running.placed.foot.to_ecef();
                if self
                    .players
                    .values()
                    .any(|player| player.place.to_ecef().distance(foot) < SOLID_WITHIN_M)
                {
                    running.legs_tried = true;
                    running.legs = legs_body(context.ports.physics.as_mut(), running);
                }
            }
        }

        // Whoever walked off, left or took to the air no longer waits.
        let (players, wheels) = (&self.players, &self.rides.wheels);
        self.rides.waiting.retain(|(peer, wheel, _)| {
            players
                .get(peer)
                .zip(wheels.get(*wheel))
                .is_some_and(|(player, running)| {
                    let foot = running.placed.foot.to_ecef();
                    player.character.mode == Mode::OnFoot
                        && player.character.is_alive()
                        && player.driving.is_none()
                        && player.riding.is_none()
                        && player.air.is_none()
                        && player.place.to_ecef().distance(foot) <= rules.reach_m * WAITS_WITHIN
                })
        });

        // On, for those whose car has come down.
        let mut told = Vec::new();
        let mut waiting = std::mem::take(&mut self.rides.waiting);
        waiting.retain(|(peer, index, car)| {
            let Some(running) = self.rides.wheels.get(*index) else {
                return false;
            };
            if running.wheel.held_car() != Some(*car) {
                return true;
            }
            if let Some(player) = self.players.get_mut(peer) {
                player.seat = Some(Seat {
                    wheel: *index,
                    car: *car,
                    leaving: false,
                });
                player.surf = None;
                self.rides.watch.got_on += 1;
                told.push(format!("a player got on the {}", running.placed.name));
            }
            false
        });
        self.rides.waiting = waiting;

        for (peer, player) in &mut self.players {
            let Some(seat) = player.seat else {
                continue;
            };
            let Some(running) = self.rides.wheels.get_mut(seat.wheel) else {
                player.seat = None;
                continue;
            };
            let facing = inputs
                .of(*peer)
                .map_or(player.character.facing_rad, |input| {
                    f64::from(input.heading_rad)
                });
            let at_bottom = running.wheel.held_car() == Some(seat.car);
            if (seat.leaving && at_bottom) || !player.character.is_alive() {
                let off = running.lets_out_at();
                let (health, stamina_s) = (player.character.health, player.character.stamina_s);
                player.character = Character::new(DVec3::ZERO, facing, &self.character_rules);
                player.character.health = health;
                player.character.stamina_s = stamina_s;
                player.place = Geodetic::from_ecef(off);
                player.seat = None;
                self.rides.watch.got_off += 1;
                told.push(format!("a player got off the {}", running.placed.name));
                continue;
            }
            if seat.leaving {
                running.wheel.call(seat.car);
            }
            let state = running.wheel.state();
            let floor = running.wheel.car_floor_m(seat.car, state.angle_rad);
            let seat_at = running
                .placed
                .place(floor + running.wheel.seat_m(), Quat::IDENTITY);
            let at = seat_at.translation;
            let was = player.place.to_ecef();
            player.place = Geodetic::from_ecef(at);
            let up = LocalFrame::at(player.place).up;
            player.climb_m_s = ((at - was).dot(up) / dt.max(1e-6)) as f32;
            player.character.position = DVec3::new(0.0, player.place.height_m, 0.0);
            player.character.velocity = DVec3::ZERO;
            // Facing the post, whichever way they look.
            let inward = LocalFrame::at(player.place)
                .direction_to_local(seat_at.rotation.rotate(-Vec3::X).as_dvec3());
            player.character.facing_rad = inward.x.atan2(-inward.z);
            player.character.mode = Mode::OnFoot;
            player.above_m = (player.place.height_m - running.placed.foot.height_m) as f32;
            player.speed_m_s =
                (state.rate_rad_s.abs() * f64::from(running.placed.shape.radius_m)) as f32;
            player.sprinting = false;
        }
        for line in told {
            context.ports.telemetry.log(Severity::Info, "play", &line);
        }
        self.rides.watch.wheels = self.rides.states();
        self.rides.watch.aboard = self
            .players
            .values()
            .filter(|player| player.seat.is_some())
            .count();
        self.rides.watch.waiting = self.rides.waiting.len();
        context.world.insert_resource(self.rides.watch.clone());
    }
}
