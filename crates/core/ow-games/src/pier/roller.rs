//! The lane: a wooden ball is rolled up it, leaps off its end and falls into a cup of the
//! board behind, the better the smaller the cup.

use super::{Meter, PierEvent, PierHands, PierLook, PierPart, PierRules, PierStanding};
use ow_math::{DVec3, SeededRng};

/// How wide the lane is, how high it is at the front, and how long, in metres.
pub const ROLLER_LANE_M: (f64, f64, f64) = (0.78, 0.8, 2.1);
/// Where the lower edge of the board is: how high and how far away, in metres; and how high
/// and how far the upper one is over and behind that.
const BOARD_FROM_M: (f64, f64) = (0.95, 2.3);
const BOARD_RISES_M: (f64, f64) = (0.85, 0.62);
/// How long the board is up its slope, in metres.
const BOARD_LONG_M: f64 = 1.05;
/// How many balls there are.
const BALLS: u32 = 6;
/// How far to a side the ball can be put down, and how fast it is moved there.
const ASIDE_M: f64 = 0.28;
const ASIDE_M_S: f64 = 0.35;
/// The power that just reaches the lower edge of the board, and how far up it all of the
/// power takes the ball, in metres.
const REACHES_FROM: f64 = 0.2;
const REACHES_M: f64 = 1.25;
/// How much the ball strays to a side for each radian the hand is off, and up the board, in
/// metres.
const STRAYS_M: f64 = 3.0;
/// How long the ball is in the air, and how long it is seen in the cup, in seconds.
const LEAPS_S: f64 = 0.4;
const DROPS_S: f64 = 0.5;
const LOOKS_BACK_S: f64 = 1.2;

/// A cup in the board.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RollerCup {
    /// Where its middle is: to the right of that of the board and up its slope, in metres.
    pub at_m: (f64, f64),
    /// How wide its mouth is from the middle, in metres.
    pub radius_m: f64,
    /// What a ball in it scores.
    pub points: u32,
}

/// The cups, the best first. A ball that finds none of them scores 10.
pub const ROLLER_CUPS: [RollerCup; 6] = [
    cup(-0.27, 0.94, 0.06, 100),
    cup(0.27, 0.94, 0.06, 100),
    cup(0.0, 0.88, 0.07, 50),
    cup(0.0, 0.68, 0.075, 40),
    cup(0.0, 0.49, 0.085, 30),
    cup(0.0, 0.28, 0.1, 20),
];
const LEAST_POINTS: u32 = 10;

const fn cup(right: f64, up: f64, radius_m: f64, points: u32) -> RollerCup {
    RollerCup {
        at_m: (right, up),
        radius_m,
        points,
    }
}

/// A place on the board: so far to the right of its middle and up its slope, in metres.
pub fn roller_board_at(right: f64, up: f64) -> DVec3 {
    let share = up / BOARD_LONG_M;
    DVec3::new(
        right,
        BOARD_FROM_M.0 + BOARD_RISES_M.0 * share,
        -BOARD_FROM_M.1 - BOARD_RISES_M.1 * share,
    )
}

/// A ball on its way.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Rolling {
    from_right: f64,
    /// Where on the board it comes down, or `None` when it rolls back.
    to: Option<(f64, f64)>,
    points: u32,
    speed_m_s: f64,
    gone_s: f64,
}

impl Rolling {
    fn rolls_s(&self) -> f64 {
        ROLLER_LANE_M.2 / self.speed_m_s
    }

    fn ends_s(&self) -> f64 {
        self.rolls_s()
            + if self.to.is_some() {
                LEAPS_S + DROPS_S
            } else {
                self.rolls_s()
            }
    }

    fn at(&self) -> Option<DVec3> {
        let lies_m = ROLLER_LANE_M.1 + 0.045;
        let on_lane = |gone: f64| {
            // The end of the lane goes up a little.
            let up = (gone - 0.8).max(0.0) * 0.6;
            DVec3::new(
                self.from_right,
                lies_m + up,
                -0.1 - gone * (ROLLER_LANE_M.2 - 0.1),
            )
        };
        let gone = self.gone_s / self.rolls_s();
        if gone < 1.0 {
            // One that rolls back slows down before the end.
            return Some(on_lane(if self.to.is_some() { gone } else { gone * 0.85 }));
        }
        let Some((right, up)) = self.to else {
            return Some(on_lane((2.0 - gone).max(0.0) * 0.85));
        };
        let leaps = (self.gone_s - self.rolls_s()) / LEAPS_S;
        let (from, to) = (on_lane(1.0), roller_board_at(right, up) + DVec3::Y * 0.05);
        // It has gone through the cup.
        (leaps < 1.15).then(|| {
            let share = leaps.min(1.0);
            let sinks = DVec3::Y * ((leaps - 1.0).max(0.0) * 0.6);
            from + (to - from) * share + DVec3::Y * (share * (1.0 - share) * 0.7) - sinks
        })
    }
}

/// A game on the lane.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Roller {
    left: u32,
    aside_m: f64,
    meter: Meter,
    rolling: Option<Rolling>,
    score: u32,
    rests_s: f64,
}

impl Default for Roller {
    fn default() -> Self {
        Self {
            left: BALLS,
            aside_m: 0.0,
            meter: Meter::default(),
            rolling: None,
            score: 0,
            rests_s: 0.0,
        }
    }
}

/// The power that takes a ball so far up the board, in metres.
pub(super) fn power_to(up_m: f64) -> f64 {
    REACHES_FROM + up_m / REACHES_M * (1.0 - REACHES_FROM)
}

/// What a ball scores that comes down there.
fn points_at(right: f64, up: f64) -> u32 {
    ROLLER_CUPS
        .iter()
        .find(|cup| (cup.at_m.0 - right).hypot(cup.at_m.1 - up) < cup.radius_m)
        .map_or(LEAST_POINTS, |cup| cup.points)
}

impl Roller {
    pub(super) fn step(
        &mut self,
        hands: &PierHands,
        rules: &PierRules,
        rng: &mut SeededRng,
        dt: f64,
        events: &mut Vec<PierEvent>,
    ) -> bool {
        self.aside_m =
            (self.aside_m + hands.right.clamp(-1.0, 1.0) * ASIDE_M_S * dt).clamp(-ASIDE_M, ASIDE_M);
        let presses = hands.presses && self.rolling.is_none() && self.left > 0;
        if let Some(power) = self.meter.step(presses, rules.rises_s, dt) {
            let mut off = || rng.range(-1.0, 1.0) * rules.hand_off_rad * STRAYS_M;
            let right = self.aside_m + off();
            let up = (power - REACHES_FROM) / (1.0 - REACHES_FROM) * REACHES_M + off();
            // What goes over the top comes back down off the net.
            let to = (up > 0.0).then_some((right, up.min(BOARD_LONG_M)));
            self.rolling = Some(Rolling {
                from_right: self.aside_m,
                to,
                points: to.map_or(0, |_| points_at(right, up)),
                speed_m_s: 1.8 + 2.4 * power,
                gone_s: 0.0,
            });
            self.left -= 1;
            events.push(PierEvent::Sent);
        }
        if let Some(rolling) = &mut self.rolling {
            let falls_s = rolling.rolls_s() + LEAPS_S;
            let was_on_its_way = rolling.gone_s < falls_s;
            rolling.gone_s += dt;
            if was_on_its_way && rolling.gone_s >= falls_s && rolling.to.is_some() {
                self.score += rolling.points;
                events.push(PierEvent::Knocked);
                events.push(PierEvent::Scored(rolling.points));
            }
            if rolling.gone_s >= rolling.ends_s() {
                if rolling.to.is_none() {
                    events.push(PierEvent::Missed);
                }
                self.rolling = None;
            }
            return true;
        }
        if self.left > 0 {
            return true;
        }
        self.rests_s += dt;
        self.rests_s < LOOKS_BACK_S
    }

    pub(super) fn standing(&self, rules: &PierRules) -> PierStanding {
        PierStanding {
            power: self.meter.power(rules.rises_s),
            left: self.left,
            score: self.score,
            left_s: None,
            waits: self.rolling.is_some() || self.left == 0,
        }
    }

    pub(super) fn parts(&self) -> Vec<Option<PierPart>> {
        // The next ball lies ready where it would be rolled from.
        let at = match &self.rolling {
            Some(rolling) => rolling.at(),
            None => {
                (self.left > 0).then(|| DVec3::new(self.aside_m, ROLLER_LANE_M.1 + 0.045, -0.1))
            }
        };
        vec![at.map(|at| PierPart::upright(PierLook::WoodBall, at))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_with_the_right_power_finds_each_cup() {
        let rules = PierRules {
            hand_off_rad: 0.0,
            ..PierRules::default()
        };
        for cup in ROLLER_CUPS {
            let mut roller = Roller {
                aside_m: cup.at_m.0,
                meter: Meter(Some(power_to(cup.at_m.1) * rules.rises_s)),
                ..Roller::default()
            };
            let mut hands = PierHands {
                presses: true,
                ..PierHands::default()
            };
            let mut events = Vec::new();
            for _ in 0..300 {
                roller.step(
                    &hands,
                    &rules,
                    &mut SeededRng::new(1),
                    1.0 / 60.0,
                    &mut events,
                );
                hands.presses = false;
            }
            assert_eq!(roller.score, cup.points, "{cup:?}");
            assert!(roller.rolling.is_none());
        }
    }

    #[test]
    fn a_ball_rolled_too_softly_comes_back() {
        let mut roller = Roller {
            meter: Meter(Some(0.1)),
            ..Roller::default()
        };
        let mut hands = PierHands {
            presses: true,
            ..PierHands::default()
        };
        let (rules, mut events) = (PierRules::default(), Vec::new());
        for _ in 0..300 {
            roller.step(
                &hands,
                &rules,
                &mut SeededRng::new(1),
                1.0 / 60.0,
                &mut events,
            );
            hands.presses = false;
        }
        assert_eq!(events, [PierEvent::Sent, PierEvent::Missed]);
        assert_eq!((roller.score, roller.left), (0, BALLS - 1));
    }
}
