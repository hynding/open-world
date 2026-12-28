//! Beach volleyball, two a side.
//!
//! The court lies along X with the net at zero and the sidelines at half
//! the width on either side; Z is up from the sand at the middle. All of it
//! is in metres. The ball flies freely under gravity between touches, so
//! that anyone can work out where it will come down, and a touch chooses
//! how it leaves.
//!
//! Four places are always filled. Whoever the caller does not play for is
//! played here: they run to where the ball will come down, pass it up
//! towards the net, set it and send it over, and now and then miss.

use ow_math::SeededRng;
use ow_rules::rule_struct;

/// The pull of gravity, in metres per second squared.
pub(crate) const G_M_S2: f64 = 9.806_65;
/// How many people are on the court.
pub const PLAYERS: usize = 4;
/// The most touches a side has before the ball must be over.
const TOUCHES: u8 = 3;
/// How far over the net a ball is sent to be sure of it, in metres.
const CLEAR_M: f64 = 0.3;
/// The same for a ball struck hard, in metres.
const CLEAR_HARD_M: f64 = 0.15;
/// The fastest a ball is struck over the ground, in metres per second.
const STRUCK_M_S: f64 = 20.0;
/// How high above the hands a pass or a set goes, in metres.
const PASS_UP_M: f64 = 3.0;
/// How far from the net a pass is meant to come down, in metres.
const PASS_TO_M: f64 = 1.8;
/// The height a ball coming down is met at with the forearms, in metres.
const BUMP_AT_M: f64 = 0.9;
/// The height a ball is hit over from by someone jumping, in metres.
const SPIKE_AT_M: f64 = 3.0;
/// The height a server lets go of the ball at, in metres.
const SERVE_AT_M: f64 = 2.0;
/// The height of the ball in the hands of whoever is about to serve, in
/// metres.
const HELD_AT_M: f64 = 1.2;
/// How far behind the end line a server stands, in metres.
const SERVE_BACK_M: f64 = 0.6;
/// How far from the sidelines and the end line a shot is aimed, in metres.
const AIM_IN_M: f64 = 1.2;
/// The share of its speed a ball keeps off the net.
const NET_KEEPS: f64 = 0.12;
/// How long someone who has asked to hit goes on trying, in seconds.
const TRIES_FOR_S: f64 = 0.4;
/// How long the ball is left alone after a touch, in seconds.
const TOUCH_GAP_S: f64 = 0.25;

rule_struct! {
    /// The court and the rules of beach volleyball, and how well those who
    /// are always there play it.
    pub struct VolleyballRules under "volleyball" {
        /// 1 has people playing; 0 leaves the courts empty.
        enabled: 1.0,
        /// The share of the courts of the map that are in use at any time of the day. Those a
        /// world names itself always are.
        in_use_share: 0.5,
        /// The length of the court, in metres.
        long_m: 16.0,
        /// The width of the court, in metres.
        wide_m: 8.0,
        /// The height of the top of the net, in metres.
        net_m: 2.43,
        /// The radius of the ball, in metres.
        ball_m: 0.105,
        /// How many points win a set. A side must be two ahead.
        points: 11.0,
        /// How long the ball lies after a point, in seconds.
        pause_s: 2.5,
        /// How long someone takes over a serve, in seconds.
        serve_s: 2.0,
        /// How fast the locals run in the sand, in metres per second.
        run_m_s: 4.2,
        /// How far from their body someone can play the ball, in metres.
        reach_m: 1.0,
        /// How far out the locals' shots come down, at most, off a ball that
        /// comes to them slowly, in metres.
        error_m: 1.1,
        /// A ball coming this much faster throws their next shot out by as
        /// much again, in metres per second.
        hurries_m_s: 5.0,
        /// How long they take to see where a ball is going, in seconds.
        react_s: 0.45,
        /// How near the middle of a court someone must be to join in, in
        /// metres.
        join_m: 12.0,
    }
}

/// One of the two sides of the net.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Side {
    /// The side where X is negative.
    Near,
    /// The side where X is positive.
    Far,
}

impl Side {
    /// The side that player number `player` is on: the first two are near.
    pub fn of(player: usize) -> Self {
        if player < PLAYERS / 2 {
            Self::Near
        } else {
            Self::Far
        }
    }

    /// The other side.
    pub fn other(self) -> Self {
        match self {
            Self::Near => Self::Far,
            Self::Far => Self::Near,
        }
    }

    /// Which way X runs from the net into this side: -1 or 1.
    pub fn sign(self) -> f64 {
        match self {
            Self::Near => -1.0,
            Self::Far => 1.0,
        }
    }

    pub(crate) fn at(x: f64) -> Self {
        if x < 0.0 { Self::Near } else { Self::Far }
    }

    pub(crate) fn index(self) -> usize {
        match self {
            Self::Near => 0,
            Self::Far => 1,
        }
    }
}

/// A ball in the air: along the court, across it and up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Ball {
    /// Where its middle is, in metres.
    pub at: (f64, f64, f64),
    /// How it moves, in metres per second.
    pub velocity: (f64, f64, f64),
}

impl Ball {
    /// How long until it is `height_m` up on its way down, in seconds, and
    /// where it then is along and across the court. `None` if it never
    /// gets that high again.
    pub fn down_at(&self, height_m: f64) -> Option<(f64, (f64, f64))> {
        let (x, y, z) = self.at;
        let (vx, vy, vz) = self.velocity;
        let under = vz * vz + 2.0 * G_M_S2 * (z - height_m);
        if under < 0.0 {
            return None;
        }
        let t = (vz + under.sqrt()) / G_M_S2;
        (t >= 0.0).then_some((t, (x + vx * t, y + vy * t)))
    }

    /// Sends it from where it is to come down at `to`, `down_m` up, by way
    /// of a highest point `peak_m` up.
    pub(crate) fn send(&mut self, to: (f64, f64), down_m: f64, peak_m: f64) {
        let peak_m = peak_m.max(self.at.2 + 0.01).max(down_m + 0.01);
        let up = (2.0 * G_M_S2 * (peak_m - self.at.2)).sqrt();
        let t = up / G_M_S2 + (2.0 * (peak_m - down_m) / G_M_S2).sqrt();
        self.velocity = ((to.0 - self.at.0) / t, (to.1 - self.at.1) / t, up);
    }

    /// How high it is as it crosses the net, in metres, if it will.
    fn over_net_m(&self) -> Option<f64> {
        let (x, _, z) = self.at;
        let (vx, _, vz) = self.velocity;
        let t = -x / vx;
        (t.is_finite() && t > 0.0).then_some(z + vz * t - 0.5 * G_M_S2 * t * t)
    }

    /// Sends it over the net to come down on the sand at `to`, as flat and
    /// as fast as clears a net `net_m` high, or at least `loft_m` over the
    /// hands.
    fn send_over(&mut self, to: (f64, f64), net_m: f64, loft_m: f64) {
        let mut peak_m = self.at.2 + loft_m.max(0.02);
        for _ in 0..60 {
            self.send(to, 0.0, peak_m);
            if self
                .over_net_m()
                .is_none_or(|height| height > net_m + CLEAR_M)
            {
                break;
            }
            peak_m += 0.15;
        }
    }
}

impl Ball {
    /// Strikes it over the net to come down on the sand at `to` as fast as
    /// clears a net `net_m` high, downward if need be.
    fn strike(&mut self, to: (f64, f64), net_m: f64) {
        let (x, y, z) = self.at;
        let mut t = apart((x, y), to) / STRUCK_M_S;
        for _ in 0..60 {
            let up = (0.5 * G_M_S2 * t * t - z) / t.max(1e-3);
            self.velocity = ((to.0 - x) / t.max(1e-3), (to.1 - y) / t.max(1e-3), up);
            if self
                .over_net_m()
                .is_none_or(|height| height > net_m + CLEAR_HARD_M)
            {
                break;
            }
            t += 0.03;
        }
    }
}

/// What a player asks of the ball.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hit {
    /// Up towards a place on their own side, for whoever is next.
    Pass,
    /// Over the net, to come down at a place along and across the court, in
    /// metres.
    Over {
        /// Where, along and across the court, in metres.
        to: (f64, f64),
        /// Whether they jump and strike it hard. Only a ball that is high
        /// can be.
        hard: bool,
    },
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hand {
    /// Where they stand, along and across the court, in metres.
    pub at: (f64, f64),
    /// What they have just asked for, if anything.
    pub hit: Option<Hit>,
}

/// Someone on the court.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Player {
    /// Where they stand, along and across the court, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector along and across the court.
    pub facing: (f64, f64),
    /// How high they have jumped, in metres.
    pub up_m: f64,
    /// Whether they are played for from outside.
    pub taken: bool,
    /// What they are trying to do with the ball, and for how much longer
    /// in seconds.
    trying: Option<(Hit, f64)>,
}

/// Where a match stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Someone has the ball and is about to serve.
    Serving {
        /// Which player.
        by: usize,
        /// How long until a local serves, in seconds.
        left_s: f64,
    },
    /// The ball is in play.
    Rally,
    /// A point is over and the ball lies where it fell.
    Over {
        /// How long until the next serve, in seconds.
        left_s: f64,
    },
}

/// What ended a rally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The ball came down inside the lines.
    In,
    /// The ball came down outside them.
    Out,
    /// The ball met the net and came down on the side that hit it.
    Net,
    /// A side touched it four times.
    FourTouches,
    /// Someone touched it twice running.
    Twice,
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// The ball was served.
    Served {
        /// Who served.
        by: usize,
    },
    /// The ball was played.
    Touched {
        /// Who played it.
        by: usize,
        /// Whether they struck it hard.
        hard: bool,
    },
    /// A side won a point.
    Point {
        /// Which side.
        to: Side,
        /// How.
        fault: Fault,
    },
    /// A side won the set. The score starts again.
    Won {
        /// Which side.
        side: Side,
        /// The score, near side first.
        score: [u32; 2],
    },
}

/// A match going on.
#[derive(Debug, Clone)]
pub struct Volleyball {
    rules: VolleyballRules,
    ball: Ball,
    players: [Player; PLAYERS],
    phase: Phase,
    score: [u32; 2],
    /// The touches the side playing the ball has had, and who had the last.
    touches: u8,
    last: Option<usize>,
    /// Whether the ball has met the net since the last touch.
    netted: bool,
    since_touch_s: f64,
    /// Who serves next on each side, and which side has the serve.
    next: [usize; 2],
    serving: Side,
    /// Where the local about to play the ball has settled on sending it.
    rng: SeededRng,
}

pub(crate) fn apart(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Volleyball {
    /// A match about to start.
    pub fn new(rules: VolleyballRules, seed: u64) -> Self {
        let mut game = Self {
            rules,
            ball: Ball::default(),
            players: [Player {
                at: (0.0, 0.0),
                facing: (1.0, 0.0),
                up_m: 0.0,
                taken: false,
                trying: None,
            }; PLAYERS],
            phase: Phase::Over { left_s: 0.0 },
            score: [0, 0],
            touches: 0,
            last: None,
            netted: false,
            since_touch_s: 0.0,
            next: [0, PLAYERS / 2],
            serving: Side::Near,
            rng: SeededRng::new(seed),
        };
        for number in 0..PLAYERS {
            let home = game.home(number);
            game.players[number].at = home;
            game.players[number].facing = (-Side::of(number).sign(), 0.0);
        }
        game.ready();
        game
    }

    /// The rules it is played by.
    pub fn rules(&self) -> &VolleyballRules {
        &self.rules
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Everyone on the court, the near side first.
    pub fn players(&self) -> &[Player; PLAYERS] {
        &self.players
    }

    /// Where the match stands.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// The points of the near and the far side.
    pub fn score(&self) -> [u32; 2] {
        self.score
    }

    /// How many touches the side playing the ball has had.
    pub fn touches(&self) -> u8 {
        self.touches
    }

    /// Whether player `number` may play the ball now: it is on their side,
    /// and they were not the last to touch it.
    pub fn may_touch(&self, number: usize) -> bool {
        match self.phase {
            Phase::Serving { by, .. } => by == number,
            Phase::Rally => {
                self.last != Some(number)
                    && self.touches < TOUCHES
                    && Side::at(self.ball.at.0) == Side::of(number)
            }
            Phase::Over { .. } => false,
        }
    }

    /// Where player `number` waits for the ball, along and across the
    /// court, in metres.
    pub fn home(&self, number: usize) -> (f64, f64) {
        let across = if number.is_multiple_of(2) { -1.0 } else { 1.0 };
        (
            Side::of(number).sign() * self.rules.long_m * 0.28,
            across * self.rules.wide_m * 0.25,
        )
    }

    /// Where someone on the far side of the net from `side` might aim, a
    /// share of the way back and across, each -1 to 1.
    pub fn aim(&self, from: Side, back: f64, across: f64) -> (f64, f64) {
        let (long, wide) = (self.rules.long_m * 0.5, self.rules.wide_m * 0.5);
        let deep =
            AIM_IN_M + 1.0 + (long - 2.0 * AIM_IN_M - 1.0) * (back.clamp(-1.0, 1.0) + 1.0) * 0.5;
        (
            from.other().sign() * deep,
            across.clamp(-1.0, 1.0) * (wide - AIM_IN_M),
        )
    }

    /// Puts the ball in the hands of the next to serve.
    fn ready(&mut self) {
        let side = self.serving.index();
        let by = self.next[side];
        self.next[side] = side * 2 + (by + 1) % 2;
        self.phase = Phase::Serving {
            by,
            left_s: self.rules.serve_s.max(0.0),
        };
        self.touches = 0;
        self.last = None;
        self.netted = false;
        for player in &mut self.players {
            player.trying = None;
        }
    }

    fn serve_spot(&self, number: usize) -> (f64, f64) {
        (
            Side::of(number).sign() * (self.rules.long_m * 0.5 + SERVE_BACK_M),
            self.home(number).1,
        )
    }

    /// Goes on for `dt` seconds. `hands` are those played for from outside,
    /// by their number; the rest are played here. Gives what happened.
    pub fn step(&mut self, dt: f64, hands: &[Option<Hand>; PLAYERS]) -> Vec<Event> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players.iter_mut().zip(hands) {
            player.taken = hand.is_some();
            player.trying = player
                .trying
                .and_then(|(hit, left_s)| (left_s > dt).then_some((hit, left_s - dt)));
            if let Some(hand) = hand {
                player.at = hand.at;
                player.up_m = 0.0;
                if let Some(hit) = hand.hit {
                    player.trying = Some((hit, TRIES_FOR_S));
                }
            }
        }
        match self.phase {
            Phase::Serving { by, left_s } => self.serve(by, left_s, dt, &mut events),
            Phase::Rally => {
                self.since_touch_s += dt;
                self.run(dt);
                self.touch(&mut events);
                self.fly(dt, &mut events);
            }
            Phase::Over { left_s } => {
                self.settle(dt);
                if left_s > dt {
                    self.phase = Phase::Over {
                        left_s: left_s - dt,
                    };
                } else {
                    self.ready();
                }
            }
        }
        events
    }

    /// Moves player `number` towards a place, if they are played here.
    /// Gives how far they still are from it, in metres.
    fn go(&mut self, number: usize, to: (f64, f64), dt: f64) -> f64 {
        let step_m = self.rules.run_m_s.max(0.0) * dt;
        let ball = (self.ball.at.0, self.ball.at.1);
        let player = &mut self.players[number];
        let away = apart(player.at, to);
        if player.taken {
            return away;
        }
        let toward = |to: (f64, f64), from: (f64, f64)| {
            let length = apart(to, from);
            (length > 1e-6).then(|| ((to.0 - from.0) / length, (to.1 - from.1) / length))
        };
        if away <= step_m {
            player.at = to;
            if let Some(facing) = toward(ball, player.at) {
                player.facing = facing;
            }
            return 0.0;
        }
        if let Some(facing) = toward(to, player.at) {
            player.at.0 += facing.0 * step_m;
            player.at.1 += facing.1 * step_m;
            player.facing = facing;
        }
        away - step_m
    }

    /// Everyone goes back to where they wait.
    fn settle(&mut self, dt: f64) {
        for number in 0..PLAYERS {
            self.players[number].up_m = 0.0;
            let home = self.home(number);
            self.go(number, home, dt);
        }
    }

    fn serve(&mut self, by: usize, left_s: f64, dt: f64, events: &mut Vec<Event>) {
        for number in (0..PLAYERS).filter(|number| *number != by) {
            let home = self.home(number);
            self.go(number, home, dt);
        }
        let spot = self.serve_spot(by);
        let there = self.go(by, spot, dt) < 0.1;
        let side = Side::of(by);
        let player = self.players[by];
        self.ball = Ball {
            at: (player.at.0 - side.sign() * 0.35, player.at.1, HELD_AT_M),
            velocity: (0.0, 0.0, 0.0),
        };
        let left_s = (left_s - dt).max(0.0);
        self.phase = Phase::Serving { by, left_s };
        let to = if player.taken {
            // Whoever is played for serves when they ask to, from anywhere
            // on their side.
            match player.trying {
                Some((Hit::Over { to, .. }, _)) => Some(to),
                Some((Hit::Pass, _)) => Some(self.aim(side, 0.0, 0.0)),
                None => None,
            }
        } else if there && left_s <= 0.0 {
            let (back, across) = (self.rng.range(-0.2, 0.9), self.rng.range(-0.9, 0.9));
            let to = self.aim(side, back, across);
            Some(self.astray(to))
        } else {
            None
        };
        if let Some(to) = to {
            self.ball.at.2 = SERVE_AT_M;
            self.ball.send_over(to, self.rules.net_m, 1.2);
            self.touches = 0;
            self.last = Some(by);
            self.netted = false;
            self.since_touch_s = 0.0;
            self.players[by].trying = None;
            self.phase = Phase::Rally;
            events.push(Event::Served { by });
        }
    }

    /// Where a local's shot meant for `to` really comes down.
    fn astray(&mut self, to: (f64, f64)) -> (f64, f64) {
        let (vx, vy, vz) = self.ball.velocity;
        let came_m_s = vx.hypot(vy).hypot(vz);
        let hurried = 1.0 + came_m_s / self.rules.hurries_m_s.max(0.1);
        let most = self.rules.error_m.max(0.0) * hurried;
        let mut off = || self.rng.range(-most, most) * self.rng.next_f64();
        (to.0 + off(), to.1 + off())
    }

    /// Which local on the ball's side goes for it, where to, and at what
    /// height they mean to play it.
    fn taker(&self) -> Option<(usize, (f64, f64), f64)> {
        let (_, sand) = self.ball.down_at(self.rules.ball_m)?;
        let side = Side::at(sand.0);
        let playing = self.last.map(Side::of) == Some(side) && self.touches > 0;
        if playing && self.touches >= TOUCHES {
            return None;
        }
        // A ball clearly on its way out is let go, unless this side sent it
        // there.
        let (long, wide) = (self.rules.long_m * 0.5, self.rules.wide_m * 0.5);
        let out = sand.0.abs() > long + 0.3 || sand.1.abs() > wide + 0.3;
        if out && !playing {
            return None;
        }
        // Where it passes a height on its way down, or where it is once it
        // has.
        let here = (self.ball.at.0, self.ball.at.1);
        let falling = self.ball.velocity.2 < 0.0;
        let passes = |height_m: f64| {
            if falling && self.ball.at.2 <= height_m {
                return Some(here);
            }
            self.ball.down_at(height_m).map(|(_, at)| at)
        };
        // The third touch, or a set close to the net, is struck from high.
        let near_net = |at: (f64, f64)| at.0.abs() < 4.0;
        let high =
            passes(SPIKE_AT_M).filter(|at| playing && self.touches + 1 == TOUCHES && near_net(*at));
        let (at, height_m) = match high {
            Some(at) => (at, SPIKE_AT_M),
            None => (passes(BUMP_AT_M)?, BUMP_AT_M),
        };
        (0..PLAYERS)
            .filter(|number| Side::of(*number) == side && self.last != Some(*number))
            .min_by(|a, b| {
                apart(self.players[*a].at, at).total_cmp(&apart(self.players[*b].at, at))
            })
            .map(|number| (number, at, height_m))
    }

    /// Moves the locals: one goes for the ball, the others cover.
    fn run(&mut self, dt: f64) {
        let seen = self.since_touch_s >= self.rules.react_s;
        let taker = self.taker().filter(|_| seen);
        for number in 0..PLAYERS {
            let side = Side::of(number);
            let to = match taker {
                Some((by, at, height_m)) if by == number => {
                    // Up for the ball just before it comes.
                    let soon = self.ball.down_at(height_m).is_some_and(|(t, _)| t < 0.25);
                    self.players[number].up_m = if height_m == SPIKE_AT_M && soon {
                        0.5
                    } else {
                        0.0
                    };
                    // A step behind it, facing the net.
                    (at.0 + side.sign() * 0.3, at.1)
                }
                Some((by, ..)) if Side::of(by) == side => {
                    self.players[number].up_m = 0.0;
                    // Up to the net for the pass that comes next.
                    (side.sign() * (PASS_TO_M + 0.6), self.home(number).1 * 0.6)
                }
                _ => {
                    self.players[number].up_m = 0.0;
                    self.home(number)
                }
            };
            self.go(number, to, dt);
        }
    }

    /// Whether player `number` can reach the ball.
    fn reaches(&self, number: usize) -> bool {
        let player = &self.players[number];
        // Someone played for from outside is given a little more: they see
        // the ball a moment late and cannot lean.
        let reach_m = self.rules.reach_m * if player.taken { 1.6 } else { 1.0 };
        let top_m = if player.taken {
            SPIKE_AT_M + 0.3
        } else {
            SPIKE_AT_M + 0.1
        };
        apart(player.at, (self.ball.at.0, self.ball.at.1)) <= reach_m && self.ball.at.2 <= top_m
    }

    /// Lets whoever has the ball in reach and means to play it do so.
    fn touch(&mut self, events: &mut Vec<Event>) {
        if self.since_touch_s < TOUCH_GAP_S {
            return;
        }
        let taker = self.taker();
        let mut playing = None;
        for number in 0..PLAYERS {
            if Side::of(number) != Side::at(self.ball.at.0) || !self.reaches(number) {
                continue;
            }
            if self.players[number].taken {
                if let Some((hit, _)) = self.players[number].trying {
                    playing = Some((number, hit));
                    break;
                }
            } else if let Some((by, _, height_m)) = taker
                && by == number
                && self.ball.velocity.2 < 0.0
                && self.ball.at.2 <= height_m
            {
                playing = Some((number, self.choose(number, height_m)));
                break;
            }
        }
        if let Some((number, hit)) = playing {
            self.play(number, hit, events);
        }
    }

    /// What a local does with the ball.
    fn choose(&mut self, number: usize, height_m: f64) -> Hit {
        let side = Side::of(number);
        let had = if self.last.map(Side::of) == Some(side) {
            self.touches
        } else {
            0
        };
        if had + 1 < TOUCHES {
            return Hit::Pass;
        }
        let (back, across) = (self.rng.range(-0.8, 0.9), self.rng.range(-1.0, 1.0));
        Hit::Over {
            to: self.aim(side, back, across),
            hard: height_m == SPIKE_AT_M,
        }
    }

    fn play(&mut self, number: usize, hit: Hit, events: &mut Vec<Event>) {
        let side = Side::of(number);
        self.players[number].trying = None;
        if self.last == Some(number) {
            self.point(side.other(), Fault::Twice, events);
            return;
        }
        let ours = self.last.map(Side::of) == Some(side) && self.touches > 0;
        self.touches = if ours { self.touches + 1 } else { 1 };
        if self.touches > TOUCHES {
            self.point(side.other(), Fault::FourTouches, events);
            return;
        }
        let taken = self.players[number].taken;
        let mut struck = false;
        match hit {
            Hit::Pass => {
                // Up near the net and towards the middle, for the other.
                let to = (side.sign() * PASS_TO_M, self.ball.at.1 * 0.4);
                let to = if taken { to } else { self.astray(to) };
                // Never over by accident.
                let to = (side.sign() * (to.0 * side.sign()).max(0.7), to.1);
                self.ball
                    .send(to, BUMP_AT_M, self.ball.at.2.max(1.0) + PASS_UP_M);
            }
            Hit::Over { to, hard } => {
                struck = hard && self.ball.at.2 > self.rules.net_m - 0.5;
                let to = if taken { to } else { self.astray(to) };
                if struck {
                    self.ball.strike(to, self.rules.net_m);
                } else {
                    self.ball.send_over(to, self.rules.net_m, 1.5);
                }
            }
        }
        self.last = Some(number);
        self.netted = false;
        self.since_touch_s = 0.0;
        events.push(Event::Touched {
            by: number,
            hard: struck,
        });
    }

    /// Moves the ball, against the net and down to the sand.
    fn fly(&mut self, dt: f64, events: &mut Vec<Event>) {
        if self.phase != Phase::Rally {
            return;
        }
        let was = self.ball.at;
        let (vx, vy, vz) = self.ball.velocity;
        self.ball.at = (
            was.0 + vx * dt,
            was.1 + vy * dt,
            was.2 + vz * dt - 0.5 * G_M_S2 * dt * dt,
        );
        self.ball.velocity.2 = vz - G_M_S2 * dt;
        let radius = self.rules.ball_m;
        let crossed = (was.0 < 0.0) != (self.ball.at.0 < 0.0);
        if crossed
            && self.ball.at.2 < self.rules.net_m + radius
            && self.ball.at.1.abs() < self.rules.wide_m * 0.5 + 0.5
        {
            // Back off the net on the side it came from.
            let side = Side::at(was.0);
            self.ball.at.0 = side.sign() * (radius + 0.02);
            self.ball.velocity.0 = -vx * NET_KEEPS;
            self.ball.velocity.1 = vy * NET_KEEPS;
            self.netted = true;
        }
        if self.ball.at.2 > radius {
            return;
        }
        self.ball.at.2 = radius;
        self.ball.velocity = (0.0, 0.0, 0.0);
        let (long, wide) = (self.rules.long_m * 0.5, self.rules.wide_m * 0.5);
        let inside = self.ball.at.0.abs() <= long + radius && self.ball.at.1.abs() <= wide + radius;
        let by = self.last.map_or(self.serving, Side::of);
        let landed = Side::at(self.ball.at.0);
        if self.netted && landed == by {
            self.point(by.other(), Fault::Net, events);
        } else if inside {
            self.point(landed.other(), Fault::In, events);
        } else {
            self.point(by.other(), Fault::Out, events);
        }
    }

    fn point(&mut self, to: Side, fault: Fault, events: &mut Vec<Event>) {
        self.score[to.index()] += 1;
        self.serving = to;
        self.phase = Phase::Over {
            left_s: self.rules.pause_s.max(0.0),
        };
        events.push(Event::Point { to, fault });
        let (own, their) = (self.score[to.index()], self.score[to.other().index()]);
        if f64::from(own) >= self.rules.points.max(1.0) && own >= their + 2 {
            events.push(Event::Won {
                side: to,
                score: self.score,
            });
            self.score = [0, 0];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;
    const NOBODY: [Option<Hand>; PLAYERS] = [None; PLAYERS];

    #[test]
    fn a_ball_comes_down_where_it_was_sent_and_over_the_net() {
        let mut ball = Ball {
            at: (-7.0, 1.0, 2.0),
            velocity: (0.0, 0.0, 0.0),
        };
        ball.send_over((5.0, -2.0), 2.43, 0.02);
        assert!(ball.over_net_m().unwrap() > 2.43 + CLEAR_M);
        let (_, at) = ball.down_at(0.0).unwrap();
        assert!(apart(at, (5.0, -2.0)) < 1e-9, "{at:?}");
        // Up and gone: it never comes back up to there.
        assert!(ball.down_at(50.0).is_none());
    }

    #[test]
    fn four_locals_keep_a_rally_going_and_finish_a_set() {
        let mut game = Volleyball::new(VolleyballRules::default(), 7);
        let (mut touches, mut points, mut hard, mut won) = (0, 0, 0, None);
        let (mut longest, mut rally) = (0, 0);
        for _ in 0..(1_200.0 / DT) as u32 {
            for event in game.step(DT, &NOBODY) {
                match event {
                    Event::Served { .. } => rally = 0,
                    Event::Touched { hard: struck, .. } => {
                        touches += 1;
                        rally += 1;
                        longest = longest.max(rally);
                        hard += u32::from(struck);
                    }
                    Event::Point { .. } => points += 1,
                    Event::Won { side, score } => won = won.or(Some((side, score, points))),
                }
            }
            let ball = game.ball();
            assert!(ball.at.2 >= 0.1 && ball.at.2 < 12.0, "{ball:?}");
        }
        assert!(points > 20, "{points} points");
        assert!(touches > points * 3, "{touches} touches, {points} points");
        assert!(longest > 8 && hard > 5, "longest {longest}, {hard} struck");
        let (side, score, _) = won.unwrap();
        let (own, their) = (score[side.index()], score[side.other().index()]);
        assert!(own >= 11 && own >= their + 2, "{score:?}");
    }

    #[test]
    fn both_sides_win_their_share() {
        let mut to = [0_u32; 2];
        for seed in 0..6 {
            let mut game = Volleyball::new(VolleyballRules::default(), seed);
            for _ in 0..(300.0 / DT) as u32 {
                for event in game.step(DT, &NOBODY) {
                    if let Event::Point { to: side, .. } = event {
                        to[side.index()] += 1;
                    }
                }
            }
        }
        let all = to[0] + to[1];
        assert!(to[0] * 4 > all && to[1] * 4 > all, "{to:?}");
    }

    #[test]
    fn someone_from_outside_serves_when_they_ask_and_plays_the_ball() {
        let mut game = Volleyball::new(VolleyballRules::default(), 3);
        let mut hands = NOBODY;
        let mut hand = Hand {
            at: (-8.6, -2.0),
            hit: None,
        };
        hands[0] = Some(hand);
        for _ in 0..600 {
            assert!(game.step(DT, &hands).is_empty(), "served on its own");
        }
        assert!(game.may_touch(0) && !game.may_touch(1));
        hand.hit = Some(Hit::Over {
            to: game.aim(Side::Near, 0.5, 0.0),
            hard: false,
        });
        hands[0] = Some(hand);
        assert_eq!(game.step(DT, &hands), [Event::Served { by: 0 }]);
        // Then to wherever the ball comes down on their own side, hitting.
        hands[0] = None;
        let mut played = 0;
        for _ in 0..(300.0 / DT) as u32 {
            let at = game.ball().down_at(1.0).map_or(game.home(0), |(_, at)| at);
            let own = at.0 < 0.0 && game.may_touch(0);
            hands[0] = Some(Hand {
                at: if own { at } else { game.home(0) },
                hit: (own && game.ball().at.2 < 1.4).then_some(Hit::Pass),
            });
            for event in game.step(DT, &hands) {
                if matches!(event, Event::Touched { by: 0, .. }) {
                    played += 1;
                }
            }
        }
        assert!(played > 5, "{played}");
    }

    #[test]
    fn the_net_and_the_lines_decide_points() {
        let mut game = Volleyball::new(VolleyballRules::default(), 3);
        let mut land = |ball: Ball, last: usize| {
            game.phase = Phase::Rally;
            game.score = [0, 0];
            game.ball = ball;
            game.last = Some(last);
            game.netted = false;
            game.touches = 3;
            let mut events = Vec::new();
            while events.is_empty() {
                game.fly(DT, &mut events);
            }
            events[0]
        };
        let ball = |x: f64, vx: f64| Ball {
            at: (x, 0.0, 1.0),
            velocity: (vx, 0.0, 0.0),
        };
        let point = |to, fault| Event::Point { to, fault };
        assert_eq!(land(ball(-1.0, 6.0), 0), point(Side::Far, Fault::Net));
        assert_eq!(land(ball(4.0, 1.0), 0), point(Side::Near, Fault::In));
        assert_eq!(land(ball(7.9, 6.0), 0), point(Side::Far, Fault::Out));
        assert_eq!(land(ball(-4.0, 0.0), 0), point(Side::Far, Fault::In));
    }

    #[test]
    fn the_same_seed_plays_the_same_match() {
        let play = || {
            let mut game = Volleyball::new(VolleyballRules::default(), 11);
            for _ in 0..6_000 {
                game.step(DT, &NOBODY);
            }
            (game.ball(), game.score(), *game.players())
        };
        assert_eq!(play(), play());
    }
}
