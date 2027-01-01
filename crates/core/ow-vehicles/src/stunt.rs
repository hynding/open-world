//! What a rider does with their weight on two wheels: riding on the back wheel or the front
//! one, and turning over in the air.

use ow_rules::rule_struct;

/// The fastest rise that the wheels hand on to the bike, in metres per second: a kerb is
/// taken up by the springs.
const HANDS_ON_M_S: f64 = 6.0;
/// How quickly how fast the ground rises under the wheels is taken in, per second.
const TAKES_IN_PER_S: f64 = 14.0;
/// How quickly its front follows the ground, and its way in the air, per second.
const NOSE_ON_GROUND_PER_S: f64 = 12.0;
const NOSE_IN_AIR_PER_S: f64 = 1.6;
/// How quickly it stops turning over when its rider lets it be, per second.
const SETTLES_PER_S: f64 = 1.8;
/// Turning over slower than this it goes along its way again, in radians per second.
const TURNS_FROM_RAD_S: f64 = 0.6;
/// A front this far off the ground counts as up, in radians.
const IS_UP_FROM_RAD: f64 = 0.12;
/// How much of its steering a bike has left with one wheel as high as it goes.
const STEERS_ON_ONE: f64 = 0.35;
/// How hard the throttle has to be open for the front to come up, and the brakes to be on for
/// the back to, 0 to 1.
const PULLS_FROM: f64 = 0.3;

rule_struct! {
    /// What riders can do on two wheels. The defaults are a good rider who never goes over
    /// backwards.
    pub struct StuntRules under "stunt" {
        /// 1 lets riders do them; 0 keeps both wheels where they belong.
        enabled: 1.0,
        /// The slowest the front comes up at, in metres per second.
        wheelie_from_m_s: 2.5,
        /// How fast it comes up, and how fast it goes down again, in radians per second.
        lifts_rad_s: 1.5,
        /// See `lifts_rad_s`.
        falls_rad_s: 2.2,
        /// How high the front is held, in radians.
        balance_rad: 0.75,
        /// The slowest the back comes up at under the front brake, in metres per second.
        stoppie_from_m_s: 5.0,
        /// How high the back comes up, in radians.
        stoppie_rad: 0.5,
        /// How hard a rider in the air turns the bike over, in radians per second squared.
        turns_rad_s2: 14.0,
        /// How fast it turns over at most, in radians per second.
        turns_most_rad_s: 7.0,
        /// How far from the slope of the ground its wheels may be when it lands, in radians.
        lands_within_rad: 0.9,
        /// 1 has a rider who keeps pulling go over backwards; 0 holds them at the balance.
        goes_over: 0.0,
    }
}

/// What a rider does with their weight and hands.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Weight {
    /// How far they lean: 1 is right back, -1 right over the bars.
    pub back: f64,
    /// The throttle, 0 to 1, or how hard they pedal.
    pub throttle: f64,
    /// The brakes, 0 to 1.
    pub brake: f64,
}

/// What came of a rider's tricks in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spill {
    /// They went over backwards.
    Over,
    /// They came down on something other than the wheels.
    NotOnItsWheels,
}

/// How something on two wheels is off the ground, and on which of its wheels it goes: over
/// the lip of a slope it goes on as it went up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Flight {
    /// How fast it rises, in metres per second, or falls when below 0.
    pub climb_m_s: f64,
    /// Whether its wheels are off the ground.
    pub is_up: bool,
    /// How far its front is up, in radians. In the air it goes on counting over a full turn.
    pub nose_rad: f64,
    /// How far of that its rider holds the front up on the ground, in radians; below 0 it is
    /// the back that is up.
    pub raised_rad: f64,
    /// How fast it turns over in the air, in radians per second; the front going up is
    /// positive.
    pub spin_rad_s: f64,
    /// How far it has turned over since it left the ground, in radians.
    pub turned_rad: f64,
}

impl Flight {
    /// Whether it goes on its back wheel alone.
    pub fn is_on_back(&self) -> bool {
        !self.is_up && self.raised_rad > IS_UP_FROM_RAD
    }

    /// Whether it goes on its front wheel alone.
    pub fn is_on_front(&self) -> bool {
        !self.is_up && self.raised_rad < -IS_UP_FROM_RAD
    }

    /// The share of its steering that is left, 0 to 1.
    pub fn steers(&self) -> f64 {
        let raised = (self.raised_rad.abs() / std::f64::consts::FRAC_PI_4).min(1.0);
        1.0 - (1.0 - STEERS_ON_ONE) * raised
    }

    /// How much higher its middle is than with both wheels on the ground, in metres, where
    /// they are `wheelbase_m` apart.
    pub fn lifted_m(&self, wheelbase_m: f64) -> f64 {
        if self.is_up {
            0.0
        } else {
            self.raised_rad.sin().abs() * wheelbase_m * 0.5
        }
    }

    /// Moves on by `dt_seconds` from `height_m` over ground that is at `ground_m` where it
    /// gets to, on springs that follow ground which falls away at `follows_m_s` metres per
    /// second. Gives how high it is then, in metres, and how fast it met the ground if it
    /// came down, in metres per second.
    pub fn step(
        &mut self,
        dt_seconds: f64,
        height_m: f64,
        ground_m: f64,
        gravity_m_s2: f64,
        follows_m_s: f64,
    ) -> (f64, Option<f64>) {
        if !(dt_seconds > 0.0 && dt_seconds.is_finite()) {
            return (height_m, None);
        }
        let falls_to =
            height_m + self.climb_m_s * dt_seconds - 0.5 * gravity_m_s2 * dt_seconds * dt_seconds;
        if self.is_up {
            self.climb_m_s -= gravity_m_s2 * dt_seconds;
            if falls_to > ground_m {
                return (falls_to, None);
            }
            // The slope it comes down on takes it in as fast as it falls away.
            let slopes_m_s = (ground_m - height_m) / dt_seconds;
            let met_m_s = slopes_m_s.min(0.0).max(self.climb_m_s) - self.climb_m_s;
            (self.climb_m_s, self.is_up) = (0.0, false);
            return (ground_m, Some(met_m_s));
        }
        if falls_to > ground_m + follows_m_s * dt_seconds {
            self.is_up = true;
            (self.turned_rad, self.spin_rad_s, self.raised_rad) = (0.0, 0.0, 0.0);
            self.climb_m_s -= gravity_m_s2 * dt_seconds;
            return (falls_to, None);
        }
        let rises_m_s = ((ground_m - height_m) / dt_seconds).clamp(-HANDS_ON_M_S, HANDS_ON_M_S);
        self.climb_m_s += (rises_m_s - self.climb_m_s) * (TAKES_IN_PER_S * dt_seconds).min(1.0);
        (ground_m, None)
    }

    /// Turns its front up or down for `dt_seconds` at `speed_m_s`, as its rider has it: on the
    /// ground with the ground, which rises by `slope` for each metre ahead, and as far up as
    /// they hold it; in the air along its way, or over and over. `has_met` is whether it came
    /// down on the ground in this tick.
    pub fn tilt(
        &mut self,
        dt_seconds: f64,
        (slope, speed_m_s, has_met): (f64, f64, bool),
        weight: &Weight,
        rules: &StuntRules,
    ) -> Option<Spill> {
        if !(dt_seconds > 0.0 && dt_seconds.is_finite() && slope.is_finite()) {
            return None;
        }
        let back = if weight.back.is_finite() && rules.enabled >= 0.5 {
            weight.back.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        if self.is_up {
            self.turn_over(dt_seconds, back, speed_m_s, rules);
            return None;
        }
        let along_rad = slope.atan();
        if has_met {
            let off_rad = ow_math::wrap_angle(self.nose_rad - along_rad);
            self.nose_rad = along_rad + off_rad;
            self.spin_rad_s = 0.0;
            if off_rad.abs() > rules.lands_within_rad {
                self.raised_rad = 0.0;
                return Some(Spill::NotOnItsWheels);
            }
            // It comes down on one wheel first, and from there onto both.
            self.raised_rad = off_rad.clamp(-rules.stoppie_rad, rules.balance_rad);
        }
        let goes_over = self.raise(dt_seconds, back, speed_m_s, weight, rules);
        let step = (NOSE_ON_GROUND_PER_S * dt_seconds).clamp(0.0, 1.0);
        self.nose_rad += (along_rad + self.raised_rad - self.nose_rad) * step;
        goes_over.then(|| {
            self.raised_rad = 0.0;
            Spill::Over
        })
    }

    /// One tick in the air.
    fn turn_over(&mut self, dt_seconds: f64, back: f64, speed_m_s: f64, rules: &StuntRules) {
        let most = rules.turns_most_rad_s.max(0.0);
        self.spin_rad_s =
            (self.spin_rad_s + back * rules.turns_rad_s2 * dt_seconds).clamp(-most, most);
        if back == 0.0 {
            self.spin_rad_s *= (1.0 - SETTLES_PER_S * dt_seconds).max(0.0);
        }
        let turned = if back == 0.0 && self.spin_rad_s.abs() < TURNS_FROM_RAD_S {
            let way_rad = self.climb_m_s.atan2(speed_m_s.max(1.0));
            let off_rad = ow_math::wrap_angle(way_rad - self.nose_rad);
            off_rad * (NOSE_IN_AIR_PER_S * dt_seconds).min(1.0)
        } else {
            self.spin_rad_s * dt_seconds
        };
        self.nose_rad += turned;
        self.turned_rad += turned;
    }

    /// One tick of holding a wheel up. Gives whether the rider went over backwards.
    fn raise(
        &mut self,
        dt_seconds: f64,
        back: f64,
        speed_m_s: f64,
        weight: &Weight,
        rules: &StuntRules,
    ) -> bool {
        let pulls = back > 0.0
            && weight.brake < PULLS_FROM
            && speed_m_s >= rules.wheelie_from_m_s
            && (weight.throttle >= PULLS_FROM || self.is_on_back());
        let tips = back < 0.0
            && weight.brake >= PULLS_FROM
            && (speed_m_s >= rules.stoppie_from_m_s
                || (self.is_on_front() && speed_m_s >= rules.stoppie_from_m_s * 0.3));
        let up = rules.lifts_rad_s.max(0.0) * dt_seconds;
        if pulls {
            self.raised_rad += up * back;
            if rules.goes_over >= 0.5 {
                return self.raised_rad > rules.balance_rad * 1.6;
            }
            self.raised_rad = self.raised_rad.min(rules.balance_rad.max(0.0));
        } else if tips {
            self.raised_rad = (self.raised_rad + up * back).max(-rules.stoppie_rad.max(0.0));
        } else {
            let down = rules.falls_rad_s.max(0.1) * dt_seconds;
            self.raised_rad -= self.raised_rad.clamp(-down, down);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const DT: f64 = 1.0 / 60.0;
    const G: f64 = 9.81;

    const BACK: Weight = Weight {
        back: 1.0,
        throttle: 1.0,
        brake: 0.0,
    };

    #[test]
    fn a_bike_that_flies_into_rising_ground_meets_it_as_it_climbs() {
        let mut flight = Flight {
            climb_m_s: 3.0,
            is_up: true,
            ..Flight::default()
        };
        let (height_m, met) = flight.step(DT, 10.0, 11.0, G, 0.8);
        assert_eq!((height_m, met), (11.0, Some(0.0)));
        assert!(!flight.is_up);
    }

    fn hold(flight: &mut Flight, seconds: f64, speed_m_s: f64, weight: Weight) -> Option<Spill> {
        let rules = StuntRules::default();
        (0..(seconds / DT) as u32)
            .find_map(|_| flight.tilt(DT, (0.0, speed_m_s, false), &weight, &rules))
    }

    #[test]
    fn the_front_comes_up_is_held_and_goes_down_again() {
        let mut flight = Flight::default();
        assert_eq!(hold(&mut flight, 2.0, 12.0, BACK), None);
        assert!(flight.is_on_back() && !flight.is_on_front());
        assert!((flight.nose_rad - 0.75).abs() < 0.02, "{flight:?}");
        assert!(flight.steers() < 0.5);
        assert!((0.4..0.6).contains(&flight.lifted_m(1.45)));
        // It goes on while it rolls, without the throttle.
        let rolls = Weight {
            throttle: 0.0,
            ..BACK
        };
        hold(&mut flight, 1.0, 12.0, rolls);
        assert!(flight.is_on_back());
        hold(&mut flight, 1.0, 12.0, Weight::default());
        assert!(!flight.is_on_back() && flight.nose_rad.abs() < 0.01);
    }

    #[test]
    fn it_stays_down_when_slow_or_where_the_rules_say_so() {
        let mut flight = Flight::default();
        hold(&mut flight, 2.0, 1.0, BACK);
        assert!(!flight.is_on_back());
        let off = StuntRules {
            enabled: 0.0,
            ..StuntRules::default()
        };
        for _ in 0..120 {
            flight.tilt(DT, (0.0, 12.0, false), &BACK, &off);
        }
        assert!(!flight.is_on_back());
    }

    #[test]
    fn who_keeps_pulling_goes_over_if_the_rules_let_them() {
        let rules = StuntRules {
            goes_over: 1.0,
            ..StuntRules::default()
        };
        let mut flight = Flight::default();
        let spill = (0..240).find_map(|_| flight.tilt(DT, (0.0, 12.0, false), &BACK, &rules));
        assert_eq!(spill, Some(Spill::Over));
    }

    #[test]
    fn the_back_comes_up_under_the_brake() {
        let mut flight = Flight::default();
        let over = Weight {
            back: -1.0,
            throttle: 0.0,
            brake: 1.0,
        };
        hold(&mut flight, 0.6, 9.0, over);
        assert!(flight.is_on_front() && !flight.is_on_back(), "{flight:?}");
        hold(&mut flight, 0.6, 1.0, over);
        assert!(!flight.is_on_front());
    }

    /// Flies for so long under a weight, and lands on level ground.
    fn fly(seconds: f64, weight: Weight) -> (Flight, Option<Spill>) {
        let rules = StuntRules::default();
        let mut flight = Flight {
            climb_m_s: seconds * G * 0.5,
            is_up: true,
            ..Flight::default()
        };
        let mut height_m = 0.0;
        loop {
            let (now_m, met) = flight.step(DT, height_m, 0.0, G, 2.0);
            height_m = now_m;
            let spill = flight.tilt(DT, (0.0, 15.0, met.is_some()), &weight, &rules);
            if met.is_some() {
                return (flight, spill);
            }
        }
    }

    #[test]
    fn a_jump_with_the_weight_back_turns_right_over() {
        let (flight, spill) = fly(1.13, BACK);
        assert!(
            (flight.turned_rad - TAU).abs() < 0.9,
            "turned {}",
            flight.turned_rad
        );
        assert_eq!(spill, None);
        assert!(flight.nose_rad.abs() < 1.0);
        // Half a turn ends on the rider's head.
        let (_, spill) = fly(0.7, BACK);
        assert_eq!(spill, Some(Spill::NotOnItsWheels));
        let (level, spill) = fly(1.0, Weight::default());
        assert_eq!(spill, None);
        assert!(level.turned_rad.abs() < 0.6);
    }
}
