//! A four-wheeled car.

use crate::parts::Build;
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
/// How much grip is left sideways when the handbrake locks a wheel.
const LOCKED_SIDE_GRIP: f32 = 0.45;
/// How far down a hub reaches where its wheel is gone, as a share of the wheel's radius.
const HUB_REACHES: f32 = 0.45;
/// What a bare hub scrapes over the road with, and what it holds sideways, both as a share
/// of the weight on it.
const HUB_SCRAPES: f32 = 0.42;
const HUB_HOLDS: f32 = 0.3;
/// The share of its usual push that a driven wheel still gives while the one on the other
/// side is gone: most of it goes where there is nothing to turn.
const DRIVES_ALONE: f32 = 0.55;
/// What a wheel that hangs loose keeps of its grip, what it drags, as a share of the weight
/// on it, and how far it points outwards, in radians.
const LOOSE_GRIP: f32 = 0.6;
const LOOSE_DRAGS: f32 = 0.05;
const LOOSE_TOE_RAD: f32 = 0.09;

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
        /// Rolling resistance as a share of the weight on a wheel.
        rolling_resistance: 0.013,
        /// Tyre grip: the sideways or braking force a tyre can give as a
        /// share of the weight on it. About 1 on dry tarmac.
        tyre_grip: 1.0,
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
    /// What the ground under the car does for it.
    pub footing: Footing,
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
            footing: Footing::default(),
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
        let target = controls.steer.clamp(-1.0, 1.0) * rules.max_steer_rad as f32 * narrowing;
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
            } else if rpm < red_line * SHIFT_DOWN_SHARE && self.gear > 1 {
                self.gear -= 1;
            }
            rpm = rpm_for(self.ratio(), self.speed_m_s);
        }
        self.engine_rpm = rpm.max(800.0 + 1_400.0 * controls.throttle.clamp(0.0, 1.0));
        let throttle = controls.throttle.clamp(0.0, 1.0);
        let engine_torque =
            rules.engine_torque_n_m as f32 * self.torque_share(self.engine_rpm) * throttle;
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
                let brakes_w = controls.brake.clamp(0.0, 1.0)
                    * rules.brake_force_n as f32
                    * self.speed_m_s.abs();
                -brakes_w
                    .min(self.motor_torque(1.0, self.speed_m_s) * self.speed_m_s.abs() / radius)
            };
            wheel_torque = at_wheels * f32::from(self.gear) * rules.drive_efficiency as f32;
        }
        // Front-wheel drive: the push is shared by the two front wheels.
        let drive_per_wheel_n = wheel_torque / radius * 0.5;
        let brake = controls.brake.clamp(0.0, 1.0);
        let corner_mass = rules.mass_kg as f32 / WHEELS as f32;

        let mounts = self.mounts();
        let wheels = self.parts.wheels();
        let whole_reach = self.reach_m();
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

            let locked = controls.handbrake && !front && !is_gone;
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

            let mut f_along = match (front && !is_gone, wheels.get(i ^ 1)) {
                (true, Some(Held::Off)) => drive_per_wheel_n * DRIVES_ALONE,
                (true, _) => drive_per_wheel_n,
                (false, _) => 0.0,
            };
            let (bites, scrapes) = match held {
                Held::Fast => (1.0, 0.0),
                Held::Loose => (1.0, LOOSE_DRAGS),
                Held::Off => (0.0, HUB_SCRAPES),
            };
            let mut brakes = rules.brake_force_n as f32 / WHEELS as f32 * brake * bites
                + (rules.rolling_resistance as f32 + self.footing.drags.max(0.0) + scrapes) * load;
            if locked {
                brakes = brakes.max(grip);
            }
            // Brakes give whatever stops the wheel, up to their strength,
            // and never push the car backwards.
            let stopping = -(v_along * stop_per_m_s + pull_along);
            let holding = brake > 0.0 || locked || v_along.abs() > HOLD_SPEED_M_S;
            if holding {
                f_along += stopping.clamp(-brakes, brakes);
            }
            let side_grip = if locked { LOCKED_SIDE_GRIP } else { 1.0 };
            let mut f_across =
                -(v_across * stop_per_m_s * SLIP_RELAXATION + pull_across) * side_grip;

            // A tyre gives only so much in total.
            let asked = (f_along * f_along + f_across * f_across).sqrt();
            if asked > grip && asked > 0.0 {
                let scale = grip / asked;
                f_along *= scale;
                f_across *= scale;
            }
            forces.push(CarForce {
                force: normal * load + along * f_along + across * f_across,
                offset_m: offset,
            });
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
        forces
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
