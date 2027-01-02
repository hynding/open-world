//! A game of baseball among people in a park: nine in the field, and four who bat in turn.
//!
//! The plate is at the origin. X runs over the mound to second base, Y to the right of it,
//! towards first base, and Z up from the ground, all in metres. The pitcher throws, whoever is
//! up swings, and a ball that is hit is run after, caught or thrown to a base. Who is back at
//! the plate before the third out has scored. Three outs end an inning, and the next begins
//! with the bases empty.
//!
//! It is the game as friends play it: a pitch that is let go by is a strike like one that is
//! missed, nobody steals a base, and a throw that gets to a base before the runner has them
//! out.
//!
//! Every place is always filled. Whoever the caller does not play for is played here.

use crate::volleyball::{Ball, G_M_S2, apart};
use ow_math::SeededRng;
use ow_rules::rule_struct;
use std::f64::consts::FRAC_1_SQRT_2;

/// How many are in the field, the pitcher first and the catcher second.
pub const FIELDERS: usize = 9;
/// How many bat in turn.
pub const BATTERS: usize = 4;
/// Everyone: those who bat come after those in the field.
pub const BALL_PLAYERS: usize = FIELDERS + BATTERS;
/// How far it is from one base to the next on a full diamond, in metres.
pub const FULL_BASE_M: f64 = 27.43;
/// Where those in the field stand, as multiples of the way between bases: towards second base
/// and to the right. The pitcher, the catcher, then by the bases and in the grass beyond.
const STANDS: [(f64, f64); FIELDERS] = [
    (0.672, 0.0),
    (-0.07, 0.0),
    (0.84, 0.76),
    (1.2, 0.4),
    (1.2, -0.4),
    (0.84, -0.76),
    (2.1, -1.25),
    (2.7, 0.0),
    (2.1, 1.25),
];
/// Who stands at first, second and third base and at the plate when a ball is thrown there.
const KEEPS_BASE: [usize; 4] = [2, 3, 5, 1];
/// Where whoever is up stands, and where the others wait, in metres beside and behind the
/// plate.
const STANDS_IN_M: (f64, f64) = (-0.1, -0.75);
const WAITS_M: [(f64, f64); BATTERS] = [(-1.5, -6.5), (-2.2, -7.6), (-3.0, -8.6), (-3.8, -9.5)];
/// How high the ball is thrown from and comes over the plate, in metres.
const THROWN_FROM_M: f64 = 1.75;
const OVER_PLATE_M: f64 = 0.95;
/// How near somebody is to a ball they catch or pick up, and how high they reach, in metres.
const CATCHES_M: (f64, f64) = (1.3, 2.4);
/// How near to a base somebody has to be to be on it, in metres.
const ON_BASE_M: f64 = 1.1;
/// How long the pitcher takes between pitches, and a fielder to throw, in seconds.
const PITCHES_EVERY_S: f64 = 4.5;
const THROWS_AFTER_S: f64 = 0.9;
/// How long the ball is dead after an out or a run, in seconds.
const RESTS_S: f64 = 2.5;
/// How long a swing is seen for, in seconds.
const SWINGS_FOR_S: f64 = 0.35;
/// The longest a hit ball is played, in seconds.
const PLAYED_FOR_S: f64 = 25.0;
/// The share of its speed a ball keeps when it bounces, upward and along the ground, and how
/// it slows as it rolls in a second.
const BOUNCE_KEEPS: (f64, f64) = (0.4, 0.7);
const ROLL_SLOWS: (f64, f64) = (0.35, 1.2);
/// A ball that flies farther than this many times the way between bases is a home run.
const OVER_THE_FENCE: f64 = 3.5;
/// How much air a ball that flies fast loses to, as a share of its speed squared, per metre.
const AIR_A_METRE: f64 = 0.0045;
/// The swings that miss least: how far from the right moment they may be, in seconds.
const MEETS_WITHIN_S: f64 = 0.14;

rule_struct! {
    /// How people play baseball on the diamonds of a town, and how well.
    pub struct BaseballRules under "baseball" {
        /// 1 has people playing; 0 leaves the diamonds empty.
        enabled: 1.0,
        /// The share of the diamonds that are in use at any time of the day.
        in_use_share: 0.5,
        /// The radius of the ball, in metres.
        ball_m: 0.037,
        /// How fast a pitch is, in metres per second on a full diamond.
        pitch_m_s: 21.0,
        /// How fast those in the field throw, in metres per second.
        throw_m_s: 23.0,
        /// How fast everyone runs, in metres per second.
        run_m_s: 6.3,
        /// How fast a ball that is met just right leaves the bat, in metres per second on a
        /// full diamond.
        hit_m_s: 36.0,
        /// The share of the pitches that those played here swing at.
        swings_at: 0.8,
        /// How far from the right moment their swings are at most, in seconds.
        swings_off_s: 0.17,
        /// The share of the balls within reach that a fielder holds.
        catches: 0.7,
        /// How near to the infield somebody must be to join in, in metres.
        join_m: 6.0,
    }
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BatHand {
    /// Where they stand: towards second base and to the right, in metres.
    pub at: (f64, f64),
    /// Which way they look, as a unit vector the same way.
    pub looks: (f64, f64),
    /// Whether they have just asked to swing.
    pub swings: bool,
}

/// What somebody who bats is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Batting {
    /// They wait for their turn.
    Waits,
    /// They are up.
    Up,
    /// They run to a base: 1 to 3, and 4 is the plate.
    Runs(u8),
    /// They stand on a base, 1 to 3.
    On(u8),
}

/// Someone on the field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallPlayer {
    /// Where they are, towards second base and to the right, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector the same way.
    pub facing: (f64, f64),
    /// Whether they are played for from outside.
    pub taken: bool,
    swings_s: f64,
}

impl BallPlayer {
    /// Whether they swing the bat.
    pub fn swings(&self) -> bool {
        self.swings_s > 0.0
    }
}

/// How the game stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BaseballPhase {
    /// The pitcher has the ball, and throws in so many seconds.
    Ready(f64),
    /// A pitch is on its way.
    Pitched,
    /// The ball was hit and is in play.
    Hit,
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BaseballEvent {
    /// The ball was thrown.
    Thrown,
    /// It was caught in a glove, or picked up with one.
    Caught,
    /// It came down on the grass.
    Bounced {
        /// How fast it came down, in metres per second.
        m_s: f64,
    },
    /// Somebody hit it.
    Hit {
        /// Who, 0 to 3 of those who bat.
        by: usize,
    },
    /// Somebody missed it or let it go by, or hit it outside the lines.
    Strike {
        /// Who.
        by: usize,
        /// How many they have now.
        strikes: u32,
        /// Whether they hit it.
        is_foul: bool,
        /// How long after the ball was over the plate they swung, in seconds: less than 0 if it
        /// was before that, and nothing if they let it go by.
        swung_off_s: Option<f64>,
    },
    /// Somebody is out.
    Out {
        /// Who.
        by: usize,
        /// How many are, in this inning.
        outs: u32,
        /// Whether a ball they hit was caught in the air.
        is_caught: bool,
    },
    /// Somebody is back at the plate.
    Run {
        /// Who.
        by: usize,
        /// The runs of this inning.
        runs: u32,
    },
    /// The ball went out of the field in the air.
    HomeRun {
        /// Who hit it.
        by: usize,
    },
    /// Three are out.
    Inning {
        /// The runs there were.
        runs: u32,
    },
}

/// A game on one diamond.
#[derive(Debug, Clone)]
pub struct Baseball {
    rules: BaseballRules,
    /// How far it is between bases, in metres.
    base_m: f64,
    ball: Ball,
    players: [BallPlayer; BALL_PLAYERS],
    batting: [Batting; BATTERS],
    up: usize,
    strikes: u32,
    outs: u32,
    runs: u32,
    phase: BaseballPhase,
    /// How long the phase has gone on, in seconds.
    for_s: f64,
    /// When somebody played here swings at the pitch, in seconds after it.
    swings_at_s: Option<f64>,
    /// How far from the right moment whoever is up swung at this pitch, in seconds.
    swung_off_s: Option<f64>,
    /// Who in the field has the ball, and for how long, in seconds.
    holder: Option<usize>,
    held_s: f64,
    /// To which base it is thrown, 1 to 4, while it is on its way there.
    thrown_to: Option<u8>,
    /// Who runs for the ball, and who has already missed it.
    after: usize,
    missed: Option<usize>,
    /// Whether the ball has touched the ground since it was hit.
    is_grounded: bool,
    rng: SeededRng,
}

fn way(from: (f64, f64), to: (f64, f64)) -> ((f64, f64), f64) {
    let long = apart(from, to);
    if long < 1e-6 {
        return ((0.0, 0.0), 0.0);
    }
    (((to.0 - from.0) / long, (to.1 - from.1) / long), long)
}

impl Baseball {
    /// People who have just come to a diamond, whose size is a share of a full one.
    pub fn new(rules: BaseballRules, scale: f64, seed: u64) -> Self {
        let scale = if scale.is_finite() {
            scale.clamp(0.3, 1.0)
        } else {
            1.0
        };
        let mut game = Self {
            rules,
            base_m: FULL_BASE_M * scale,
            ball: Ball {
                at: (0.0, 0.0, 0.0),
                velocity: (0.0, 0.0, 0.0),
            },
            players: [BallPlayer {
                at: (0.0, 0.0),
                facing: (-1.0, 0.0),
                taken: false,
                swings_s: 0.0,
            }; BALL_PLAYERS],
            batting: [Batting::Waits; BATTERS],
            up: 0,
            strikes: 0,
            outs: 0,
            runs: 0,
            phase: BaseballPhase::Ready(PITCHES_EVERY_S),
            for_s: 0.0,
            swings_at_s: None,
            swung_off_s: None,
            holder: Some(0),
            held_s: 0.0,
            thrown_to: None,
            after: 0,
            missed: None,
            is_grounded: false,
            rng: SeededRng::new(seed),
        };
        game.batting[0] = Batting::Up;
        for number in 0..BALL_PLAYERS {
            game.players[number].at = game.place_of(number);
        }
        game
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Everyone there, those in the field first.
    pub fn players(&self) -> &[BallPlayer; BALL_PLAYERS] {
        &self.players
    }

    /// What those who bat are doing.
    pub fn batting(&self) -> &[Batting; BATTERS] {
        &self.batting
    }

    /// How the game stands.
    pub fn phase(&self) -> BaseballPhase {
        self.phase
    }

    /// The outs and the runs of this inning.
    pub fn counts(&self) -> (u32, u32) {
        (self.outs, self.runs)
    }

    /// How far it is from one base to the next, in metres.
    pub fn base_m(&self) -> f64 {
        self.base_m
    }

    /// Where a base is, 1 to 3, in metres towards second base and to the right. Any other
    /// number is the plate.
    pub fn base_at(&self, base: u8) -> (f64, f64) {
        let side = self.base_m * FRAC_1_SQRT_2;
        match base {
            1 => (side, side),
            2 => (side * 2.0, 0.0),
            3 => (side, -side),
            _ => (0.0, 0.0),
        }
    }

    /// Where somebody is to be now, if they do not run for the ball.
    pub fn place_of(&self, number: usize) -> (f64, f64) {
        if number < FIELDERS {
            let (ahead, right) = STANDS[number];
            return (ahead * self.base_m, right * self.base_m);
        }
        let batter = (number - FIELDERS) % BATTERS;
        match self.batting[batter] {
            Batting::Waits => WAITS_M[batter],
            Batting::Up => STANDS_IN_M,
            Batting::Runs(base) | Batting::On(base) => self.base_at(base),
        }
    }

    /// Whether somebody who bats may swing at what comes now.
    pub fn may_swing(&self, number: usize) -> bool {
        number == FIELDERS + self.up && self.phase == BaseballPhase::Pitched && !self.has_swung()
    }

    /// Whether it is the right moment to, give or take a tenth of a second.
    pub fn is_over_the_plate(&self) -> bool {
        self.phase == BaseballPhase::Pitched && (self.for_s - self.pitch_s()).abs() < 0.06
    }

    /// Whether whoever is up swung at this pitch. There is one swing to a pitch.
    fn has_swung(&self) -> bool {
        self.swung_off_s.is_some()
    }

    /// How long a pitch takes to the plate, in seconds.
    fn pitch_s(&self) -> f64 {
        // On a small diamond they throw more gently.
        let m_s = self.rules.pitch_m_s.max(1.0) * (0.45 + 0.55 * self.base_m / FULL_BASE_M);
        self.base_m * STANDS[0].0 / m_s
    }

    /// Goes on for `dt` seconds. `hands` are those of the four who bat who are played for from
    /// outside; the rest are played here. Gives what happened.
    pub fn step(&mut self, dt: f64, hands: &[Option<BatHand>; BATTERS]) -> Vec<BaseballEvent> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players[FIELDERS..].iter_mut().zip(hands) {
            player.taken = hand.is_some();
            if let Some(hand) = hand {
                player.at = hand.at;
                player.facing = hand.looks;
            }
        }
        for player in &mut self.players {
            player.swings_s = (player.swings_s - dt).max(0.0);
        }
        self.for_s += dt;
        self.everybody_goes(dt);
        match self.phase {
            BaseballPhase::Ready(left_s) => self.wait(left_s - dt, &mut events),
            BaseballPhase::Pitched => self.pitch(hands[self.up], &mut events),
            BaseballPhase::Hit => self.play(dt, &mut events),
        }
        self.reach_bases(&mut events);
        events
    }

    fn go(&mut self, number: usize, to: (f64, f64), m_s: f64, dt: f64) {
        let player = &mut self.players[number];
        if player.taken {
            return;
        }
        let (toward, long) = way(player.at, to);
        let step = (m_s * dt).min(long);
        player.at.0 += toward.0 * step;
        player.at.1 += toward.1 * step;
        let looks = if long > 0.25 {
            toward
        } else if number >= FIELDERS && self.batting[number - FIELDERS] == Batting::Up {
            // Side on to the pitcher.
            (0.35, 0.936_749_7)
        } else {
            way(player.at, (self.ball.at.0, self.ball.at.1)).0
        };
        if looks != (0.0, 0.0) {
            player.facing = looks;
        }
    }

    fn everybody_goes(&mut self, dt: f64) {
        let run_m_s = self.rules.run_m_s;
        let is_hit = self.phase == BaseballPhase::Hit;
        let ball = (self.ball.at.0, self.ball.at.1);
        for number in 0..BALL_PLAYERS {
            let chases = is_hit && self.holder.is_none() && self.thrown_to.is_none();
            if number < FIELDERS {
                let (to, m_s) = if chases && number == self.after {
                    (self.comes_down_at().unwrap_or(ball), run_m_s * 0.95)
                } else if let Some(base) = KEEPS_BASE.iter().position(|who| *who == number)
                    && is_hit
                {
                    (self.base_at(base as u8 + 1), run_m_s)
                } else if self.holder == Some(number) && is_hit {
                    (self.players[number].at, 0.0)
                } else {
                    (self.place_of(number), run_m_s * 0.6)
                };
                self.go(number, to, m_s, dt);
                continue;
            }
            let m_s = match self.batting[number - FIELDERS] {
                Batting::Runs(_) => run_m_s,
                Batting::On(_) => run_m_s * 0.6,
                Batting::Waits | Batting::Up => run_m_s * 0.55,
            };
            self.go(number, self.place_of(number), m_s, dt);
        }
    }

    /// Where a ball in the air can be caught, or one that rolls be met.
    fn comes_down_at(&self) -> Option<(f64, f64)> {
        if self.is_grounded {
            let (x, y, _) = self.ball.velocity;
            return Some((self.ball.at.0 + x * 0.5, self.ball.at.1 + y * 0.5));
        }
        self.lands().map(|(_, at)| at)
    }

    /// When and where a ball that was hit comes down to where it can be caught, in seconds and
    /// metres, through the air.
    fn lands(&self) -> Option<(f64, (f64, f64))> {
        let mut ball = self.ball;
        let dt = 0.05;
        for step in 0..200 {
            if ball.at.2 < 1.2 && ball.velocity.2 < 0.0 {
                return Some((f64::from(step) * dt, (ball.at.0, ball.at.1)));
            }
            fly(&mut ball, dt);
        }
        None
    }

    fn rest(&mut self, for_s: f64) {
        self.phase = BaseballPhase::Ready(for_s);
        self.for_s = 0.0;
        self.holder = Some(0);
        self.thrown_to = None;
        self.missed = None;
    }

    /// The pitcher has the ball and throws once everybody is where they belong.
    fn wait(&mut self, left_s: f64, events: &mut Vec<BaseballEvent>) {
        self.phase = BaseballPhase::Ready(left_s);
        let pitcher = self.players[0];
        self.ball.at = (
            pitcher.at.0 + pitcher.facing.0 * 0.3,
            pitcher.at.1 + pitcher.facing.1 * 0.3,
            1.2,
        );
        self.ball.velocity = (0.0, 0.0, 0.0);
        let batter = self.players[FIELDERS + self.up];
        let is_set = apart(pitcher.at, self.place_of(0)) < 0.5
            // Somebody from outside may take their time, but not for ever.
            && (apart(batter.at, STANDS_IN_M) < 2.0 || left_s < -12.0);
        if left_s > 0.0 || !is_set {
            return;
        }
        self.phase = BaseballPhase::Pitched;
        self.for_s = 0.0;
        self.swung_off_s = None;
        self.holder = None;
        let pitch_s = self.pitch_s();
        self.swings_at_s = (!batter.taken && self.rng.chance(self.rules.swings_at)).then(|| {
            let off_s = self.rules.swings_off_s;
            pitch_s + self.rng.range(-off_s, off_s)
        });
        events.push(BaseballEvent::Thrown);
    }

    /// The pitch flies, and whoever is up swings at it or does not.
    fn pitch(&mut self, hand: Option<BatHand>, events: &mut Vec<BaseballEvent>) {
        let pitch_s = self.pitch_s();
        let along = (self.for_s / pitch_s).min(1.25);
        let from = self.base_m * STANDS[0].0;
        let rise_m = G_M_S2 * 0.5 * pitch_s * pitch_s * along * (1.0 - along);
        let high_m = THROWN_FROM_M + (OVER_PLATE_M - THROWN_FROM_M) * along + rise_m;
        self.ball.at = (from * (1.0 - along), 0.0, high_m.max(0.1));
        let batter = FIELDERS + self.up;
        let asked = match hand {
            Some(hand) => hand.swings,
            None => self.swings_at_s.is_some_and(|at_s| self.for_s >= at_s),
        };
        if asked && !self.has_swung() {
            self.swings_at_s = None;
            self.players[batter].swings_s = SWINGS_FOR_S;
            let off_s = self.for_s - pitch_s;
            self.swung_off_s = Some(off_s);
            let is_near = apart(self.players[batter].at, STANDS_IN_M) < 2.2;
            if off_s.abs() < MEETS_WITHIN_S && is_near {
                self.hit(off_s / MEETS_WITHIN_S, events);
                return;
            }
        }
        if along >= 1.25 {
            events.push(BaseballEvent::Caught);
            self.strike(false, events);
        }
    }

    fn strike(&mut self, is_foul: bool, events: &mut Vec<BaseballEvent>) {
        // Nobody is out by a foul.
        if !is_foul || self.strikes < 2 {
            self.strikes += 1;
        }
        let by = self.up;
        events.push(BaseballEvent::Strike {
            by,
            strikes: self.strikes,
            is_foul,
            swung_off_s: self.swung_off_s,
        });
        if self.strikes >= 3 {
            self.out(by, false, events);
        }
        self.rest(PITCHES_EVERY_S);
        self.seat_next();
    }

    /// The bat meets the ball `off` of the way from the right moment to a miss, before it if
    /// less than 0.
    fn hit(&mut self, off: f64, events: &mut Vec<BaseballEvent>) {
        let by = self.up;
        events.push(BaseballEvent::Hit { by });
        // Too early goes to the left and too late to the right.
        let turned = off * 1.05 + self.rng.range(-0.25, 0.25);
        let full = 1.0 - 0.45 * off * off;
        let size = (self.base_m / FULL_BASE_M).sqrt();
        let m_s = self.rules.hit_m_s * full * size * self.rng.range(0.6, 1.0);
        let up = self.rng.range(-0.12, 0.75);
        let (sin, cos) = turned.sin_cos();
        let level_m_s = m_s * up.cos();
        self.ball.at = (0.3, 0.0, OVER_PLATE_M);
        self.ball.velocity = (cos * level_m_s, sin * level_m_s, up.sin() * m_s);
        if turned.abs() > std::f64::consts::FRAC_PI_4 {
            self.strike(true, events);
            return;
        }
        self.phase = BaseballPhase::Hit;
        self.for_s = 0.0;
        self.is_grounded = false;
        self.strikes = 0;
        self.holder = None;
        self.thrown_to = None;
        self.missed = None;
        self.send_runners();
        self.after = self.nearest_to_ball();
    }

    /// Whoever hit the ball runs to first base, and those on the bases before them run on.
    fn send_runners(&mut self) {
        self.batting[self.up] = Batting::Runs(1);
        for base in 1..=3 {
            let needs_room = self.batting.contains(&Batting::Runs(base));
            let on = (0..BATTERS).find(|number| self.batting[*number] == Batting::On(base));
            if let Some(number) = on.filter(|_| needs_room) {
                self.batting[number] = Batting::Runs(base + 1);
            }
        }
    }

    /// Who in the field gets to the ball first.
    fn nearest_to_ball(&self) -> usize {
        let ball = (self.ball.at.0, self.ball.at.1);
        let down = self.lands().filter(|_| !self.is_grounded);
        let to = down.map_or(ball, |(_, at)| at);
        let out = |number: &usize| Some(*number) != self.missed && *number != 1;
        (0..FIELDERS)
            .filter(out)
            .min_by(|a, b| {
                // One that rolls is met on its way.
                let away = |number: usize| {
                    let at = self.players[number].at;
                    let (toward, long) = way((0.0, 0.0), to);
                    let along = (at.0 * toward.0 + at.1 * toward.1).clamp(0.0, long * 1.4);
                    let meets = (toward.0 * along, toward.1 * along);
                    if down.is_some_and(|(in_s, _)| in_s > 0.9) {
                        apart(at, to)
                    } else {
                        apart(at, meets) + along * 0.25
                    }
                };
                away(*a).total_cmp(&away(*b))
            })
            .unwrap_or(0)
    }

    /// One tick of a ball in play.
    fn play(&mut self, dt: f64, events: &mut Vec<BaseballEvent>) {
        if let Some(holder) = self.holder {
            self.held_s += dt;
            let at = self.players[holder].at;
            self.ball.at = (at.0, at.1, 1.3);
            self.throw(holder, events);
        } else if let Some(base) = self.thrown_to {
            self.throw_flies(base, dt, events);
        } else {
            fly(&mut self.ball, dt);
            if self.ball.at.2 <= self.rules.ball_m {
                self.bounce(dt, events);
            }
            let far_m = self.ball.at.0.hypot(self.ball.at.1);
            if !self.is_grounded && far_m > self.base_m * OVER_THE_FENCE {
                events.push(BaseballEvent::HomeRun { by: self.up });
                self.everybody_scores(events);
                return;
            }
            self.field(events);
        }
        let is_over = self.for_s > PLAYED_FOR_S;
        let nobody_runs = !self
            .batting
            .iter()
            .any(|doing| matches!(doing, Batting::Runs(_)));
        if self.phase == BaseballPhase::Hit && (is_over || nobody_runs && self.holder.is_some()) {
            self.end_of_play();
        }
    }

    fn end_of_play(&mut self) {
        // Whoever is still on their way is taken to have got there, but for the plate.
        for number in 0..BATTERS {
            if let Batting::Runs(base) = self.batting[number] {
                self.batting[number] = match base {
                    1..=3 if !self.batting.contains(&Batting::On(base)) => Batting::On(base),
                    _ => Batting::Waits,
                };
            }
        }
        self.rest(RESTS_S + PITCHES_EVERY_S * 0.5);
        self.seat_next();
    }

    fn bounce(&mut self, dt: f64, events: &mut Vec<BaseballEvent>) {
        self.is_grounded = true;
        self.ball.at.2 = self.rules.ball_m;
        let (x, y, z) = self.ball.velocity;
        if z < -1.2 {
            let (up, on) = BOUNCE_KEEPS;
            self.ball.velocity = (x * on, y * on, -z * up);
            events.push(BaseballEvent::Bounced { m_s: -z });
            return;
        }
        let m_s = x.hypot(y);
        let slower = (m_s - (m_s * ROLL_SLOWS.0 + ROLL_SLOWS.1) * dt).max(0.0);
        let keeps = if m_s > 1e-6 { slower / m_s } else { 0.0 };
        self.ball.velocity = (x * keeps, y * keeps, 0.0);
    }

    /// Whoever runs after the ball has it, or misses it.
    fn field(&mut self, events: &mut Vec<BaseballEvent>) {
        let fielder = self.after;
        let at = self.ball.at;
        let (reach_m, high_m) = CATCHES_M;
        if apart(self.players[fielder].at, (at.0, at.1)) > reach_m || at.2 > high_m {
            return;
        }
        let fast = self.ball.velocity.0.hypot(self.ball.velocity.1);
        let holds = if fast < 6.0 { 1.0 } else { self.rules.catches };
        if !self.rng.chance(holds) {
            self.missed = Some(fielder);
            self.after = self.nearest_to_ball();
            return;
        }
        self.holder = Some(fielder);
        self.held_s = 0.0;
        events.push(BaseballEvent::Caught);
        if !self.is_grounded {
            let by = self.up;
            // Everybody goes back to the base they came from.
            for (number, batting) in self.batting.iter_mut().enumerate() {
                if let Batting::Runs(base) = *batting
                    && number != by
                {
                    *batting = Batting::On(base.saturating_sub(1).max(1));
                }
            }
            self.out(by, true, events);
            self.rest(RESTS_S + PITCHES_EVERY_S * 0.5);
            self.seat_next();
        }
    }

    /// Whoever has the ball steps on a base or throws to where a runner comes last.
    fn throw(&mut self, holder: usize, events: &mut Vec<BaseballEvent>) {
        // Who is farthest from the base they run to is the one to have out.
        let runs = (0..BATTERS).filter_map(|number| match self.batting[number] {
            Batting::Runs(base) => {
                let left_m = apart(self.players[FIELDERS + number].at, self.base_at(base));
                Some((left_m, number, base))
            }
            _ => None,
        });
        let Some((_, number, base)) = runs.max_by(|a, b| a.0.total_cmp(&b.0)) else {
            return;
        };
        if apart(self.players[holder].at, self.base_at(base)) < ON_BASE_M * 1.3 {
            self.out(number, false, events);
            return;
        }
        if self.held_s < THROWS_AFTER_S {
            return;
        }
        self.holder = None;
        self.thrown_to = Some(base);
        events.push(BaseballEvent::Thrown);
    }

    fn throw_flies(&mut self, base: u8, dt: f64, events: &mut Vec<BaseballEvent>) {
        let keeper = KEEPS_BASE[(base as usize).clamp(1, 4) - 1];
        let to = self.players[keeper].at;
        let (toward, left_m) = way((self.ball.at.0, self.ball.at.1), to);
        let step_m = self.rules.throw_m_s.max(1.0) * dt;
        if left_m <= step_m + 0.4 {
            self.thrown_to = None;
            self.holder = Some(keeper);
            self.held_s = 0.0;
            events.push(BaseballEvent::Caught);
            return;
        }
        // Over a long way it goes in an arc.
        let high_m = 1.4 + (left_m / 30.0).min(1.0) * 1.6;
        self.ball.at = (
            self.ball.at.0 + toward.0 * step_m,
            self.ball.at.1 + toward.1 * step_m,
            self.ball.at.2 + (high_m - self.ball.at.2) * (dt * 4.0).min(1.0),
        );
    }

    /// Those who run come to their bases, and go on while the ball is far off.
    fn reach_bases(&mut self, events: &mut Vec<BaseballEvent>) {
        for number in 0..BATTERS {
            let Batting::Runs(base) = self.batting[number] else {
                continue;
            };
            let player = self.players[FIELDERS + number];
            if apart(player.at, self.base_at(base)) > ON_BASE_M {
                continue;
            }
            if base >= 4 {
                self.batting[number] = Batting::Waits;
                self.runs += 1;
                events.push(BaseballEvent::Run {
                    by: number,
                    runs: self.runs,
                });
                continue;
            }
            let next = self.base_at(base + 1);
            let ball_m = apart((self.ball.at.0, self.ball.at.1), next);
            let is_loose = self.holder.is_none() && self.thrown_to.is_none();
            let goes_on = self.phase == BaseballPhase::Hit
                && is_loose
                && ball_m > self.base_m * 1.15
                && !self.batting.contains(&Batting::On(base + 1))
                && !self.batting.contains(&Batting::Runs(base + 1));
            self.batting[number] = if goes_on {
                Batting::Runs(base + 1)
            } else {
                Batting::On(base)
            };
        }
    }

    fn everybody_scores(&mut self, events: &mut Vec<BaseballEvent>) {
        for number in 0..BATTERS {
            if matches!(self.batting[number], Batting::Runs(_) | Batting::On(_)) {
                self.batting[number] = Batting::Waits;
                self.runs += 1;
                events.push(BaseballEvent::Run {
                    by: number,
                    runs: self.runs,
                });
            }
        }
        self.rest(RESTS_S + PITCHES_EVERY_S);
        self.seat_next();
    }

    fn out(&mut self, by: usize, is_caught: bool, events: &mut Vec<BaseballEvent>) {
        self.batting[by] = Batting::Waits;
        self.outs += 1;
        events.push(BaseballEvent::Out {
            by,
            outs: self.outs,
            is_caught,
        });
        if self.outs < 3 {
            return;
        }
        events.push(BaseballEvent::Inning { runs: self.runs });
        self.outs = 0;
        self.runs = 0;
        self.batting = [Batting::Waits; BATTERS];
        self.rest(RESTS_S + PITCHES_EVERY_S);
        self.seat_next();
    }

    /// Has the next one come up to bat, if nobody is.
    fn seat_next(&mut self) {
        if self.batting[self.up] == Batting::Up || self.batting.contains(&Batting::Up) {
            return;
        }
        self.strikes = 0;
        // The one after the last, or whoever is free: three may be on the bases.
        let next = (1..=BATTERS)
            .map(|step| (self.up + step) % BATTERS)
            .find(|number| self.batting[*number] == Batting::Waits);
        if let Some(next) = next {
            self.up = next;
            self.batting[next] = Batting::Up;
        }
    }
}

/// Moves a ball through the air.
fn fly(ball: &mut Ball, dt: f64) {
    let (x, y, z) = ball.velocity;
    let m_s = (x * x + y * y + z * z).sqrt();
    let keeps = (1.0 - AIR_A_METRE * m_s * dt).max(0.0);
    ball.at = (
        ball.at.0 + x * dt,
        ball.at.1 + y * dt,
        ball.at.2 + z * dt - 0.5 * G_M_S2 * dt * dt,
    );
    ball.velocity = (x * keeps, y * keeps, z * keeps - G_M_S2 * dt);
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn people_hit_run_score_and_are_out_on_a_diamond_of_any_size() {
        for (scale, seed) in [(1.0, 3), (0.667, 4), (0.4, 5)] {
            let mut game = Baseball::new(BaseballRules::default(), scale, seed);
            let (mut hits, mut strikes, mut caught, mut outs) = (0, 0, 0, 0);
            let (mut runs, mut innings, mut home_runs) = (0, 0, 0);
            let (mut thrown, mut held, mut bounces) = (0, 0, 0);
            let mut since_pitch_s = 0.0_f64;
            let mut up = [0; BATTERS];
            for _ in 0..(60 * 60 * 60) {
                for event in game.step(DT, &[None; BATTERS]) {
                    match event {
                        BaseballEvent::Hit { by } => {
                            hits += 1;
                            up[by] += 1;
                        }
                        BaseballEvent::Strike { strikes: count, .. } => {
                            assert!(count <= 3);
                            strikes += 1;
                        }
                        BaseballEvent::Out { is_caught, .. } => {
                            outs += 1;
                            caught += u32::from(is_caught);
                        }
                        BaseballEvent::Run { .. } => runs += 1,
                        BaseballEvent::Inning { .. } => innings += 1,
                        BaseballEvent::HomeRun { .. } => home_runs += 1,
                        BaseballEvent::Thrown => thrown += 1,
                        BaseballEvent::Caught => held += 1,
                        BaseballEvent::Bounced { m_s } => {
                            assert!((1.0..40.0).contains(&m_s), "{m_s}");
                            bounces += 1;
                        }
                    }
                }
                let ups = game.batting().iter().filter(|it| **it == Batting::Up);
                assert!(ups.count() <= 1);
                since_pitch_s = if game.phase() == BaseballPhase::Pitched {
                    0.0
                } else {
                    since_pitch_s + DT
                };
                assert!(since_pitch_s < 60.0, "nobody pitches: {:?}", game.phase());
                let at = game.ball().at;
                let far_m = at.0.hypot(at.1);
                assert!((0.0..60.0).contains(&at.2) && far_m < 160.0, "{at:?}");
                for player in game.players() {
                    let long = player.facing.0.hypot(player.facing.1);
                    assert!((long - 1.0).abs() < 1e-3, "{player:?}");
                    assert!(player.at.0.hypot(player.at.1) < game.base_m() * 5.0 + 12.0);
                }
            }
            let told = format!(
                "{scale}: {hits} hits, {strikes} strikes, {outs} out, {caught} caught, \
                 {runs} runs, {home_runs} home, {innings} innings, {up:?}"
            );
            assert!(hits > 60 && strikes > 60 && innings > 10, "{told}");
            // What is thrown is held or hit.
            assert!(held > 100 && bounces > 20, "{held}, {bounces}");
            assert!(held + hits >= thrown - 1, "{held}, {hits} of {thrown}");
            assert!(caught > 5 && outs > caught + 20 && runs > 10, "{told}");
            assert!(home_runs * 4 < hits, "{told}");
            assert!(up.iter().all(|count| *count > 8), "{told}");
        }
    }

    #[test]
    fn whoever_swings_at_the_right_moment_hits_and_has_to_run_themselves() {
        let mut game = Baseball::new(BaseballRules::default(), 0.667, 7);
        let mut at = game.place_of(FIELDERS);
        let (mut hits, mut missed, mut runs) = (0, 0, 0);
        for _ in 0..(60 * 60 * 20) {
            let to = game.place_of(FIELDERS);
            let (toward, long) = way(at, to);
            let step = (6.5 * DT).min(long);
            at = (at.0 + toward.0 * step, at.1 + toward.1 * step);
            let mut hands = [None; BATTERS];
            hands[0] = Some(BatHand {
                at,
                looks: (1.0, 0.0),
                swings: game.may_swing(FIELDERS) && game.is_over_the_plate(),
            });
            for event in game.step(DT, &hands) {
                match event {
                    BaseballEvent::Hit { by: 0 } => hits += 1,
                    BaseballEvent::Strike {
                        by: 0,
                        is_foul: false,
                        ..
                    } => missed += 1,
                    BaseballEvent::Run { by: 0, .. } => runs += 1,
                    _ => {}
                }
            }
        }
        let told = format!("{hits} hits, {missed} missed, {runs} runs");
        assert!(hits > 10 && missed == 0 && runs > 0, "{told}");
    }

    #[test]
    fn who_swings_as_soon_as_it_is_thrown_is_told_that_it_was_too_early() {
        let mut game = Baseball::new(BaseballRules::default(), 0.667, 2);
        for _ in 0..(60 * 60) {
            let mut hands = [None; BATTERS];
            hands[0] = Some(BatHand {
                at: game.place_of(FIELDERS),
                looks: (1.0, 0.0),
                swings: game.may_swing(FIELDERS),
            });
            for event in game.step(DT, &hands) {
                if let BaseballEvent::Strike {
                    by: 0, swung_off_s, ..
                } = event
                {
                    assert!(
                        swung_off_s.is_some_and(|off_s| off_s < 0.0),
                        "{swung_off_s:?}"
                    );
                    return;
                }
            }
        }
        panic!("nobody swung");
    }

    #[test]
    fn who_never_swings_is_out_after_three() {
        let mut game = Baseball::new(BaseballRules::default(), 0.667, 2);
        let mut counts = Vec::new();
        for _ in 0..(60 * 60) {
            let mut hands = [None; BATTERS];
            hands[0] = Some(BatHand {
                at: game.place_of(FIELDERS),
                looks: (1.0, 0.0),
                swings: false,
            });
            for event in game.step(DT, &hands) {
                match event {
                    BaseballEvent::Strike { by: 0, strikes, .. } => counts.push(strikes),
                    BaseballEvent::Out { by: 0, .. } => {
                        assert_eq!(counts, [1, 2, 3]);
                        return;
                    }
                    _ => {}
                }
            }
        }
        panic!("never out: {counts:?}");
    }
}
