//! A four-wheeled car.

use crate::parts::Build;
use crate::tyre::side_hold;
use crate::{Footing, Held, Parts};
use ow_math::{Quat, Vec3};
use ow_rules::rule_struct;

/// The number of wheels: front left, front right, rear left, rear right.
pub const WHEELS: usize = 4;

/// The density of air at sea level in kilograms per cubic metre.
const AIR_DENSITY_KG_M3: f32 = 1.225;
/// The pull of gravity in metres per second squared.
const GRAVITY_M_S2: f32 = 9.806_65;
/// How much stiffer the suspension is once it is fully squeezed.
const BUMP_STOP_STIFFNESS: f32 = 5.0;
/// The share of a wheel's sideways slip its tyre cancels in one step. Below
/// 1 so the tyre cannot overshoot and wobble.
const SLIP_RELAXATION: f32 = 0.5;
/// The speed below which the brakes hold the car still, in metres per second.
const HOLD_SPEED_M_S: f32 = 0.3;
/// The steepest place, as rise over run, on which a car stands by itself with
/// no brake on: a road's fall to its gutter, not a hill.
const STANDS_ON_SLOPE: f32 = 0.04;
/// Gearbox ratios from first gear up.
const GEAR_RATIOS: [f32; 5] = [3.45, 1.95, 1.3, 0.97, 0.78];
/// How many times an electric motor turns for each turn of the wheels. It has
/// no gears to change.
const MOTOR_RATIO: f32 = 10.0;
/// The turns a minute from which an electric motor gives no more power, only
/// the same at a higher speed, as a share of the red line.
const MOTOR_FULL_POWER_SHARE: f32 = 0.7;
/// The reverse gear ratio.
const REVERSE_RATIO: f32 = 3.2;
/// Engine speed at which the gearbox shifts up, as a share of the red line.
const SHIFT_UP_SHARE: f32 = 0.92;
/// Engine speed below which the gearbox shifts down, as a share of the red line.
const SHIFT_DOWN_SHARE: f32 = 0.42;
/// How long the engine does not pull while the gearbox changes up, in seconds.
const SHIFT_S: f32 = 0.22;
/// What a closed throttle holds the car back with at the red line, as a share of the
/// engine's greatest turning force.
const ENGINE_BRAKES: f32 = 0.22;
/// What an electric motor holds a car back with once nobody gives power, in metres per second
/// squared, and below which speed that fades, in metres per second: it charges the battery.
const MOTOR_SLOWS_M_S2: f32 = 1.1;
const MOTOR_FADES_M_S: f32 = 4.0;
/// The handbrake throws the car into a slide when the wheel is turned by more than this share
/// of its way, 0 to 1. With the wheel straight the rear wheels are held just short of locking.
const THROWN_FROM_STEER: f32 = 0.2;
/// How much of its grip a rear wheel then brakes with, 0 to 1: the rest keeps the car straight.
const PULLED_HOLDS: f32 = 0.6;
/// The slowest a car goes for its helps to look at which way it slides, in metres per second.
const HELPS_FROM_M_S: f32 = 5.0;
/// How far from where it points a car may go before the front wheels are turned with the
/// slide, in radians.
const SLIDES_FROM_RAD: f32 = 0.06;
/// A car that slid under the handbrake goes straight again below this, in radians. Until
/// then its helps let it slide.
const STRAIGHT_BELOW_RAD: f32 = 0.05;
/// How long the helps let a slide go on for a driver who holds the wheel straight, in
/// seconds: one with much power would never come out of it by itself.
const SLIDES_ON_S: f32 = 1.5;
/// How much more of what a corner of the car weighs one wheel of an axle may pull than the
/// other did just before, with all of the help: more on one side turns the car round.
const PULLS_MORE: f32 = 0.1;
/// From how far round the wheel is, as a share of all the way, the driver means to turn.
const STEERS_FROM: f32 = 0.05;
/// How far a car may slide before it is kept from spinning, and how much further until all
/// of the help is used, in radians.
const SPINS_FROM_RAD: f32 = 0.35;
const SPINS_OVER_RAD: f32 = 0.3;
/// How hard a slide that goes too far is caught, as a share of the car's weight at each axle.
const CATCHES: f32 = 0.3;
/// How much of the grip that is free along a wheel the traction help lets the engine use.
const HELPED_PULL: f32 = 0.95;
/// How far past what the driver asks for a car may turn before a wheel is braked, in
/// radians per second, and how much more it may turn until all of the help is used.
const TURNS_OVER_RAD_S: f32 = 0.12;
const TURNS_FULL_RAD_S: f32 = 0.5;
/// How far down a hub reaches where its wheel is gone, as a share of the wheel's radius.
const HUB_REACHES: f32 = 0.45;
/// What a bare hub scrapes over the road with, and what it holds sideways, both as a share
/// of the weight on it.
const HUB_SCRAPES: f32 = 0.42;
const HUB_HOLDS: f32 = 0.3;
/// The share of its usual push that a driven wheel still gives while the one on the other
/// side is gone: most of it goes where there is nothing to turn, unless the car's helps brake
/// that side.
const DRIVES_ALONE: f32 = 0.55;
/// What a wheel that hangs loose keeps of its grip, what it drags, as a share of the weight
/// on it, and how far it points outwards, in radians.
const LOOSE_GRIP: f32 = 0.6;
const LOOSE_DRAGS: f32 = 0.05;
const LOOSE_TOE_RAD: f32 = 0.09;
/// The wind from the side that a driver holds the car against without a thought, in metres per
/// second, and how fast a car goes that feels all of a stronger one.
const BREEZE_M_S: f32 = 7.0;
const FELT_FROM_M_S: f32 = 8.0;
/// How much of its length times its height a car holds against the wind, and how far ahead of its
/// balance point that pushes, as a share of its length.
const SIDE_SHARE: f32 = 0.75;
const AHEAD_SHARE: f32 = 0.04;

rule_struct! {
    /// One car. The defaults are a compact front-wheel-drive saloon.
    pub struct CarRules under "car" {
        /// Mass with a driver, in kilograms.
        mass_kg: 1_350.0,
        /// Overall length in metres.
        length_m: 4.4,
        /// Overall width in metres.
        width_m: 1.78,
        /// Overall height in metres.
        height_m: 1.45,
        /// Distance between the front and rear axles, in metres.
        wheelbase_m: 2.65,
        /// Distance between the left and right wheels, in metres.
        track_m: 1.55,
        /// The share of the weight on the front wheels, 0 to 1.
        front_weight_share: 0.58,
        /// Height of the balance point above the road at rest, in metres.
        balance_height_m: 0.52,
        /// Wheel radius in metres.
        wheel_radius_m: 0.31,
        /// How far a wheel can move up from its rest position, in metres.
        suspension_travel_m: 0.11,
        /// Suspension stiffness per wheel, in newtons per metre.
        spring_n_per_m: 42_000.0,
        /// Suspension damping per wheel, in newton seconds per metre.
        damper_n_s_per_m: 4_200.0,
        /// The engine's greatest turning force, in newton metres.
        engine_torque_n_m: 205.0,
        /// The engine speed where it gives up, in turns per minute.
        red_line_rpm: 6_500.0,
        /// The final drive ratio between gearbox and wheels.
        final_drive: 4.1,
        /// The share of engine power that reaches the road, 0 to 1.
        drive_efficiency: 0.88,
        /// The most the brakes can slow the car, in newtons over all wheels.
        brake_force_n: 15_000.0,
        /// Drag area: frontal area times drag coefficient, in square metres.
        drag_area_m2: 0.66,
        /// How much of the push of a strong wind from the side a car takes: 0 for none, 1 for
        /// what its height and its length make of it.
        side_wind: 1.0,
        /// Rolling resistance as a share of the weight on a wheel.
        rolling_resistance: 0.013,
        /// Tyre grip: the sideways or braking force a tyre can give as a
        /// share of the weight on it. About 1 on dry tarmac.
        tyre_grip: 1.0,
        /// The share of the engine's pull that goes to the rear wheels: 0 drives the front
        /// ones, 1 the rear ones, and between them all four.
        rear_drive: 0.0,
        /// How far the wheels have to be turned from the way they go to hold the most, in
        /// radians.
        best_slip_rad: 0.12,
        /// The share of its grip a tyre keeps once it slides, 0 to 1.
        sliding_grip: 0.78,
        /// How much of what the engine and the brakes would do to make the car slide its
        /// helps keep from it, from 0 for none to 1. Pulling the handbrake puts them off until
        /// the car goes straight again.
        stability: 0.9,
        /// How far the front wheels turn with a slide by themselves, as a share of it.
        steers_into_slide: 0.7,
        /// How far a driver who goes straight ahead turns the front wheels against each turn
        /// the car makes by itself, in radians for each radian per second.
        holds_straight_s: 0.3,
        /// The most the front wheels turn, in radians.
        max_steer_rad: 0.6,
        /// The speed at which steering has narrowed to half, in metres per second.
        steer_narrowing_speed_m_s: 14.0,
        /// How fast the wheels turn toward where the driver points them, in radians per second.
        steer_rate_rad_s: 2.6,
    }
}

impl CarRules {
    /// A compact saloon in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// More power, more grip and quicker steering.
    pub fn arcade() -> Self {
        Self {
            engine_torque_n_m: 330.0,
            tyre_grip: 1.6,
            brake_force_n: 24_000.0,
            steer_narrowing_speed_m_s: 24.0,
            steer_rate_rad_s: 5.0,
            sliding_grip: 0.9,
            stability: 1.0,
            ..Self::default()
        }
    }

    /// The free length of the suspension from its mount to the wheel's
    /// centre, in metres, chosen so the car rests at its balance height.
    fn free_length_m(&self) -> f32 {
        let per_wheel_n = self.mass_kg as f32 * GRAVITY_M_S2 / WHEELS as f32;
        let squeeze = per_wheel_n / (self.spring_n_per_m as f32).max(1.0);
        (self.balance_height_m - self.mount_drop_m() - self.wheel_radius_m) as f32 + squeeze
    }

    /// How far below the balance point the suspension mounts sit, in metres.
    /// (Negative: the mounts are above it, so the body cannot touch down
    /// before the suspension is fully squeezed.)
    fn mount_drop_m(&self) -> f64 {
        -0.05
    }
}

/// What the driver is doing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CarControls {
    /// The accelerator, 0 to 1.
    pub throttle: f32,
    /// The foot brake, 0 to 1.
    pub brake: f32,
    /// The steering wheel, -1 for full left to 1 for full right.
    pub steer: f32,
    /// The handbrake, which locks the rear wheels.
    pub handbrake: bool,
    /// Reverse gear is selected.
    pub reverse: bool,
}

/// What the model needs to know about the car's body. Vectors are in the
/// world's axes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarView {
    /// The body's orientation.
    pub rotation: Quat,
    /// How the balance point is moving, in metres per second.
    pub linear_velocity: Vec3,
    /// How the body is turning, in radians per second.
    pub angular_velocity: Vec3,
    /// The pull of gravity as an acceleration, in metres per second squared.
    pub gravity: Vec3,
}

/// Where a wheel's ray met the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WheelContact {
    /// The distance from the suspension mount to the ground along the
    /// body's down direction, in metres.
    pub distance_m: f32,
    /// The unit normal of the ground there, in the world's axes.
    pub normal: Vec3,
}

/// A force to apply to the car's body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarForce {
    /// The force in newtons, in the world's axes.
    pub force: Vec3,
    /// Where it acts, as an offset from the balance point in the world's
    /// axes, in metres.
    pub offset_m: Vec3,
}

/// One car's moving parts.
#[derive(Debug, Clone, PartialEq)]
pub struct Car {
    /// The rules this car follows.
    pub rules: CarRules,
    /// Where the front wheels point, in radians, positive to the right.
    pub steer_rad: f32,
    /// Whether an electric motor drives it: that pulls at once from a stand,
    /// has one gear, and gives something back when the car brakes.
    pub electric: bool,
    /// The gear engaged: -1 for reverse, otherwise 1 upward.
    pub gear: i8,
    /// Engine speed in turns per minute: 0 in an electric car, which has no
    /// engine.
    pub engine_rpm: f32,
    /// What the engine or the motor gave in the last step, in watts. It is
    /// below 0 by what the brakes of an electric car took.
    pub engine_power_w: f32,
    /// How far each wheel's suspension is squeezed, in metres.
    pub compression_m: [f32; WHEELS],
    /// True for each wheel that touched the ground in the last step.
    pub grounded: [bool; WHEELS],
    /// How far each wheel has turned, in radians, for drawing.
    pub wheel_angle_rad: [f32; WHEELS],
    /// How fast the car is moving forward, in metres per second.
    pub speed_m_s: f32,
    /// How much of its hold each wheel has let go of, from 0 for none to 1 for one that
    /// spins or skids.
    pub sliding: [f32; WHEELS],
    /// How long the gearbox still takes to change up, in seconds.
    shift_left_s: f32,
    /// Whether the driver has thrown the car into a slide with the handbrake.
    thrown: bool,
    /// For how long the wheel has been held straight in the slide since, in seconds.
    straight_s: f32,
    /// What the engine moved the car on with at each wheel in the last step, in newtons, or
    /// nothing where the wheel was off the ground.
    pulled_n: [Option<f32>; WHEELS],
    /// What the ground under the car does for it.
    pub footing: Footing,
    /// How the air round the car moves, in metres per second, in the same axes as its velocity.
    pub wind_m_s: Vec3,
    /// Which of its parts hang loose or are gone.
    pub parts: Parts,
}

impl Car {
    /// A car at rest in first gear.
    pub fn new(rules: CarRules) -> Self {
        Self {
            rules,
            steer_rad: 0.0,
            electric: false,
            gear: 1,
            engine_rpm: 800.0,
            engine_power_w: 0.0,
            compression_m: [0.0; WHEELS],
            grounded: [false; WHEELS],
            wheel_angle_rad: [0.0; WHEELS],
            speed_m_s: 0.0,
            sliding: [0.0; WHEELS],
            shift_left_s: 0.0,
            thrown: false,
            pulled_n: [None; WHEELS],
            straight_s: 0.0,
            footing: Footing::default(),
            wind_m_s: Vec3::ZERO,
            parts: Parts::WHOLE,
        }
    }

    /// Where each suspension mount is in the car's own axes, in metres:
    /// front left, front right, rear left, rear right.
    pub fn mounts(&self) -> [Vec3; WHEELS] {
        let rules = &self.rules;
        let half_track = (rules.track_m * 0.5) as f32;
        // The balance point sits nearer the heavier end.
        let to_front = (rules.wheelbase_m * (1.0 - rules.front_weight_share)) as f32;
        let to_rear = (rules.wheelbase_m * rules.front_weight_share) as f32;
        let y = -rules.mount_drop_m() as f32;
        [
            Vec3::new(-half_track, y, -to_front),
            Vec3::new(half_track, y, -to_front),
            Vec3::new(-half_track, y, to_rear),
            Vec3::new(half_track, y, to_rear),
        ]
    }

    /// How far down from a mount a wheel can reach the ground, in metres.
    pub fn reach_m(&self) -> f32 {
        self.rules.free_length_m() + self.rules.wheel_radius_m as f32
    }

    /// The height of the balance point above flat ground at rest, in metres.
    pub fn rest_height_m(&self) -> f32 {
        self.rules.balance_height_m as f32
    }

    /// Where each wheel's centre is in the car's own axes, for drawing.
    pub fn wheel_centers(&self) -> [Vec3; WHEELS] {
        let mounts = self.mounts();
        let free = self.rules.free_length_m();
        std::array::from_fn(|i| mounts[i] - Vec3::Y * (free - self.compression_m[i]))
    }

    fn ratio(&self) -> f32 {
        if self.gear < 0 {
            -REVERSE_RATIO
        } else {
            GEAR_RATIOS[(self.gear.max(1) as usize - 1).min(GEAR_RATIOS.len() - 1)]
        }
    }

    /// The engine's turning force at a speed, as a share of its greatest: a
    /// broad hump that falls away toward the red line.
    fn torque_share(&self, rpm: f32) -> f32 {
        let x = (rpm / self.rules.red_line_rpm as f32).clamp(0.0, 1.1);
        if x >= 1.0 {
            return 0.0;
        }
        (0.55 + 1.6 * x - 1.45 * x * x).clamp(0.0, 1.0)
    }

    /// What an electric motor turns the wheels with, in newton metres, at a
    /// speed in metres per second.
    fn motor_torque(&self, throttle: f32, speed_m_s: f32) -> f32 {
        let rules = &self.rules;
        let turns_rad_s = speed_m_s.abs() / (rules.wheel_radius_m as f32).max(0.05) * MOTOR_RATIO;
        let full_rad_s =
            rules.red_line_rpm as f32 * MOTOR_FULL_POWER_SHARE * std::f32::consts::TAU / 60.0;
        let share = (full_rad_s / turns_rad_s.max(1e-3)).min(1.0);
        rules.engine_torque_n_m as f32 * share * throttle * MOTOR_RATIO
    }

    /// How much further in the car turns than its driver steers, from -1 for all the help
    /// there is against a turn to the left, to 1 for one to the right.
    fn turns_over(&self, view: &CarView, up: Vec3, asked_rad: f32) -> f32 {
        let speed = self.speed_m_s;
        if speed.abs() < HELPS_FROM_M_S {
            return 0.0;
        }
        let rules = &self.rules;
        let turns_rad_s = -view.angular_velocity.dot(up);
        let holds = rules.tyre_grip as f32 * self.footing.grip.clamp(0.0, 1.0);
        let most = holds * GRAVITY_M_S2 / speed.abs();
        let asked =
            (speed * asked_rad.tan() / (rules.wheelbase_m as f32).max(0.5)).clamp(-most, most);
        let over = if turns_rad_s >= 0.0 {
            turns_rad_s - asked.max(0.0)
        } else {
            turns_rad_s - asked.min(0.0)
        };
        let past = (over.abs() - TURNS_OVER_RAD_S).max(0.0) / TURNS_FULL_RAD_S;
        past.min(1.0).copysign(over)
    }

    /// Advances the car's moving parts by `dt_seconds` and returns the
    /// forces to apply to its body for that time.
    ///
    /// Where a wheel is gone the car goes down on its hub, which scrapes, holds little and
    /// neither drives nor brakes.
    pub fn step(
        &mut self,
        dt_seconds: f32,
        controls: &CarControls,
        view: &CarView,
        contacts: &[Option<WheelContact>; WHEELS],
    ) -> Vec<CarForce> {
        let mut forces = Vec::with_capacity(WHEELS + 1);
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return forces;
        }
        let rules = self.rules;
        let forward = view.rotation.rotate(-Vec3::Z);
        let right = view.rotation.rotate(Vec3::X);
        let up = view.rotation.rotate(Vec3::Y);
        self.speed_m_s = view.linear_velocity.dot(forward);

        // Steering narrows with speed so a full turn of the wheel at speed
        // does not spin the car.
        let narrowing =
            1.0 / (1.0 + self.speed_m_s.abs() / (rules.steer_narrowing_speed_m_s as f32).max(0.1));
        let most_steer = rules.max_steer_rad as f32;
        let asked_rad = controls.steer.clamp(-1.0, 1.0) * most_steer * narrowing;
        // Which way the car goes, seen from which way it points: right is above 0.
        let slide_rad = if self.speed_m_s > HELPS_FROM_M_S {
            view.linear_velocity.dot(right).atan2(self.speed_m_s)
        } else {
            0.0
        };
        let holds_it = controls.handbrake || controls.steer.abs() > THROWN_FROM_STEER;
        self.straight_s = if holds_it {
            0.0
        } else {
            self.straight_s + dt_seconds
        };
        let goes_on = self.straight_s < SLIDES_ON_S;
        self.thrown = (self.thrown && goes_on && slide_rad.abs() > STRAIGHT_BELOW_RAD)
            || (controls.handbrake
                && controls.steer.abs() > THROWN_FROM_STEER
                && self.speed_m_s > HELPS_FROM_M_S);
        // As the tilt of the axles has them do, and a driver who lets the wheel run.
        let into_slide = (slide_rad.abs() - SLIDES_FROM_RAD)
            .max(0.0)
            .copysign(slide_rad)
            * rules.steers_into_slide as f32;
        // Nobody lets a strong car wander off the way it was going when they steer straight on.
        let is_straight = controls.steer.abs() < STEERS_FROM
            && !self.thrown
            && slide_rad.abs() < STRAIGHT_BELOW_RAD;
        let held_rad = if is_straight && self.speed_m_s > HELPS_FROM_M_S {
            view.angular_velocity.dot(up) * rules.holds_straight_s as f32
        } else {
            0.0
        };
        let target = (asked_rad + into_slide + held_rad).clamp(-most_steer, most_steer);
        let step = rules.steer_rate_rad_s as f32 * dt_seconds;
        self.steer_rad += (target - self.steer_rad).clamp(-step, step);

        // Gearbox and engine.
        let radius = (rules.wheel_radius_m as f32).max(0.05);
        let red_line = rules.red_line_rpm as f32;
        if controls.reverse {
            self.gear = -1;
        } else if self.gear < 0 {
            self.gear = 1;
        }
        let rpm_for = |ratio: f32, speed: f32| {
            (speed / radius * ratio * rules.final_drive as f32 * 60.0 / std::f32::consts::TAU).abs()
        };
        let mut rpm = rpm_for(self.ratio(), self.speed_m_s);
        if self.electric {
            self.gear = self.gear.signum();
        } else if self.gear > 0 {
            if rpm > red_line * SHIFT_UP_SHARE && (self.gear as usize) < GEAR_RATIOS.len() {
                self.gear += 1;
                self.shift_left_s = SHIFT_S;
            } else if rpm < red_line * SHIFT_DOWN_SHARE && self.gear > 1 {
                self.gear -= 1;
            }
            rpm = rpm_for(self.ratio(), self.speed_m_s);
        }
        self.engine_rpm = rpm.max(800.0 + 1_400.0 * controls.throttle.clamp(0.0, 1.0));
        let throttle = controls.throttle.clamp(0.0, 1.0);
        self.shift_left_s = (self.shift_left_s - dt_seconds).max(0.0);
        let pulls = if self.shift_left_s > 0.0 {
            0.0
        } else {
            throttle
        };
        let engine_torque =
            rules.engine_torque_n_m as f32 * self.torque_share(self.engine_rpm) * pulls;
        self.engine_power_w = engine_torque * self.engine_rpm * std::f32::consts::TAU / 60.0;
        let mut wheel_torque =
            engine_torque * self.ratio() * rules.final_drive as f32 * rules.drive_efficiency as f32;
        if self.electric {
            self.engine_rpm = 0.0;
            let at_wheels = self.motor_torque(throttle, self.speed_m_s);
            self.engine_power_w = if throttle > 0.0 {
                at_wheels * self.speed_m_s.abs() / radius
            } else {
                // The motor can take no more from the wheels than it gives.
                let fades = (self.speed_m_s.abs() / MOTOR_FADES_M_S).min(1.0);
                let brakes_w = (controls.brake.clamp(0.0, 1.0) * rules.brake_force_n as f32
                    + rules.mass_kg as f32 * MOTOR_SLOWS_M_S2 * fades)
                    * self.speed_m_s.abs();
                -brakes_w
                    .min(self.motor_torque(1.0, self.speed_m_s) * self.speed_m_s.abs() / radius)
            };
            wheel_torque = at_wheels * f32::from(self.gear) * rules.drive_efficiency as f32;
        }
        // What an engine holds a car back with that nobody gives gas.
        let engine_brakes_n = if throttle > 0.0 || self.shift_left_s > 0.0 {
            0.0
        } else if self.electric {
            let fades = (self.speed_m_s.abs() / MOTOR_FADES_M_S).min(1.0);
            rules.mass_kg as f32 * MOTOR_SLOWS_M_S2 * fades
        } else {
            ENGINE_BRAKES
                * rules.engine_torque_n_m as f32
                * (rpm / red_line).min(1.0)
                * (self.ratio() * rules.final_drive as f32).abs()
                / radius
        };
        // The two wheels of an axle share what the engine sends there.
        let rear_drive = rules.rear_drive.clamp(0.0, 1.0) as f32;
        let axle_share = [1.0 - rear_drive, rear_drive];
        let drive_n = wheel_torque / radius * 0.5;
        // A slide is let go only so far: past that all the help there is keeps the car from
        // spinning round.
        let stability = rules.stability.clamp(0.0, 1.0) as f32;
        let far = ((slide_rad.abs() - SPINS_FROM_RAD) / SPINS_OVER_RAD).clamp(0.0, 1.0);
        let caught = if stability > 0.0 { far } else { 0.0 };
        let helps = if self.thrown { 0.0 } else { stability }.max(caught);
        // The further it slides the less of the wheel is listened to.
        let heard_rad = asked_rad * (1.0 - caught);
        let turns_over = helps * self.turns_over(view, up, heard_rad);
        // Going back, a car swings round by itself: the front follows, and runs wide.
        let caught = if self.speed_m_s < -HELPS_FROM_M_S {
            stability
        } else {
            caught
        };
        let brake = controls.brake.clamp(0.0, 1.0);
        let corner_mass = rules.mass_kg as f32 / WHEELS as f32;

        let mounts = self.mounts();
        let wheels = self.parts.wheels();
        let whole_reach = self.reach_m();
        let pulled_before_n = std::mem::take(&mut self.pulled_n);
        for (i, mount) in mounts.iter().enumerate() {
            let front = i < 2;
            let held = wheels[i];
            let is_gone = held == Held::Off;
            // The free length of the spring stays; what is under it is shorter.
            let radius = if is_gone {
                radius * HUB_REACHES
            } else {
                radius
            };
            let reach = whole_reach - (rules.wheel_radius_m as f32).max(0.05) + radius;
            let Some(contact) = contacts[i].filter(|c| c.distance_m < reach) else {
                self.grounded[i] = false;
                self.sliding[i] = 0.0;
                self.compression_m[i] = 0.0;
                continue;
            };
            self.grounded[i] = true;
            let squeeze = (reach - contact.distance_m).max(0.0);
            let rate = (squeeze - self.compression_m[i]) / dt_seconds;
            self.compression_m[i] = squeeze.min(reach - radius);
            let travel = self.rules.free_length_m().min(
                rules.suspension_travel_m as f32 + {
                    // Rest squeeze counts toward travel already used.
                    rules.mass_kg as f32 * GRAVITY_M_S2
                        / WHEELS as f32
                        / rules.spring_n_per_m as f32
                },
            );
            let mut load =
                rules.spring_n_per_m as f32 * squeeze + rules.damper_n_s_per_m as f32 * rate;
            if squeeze > travel {
                load += rules.spring_n_per_m as f32 * BUMP_STOP_STIFFNESS * (squeeze - travel);
            }
            let load = load.max(0.0);

            let normal = contact.normal.normalize_or(up);
            // The patch of tyre on the road, relative to the balance point.
            let offset = view.rotation.rotate(*mount) - up * contact.distance_m;
            let patch_velocity = view.linear_velocity + view.angular_velocity.cross(offset);

            let outward = if i % 2 == 0 { -1.0 } else { 1.0 };
            let toe_rad = if held == Held::Loose {
                LOOSE_TOE_RAD * outward
            } else {
                0.0
            };
            let points_rad = toe_rad + if front { self.steer_rad } else { 0.0 };
            let heading = if points_rad != 0.0 && !is_gone {
                Quat::from_axis_angle(up, -points_rad).rotate(forward)
            } else {
                forward
            };
            // Along and across the wheel, flat on the road.
            let along = (heading - normal * heading.dot(normal)).normalize_or(forward);
            let across = normal.cross(along).normalize_or(right) * -1.0;
            let v_along = patch_velocity.dot(along);
            let v_across = patch_velocity.dot(across);
            if !is_gone {
                self.wheel_angle_rad[i] = (self.wheel_angle_rad[i] + v_along / radius * dt_seconds)
                    % std::f32::consts::TAU;
            }

            let pulled = controls.handbrake && !front && !is_gone;
            let locked = pulled && (self.thrown || self.speed_m_s.abs() < HELPS_FROM_M_S);
            let axle = axle_share[usize::from(!front)];
            let holds = match held {
                Held::Fast => rules.tyre_grip as f32,
                Held::Loose => rules.tyre_grip as f32 * LOOSE_GRIP,
                Held::Off => HUB_SCRAPES.hypot(HUB_HOLDS),
            };
            let grip = holds * self.footing.grip.clamp(0.0, 1.0) * load;
            // The force that would stop this corner of the car dead in one step.
            let stop_per_m_s = corner_mass / dt_seconds;

            // What gravity asks of this corner along and across the wheel;
            // a held brake and a gripping tyre answer it, so a parked car
            // does not creep down a hill.
            let pull_along = corner_mass * view.gravity.dot(along);
            let pull_across = corner_mass * view.gravity.dot(across);

            let drives = !is_gone && axle > 0.0;
            let mut f_along = match (drives, wheels.get(i ^ 1)) {
                (true, Some(Held::Off)) => {
                    drive_n * axle * (DRIVES_ALONE + (1.0 - DRIVES_ALONE) * stability)
                }
                (true, _) => drive_n * axle,
                (false, _) => 0.0,
            };
            let (bites, scrapes) = match held {
                Held::Fast => (1.0, 0.0),
                Held::Loose => (1.0, LOOSE_DRAGS),
                Held::Off => (0.0, HUB_SCRAPES),
            };
            let mut brakes = rules.brake_force_n as f32 / WHEELS as f32 * brake * bites
                + (rules.rolling_resistance as f32 + self.footing.drags.max(0.0) + scrapes) * load;
            if drives {
                brakes += engine_brakes_n * axle * 0.5;
            }
            if pulled {
                brakes = brakes.max(grip * if locked { 1.0 } else { PULLED_HOLDS });
            }
            // The wheel on the outside in front is braked where the car turns further in
            // than its driver steers.
            if front && !is_gone && self.speed_m_s > 0.0 && turns_over * outward < 0.0 {
                brakes += turns_over.abs() * grip;
            }

            // Across: what would end the slip there, as far as the tyre holds so turned.
            let sliding = rules.sliding_grip.clamp(0.0, 1.0) as f32;
            let slip_rad = v_across.abs().atan2(v_along.abs());
            let side = if is_gone {
                1.0
            } else {
                side_hold(slip_rad, rules.best_slip_rad as f32, sliding)
            };
            let ends_slip = -(v_across * stop_per_m_s * SLIP_RELAXATION + pull_across);
            // Slowly a tyre does not slide, whatever the angle.
            let slowly = (1.0 - v_along.hypot(v_across) / HELPS_FROM_M_S).clamp(0.0, 1.0);
            let holds_n = grip * (side + (1.0 - side) * slowly);
            let mut f_across = ends_slip.clamp(-holds_n, holds_n);

            // The helps leave the engine what the tyre does not need to hold the car.
            let left_n = (grip * grip - f_across * f_across).max(0.0).sqrt();
            let free_n = left_n * HELPED_PULL;
            let too_much = (f_along.abs() - free_n).max(0.0);
            f_along -= (too_much * helps).copysign(f_along);
            // And straight on they even out what the two wheels of an axle give, or the one
            // that spins first lets the other push the car round.
            let other_n = pulled_before_n.get(i ^ 1).copied().flatten();
            let is_even = drives && is_straight && wheels.get(i ^ 1) == Some(&Held::Fast);
            if let (true, Some(other_n)) = (is_even, other_n) {
                let most_n = other_n.abs() + PULLS_MORE * corner_mass * GRAVITY_M_S2;
                f_along -= ((f_along.abs() - most_n).max(0.0) * helps).copysign(f_along);
            }
            let pull_n = f_along;

            // Left to itself on a near-level place a car stands where it stopped. The
            // slope is answered in full there, so whoever pushes the car feels no more
            // than its wheels rolling.
            let stopped = v_along.abs() <= HOLD_SPEED_M_S;
            let stands =
                stopped && controls.throttle == 0.0 && pull_along.abs() <= STANDS_ON_SLOPE * load;
            let slope_n = if stands { pull_along } else { 0.0 };
            f_along -= slope_n;
            // Brakes give whatever stops the wheel, up to their strength,
            // and never push the car backwards.
            let stopping = -(v_along * stop_per_m_s + pull_along - slope_n);
            if brake > 0.0 || pulled || stands || !stopped {
                // And they let go of a wheel before it locks.
                let brakes = brakes - (brakes - left_n).max(0.0) * helps;
                f_along += stopping.clamp(-brakes, brakes);
            }

            if locked {
                // It skids: what it gives is against the way it goes, whichever that is.
                let (stops, turns) = (v_along * stop_per_m_s + pull_along, -ends_slip);
                let hard = stops.hypot(turns).max(1e-3);
                let most = grip * (sliding + (1.0 - sliding) * slowly);
                let given = hard.min(most) / hard;
                (f_along, f_across) = (-stops * given, -turns * given);
            }

            // A tyre gives only so much in total, and less once it has let go.
            let asked = f_along.hypot(f_across);
            let mut let_go = 0.0;
            if asked > grip && asked > 0.0 {
                let_go = ((asked / grip.max(1.0) - 1.0) * 2.0).clamp(0.0, 1.0) * (1.0 - slowly);
                let scale = grip / asked * (1.0 - (1.0 - sliding) * let_go);
                f_along *= scale;
                f_across *= scale;
                self.pulled_n[i] = Some(pull_n * scale);
            } else {
                self.pulled_n[i] = Some(pull_n);
            }
            let turned = slip_rad / (rules.best_slip_rad as f32).max(1e-3);
            let skids = if locked {
                1.0
            } else {
                ((turned - 1.0) * 0.5).clamp(0.0, 1.0)
            };
            self.sliding[i] = skids.max(let_go).min(1.0) * (1.0 - slowly);
            forces.push(CarForce {
                force: normal * load + along * f_along + across * f_across,
                offset_m: offset,
            });
        }

        // What a good driver does with the wheel and the pedals at once to catch a slide is more
        // than keys can: the last of it is a push on either axle, one against the other.
        if caught > 0.0 && self.grounded.contains(&true) {
            let push_n = turns_over * caught * CATCHES * rules.mass_kg as f32 * GRAVITY_M_S2;
            let half = forward * (rules.wheelbase_m * 0.5) as f32;
            for side in [1.0_f32, -1.0] {
                forces.push(CarForce {
                    force: right * (-push_n * side),
                    offset_m: half * side,
                });
            }
        }

        // Air.
        let drags_more = self.parts.handling(Build::Car).drag as f32;
        let speed = view.linear_velocity.length();
        if speed > 0.01 {
            forces.push(CarForce {
                force: view.linear_velocity
                    * (-0.5 * AIR_DENSITY_KG_M3 * rules.drag_area_m2 as f32 * drags_more * speed),
                offset_m: Vec3::ZERO,
            });
        }
        forces.extend(self.side_wind(view, (forward, right, up)));
        forces
    }

    /// What a strong wind from the side does to a car that goes along: it pushes high up and
    /// ahead of the middle, so that a tall one leans and turns away. A breeze the driver holds
    /// against without a thought, and a car that stands is held by its tyres.
    fn side_wind(
        &self,
        view: &CarView,
        (forward, right, up): (Vec3, Vec3, Vec3),
    ) -> Option<CarForce> {
        let rules = &self.rules;
        let across_m_s = self.wind_m_s.dot(right);
        let over_m_s = across_m_s.abs() - BREEZE_M_S;
        if over_m_s <= 0.0 || rules.side_wind <= 0.0 || !self.grounded.contains(&true) {
            return None;
        }
        let moves = (self.speed_m_s.abs() / FELT_FROM_M_S).min(1.0);
        let past = self.wind_m_s - view.linear_velocity;
        let side_m2 = (rules.length_m * rules.height_m) as f32 * SIDE_SHARE;
        let push_n = 0.5
            * AIR_DENSITY_KG_M3
            * past.length()
            * over_m_s
            * side_m2
            * rules.side_wind as f32
            * moves;
        let over_balance_m = (rules.height_m * 0.5 - rules.balance_height_m) as f32;
        Some(CarForce {
            force: right * push_n.copysign(across_m_s),
            offset_m: up * over_balance_m.max(0.0)
                + forward * (rules.length_m as f32 * AHEAD_SHARE),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CarKind;

    const DT: f32 = 1.0 / 60.0;

    /// A stand-in for a physics adapter: one rigid body over ground whose
    /// height is a function of place.
    struct Rig {
        car: Car,
        position: Vec3,
        rotation: Quat,
        velocity: Vec3,
        spin: Vec3,
        inertia: Vec3,
        slope: f32,
    }

    impl Rig {
        fn new(rules: CarRules) -> Self {
            let car = Car::new(rules);
            let m = rules.mass_kg as f32;
            let (w, h, l) = (
                rules.width_m as f32,
                rules.height_m as f32,
                rules.length_m as f32,
            );
            Self {
                position: Vec3::new(0.0, car.rest_height_m() + 0.05, 0.0),
                car,
                rotation: Quat::IDENTITY,
                velocity: Vec3::ZERO,
                spin: Vec3::ZERO,
                inertia: Vec3::new(
                    m * (h * h + l * l) / 12.0,
                    m * (w * w + l * l) / 12.0,
                    m * (w * w + h * h) / 12.0,
                ),
                slope: 0.0,
            }
        }

        /// Ground height: a plane rising toward -Z (ahead) by `slope`.
        fn ground(&self, at: Vec3) -> f32 {
            -at.z * self.slope
        }

        fn step(&mut self, controls: &CarControls) {
            let down = self.rotation.rotate(-Vec3::Y);
            let normal = Vec3::new(0.0, 1.0, self.slope).normalize_or(Vec3::Y);
            let mounts = self.car.mounts();
            let contacts: [Option<WheelContact>; WHEELS] = std::array::from_fn(|i| {
                let from = self.position + self.rotation.rotate(mounts[i]);
                // March down the ray to the plane.
                let above = from.y - self.ground(from);
                let closing = -down.y - down.z * self.slope;
                (closing > 1e-3).then(|| WheelContact {
                    distance_m: above / closing,
                    normal,
                })
            });
            let view = CarView {
                rotation: self.rotation,
                linear_velocity: self.velocity,
                angular_velocity: self.spin,
                gravity: Vec3::new(0.0, -GRAVITY_M_S2, 0.0),
            };
            let forces = self.car.step(DT, controls, &view, &contacts);
            let mass = self.car.rules.mass_kg as f32;
            let mut force = Vec3::new(0.0, -GRAVITY_M_S2 * mass, 0.0);
            let mut torque = Vec3::ZERO;
            for f in forces {
                force += f.force;
                torque += f.offset_m.cross(f.force);
            }
            self.velocity += force / mass * DT;
            let local = self.rotation.inverse().rotate(torque);
            let turn = Vec3::new(
                local.x / self.inertia.x,
                local.y / self.inertia.y,
                local.z / self.inertia.z,
            );
            self.spin += self.rotation.rotate(turn) * DT;
            let angle = self.spin.length() * DT;
            if angle > 1e-9 {
                self.rotation =
                    (Quat::from_axis_angle(self.spin, angle) * self.rotation).normalize();
            }
            self.position += self.velocity * DT;
        }

        fn run(&mut self, seconds: f32, controls: CarControls) {
            for _ in 0..(seconds / DT).round() as usize {
                self.step(&controls);
            }
        }

        fn forward_speed(&self) -> f32 {
            self.velocity.dot(self.rotation.rotate(-Vec3::Z))
        }
    }

    fn full_throttle() -> CarControls {
        CarControls {
            throttle: 1.0,
            ..CarControls::default()
        }
    }

    #[test]
    fn the_car_settles_level_at_its_rest_height_and_stays() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.run(3.0, CarControls::default());
        let rest = rig.car.rest_height_m();
        // The front is heavier, so the car sits a little nose-down.
        assert!(
            (rig.position.y - rest).abs() < 0.03,
            "{} vs {rest}",
            rig.position.y
        );
        assert!(rig.velocity.length() < 0.01, "{:?}", rig.velocity);
        assert!(rig.spin.length() < 0.01);
        assert!(rig.car.grounded.iter().all(|g| *g));
        assert!(rig.rotation.rotate(Vec3::Y).y > 0.999);
        assert!(rig.position.x.abs() < 0.01 && rig.position.z.abs() < 0.01);
    }

    #[test]
    fn a_strong_wind_from_the_side_pushes_a_tall_car_more_and_a_breeze_none() {
        let drift = |kind: CarKind, wind_m_s: f32, at_m_s: f32| {
            let mut rig = Rig::new(kind.rules(&CarRules::realistic()));
            rig.run(1.0, CarControls::default());
            let goes = |rig: &mut Rig, seconds: f32| {
                for _ in 0..(seconds / 0.1) as u32 {
                    let throttle = ((at_m_s - rig.forward_speed()) * 0.5).clamp(0.0, 1.0);
                    let controls = CarControls {
                        throttle,
                        ..CarControls::default()
                    };
                    rig.run(0.1, controls);
                }
            };
            goes(&mut rig, 12.0);
            let (was, heading) = (rig.position, rig.rotation);
            rig.car.wind_m_s = Vec3::X * wind_m_s;
            goes(&mut rig, 4.0);
            assert!(rig.rotation.rotate(Vec3::Y).y > 0.97, "{kind:?} fell over");
            (rig.position - was).dot(heading.rotate(Vec3::X))
        };
        assert_eq!(
            drift(CarKind::Saloon, 5.0, 14.0),
            drift(CarKind::Saloon, 0.0, 14.0)
        );
        let (low, tall) = (
            drift(CarKind::Saloon, 20.0, 14.0),
            drift(CarKind::Van, 20.0, 14.0),
        );
        assert!((0.1..6.0).contains(&low), "the saloon went {low} m aside");
        assert!(
            tall > low * 1.1 && tall < 15.0,
            "a van {tall} m, a saloon {low} m"
        );
        let stands = drift(CarKind::Van, 20.0, 0.0);
        assert!(stands.abs() < 0.2, "it went {stands} m as it stood");
    }

    #[test]
    fn an_electric_car_slows_itself_once_the_power_is_let_go_and_stands() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.car.electric = true;
        rig.run(1.0, CarControls::default());
        rig.run(6.0, full_throttle());
        let was = rig.forward_speed();
        rig.run(1.0, CarControls::default());
        let slows = was - rig.forward_speed();
        assert!((0.9..2.2).contains(&slows), "{slows} m/s in a second");
        assert!(rig.car.engine_power_w < 0.0, "{}", rig.car.engine_power_w);
        rig.run(40.0, CarControls::default());
        assert!(rig.forward_speed().abs() < 1.0, "{}", rig.forward_speed());
    }

    #[test]
    fn an_electric_car_pulls_at_once_in_one_gear_and_gives_back_when_it_brakes() {
        let mut petrol = Rig::new(CarRules::realistic());
        let mut electric = Rig::new(CarRules::realistic());
        electric.car.electric = true;
        for rig in [&mut petrol, &mut electric] {
            rig.run(1.0, CarControls::default());
            rig.run(9.0, full_throttle());
        }
        let (was, now) = (petrol.forward_speed(), electric.forward_speed());
        assert!((0.8..1.6).contains(&(now / was)), "{now} and {was} m/s");
        assert_eq!((electric.car.gear, electric.car.engine_rpm), (1, 0.0));
        assert!(electric.car.engine_power_w > 50_000.0);
        electric.run(
            0.1,
            CarControls {
                brake: 1.0,
                ..CarControls::default()
            },
        );
        assert!(electric.car.engine_power_w < 0.0);
        electric.run(60.0, full_throttle());
        let top_km_h = electric.forward_speed() * 3.6;
        assert!((150.0..230.0).contains(&top_km_h), "{top_km_h} km/h");
        // Backwards too, and no faster for having no gears.
        electric.run(
            20.0,
            CarControls {
                brake: 1.0,
                ..CarControls::default()
            },
        );
        electric.run(
            2.0,
            CarControls {
                reverse: true,
                ..full_throttle()
            },
        );
        assert!(electric.forward_speed() < -1.0);
    }

    #[test]
    fn it_reaches_a_hundred_in_about_ten_seconds_and_tops_out() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.run(1.0, CarControls::default());
        let mut to_hundred = None;
        for step in 0..(60.0 / DT) as usize {
            rig.step(&full_throttle());
            if to_hundred.is_none() && rig.forward_speed() >= 27.78 {
                to_hundred = Some(step as f32 * DT);
            }
        }
        let to_hundred = to_hundred.expect("never reached 100 km/h");
        assert!(
            (7.0..13.0).contains(&to_hundred),
            "0 to 100 km/h in {to_hundred} s"
        );
        let top_km_h = rig.forward_speed() * 3.6;
        assert!(
            (160.0..215.0).contains(&top_km_h),
            "top speed {top_km_h} km/h"
        );
        assert!(rig.car.gear >= 4);
        assert!(
            rig.position.x.abs() < 0.5,
            "drifted sideways {}",
            rig.position.x
        );
    }

    #[test]
    fn braking_from_a_hundred_takes_about_forty_metres_and_then_holds() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.run(1.0, CarControls::default());
        rig.velocity = Vec3::new(0.0, 0.0, -27.78);
        let start = rig.position.z;
        let brake = CarControls {
            brake: 1.0,
            ..CarControls::default()
        };
        rig.run(6.0, brake);
        let distance = start - rig.position.z;
        assert!((33.0..50.0).contains(&distance), "stopped in {distance} m");
        assert!(rig.velocity.length() < 0.02, "{:?}", rig.velocity);
    }

    #[test]
    fn steering_right_turns_right_in_a_steady_circle() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.run(1.0, CarControls::default());
        let controls = CarControls {
            throttle: 0.25,
            steer: 0.5,
            ..CarControls::default()
        };
        rig.run(8.0, controls);
        // Facing north to start; turning right means heading east: +X.
        assert!(rig.position.x > 3.0, "{:?}", rig.position);
        // Turning right is a negative turn about the up axis.
        assert!(rig.spin.y < -0.05, "{:?}", rig.spin);
        // Still upright and on its wheels.
        assert!(rig.rotation.rotate(Vec3::Y).y > 0.97);
        assert!(rig.car.grounded.iter().filter(|g| **g).count() >= 3);
    }

    #[test]
    fn reverse_goes_backwards_and_the_handbrake_holds_on_a_hill() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.run(1.0, CarControls::default());
        let reverse = CarControls {
            throttle: 0.6,
            reverse: true,
            ..CarControls::default()
        };
        rig.run(3.0, reverse);
        assert!(rig.forward_speed() < -2.0, "{}", rig.forward_speed());
        assert_eq!(rig.car.gear, -1);

        let mut parked = Rig::new(CarRules::realistic());
        parked.slope = 0.15;
        parked.position.y += 0.0;
        let handbrake = CarControls {
            handbrake: true,
            ..CarControls::default()
        };
        parked.run(5.0, handbrake);
        assert!(
            parked.position.z.abs() < 0.15,
            "rolled {} m",
            parked.position.z
        );
        // Without it the car rolls back down the hill.
        parked.run(4.0, CarControls::default());
        assert!(parked.position.z > 1.0, "{}", parked.position.z);
    }

    #[test]
    fn a_car_left_to_itself_stands_on_a_near_level_place_and_can_still_be_pushed() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.slope = 0.025;
        rig.run(1.0, CarControls::default());
        let from = rig.position.z;
        rig.run(30.0, CarControls::default());
        let rolled = rig.position.z - from;
        assert!(rolled.abs() < 0.1, "rolled {rolled} m");

        // Two people's push sets it going, up the slope as well.
        let push_m_s2 = 900.0 / rig.car.rules.mass_kg as f32;
        for _ in 0..(3.0 / DT) as usize {
            rig.velocity.z -= push_m_s2 * DT;
            rig.step(&CarControls::default());
        }
        assert!(rig.forward_speed() > 0.3, "{}", rig.forward_speed());
    }

    #[test]
    fn the_arcade_car_is_quicker_and_a_car_in_the_air_makes_only_drag() {
        let time_to = |rules: CarRules| {
            let mut rig = Rig::new(rules);
            rig.run(1.0, CarControls::default());
            let mut steps = 0;
            while rig.forward_speed() < 20.0 && steps < 6_000 {
                rig.step(&full_throttle());
                steps += 1;
            }
            steps
        };
        assert!(time_to(CarRules::arcade()) < time_to(CarRules::realistic()));

        let mut car = Car::new(CarRules::realistic());
        let view = CarView {
            rotation: Quat::IDENTITY,
            linear_velocity: Vec3::new(0.0, 0.0, -30.0),
            angular_velocity: Vec3::ZERO,
            gravity: Vec3::new(0.0, -GRAVITY_M_S2, 0.0),
        };
        let forces = car.step(DT, &full_throttle(), &view, &[None; WHEELS]);
        assert_eq!(forces.len(), 1);
        assert!(forces[0].force.z > 0.0);
        assert!(car.grounded.iter().all(|g| !*g));
        assert!(
            car.step(0.0, &full_throttle(), &view, &[None; WHEELS])
                .is_empty()
        );
    }

    #[test]
    fn a_car_without_a_wheel_limps_and_pulls_to_that_side() {
        use crate::car_part::WHEELS as FIRST;
        let after = |held: &[(usize, Held)], controls: CarControls| {
            let mut rig = Rig::new(CarRules::realistic());
            for (wheel, held) in held {
                rig.car.parts = rig.car.parts.with(FIRST + wheel, *held);
            }
            rig.run(8.0, controls);
            rig
        };
        let whole = after(&[], full_throttle());
        let limps = after(&[(0, Held::Off)], full_throttle());
        assert!(whole.position.x.abs() < 0.2, "{}", whole.position.x);
        assert!(
            (2.0..whole.forward_speed() * 0.7).contains(&limps.forward_speed()),
            "{} against {}",
            limps.forward_speed(),
            whole.forward_speed()
        );
        // Left is towards -X, and the car leans down on its hub there.
        assert!(limps.position.x < -1.0, "{}", limps.position.x);
        let right = limps.rotation.rotate(Vec3::X);
        assert!(right.y > 0.02 && right.y < 0.3, "{right:?}");
        // With neither front wheel nothing drives it.
        let stuck = after(&[(0, Held::Off), (1, Held::Off)], full_throttle());
        assert!(
            stuck.forward_speed().abs() < 0.3,
            "{}",
            stuck.forward_speed()
        );
        assert!(stuck.position.y > 0.1 && stuck.position.y < whole.position.y);
    }

    #[test]
    fn a_loose_wheel_slows_a_car_but_it_still_goes() {
        let mut rig = Rig::new(CarRules::realistic());
        rig.car.parts = Parts::WHOLE.with(crate::car_part::WHEELS + 1, Held::Loose);
        rig.run(8.0, full_throttle());
        let mut whole = Rig::new(CarRules::realistic());
        whole.run(8.0, full_throttle());
        assert!(rig.forward_speed() > 8.0 && rig.forward_speed() < whole.forward_speed() - 0.5);
    }

    #[test]
    fn a_car_is_read_from_a_rule_set() {
        let mut rules = CarRules::realistic();
        let text = "car.mass_kg 900\ncar.engine_torque_n_m 120\n";
        rules
            .apply(&ow_rules::RuleSet::parse(text).unwrap())
            .unwrap();
        assert_eq!(rules.mass_kg, 900.0);
        let car = Car::new(rules);
        let mounts = car.mounts();
        assert!(mounts[0].x < 0.0 && mounts[1].x > 0.0);
        assert!(mounts[0].z < 0.0 && mounts[2].z > 0.0);
        assert!((mounts[2].z - mounts[0].z - rules.wheelbase_m as f32).abs() < 1e-5);
    }

    /// What a kind of car does at its limits.
    #[derive(Debug, Default)]
    struct Tried {
        to_60_s: f32,
        top_km_h: f32,
        stops_m: f32,
        /// The hardest it turned, in metres per second squared.
        holds_m_s2: f32,
        /// How far it was from where it pointed, at most, in a turn at full throttle,
        /// in radians.
        slides_rad: f32,
        /// The lowest its upright got in the hard turn.
        upright: f32,
    }

    impl Rig {
        fn slide_rad(&self) -> f32 {
            let forward = self.forward_speed();
            self.velocity
                .dot(self.rotation.rotate(Vec3::X))
                .atan2(forward)
        }
    }

    fn at_speed(kind: CarKind, speed: f32) -> Rig {
        let mut rig = Rig::new(kind.rules(&CarRules::realistic()));
        rig.car.electric = kind.is_electric();
        rig.run(1.0, CarControls::default());
        while rig.forward_speed() < speed && rig.position.z > -6_000.0 {
            rig.step(&full_throttle());
        }
        rig
    }

    /// Whether it goes as fast as traffic does.
    fn on_roads(kind: &CarKind) -> bool {
        kind.is_driven() && *kind != CarKind::GolfCart
    }

    #[test]
    fn a_golf_cart_is_slow_and_a_trailer_rolls_and_stands_level() {
        let mut rig = Rig::new(CarKind::GolfCart.rules(&CarRules::realistic()));
        rig.car.electric = true;
        rig.run(1.0, CarControls::default());
        rig.run(12.0, full_throttle());
        let top_km_h = rig.forward_speed() * 3.6;
        assert!((20.0..28.0).contains(&top_km_h), "{top_km_h}");
        let from = rig.position;
        let turn = CarControls {
            steer: 1.0,
            ..full_throttle()
        };
        rig.run(4.0, turn);
        assert!(rig.rotation.rotate(Vec3::Y).y > 0.97);
        assert!((rig.position - from).length() < 14.0);
        let mut rig = Rig::new(CarKind::Trailer.rules(&CarRules::realistic()));
        rig.run(1.0, CarControls::default());
        assert!(rig.rotation.rotate(Vec3::Y).y > 0.999);
        rig.run(2.0, full_throttle());
        assert!(rig.velocity.length() < 0.05, "it has no motor");
        rig.velocity = Vec3::new(0.0, 0.0, -10.0);
        rig.run(3.0, CarControls::default());
        assert!(rig.velocity.length() > 5.0, "{:?}", rig.velocity);
    }

    fn try_out(kind: CarKind) -> Tried {
        let mut tried = Tried::default();
        let mut rig = Rig::new(kind.rules(&CarRules::realistic()));
        rig.car.electric = kind.is_electric();
        rig.run(1.0, CarControls::default());
        for step in 0..6_000 {
            rig.step(&full_throttle());
            if tried.to_60_s == 0.0 && rig.forward_speed() > 26.8 {
                tried.to_60_s = step as f32 * DT;
            }
        }
        tried.top_km_h = rig.forward_speed() * 3.6;
        let mut rig = at_speed(kind, 25.0);
        let from = rig.position;
        let brake = CarControls {
            brake: 1.0,
            ..CarControls::default()
        };
        rig.run(10.0, brake);
        tried.stops_m = (rig.position - from).length();
        for throttle in [0.3, 1.0] {
            let mut rig = at_speed(kind, 16.0);
            let turn = CarControls {
                throttle,
                steer: 1.0,
                ..CarControls::default()
            };
            tried.upright = 1.0;
            for step in 0..360 {
                rig.step(&turn);
                tried.upright = tried.upright.min(rig.rotation.rotate(Vec3::Y).y);
                if step > 60 {
                    let turns = rig.spin.y.abs() * rig.velocity.length();
                    tried.holds_m_s2 = tried.holds_m_s2.max(turns);
                    tried.slides_rad = tried.slides_rad.max(rig.slide_rad().abs());
                }
            }
        }
        tried
    }

    #[test]
    fn every_kind_of_car_drives_as_what_it_is() {
        // How long to 60 mph, how fast at most, how far it takes to stop from 25 m/s and how
        // hard it holds in a turn.
        for (kind, to_60_s, top_km_h, stops_m) in [
            (CarKind::Saloon, 7.0..10.0, 180.0..215.0, 33.0..42.0),
            (CarKind::Hatchback, 7.5..11.0, 170.0..205.0, 33.0..42.0),
            (CarKind::Estate, 6.5..10.0, 180.0..220.0, 33.0..43.0),
            (CarKind::Pickup, 6.5..10.0, 180.0..225.0, 36.0..46.0),
            (CarKind::Electric, 5.5..8.0, 180.0..250.0, 32.0..41.0),
            (CarKind::Sports, 3.5..5.5, 240.0..300.0, 27.0..34.0),
            (CarKind::Van, 9.0..15.0, 140.0..180.0, 36.0..47.0),
            (CarKind::BoxTruck, 17.0..32.0, 100.0..140.0, 44.0..60.0),
            (CarKind::TowTruck, 11.0..25.0, 130.0..170.0, 36.0..55.0),
            (CarKind::CarCarrier, 13.0..30.0, 110.0..160.0, 38.0..60.0),
        ] {
            let tried = try_out(kind);
            assert!(to_60_s.contains(&tried.to_60_s), "{kind:?} {tried:?}");
            assert!(top_km_h.contains(&tried.top_km_h), "{kind:?} {tried:?}");
            assert!(stops_m.contains(&tried.stops_m), "{kind:?} {tried:?}");
            // None falls over, and none spins round with the wheel held over at full throttle.
            // Only the sports car slides.
            assert!(tried.upright > 0.97, "{kind:?} {tried:?}");
            let slides = 0.25..0.85;
            assert_eq!(
                slides.contains(&tried.slides_rad),
                kind == CarKind::Sports,
                "{kind:?} {tried:?}"
            );
            assert!(tried.slides_rad < 0.85, "{kind:?} {tried:?}");
        }
        let held = |kind| try_out(kind).holds_m_s2;
        assert!(held(CarKind::Saloon) > held(CarKind::Van));
        assert!(held(CarKind::Van) > held(CarKind::BoxTruck));
    }

    #[test]
    fn the_handbrake_throws_a_car_round_and_the_throttle_holds_the_slide() {
        // How long each slides after the handbrake is let go, in seconds.
        let slides_for_s = |kind| {
            let mut rig = at_speed(kind, 18.0);
            let (mut most_rad, mut slid_s) = (0.0_f32, 0.0);
            for step in 0..420 {
                rig.step(&CarControls {
                    steer: if step < 50 { 1.0 } else { 0.0 },
                    handbrake: (10..45).contains(&step),
                    throttle: if step < 45 { 0.0 } else { 0.6 },
                    ..CarControls::default()
                });
                let slide_rad = rig.slide_rad().abs();
                most_rad = most_rad.max(slide_rad);
                slid_s += if step > 45 && slide_rad > 0.1 {
                    DT
                } else {
                    0.0
                };
            }
            // It came round by about a quarter turn or more, and goes straight on from there.
            assert!((0.4..1.1).contains(&most_rad), "{kind:?} {most_rad}");
            let ahead = rig.rotation.rotate(-Vec3::Z);
            assert!(ahead.z > -0.75, "{kind:?} {ahead:?}");
            assert!(rig.slide_rad().abs() < 0.08, "{kind:?} {}", rig.slide_rad());
            assert!(rig.forward_speed() > 10.0, "{kind:?}");
            slid_s
        };
        let (pulled, pushed) = (slides_for_s(CarKind::Saloon), slides_for_s(CarKind::Sports));
        assert!(pushed > pulled + 0.5, "{pushed} s against {pulled} s");
        for kind in CarKind::ALL.iter().copied().filter(on_roads) {
            let _ = slides_for_s(kind);
        }
    }

    #[test]
    fn the_handbrake_with_the_wheel_straight_stops_a_car_straight() {
        for kind in CarKind::ALL.iter().copied().filter(on_roads) {
            let mut rig = Rig::new(kind.rules(&CarRules::realistic()));
            rig.run(1.0, CarControls::default());
            rig.velocity = Vec3::new(0.0, 0.0, -45.0);
            // A gust, or a stone under a wheel.
            rig.spin = Vec3::new(0.0, 0.1, 0.0);
            rig.run(
                20.0,
                CarControls {
                    handbrake: true,
                    ..CarControls::default()
                },
            );
            let ahead = rig.rotation.rotate(-Vec3::Z);
            assert!(rig.velocity.length() < 0.1, "{kind:?} {:?}", rig.velocity);
            assert!(ahead.z < -0.9, "{kind:?} {ahead:?}");
        }
    }

    #[test]
    fn a_car_goes_straight_back() {
        for kind in CarKind::ALL.iter().copied().filter(|kind| kind.is_driven()) {
            let mut rig = Rig::new(kind.rules(&CarRules::realistic()));
            rig.car.electric = kind.is_electric();
            rig.run(1.0, CarControls::default());
            // A stone under a wheel turns it a little.
            rig.spin = Vec3::new(0.0, 0.05, 0.0);
            let back = CarControls {
                reverse: true,
                ..full_throttle()
            };
            rig.run(4.0, back);
            rig.spin += Vec3::new(0.0, 0.1, 0.0);
            rig.run(16.0, back);
            let fast = if on_roads(&kind) { 5.0 } else { 2.0 };
            assert!(
                rig.forward_speed() < -fast,
                "{kind:?} {}",
                rig.forward_speed()
            );
            assert!(rig.spin.y.abs() < 0.05, "{kind:?} {:?}", rig.spin);
            let ahead = rig.rotation.rotate(-Vec3::Z);
            assert!(ahead.z < -0.9, "{kind:?} {ahead:?}");
        }
    }

    #[test]
    fn a_strong_car_pulls_away_straight_though_something_nudges_it() {
        let off_rad = |holds_straight_s: f64| {
            let mut rules = CarKind::Sports.rules(&CarRules::realistic());
            rules.holds_straight_s = holds_straight_s;
            let mut rig = Rig::new(rules);
            rig.run(1.0, CarControls::default());
            rig.run(1.0, full_throttle());
            rig.spin.y += 0.05;
            rig.run(5.0, full_throttle());
            let ahead = rig.rotation.rotate(-Vec3::Z);
            ahead.x.atan2(-ahead.z).abs()
        };
        let (held, loose) = (
            off_rad(CarRules::realistic().holds_straight_s),
            off_rad(0.0),
        );
        assert!(held < 0.02 && held < loose * 0.6, "{held} and {loose} rad");
    }

    #[test]
    fn without_its_helps_a_strong_car_spins_its_wheels_and_goes_round() {
        let mut rules = CarKind::Sports.rules(&CarRules::realistic());
        rules.stability = 0.0;
        let mut rig = Rig::new(rules);
        rig.run(1.0, CarControls::default());
        rig.run(1.0, full_throttle());
        assert!(rig.car.sliding[2] > 0.1, "{:?}", rig.car.sliding);
        assert_eq!(rig.car.sliding[0], 0.0);
        let turn = CarControls {
            steer: 1.0,
            ..full_throttle()
        };
        rig.run(6.0, full_throttle());
        let mut most_rad = 0.0_f32;
        for _ in 0..240 {
            rig.step(&turn);
            most_rad = most_rad.max(rig.slide_rad().abs());
        }
        assert!(most_rad > 1.2, "{most_rad}");
    }
}
