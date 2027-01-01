//! What there is to play on at a playground: swings, slides and seesaws.
//!
//! A swing is a pendulum whose rider kicks in time with it, a slide a slope with some rub, and a
//! seesaw a beam with a weight at each end that whoever is down kicks off the ground from.

use ow_rules::rule_struct;

rule_struct! {
    /// The playgrounds, and those who play there.
    pub struct PlaygroundRules under "playground" {
        /// 1 has swings, slides and seesaws that move and can be used; 0 has them stand still.
        enabled: 1.0,
        /// The hour people come to play, 0 to 24.
        from_hour: 9.0,
        /// The hour they go home, 0 to 24.
        until_hour: 19.0,
        /// The share of the days, 0 to 1, on which somebody of the town is at one of its swings
        /// or slides.
        used_share: 0.5,
        /// The share of the days, 0 to 1, on which somebody waits by a seesaw for another to
        /// sit down on it.
        waits_share: 0.6,
        /// How hard somebody on a swing kicks, in radians per second for each second.
        push_rad_s2: 0.4,
        /// The share of its swing a swing loses in a second, 0 to 1.
        drag_per_s: 0.06,
        /// The same when its rider drags their feet.
        brake_per_s: 1.4,
        /// The furthest to a side somebody swings by kicking, in radians.
        most_swing_rad: 0.95,
        /// How much a slide rubs: what it takes to pull somebody along the level, as a share of
        /// their weight.
        slide_rubs: 0.2,
        /// How hard somebody kicks off the ground on a seesaw: how fast the plank turns then,
        /// in radians per second.
        kick_rad_s: 0.78,
        /// How fast somebody goes along the bars by their hands, in metres per second.
        bars_m_s: 0.75,
        /// How fast somebody climbs over the dome, in metres per second.
        dome_m_s: 0.7,
        /// The shortest time somebody of the town rests between two turns, in seconds.
        rests_least_s: 5.0,
        /// The longest they do, in seconds.
        rests_most_s: 14.0,
    }
}

/// The pull of the Earth, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;
/// How far under the beam the middle of whoever sits on a swing is, in metres.
pub const SWING_LONG_M: f64 = 1.75;
/// Slower than this a swing is as good as at rest, in radians per second, and nearer to straight
/// down than this it hangs straight, in radians.
const RESTS_RAD_S: f64 = 0.05;
const STRAIGHT_RAD: f64 = 0.01;
/// The share of its swing an empty seat loses in a second.
const EMPTY_LOSES_PER_S: f64 = 0.7;
/// The least speed somebody goes down a slide with, in metres per second: they push off.
const PUSHES_OFF_M_S: f64 = 0.6;
/// How far the plank of a seesaw tilts to each side, in radians.
pub const SEESAW_MOST_RAD: f64 = 0.21;
/// How long each arm of it is, in metres, and how heavy the plank, in kilograms.
const SEESAW_ARM_M: f64 = 1.6;
const PLANK_KG: f64 = 28.0;
/// The share of its speed the plank loses in a second, and what is left of it when an end comes
/// down on the ground.
const SEESAW_LOSES_PER_S: f64 = 0.1;
const BOUNCES: f64 = 0.12;
/// How near its end of the ground a plank is that whoever sits there can kick off, in radians.
const DOWN_WITHIN_RAD: f64 = 0.02;

/// The seat of a swing, with or without somebody on it: how far off straight down it is, and how
/// fast it turns, both positive the way the swing faces.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SeatSwing {
    /// How far it is off straight down, in radians.
    pub angle_rad: f64,
    /// How fast that grows, in radians per second.
    pub turn_rad_s: f64,
}

impl SeatSwing {
    /// One tick of `dt` seconds with somebody on it, who kicks as hard as `push` says from 0 to
    /// 1, or drags their feet for less than 0.
    pub fn step(&mut self, push: f64, rules: &PlaygroundRules, dt: f64) {
        let push = push.clamp(-1.0, 1.0);
        let with = if self.turn_rad_s.abs() < RESTS_RAD_S {
            1.0
        } else {
            self.turn_rad_s.signum()
        };
        let kick = if push > 0.0 && self.highest_rad() < rules.most_swing_rad {
            rules.push_rad_s2.max(0.0) * push * with
        } else {
            0.0
        };
        let drag = rules.drag_per_s.max(0.0) + rules.brake_per_s.max(0.0) * (-push).max(0.0);
        self.turn(kick, drag, dt);
        if push <= 0.0 {
            self.comes_to_rest();
        }
    }

    /// One tick of `dt` seconds with nobody on it.
    pub fn step_empty(&mut self, dt: f64) {
        self.turn(0.0, EMPTY_LOSES_PER_S, dt);
        self.comes_to_rest();
    }

    fn turn(&mut self, kick: f64, drag_per_s: f64, dt: f64) {
        let pull = -GRAVITY_M_S2 / SWING_LONG_M * self.angle_rad.sin();
        self.turn_rad_s += (pull + kick - drag_per_s * self.turn_rad_s) * dt;
        self.angle_rad += self.turn_rad_s * dt;
    }

    fn comes_to_rest(&mut self) {
        if self.angle_rad.abs() < STRAIGHT_RAD && self.turn_rad_s.abs() < RESTS_RAD_S {
            *self = Self::default();
        }
    }

    /// How far to a side it goes from here, in radians.
    pub fn highest_rad(&self) -> f64 {
        let speed_m_s = self.turn_rad_s * SWING_LONG_M;
        let up_m = SWING_LONG_M * (1.0 - self.angle_rad.cos())
            + 0.5 * speed_m_s * speed_m_s / GRAVITY_M_S2;
        (1.0 - up_m / SWING_LONG_M).clamp(-1.0, 1.0).acos()
    }

    /// How fast whoever leaps off it now goes: the way the swing faces and up, in metres per
    /// second.
    pub fn speed_m_s(&self) -> (f64, f64) {
        let speed_m_s = self.turn_rad_s * SWING_LONG_M;
        let (sin, cos) = self.angle_rad.sin_cos();
        (speed_m_s * cos, speed_m_s * sin)
    }
}

/// Somebody on their way down a slide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlideRun {
    /// How far down the chute they have come, in metres.
    pub gone_m: f64,
    /// How fast they go, in metres per second.
    pub speed_m_s: f64,
}

impl Default for SlideRun {
    fn default() -> Self {
        Self {
            gone_m: 0.0,
            speed_m_s: PUSHES_OFF_M_S,
        }
    }
}

impl SlideRun {
    /// One tick of `dt` seconds down a chute that goes down by so many radians. Returns whether
    /// they have come to its end, which is `long_m` metres down.
    pub fn step(&mut self, down_rad: f64, long_m: f64, rules: &PlaygroundRules, dt: f64) -> bool {
        let (sin, cos) = down_rad.sin_cos();
        let pull = GRAVITY_M_S2 * (sin - rules.slide_rubs.max(0.0) * cos);
        // On one that rubs too much they push themselves along.
        self.speed_m_s = (self.speed_m_s + pull * dt).max(PUSHES_OFF_M_S);
        self.gone_m += self.speed_m_s * dt;
        self.gone_m >= long_m
    }
}

/// The plank of a seesaw: how far it is tilted, which is up at its front end where positive, and
/// how fast that grows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeesawPlank {
    /// How far its front end is up, in radians.
    pub tilt_rad: f64,
    /// How fast that grows, in radians per second.
    pub turn_rad_s: f64,
}

impl Default for SeesawPlank {
    /// With its back end on the ground, as it is left.
    fn default() -> Self {
        Self {
            tilt_rad: SEESAW_MOST_RAD,
            turn_rad_s: 0.0,
        }
    }
}

impl SeesawPlank {
    /// One tick of `dt` seconds. What sits at its back and at its front end is given in
    /// kilograms, with whether they kick off when they are down.
    pub fn step(&mut self, ends: [(f64, bool); 2], rules: &PlaygroundRules, dt: f64) {
        let [(back_kg, back_kicks), (front_kg, front_kicks)] = ends;
        let (back_kg, front_kg) = (back_kg.max(0.0), front_kg.max(0.0));
        if back_kg + front_kg == 0.0 && self.turn_rad_s == 0.0 {
            return;
        }
        let kick = rules.kick_rad_s.max(0.0);
        let is_still = self.turn_rad_s.abs() < RESTS_RAD_S;
        if is_still && back_kicks && back_kg > 0.0 && self.is_down(0) {
            self.turn_rad_s = -kick;
        } else if is_still && front_kicks && front_kg > 0.0 && self.is_down(1) {
            self.turn_rad_s = kick;
        }
        let arm = SEESAW_ARM_M;
        let turns = (back_kg + front_kg + PLANK_KG / 3.0) * arm * arm;
        let pull = (back_kg - front_kg) * GRAVITY_M_S2 * arm * self.tilt_rad.cos() / turns;
        self.turn_rad_s += (pull - SEESAW_LOSES_PER_S * self.turn_rad_s) * dt;
        self.tilt_rad += self.turn_rad_s * dt;
        if self.tilt_rad.abs() >= SEESAW_MOST_RAD {
            self.tilt_rad = SEESAW_MOST_RAD.copysign(self.tilt_rad);
            if self.turn_rad_s * self.tilt_rad > 0.0 {
                self.turn_rad_s *= -BOUNCES;
            }
            if self.turn_rad_s.abs() < RESTS_RAD_S * 4.0 {
                self.turn_rad_s = 0.0;
            }
        }
    }

    /// Whether an end is on the ground: 0 for the back one and 1 for the front one.
    pub fn is_down(&self, end: usize) -> bool {
        let down = if end == 0 {
            self.tilt_rad
        } else {
            -self.tilt_rad
        };
        down > SEESAW_MOST_RAD - DOWN_WITHIN_RAD
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const RULES: fn() -> PlaygroundRules = PlaygroundRules::default;

    #[test]
    fn whoever_kicks_swings_high_and_whoever_drags_their_feet_stops() {
        let mut seat = SeatSwing::default();
        let mut highest: f64 = 0.0;
        let mut at_10_s = 0.0;
        for tick in 0..60 * 30 {
            seat.step(1.0, &RULES(), DT);
            highest = highest.max(seat.angle_rad.abs());
            if tick == 600 {
                at_10_s = seat.highest_rad();
            }
        }
        let most = RULES().most_swing_rad;
        assert!((most - 0.1..most + 0.1).contains(&highest), "{highest}");
        assert!((0.2..most).contains(&at_10_s), "{at_10_s}");
        let (_, up_m_s) = SeatSwing {
            angle_rad: 0.5,
            turn_rad_s: 1.5,
        }
        .speed_m_s();
        assert!(up_m_s > 1.0);
        // Left alone it goes on for long, and with their feet down it does not.
        let mut coasts = seat;
        for _ in 0..60 * 8 {
            coasts.step(0.0, &RULES(), DT);
            seat.step(-1.0, &RULES(), DT);
        }
        assert!(coasts.highest_rad() > 0.5, "{coasts:?}");
        assert_eq!(seat, SeatSwing::default());
    }

    #[test]
    fn an_empty_seat_hangs_still_again() {
        let mut seat = SeatSwing {
            angle_rad: 0.8,
            turn_rad_s: 0.0,
        };
        for _ in 0..60 * 25 {
            seat.step_empty(DT);
        }
        assert_eq!(seat, SeatSwing::default());
    }

    #[test]
    fn a_slide_takes_a_second_or_two_whatever_it_rubs() {
        for rubs in [0.0, 0.2, 0.9] {
            let rules = PlaygroundRules {
                slide_rubs: rubs,
                ..RULES()
            };
            let mut run = SlideRun::default();
            let ticks = (0..60 * 8).find(|_| run.step(0.43, 2.86, &rules, DT));
            let seconds = f64::from(ticks.unwrap()) * DT;
            assert!((0.7..5.0).contains(&seconds), "{rubs}: {seconds} s");
            assert!(run.speed_m_s < 6.0);
        }
    }

    #[test]
    fn two_go_up_and_down_and_one_alone_only_hops() {
        let ways = |ends: [(f64, bool); 2]| {
            let mut plank = SeesawPlank::default();
            let (mut turns, mut was, mut least) = (0, true, f64::MAX);
            for _ in 0..60 * 20 {
                plank.step(ends, &RULES(), DT);
                assert!(plank.tilt_rad.abs() <= SEESAW_MOST_RAD);
                least = least.min(plank.tilt_rad);
                if plank.is_down(usize::from(was)) {
                    turns += 1;
                    was = !was;
                }
            }
            (turns, least)
        };
        let (turns, _) = ways([(75.0, true), (75.0, true)]);
        assert!((10..40).contains(&turns), "{turns}");
        assert!(ways([(85.0, true), (72.0, true)]).0 >= 8);
        // Nobody kicks and nobody goes up.
        assert_eq!(ways([(75.0, false), (75.0, false)]).0, 0);
        let (turns, least) = ways([(75.0, true), (0.0, false)]);
        assert_eq!(turns, 0);
        assert!((0.0..SEESAW_MOST_RAD - 0.03).contains(&least), "{least}");
        assert_eq!(ways([(0.0, false), (0.0, false)]), (0, SEESAW_MOST_RAD));
        // Whoever sits down at the end that is up comes down with it.
        let mut plank = SeesawPlank::default();
        for _ in 0..180 {
            plank.step([(0.0, false), (75.0, false)], &RULES(), DT);
        }
        assert!(plank.is_down(1));
    }
}
