//! A way out for whoever is stuck.
//!
//! A town of real buildings has corners nobody thought of. Whoever is wedged in
//! one, or sits in a car that lies on its roof, takes out their phone and says so:
//! after a few seconds of keeping still they stand on open ground close by, with
//! what they had, and so does the car they sit in. Whoever tries in vain to get
//! anywhere is told that there is this way.
//!
//! What must never happen is looked for as well: a player or a car that is at no
//! place at all is put back where it last was.

use super::open_ground::Room;
use super::town::{Panel, apart};
use super::{PlayServer, Player, PlayerInputs, SEA_REACHES_M};
use crate::ServerContext;
use ow_character::{Character, Mode};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use std::collections::VecDeque;
use std::f64::consts::{FRAC_PI_2, TAU};

/// How long someone who asks to be freed has to keep still, in seconds, so that it
/// is no way out of a fight or a chase.
const KEEPS_STILL_S: f64 = 5.0;
/// Whoever has got this far from where they asked is not stuck, in metres.
const FREE_AFTER_M: f64 = 2.5;
/// How long what is said about it is shown, in seconds.
const TOLD_FOR_S: f64 = 6.0;
/// How much room someone on foot is given, in metres.
const ROOM_M: f64 = 1.0;
/// How far round for room is looked from, in metres, and how many ways round.
const BESIDE_M: f64 = 8.0;
const WAYS_ROUND: u32 = 8;
/// The nearest to where they were stuck someone is put, in metres.
const AWAY_M: f64 = 2.0;
/// How far apart the places are at which someone was free to walk, in metres, and
/// how many of them are remembered.
const TRAIL_EVERY_M: f64 = 4.0;
const TRAIL_KEPT: usize = 6;
/// How long somebody pushes on in vain before they are told of the way out, in
/// seconds, and how little they get on meanwhile, in metres.
const IN_VAIN_S: f64 = 6.0;
const IN_VAIN_M: f64 = 1.0;
/// To how many of the four sides someone on foot has to have tried.
const SIDES_TRIED: u32 = 3;
/// A stick that is pushed less than this is not pushed.
const PUSHED: f32 = 0.5;
/// How long a car has to lie on its side or its roof, in seconds, and how much of
/// its upright is left then: a lean of about 70 degrees.
const LIES_S: f64 = 2.0;
const LIES_UPRIGHT: f32 = 0.35;
/// Heights above the ellipsoid beyond which nobody is anywhere, in metres.
const HEIGHTS_M: std::ops::Range<f64> = -12_000.0..200_000.0;

/// What is known of how a player gets on.
#[derive(Debug, Clone, Default)]
pub(super) struct Stuck {
    /// How long they still have to keep still until they are freed, in seconds, and
    /// where they asked.
    freed_in: Option<(f64, Geodetic)>,
    /// Where they began to push on in vain, for how long they have, in seconds, and
    /// to which of the four sides, a bit for each.
    from: Option<Geodetic>,
    in_vain_s: f64,
    sides: u8,
    /// How long the car they sit in has lain on its side, in seconds.
    lies_s: f64,
    /// They have been told of the way out.
    told: bool,
    /// Where they last walked freely, the newest last.
    trail: VecDeque<Geodetic>,
}

/// Whether a place is somewhere.
fn is_somewhere(place: Geodetic) -> bool {
    place.latitude_rad.is_finite()
        && place.longitude_rad.is_finite()
        && HEIGHTS_M.contains(&place.height_m)
}

/// How far it is from one place to another, up and down as well, in metres.
fn away_m(from: Geodetic, to: Geodetic) -> f64 {
    let (level_m, up_m) = apart(from, to);
    level_m.hypot(up_m)
}

impl Stuck {
    /// Forgets how they pushed on, now that they get on.
    fn gets_on(&mut self, place: Geodetic) {
        self.from = Some(place);
        self.in_vain_s = 0.0;
        self.sides = 0;
    }

    /// Takes in a tick of `dt` seconds in which they pushed to a side, given as a
    /// compass direction in radians, or did not push. True when they have pushed on
    /// in vain for long enough to be told, once.
    fn pushes(&mut self, place: Geodetic, to_rad: Option<f64>, sides: u32, dt: f64) -> bool {
        if self.from.is_none_or(|from| away_m(from, place) > IN_VAIN_M) {
            self.gets_on(place);
            self.told = false;
        }
        let Some(to_rad) = to_rad.filter(|to_rad| to_rad.is_finite()) else {
            return false;
        };
        self.in_vain_s += dt;
        let side = (to_rad.rem_euclid(TAU) / FRAC_PI_2).round() as u32 % 4;
        self.sides |= 1 << side;
        self.is_told(self.in_vain_s >= IN_VAIN_S && self.sides.count_ones() >= sides)
    }

    fn is_told(&mut self, is_time: bool) -> bool {
        let tells = is_time && !self.told;
        self.told |= tells;
        tells
    }

    /// Remembers where they walk freely.
    fn walked(&mut self, place: Geodetic) {
        let is_far = |last: &Geodetic| away_m(*last, place) >= TRAIL_EVERY_M;
        if self.trail.back().is_none_or(is_far) {
            self.trail.push_back(place);
            if self.trail.len() > TRAIL_KEPT {
                self.trail.pop_front();
            }
        }
    }
}

/// Whether nothing else has hold of a player, so that they can be put elsewhere.
fn is_their_own(player: &Player) -> bool {
    player.riding.is_none()
        && player.air.is_none()
        && player.surf.is_none()
        && player.ragdoll.is_none()
        && !player.is_carried()
        && !player.composure.is_down()
        && player.character.is_alive()
        && player.world_known
}

impl PlayServer {
    /// A player says that they are stuck. Gives the words for why nothing is done
    /// about it, if nothing is.
    pub(super) fn ask_to_be_freed(&mut self, peer: PeerId, seconds: f64) -> Result<(), String> {
        let Some(player) = self.players.get(&peer) else {
            return Ok(());
        };
        if player.riding.is_some() || player.is_carried() {
            return Err("Get off first.".to_owned());
        }
        if !is_their_own(player) {
            return Err("Not just now.".to_owned());
        }
        let car = player.driving.and_then(|index| self.cars.get(index));
        if car.is_some_and(|unit| self.tow_of(unit.body).is_some()) {
            return Err("Untie the rope first.".to_owned());
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.stuck.freed_in = Some((KEEPS_STILL_S, player.place));
            player.panel = Panel::Closed;
            player.said = Some((
                "Keep still for a moment, and you are free.".to_owned(),
                seconds + KEEPS_STILL_S,
            ));
        }
        Ok(())
    }

    /// One tick of looking after those who are stuck.
    pub(super) fn step_stuck(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        let seconds = context.clock.simulated_seconds();
        let lying = self.lying_cars(context);
        let peers: Vec<PeerId> = self.players.keys().copied().collect();
        for peer in peers {
            self.put_back_from_nowhere(peer, context);
            let Some(player) = self.players.get_mut(&peer) else {
                continue;
            };
            let place = player.place;
            let is_own = is_their_own(player);
            let input = inputs.of(peer).copied().unwrap_or_default();
            // Whoever is on their way out is not told of it.
            let told = if player.stuck.freed_in.is_some() || !is_own {
                player.stuck.gets_on(place);
                player.stuck.lies_s = 0.0;
                false
            } else if let Some(index) = player.driving {
                player.stuck.lies_s = if lying.get(index).copied().unwrap_or(false) {
                    player.stuck.lies_s + dt
                } else {
                    0.0
                };
                let goes = self
                    .cars
                    .get(index)
                    .is_some_and(|unit| unit.health > 0.0 && unit.has_fuel(&self.garage.fuel));
                let to_rad = (goes && input.forward.abs() > PUSHED)
                    .then_some(if input.forward > 0.0 { 0.0 } else { TAU / 2.0 });
                let lies = player.stuck.lies_s >= LIES_S;
                player.stuck.pushes(place, to_rad, 1, dt) || player.stuck.is_told(lies)
            } else {
                let pushed = input.forward.hypot(input.right) > PUSHED;
                let to_rad = f64::from(input.heading_rad + input.right.atan2(input.forward));
                if player.character.mode == Mode::OnFoot && player.speed_m_s > 1.0 {
                    player.stuck.walked(place);
                }
                let to_rad = pushed.then_some(to_rad);
                player.stuck.pushes(place, to_rad, SIDES_TRIED, dt)
            };
            if told {
                player.said = Some((
                    "Stuck? Press N for your phone and choose \"I am stuck\"".to_owned(),
                    seconds + TOLD_FOR_S,
                ));
            }
            let Some((left_s, asked_at)) = player.stuck.freed_in else {
                continue;
            };
            if !is_own || away_m(asked_at, place) > FREE_AFTER_M {
                player.stuck.freed_in = None;
                player.said = Some((
                    "You moved, so you stay where you are.".to_owned(),
                    seconds + TOLD_FOR_S,
                ));
                continue;
            }
            player.stuck.freed_in = Some((left_s - dt, asked_at));
            if left_s <= dt {
                self.free(peer, context);
            }
        }
    }

    /// Which of the cars lie on their side or their roof.
    fn lying_cars(&self, context: &ServerContext<'_>) -> Vec<bool> {
        self.cars
            .iter()
            .map(|unit| {
                unit.driver.is_some()
                    && context
                        .ports
                        .physics
                        .body_state(unit.body)
                        .is_ok_and(|state| {
                            let up = LocalFrame::at(unit.place).up.as_vec3();
                            state.transform.rotation.rotate(Vec3::Y).dot(up) < LIES_UPRIGHT
                        })
            })
            .collect()
    }

    /// Puts someone who has kept still on open ground, with the car they sit in.
    fn free(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get(&peer) else {
            return;
        };
        let (place, facing_rad) = (player.place, player.character.facing_rad);
        let in_car = player.driving.is_some();
        let to = if let Some(index) = player.driving {
            let heading_rad = self.cars.get(index).map_or(0.0, |unit| unit.heading_rad);
            let spot = match self.beside(place, heading_rad, index) {
                // The ground is not there yet: it is tried again on the next tick.
                Room::Unknown => return,
                Room::At(spot) => spot,
                // Stood up where it is, if there is nowhere else.
                Room::Nowhere => Geodetic::new(
                    place.latitude_rad,
                    place.longitude_rad,
                    self.ground
                        .floor_m(place.latitude_rad, place.longitude_rad, place.height_m)
                        .unwrap_or(place.height_m),
                ),
            };
            self.stand_car_at(index, spot, heading_rad, context);
            spot
        } else {
            match self.open_ground_by(place) {
                Room::Unknown => return,
                Room::At(spot) => spot,
                // Back to where they came from.
                Room::Nowhere => player.stuck.trail.front().copied().unwrap_or(place),
            }
        };
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        if !in_car {
            let feet = DVec3::new(0.0, to.height_m, 0.0);
            let mut character = Character::new(feet, facing_rad, &self.character_rules);
            character.health = player.character.health;
            player.character = character;
            player.stands = super::stands::Stands::default();
        }
        player.place = to;
        player.stuck = Stuck {
            trail: std::mem::take(&mut player.stuck.trail),
            ..Stuck::default()
        };
        player.said = Some((
            "You are free again.".to_owned(),
            context.clock.simulated_seconds() + TOLD_FOR_S,
        ));
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!(
                "a player who was stuck{} was put on open ground {:.0} m away",
                if in_car { " in a car" } else { "" },
                away_m(place, to)
            ),
        );
    }

    /// Dry, level room near a place but not at it, clear of people and cars: the
    /// nearest of what is found from all sides.
    pub(super) fn open_ground_by(&self, place: Geodetic) -> Room {
        let frame = LocalFrame::at(place);
        let dry_m = self.config.ocean.level_m() + SEA_REACHES_M;
        let mut nearest: Option<(f64, Geodetic)> = None;
        for way in 0..WAYS_ROUND {
            let angle = f64::from(way) / f64::from(WAYS_ROUND) * TAU;
            let to = DVec3::new(angle.sin(), 0.0, -angle.cos()) * BESIDE_M;
            let spot = match self.room_near(Geodetic::from_ecef(frame.to_world(to)), ROOM_M) {
                Room::At(spot) => spot,
                Room::Nowhere => continue,
                Room::Unknown => return Room::Unknown,
            };
            let from_m = apart(place, spot).0;
            let is_clear = spot.height_m > dry_m
                && from_m >= AWAY_M
                && self
                    .players
                    .values()
                    .all(|player| apart(spot, player.place).0 > ROOM_M)
                && self
                    .cars
                    .iter()
                    .all(|unit| unit.gone || apart(spot, unit.place).0 > ROOM_M + 2.5);
            if is_clear && nearest.is_none_or(|(nearest_m, _)| from_m < nearest_m) {
                nearest = Some((from_m, spot));
            }
        }
        nearest.map_or(Room::Nowhere, |(_, spot)| Room::At(spot))
    }

    /// Stands a car on its wheels at a place on the ground, facing a compass
    /// direction in radians.
    pub(super) fn stand_car_at(
        &mut self,
        index: usize,
        spot: Geodetic,
        facing_rad: f64,
        context: &mut ServerContext<'_>,
    ) {
        let Some(unit) = self.cars.get_mut(index) else {
            return;
        };
        let rest_m = f64::from(unit.car.rest_height_m());
        let at = Geodetic::new(
            spot.latitude_rad,
            spot.longitude_rad,
            spot.height_m + rest_m + 0.05,
        );
        let frame = LocalFrame::at(at);
        let turned = frame.orientation() * ow_math::DQuat::from_rotation_y(-facing_rad);
        let transform = Transform::from_translation(frame.origin).with_rotation(turned.as_quat());
        let physics = context.ports.physics.as_mut();
        let _ = physics.set_body_transform(unit.body, transform);
        let _ = physics.set_body_velocity(unit.body, Vec3::ZERO, Vec3::ZERO);
        unit.place = at;
        unit.heading_rad = facing_rad;
        if let Some(drawn) = context.world.get_mut::<Transform>(unit.entity) {
            *drawn = transform;
        }
        // Being put down is not a crash.
        self.car_put_down_going(index, Vec3::ZERO);
    }

    /// Puts a player who is at no place at all back where they last walked, or
    /// where the session starts.
    fn put_back_from_nowhere(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let start = self.config.start;
        let Some(player) = self.players.get_mut(&peer) else {
            return;
        };
        let velocity = player.character.velocity;
        if is_somewhere(player.place) && velocity.is_finite() {
            return;
        }
        let facing_rad = Some(player.character.facing_rad)
            .filter(|facing_rad| facing_rad.is_finite())
            .unwrap_or(self.config.heading_rad);
        let health = player.character.health;
        player.character = Character::new(DVec3::ZERO, facing_rad, &self.character_rules);
        if health.is_finite() {
            player.character.health = health;
        }
        player.air = None;
        player.place = player.stuck.trail.back().copied().unwrap_or(start);
        player.place.height_m = 0.0;
        // Put there once the ground is.
        player.world_known = false;
        player.speed_m_s = 0.0;
        context.ports.telemetry.log(
            Severity::Warning,
            "play",
            "a player who was at no place at all was put back where they last walked",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(east_m: f64) -> Geodetic {
        Geodetic::new(0.6, -2.0 + east_m / (6_371_009.0 * 0.6_f64.cos()), 10.0)
    }

    #[test]
    fn whoever_pushes_to_all_sides_in_vain_is_told_once() {
        let mut stuck = Stuck::default();
        // Against one wall is no matter how long.
        for _ in 0..100 {
            assert!(!stuck.pushes(at(0.0), Some(0.1), SIDES_TRIED, 0.1));
        }
        assert!(!stuck.pushes(at(0.0), Some(FRAC_PI_2), SIDES_TRIED, 0.1));
        assert!(stuck.pushes(at(0.0), Some(-FRAC_PI_2), SIDES_TRIED, 0.1));
        assert!(!stuck.pushes(at(0.0), Some(TAU / 2.0), SIDES_TRIED, 0.1));
        // Once they have got away it counts from the beginning.
        assert!(!stuck.pushes(at(2.0), Some(0.0), SIDES_TRIED, 0.1));
        assert_eq!((stuck.sides.count_ones(), stuck.told), (1, false));
        assert!(!stuck.pushes(at(2.0), None, SIDES_TRIED, 100.0), "at rest");
        assert!(!stuck.pushes(at(2.0), Some(f64::NAN), SIDES_TRIED, 100.0));
    }

    #[test]
    fn the_trail_keeps_the_last_places_some_way_apart() {
        let mut stuck = Stuck::default();
        for step in 0..100 {
            stuck.walked(at(f64::from(step)));
        }
        assert_eq!(stuck.trail.len(), TRAIL_KEPT);
        let ends = (stuck.trail.front().unwrap(), stuck.trail.back().unwrap());
        assert!((away_m(*ends.0, *ends.1) - 20.0).abs() < 6.0);
        assert!(away_m(*ends.1, at(99.0)) < 6.0);
    }

    #[test]
    fn a_place_that_is_no_number_is_nowhere() {
        assert!(is_somewhere(at(0.0)));
        assert!(!is_somewhere(Geodetic::new(f64::NAN, 0.0, 0.0)));
        assert!(!is_somewhere(Geodetic::new(0.0, 0.0, f64::INFINITY)));
        assert!(!is_somewhere(Geodetic::new(0.0, 0.0, -20_000.0)));
    }
}
