//! Friends who stand in a ring and throw a baseball to one another, where there is no room for
//! bases.
//!
//! The middle of the ring is at the origin. X runs ahead, Y to the right and Z up from the
//! ground, all in metres. Whoever has the ball throws it to another, who catches it or has to
//! fetch it. They count how often it was caught without falling.
//!
//! Every place is always filled. Whoever the caller does not play for is played here.

use crate::volleyball::{Ball, G_M_S2, apart};
use ow_math::SeededRng;
use ow_rules::rule_struct;
use std::f64::consts::TAU;

/// How many people play.
pub const CATCHERS: usize = 4;
/// The smallest and the widest ring, as far from its middle as somebody stands, in metres.
const RING_M: (f64, f64) = (2.2, 9.0);
/// How high the ball leaves the hand, and is caught, in metres.
const FROM_M: f64 = 1.75;
const CAUGHT_M: f64 = 1.4;
/// How near it has to come to be caught, how near for a player, and how high up, in metres.
const CATCHES_M: (f64, f64, f64) = (1.0, 1.8, 2.3);
/// How near somebody has to be to pick it up, in metres.
const PICKS_UP_M: f64 = 0.9;
/// How long a player may leave a ball lying, or hold it, before the others go on without them,
/// in seconds.
const WAITED_FOR_S: f64 = 12.0;
/// The share of its speed a ball keeps when it bounces, upward and along the ground, and how
/// much of its speed it loses in a second as it rolls.
const BOUNCE_KEEPS: (f64, f64) = (0.35, 0.4);
const ROLL_SLOWS: f64 = 3.2;
/// How long arms are seen up, in seconds.
const REACHES_S: f64 = 0.5;

rule_struct! {
    /// How people throw a ball to one another where there is no room for a game.
    pub struct CatchRules under "catch" {
        /// 1 has people do it; 0 leaves those places empty.
        enabled: 1.0,
        /// The share of those places that are in use at any time of the day.
        in_use_share: 0.45,
        /// How fast a throw is along the ground, in metres per second.
        throw_m_s: 9.0,
        /// How long somebody holds the ball before they throw it, in seconds.
        holds_s: 1.3,
        /// The share of the balls that are caught.
        catches: 0.9,
        /// How far throws go past somebody at most, in metres for each metre.
        error_share: 0.06,
        /// How fast people run after a ball that fell, in metres per second.
        run_m_s: 3.6,
        /// How near to the ring somebody must be to join in, in metres.
        join_m: 3.0,
    }
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CatchHand {
    /// Where they stand, ahead and to the right of the middle, in metres.
    pub at: (f64, f64),
    /// Which way they look, as a unit vector the same way.
    pub looks: (f64, f64),
    /// Whether they have just asked to throw.
    pub throws: bool,
}

/// Someone in the ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Catcher {
    /// Where they are, ahead and to the right of the middle, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector the same way.
    pub facing: (f64, f64),
    /// Whether they are played for from outside.
    pub taken: bool,
    reaches_s: f64,
}

impl Catcher {
    /// Whether they reach for the ball or have just thrown it.
    pub fn reaches(&self) -> bool {
        self.reaches_s > 0.0
    }
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CatchEvent {
    /// Somebody threw the ball.
    Thrown {
        /// Who.
        by: usize,
        /// To whom.
        to: usize,
    },
    /// Somebody caught it.
    Caught {
        /// Who.
        by: usize,
        /// How often it was caught since it fell last.
        in_a_row: u32,
    },
    /// It fell.
    Fell {
        /// Who has to fetch it.
        by: usize,
        /// How often it was caught before.
        in_a_row: u32,
    },
}

/// Friends round one ball.
#[derive(Debug, Clone)]
pub struct Catch {
    rules: CatchRules,
    ring_m: f64,
    ball: Ball,
    players: [Catcher; CATCHERS],
    /// Who has the ball, and how long they have had it, in seconds.
    holder: Option<usize>,
    held_s: f64,
    /// Whom the ball is meant for, or who fetches it.
    meant_for: usize,
    /// Whether they have tried to catch it, and whether it lies on the ground.
    is_tried: bool,
    has_fallen: bool,
    in_a_row: u32,
    rng: SeededRng,
}

fn way(from: (f64, f64), to: (f64, f64)) -> ((f64, f64), f64) {
    let long = apart(from, to);
    if long < 1e-6 {
        return ((0.0, 0.0), 0.0);
    }
    (((to.0 - from.0) / long, (to.1 - from.1) / long), long)
}

impl Catch {
    /// People who have just come to a place with so much room to every side of its middle, in
    /// metres.
    pub fn new(rules: CatchRules, room_m: f64, seed: u64) -> Self {
        let room_m = if room_m.is_finite() { room_m } else { 0.0 };
        let mut game = Self {
            rules,
            ring_m: room_m.clamp(RING_M.0, RING_M.1),
            ball: Ball {
                at: (0.0, 0.0, CAUGHT_M),
                velocity: (0.0, 0.0, 0.0),
            },
            players: [Catcher {
                at: (0.0, 0.0),
                facing: (1.0, 0.0),
                taken: false,
                reaches_s: 0.0,
            }; CATCHERS],
            holder: Some(0),
            held_s: 0.0,
            meant_for: 0,
            is_tried: false,
            has_fallen: false,
            in_a_row: 0,
            rng: SeededRng::new(seed),
        };
        for number in 0..CATCHERS {
            let at = game.place_of(number);
            game.players[number].at = at;
            game.players[number].facing = way(at, (0.0, 0.0)).0;
        }
        game
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Everyone there.
    pub fn players(&self) -> &[Catcher; CATCHERS] {
        &self.players
    }

    /// Who has the ball.
    pub fn holder(&self) -> Option<usize> {
        self.holder
    }

    /// Whom the ball is on its way to, or who has to fetch it, while nobody has it.
    pub fn meant_for(&self) -> Option<usize> {
        self.holder.is_none().then_some(self.meant_for)
    }

    /// Whether the ball has fallen and nobody has picked it up.
    pub fn has_fallen(&self) -> bool {
        self.has_fallen
    }

    /// How often it was caught since it fell last.
    pub fn in_a_row(&self) -> u32 {
        self.in_a_row
    }

    /// How far from the middle people stand, in metres.
    pub fn ring_m(&self) -> f64 {
        self.ring_m
    }

    /// Where somebody stands, ahead and to the right of the middle, in metres.
    pub fn place_of(&self, number: usize) -> (f64, f64) {
        // Not quite a square: friends do not measure where they stand.
        let turned = [0.02, 0.27, 0.49, 0.76][number % CATCHERS] * TAU;
        let (sin, cos) = turned.sin_cos();
        (cos * self.ring_m, sin * self.ring_m)
    }

    /// Goes on for `dt` seconds. `hands` are those played for from outside, by their number; the
    /// rest are played here. Gives what happened.
    pub fn step(&mut self, dt: f64, hands: &[Option<CatchHand>; CATCHERS]) -> Vec<CatchEvent> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players.iter_mut().zip(hands) {
            player.taken = hand.is_some();
            player.reaches_s = (player.reaches_s - dt).max(0.0);
            if let Some(hand) = hand {
                player.at = hand.at;
                player.facing = hand.looks;
            }
        }
        for number in 0..CATCHERS {
            let fetches = self.holder.is_none() && number == self.meant_for;
            let ball = (self.ball.at.0, self.ball.at.1);
            let to = if fetches && (self.has_fallen || self.is_tried) {
                ball
            } else {
                self.place_of(number)
            };
            self.go(number, to, dt);
        }
        match self.holder {
            Some(by) => self.hold(by, hands[by], dt, &mut events),
            None => self.fly(dt, &mut events),
        }
        events
    }

    fn go(&mut self, number: usize, to: (f64, f64), dt: f64) {
        let ball = (self.ball.at.0, self.ball.at.1);
        let run_m_s = self.rules.run_m_s;
        let has_it = self.holder == Some(number);
        let player = &mut self.players[number];
        if player.taken {
            return;
        }
        let (toward, long) = way(player.at, to);
        let step = (run_m_s * dt).min(long);
        player.at.0 += toward.0 * step;
        player.at.1 += toward.1 * step;
        let looks = if long > 0.25 {
            toward
        } else if has_it {
            way(player.at, (0.0, 0.0)).0
        } else {
            way(player.at, ball).0
        };
        if looks != (0.0, 0.0) {
            player.facing = looks;
        }
    }

    fn hold(&mut self, by: usize, hand: Option<CatchHand>, dt: f64, events: &mut Vec<CatchEvent>) {
        self.held_s += dt;
        let player = self.players[by];
        let (x, y) = player.facing;
        self.ball.at = (player.at.0 + x * 0.3, player.at.1 + y * 0.3, 1.2);
        self.ball.velocity = (0.0, 0.0, 0.0);
        let to = match hand {
            Some(hand) if hand.throws => {
                // To whoever is nearest to where they look.
                let off = |number: &usize| {
                    let (toward, _) = way(player.at, self.players[*number].at);
                    -(toward.0 * hand.looks.0 + toward.1 * hand.looks.1)
                };
                (0..CATCHERS)
                    .filter(|number| *number != by)
                    .min_by(|a, b| off(a).total_cmp(&off(b)))
            }
            Some(_) if self.held_s < WAITED_FOR_S => None,
            Some(_) => Some((by + 1) % CATCHERS),
            None => {
                let is_back = apart(player.at, self.place_of(by)) < 1.0;
                let is_time = self.held_s >= self.rules.holds_s && is_back;
                is_time.then(|| (by + 1 + self.rng.index(CATCHERS - 1)) % CATCHERS)
            }
        };
        if let Some(to) = to {
            self.throw(by, to, events);
        }
    }

    fn throw(&mut self, by: usize, to: usize, events: &mut Vec<CatchEvent>) {
        let (here, at) = (self.players[by].at, self.players[to].at);
        let (toward, far_m) = way(here, at);
        let miss_m = far_m * self.rules.error_share;
        let at = (
            at.0 + self.rng.range(-miss_m, miss_m),
            at.1 + self.rng.range(-miss_m, miss_m),
        );
        let in_s = (far_m / self.rules.throw_m_s.max(1.0)).max(0.45);
        self.ball.at = (here.0, here.1, FROM_M);
        self.ball.velocity = (
            (at.0 - here.0) / in_s,
            (at.1 - here.1) / in_s,
            (CAUGHT_M - FROM_M) / in_s + 0.5 * G_M_S2 * in_s,
        );
        if !self.players[by].taken {
            self.players[by].facing = toward;
        }
        self.players[by].reaches_s = REACHES_S;
        self.holder = None;
        self.held_s = 0.0;
        self.meant_for = to;
        self.is_tried = false;
        self.has_fallen = false;
        events.push(CatchEvent::Thrown { by, to });
    }

    /// The ball is in the air or rolls, until somebody has it.
    fn fly(&mut self, dt: f64, events: &mut Vec<CatchEvent>) {
        self.held_s += dt;
        let (vx, vy, vz) = self.ball.velocity;
        let at = &mut self.ball.at;
        *at = (
            at.0 + vx * dt,
            at.1 + vy * dt,
            at.2 + vz * dt - 0.5 * G_M_S2 * dt * dt,
        );
        self.ball.velocity.2 = vz - G_M_S2 * dt;
        if at.2 <= 0.04 {
            at.2 = 0.04;
            let (up, on) = BOUNCE_KEEPS;
            self.ball.velocity = if vz < -1.0 {
                (vx * on, vy * on, -vz * up)
            } else {
                let keeps = (1.0 - ROLL_SLOWS * dt).max(0.0);
                (vx * keeps, vy * keeps, 0.0)
            };
            if !self.has_fallen {
                self.has_fallen = true;
                self.is_tried = true;
                events.push(CatchEvent::Fell {
                    by: self.meant_for,
                    in_a_row: self.in_a_row,
                });
                self.in_a_row = 0;
            }
        }
        let plan = (self.ball.at.0, self.ball.at.1);
        let by = self.meant_for;
        let player = self.players[by];
        let far_m = apart(player.at, plan);
        if self.has_fallen {
            // Any player who gets to it may take it, whoever was to fetch it.
            let picks_up = |number: &usize| {
                let player = &self.players[*number];
                (*number == by || player.taken) && apart(player.at, plan) < PICKS_UP_M
            };
            let found = (0..CATCHERS).find(picks_up);
            if let Some(found) = found.filter(|_| self.ball.at.2 < 1.0) {
                self.gets(found);
            } else if player.taken && self.held_s > WAITED_FOR_S {
                // Somebody else goes, and has as long for it.
                self.meant_for = (by + 1) % CATCHERS;
                self.held_s = 0.0;
            }
            return;
        }
        let reach_m = if player.taken {
            CATCHES_M.1
        } else {
            CATCHES_M.0
        };
        let (vx, vy, _) = self.ball.velocity;
        let comes_nearer = (player.at.0 - plan.0) * vx + (player.at.1 - plan.1) * vy > 0.0;
        if self.is_tried
            || far_m > reach_m
            || self.ball.at.2 > CATCHES_M.2
            || (comes_nearer && far_m > 0.4)
        {
            return;
        }
        self.is_tried = true;
        self.players[by].reaches_s = REACHES_S;
        if player.taken || self.rng.chance(self.rules.catches) {
            self.in_a_row += 1;
            self.gets(by);
            events.push(CatchEvent::Caught {
                by,
                in_a_row: self.in_a_row,
            });
        }
    }

    fn gets(&mut self, by: usize) {
        self.holder = Some(by);
        self.held_s = 0.0;
        self.has_fallen = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 30.0;
    const NOBODY: [Option<CatchHand>; CATCHERS] = [None; CATCHERS];

    #[test]
    fn a_ball_goes_round_and_is_fetched_when_it_falls() {
        for room_m in [2.5, 6.0, 20.0] {
            let mut game = Catch::new(CatchRules::default(), room_m, 7);
            let (mut thrown, mut caught, mut fell) = (0, 0, 0);
            for _ in 0..(300.0 / DT) as u32 {
                for event in game.step(DT, &NOBODY) {
                    match event {
                        CatchEvent::Thrown { by, to } => {
                            assert_ne!(by, to);
                            thrown += 1;
                        }
                        CatchEvent::Caught { .. } => caught += 1,
                        CatchEvent::Fell { .. } => fell += 1,
                    }
                }
                let (x, y, _) = game.ball.at;
                assert!(x.hypot(y) < game.ring_m + 8.0, "{:?}", game.ball);
            }
            assert!(thrown > 80 && fell > 2, "{thrown}, {fell}");
            assert!(caught * 10 > thrown * 7, "{caught} of {thrown}");
        }
    }

    #[test]
    fn a_player_catches_and_throws_to_whom_they_look_at() {
        let mut game = Catch::new(CatchRules::default(), 5.0, 2);
        let at = game.place_of(1);
        let (mut caught, mut right) = (0, 0);
        for _ in 0..(200.0 / DT) as u32 {
            let mut hands = NOBODY;
            hands[1] = Some(CatchHand {
                at,
                looks: way(at, game.place_of(3)).0,
                throws: game.holder() == Some(1),
            });
            for event in game.step(DT, &hands) {
                match event {
                    CatchEvent::Caught { by: 1, .. } => caught += 1,
                    CatchEvent::Thrown { by: 1, to } => {
                        assert_eq!(to, 3);
                        right += 1;
                    }
                    _ => {}
                }
            }
        }
        assert!(caught > 10 && right >= caught, "{caught}, {right}");
    }

    #[test]
    fn any_player_who_gets_to_a_fallen_ball_picks_it_up() {
        let mut game = Catch::new(CatchRules::default(), 5.0, 2);
        let lies = (0.5, 0.5);
        game.holder = None;
        game.has_fallen = true;
        game.held_s = 0.0;
        game.meant_for = 1;
        game.ball.at = (lies.0, lies.1, 0.04);
        game.ball.velocity = (0.0, 0.0, 0.0);
        let hand = |at| {
            let (looks, throws) = ((1.0, 0.0), false);
            Some(CatchHand { at, looks, throws })
        };
        let mut hands = NOBODY;
        for (number, hand_of) in hands.iter_mut().enumerate() {
            *hand_of = hand(game.place_of(number));
        }
        // Each in turn has the same time for it.
        for turn in [1, 2] {
            for _ in 0..((WAITED_FOR_S - 1.0) / DT) as u32 {
                game.step(DT, &hands);
                assert_eq!((game.holder(), game.meant_for), (None, turn));
            }
            for _ in 0..(1.1 / DT) as u32 {
                game.step(DT, &hands);
            }
        }
        assert_eq!(game.meant_for, 3 % CATCHERS);
        // It is not for the first to fetch it, but who is beside it may.
        hands[0] = hand(lies);
        game.step(DT, &hands);
        assert_eq!(game.holder(), Some(0));
    }

    #[test]
    fn nobody_waits_for_ever_for_a_player_who_holds_the_ball() {
        let mut game = Catch::new(CatchRules::default(), 5.0, 2);
        let mut hands = NOBODY;
        hands[0] = Some(CatchHand {
            at: game.place_of(0),
            looks: (1.0, 0.0),
            throws: false,
        });
        let went = (0..(20.0 / DT) as u32).any(|_| !game.step(DT, &hands).is_empty());
        assert!(went);
    }
}
