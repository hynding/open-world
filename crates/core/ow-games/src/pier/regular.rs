//! How somebody of the town plays the games of the pier: well enough to win now and then.

use super::gophers::hole_of;
use super::roller::{ROLLER_CUPS, power_to};
use super::{BEST_POWER, PierGame, PierHands, State};
use ow_math::{DVec3, SeededRng};

/// How far off the middle of what they want to hit they look, in metres.
const LOOKS_OFF_M: f64 = 0.11;
/// How far off the power they want they let go, as a share of all of it.
const LETS_GO_OFF: f64 = 0.17;
/// How long they take before they throw, in seconds.
const TAKES_S: (f64, f64) = (0.7, 2.2);
/// How long it takes them to see a gopher, in seconds.
const SEES_AFTER_S: f64 = 0.38;

/// Somebody of the town at a game.
#[derive(Debug, Clone, PartialEq)]
pub struct PierRegular {
    rng: SeededRng,
    waits_s: f64,
    /// What they aim at with the throw to come: a number that picks it, how far off it they
    /// look, and with how much power.
    pick: u64,
    off: (f64, f64),
    power: f64,
    looks_rad: (f64, f64),
}

impl PierRegular {
    /// Somebody who plays as their number has it.
    pub fn new(seed: u64) -> Self {
        let mut one = Self {
            rng: SeededRng::new(seed ^ 0x7265_6775_6c61_7221),
            waits_s: 0.0,
            pick: 0,
            off: (0.0, 0.0),
            power: 0.0,
            looks_rad: (0.0, 0.0),
        };
        one.thinks();
        one
    }

    /// Makes up their mind about what comes next.
    fn thinks(&mut self) {
        let rng = &mut self.rng;
        self.waits_s = rng.range(TAKES_S.0, TAKES_S.1);
        self.pick = rng.next_u64() >> 8;
        self.off = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        self.power = rng.range(-LETS_GO_OFF, LETS_GO_OFF);
    }

    /// Which way they look, to the right of straight ahead and up, in radians.
    pub fn looks_rad(&self) -> (f64, f64) {
        self.looks_rad
    }

    /// What they do in a tick of `dt` seconds.
    pub fn plays(&mut self, game: &PierGame, dt: f64) -> PierHands {
        self.waits_s -= dt;
        let mut hands = PierHands::default();
        let standing = game.standing();
        match &game.state {
            State::Stall(stall) => {
                let off = DVec3::new(self.off.0, self.off.1, 0.0) * LOOKS_OFF_M;
                self.looks_rad = stall.looks_to(stall.target(self.pick) + off);
                hands.looks_rad = self.looks_rad;
                self.throws(&mut hands, standing.power, standing.waits, BEST_POWER);
            }
            State::Roller(_) => {
                let cup = ROLLER_CUPS[2 + (self.pick % 4) as usize];
                let wants = power_to(cup.at_m.1);
                self.throws(&mut hands, standing.power, standing.waits, wants);
            }
            State::Claw(claw) => {
                let (right, away) = claw.way_to(self.pick);
                let off = (right + self.off.0 * 0.03, away + self.off.1 * 0.03);
                hands.right = (off.0 * 12.0).clamp(-1.0, 1.0);
                hands.ahead = (off.1 * 12.0).clamp(-1.0, 1.0);
                hands.presses = !standing.waits && self.waits_s < 0.0 && off.0.hypot(off.1) < 0.012;
            }
            State::Gophers(gophers) => {
                if let Some(hole) = gophers.seen(SEES_AFTER_S) {
                    hands.right = (hole % 3) as f64 - 1.0;
                    hands.ahead = 1.0 - (hole / 3) as f64;
                    debug_assert_eq!(hole_of(&hands), hole);
                    hands.presses = self.waits_s < 0.0;
                    if hands.presses {
                        self.waits_s = 0.3 + self.rng.range(0.0, 0.3);
                    }
                }
            }
            State::Bricks(bricks) => {
                let (rests, off) = bricks.ball_off();
                // They look now and then, and so are late now and then.
                if self.waits_s < 0.0 {
                    hands.presses = rests;
                    self.waits_s = self.rng.range(0.1, 0.5);
                    self.off.0 = (off * 0.4 + self.rng.range(-0.35, 0.35)).clamp(-1.0, 1.0);
                }
                hands.right = if rests { 0.0 } else { self.off.0 };
            }
            State::Worm(worm) => {
                let (head, apple, went) = worm.head_and_apple();
                let to = |way: (i32, i32)| (head.0 + way.0, head.1 + way.1);
                let far = |cell: (i32, i32)| (cell.0 - apple.0).abs() + (cell.1 - apple.1).abs();
                let best = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .filter(|way| *way != (-went.0, -went.1) && worm.is_free(to(*way)))
                    .min_by_key(|way| far(to(*way)));
                if let Some((right, down)) = best {
                    hands.right = f64::from(right);
                    hands.ahead = -f64::from(down);
                }
            }
        }
        hands
    }

    /// Holds a throw back until it has the power wanted.
    fn throws(&mut self, hands: &mut PierHands, power: Option<f64>, waits: bool, wants: f64) {
        match power {
            None if !waits && self.waits_s < 0.0 => hands.presses = true,
            Some(power) if (power - wants - self.power).abs() < 0.02 => {
                hands.presses = true;
                self.thinks();
            }
            _ => {}
        }
    }
}
