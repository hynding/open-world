//! Who sees what a player does, and the helicopter the police send in the end.
//!
//! Whether somebody sees something is a line through the air from their eyes to it with
//! no building and no hill between. A helicopter comes from out of sight, goes round over
//! where the player was seen last, and tells the officers below where they are. A roof hides
//! from it, and so does the night outside the reach of its lamp.

use super::{apart, offset};
use crate::play::server::playground::On;
use crate::play::server::treetops::HIDDEN_BEYOND_M;
use crate::play::server::{PlayServer, Player};
use crate::{ServerContext, spawn_replicated};
use ow_agents::Standing;
use ow_character::LooksOut;
use ow_entity::Entity;
use ow_flight::HelicopterMake;
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Transform, hypot, wrap_angle};
use ow_port_net::PeerId;
use ow_port_physics::PhysicsPort;
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Police};
use ow_sky::sun_elevation_rad;

/// What police helicopters are painted.
const POLICE_HELICOPTER_COLOR: [f32; 4] = [0.02, 0.035, 0.11, 1.0];
/// How high over somebody's feet the line of sight to them goes, in metres: for one who
/// stands, one who keeps low and one in a car.
const SEEN_AT_M: f64 = 1.3;
const SEEN_LOW_M: f64 = 0.6;
pub(super) const SEEN_IN_CAR_M: f64 = 1.1;
/// How near to somebody who keeps low the thing is that hides them, in metres.
const HIDES_WITHIN_M: f64 = 1.2;
/// How low the sun is when it is dark, in radians.
const DARK_RAD: f64 = -0.05;
/// How far off a helicopter sets out and is gone again, in metres.
const COMES_FROM_M: f64 = 900.0;
/// How high over the ground it flies, how wide it goes round, in metres, and how fast it
/// flies and goes round, in metres per second.
const HIGH_M: f64 = 65.0;
const ROUND_M: f64 = 45.0;
const FLIES_M_S: f64 = 42.0;
const ROUNDS_M_S: f64 = 14.0;
/// How fast it turns, in radians per second, and how soon it takes a new speed, in seconds.
const TURNS_RAD_S: f64 = 1.1;
const EASES_S: f64 = 1.6;
/// How fast it goes up or down at most, in metres per second.
const RISES_M_S: f64 = 8.0;
/// How far off to the side it sees somebody, in metres.
const SEES_WITHIN_M: f64 = 130.0;
/// How often it looks, in ticks.
const LOOKS_EVERY_TICKS: u64 = 12;

/// A police helicopter over a player.
pub(super) struct Eye {
    /// Whom it looks for.
    pub(super) peer: PeerId,
    pub(super) place: Geodetic,
    /// Whether it sees them.
    pub(super) sees: bool,
    entity: Entity,
    heading_rad: f64,
    /// Its velocity to the east and to the north, in metres per second.
    velocity: (f64, f64),
    /// Whether it is done and flies off.
    leaves: bool,
}

impl PlayServer {
    /// Whether nothing that stands stands between somebody's eyes and a player. Whoever
    /// keeps low is hidden as well by whatever solid thing is right before them, such as
    /// a parked car.
    pub(in crate::play::server) fn sees(
        &self,
        eyes: Geodetic,
        player: &Player,
        physics: &dyn PhysicsPort,
    ) -> bool {
        if player.is_below() {
            return false;
        }
        let is_among_leaves = player.at_play.is_some_and(|play| match play.on {
            On::Branch(seat) => seat.is_hidden,
            _ => false,
        });
        if is_among_leaves && eyes.to_ecef().distance(player.place.to_ecef()) > HIDDEN_BEYOND_M {
            return false;
        }
        let up_m = seen_at_m(player);
        // A head that is out round a corner is seen there.
        let feet = LocalFrame::at(player.place);
        let head = offset(
            &feet,
            player.character.leans_out().x,
            -player.character.leans_out().z,
            player.place.height_m,
        );
        if !self.is_in_line(eyes, head, up_m, physics) {
            return false;
        }
        if !player.character.is_low() || player.driving.is_some() {
            return true;
        }
        let head = Geodetic::new(head.latitude_rad, head.longitude_rad, head.height_m + up_m);
        let way = eyes.to_ecef() - head.to_ecef();
        let far_m = way.length();
        far_m < HIDES_WITHIN_M
            || physics
                .raycast(
                    head.to_ecef(),
                    (way / far_m).as_vec3(),
                    HIDES_WITHIN_M,
                    player.body,
                )
                .is_none()
    }

    /// Whether nothing that stands stands between somebody's eyes and what is `up_m` metres
    /// over a place.
    pub(in crate::play::server) fn is_in_line(
        &self,
        eyes: Geodetic,
        place: Geodetic,
        up_m: f64,
        physics: &dyn PhysicsPort,
    ) -> bool {
        let to = Geodetic::new(
            place.latitude_rad,
            place.longitude_rad,
            place.height_m + up_m,
        );
        let from = eyes.to_ecef();
        let way = to.to_ecef() - from;
        let far_m = way.length();
        if far_m < 1e-3 {
            return true;
        }
        let hit = physics.raycast(from, (way / far_m).as_vec3(), far_m, None);
        hit.is_none_or(|hit| !self.ground.is_fixed(hit.body) && !self.damage.hides(hit.body))
    }

    /// Whether it is dark where play is.
    pub(super) fn is_dark(&self, context: &ServerContext<'_>) -> bool {
        let now = self.world_time(context.clock.simulated_seconds());
        sun_elevation_rad(now, self.config.start) < DARK_RAD
    }

    /// Whether anybody is near enough to what a player does at `place` and sees it: people on
    /// the street, drivers who come by, or an officer who is out.
    pub(super) fn has_witness(&self, place: Geodetic, physics: &dyn PhysicsPort) -> bool {
        let rules = &self.town.law;
        if rules.witnesses < 0.5 {
            return true;
        }
        let within_m = rules.witness_m.max(0.0);
        let on_foot = self
            .town
            .people
            .iter()
            .filter(|person| {
                !person.composure.is_down() && !person.is_indoors() && person.hired.is_none()
            })
            .map(|person| person.place);
        let officers = self
            .town
            .officers
            .iter()
            .map(super::law::Officer::stands_at);
        let drivers = self.traffic.drivers();
        let mut near = on_foot
            .chain(officers)
            .chain(drivers)
            .filter(|at| apart(*at, place).0 <= within_m);
        near.any(|at| {
            let eyes = Geodetic::new(at.latitude_rad, at.longitude_rad, at.height_m + SEEN_AT_M);
            self.is_in_line(eyes, place, SEEN_AT_M, physics)
        })
    }

    /// How a police helicopter stands in the air.
    pub(in crate::play::server) fn helicopter_at(
        place: Geodetic,
        heading_rad: f64,
        speed_m_s: f64,
    ) -> Transform {
        let mut transform = Self::person_transform(place, heading_rad);
        // Nose down as it goes.
        let lean = (speed_m_s / FLIES_M_S * 0.16) as f32;
        transform.rotation = transform.rotation * ow_math::Quat::from_rotation_x(-lean);
        transform
    }

    /// Sends a helicopter after a player.
    pub(super) fn send_helicopter(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let Some(over) = self.town.last_seen.get(&peer).copied() else {
            return;
        };
        let number = u64::from(self.town.law_watch.helicopters_sent);
        // From inland as a rule, and not always the same way.
        let from_rad = 0.6 + number as f64 * 1.3;
        let place = offset(
            &LocalFrame::at(over),
            from_rad.sin() * COMES_FROM_M,
            from_rad.cos() * COMES_FROM_M,
            over.height_m + HIGH_M * 1.5,
        );
        let heading_rad = wrap_angle(from_rad + std::f64::consts::PI);
        let mut look = self.helicopter_look(HelicopterMake::Light, true);
        if let Appearance::Figure { color, .. } = &mut look {
            *color = POLICE_HELICOPTER_COLOR;
        }
        let at = Self::helicopter_at(place, heading_rad, FLIES_M_S);
        let (entity, _) = spawn_replicated(context.world, at, look);
        self.town.eyes.push(Eye {
            peer,
            place,
            sees: false,
            entity,
            heading_rad,
            velocity: (0.0, 0.0),
            leaves: false,
        });
        self.town.law_watch.helicopters_sent += 1;
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a police helicopter set out {COMES_FROM_M:.0} m from a player"),
        );
    }

    /// One tick of the helicopters of the police.
    pub(super) fn step_helicopters(&mut self, dt: f64, context: &mut ServerContext<'_>) {
        let mut eyes = std::mem::take(&mut self.town.eyes);
        let tick = context.clock.tick().0;
        eyes.retain_mut(|eye| {
            let over = self.town.last_seen.get(&eye.peer).copied();
            let over = over.filter(|_| !eye.leaves);
            eye.leaves |= over.is_none();
            let ground_m = self
                .ground
                .height_m(eye.place.latitude_rad, eye.place.longitude_rad);
            eye.flies(over, ground_m, dt);
            let speed_m_s = hypot(eye.velocity.0, eye.velocity.1);
            if let Some(transform) = context.world.get_mut::<Transform>(eye.entity) {
                *transform = Self::helicopter_at(eye.place, eye.heading_rad, speed_m_s);
            }
            if tick.is_multiple_of(LOOKS_EVERY_TICKS) {
                let player = self.players.get(&eye.peer).filter(|_| !eye.leaves);
                let physics = context.ports.physics.as_ref();
                eye.sees = player.is_some_and(|player| {
                    apart(eye.place, player.place).0 <= SEES_WITHIN_M
                        && self.sees(eye.place, player, physics)
                });
            }
            let mut players = self.players.values();
            let is_gone =
                eye.leaves && players.all(|player| apart(eye.place, player.place).0 > COMES_FROM_M);
            if is_gone {
                context.world.despawn(eye.entity);
            }
            !is_gone
        });
        self.town.eyes = eyes;
    }
}

/// How high over a player's feet the line of sight to them goes, in metres.
fn seen_at_m(player: &Player) -> f64 {
    if player.is_in_car() {
        SEEN_IN_CAR_M
    } else if player.character.looks_out() == Some(LooksOut::Over) {
        SEEN_AT_M
    } else if player.character.is_low() {
        SEEN_LOW_M
    } else {
        SEEN_AT_M
    }
}

impl Eye {
    /// Flies on for `dt` seconds: to a place and round it, or straight off.
    fn flies(&mut self, over: Option<Geodetic>, ground_m: Option<f64>, dt: f64) {
        let frame = LocalFrame::at(self.place);
        let wanted = if let Some(over) = over {
            let to = frame.to_local(over.to_ecef());
            let (east, north) = (to.x, -to.z);
            let away_m = hypot(east, north).max(1e-3);
            let (ahead_east, ahead_north) = (east / away_m, north / away_m);
            // Straight at it from afar, and round it once there.
            let round = (1.0 - (away_m - ROUND_M) / (ROUND_M * 2.0)).clamp(0.0, 1.0);
            let inward = ((away_m - ROUND_M) / ROUND_M).clamp(-1.0, 1.0);
            let along_m_s = ROUNDS_M_S + (FLIES_M_S - ROUNDS_M_S) * (1.0 - round);
            (
                (ahead_east * inward + ahead_north * round) * along_m_s,
                (ahead_north * inward - ahead_east * round) * along_m_s,
            )
        } else {
            let (sin, cos) = self.heading_rad.sin_cos();
            (sin * FLIES_M_S, cos * FLIES_M_S)
        };
        let share = (dt / EASES_S).min(1.0);
        self.velocity.0 += (wanted.0 - self.velocity.0) * share;
        self.velocity.1 += (wanted.1 - self.velocity.1) * share;
        if hypot(self.velocity.0, self.velocity.1) > 1.0 {
            let turn = wrap_angle(self.velocity.0.atan2(self.velocity.1) - self.heading_rad);
            let most = TURNS_RAD_S * dt;
            self.heading_rad = wrap_angle(self.heading_rad + turn.clamp(-most, most));
        }
        let to_m = ground_m.map_or(self.place.height_m, |ground_m| ground_m.max(0.0) + HIGH_M);
        let climbs_m = (to_m - self.place.height_m).clamp(-RISES_M_S * dt, RISES_M_S * dt);
        let at = DVec3::new(self.velocity.0 * dt, 0.0, -self.velocity.1 * dt);
        let on = Geodetic::from_ecef(frame.to_world(at));
        let height_m = self.place.height_m + climbs_m;
        self.place = Geodetic::new(on.latitude_rad, on.longitude_rad, height_m);
    }
}

impl PlayServer {
    /// What a player is shown of how the police stand to them.
    pub(in crate::play::server) fn police_status(&self, peer: PeerId, player: &Player) -> Police {
        match player.attention.standing(&self.town.law) {
            Standing::Unnoticed => Police::Calm,
            Standing::Warned => Police::Warned,
            Standing::Sought(wanted) => Police::Sought {
                wanted,
                is_seen: self.town.is_seen_by_officers(peer)
                    || self
                        .town
                        .eyes
                        .iter()
                        .any(|eye| eye.peer == peer && eye.sees),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_entity::World;

    #[test]
    fn a_helicopter_comes_and_goes_round_and_leaves() {
        let over = Geodetic::from_degrees(34.01, -118.49, 5.0);
        let mut eye = Eye {
            peer: PeerId(1),
            place: offset(&LocalFrame::at(over), 700.0, 200.0, 120.0),
            sees: false,
            entity: World::new().spawn(),
            heading_rad: 0.0,
            velocity: (0.0, 0.0),
            leaves: false,
        };
        let dt = 1.0 / 60.0;
        for _ in 0..60 * 40 {
            eye.flies(Some(over), Some(5.0), dt);
        }
        let mut turned = 0.0;
        for _ in 0..60 * 30 {
            let before = eye.heading_rad;
            eye.flies(Some(over), Some(5.0), dt);
            turned += wrap_angle(eye.heading_rad - before);
            let (away_m, _) = apart(eye.place, over);
            assert!((20.0..100.0).contains(&away_m), "{away_m}");
        }
        assert!(turned.abs() > 3.0, "{turned}");
        assert!((eye.place.height_m - 5.0 - HIGH_M).abs() < 1.0);
        for _ in 0..60 * 30 {
            eye.flies(None, Some(5.0), dt);
        }
        assert!(apart(eye.place, over).0 > COMES_FROM_M);
    }
}
