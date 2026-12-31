//! The claw: it is steered over toys in a glass case, sinks, closes, and brings what it holds
//! to the chute, if it holds it so long.

use super::{PierEvent, PierHands, PierLook, PierPart, PierRules, PierStanding};
use ow_math::{DVec3, SeededRng};

/// How high the toys lie in the case, in metres.
pub const CLAW_FLOOR_M: f64 = 0.86;
/// How far the claw reaches: to each side of the middle, and from the front how near and how
/// far, in metres.
pub const CLAW_REACH_M: (f64, f64, f64) = (0.3, 0.16, 0.72);
/// How many toys there are in a full case, and with how few it is filled again.
const TOYS: usize = 9;
const FILLED_BELOW: usize = 4;
/// How many kinds of toy there are.
const KINDS: usize = 5;
/// How far apart toys lie at least, in metres.
const TOYS_APART_M: f64 = 0.17;
/// No toy lies this near the chute, in metres.
const CLEAR_OF_CHUTE_M: f64 = 0.19;
/// How high the claw goes along, and how high its tips are when it takes hold, in metres.
const HANGS_M: f64 = 1.5;
const TAKES_M: f64 = 0.94;
/// How long somebody may steer it, in seconds.
const STEERED_FOR_S: f64 = 20.0;
/// How fast it goes along, and up and down, in metres per second.
const GOES_M_S: f64 = 0.24;
const SINKS_M_S: f64 = 0.42;
/// How long it takes to close or to open, in seconds.
const CLOSES_S: f64 = 0.5;
/// How far off the middle of a toy the claw still touches it, in metres.
const TOUCHES_M: f64 = 0.1;
const LOOKS_BACK_S: f64 = 1.2;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Phase {
    Steered { left_s: f64 },
    Sinks,
    Closes { left_s: f64 },
    Rises,
    Carries,
    Opens { left_s: f64 },
    Done { left_s: f64 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Toy {
    kind: u8,
    /// Its feet, to the right and away, in metres.
    at: (f64, f64),
    /// How high it is over where it lies, and how fast it falls.
    up_m: f64,
    falls_m_s: f64,
}

/// A game at the claw, with what is in the case.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Claw {
    toys: Vec<Option<Toy>>,
    /// Where the claw hangs, to the right, up and away, in metres.
    at: (f64, f64, f64),
    phase: Phase,
    holds: Option<usize>,
    /// How far on the way to the chute it loses hold, as a share, if it does.
    slips_at: Option<f64>,
    /// How far from the chute it was when it set out for it, in metres.
    from_m: f64,
    won: Option<u8>,
    ran: bool,
}

/// Where the chute is, to the right and away.
const CHUTE: (f64, f64) = (-CLAW_REACH_M.0, CLAW_REACH_M.1);

impl Claw {
    pub(super) fn new(rng: &mut SeededRng) -> Self {
        let mut claw = Self {
            toys: vec![None; TOYS],
            at: (CHUTE.0, HANGS_M, CHUTE.1),
            phase: Phase::Steered {
                left_s: STEERED_FOR_S,
            },
            holds: None,
            slips_at: None,
            from_m: 1.0,
            won: None,
            ran: false,
        };
        claw.fill(rng);
        claw
    }

    pub(super) fn again(&mut self, rng: &mut SeededRng) {
        let toys = std::mem::take(&mut self.toys);
        *self = Self {
            toys,
            ..Self::new(rng)
        };
        if self.toys.iter().flatten().count() < FILLED_BELOW {
            self.fill(rng);
        }
    }

    /// Puts a toy in every empty place, where there is room for one.
    fn fill(&mut self, rng: &mut SeededRng) {
        const TRIES: usize = 60;
        let (aside_m, near_m, far_m) = CLAW_REACH_M;
        for index in 0..self.toys.len() {
            if self.toys[index].is_some() {
                continue;
            }
            let place = (0..TRIES).find_map(|_| {
                let at = (rng.range(-aside_m, aside_m), rng.range(near_m, far_m));
                let away_m = |to: (f64, f64)| (at.0 - to.0).hypot(at.1 - to.1);
                let is_free = away_m(CHUTE) > CLEAR_OF_CHUTE_M
                    && self
                        .toys
                        .iter()
                        .flatten()
                        .all(|toy| away_m(toy.at) > TOYS_APART_M);
                is_free.then_some(at)
            });
            self.toys[index] = place.map(|at| Toy {
                kind: rng.index(KINDS) as u8,
                at,
                up_m: 0.0,
                falls_m_s: 0.0,
            });
        }
    }

    pub(super) fn step(
        &mut self,
        hands: &PierHands,
        rules: &PierRules,
        rng: &mut SeededRng,
        dt: f64,
        events: &mut Vec<PierEvent>,
    ) -> bool {
        self.toys_fall(dt, events);
        let (aside_m, near_m, far_m) = CLAW_REACH_M;
        match &mut self.phase {
            Phase::Steered { left_s } => {
                let (right, ahead) = (hands.right.clamp(-1.0, 1.0), hands.ahead.clamp(-1.0, 1.0));
                self.at.0 = (self.at.0 + right * GOES_M_S * dt).clamp(-aside_m, aside_m);
                self.at.2 = (self.at.2 + ahead * GOES_M_S * dt).clamp(near_m, far_m);
                let runs = right.abs().max(ahead.abs()) > 0.1;
                if runs && !self.ran {
                    events.push(PierEvent::Motor);
                }
                self.ran = runs;
                *left_s -= dt;
                if hands.presses || *left_s <= 0.0 {
                    self.phase = Phase::Sinks;
                    events.push(PierEvent::Motor);
                }
            }
            Phase::Sinks => {
                self.at.1 -= SINKS_M_S * dt;
                if self.at.1 <= TAKES_M {
                    self.at.1 = TAKES_M;
                    self.phase = Phase::Closes { left_s: CLOSES_S };
                }
            }
            Phase::Closes { left_s } => {
                *left_s -= dt;
                if *left_s <= 0.0 {
                    self.phase = Phase::Rises;
                    self.takes(rules, rng);
                    events.push(PierEvent::Motor);
                }
            }
            Phase::Rises => {
                self.at.1 = (self.at.1 + SINKS_M_S * dt).min(HANGS_M);
                if self.at.1 >= HANGS_M {
                    self.from_m = self.to_chute_m().max(0.01);
                    self.phase = Phase::Carries;
                }
            }
            Phase::Carries => {
                let left_m = self.to_chute_m();
                let share = (GOES_M_S * dt / left_m.max(1e-6)).min(1.0);
                self.at.0 += (CHUTE.0 - self.at.0) * share;
                self.at.2 += (CHUTE.1 - self.at.2) * share;
                let gone = 1.0 - self.to_chute_m() / self.from_m;
                if self.slips_at.is_some_and(|slips_at| gone >= slips_at) {
                    self.holds = None;
                }
                if self.to_chute_m() < 1e-3 {
                    self.phase = Phase::Opens { left_s: CLOSES_S };
                }
            }
            Phase::Opens { left_s } => {
                *left_s -= dt;
                if *left_s <= 0.0 {
                    let held = self.holds.take();
                    if let Some(toy) = held.and_then(|index| self.toys[index].take()) {
                        self.won = Some(toy.kind);
                        events.push(PierEvent::Scored(1));
                    } else {
                        events.push(PierEvent::Missed);
                    }
                    self.phase = Phase::Done {
                        left_s: LOOKS_BACK_S,
                    };
                }
            }
            Phase::Done { left_s } => {
                *left_s -= dt;
                return *left_s > 0.0;
            }
        }
        // What it holds goes with it.
        if let Some(toy) = self.holds.and_then(|index| self.toys[index].as_mut()) {
            toy.at = (self.at.0, self.at.2);
            toy.up_m = self.at.1 - TAKES_M;
            toy.falls_m_s = 0.0;
        }
        true
    }

    fn to_chute_m(&self) -> f64 {
        (self.at.0 - CHUTE.0).hypot(self.at.2 - CHUTE.1)
    }

    /// Closes round the nearest toy, the more surely the nearer to its middle.
    fn takes(&mut self, rules: &PierRules, rng: &mut SeededRng) {
        let away_m = |toy: &Toy| (toy.at.0 - self.at.0).hypot(toy.at.1 - self.at.2);
        let nearest = (self.toys.iter().enumerate())
            .filter_map(|(index, toy)| toy.as_ref().map(|toy| (away_m(toy), index)))
            .filter(|(off_m, _)| *off_m < TOUCHES_M)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((off_m, index)) = nearest else {
            return;
        };
        self.holds = Some(index);
        let surely = rules.claw_grips * (1.0 - (off_m / TOUCHES_M).powi(2));
        self.slips_at = (!rng.chance(surely)).then(|| rng.range(0.05, 0.9));
    }

    fn toys_fall(&mut self, dt: f64, events: &mut Vec<PierEvent>) {
        for (index, toy) in self.toys.iter_mut().enumerate() {
            let Some(toy) = toy else { continue };
            if self.holds == Some(index) || toy.up_m <= 0.0 {
                continue;
            }
            toy.falls_m_s += super::GRAVITY_M_S2 * dt;
            toy.up_m -= toy.falls_m_s * dt;
            if toy.up_m <= 0.0 {
                (toy.up_m, toy.falls_m_s) = (0.0, 0.0);
                events.push(PierEvent::Knocked);
            }
        }
    }

    pub(super) fn standing(&self) -> PierStanding {
        PierStanding {
            power: None,
            left: u32::from(matches!(self.phase, Phase::Steered { .. })),
            score: u32::from(self.won.is_some()),
            left_s: match self.phase {
                Phase::Steered { left_s } => Some(left_s.max(0.0)),
                _ => None,
            },
            waits: !matches!(self.phase, Phase::Steered { .. }),
        }
    }

    pub(super) fn won(&self) -> Option<u8> {
        self.won
    }

    /// Which way the claw has to go to a toy, to the right and away, in metres.
    pub(super) fn way_to(&self, pick: u64) -> (f64, f64) {
        let toys: Vec<&Toy> = self.toys.iter().flatten().collect();
        let toy = toys.get(pick as usize % toys.len().max(1));
        toy.map_or((0.0, 0.0), |toy| {
            (toy.at.0 - self.at.0, toy.at.1 - self.at.2)
        })
    }

    pub(super) fn parts(&self) -> Vec<Option<PierPart>> {
        let toys = self.toys.iter().map(|toy| {
            toy.map(|toy| {
                let at = DVec3::new(toy.at.0, CLAW_FLOOR_M + toy.up_m, -toy.at.1);
                PierPart::upright(PierLook::Toy(toy.kind), at)
            })
        });
        let (right, up, away) = self.at;
        let claw = PierPart::upright(PierLook::Claw, DVec3::new(right, up, -away));
        toys.chain([Some(claw)]).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steers the claw to a toy and lets it down, `off_m` to the side of it.
    fn goes(grips: f64, off_m: f64) -> (Claw, usize) {
        let rules = PierRules {
            claw_grips: grips,
            ..PierRules::default()
        };
        let mut rng = SeededRng::new(5);
        let mut claw = Claw::new(&mut rng);
        let toys = claw.toys.iter().flatten().count();
        let mut events = Vec::new();
        for tick in 0..4_000 {
            let (right, ahead) = claw.way_to(2);
            let right = right + off_m;
            let steers = matches!(claw.phase, Phase::Steered { .. });
            let hands = PierHands {
                right: (right * 20.0).clamp(-1.0, 1.0),
                ahead: (ahead * 20.0).clamp(-1.0, 1.0),
                presses: steers && tick > 10 && right.hypot(ahead) < 0.005,
                ..PierHands::default()
            };
            if !claw.step(&hands, &rules, &mut rng, 1.0 / 60.0, &mut events) {
                return (claw, toys);
            }
        }
        panic!("it goes on and on");
    }

    #[test]
    fn a_sure_claw_brings_the_toy_it_was_let_down_on() {
        let (claw, toys) = goes(1.0, 0.0);
        assert!(claw.won().is_some());
        assert_eq!(claw.toys.iter().flatten().count(), toys - 1);
    }

    #[test]
    fn a_weak_one_drops_it_on_the_way_and_it_lies_there() {
        let (claw, toys) = goes(0.0, 0.0);
        assert_eq!(claw.won(), None);
        assert_eq!(claw.toys.iter().flatten().count(), toys);
        assert!(claw.toys.iter().flatten().all(|toy| toy.up_m == 0.0));
    }

    #[test]
    fn the_case_keeps_its_toys_from_game_to_game_until_it_is_nearly_empty() {
        let mut rng = SeededRng::new(5);
        let mut claw = Claw::new(&mut rng);
        assert!(claw.toys.iter().flatten().count() >= 7);
        claw.toys[0] = None;
        let left = claw.toys.clone();
        claw.again(&mut rng);
        assert_eq!(claw.toys, left);
        claw.toys[1..]
            .iter_mut()
            .skip(2)
            .for_each(|toy| *toy = None);
        claw.again(&mut rng);
        assert!(claw.toys.iter().flatten().count() >= 7);
    }
}
