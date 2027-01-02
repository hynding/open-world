//! A motorcycle.

use crate::{Flight, Footing};
use ow_math::DVec3;
use ow_nature::NatureRules;
use ow_rules::rule_struct;

/// How quickly the bike leans into or out of a turn, per second.
const LEAN_PER_S: f64 = 4.0;
/// Between these speeds what turns a bike goes over from its bars to its lean, in metres per
/// second.
const TURNS_BY_LEAN_M_S: (f64, f64) = (5.0, 9.0);
/// Below this speed the brakes hold the bike still, in metres per second.
const HOLD_SPEED_M_S: f64 = 0.2;
/// How fast a rider with the feet on the ground pushes a bike back that stands, in metres per
/// second.
const WALKS_BACK_M_S: f64 = 0.9;
/// How fast the ground may fall away under the wheels of a dirt bike and its springs still
/// follow it down, in metres per second.
const DIRT_SPRINGS_FOLLOW_M_S: f64 = 0.8;

rule_struct! {
    /// One motorcycle with its rider. The defaults are a middleweight road
    /// bike.
    pub struct BikeRules under "bike" {
        /// Mass with a rider and fuel, in kilograms.
        mass_kg: 275.0,
        /// Overall length in metres.
        length_m: 2.1,
        /// Width at the handlebars in metres.
        width_m: 0.8,
        /// Height at the rider's head in metres.
        height_m: 1.35,
        /// Distance between the wheel centres, in metres.
        wheelbase_m: 1.45,
        /// Engine power at the wheel, in watts.
        power_w: 50_000.0,
        /// The hardest the rear tyre can push, in newtons.
        drive_n: 2_300.0,
        /// The hardest braking, in metres per second squared.
        braking_m_s2: 9.0,
        /// Drag area of bike and rider, in square metres.
        drag_area_m2: 0.6,
        /// Rolling resistance as a share of the weight.
        rolling_drag: 0.018,
        /// The furthest the bars turn, in radians.
        max_steer_rad: 0.55,
        /// The furthest the bike leans, in radians.
        max_lean_rad: 0.8,
        /// How much soft ground holds it back, against what it does to a car.
        sinks: 1.0,
        /// How fast the ground may fall away under the wheels and the springs still follow it
        /// down, in metres per second.
        springs_follow_m_s: 2.5,
        /// How fast it may come down on the ground and its rider stay on, in metres per
        /// second.
        lands_at_m_s: 7.5,
    }
}

impl BikeRules {
    /// How hard its engine drives it at a speed, in newtons.
    fn drive_at(&self, speed_m_s: f64) -> f64 {
        self.drive_n.min(self.power_w / speed_m_s.max(1.0)).max(0.0)
    }

    /// A middleweight road bike, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// More power, more lean.
    pub fn arcade() -> Self {
        Self {
            power_w: 110_000.0,
            drive_n: 4_500.0,
            braking_m_s2: 14.0,
            max_lean_rad: 1.0,
            lands_at_m_s: 14.0,
            ..Self::default()
        }
    }

    /// The same bike where the ground does this for its tyres: they push, brake and hold
    /// it in a turn as far as they grip, and soft ground holds them back.
    #[must_use]
    pub fn over(&self, footing: Footing) -> Self {
        let grip = f64::from(footing.grip).clamp(0.0, 1.0);
        Self {
            drive_n: self.drive_n * grip,
            braking_m_s2: self.braking_m_s2 * grip,
            max_lean_rad: (self.max_lean_rad.clamp(0.0, 1.4).tan() * grip).atan(),
            rolling_drag: self.rolling_drag + f64::from(footing.drags) * self.sinks.max(0.0),
            ..*self
        }
    }

    /// The tightest turn the bike can hold at a speed, as one over its
    /// radius in metres, where gravity pulls at `gravity_m_s2`, in metres per second
    /// squared: the bars limit it when slow, the lean when fast.
    pub fn tightest_turn_per_m(&self, speed_m_s: f64, gravity_m_s2: f64) -> f64 {
        let bars = self.max_steer_rad.clamp(0.0, 1.4).tan() / self.wheelbase_m.max(0.1);
        let lean = gravity_m_s2 * self.max_lean_rad.clamp(0.0, 1.4).tan()
            / (speed_m_s * speed_m_s).max(1e-6);
        bars.min(lean)
    }
}

rule_struct! {
    /// One dirt bike with its rider: light, high on long springs and with knobbly tyres. The
    /// defaults are a trail bike of 250 cubic centimetres.
    pub struct DirtBikeRules under "dirt_bike" {
        /// Mass with a rider and fuel, in kilograms.
        mass_kg: 195.0,
        /// Overall length in metres.
        length_m: 2.0,
        /// Width at the handlebars in metres.
        width_m: 0.82,
        /// Height at the rider's head in metres.
        height_m: 1.6,
        /// Distance between the wheel centres, in metres.
        wheelbase_m: 1.45,
        /// Engine power at the wheel, in watts.
        power_w: 24_000.0,
        /// The hardest the rear tyre can push, in newtons.
        drive_n: 1_950.0,
        /// The hardest braking, in metres per second squared.
        braking_m_s2: 7.0,
        /// Drag area of bike and rider, in square metres.
        drag_area_m2: 0.7,
        /// Rolling resistance as a share of the weight.
        rolling_drag: 0.028,
        /// The furthest the bars turn, in radians.
        max_steer_rad: 0.7,
        /// The furthest the bike leans, in radians.
        max_lean_rad: 0.7,
        /// How much soft ground holds it back, against what it does to a car.
        sinks: 0.3,
        /// How much of the grip that loose ground takes from a road tyre its own tyres keep,
        /// 0 to 1.
        knobs: 0.6,
        /// How fast it may come down on the ground and its rider stay on, in metres per
        /// second.
        lands_at_m_s: 8.5,
    }
}

impl DirtBikeRules {
    /// A trail bike, in real units.
    pub fn realistic() -> Self {
        Self::default()
    }

    /// More power, more lean, and harder landings.
    pub fn arcade() -> Self {
        Self {
            power_w: 60_000.0,
            drive_n: 3_800.0,
            braking_m_s2: 11.0,
            max_lean_rad: 0.95,
            lands_at_m_s: 14.0,
            ..Self::default()
        }
    }

    /// The dirt bike as something `Bike` can move.
    pub fn moving(&self) -> BikeRules {
        BikeRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            wheelbase_m: self.wheelbase_m,
            power_w: self.power_w,
            drive_n: self.drive_n,
            braking_m_s2: self.braking_m_s2,
            drag_area_m2: self.drag_area_m2,
            rolling_drag: self.rolling_drag,
            max_steer_rad: self.max_steer_rad,
            max_lean_rad: self.max_lean_rad,
            sinks: self.sinks,
            springs_follow_m_s: DIRT_SPRINGS_FOLLOW_M_S,
            lands_at_m_s: self.lands_at_m_s,
        }
    }

    /// What ground does for its tyres that does `footing` for road tyres.
    pub fn grips(&self, footing: Footing) -> Footing {
        let lost = (1.0 - footing.grip).max(0.0);
        Footing {
            grip: footing.grip + lost * self.knobs.clamp(0.0, 1.0) as f32,
            ..footing
        }
    }
}

rule_struct! {
    /// One bicycle with its rider. The defaults are a beach cruiser with
    /// gears and an everyday rider.
    pub struct BicycleRules under "bicycle" {
        /// 1 parks a bicycle near where a session starts; 0 leaves it out.
        present: 1.0,
        /// Mass with a rider, in kilograms.
        mass_kg: 88.0,
        /// Overall length in metres.
        length_m: 1.8,
        /// Width at the handlebars in metres.
        width_m: 0.62,
        /// Height at the rider's head in metres.
        height_m: 1.6,
        /// Distance between the wheel centres, in metres.
        wheelbase_m: 1.08,
        /// The power the rider puts out at ease, in watts.
        cruise_w: 180.0,
        /// The power the rider puts out when sprinting, in watts.
        sprint_w: 600.0,
        /// The hardest the rear tyre is pushed from rest, in newtons.
        drive_n: 320.0,
        /// The hardest braking, in metres per second squared.
        braking_m_s2: 5.5,
        /// Drag area of bicycle and rider, in square metres.
        drag_area_m2: 0.55,
        /// Rolling resistance as a share of the weight.
        rolling_drag: 0.007,
        /// The furthest the bars turn, in radians.
        max_steer_rad: 0.6,
        /// The furthest the bicycle leans, in radians.
        max_lean_rad: 0.6,
        /// How much soft ground holds it back, against what it does to a car: it is light.
        sinks: 0.5,
        /// How fast the ground may fall away under the wheels and they still follow it down,
        /// in metres per second: its rider's legs are its springs.
        springs_follow_m_s: 1.6,
        /// How fast it may come down on the ground and its rider stay on, in metres per
        /// second.
        lands_at_m_s: 6.5,
    }
}

impl BicycleRules {
    /// The bicycle as something `Bike` can move, with the rider at ease
    /// or sprinting.
    pub fn moving(&self, sprinting: bool) -> BikeRules {
        BikeRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            wheelbase_m: self.wheelbase_m,
            power_w: if sprinting {
                self.sprint_w.max(self.cruise_w)
            } else {
                self.cruise_w
            },
            drive_n: self.drive_n,
            braking_m_s2: self.braking_m_s2,
            drag_area_m2: self.drag_area_m2,
            rolling_drag: self.rolling_drag,
            max_steer_rad: self.max_steer_rad,
            max_lean_rad: self.max_lean_rad,
            sinks: self.sinks,
            springs_follow_m_s: self.springs_follow_m_s,
            lands_at_m_s: self.lands_at_m_s,
        }
    }
}

rule_struct! {
    /// Electric scooters that wait by bicycle stands and are hired by the
    /// minute, one with its rider. The defaults are a common hire scooter.
    pub struct ScooterRules under "scooter" {
        /// 1 puts scooters out; 0 leaves them out.
        present: 1.0,
        /// The share of the bicycle stands that have scooters, from 0 to 1.
        stands_share: 0.5,
        /// The most that wait at one stand.
        at_a_stand: 3.0,
        /// What it costs to unlock one, in dollars.
        unlock_price: 1.0,
        /// What each minute that is begun costs, in dollars.
        minute_price: 0.4,
        /// Mass with a rider, in kilograms.
        mass_kg: 95.0,
        /// Overall length in metres.
        length_m: 1.15,
        /// Width at the handlebars in metres.
        width_m: 0.46,
        /// Height of the handlebars in metres.
        height_m: 1.15,
        /// Distance between the wheel centres, in metres.
        wheelbase_m: 0.88,
        /// Motor power at the wheel, in watts.
        power_w: 420.0,
        /// The hardest the wheel pushes, in newtons.
        drive_n: 150.0,
        /// The speed at which the motor stops pushing, in metres per second.
        motor_until_m_s: 6.7,
        /// The hardest braking, in metres per second squared.
        braking_m_s2: 4.5,
        /// Drag area of scooter and rider, in square metres.
        drag_area_m2: 0.6,
        /// Rolling resistance as a share of the weight.
        rolling_drag: 0.012,
        /// The furthest the bars turn, in radians.
        max_steer_rad: 0.6,
        /// The furthest the scooter leans, in radians.
        max_lean_rad: 0.45,
        /// How much soft ground holds it back, against what it does to a car.
        sinks: 1.0,
    }
}

impl ScooterRules {
    /// The scooter as something `Bike` can move, at a speed in metres per
    /// second.
    pub fn moving(&self, speed_m_s: f64) -> BikeRules {
        BikeRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            wheelbase_m: self.wheelbase_m,
            power_w: if speed_m_s < self.motor_until_m_s {
                self.power_w
            } else {
                0.0
            },
            drive_n: self.drive_n,
            braking_m_s2: self.braking_m_s2,
            drag_area_m2: self.drag_area_m2,
            rolling_drag: self.rolling_drag,
            max_steer_rad: self.max_steer_rad,
            max_lean_rad: self.max_lean_rad,
            sinks: self.sinks,
            ..BikeRules::default()
        }
    }
}

rule_struct! {
    /// Bicycles on hire that wait by bicycle stands, which are their docks. They ride as
    /// any bicycle does. The defaults are what hire bicycles in Los Angeles cost.
    pub struct DockRules under "dock" {
        /// 1 puts bicycles on hire out; 0 leaves them out.
        present: 1.0,
        /// The share of the bicycle stands without scooters that are docks, from 0 to 1.
        stands_share: 0.8,
        /// The most bicycles that wait at one dock.
        at_a_stand: 4.0,
        /// What each stretch of a ride costs, in dollars, paid as it begins.
        ride_price: 1.75,
        /// How long one stretch of a ride is, in minutes.
        ride_minutes: 30.0,
        /// What it costs to leave one away from a dock, in dollars.
        away_price: 2.0,
        /// How near a dock one has to be left, in metres.
        within_m: 8.0,
    }
}

rule_struct! {
    /// A skateboard with its rider, who pushes with a foot. The defaults are a common
    /// street board.
    pub struct SkateboardRules under "skateboard" {
        /// Mass with a rider, in kilograms.
        mass_kg: 80.0,
        /// Overall length in metres.
        length_m: 0.8,
        /// Width of the deck in metres.
        width_m: 0.21,
        /// Height of the deck in metres.
        height_m: 0.11,
        /// How far apart the wheels act, in metres: how tightly it turns when slow.
        wheelbase_m: 0.75,
        /// The power of the pushes, in watts.
        push_w: 260.0,
        /// The hardest a foot pushes, in newtons.
        push_n: 130.0,
        /// The speed from which pushing helps no more, in metres per second.
        pushes_until_m_s: 5.5,
        /// The hardest braking, with the tail on the ground, in metres per second
        /// squared.
        braking_m_s2: 3.5,
        /// Drag area of board and rider, in square metres.
        drag_area_m2: 0.5,
        /// Rolling resistance as a share of the weight.
        rolling_drag: 0.012,
        /// The furthest it turns to a side, in radians.
        max_steer_rad: 0.4,
        /// The furthest its rider leans, in radians.
        max_lean_rad: 0.4,
        /// How much soft ground holds it back, against what it does to a car: its wheels are
        /// small and hard.
        sinks: 2.0,
    }
}

impl SkateboardRules {
    /// The skateboard as something `Bike` can move, at a speed in metres per second.
    pub fn moving(&self, speed_m_s: f64) -> BikeRules {
        BikeRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            wheelbase_m: self.wheelbase_m,
            power_w: if speed_m_s < self.pushes_until_m_s {
                self.push_w
            } else {
                0.0
            },
            drive_n: self.push_n,
            braking_m_s2: self.braking_m_s2,
            drag_area_m2: self.drag_area_m2,
            rolling_drag: self.rolling_drag,
            max_steer_rad: self.max_steer_rad,
            max_lean_rad: self.max_lean_rad,
            sinks: self.sinks,
            ..BikeRules::default()
        }
    }
}

rule_struct! {
    /// Roller skates with whoever has them on, who strides along. The defaults are common
    /// skates with two pairs of wheels each.
    pub struct SkateRules under "skates" {
        /// Mass with who wears them, in kilograms.
        mass_kg: 80.0,
        /// Overall length in metres.
        length_m: 0.3,
        /// Width of both, side by side, in metres.
        width_m: 0.27,
        /// Height of the soles in metres.
        height_m: 0.08,
        /// How far apart the wheels act, in metres: how tightly it turns when slow.
        wheelbase_m: 0.6,
        /// The power of the strides, in watts.
        push_w: 330.0,
        /// The hardest a stride pushes, in newtons.
        push_n: 110.0,
        /// The speed from which striding helps no more, in metres per second.
        pushes_until_m_s: 6.5,
        /// The hardest braking, with the stops at the toes on the ground, in metres per
        /// second squared.
        braking_m_s2: 3.0,
        /// Drag area of the skater, in square metres.
        drag_area_m2: 0.5,
        /// Rolling resistance as a share of the weight.
        rolling_drag: 0.012,
        /// The furthest it turns to a side, in radians.
        max_steer_rad: 0.6,
        /// The furthest the skater leans, in radians.
        max_lean_rad: 0.4,
        /// How much soft ground holds it back, against what it does to a car: its wheels are
        /// small and hard.
        sinks: 2.0,
    }
}

impl SkateRules {
    /// The skates as something `Bike` can move, at a speed in metres per second.
    pub fn moving(&self, speed_m_s: f64) -> BikeRules {
        BikeRules {
            mass_kg: self.mass_kg,
            length_m: self.length_m,
            width_m: self.width_m,
            height_m: self.height_m,
            wheelbase_m: self.wheelbase_m,
            power_w: if speed_m_s < self.pushes_until_m_s {
                self.push_w
            } else {
                0.0
            },
            drive_n: self.push_n,
            braking_m_s2: self.braking_m_s2,
            drag_area_m2: self.drag_area_m2,
            rolling_drag: self.rolling_drag,
            max_steer_rad: self.max_steer_rad,
            max_lean_rad: self.max_lean_rad,
            sinks: self.sinks,
            ..BikeRules::default()
        }
    }
}

/// What the rider asks for.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct BikeControls {
    /// Throttle, 0 to 1.
    pub throttle: f64,
    /// Brakes, 0 to 1.
    pub brake: f64,
    /// Steer right (positive) or left, -1 to 1.
    pub steer: f64,
    /// How hard the rider pushes it back with their feet once it stands, 0 to 1.
    pub back: f64,
}

/// A motorcycle being ridden.
///
/// The frame is local, in metres: X east, Y up, Z south, so a heading of
/// zero points north along -Z. The bike follows the ground it is given; it
/// has no height of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bike {
    /// The compass direction it points, in radians clockwise from north.
    pub heading_rad: f64,
    /// Speed along the ground, in metres per second. Never negative.
    pub speed_m_s: f64,
    /// How far it leans, in radians; positive is to the right.
    pub lean_rad: f64,
    /// How it is off the ground, or on one of its wheels.
    pub flight: Flight,
}

impl Bike {
    /// A bike standing still, pointing along a heading.
    pub fn new(heading_rad: f64) -> Self {
        Self {
            heading_rad,
            speed_m_s: 0.0,
            lean_rad: 0.0,
            flight: Flight::default(),
        }
    }

    /// How the bike is moving over level ground or through the air, in metres per second.
    pub fn velocity(&self) -> DVec3 {
        let (sin, cos) = self.heading_rad.sin_cos();
        let climb_m_s = if self.flight.is_up {
            self.flight.climb_m_s
        } else {
            0.0
        };
        DVec3::new(sin, 0.0, -cos) * self.speed_m_s + DVec3::Y * climb_m_s
    }

    /// What its engine gives now under these controls, in watts.
    pub fn power_w(&self, controls: &BikeControls, rules: &BikeRules) -> f64 {
        let throttle = controls.throttle.clamp(0.0, 1.0);
        rules.drive_at(self.speed_m_s) * self.speed_m_s * throttle
    }

    /// Advances the bike by `dt_seconds` and returns how far it moved over
    /// the ground, in metres east and south.
    ///
    /// `slope` is how much the ground ahead rises for each metre travelled;
    /// negative is downhill. In a world of less gravity its tyres are pressed less hard
    /// against the ground, so they push, brake and turn it less.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        rules: &BikeRules,
        controls: &BikeControls,
        slope: f64,
        nature: &NatureRules,
    ) -> (f64, f64) {
        if !dt_seconds.is_finite() || dt_seconds <= 0.0 {
            return (0.0, 0.0);
        }
        let unit = |v: f64| {
            if v.is_finite() {
                v.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let throttle = unit(controls.throttle);
        let brake = unit(controls.brake);
        let back = unit(controls.back);
        let steer = if controls.steer.is_finite() {
            controls.steer.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let slope = if slope.is_finite() {
            slope.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let mass = rules.mass_kg.max(1.0);
        let gravity = nature.gravity_m_s2;
        let pressed = nature.pull_share().min(1.0);
        let count = (dt_seconds * 120.0).ceil().clamp(1.0, 240.0);
        let dt = dt_seconds / count;
        let (mut east, mut south) = (0.0, 0.0);
        for _ in 0..count as u32 {
            let speed = self.speed_m_s;
            let drive = rules.drive_at(speed).min(rules.drive_n * pressed) * throttle;
            let air = 0.5 * nature.air_density_kg_m3 * rules.drag_area_m2 * speed * speed;
            // Along a slope, gravity pulls back by its sine.
            let hill = mass * gravity * slope / (1.0 + slope * slope).sqrt();
            let mut acceleration = (drive - air - hill) / mass;
            if speed > HOLD_SPEED_M_S {
                acceleration -= rules.rolling_drag * gravity + rules.braking_m_s2 * pressed * brake;
            } else if brake > 0.0 || acceleration.abs() < rules.rolling_drag * gravity {
                // Held by the brakes, or by the tyres on level ground.
                acceleration = 0.0;
                self.speed_m_s = 0.0;
            }
            self.speed_m_s = (self.speed_m_s + acceleration * dt).max(0.0);

            let asked =
                steer * rules.tightest_turn_per_m(self.speed_m_s, gravity) * self.flight.steers();
            // A bike leans until gravity balances the turn.
            let square = self.speed_m_s * self.speed_m_s;
            let balanced = (square * asked / gravity).atan();
            self.lean_rad += (balanced - self.lean_rad) * (LEAN_PER_S * dt).min(1.0);
            // Slow, it goes where the bars point; fast, it turns only as far as it leans.
            let (from, to) = TURNS_BY_LEAN_M_S;
            let by_lean = ((self.speed_m_s - from) / (to - from)).clamp(0.0, 1.0);
            let leant = gravity * self.lean_rad.tan() / square.max(from * from);
            let turn = asked + (leant - asked) * by_lean;
            self.heading_rad = ow_math::wrap_angle(self.heading_rad + turn * self.speed_m_s * dt);

            let velocity = self.velocity();
            east += velocity.x * dt;
            south += velocity.z * dt;
            if back > 0.0 && self.speed_m_s == 0.0 {
                // Out from before a wall, which no bike rides back from by itself. It goes no
                // speed of its own by that.
                let walked_m = WALKS_BACK_M_S * back * dt;
                let bars = rules.tightest_turn_per_m(0.0, gravity);
                self.heading_rad = ow_math::wrap_angle(self.heading_rad - steer * bars * walked_m);
                let (sin, cos) = self.heading_rad.sin_cos();
                east -= sin * walked_m;
                south += cos * walked_m;
            }
        }
        (east, south)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_nature::EARTH_GRAVITY_M_S2;
    use ow_terrain::Ground;

    const DT: f64 = 1.0 / 60.0;

    fn ride(bike: &mut Bike, seconds: f64, controls: BikeControls, slope: f64) -> (f64, f64) {
        let rules = BikeRules::realistic();
        let mut moved = (0.0, 0.0);
        for _ in 0..(seconds / DT) as u32 {
            let (east, south) = bike.step(DT, &rules, &controls, slope, &NatureRules::default());
            moved = (moved.0 + east, moved.1 + south);
        }
        moved
    }

    const GO: BikeControls = BikeControls {
        throttle: 1.0,
        brake: 0.0,
        steer: 0.0,
        back: 0.0,
    };

    #[test]
    fn a_fast_bike_leans_before_it_turns_and_a_slow_one_turns_at_once() {
        let turned_rad = |speed_m_s| {
            let mut bike = Bike::new(0.0);
            bike.speed_m_s = speed_m_s;
            let right = BikeControls { steer: 1.0, ..GO };
            ride(&mut bike, 0.2, right, 0.0);
            let first = bike.heading_rad;
            ride(&mut bike, 1.0, right, 0.0);
            let before = bike.heading_rad;
            ride(&mut bike, 0.2, right, 0.0);
            first / (bike.heading_rad - before)
        };
        let (slow, fast) = (turned_rad(2.0), turned_rad(15.0));
        assert!(slow > 0.6, "{slow}");
        assert!((0.02..0.5).contains(&fast), "{fast}");
    }

    #[test]
    fn whoever_stands_before_a_wall_pushes_the_bike_back_and_round() {
        let mut bike = Bike::new(0.0);
        bike.speed_m_s = 6.0;
        let back = BikeControls {
            brake: 1.0,
            back: 1.0,
            ..BikeControls::default()
        };
        let (_, south) = ride(&mut bike, 0.5, back, 0.0);
        assert!(south < -1.0, "it brakes first: {south}");
        let (_, south) = ride(&mut bike, 3.0, back, 0.0);
        assert!((1.5..3.0).contains(&south), "{south} m back");
        assert_eq!(bike.speed_m_s, 0.0);
        // With the bars to the right its nose comes round to the left.
        ride(&mut bike, 2.0, BikeControls { steer: 1.0, ..back }, 0.0);
        assert!(bike.heading_rad < -0.3, "{}", bike.heading_rad);
        // Brakes alone hold it.
        let held = BikeControls { back: 0.0, ..back };
        assert_eq!(ride(&mut bike, 2.0, held, 0.0), (0.0, 0.0));
    }

    #[test]
    fn it_reaches_100_km_h_in_a_few_seconds_and_tops_out() {
        let mut bike = Bike::new(0.0);
        let mut seconds = 0.0;
        while bike.speed_m_s < 27.8 && seconds < 30.0 {
            ride(&mut bike, DT, GO, 0.0);
            seconds += DT;
        }
        assert!(
            (3.0..7.0).contains(&seconds),
            "0 to 100 km/h in {seconds} s"
        );
        let (east, south) = ride(&mut bike, 60.0, GO, 0.0);
        assert!(
            (48.0..60.0).contains(&bike.speed_m_s),
            "top speed {}",
            bike.speed_m_s
        );
        assert!(south < -2_000.0 && east.abs() < 1e-6);
    }

    #[test]
    fn a_bicycle_cruises_sprints_climbs_slowly_and_coasts_downhill() {
        let rules = BicycleRules::default();
        let top = |sprinting: bool, slope: f64, throttle: f64| {
            let moving = rules.moving(sprinting);
            let mut bike = Bike::new(0.0);
            bike.speed_m_s = 3.0;
            let controls = BikeControls { throttle, ..GO };
            for _ in 0..(180.0 / DT) as u32 {
                bike.step(DT, &moving, &controls, slope, &NatureRules::default());
            }
            bike.speed_m_s
        };
        let cruise = top(false, 0.0, 1.0);
        let sprint = top(true, 0.0, 1.0);
        let climb = top(false, 0.06, 1.0);
        let coast = top(false, -0.06, 0.0);
        // About 26 km/h at ease and 40 km/h flat out.
        assert!((6.5..8.5).contains(&cruise), "cruise {cruise}");
        assert!((10.5..13.0).contains(&sprint), "sprint {sprint}");
        assert!((2.0..4.5).contains(&climb), "climb {climb}");
        assert!(coast > cruise, "coasting down at {coast}");
    }

    #[test]
    fn a_skateboard_is_pushed_on_the_level_and_runs_downhill() {
        let rules = SkateboardRules::default();
        let after = |slope: f64, seconds: f64| {
            let mut board = Bike::new(0.0);
            for _ in 0..(seconds / DT) as u32 {
                let moving = rules.moving(board.speed_m_s);
                board.step(DT, &moving, &GO, slope, &NatureRules::default());
            }
            board.speed_m_s
        };
        let level = after(0.0, 20.0);
        assert!((4.5..5.8).contains(&level), "{level} m/s");
        let downhill = after(-0.08, 20.0);
        assert!(downhill > level + 3.0, "{downhill} m/s");
        assert!(after(0.08, 20.0) < level - 1.0);
    }

    #[test]
    fn skates_go_faster_than_a_skateboard_and_slower_than_a_bicycle() {
        let after = |moving: &dyn Fn(f64) -> BikeRules| {
            let mut bike = Bike::new(0.0);
            for _ in 0..(20.0 / DT) as u32 {
                let moving = moving(bike.speed_m_s);
                bike.step(DT, &moving, &GO, 0.0, &NatureRules::default());
            }
            bike.speed_m_s
        };
        let board = after(&|speed| SkateboardRules::default().moving(speed));
        let skates = after(&|speed| SkateRules::default().moving(speed));
        let bicycle = after(&|_| BicycleRules::default().moving(true));
        assert!(
            board + 0.5 < skates && skates < bicycle,
            "{board} {skates} {bicycle}"
        );
    }

    #[test]
    fn a_scooter_keeps_to_the_speed_its_motor_stops_at() {
        let rules = ScooterRules::default();
        let after = |seconds: f64, slope: f64| {
            let mut scooter = Bike::new(0.0);
            for _ in 0..(seconds / DT) as u32 {
                let moving = rules.moving(scooter.speed_m_s);
                scooter.step(DT, &moving, &GO, slope, &NatureRules::default());
            }
            scooter.speed_m_s
        };
        assert!((2.0..5.0).contains(&after(3.0, 0.0)), "{}", after(3.0, 0.0));
        assert!(
            (6.5..6.8).contains(&after(30.0, 0.0)),
            "{}",
            after(30.0, 0.0)
        );
        let climbs = after(30.0, 0.05);
        assert!((3.0..6.7).contains(&climbs), "{climbs}");
        assert!(after(60.0, -0.08) > 7.5);
    }

    #[test]
    fn soft_ground_holds_a_bicycle_back_and_stops_a_skateboard() {
        let ground = crate::GroundRules::default();
        let after = |rules: BikeRules, on| {
            let mut bike = Bike::new(0.0);
            let rules = rules.over(ground.footing(on, 0.0, 1.0));
            for _ in 0..(15.0 / DT) as u32 {
                bike.step(DT, &rules, &GO, 0.0, &NatureRules::default());
            }
            bike.speed_m_s
        };
        for (rules, on_sand) in [
            (BikeRules::default(), 20.0..45.0),
            (BicycleRules::default().moving(false), 1.5..4.0),
            (SkateboardRules::default().moving(0.0), 0.0..0.1),
        ] {
            let [road, earth, sand] =
                [Ground::Paved, Ground::Earth, Ground::Sand].map(|on| after(rules, on));
            assert!(earth < road && sand < earth, "{road} {earth} {sand}");
            assert!(earth > road * 0.4, "{road} {earth}");
            assert!(on_sand.contains(&sand), "{sand}");
        }
        let mud = BikeRules::default().over(ground.footing(Ground::Earth, 1.0, 0.7));
        let road = BikeRules::default();
        assert!(
            mud.tightest_turn_per_m(15.0, EARTH_GRAVITY_M_S2)
                < road.tightest_turn_per_m(15.0, EARTH_GRAVITY_M_S2) * 0.5
        );
        assert_eq!(road.over(Footing::default()).drive_n, road.drive_n);
    }

    #[test]
    fn brakes_stop_it_and_hold_it() {
        let mut bike = Bike::new(0.0);
        ride(&mut bike, 6.0, GO, 0.0);
        let fast = bike.speed_m_s;
        let stop = BikeControls {
            throttle: 0.0,
            brake: 1.0,
            steer: 0.0,
            back: 0.0,
        };
        let (_, south) = ride(&mut bike, 6.0, stop, 0.0);
        assert_eq!(bike.speed_m_s, 0.0);
        // Stopping distance is about v squared over twice the braking.
        let expected = fast * fast / (2.0 * 9.0);
        assert!(
            (-south - expected).abs() < expected * 0.25,
            "{south} against {expected}"
        );
        // Held on a hill.
        ride(&mut bike, 3.0, stop, -0.2);
        assert_eq!(bike.speed_m_s, 0.0);
    }

    #[test]
    fn it_leans_into_a_turn_and_turns_tighter_when_slow() {
        let rules = BikeRules::realistic();
        let mut bike = Bike::new(0.0);
        ride(&mut bike, 3.0, GO, 0.0);
        let right = BikeControls {
            throttle: 0.3,
            brake: 0.0,
            steer: 1.0,
            back: 0.0,
        };
        ride(&mut bike, 2.0, right, 0.0);
        assert!(bike.heading_rad > 0.5, "{}", bike.heading_rad);
        assert!((0.5..=0.8).contains(&bike.lean_rad), "{}", bike.lean_rad);
        assert!(
            rules.tightest_turn_per_m(3.0, EARTH_GRAVITY_M_S2)
                > rules.tightest_turn_per_m(30.0, EARTH_GRAVITY_M_S2) * 5.0
        );
        // Never tighter than the lean allows: sideways pull stays under
        // g times the tangent of the lean.
        let pull = 30.0 * 30.0 * rules.tightest_turn_per_m(30.0, EARTH_GRAVITY_M_S2);
        assert!(pull <= EARTH_GRAVITY_M_S2 * rules.max_lean_rad.tan() + 1e-9);
    }

    #[test]
    fn it_rolls_downhill_and_struggles_uphill() {
        let mut down = Bike::new(0.0);
        ride(&mut down, 5.0, BikeControls::default(), -0.1);
        assert!(down.speed_m_s > 2.0, "{}", down.speed_m_s);
        let mut flat = Bike::new(0.0);
        ride(&mut flat, 5.0, GO, 0.0);
        let mut up = Bike::new(0.0);
        ride(&mut up, 5.0, GO, 0.3);
        assert!(up.speed_m_s < flat.speed_m_s * 0.8);
        let mut still = Bike::new(0.0);
        ride(&mut still, 5.0, BikeControls::default(), 0.0);
        assert_eq!(still.speed_m_s, 0.0);
    }

    #[test]
    fn on_the_moon_it_gathers_speed_and_stops_slowly_and_nothing_holds_it_back() {
        let rules = BikeRules::realistic();
        let (gravity_m_s2, air_density_kg_m3) = ow_nature::Globe::Moon.pull_and_air();
        let moon = NatureRules {
            gravity_m_s2,
            air_density_kg_m3,
            ..NatureRules::default()
        };
        let after = |nature: &NatureRules, speed_m_s: f64, controls: BikeControls| {
            let mut bike = Bike::new(0.0);
            bike.speed_m_s = speed_m_s;
            bike.step(1.0, &rules, &controls, 0.0, nature);
            (bike.speed_m_s - speed_m_s).abs()
        };
        let earth = NatureRules::default();
        let stop = BikeControls {
            throttle: 0.0,
            brake: 1.0,
            steer: 0.0,
            back: 0.0,
        };
        assert!(after(&moon, 0.0, GO) < after(&earth, 0.0, GO) * 0.25);
        assert!(after(&moon, 20.0, stop) < after(&earth, 20.0, stop) * 0.2);
        assert!(after(&moon, 50.0, GO) > after(&earth, 50.0, GO) * 2.0);
        let tight = |gravity| rules.tightest_turn_per_m(20.0, gravity);
        assert!(tight(gravity_m_s2) < tight(EARTH_GRAVITY_M_S2) * 0.2);
    }

    /// Rides over a hump at a steady speed. Gives how long it was off the ground, in
    /// seconds, how high over it, in metres, and how hard it landed, in metres per second.
    fn over_a_hump(speed_m_s: f64, high_m: f64) -> (f64, f64, f64) {
        let hump = |x: f64| {
            if (0.0..12.0).contains(&x) {
                high_m * (std::f64::consts::PI * x / 12.0).sin()
            } else {
                0.0
            }
        };
        let (mut flight, mut height, mut x) = (Flight::default(), 0.0, -10.0);
        let (mut up_s, mut over_m, mut met) = (0.0, 0.0_f64, 0.0_f64);
        while x < 60.0 {
            x += speed_m_s * DT;
            let (now, landed) = flight.step(
                DT,
                height,
                hump(x),
                EARTH_GRAVITY_M_S2,
                DIRT_SPRINGS_FOLLOW_M_S,
            );
            height = now;
            assert!(height >= hump(x) - 1e-9);
            if flight.is_up {
                up_s += DT;
                over_m = over_m.max(height - hump(x));
            }
            met = met.max(landed.unwrap_or(0.0));
        }
        assert!(!flight.is_up && height == 0.0);
        (up_s, over_m, met)
    }

    #[test]
    fn a_dirt_bike_flies_off_a_hump_when_it_is_fast() {
        let (slow_s, ..) = over_a_hump(3.0, 1.0);
        assert_eq!(slow_s, 0.0);
        let (up_s, over_m, met) = over_a_hump(15.0, 1.5);
        assert!((0.3..1.6).contains(&up_s), "{up_s}");
        assert!((0.3..3.0).contains(&over_m), "{over_m}");
        assert!((1.0..8.0).contains(&met), "{met}");
        // A kerb is no more than a hop.
        let (mut flight, mut height, mut highest_m) = (Flight::default(), 0.0, 0.0_f64);
        for step in 0..60 {
            let ground = if step > 10 { 0.15 } else { 0.0 };
            height = flight
                .step(
                    DT,
                    height,
                    ground,
                    EARTH_GRAVITY_M_S2,
                    DIRT_SPRINGS_FOLLOW_M_S,
                )
                .0;
            highest_m = highest_m.max(height);
        }
        assert!(highest_m < 0.3 && !flight.is_up, "{highest_m}");
        // Off the edge of a wall it falls as a stone does.
        let (mut flight, mut fell_s) = (Flight::default(), 0.0);
        let mut height = 5.0;
        while height > 0.0 {
            height = flight
                .step(DT, height, 0.0, EARTH_GRAVITY_M_S2, DIRT_SPRINGS_FOLLOW_M_S)
                .0;
            fell_s += DT;
        }
        assert!((0.95..1.05).contains(&fell_s), "{fell_s}");
    }

    #[test]
    fn a_dirt_bike_climbs_and_holds_loose_ground_better_than_a_motorcycle() {
        let ground = crate::GroundRules::default();
        let loose = ground.footing(Ground::Earth, 0.0, 1.0);
        let dirt = DirtBikeRules::realistic();
        assert!(dirt.grips(loose).grip > loose.grip);
        assert_eq!(dirt.grips(Footing::default()), Footing::default());
        let goes = |rules: BikeRules| {
            let mut bike = Bike::new(0.0);
            for _ in 0..300 {
                bike.step(DT, &rules, &GO, 0.45, &NatureRules::default());
            }
            bike.speed_m_s
        };
        let dirt = goes(dirt.moving().over(dirt.grips(loose)));
        assert!(dirt > 8.0, "{dirt}");
        assert!(dirt > goes(BikeRules::realistic().over(loose)));
    }
}
