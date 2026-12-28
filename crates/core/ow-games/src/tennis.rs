//! Tennis, one against one.
//!
//! The court lies along X with the net at zero; Z is up from its middle. All of it is in metres.
//! A ball that is struck comes down on the other side, bounces, and is met after that by
//! whoever stands there. Nothing is hit before it has bounced.
//!
//! Both places are always filled. Whoever the caller does not play for is played here.

use crate::volleyball::{Ball, G_M_S2, Side, apart};
use ow_math::SeededRng;
use ow_rules::rule_struct;

/// How many people are on the court.
pub const RALLIERS: usize = 2;
/// How far over the net a ball is sent to be sure of it, in metres.
const CLEAR_M: f64 = 0.25;
/// The share of its speed downward and along the ground that a ball keeps when it bounces.
const BOUNCE_KEEPS: (f64, f64) = (0.76, 0.68);
/// The share of its speed a ball keeps off the net.
const NET_KEEPS: f64 = 0.08;
/// How long after its bounce a ball is met, in seconds.
const MET_AFTER_S: f64 = 0.45;
/// The highest a ball can be struck, in metres.
const STRUCK_UNDER_M: f64 = 2.4;
/// How high the ball is that somebody is about to serve, and as they strike it, in metres.
const HELD_AT_M: f64 = 1.1;
const SERVED_AT_M: f64 = 2.5;
/// How far behind the end line people wait and serve from, in metres.
const BACK_M: f64 = 0.7;
/// How far inside the lines a shot is aimed, in metres.
const AIM_IN_M: f64 = 1.0;
/// How long somebody who has asked to strike goes on trying, in seconds.
const TRIES_FOR_S: f64 = 0.4;
/// How long a swing is seen, in seconds.
const SWINGS_FOR_S: f64 = 0.35;
/// How far off the line of the ball a body stands to strike it, in metres.
const ASIDE_M: f64 = 0.6;
/// How much farther somebody played for from outside reaches, for they see the ball late.
const HELPED: f64 = 1.5;
/// The points that win a game, and by how many.
const GAME: (u32, u32) = (4, 2);

rule_struct! {
    /// The court of a tennis match, and how well those who are always there play.
    pub struct TennisRules under "tennis" {
        /// 1 has people playing; 0 leaves the courts empty.
        enabled: 1.0,
        /// The share of the courts that are in use at any time of the day.
        in_use_share: 0.6,
        /// The length of the court, in metres.
        long_m: 23.77,
        /// The width between the inner side lines, in metres.
        wide_m: 8.23,
        /// The height of the net, in metres.
        net_m: 1.0,
        /// The radius of the ball, in metres.
        ball_m: 0.033,
        /// How fast the ball is struck over the ground, in metres per second.
        struck_m_s: 15.0,
        /// How fast people run, in metres per second.
        run_m_s: 4.4,
        /// How long it takes them to see where a ball is going, in seconds.
        react_s: 0.5,
        /// How far from their body they reach the ball, in metres.
        reach_m: 1.3,
        /// How far out their shots come down at most, in metres.
        error_m: 2.6,
        /// How long it is from a point to the next serve, in seconds.
        pause_s: 3.0,
        /// How long somebody takes over a serve, in seconds.
        serve_s: 1.6,
        /// How near the middle of a court somebody must be to join in, in metres.
        join_m: 15.0,
    }
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stroke {
    /// Where they stand, along and across the court, in metres.
    pub at: (f64, f64),
    /// Where the ball is to come down, if they have just asked to strike it: how far back in the
    /// other side and how far across it, each from -1 to 1.
    pub hit: Option<(f64, f64)>,
}

/// Someone on the court.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rallier {
    /// Where they stand, along and across the court, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector along and across the court.
    pub facing: (f64, f64),
    /// Whether they are played for from outside.
    pub taken: bool,
    /// How long they are still seen to swing, in seconds.
    swings_s: f64,
    /// Where they are trying to send the ball, and for how much longer, in seconds.
    trying: Option<((f64, f64), f64)>,
}

impl Rallier {
    /// Whether they are swinging at the ball.
    pub fn swings(&self) -> bool {
        self.swings_s > 0.0
    }
}

/// Where a match stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TennisPhase {
    /// Someone has the ball and is about to serve.
    Serving {
        /// Which player.
        by: usize,
        /// How long until somebody played here serves, in seconds.
        left_s: f64,
    },
    /// The ball is in play.
    Rally,
    /// A point is over.
    Over {
        /// How long until the next serve, in seconds.
        left_s: f64,
    },
}

/// What ended a rally.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TennisFault {
    /// It bounced twice.
    TwoBounces,
    /// It came down outside the lines.
    Out,
    /// It met the net.
    Net,
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TennisEvent {
    /// The ball was struck, on a serve or in a rally.
    Struck {
        /// Who struck it.
        by: usize,
    },
    /// It bounced.
    Bounced,
    /// Someone won a point.
    Point {
        /// Who.
        to: usize,
        /// How.
        fault: TennisFault,
    },
    /// Someone won a game, and the points begin again.
    Game {
        /// Who.
        to: usize,
        /// How many games each has won.
        games: [u32; RALLIERS],
    },
}

/// A match going on.
#[derive(Debug, Clone)]
pub struct Tennis {
    rules: TennisRules,
    ball: Ball,
    players: [Rallier; RALLIERS],
    phase: TennisPhase,
    points: [u32; RALLIERS],
    games: [u32; RALLIERS],
    serving: usize,
    /// Who struck the ball last, and how often it has bounced since.
    last: usize,
    bounces: u8,
    netted: bool,
    since_bounce_s: f64,
    since_strike_s: f64,
    rng: SeededRng,
}

fn side_of(player: usize) -> Side {
    if player == 0 { Side::Near } else { Side::Far }
}

impl Tennis {
    /// A match about to start.
    pub fn new(rules: TennisRules, seed: u64) -> Self {
        let mut game = Self {
            rules,
            ball: Ball::default(),
            players: [Rallier {
                at: (0.0, 0.0),
                facing: (1.0, 0.0),
                taken: false,
                swings_s: 0.0,
                trying: None,
            }; RALLIERS],
            phase: TennisPhase::Over { left_s: 0.0 },
            points: [0; RALLIERS],
            games: [0; RALLIERS],
            serving: 0,
            last: 0,
            bounces: 0,
            netted: false,
            since_bounce_s: 0.0,
            since_strike_s: 0.0,
            rng: SeededRng::new(seed),
        };
        for number in 0..RALLIERS {
            game.players[number].at = game.home(number);
            game.players[number].facing = (-side_of(number).sign(), 0.0);
        }
        game.ready();
        game
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Both players, the one on the near side first.
    pub fn players(&self) -> &[Rallier; RALLIERS] {
        &self.players
    }

    /// Where the match stands.
    pub fn phase(&self) -> TennisPhase {
        self.phase
    }

    /// The points and the games of each player.
    pub fn score(&self) -> ([u32; RALLIERS], [u32; RALLIERS]) {
        (self.points, self.games)
    }

    /// How the points of `player` are called against those of the other: "15", "40" or
    /// "advantage".
    pub fn called(&self, player: usize) -> &'static str {
        let own = self.points[player % RALLIERS];
        let their = self.points[(player + 1) % RALLIERS];
        match own {
            0 => "0",
            1 => "15",
            2 => "30",
            _ if own > their && own > 3 => "advantage",
            _ => "40",
        }
    }

    /// Where a player waits for the ball, along and across the court, in metres.
    pub fn home(&self, number: usize) -> (f64, f64) {
        (
            side_of(number).sign() * (self.rules.long_m * 0.5 + BACK_M),
            0.0,
        )
    }

    /// Whether a player may strike the ball now.
    pub fn may_strike(&self, number: usize) -> bool {
        match self.phase {
            TennisPhase::Serving { by, .. } => by == number,
            TennisPhase::Rally => {
                self.last != number
                    && self.bounces == 1
                    && !self.netted
                    && Side::at(self.ball.at.0) == side_of(number)
            }
            TennisPhase::Over { .. } => false,
        }
    }

    /// Where the ball is met by the player it comes to, along and across the court, in metres:
    /// some way behind where it bounces.
    pub fn met_at(&self) -> Option<(f64, f64)> {
        if self.phase != TennisPhase::Rally || self.netted {
            return None;
        }
        let (vx, vy, _) = self.ball.velocity;
        if self.bounces > 0 {
            let left_s = (MET_AFTER_S - self.since_bounce_s).max(0.0);
            return Some((self.ball.at.0 + vx * left_s, self.ball.at.1 + vy * left_s));
        }
        let (_, down) = self.ball.down_at(self.rules.ball_m)?;
        let on = BOUNCE_KEEPS.1 * MET_AFTER_S;
        Some((down.0 + vx * on, down.1 + vy * on))
    }

    fn ready(&mut self) {
        self.phase = TennisPhase::Serving {
            by: self.serving,
            left_s: self.rules.serve_s.max(0.0),
        };
        self.bounces = 0;
        self.netted = false;
        for player in &mut self.players {
            player.trying = None;
        }
    }

    /// Goes on for `dt` seconds. `hands` are those played for from outside, by their number; the
    /// rest are played here. Gives what happened.
    pub fn step(&mut self, dt: f64, hands: &[Option<Stroke>; RALLIERS]) -> Vec<TennisEvent> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players.iter_mut().zip(hands) {
            player.taken = hand.is_some();
            player.swings_s = (player.swings_s - dt).max(0.0);
            player.trying = player
                .trying
                .and_then(|(to, left_s)| (left_s > dt).then_some((to, left_s - dt)));
            if let Some(hand) = hand {
                player.at = hand.at;
                if let Some(to) = hand.hit {
                    player.trying = Some((to, TRIES_FOR_S));
                    player.swings_s = SWINGS_FOR_S;
                }
            }
        }
        match self.phase {
            TennisPhase::Serving { by, left_s } => self.serve(by, left_s, dt, &mut events),
            TennisPhase::Rally => {
                self.since_bounce_s += dt;
                self.since_strike_s += dt;
                self.run(dt);
                self.strike(&mut events);
                self.fly(dt, &mut events);
            }
            TennisPhase::Over { left_s } => {
                for number in 0..RALLIERS {
                    self.go(number, self.home(number), dt);
                }
                self.fly(dt, &mut events);
                if left_s > dt {
                    self.phase = TennisPhase::Over {
                        left_s: left_s - dt,
                    };
                } else {
                    self.ready();
                }
            }
        }
        events
    }

    /// Moves a player towards a place, if they are played here.
    fn go(&mut self, number: usize, to: (f64, f64), dt: f64) {
        let step_m = self.rules.run_m_s.max(0.0) * dt;
        let ball = (self.ball.at.0, self.ball.at.1);
        let player = &mut self.players[number];
        if player.taken {
            return;
        }
        let away = apart(player.at, to);
        let looks = if away <= step_m {
            player.at = to;
            ball
        } else {
            player.at.0 += (to.0 - player.at.0) / away * step_m;
            player.at.1 += (to.1 - player.at.1) / away * step_m;
            // Steps to one side are taken facing the net.
            if away < 1.5 { ball } else { to }
        };
        let long = apart(looks, player.at);
        if long > 0.3 {
            player.facing = (
                (looks.0 - player.at.0) / long,
                (looks.1 - player.at.1) / long,
            );
        }
    }

    fn run(&mut self, dt: f64) {
        let is_seen = self.since_strike_s >= self.rules.react_s;
        let met = self.met_at().filter(|_| is_seen);
        for number in 0..RALLIERS {
            let to = match met {
                Some(at) if number != self.last => {
                    // Beside the line it comes along, with the middle of the court behind.
                    let aside = if at.1 < 0.0 { ASIDE_M } else { -ASIDE_M };
                    (at.0, at.1 + aside)
                }
                _ => self.home(number),
            };
            self.go(number, to, dt);
        }
    }

    fn serve(&mut self, by: usize, left_s: f64, dt: f64, events: &mut Vec<TennisEvent>) {
        let side = side_of(by).sign();
        let other = (by + 1) % RALLIERS;
        self.go(other, self.home(other), dt);
        // From one side of the middle and then from the other.
        let odd = (self.points[0] + self.points[1]) % 2 == 1;
        let across = if odd { 1.0 } else { -1.0 } * side * self.rules.wide_m * 0.15;
        let spot = (side * (self.rules.long_m * 0.5 + BACK_M * 0.5), across);
        self.go(by, spot, dt);
        let player = self.players[by];
        self.ball = Ball {
            at: (player.at.0 - side * 0.35, player.at.1, HELD_AT_M),
            velocity: (0.0, 0.0, 0.0),
        };
        let left_s = (left_s - dt).max(0.0);
        self.phase = TennisPhase::Serving { by, left_s };
        let to = if player.taken {
            player.trying.map(|(to, _)| to)
        } else {
            (left_s <= 0.0 && apart(player.at, spot) < 0.1).then(|| (0.0, self.across()))
        };
        if let Some(to) = to {
            self.ball.at.2 = SERVED_AT_M;
            self.phase = TennisPhase::Rally;
            self.send(by, to, events);
        }
    }

    fn across(&mut self) -> f64 {
        self.rng.range(-0.9, 0.9)
    }

    /// Strikes the ball to a share of the way back and across the other side.
    fn send(&mut self, by: usize, (back, across): (f64, f64), events: &mut Vec<TennisEvent>) {
        let other = -side_of(by).sign();
        let (long, wide) = (self.rules.long_m * 0.5, self.rules.wide_m * 0.5);
        // From behind the lines of the service boxes to near the end line.
        let deep = long * (0.62 + 0.26 * back.clamp(-1.0, 1.0));
        let mut to = (other * deep, across.clamp(-1.0, 1.0) * (wide - AIM_IN_M));
        // A shot from far off its line goes farther astray, and now and then it goes far.
        let most = self.rules.error_m.max(0.0);
        let mut off = || self.rng.range(-most, most) * self.rng.next_f64();
        to = (to.0 + off() * 1.4, to.1 + off());
        let (x, y, z) = self.ball.at;
        let mut t = apart((x, y), to) / self.rules.struck_m_s.max(1.0);
        let over_m = self.rules.net_m + CLEAR_M;
        for _ in 0..80 {
            let up = (0.5 * G_M_S2 * t * t - z) / t.max(1e-3);
            self.ball.velocity = ((to.0 - x) / t.max(1e-3), (to.1 - y) / t.max(1e-3), up);
            let at_net_s = -x / self.ball.velocity.0;
            let height = z + up * at_net_s - 0.5 * G_M_S2 * at_net_s * at_net_s;
            if !at_net_s.is_finite() || at_net_s <= 0.0 || height > over_m {
                break;
            }
            t += 0.025;
        }
        // Now and then it is struck too low.
        if self.rng.next_f64() < 0.08 {
            self.ball.velocity.2 *= 0.55;
        }
        self.last = by;
        self.since_strike_s = 0.0;
        self.bounces = 0;
        self.netted = false;
        self.players[by].trying = None;
        self.players[by].swings_s = SWINGS_FOR_S;
        events.push(TennisEvent::Struck { by });
    }

    /// Lets the player it comes to strike it.
    fn strike(&mut self, events: &mut Vec<TennisEvent>) {
        let by = (self.last + 1) % RALLIERS;
        if !self.may_strike(by) || self.ball.at.2 > STRUCK_UNDER_M {
            return;
        }
        let player = self.players[by];
        let reach_m = self.rules.reach_m * if player.taken { HELPED } else { 1.0 };
        if apart(player.at, (self.ball.at.0, self.ball.at.1)) > reach_m {
            return;
        }
        let to = if player.taken {
            player.trying.map(|(to, _)| to)
        } else {
            (self.since_bounce_s >= MET_AFTER_S * 0.75)
                .then(|| (self.rng.range(-0.8, 1.0), self.across()))
        };
        if let Some(to) = to {
            self.ball.at.2 = self.ball.at.2.max(0.35);
            self.send(by, to, events);
        }
    }

    /// Moves the ball, against the net and off the ground.
    fn fly(&mut self, dt: f64, events: &mut Vec<TennisEvent>) {
        let was = self.ball.at;
        let (vx, vy, vz) = self.ball.velocity;
        self.ball.at = (
            was.0 + vx * dt,
            was.1 + vy * dt,
            was.2 + vz * dt - 0.5 * G_M_S2 * dt * dt,
        );
        self.ball.velocity.2 = vz - G_M_S2 * dt;
        let radius = self.rules.ball_m;
        let mut playing = self.phase == TennisPhase::Rally;
        let crossed = (was.0 < 0.0) != (self.ball.at.0 < 0.0);
        if crossed && self.ball.at.2 < self.rules.net_m + radius {
            self.ball.at.0 = Side::at(was.0).sign() * (radius + 0.02);
            self.ball.velocity.0 = -vx * NET_KEEPS;
            self.ball.velocity.1 = vy * NET_KEEPS;
            if playing {
                self.netted = true;
                self.point((self.last + 1) % RALLIERS, TennisFault::Net, events);
                playing = false;
            }
        }
        if self.ball.at.2 > radius {
            return;
        }
        self.ball.at.2 = radius;
        let (vx, vy, vz) = self.ball.velocity;
        self.ball.velocity = (
            vx * BOUNCE_KEEPS.1,
            vy * BOUNCE_KEEPS.1,
            // What hardly bounces any more rolls out.
            if vz < -0.8 { -vz * BOUNCE_KEEPS.0 } else { 0.0 },
        );
        if vz < -0.8 {
            events.push(TennisEvent::Bounced);
        }
        if !playing {
            return;
        }
        self.bounces += 1;
        self.since_bounce_s = 0.0;
        let other = (self.last + 1) % RALLIERS;
        let (long, wide) = (self.rules.long_m * 0.5, self.rules.wide_m * 0.5);
        let is_in = self.ball.at.0.abs() <= long + radius
            && self.ball.at.1.abs() <= wide + radius
            && Side::at(self.ball.at.0) == side_of(other);
        if self.bounces == 1 && !is_in {
            self.point(other, TennisFault::Out, events);
        } else if self.bounces > 1 {
            self.point(self.last, TennisFault::TwoBounces, events);
        }
    }

    fn point(&mut self, to: usize, fault: TennisFault, events: &mut Vec<TennisEvent>) {
        self.points[to] += 1;
        self.phase = TennisPhase::Over {
            left_s: self.rules.pause_s.max(0.0),
        };
        events.push(TennisEvent::Point { to, fault });
        let their = self.points[(to + 1) % RALLIERS];
        if self.points[to] >= GAME.0 && self.points[to] >= their + GAME.1 {
            self.games[to] += 1;
            self.points = [0; RALLIERS];
            self.serving = (self.serving + 1) % RALLIERS;
            events.push(TennisEvent::Game {
                to,
                games: self.games,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn two_people_rally_and_win_points_of_every_kind() {
        let mut game = Tennis::new(TennisRules::default(), 3);
        let (mut struck, mut bounced, mut faults, mut games) = (0, 0, [0; 3], 0);
        let mut longest = 0;
        let mut in_a_row = 0;
        for _ in 0..(60 * 60 * 20) {
            for event in game.step(DT, &[None; RALLIERS]) {
                match event {
                    TennisEvent::Struck { .. } => {
                        struck += 1;
                        in_a_row += 1;
                    }
                    TennisEvent::Bounced => bounced += 1,
                    TennisEvent::Point { fault, .. } => {
                        faults[fault as usize] += 1;
                        longest = longest.max(in_a_row);
                        in_a_row = 0;
                    }
                    TennisEvent::Game { .. } => games += 1,
                }
            }
            for (number, player) in game.players().iter().enumerate() {
                assert!(player.at.0 * side_of(number).sign() > -0.5, "over the net");
                assert!((player.facing.0.hypot(player.facing.1) - 1.0).abs() < 1e-6);
            }
            assert!((0.0..9.0).contains(&game.ball().at.2), "{:?}", game.ball());
        }
        let points: u32 = faults.iter().sum();
        assert!(points > 35 && games > 4, "{points} points, {games} games");
        assert!(
            struck > points * 3 && bounced > points && longest > 8,
            "{struck} strokes, {bounced} bounces, {points} points, longest {longest}"
        );
        assert!(faults.iter().all(|count| *count > 0), "{faults:?}");
    }

    #[test]
    fn somebody_who_stands_where_it_comes_and_strikes_keeps_it_in_play() {
        let mut game = Tennis::new(TennisRules::default(), 9);
        let mut at = game.home(0);
        let mut own = 0;
        for _ in 0..(60 * 120) {
            let to = game
                .met_at()
                .filter(|_| game.last != 0)
                .unwrap_or(game.home(0));
            let away = apart(at, to);
            let step = (5.0 * DT).min(away);
            if away > 1e-6 {
                at = (
                    at.0 + (to.0 - at.0) / away * step,
                    at.1 + (to.1 - at.1) / away * step,
                );
            }
            let hit = game.may_strike(0).then_some((0.2, 0.0));
            for event in game.step(DT, &[Some(Stroke { at, hit }), None]) {
                own += u32::from(matches!(event, TennisEvent::Struck { by: 0 }));
            }
            assert_eq!(game.players()[0].at, at);
        }
        assert!(own > 20, "{own}");
        let quiet = game.clone().step(0.0, &[None; RALLIERS]);
        assert!(quiet.is_empty());
    }

    #[test]
    fn points_are_called_as_they_are_in_tennis() {
        let mut game = Tennis::new(TennisRules::default(), 1);
        for (points, called) in [
            ([0, 1], ["0", "15"]),
            ([2, 3], ["30", "40"]),
            ([4, 3], ["advantage", "40"]),
            ([4, 4], ["40", "40"]),
        ] {
            game.points = points;
            assert_eq!([game.called(0), game.called(1)], called);
        }
    }
}
