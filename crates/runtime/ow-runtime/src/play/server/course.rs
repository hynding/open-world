//! Marking the course of a session, and keeping a replay on it.

use super::craft::{Air, Craft};
use super::{Mode, PlayServer, Player};
use crate::ServerContext;
use crate::play::course::{CarMark, CraftMark, Mark, PlayerMark, Seated};
use ow_character::{Character, heading_vector};
use ow_flight::{Canopy, Flyer, Freefall, Jetpack};
use ow_geo::Geodetic;
use ow_math::{DVec3, Transform, Vec3};
use ow_port_net::PeerId;
use ow_session::PlayerActivity;
use ow_vehicles::{Dinghy, Flight, JetSki, Paddleboard, Windsurfer};

/// How far a player or a vehicle may be from the mark and be left alone,
/// in metres.
const STRAYED_M: f64 = 0.25;
/// How far a vehicle may be turned from the mark and be left alone, in
/// radians.
const TURNED_RAD: f64 = 0.1;
/// The least speed at which a vehicle nobody is in is still marked, in
/// metres per second.
const MOVING_M_S: f64 = 0.05;

/// What holding a replay to one mark took.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Held {
    /// How far the player who had strayed the furthest was from where
    /// they were recorded, in metres.
    pub(super) strayed_m: f64,
    /// How many players and vehicles were put back.
    pub(super) put_back: u64,
    /// How many players were doing something else than recorded and could
    /// not be put right.
    pub(super) astray: u64,
}

/// How a player on foot, afloat or in the air moves, in metres per second
/// east, up and south.
fn velocity_of(player: &Player) -> DVec3 {
    player
        .air
        .as_ref()
        .map_or(player.character.velocity, Air::velocity)
}

/// The largest angle between two headings, in radians.
fn turned(a_rad: f64, b_rad: f64) -> f64 {
    ow_math::wrap_angle(a_rad - b_rad).abs()
}

/// How a player who is in the air by some gear goes on from a mark, or
/// `None` when the mark does not say enough: a line's hook is not in it.
fn air_at(mark: &PlayerMark, tank_kg: f64, rules: &ow_flight::JetpackRules) -> Option<Air> {
    let here = DVec3::new(0.0, mark.place.height_m, 0.0);
    match mark.activity {
        PlayerActivity::Freefall => Some(Air::Freefall(Freefall::new(here, mark.velocity))),
        PlayerActivity::Wingsuit => {
            let mut suit = Flyer::new(here, mark.velocity, mark.facing_rad);
            suit.heading_rad = mark.facing_rad;
            Some(Air::Wingsuit(suit))
        }
        PlayerActivity::Parachute => Some(Air::Parachute(Canopy::open(
            here,
            mark.velocity,
            mark.facing_rad,
        ))),
        PlayerActivity::Jetpack => {
            let mut pack = Jetpack::new(here, mark.velocity, rules);
            pack.fuel_kg = tank_kg.min(pack.fuel_kg);
            Some(Air::Jetpack(pack))
        }
        _ => None,
    }
}

/// Moves a flight that goes on as it was to where and how fast the mark
/// says.
fn move_air(air: &mut Air, mark: &PlayerMark) {
    match air {
        Air::Freefall(fall) => fall.velocity = mark.velocity,
        Air::Wingsuit(suit) => {
            suit.velocity = mark.velocity;
            suit.heading_rad = mark.facing_rad;
        }
        Air::Parachute(canopy) => {
            canopy.velocity = mark.velocity;
            canopy.heading_rad = mark.facing_rad;
        }
        Air::Jetpack(pack) => pack.velocity = mark.velocity,
        Air::Swinging { velocity, .. } => *velocity = mark.velocity,
    }
}

/// The heading, pitch and bank of a craft, its throttle, and whether an
/// aeroplane is on the ground.
fn attitude_of(craft: &Craft) -> (f64, f64, f64, f64, bool) {
    match craft {
        Craft::Plane {
            flyer,
            throttle,
            on_ground,
            ..
        } => (
            flyer.heading_rad,
            flyer.pitch_rad,
            flyer.bank_rad,
            *throttle,
            *on_ground,
        ),
        Craft::Helicopter {
            machine, on_ground, ..
        } => (
            machine.flyer.heading_rad,
            machine.flyer.pitch_rad,
            machine.flyer.bank_rad,
            machine.rotor_share,
            *on_ground,
        ),
        Craft::Boat(boat) => (boat.heading_rad, 0.0, 0.0, 0.0, false),
        Craft::Dinghy(dinghy) => (dinghy.hull.heading_rad, 0.0, dinghy.heel_rad, 0.0, false),
        Craft::JetSki(ski) => (ski.hull.heading_rad, 0.0, ski.lean_rad, 0.0, false),
        Craft::Paddleboard(board) | Craft::Kayak(board) => {
            (board.hull.heading_rad, 0.0, board.tips_rad, 0.0, false)
        }
        Craft::Windsurfer(Windsurfer { board, .. }) => {
            (board.hull.heading_rad, 0.0, board.heel_rad, 0.0, false)
        }
        Craft::Bike(bike)
        | Craft::Cycle(bike)
        | Craft::DockCycle(bike)
        | Craft::Scooter(bike)
        | Craft::Skateboard(bike)
        | Craft::Skates(bike)
        | Craft::DirtBike(bike)
        | Craft::Horse { horse: bike, .. } => (
            bike.heading_rad,
            bike.flight.nose_rad,
            bike.lean_rad,
            0.0,
            !bike.flight.is_up,
        ),
        Craft::Sub(sub) => (sub.heading_rad, 0.0, 0.0, 0.0, false),
        Craft::Machine(worked) => (worked.machine.heading_rad, 0.0, 0.0, 0.0, true),
    }
}

/// Sets a craft going as the mark says.
fn move_craft(craft: &mut Craft, mark: &CraftMark) {
    let ahead_m_s = mark.velocity.dot(heading_vector(mark.heading_rad));
    match craft {
        Craft::Plane {
            flyer,
            throttle,
            on_ground,
            ..
        } => {
            flyer.velocity = mark.velocity;
            flyer.heading_rad = mark.heading_rad;
            flyer.pitch_rad = mark.pitch_rad;
            flyer.bank_rad = mark.bank_rad;
            *throttle = mark.throttle;
            *on_ground = mark.on_ground;
        }
        Craft::Helicopter {
            machine, on_ground, ..
        } => {
            machine.flyer.velocity = mark.velocity;
            machine.flyer.heading_rad = mark.heading_rad;
            machine.flyer.pitch_rad = mark.pitch_rad;
            machine.flyer.bank_rad = mark.bank_rad;
            machine.rotor_share = mark.throttle;
            *on_ground = mark.on_ground;
        }
        Craft::Boat(boat)
        | Craft::Dinghy(Dinghy { hull: boat, .. })
        | Craft::JetSki(JetSki { hull: boat, .. })
        | Craft::Paddleboard(Paddleboard { hull: boat, .. })
        | Craft::Kayak(Paddleboard { hull: boat, .. })
        | Craft::Windsurfer(Windsurfer {
            board: Dinghy { hull: boat, .. },
            ..
        }) => {
            let starboard = heading_vector(mark.heading_rad + std::f64::consts::FRAC_PI_2);
            boat.heading_rad = mark.heading_rad;
            boat.speed_m_s = ahead_m_s;
            boat.drift_m_s = mark.velocity.dot(starboard);
            match craft {
                Craft::Dinghy(dinghy) => dinghy.heel_rad = mark.bank_rad,
                Craft::JetSki(ski) => ski.lean_rad = mark.bank_rad,
                Craft::Paddleboard(board) | Craft::Kayak(board) => board.tips_rad = mark.bank_rad,
                Craft::Windsurfer(surfer) => surfer.board.heel_rad = mark.bank_rad,
                _ => {}
            }
        }
        Craft::Bike(bike)
        | Craft::Cycle(bike)
        | Craft::DockCycle(bike)
        | Craft::Scooter(bike)
        | Craft::Skateboard(bike)
        | Craft::Skates(bike)
        | Craft::DirtBike(bike)
        | Craft::Horse { horse: bike, .. } => {
            bike.heading_rad = mark.heading_rad;
            bike.speed_m_s = ahead_m_s.max(0.0);
            bike.lean_rad = mark.bank_rad;
            bike.flight = Flight {
                climb_m_s: mark.velocity.y,
                is_up: !mark.on_ground && mark.velocity.y != 0.0,
                nose_rad: mark.pitch_rad,
                ..Flight::default()
            };
        }
        Craft::Machine(worked) => {
            worked.machine.heading_rad = mark.heading_rad;
            worked.machine.speed_m_s = ahead_m_s;
        }
        Craft::Sub(sub) => {
            sub.heading_rad = mark.heading_rad;
            sub.speed_m_s = ahead_m_s;
            sub.climb_m_s = mark.velocity.y;
        }
    }
}

impl PlayServer {
    /// What a player is in.
    fn seat_of(player: &Player) -> Seated {
        match (player.driving, player.riding) {
            (Some(index), _) => Seated::Car(index as u32),
            (None, Some(index)) => Seated::Craft(index as u32),
            (None, None) => Seated::Nowhere,
        }
    }

    /// Where everyone and everything they moved is, after `tick` ticks.
    pub(super) fn mark(&self, tick: u64, context: &ServerContext<'_>) -> Mark {
        Mark {
            tick,
            players: self
                .players
                .iter()
                .map(|(peer, player)| PlayerMark {
                    peer: *peer,
                    activity: self.activity(player),
                    seated: Self::seat_of(player),
                    place: player.place,
                    velocity: velocity_of(player),
                    facing_rad: match &player.air {
                        Some(Air::Wingsuit(suit)) => suit.heading_rad,
                        Some(Air::Parachute(canopy)) => canopy.heading_rad,
                        _ => player.character.facing_rad,
                    },
                    health: player.character.health,
                    stamina_s: player.character.stamina_s,
                    money_cents: player.inventory.money_cents,
                    step: player.runner.current_step().map(|step| step as u32),
                    progress: player.runner.step_progress(),
                    clock_s: player.runner.clock_s(),
                })
                .collect(),
            cars: self
                .cars
                .iter()
                .enumerate()
                .filter(|(_, unit)| !unit.gone)
                .filter_map(|(index, unit)| {
                    let state = context.ports.physics.body_state(unit.body).ok()?;
                    let moving = f64::from(state.linear_velocity.length()) > MOVING_M_S;
                    (moving || unit.driver.is_some()).then_some(CarMark {
                        index: index as u32,
                        position: state.transform.translation,
                        rotation: state.transform.rotation,
                        velocity: state.linear_velocity,
                        spin: state.angular_velocity,
                        health: unit.health,
                    })
                })
                .collect(),
            crafts: self
                .crafts
                .iter()
                .enumerate()
                .filter(|(_, unit)| {
                    unit.rider.is_some() || unit.craft.velocity().length() > MOVING_M_S
                })
                .map(|(index, unit)| {
                    let (heading_rad, pitch_rad, bank_rad, throttle, on_ground) =
                        attitude_of(&unit.craft);
                    CraftMark {
                        index: index as u32,
                        place: unit.place,
                        velocity: unit.craft.velocity(),
                        heading_rad,
                        pitch_rad,
                        bank_rad,
                        throttle,
                        on_ground,
                    }
                })
                .collect(),
        }
    }

    /// Puts whoever and whatever has strayed from the recorded course back
    /// on it.
    pub(super) fn hold_to(&mut self, mark: &Mark, context: &mut ServerContext<'_>) -> Held {
        let mut held = Held::default();
        for car in &mark.cars {
            held.put_back += u64::from(self.hold_car(car, context));
        }
        for craft in &mark.crafts {
            held.put_back += u64::from(self.hold_craft(craft));
        }
        for player in &mark.players {
            self.hold_player(player, &mut held, context);
        }
        held
    }

    fn hold_car(&mut self, mark: &CarMark, context: &mut ServerContext<'_>) -> bool {
        let index = mark.index as usize;
        let Some(unit) = self.cars.get_mut(index).filter(|unit| !unit.gone) else {
            return false;
        };
        let physics = context.ports.physics.as_mut();
        let Ok(state) = physics.body_state(unit.body) else {
            return false;
        };
        let ahead = Vec3::new(0.0, 0.0, -1.0);
        let turned_by = state
            .transform
            .rotation
            .rotate(ahead)
            .dot(mark.rotation.rotate(ahead))
            .clamp(-1.0, 1.0)
            .acos();
        if state.transform.translation.distance(mark.position) <= STRAYED_M
            && f64::from(turned_by) <= TURNED_RAD
        {
            return false;
        }
        let transform = Transform::from_translation(mark.position).with_rotation(mark.rotation);
        let _ = physics.set_body_transform(unit.body, transform);
        let _ = physics.set_body_velocity(unit.body, mark.velocity, mark.spin);
        unit.place = Geodetic::from_ecef(mark.position);
        unit.health = mark.health;
        // Being put back is not a crash.
        self.car_put_down_going(index, mark.velocity);
        true
    }

    fn hold_craft(&mut self, mark: &CraftMark) -> bool {
        let Some(unit) = self.crafts.get_mut(mark.index as usize) else {
            return false;
        };
        let (heading_rad, ..) = attitude_of(&unit.craft);
        if unit.place.to_ecef().distance(mark.place.to_ecef()) <= STRAYED_M
            && turned(heading_rad, mark.heading_rad) <= TURNED_RAD
        {
            return false;
        }
        unit.place = mark.place;
        move_craft(&mut unit.craft, mark);
        true
    }

    /// Gets a player out of whatever they are in, wherever that is, and
    /// into what the mark says, if that is free.
    fn seat_as(&mut self, mark: &PlayerMark, context: &mut ServerContext<'_>) {
        let Some(player) = self.players.get_mut(&mark.peer) else {
            return;
        };
        let (driving, riding) = (player.driving.take(), player.riding.take());
        player.air = None;
        if let Some(unit) = driving.and_then(|index| self.cars.get_mut(index)) {
            unit.driver = None;
        }
        if let Some(index) = riding {
            self.release_craft(index);
        }
        match mark.seated {
            Seated::Nowhere => {}
            Seated::Car(index) => self.enter_car(mark.peer, index as usize, context),
            Seated::Craft(index) => {
                let index = index as usize;
                if self
                    .crafts
                    .get(index)
                    .is_some_and(|unit| unit.rider.is_none())
                {
                    self.mount(mark.peer, index, context);
                }
            }
        }
    }

    fn hold_player(&mut self, mark: &PlayerMark, held: &mut Held, context: &mut ServerContext<'_>) {
        let doing = |this: &Self, peer: PeerId| {
            let player = this.players.get(&peer)?;
            Some((this.activity(player), Self::seat_of(player), player.place))
        };
        let Some((activity, seated, place)) = doing(self, mark.peer) else {
            held.astray += 1;
            return;
        };
        let strayed_m = place.to_ecef().distance(mark.place.to_ecef());
        held.strayed_m = held.strayed_m.max(strayed_m);
        if seated != mark.seated {
            self.seat_as(mark, context);
        }
        let fresh = Character::new(DVec3::ZERO, mark.facing_rad, &self.character_rules);
        let jetpack = self.gear.jetpack;
        let Some(player) = self.players.get_mut(&mark.peer) else {
            return;
        };
        let off = strayed_m > STRAYED_M || activity != mark.activity || seated != mark.seated;
        if off {
            held.put_back += 1;
            player.place = mark.place;
        }
        // Whoever is in a vehicle goes where it goes.
        if off && mark.seated == Seated::Nowhere {
            if seated != Seated::Nowhere {
                player.character = fresh;
                player.world_known = true;
            }
            player.character.velocity = mark.velocity;
            player.character.facing_rad = mark.facing_rad;
            if activity == mark.activity {
                if let Some(air) = &mut player.air {
                    move_air(air, mark);
                }
            } else {
                player.air = air_at(mark, player.tank_kg, &jetpack);
            }
            match mark.activity {
                PlayerActivity::OnFoot => player.character.mode = Mode::OnFoot,
                PlayerActivity::Falling => player.character.mode = Mode::Falling,
                PlayerActivity::Swimming | PlayerActivity::Diving => {
                    player.character.mode = Mode::Swimming;
                    player.character.head_under = mark.activity == PlayerActivity::Diving;
                }
                _ => {}
            }
        }
        player.character.health = mark.health;
        player.character.stamina_s = mark.stamina_s;
        player.warmth = ow_character::Warmth::default();
        player.inventory.money_cents = mark.money_cents;
        let step = mark.step.map(|step| step as usize);
        if player.runner.current_step() != step {
            held.put_back += 1;
            player.runner.resume(step, mark.progress, mark.clock_s);
        }
        let now = doing(self, mark.peer).map(|(activity, seated, _)| (activity, seated));
        if now != Some((mark.activity, mark.seated)) {
            held.astray += 1;
        }
    }
}
