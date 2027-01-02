//! Showing a driver their own steering before the server has answered.
//!
//! The client drives a shadow of the player's car: the server's own car
//! model on a flat road, under the same controls. The car is drawn where
//! the server last had it, moved on by what the shadow has done since the
//! newest controls the server had then acted on.
//!
//! The shadow cannot feel a hill, a kerb or a wall. So each time the
//! server is heard, how fast the car really went and turned is set
//! against how fast the shadow did, and the shadow is put right.

use crate::play::server::laws::car_in_world;
use crate::play::server::weather::wind_of;
use ow_math::{DVec3, Quat, Vec3};
use ow_nature::NatureRules;
use ow_rules::{RuleError, RuleSet};
use ow_session::PlayerInput;
use ow_terrain::Ground;
use ow_vehicles::{
    Car, CarControls, CarKind, CarRules, CarView, GroundRules, TuneRules, TuneStages, WHEELS,
    WheelContact,
};
use ow_weather::Weather;
use std::collections::VecDeque;

/// Pulling back brakes above this speed and reverses below it, in metres
/// per second.
const REVERSE_BELOW_M_S: f32 = 1.0;
/// The pull of gravity in metres per second squared.
const GRAVITY_M_S2: f32 = 9.806_65;
/// The longest step the shadow takes at once, in seconds: the tyres'
/// answer depends on it, so it stays near the server's own tick.
const STEP_MOST_S: f64 = 1.0 / 50.0;
/// How hard the server's car is to turn, as a share of a solid block of
/// the car's length and width: most of its weight is in the floor, and
/// the cabin is shorter.
const TURN_INERTIA_SHARE: f32 = 0.86;
/// The longest run of unanswered controls that is led with, in seconds.
const LEAD_KEPT_S: f64 = 1.0;
/// The share of the difference in speed between the server's car and the
/// shadow that is put right each time the server is heard.
const PUT_RIGHT: f32 = 0.5;
/// A difference in speed past which it is put right at once, in metres per
/// second: the car has hit something.
const STRUCK_M_S: f32 = 4.0;
/// How quickly a correction is worked off, per second.
const SETTLE_PER_S: f64 = 6.0;
/// A correction past which the car is drawn where it should be at once,
/// in metres.
const SNAP_M: f64 = 12.0;

/// What a driver's controls ask of a car going forward at
/// `forward_m_s`, with `power` of its strength left, 0 to 1.
pub(crate) fn car_controls(input: &PlayerInput, forward_m_s: f32, power: f32) -> CarControls {
    let pull = -input.forward.min(0.0);
    let reverse = pull > 0.0 && forward_m_s < REVERSE_BELOW_M_S;
    CarControls {
        throttle: power
            * if reverse {
                pull
            } else {
                input.forward.max(0.0)
            },
        brake: if reverse { 0.0 } else { pull },
        steer: input.right,
        handbrake: input.jump,
        reverse,
    }
}

/// The shadow's place on its flat road.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Pose {
    /// Where the balance point is, in metres.
    place: Vec3,
    /// The way the car faces, in radians clockwise from -Z.
    heading_rad: f32,
}

impl Pose {
    /// The way from here to `to` as this car's driver would tell it: to
    /// the right and behind in metres, and the turn in radians.
    fn way_to(&self, to: &Pose) -> (Vec3, f32) {
        (
            facing(self.heading_rad)
                .inverse()
                .rotate(to.place - self.place),
            to.heading_rad - self.heading_rad,
        )
    }
}

/// The rotation of a car facing `heading_rad` clockwise from -Z.
fn facing(heading_rad: f32) -> Quat {
    Quat::from_rotation_y(-heading_rad)
}

/// Controls sent, and where the shadow had got to after them.
#[derive(Debug, Clone, Copy)]
struct Driven {
    sequence: u32,
    seconds: f64,
    after: Pose,
}

/// What the server last said of the car.
#[derive(Debug, Clone, Copy)]
struct Heard {
    sequence: u32,
    /// The server's clock, in seconds.
    at_s: f64,
    place_m: DVec3,
    rotation: Quat,
}

/// The lead of a client's own car.
pub(crate) struct CarLead {
    car: Car,
    /// The rules a saloon goes by as it was made, and what kind of car this is.
    made: CarRules,
    kind: CarKind,
    /// What better parts do.
    tune: TuneRules,
    /// What the ground does.
    ground: GroundRules,
    /// What the world is like.
    nature: NatureRules,
    /// How far the car's parts have been made better.
    stages: TuneStages,
    now: Pose,
    velocity: Vec3,
    /// How fast the shadow turns, in radians per second clockwise.
    turning_rad_s: f32,
    /// Where the shadow was when the newest answered controls had been
    /// acted on.
    answered: Pose,
    unanswered: VecDeque<Driven>,
    heard: Option<Heard>,
    /// How far what is drawn still is from where it should be.
    off_m: DVec3,
    off_turn: Quat,
}

impl CarLead {
    /// A lead with nothing sent yet.
    pub(crate) fn new(rules: CarRules) -> Self {
        let mut car = Car::new(rules);
        let squeeze = rest_squeeze_m(&rules);
        car.compression_m = squeeze;
        Self {
            car,
            made: rules,
            kind: CarKind::Saloon,
            tune: TuneRules::default(),
            ground: GroundRules::default(),
            nature: NatureRules::default(),
            stages: TuneStages::default(),
            now: Pose::default(),
            velocity: Vec3::ZERO,
            turning_rad_s: 0.0,
            answered: Pose::default(),
            unanswered: VecDeque::new(),
            heard: None,
            off_m: DVec3::ZERO,
            off_turn: Quat::IDENTITY,
        }
    }

    /// Leads by the rules a server says are in force.
    pub(crate) fn play_by(&mut self, rules: &RuleSet) -> Result<(), RuleError> {
        let mut in_force = CarRules::realistic();
        in_force.apply(rules)?;
        let mut tune = TuneRules::default();
        tune.apply(rules)?;
        let mut ground = GroundRules::default();
        ground.apply(rules)?;
        let mut nature = NatureRules::default();
        nature.apply(rules)?;
        *self = Self::new(car_in_world(&in_force, &nature));
        self.nature = nature;
        self.tune = tune;
        self.ground = ground;
        Ok(())
    }

    /// Forgets everything: the player is not driving, or not led.
    pub(crate) fn rest(&mut self) {
        if self.heard.is_some() || !self.unanswered.is_empty() {
            let (tune, ground, nature) = (self.tune, self.ground, self.nature);
            *self = Self::new(self.made);
            self.tune = tune;
            self.ground = ground;
            self.nature = nature;
        }
    }

    /// Goes on in a car of a kind, with parts made better to these stages.
    pub(crate) fn fitted_with(&mut self, stages: TuneStages, kind: CarKind) {
        self.car.electric = kind.is_electric();
        if stages != self.stages || kind != self.kind {
            (self.stages, self.kind) = (stages, kind);
            self.car.rules = self.tune.tuned(&kind.rules(&self.made), stages);
        }
    }

    /// Goes on with the car's parts held like this.
    pub(crate) fn worn(&mut self, parts: ow_vehicles::Parts) {
        self.car.parts = parts;
    }

    /// Goes on over ground of this kind in this weather.
    pub(crate) fn stands_on(&mut self, ground: Ground, weather: &Weather) {
        self.car.footing =
            self.ground
                .footing(ground, weather.wetness, weather.grip() * self.nature.grip);
        let middle_m = self.car.rules.height_m * 0.5;
        self.car.wind_m_s = wind_of(weather, middle_m).as_vec3();
    }

    /// Notes controls as they are sent. `seconds` is how long they stand
    /// for, and `power` the share of its power the car has left, 0 to 1.
    pub(crate) fn sent(&mut self, input: &PlayerInput, seconds: f64, power: f32) {
        let seconds = if seconds.is_finite() {
            seconds.clamp(0.0, 0.25)
        } else {
            0.0
        };
        let steps = (seconds / STEP_MOST_S).ceil().max(1.0);
        for _ in 0..steps as u32 {
            self.step(input, (seconds / steps) as f32, power);
        }
        self.unanswered.push_back(Driven {
            sequence: input.sequence,
            seconds,
            after: self.now,
        });
        let mut held: f64 = self.unanswered.iter().map(|one| one.seconds).sum();
        while held > LEAD_KEPT_S {
            let Some(dropped) = self.unanswered.pop_front() else {
                break;
            };
            held -= dropped.seconds;
            self.answered = dropped.after;
        }
    }

    fn step(&mut self, input: &PlayerInput, dt: f32, power: f32) {
        if dt <= 0.0 {
            return;
        }
        let rules = self.car.rules;
        let rotation = facing(self.now.heading_rad);
        let forward_m_s = self.velocity.dot(rotation.rotate(-Vec3::Z));
        let controls = car_controls(input, forward_m_s, power);
        let reach_m = self.car.reach_m();
        let contacts: [Option<WheelContact>; WHEELS] = rest_squeeze_m(&rules).map(|squeeze_m| {
            Some(WheelContact {
                distance_m: reach_m - squeeze_m,
                normal: Vec3::Y,
            })
        });
        let view = CarView {
            rotation,
            linear_velocity: self.velocity,
            angular_velocity: Vec3::Y * -self.turning_rad_s,
            gravity: Vec3::Y * -self.nature.gravity_m_s2 as f32,
        };
        let (mut force, mut turn_n_m) = (Vec3::ZERO, 0.0);
        for one in self.car.step(dt, &controls, &view, &contacts) {
            force += one.force;
            turn_n_m += one.offset_m.cross(one.force).y;
        }
        let mass = (rules.mass_kg as f32).max(1.0);
        let (wide, long) = (rules.width_m as f32, rules.length_m as f32);
        let inertia = (mass * (wide * wide + long * long) / 12.0 * TURN_INERTIA_SHARE).max(1.0);
        self.velocity += Vec3::new(force.x, 0.0, force.z) * (dt / mass);
        self.turning_rad_s -= turn_n_m / inertia * dt;
        self.now.place += self.velocity * dt;
        self.now.heading_rad += self.turning_rad_s * dt;
    }

    /// Takes in what the server last said: the newest controls it had
    /// acted on, its clock then in seconds, and where it had the car, in
    /// Earth-centred metres.
    pub(crate) fn heard(&mut self, sequence: u32, at_s: f64, place_m: DVec3, rotation: Quat) {
        let shown = self.place(0.0);
        let news = Heard {
            sequence,
            at_s,
            place_m,
            rotation,
        };
        if let Some(before) = self.heard {
            if at_s <= before.at_s {
                return;
            }
            if before.sequence != sequence && !super::at_or_before(sequence, before.sequence) {
                self.put_right(&before, &news);
            }
        } else {
            let _ = self.answer(sequence);
        }
        self.heard = Some(news);
        // What was drawn stays where it was and settles from there.
        let (Some((was_m, was_turned)), Some((place_m, rotation))) = (shown, self.target()) else {
            return;
        };
        self.off_m = was_m - place_m;
        self.off_turn = (was_turned * rotation.inverse()).normalize();
        if self.off_m.length() > SNAP_M {
            self.off_m = DVec3::ZERO;
            self.off_turn = Quat::IDENTITY;
        }
    }

    /// Lets go of the controls up to `sequence`, and says for how long
    /// they stood, in seconds.
    fn answer(&mut self, sequence: u32) -> f64 {
        let mut seconds = 0.0;
        while let Some(first) = self.unanswered.front() {
            if !super::at_or_before(first.sequence, sequence) {
                break;
            }
            seconds += first.seconds;
            self.answered = first.after;
            self.unanswered.pop_front();
        }
        seconds
    }

    /// Sets how the server's car went between two hearings against how
    /// the shadow did, and mends the shadow from then to now.
    fn put_right(&mut self, before: &Heard, news: &Heard) {
        let from = self.answered;
        let held_s = self.answer(news.sequence) as f32;
        let took_s = (news.at_s - before.at_s) as f32;
        if held_s <= 0.0 || took_s <= 0.0 {
            return;
        }
        let (went, turned) = from.way_to(&self.answered);
        let back = before.rotation.inverse();
        let really_went = back.rotate((news.place_m - before.place_m).as_vec3()) / took_s;
        // Small turns about the car's own upright, clockwise.
        let really_turned = -2.0 * (back * news.rotation).normalize().y;
        let really_turned = if really_turned.abs() > 1.0 {
            0.0
        } else {
            really_turned / took_s
        };
        let missing = really_went - went / held_s;
        let missing = Vec3::new(missing.x, 0.0, missing.z);
        let share = if missing.length() > STRUCK_M_S {
            1.0
        } else {
            PUT_RIGHT
        };
        let faster = facing(from.heading_rad).rotate(missing) * share;
        let quicker = (really_turned - turned / held_s) * share;
        self.velocity += faster;
        self.turning_rad_s += quicker;
        let mut since_s = 0.0;
        for one in &mut self.unanswered {
            since_s += one.seconds as f32;
            one.after.place += faster * since_s;
            one.after.heading_rad += quicker * since_s;
        }
        if let Some(last) = self.unanswered.back() {
            self.now = last.after;
        }
    }

    /// Where the car should be drawn, in Earth-centred metres.
    fn target(&self) -> Option<(DVec3, Quat)> {
        let heard = self.heard?;
        let (way, turn) = self.answered.way_to(&self.now);
        Some((
            heard.place_m + heard.rotation.rotate(way).as_dvec3(),
            (heard.rotation * facing(turn)).normalize(),
        ))
    }

    /// Where to draw the car now, in Earth-centred metres, given the
    /// seconds since the last frame. `None` until the server has been
    /// heard.
    pub(crate) fn place(&mut self, seconds: f64) -> Option<(DVec3, Quat)> {
        let (place_m, rotation) = self.target()?;
        let left = (-seconds.max(0.0) * SETTLE_PER_S).exp();
        self.off_m *= left;
        self.off_turn = Quat::IDENTITY.slerp(self.off_turn, left as f32);
        Some((place_m + self.off_m, (self.off_turn * rotation).normalize()))
    }
}

/// How far each wheel's spring is squeezed with the car at rest on a flat
/// road, in metres.
fn rest_squeeze_m(rules: &CarRules) -> [f32; WHEELS] {
    let on_axle = |share: f64| {
        (rules.mass_kg * f64::from(GRAVITY_M_S2) * share * 0.5 / rules.spring_n_per_m.max(1.0))
            as f32
    };
    let (front, rear) = (
        on_axle(rules.front_weight_share),
        on_axle(1.0 - rules.front_weight_share),
    );
    [front, front, rear, rear]
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    /// How many ticks controls take to reach the made-up server, and its
    /// word takes to come back.
    const LATE: u32 = 9;

    /// A server that drives a car as the shadow does, up to a wall this
    /// many metres off, heard every third tick.
    fn drive_at_a_wall(wall_m: f32, frames: u32) -> Vec<(f64, f64)> {
        let start = DVec3::new(6.0e6, 1.0e6, 2.0e6);
        let input = |sequence: u32| PlayerInput {
            sequence,
            forward: 1.0,
            ..PlayerInput::default()
        };
        let mut server = CarLead::new(CarRules::realistic());
        let mut lead = CarLead::new(CarRules::realistic());
        let mut said = VecDeque::new();
        let mut seen = Vec::new();
        for tick in 1..=frames {
            if tick > LATE {
                let sequence = tick - LATE;
                server.step(&input(sequence), DT as f32, 1.0);
                if server.now.place.z < -wall_m {
                    server.now.place.z = -wall_m;
                    server.velocity = Vec3::ZERO;
                }
                if tick % 3 == 0 {
                    said.push_back((tick + LATE, tick, sequence, server.now.place));
                }
            }
            if said.front().is_some_and(|(at, ..)| *at == tick)
                && let Some((_, at, sequence, place)) = said.pop_front()
            {
                let place_m = start + place.as_dvec3();
                lead.heard(sequence, f64::from(at) * DT, place_m, Quat::IDENTITY);
            }
            if let Some((place_m, _)) = lead.place(DT) {
                seen.push((start.z - place_m.z, f64::from(-server.now.place.z)));
            }
            lead.sent(&input(tick), DT, 1.0);
        }
        seen
    }

    #[test]
    fn an_open_road_is_led_across_without_being_put_right() {
        let seen = drive_at_a_wall(1.0e6, 600);
        for (at, (drawn, _)) in seen.iter().enumerate().take(seen.len() - LATE as usize) {
            let then = seen[at + LATE as usize].1;
            assert!((drawn - then).abs() < 0.6, "{at}: {drawn} {then}");
        }
        assert!(seen.last().unwrap().0 > 100.0);
    }

    #[test]
    fn a_wall_the_client_cannot_see_stops_the_car_all_the_same() {
        let wall_m = 40.0;
        let seen = drive_at_a_wall(wall_m, 900);
        let struck = seen.iter().position(|(_, real)| *real > 39.9).unwrap();
        // Drawn past the wall for as long as the news takes, then back.
        for (drawn, _) in seen.iter().skip(struck + 45) {
            assert!((drawn - f64::from(wall_m)).abs() < 1.0, "{drawn}");
        }
        let past = seen.iter().map(|(drawn, _)| *drawn).fold(0.0, f64::max);
        assert!(past - f64::from(wall_m) < 6.0, "{past}");
    }

    #[test]
    fn a_dead_link_does_not_drive_the_car_off() {
        let mut lead = CarLead::new(CarRules::realistic());
        lead.heard(0, 0.0, DVec3::new(6.0e6, 0.0, 0.0), Quat::IDENTITY);
        for sequence in 1..=1_200 {
            let input = PlayerInput {
                sequence,
                forward: 1.0,
                ..PlayerInput::default()
            };
            lead.sent(&input, DT, 1.0);
        }
        let (place_m, _) = lead.place(DT).unwrap();
        let ahead_m = (place_m - DVec3::new(6.0e6, 0.0, 0.0)).length();
        assert!(ahead_m < 60.0, "{ahead_m}");
    }
}
