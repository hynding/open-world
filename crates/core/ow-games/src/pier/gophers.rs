//! The gopher garden: nine holes, out of which gophers come up for a moment, and a mallet.

use super::{PierEvent, PierHands, PierLook, PierPart, PierStanding};
use ow_math::{DVec3, Quat, SeededRng, lerp};

/// How high the top with the holes is, in metres.
pub const GOPHER_TOP_M: f64 = 0.9;
/// How far apart the holes are and how far away the middle one is, in metres.
const HOLES_APART_M: f64 = 0.25;
const MIDDLE_AWAY_M: f64 = 0.46;
/// How long a game goes on, in seconds.
const GOES_ON_S: f64 = 30.0;
/// How long one stays up, and how long it is until the next comes, at the start and at the
/// end of a game, in seconds.
const UP_S: (f64, f64) = (1.5, 0.75);
const NEXT_S: (f64, f64) = (0.95, 0.4);
/// How long one takes to come up, in seconds.
const RISES_S: f64 = 0.1;
/// How high one comes, in metres.
const HIGH_M: f64 = 0.17;
/// How long a blow of the mallet is seen and nothing else can be struck, in seconds.
const BLOW_S: f64 = 0.18;
/// What one is worth.
const POINTS: u32 = 10;
/// A stick pushed further than this means the next hole.
const PUSHED: f64 = 0.4;
const LOOKS_BACK_S: f64 = 1.2;

/// Where a hole is, 0 to 8: from the left of the farthest row, as a page is read.
pub fn gopher_hole_at(hole: usize) -> DVec3 {
    let (across, row) = ((hole % 3) as f64 - 1.0, 1.0 - (hole / 3) as f64);
    DVec3::new(
        across * HOLES_APART_M,
        GOPHER_TOP_M,
        -MIDDLE_AWAY_M - row * HOLES_APART_M,
    )
}

/// The hole that hands at rest, or pushed to a side, mean.
pub(super) fn hole_of(hands: &PierHands) -> usize {
    let step = |push: f64| {
        if push > PUSHED {
            1
        } else if push < -PUSHED {
            -1
        } else {
            0
        }
    };
    (4 + step(hands.right) - 3 * step(hands.ahead)).clamp(0, 8) as usize
}

/// A game at the garden.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Gophers {
    /// How long each gopher has been up and how long it stays, in seconds.
    up: [Option<(f64, f64)>; 9],
    gone_s: f64,
    next_s: f64,
    aims: usize,
    blow_s: f64,
    hits: u32,
}

impl Default for Gophers {
    fn default() -> Self {
        Self {
            up: [None; 9],
            gone_s: 0.0,
            next_s: 1.0,
            aims: 4,
            blow_s: 0.0,
            hits: 0,
        }
    }
}

impl Gophers {
    pub(super) fn step(
        &mut self,
        hands: &PierHands,
        rng: &mut SeededRng,
        dt: f64,
        events: &mut Vec<PierEvent>,
    ) -> bool {
        self.gone_s += dt;
        self.blow_s = (self.blow_s - dt).max(0.0);
        for gopher in &mut self.up {
            if let Some((up_s, stays_s)) = gopher {
                *up_s += dt;
                if *up_s > *stays_s {
                    *gopher = None;
                }
            }
        }
        if self.gone_s > GOES_ON_S {
            self.up = [None; 9];
            return self.gone_s < GOES_ON_S + LOOKS_BACK_S;
        }
        let share = self.gone_s / GOES_ON_S;
        self.next_s -= dt;
        if self.next_s <= 0.0 {
            self.next_s = lerp_of(NEXT_S, share) * rng.range(0.8, 1.2);
            let hole = rng.index(9);
            if self.up[hole].is_none() {
                self.up[hole] = Some((0.0, lerp_of(UP_S, share)));
            }
        }
        let picked = usize::from(hands.picks).checked_sub(1).filter(|it| *it < 9);
        if self.blow_s > 0.0 {
            return true;
        }
        self.aims = picked.unwrap_or_else(|| hole_of(hands));
        if hands.presses || picked.is_some() {
            self.blow_s = BLOW_S;
            if self.up[self.aims].take().is_some() {
                self.hits += 1;
                events.push(PierEvent::Knocked);
                events.push(PierEvent::Scored(POINTS));
            } else {
                events.push(PierEvent::Missed);
            }
        }
        true
    }

    pub(super) fn standing(&self) -> PierStanding {
        PierStanding {
            score: self.hits * POINTS,
            left_s: Some((GOES_ON_S - self.gone_s).max(0.0)),
            waits: self.gone_s > GOES_ON_S,
            ..PierStanding::default()
        }
    }

    /// The gopher that has been up the longest, if it has been for so many seconds.
    pub(super) fn seen(&self, for_s: f64) -> Option<usize> {
        let up = self.up.iter().enumerate();
        up.filter_map(|(hole, gopher)| gopher.map(|(up_s, _)| (up_s, hole)))
            .filter(|(up_s, _)| *up_s >= for_s)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, hole)| hole)
    }

    pub(super) fn parts(&self) -> Vec<Option<PierPart>> {
        let gophers = self.up.iter().enumerate().map(|(hole, gopher)| {
            gopher.map(|(up_s, stays_s)| {
                let out = (up_s / RISES_S).min((stays_s - up_s) / RISES_S);
                let at = gopher_hole_at(hole) - DVec3::Y * (HIGH_M * (1.0 - out.clamp(0.0, 1.0)));
                PierPart::upright(PierLook::Gopher, at)
            })
        });
        // Held up over the hole it would strike, and down on it in a blow.
        let down = (self.blow_s / BLOW_S * std::f64::consts::PI).sin();
        let over = gopher_hole_at(self.aims) + DVec3::new(0.0, 0.34 - 0.24 * down, 0.0);
        let mallet = PierPart {
            look: PierLook::Mallet,
            at: over,
            turned: Quat::from_rotation_x((0.7 * (1.0 - down)) as f32),
        };
        gophers.chain([Some(mallet)]).collect()
    }
}

fn lerp_of((from, to): (f64, f64), share: f64) -> f64 {
    lerp(from, to, share)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_and_numbers_mean_the_same_holes() {
        let pushed = |right, ahead| {
            hole_of(&PierHands {
                right,
                ahead,
                ..PierHands::default()
            })
        };
        assert_eq!(pushed(-1.0, 1.0), 0);
        assert_eq!(pushed(0.0, 0.0), 4);
        assert_eq!(pushed(1.0, -1.0), 8);
        assert_eq!(pushed(0.0, 1.0), 1);
        // The first hole is on the left and the farthest away, the last on the right by the
        // player.
        assert!(gopher_hole_at(0).x < 0.0 && gopher_hole_at(8).x > 0.0);
        assert!(gopher_hole_at(0).z < gopher_hole_at(8).z);
    }

    #[test]
    fn a_number_strikes_at_once_and_only_what_is_up_counts() {
        let mut game = Gophers::default();
        let (mut rng, mut events) = (SeededRng::new(4), Vec::new());
        game.up[6] = Some((0.2, 2.0));
        let strikes = |picks| PierHands {
            picks,
            ..PierHands::default()
        };
        game.step(&strikes(7), &mut rng, 0.02, &mut events);
        assert_eq!(game.standing().score, POINTS);
        for _ in 0..20 {
            game.step(&PierHands::default(), &mut rng, 0.02, &mut events);
        }
        events.clear();
        game.step(&strikes(7), &mut rng, 0.02, &mut events);
        assert_eq!(events, [PierEvent::Missed]);
    }
}
