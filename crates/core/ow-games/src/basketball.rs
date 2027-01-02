//! Shooting hoops: a few people at one basket who take turns.
//!
//! The end line of the court is at X zero under the board and X runs into the court; Z is up
//! from the ground. All of it is in metres. Whoever's turn it is fetches the ball, dribbles to
//! where they mean to shoot from and shoots. A basket counts one, or two from beyond the arc, and
//! the first to the points the rules say has won.
//!
//! Every place is always filled. Whoever the caller does not play for is played here.

use crate::volleyball::{Ball, G_M_S2, apart};
use ow_math::SeededRng;
use ow_rules::rule_struct;

/// How many people are at a basket.
pub const SHOOTERS: usize = 3;
/// Where the middle of the ring is, how high it is and its radius, in metres.
const RING_M: (f64, f64, f64) = (1.6, 3.05, 0.229);
/// The board: how far it is from the end line, half its width, and its lower and upper edge, in
/// metres.
const BOARD_M: (f64, f64, f64, f64) = (1.2, 0.92, 2.9, 3.97);
/// How steeply a shot goes off, as the height it rises over the straight line for each metre.
const ARC: f64 = 0.62;
/// The share of its speed a ball keeps off the ground downward and along it, off the ring and
/// off the board.
const BOUNCE_KEEPS: (f64, f64) = (0.74, 0.85);
const RING_KEEPS: f64 = 0.45;
const BOARD_KEEPS: f64 = 0.55;
/// How high the ball is as it leaves the hands, in metres, and how much higher in a jump.
const LEAVES_AT_M: f64 = 2.15;
const JUMP_M: f64 = 0.45;
/// How near the ball has to be to be taken up, in metres, and how low.
const TAKES_M: f64 = 1.0;
const TAKES_UNDER_M: f64 = 1.7;
/// How far those played here shoot from, in metres from the ring, and how far round it to each
/// side, in radians.
const SHOOTS_FROM_M: (f64, f64) = (2.5, 7.2);
const SHOOTS_ROUND_RAD: f64 = 1.1;
/// How long a dribble takes, in seconds, and between which heights the ball goes, in metres.
const DRIBBLE_S: f64 = 0.62;
const DRIBBLE_M: (f64, f64) = (0.14, 1.0);
/// How long a jump is seen for, in seconds.
const JUMPS_FOR_S: f64 = 0.45;
/// How much of the way that somebody from outside looks past the ring their shot goes past it.
const LOOK_COUNTS: f64 = 0.5;

rule_struct! {
    /// How people shoot hoops, and how well.
    pub struct BasketballRules under "basketball" {
        /// 1 has people playing; 0 leaves the courts empty.
        enabled: 1.0,
        /// The share of the baskets that are in use at any time of the day.
        in_use_share: 0.5,
        /// The radius of the ball, in metres.
        ball_m: 0.12,
        /// How far from the ring the arc is, in metres.
        arc_m: 6.02,
        /// The points that win.
        points: 11.0,
        /// How fast people run after the ball, in metres per second.
        run_m_s: 3.6,
        /// How fast they dribble it to where they shoot from, in metres per second.
        dribble_m_s: 2.2,
        /// How far past the ring shots go at most, in metres for each metre they are from it.
        error_share: 0.13,
        /// How much of that is left for somebody who jumps.
        jump_steadies: 0.7,
        /// How long somebody has before the turn goes on, in seconds.
        turn_s: 25.0,
        /// How near the middle of where they play somebody must be to join in, in metres.
        join_m: 11.0,
    }
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoopHand {
    /// Where they stand, along and across the court, in metres.
    pub at: (f64, f64),
    /// Which way they look, as a unit vector along and across the court.
    pub looks: (f64, f64),
    /// Whether they have just asked to shoot, and whether they jump for it.
    pub shoots: bool,
    /// Whether they jump.
    pub jumps: bool,
}

/// Someone at the basket.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shooter {
    /// Where they stand, along and across the court, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector along and across the court.
    pub facing: (f64, f64),
    /// How high they have jumped, in metres.
    pub up_m: f64,
    /// Whether they are played for from outside.
    pub taken: bool,
    /// Their points.
    pub points: u32,
    jumps_s: f64,
}

impl Shooter {
    /// Whether they are in the air for a shot.
    pub fn shoots(&self) -> bool {
        self.jumps_s > 0.0
    }
}

/// Where the ball is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoopPhase {
    /// It lies or rolls somewhere, and whoever's turn it is fetches it.
    Loose,
    /// Whoever's turn it is has it.
    Held,
    /// It is on its way to the basket.
    Shot,
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HoopEvent {
    /// The ball bounced on the ground.
    Bounced,
    /// It met the ring or the board.
    Rang,
    /// Someone shot.
    Shot {
        /// Who.
        by: usize,
    },
    /// It went in.
    Made {
        /// Who shot it.
        by: usize,
        /// What it counts.
        points: u32,
    },
    /// It did not.
    Missed {
        /// Who shot it.
        by: usize,
    },
    /// Someone has won, and the points begin again.
    Won {
        /// Who.
        by: usize,
        /// Their points.
        points: u32,
    },
}

/// People at one basket.
#[derive(Debug, Clone)]
pub struct Basketball {
    rules: BasketballRules,
    ball: Ball,
    players: [Shooter; SHOOTERS],
    phase: HoopPhase,
    turn: usize,
    turn_for_s: f64,
    /// Where whoever is played here means to shoot from.
    spot: (f64, f64),
    /// Where in a dribble the ball is, from 0 to 1.
    dribble: f64,
    /// How far from the ring the shot was taken, and whether it has gone in.
    from_m: f64,
    is_in: bool,
    rng: SeededRng,
}

fn toward(from: (f64, f64), to: (f64, f64)) -> Option<(f64, f64)> {
    let long = apart(from, to);
    (long > 0.05).then(|| ((to.0 - from.0) / long, (to.1 - from.1) / long))
}

impl Basketball {
    /// People who have just come.
    pub fn new(rules: BasketballRules, seed: u64) -> Self {
        let mut game = Self {
            rules,
            ball: Ball {
                at: (4.0, 0.5, rules.ball_m),
                velocity: (0.0, 0.0, 0.0),
            },
            players: [Shooter {
                at: (0.0, 0.0),
                facing: (-1.0, 0.0),
                up_m: 0.0,
                taken: false,
                points: 0,
                jumps_s: 0.0,
            }; SHOOTERS],
            phase: HoopPhase::Loose,
            turn: 0,
            turn_for_s: 0.0,
            spot: (6.0, 0.0),
            dribble: 0.0,
            from_m: 0.0,
            is_in: false,
            rng: SeededRng::new(seed),
        };
        for number in 0..SHOOTERS {
            game.players[number].at = game.waits_at(number);
        }
        game.pick_spot();
        game
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Everyone there.
    pub fn players(&self) -> &[Shooter; SHOOTERS] {
        &self.players
    }

    /// Where the ball is.
    pub fn phase(&self) -> HoopPhase {
        self.phase
    }

    /// Whose turn it is.
    pub fn turn(&self) -> usize {
        self.turn
    }

    /// Where the ring is, along and across the court, in metres.
    pub fn ring(&self) -> (f64, f64) {
        (RING_M.0, 0.0)
    }

    /// Where a player waits for their turn, along and across the court, in metres.
    pub fn waits_at(&self, number: usize) -> (f64, f64) {
        [(4.4, -3.6), (6.8, 0.6), (4.2, 3.8)][number % SHOOTERS]
    }

    fn pick_spot(&mut self) {
        let away = self.rng.range(SHOOTS_FROM_M.0, SHOOTS_FROM_M.1);
        let (sin, cos) = self
            .rng
            .range(-SHOOTS_ROUND_RAD, SHOOTS_ROUND_RAD)
            .sin_cos();
        self.spot = (RING_M.0 + away * cos, away * sin);
    }

    fn next_turn(&mut self) {
        self.turn = (self.turn + 1) % SHOOTERS;
        self.turn_for_s = 0.0;
        self.pick_spot();
    }

    /// Goes on for `dt` seconds. `hands` are those played for from outside, by their number; the
    /// rest are played here. Gives what happened.
    pub fn step(&mut self, dt: f64, hands: &[Option<HoopHand>; SHOOTERS]) -> Vec<HoopEvent> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players.iter_mut().zip(hands) {
            player.taken = hand.is_some();
            player.jumps_s = (player.jumps_s - dt).max(0.0);
            player.up_m = 0.0;
            if let Some(hand) = hand {
                player.at = hand.at;
                player.facing = hand.looks;
            } else if player.jumps_s > 0.0 {
                let share = player.jumps_s / JUMPS_FOR_S;
                player.up_m = JUMP_M * 4.0 * share * (1.0 - share);
            }
        }
        self.turn_for_s += dt;
        for number in 0..SHOOTERS {
            if number != self.turn || self.phase == HoopPhase::Shot {
                self.go(number, self.waits_at(number), self.rules.run_m_s * 0.5, dt);
            }
        }
        match self.phase {
            HoopPhase::Loose => {
                self.fly(dt, &mut events);
                let ball = (self.ball.at.0, self.ball.at.1);
                self.go(self.turn, ball, self.rules.run_m_s, dt);
                let near = apart(self.players[self.turn].at, ball) <= TAKES_M;
                if near && self.ball.at.2 < TAKES_UNDER_M {
                    self.phase = HoopPhase::Held;
                    self.dribble = 0.0;
                } else if self.turn_for_s > self.rules.turn_s {
                    self.next_turn();
                }
            }
            HoopPhase::Held => self.hold(dt, hands[self.turn], &mut events),
            HoopPhase::Shot => self.fly(dt, &mut events),
        }
        events
    }

    fn go(&mut self, number: usize, to: (f64, f64), m_s: f64, dt: f64) {
        let ball = (self.ball.at.0, self.ball.at.1);
        let player = &mut self.players[number];
        if player.taken || player.jumps_s > 0.0 {
            return;
        }
        let away = apart(player.at, to);
        let step_m = m_s.max(0.0) * dt;
        let looks = if away <= step_m {
            player.at = to;
            ball
        } else {
            player.at.0 += (to.0 - player.at.0) / away * step_m;
            player.at.1 += (to.1 - player.at.1) / away * step_m;
            to
        };
        if let Some(facing) = toward(player.at, looks) {
            player.facing = facing;
        }
    }

    /// Whoever's turn it is dribbles, and shoots when they are where they want to be.
    fn hold(&mut self, dt: f64, hand: Option<HoopHand>, events: &mut Vec<HoopEvent>) {
        let ring = self.ring();
        self.go(self.turn, self.spot, self.rules.dribble_m_s, dt);
        let was = self.dribble;
        self.dribble = (self.dribble + dt / DRIBBLE_S).fract();
        let player = self.players[self.turn];
        // Down and up again, slower at the hand.
        let share = (self.dribble * 2.0 - 1.0).abs();
        let up = DRIBBLE_M.0 + (DRIBBLE_M.1 - DRIBBLE_M.0) * (1.0 - (1.0 - share).powi(2));
        let (ahead, right) = (player.facing, (-player.facing.1, player.facing.0));
        self.ball = Ball {
            at: (
                player.at.0 + ahead.0 * 0.35 + right.0 * 0.28,
                player.at.1 + ahead.1 * 0.35 + right.1 * 0.28,
                up,
            ),
            velocity: (0.0, 0.0, 0.0),
        };
        if was < 0.5 && self.dribble >= 0.5 {
            events.push(HoopEvent::Bounced);
        }
        let aims = match hand {
            Some(hand) if hand.shoots => {
                // How far past the ring they look at the distance it is.
                let away = apart(player.at, ring);
                let to = toward(player.at, ring).unwrap_or(hand.looks);
                let aside = to.0 * hand.looks.1 - to.1 * hand.looks.0;
                let ahead = (to.0 * hand.looks.0 + to.1 * hand.looks.1).max(0.2);
                Some((away * aside / ahead * LOOK_COUNTS, hand.jumps))
            }
            Some(_) => None,
            None => (apart(player.at, self.spot) < 0.05).then_some((0.0, true)),
        };
        if let Some((aside_m, jumps)) = aims {
            self.shoot(aside_m, jumps, events);
        } else if self.turn_for_s > self.rules.turn_s {
            self.phase = HoopPhase::Loose;
            self.next_turn();
        }
    }

    fn shoot(&mut self, aside_m: f64, jumps: bool, events: &mut Vec<HoopEvent>) {
        let ring = self.ring();
        let player = &mut self.players[self.turn];
        let to = toward(player.at, ring).unwrap_or((-1.0, 0.0));
        player.jumps_s = JUMPS_FOR_S;
        if !player.taken {
            player.facing = to;
        }
        let away = apart(player.at, ring);
        let steady = if jumps { self.rules.jump_steadies } else { 1.0 };
        let most = (away * self.rules.error_share * steady).max(0.0);
        let at = (
            player.at.0 + to.0 * 0.3,
            player.at.1 + to.1 * 0.3,
            LEAVES_AT_M + if jumps { JUMP_M } else { 0.0 },
        );
        let mut off = || self.rng.range(-most, most) * self.rng.next_f64().sqrt();
        let (long, wide) = (off(), off() * 0.6 + aside_m);
        let goal = (
            ring.0 + to.0 * long - to.1 * wide,
            ring.1 + to.1 * long + to.0 * wide,
        );
        self.ball.at = at;
        let peak = at.2.max(RING_M.1) + 0.35 + ARC * away * 0.4;
        self.ball.send(goal, RING_M.1, peak);
        self.from_m = away;
        self.is_in = false;
        self.phase = HoopPhase::Shot;
        events.push(HoopEvent::Shot { by: self.turn });
    }

    /// Moves the ball: through the ring or off it, off the board and off the ground.
    fn fly(&mut self, dt: f64, events: &mut Vec<HoopEvent>) {
        let was = self.ball.at;
        let (vx, vy, vz) = self.ball.velocity;
        self.ball.at = (
            was.0 + vx * dt,
            was.1 + vy * dt,
            was.2 + vz * dt - 0.5 * G_M_S2 * dt * dt,
        );
        self.ball.velocity.2 = vz - G_M_S2 * dt;
        let radius = self.rules.ball_m;
        let at = self.ball.at;
        // The board, from the front.
        let board = BOARD_M.0 + radius;
        if was.0 >= board
            && at.0 < board
            && at.1.abs() < BOARD_M.1 + radius
            && (BOARD_M.2 - radius..BOARD_M.3 + radius).contains(&at.2)
        {
            self.ball.at.0 = board;
            self.ball.velocity.0 = -vx * BOARD_KEEPS;
            events.push(HoopEvent::Rang);
        }
        if was.2 > RING_M.1 && at.2 <= RING_M.1 && self.phase == HoopPhase::Shot && !self.is_in {
            let from = (at.0 - RING_M.0, at.1);
            let off_m = from.0.hypot(from.1);
            if off_m < RING_M.2 - radius * 0.35 {
                // It drops through the net.
                self.is_in = true;
                self.ball.velocity = (vx * 0.15, vy * 0.15, vz * 0.35);
            } else if off_m < RING_M.2 + radius {
                self.ball.at.2 = RING_M.1 + 0.01;
                self.ball.velocity = (
                    vx * 0.4 + from.0 / off_m * 1.3,
                    vy * 0.4 + from.1 / off_m * 1.3,
                    vz.abs() * RING_KEEPS,
                );
                events.push(HoopEvent::Rang);
            }
        }
        if self.ball.at.2 > radius {
            return;
        }
        self.ball.at.2 = radius;
        let (vx, vy, vz) = self.ball.velocity;
        let bounces = vz < -0.9;
        let keeps = if bounces {
            BOUNCE_KEEPS.1
        } else {
            // It rolls out.
            (1.0 - 0.8 * dt).max(0.0)
        };
        let up = if bounces { -vz * BOUNCE_KEEPS.0 } else { 0.0 };
        self.ball.velocity = (vx * keeps, vy * keeps, up);
        if bounces {
            events.push(HoopEvent::Bounced);
        }
        if self.phase == HoopPhase::Shot {
            self.land(events);
        }
    }

    /// A shot has come down to the ground.
    fn land(&mut self, events: &mut Vec<HoopEvent>) {
        let by = self.turn;
        self.phase = HoopPhase::Loose;
        if self.is_in {
            let points = if self.from_m > self.rules.arc_m { 2 } else { 1 };
            self.players[by].points += points;
            events.push(HoopEvent::Made { by, points });
            let points = self.players[by].points;
            if f64::from(points) >= self.rules.points {
                events.push(HoopEvent::Won { by, points });
                for player in &mut self.players {
                    player.points = 0;
                }
            }
        } else {
            events.push(HoopEvent::Missed { by });
        }
        self.next_turn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn people_take_turns_and_make_about_half_their_shots() {
        let mut game = Basketball::new(BasketballRules::default(), 5);
        let (mut shots, mut made, mut won, mut rang) = ([0; SHOOTERS], 0, 0, 0);
        for _ in 0..(60 * 60 * 20) {
            for event in game.step(DT, &[None; SHOOTERS]) {
                match event {
                    HoopEvent::Shot { by } => shots[by] += 1,
                    HoopEvent::Made { points, .. } => {
                        assert!((1..=2).contains(&points));
                        made += 1;
                    }
                    HoopEvent::Won { points, .. } => {
                        assert!(points >= 11);
                        won += 1;
                    }
                    HoopEvent::Rang => rang += 1,
                    HoopEvent::Bounced | HoopEvent::Missed { .. } => {}
                }
            }
            let at = game.ball().at;
            assert!(
                at.2 > 0.0 && at.2 < 9.0 && at.0.hypot(at.1) < 25.0,
                "{at:?}"
            );
        }
        let all: i32 = shots.iter().sum();
        assert!(all > 80 && won > 0 && rang > 10, "{shots:?} {won} {rang}");
        assert!(
            shots.iter().all(|one| (one - all / 3).abs() <= 1),
            "{shots:?}"
        );
        let share = f64::from(made) / f64::from(all);
        assert!((0.3..0.8).contains(&share), "{share}");
    }

    #[test]
    fn a_player_who_looks_at_the_ring_scores_and_one_who_looks_away_does_not() {
        let score = |turned: f64| {
            let mut game = Basketball::new(BasketballRules::default(), 8);
            let mut at;
            let mut own = [0, 0];
            for _ in 0..(60 * 600) {
                let ball = game.ball().at;
                if game.turn() == 0 && game.phase() == HoopPhase::Loose {
                    at = (ball.0, ball.1);
                } else {
                    at = (5.0, 1.0);
                }
                let (x, y) = toward(at, game.ring()).unwrap_or((1.0, 0.0));
                let looks = (x - y * turned, y + x * turned);
                let long = looks.0.hypot(looks.1);
                let hand = HoopHand {
                    at,
                    looks: (looks.0 / long, looks.1 / long),
                    shoots: at == (5.0, 1.0),
                    jumps: true,
                };
                for event in game.step(DT, &[Some(hand), None, None]) {
                    match event {
                        HoopEvent::Shot { by: 0 } => own[0] += 1,
                        HoopEvent::Made { by: 0, .. } => own[1] += 1,
                        _ => {}
                    }
                }
            }
            own
        };
        let (straight, aside) = (score(0.0), score(0.8));
        assert!(
            straight[0] > 12 && straight[1] * 5 > straight[0] * 2,
            "{straight:?}"
        );
        assert!(aside[1] * 4 < aside[0], "{aside:?}");
    }

    #[test]
    fn a_turn_that_nobody_takes_goes_on() {
        let mut game = Basketball::new(BasketballRules::default(), 2);
        let away = HoopHand {
            at: (40.0, 0.0),
            looks: (1.0, 0.0),
            shoots: false,
            jumps: false,
        };
        for _ in 0..(60 * 27) {
            game.step(DT, &[Some(away), None, None]);
        }
        assert_ne!(game.turn(), 0);
    }
}
