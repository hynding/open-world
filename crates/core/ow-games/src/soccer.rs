//! A game of soccer among people in a park: six to a side on whatever field there is.
//!
//! The middle of the field is at the origin. X runs along it, towards the goal that the first
//! side attacks, Y across it and Z up from the grass, all in metres. Whoever is at the ball
//! dribbles it ahead of them, passes when somebody closes in and shoots near the goal. The
//! ball goes back into play where it left the field, and the first side to the goals that the
//! rules say has won.
//!
//! Every place is always filled. Whoever the caller does not play for is played here.

use crate::volleyball::{Ball, G_M_S2, apart};
use ow_math::SeededRng;
use ow_rules::rule_struct;

/// How many there are in a side, with its keeper, who is the first.
pub const SIDE: usize = 6;
/// How many people play.
pub const KICKERS: usize = SIDE * 2;
/// Half the length and half the width of a full field, in metres.
const HALF_FIELD_M: (f64, f64) = (50.0, 32.0);
/// Half the width of a full goal and how high it is, in metres, and how small either gets on a
/// small field, as a share.
const GOAL_M: (f64, f64) = (3.66, 2.44);
const GOAL_LEAST: (f64, f64) = (0.45, 0.8);
/// Where a side stands as the ball is put into play, as shares of half the field: from the
/// middle towards the other goal, and across.
const PLACES: [(f64, f64); SIDE] = [
    (-0.97, 0.0),
    (-0.62, -0.38),
    (-0.62, 0.38),
    (-0.34, 0.0),
    (-0.14, -0.5),
    (-0.14, 0.5),
];
/// How much of the way the ball goes a side goes with it, along the field and across, and how
/// much farther forward it stands while it has the ball, as a share of half the field.
const FOLLOWS: (f64, f64) = (0.62, 0.4);
const COMES_FORWARD: f64 = 0.3;
/// How near somebody has to be to the ball to take it, and how low it has to be, in metres.
const TAKES_M: f64 = 0.95;
const TAKES_UNDER_M: f64 = 1.1;
/// How near to take it from somebody else.
const TACKLES_M: f64 = 1.35;
/// How far ahead of their feet the ball runs, in metres.
const DRIBBLES_AHEAD_M: f64 = 0.55;
/// How long it is until whoever kicked or lost the ball can take it again, in seconds.
const LETS_GO_S: f64 = 0.7;
/// What keepers reach to each side and up, in metres, and how far before them.
const REACH_M: (f64, f64, f64) = (1.25, 2.3, 0.9);
/// How long a keeper keeps the ball, and is seen with their arms up, in seconds.
const KEEPER_HOLDS_S: f64 = 1.4;
const KEEPER_SEEN_S: f64 = 0.7;
/// The share of its speed the ball keeps when it bounces, upward and along the grass, and how
/// it slows down as it rolls: by a share of its speed and by as much at any, in a second.
const BOUNCE_KEEPS: (f64, f64) = (0.55, 0.8);
const ROLL_SLOWS: (f64, f64) = (0.5, 0.35);
/// How fast a pass leaves the foot for each metre it goes and at least, in metres per second.
const PASS_M_S: (f64, f64, f64) = (0.5, 3.5, 17.0);
/// How often somebody with the ball makes up their mind, in seconds.
const THINKS_EVERY_S: f64 = 0.3;
/// An opponent nearer than this has them pass, in metres.
const PRESSED_M: f64 = 2.4;
/// The chance that they do each time they make up their mind.
const PASSES: f64 = 0.3;
/// How fast somebody who is after the one with the ball runs, as a share of how fast they
/// can.
const SHADOWS: f64 = 0.82;
/// How long everybody has to walk back before a kick-off, and the ball lies still before a
/// throw, a corner or a goal kick, in seconds.
const BACK_TO_PLACES_S: f64 = 5.0;
const LIES_STILL_S: f64 = 1.2;
/// How long nobody of the side whose ball it is may leave it, before anybody can take it, in
/// seconds.
const ANYBODYS_AFTER_S: f64 = 12.0;
/// How far somebody runs with the ball between two touches of it, in metres.
const TOUCHES_EVERY_M: f64 = 2.3;
/// Whoever is at least so far off calls out as a pass comes to them, in metres.
const CALLS_FROM_M: f64 = 9.0;
/// How far from a goal the ball is put for a goal kick, in metres on a full field.
const GOAL_KICK_M: f64 = 5.5;

rule_struct! {
    /// How people play soccer on the fields of a town, and how well.
    pub struct SoccerRules under "soccer" {
        /// 1 has people playing; 0 leaves the fields empty.
        enabled: 1.0,
        /// The share of the fields that are in use at any time of the day.
        in_use_share: 0.6,
        /// The radius of the ball, in metres.
        ball_m: 0.11,
        /// The goals that win.
        goals: 5.0,
        /// How fast people run after the ball, in metres per second.
        run_m_s: 5.4,
        /// How fast they run with it, in metres per second.
        dribble_m_s: 4.3,
        /// How fast they go back to where they play, in metres per second.
        jog_m_s: 3.0,
        /// How often somebody beside the ball takes it from who has it, in times a second.
        tackles_a_s: 0.9,
        /// How far from the goal they shoot at the most, in metres on a full field.
        shoots_within_m: 28.0,
        /// How fast a shot is, in metres per second.
        shot_m_s: 20.0,
        /// How far shots go past where they are meant to at most, in metres for each metre they
        /// are from it.
        error_share: 0.2,
        /// The share of the shots within a keeper's reach that they hold.
        keeper_holds: 0.7,
        /// How hard somebody who joins in kicks, and with a jump, in metres per second.
        kick_m_s: 12.0,
        /// See `kick_m_s`.
        hard_kick_m_s: 21.0,
        /// How near to the lines somebody must be to join in, in metres.
        join_m: 4.0,
    }
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SoccerHand {
    /// Where they stand, along and across the field, in metres.
    pub at: (f64, f64),
    /// Which way they look, as a unit vector along and across the field.
    pub looks: (f64, f64),
    /// Whether they have just asked to kick.
    pub kicks: bool,
    /// Whether they kick hard.
    pub hard: bool,
}

/// Someone on the field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Kicker {
    /// Where they are, along and across the field, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector along and across the field.
    pub facing: (f64, f64),
    /// Whether they are played for from outside.
    pub taken: bool,
    /// How long it is until they can take the ball again, in seconds.
    lets_go_s: f64,
    /// How long their arms are still up, in seconds.
    reaches_s: f64,
}

impl Kicker {
    /// Whether they reach for the ball with their arms, as a keeper does.
    pub fn reaches(&self) -> bool {
        self.reaches_s > 0.0
    }
}

/// How the game stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoccerPhase {
    /// The ball is in play.
    Play,
    /// It lies still until one of a side plays it.
    Still {
        /// Whose ball it is, 0 or 1.
        side: usize,
    },
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SoccerEvent {
    /// Somebody kicked the ball.
    Kicked {
        /// Who.
        by: usize,
        /// How fast it goes off, in metres per second.
        m_s: f64,
    },
    /// Somebody stopped it, or pushed it on as they ran with it.
    Touched,
    /// It came down on the grass.
    Bounced {
        /// How fast it came down, in metres per second.
        m_s: f64,
    },
    /// Somebody far off wants it from one of their own side.
    Wanted {
        /// Who.
        by: usize,
    },
    /// A keeper held it.
    Held {
        /// Who.
        by: usize,
    },
    /// It went over a line.
    Out {
        /// Whose ball it is now, 0 or 1.
        to: usize,
    },
    /// It went into a goal.
    Goal {
        /// For which side it counts, 0 or 1.
        to: usize,
        /// Who had it last.
        by: usize,
        /// The goals of both sides.
        goals: [u32; 2],
    },
    /// A side has won, and the goals begin again.
    Won {
        /// Which, 0 or 1.
        side: usize,
        /// The goals of both sides.
        goals: [u32; 2],
    },
}

/// Which side somebody is on, 0 or 1.
pub const fn side_of(number: usize) -> usize {
    number / SIDE % 2
}

/// A game on one field.
#[derive(Debug, Clone)]
pub struct Soccer {
    rules: SoccerRules,
    half_m: (f64, f64),
    goal_m: (f64, f64),
    scale: f64,
    ball: Ball,
    players: [Kicker; KICKERS],
    phase: SoccerPhase,
    /// How long the ball has lain still, and how long it has to, in seconds.
    still_s: (f64, f64),
    holder: Option<usize>,
    /// Where whoever has the ball last touched it, in metres.
    touched_at: (f64, f64),
    held_s: f64,
    thinks_in_s: f64,
    last: usize,
    /// Who a pass is meant for, until somebody has the ball.
    meant_for: Option<usize>,
    /// Whether the keeper has tried for the shot that is on its way.
    is_tried: bool,
    goals: [u32; 2],
    rng: SeededRng,
}

/// The unit vector from one place to another, and how far that is in metres.
fn way(from: (f64, f64), to: (f64, f64)) -> ((f64, f64), f64) {
    let long = apart(from, to);
    if long < 1e-6 {
        return ((0.0, 0.0), 0.0);
    }
    (((to.0 - from.0) / long, (to.1 - from.1) / long), long)
}

/// Which way along the field a side attacks.
fn ahead(side: usize) -> f64 {
    if side == 0 { 1.0 } else { -1.0 }
}

impl Soccer {
    /// People who have just come to a field, whose size is a share of a full one.
    pub fn new(rules: SoccerRules, scale: f64, seed: u64) -> Self {
        let scale = if scale.is_finite() {
            scale.clamp(0.2, 1.0)
        } else {
            1.0
        };
        let mut game = Self {
            rules,
            half_m: (HALF_FIELD_M.0 * scale, HALF_FIELD_M.1 * scale),
            goal_m: (
                GOAL_M.0 * scale.max(GOAL_LEAST.0),
                GOAL_M.1 * scale.max(GOAL_LEAST.1),
            ),
            scale,
            ball: Ball {
                at: (0.0, 0.0, rules.ball_m),
                velocity: (0.0, 0.0, 0.0),
            },
            players: [Kicker {
                at: (0.0, 0.0),
                facing: (1.0, 0.0),
                taken: false,
                lets_go_s: 0.0,
                reaches_s: 0.0,
            }; KICKERS],
            phase: SoccerPhase::Still { side: 0 },
            still_s: (0.0, LIES_STILL_S),
            holder: None,
            touched_at: (0.0, 0.0),
            held_s: 0.0,
            thinks_in_s: 0.0,
            last: 0,
            meant_for: None,
            is_tried: false,
            goals: [0; 2],
            rng: SeededRng::new(seed),
        };
        for number in 0..KICKERS {
            game.players[number].at = game.place_of(number);
            game.players[number].facing = (ahead(side_of(number)), 0.0);
        }
        game
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Everyone there, the first side first.
    pub fn players(&self) -> &[Kicker; KICKERS] {
        &self.players
    }

    /// How the game stands.
    pub fn phase(&self) -> SoccerPhase {
        self.phase
    }

    /// Who has the ball at their feet or in their hands.
    pub fn holder(&self) -> Option<usize> {
        self.holder
    }

    /// The goals of both sides.
    pub fn goals(&self) -> [u32; 2] {
        self.goals
    }

    /// Half the length and half the width of the field, in metres.
    pub fn half_m(&self) -> (f64, f64) {
        self.half_m
    }

    /// The middle of the goal that somebody attacks, along and across the field, in metres.
    pub fn aims_at(&self, number: usize) -> (f64, f64) {
        (ahead(side_of(number)) * self.half_m.0, 0.0)
    }

    /// Where somebody stands as the ball is put into play, along and across the field, in
    /// metres.
    pub fn place_of(&self, number: usize) -> (f64, f64) {
        let side = side_of(number);
        let (along, across) = PLACES[number % SIDE];
        (
            ahead(side) * along * self.half_m.0,
            ahead(side) * across * self.half_m.1,
        )
    }

    /// Whether somebody keeps a goal.
    pub const fn is_keeper(number: usize) -> bool {
        number.is_multiple_of(SIDE)
    }

    /// Goes on for `dt` seconds. `hands` are those played for from outside, by their number; the
    /// rest are played here. Gives what happened.
    pub fn step(&mut self, dt: f64, hands: &[Option<SoccerHand>; KICKERS]) -> Vec<SoccerEvent> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players.iter_mut().zip(hands) {
            player.taken = hand.is_some();
            player.lets_go_s = (player.lets_go_s - dt).max(0.0);
            player.reaches_s = (player.reaches_s - dt).max(0.0);
            if let Some(hand) = hand {
                player.at = hand.at;
                player.facing = hand.looks;
            }
        }
        self.everybody_goes(dt);
        match self.phase {
            SoccerPhase::Still { side } => self.waits_for(side, dt, &mut events),
            SoccerPhase::Play => {
                if let Some(by) = self.holder {
                    self.held_s += dt;
                    self.hold(by, hands[by], dt, &mut events);
                    self.runs_with_it(&mut events);
                    self.tackle(dt, &mut events);
                } else {
                    self.fly(dt, &mut events);
                    self.keep(&mut events);
                    self.take(&mut events);
                }
                self.over_a_line(&mut events);
            }
        }
        events
    }

    /// The one of a side who is nearest to a place, keepers only if they are asked for.
    fn nearest(&self, side: usize, to: (f64, f64), with_keeper: bool) -> usize {
        let first = side * SIDE;
        let of = (first + usize::from(!with_keeper))..(first + SIDE);
        of.min_by(|a, b| {
            let away = |number: &usize| apart(self.players[*number].at, to);
            away(a).total_cmp(&away(b))
        })
        .unwrap_or(first)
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
        let looks = if long > 0.3 {
            toward
        } else {
            way(player.at, (self.ball.at.0, self.ball.at.1)).0
        };
        if looks != (0.0, 0.0) {
            player.facing = looks;
        }
    }

    /// Where somebody without the ball wants to be.
    fn wants(&self, number: usize) -> (f64, f64) {
        let side = side_of(number);
        let (home, ball) = (self.place_of(number), self.ball.at);
        let (long, wide) = self.half_m;
        if Self::is_keeper(number) {
            // Between the ball and the goal, and where a shot will come to.
            let line = -ahead(side) * (long - 0.7);
            let comes = self.ball.velocity.0 * ahead(side) < -3.0 && self.holder.is_none();
            let across = if comes {
                let in_s = ((line - ball.0) / self.ball.velocity.0).max(0.0);
                ball.1 + self.ball.velocity.1 * in_s
            } else {
                ball.1 * self.goal_m.0 / wide
            };
            return (line, across.clamp(-self.goal_m.0, self.goal_m.0));
        }
        if matches!(self.phase, SoccerPhase::Still { .. }) && self.still_s.1 > LIES_STILL_S {
            return home;
        }
        let has_it = self.holder.is_some_and(|by| side_of(by) == side);
        let forward = if has_it { COMES_FORWARD * long } else { 0.0 };
        (
            (home.0 + ball.0 * FOLLOWS.0 + ahead(side) * forward).clamp(-long * 0.92, long * 0.92),
            (home.1 + ball.1 * FOLLOWS.1).clamp(-wide * 0.94, wide * 0.94),
        )
    }

    /// Moves everybody who is played here and has not got the ball.
    fn everybody_goes(&mut self, dt: f64) {
        let ball = (self.ball.at.0, self.ball.at.1);
        // A little ahead of a ball that rolls.
        let meets = (
            ball.0 + self.ball.velocity.0 * 0.45,
            ball.1 + self.ball.velocity.1 * 0.45,
        );
        let mut after: [Option<usize>; 2] = [None; 2];
        match self.phase {
            SoccerPhase::Still { side } => {
                let is_time = self.still_s.0 >= self.still_s.1 * 0.5;
                // A goal kick is the keeper's.
                let near_goal = (ball.0 * ahead(side) + self.half_m.0) < self.half_m.0 * 0.25;
                if is_time {
                    after[side] = Some(self.nearest(side, ball, near_goal));
                }
            }
            SoccerPhase::Play => {
                for (side, after) in after.iter_mut().enumerate() {
                    if self.holder.is_none_or(|by| side_of(by) != side) {
                        let meant = self.meant_for.filter(|to| side_of(*to) == side);
                        *after = meant.or_else(|| Some(self.nearest(side, ball, false)));
                    }
                }
            }
        }
        for number in 0..KICKERS {
            if self.holder == Some(number) {
                continue;
            }
            if after.contains(&Some(number)) {
                let (to, share) = match self.holder {
                    Some(_) => (ball, SHADOWS),
                    None => (meets, 1.0),
                };
                self.go(number, to, self.rules.run_m_s * share, dt);
            } else {
                let to = self.wants(number);
                let far = apart(self.players[number].at, to) > 6.0 * self.scale;
                let m_s = if far || Self::is_keeper(number) {
                    self.rules.run_m_s * 0.85
                } else {
                    self.rules.jog_m_s
                };
                self.go(number, to, m_s, dt);
            }
        }
    }

    /// The ball lies still until one of a side is at it.
    fn waits_for(&mut self, side: usize, dt: f64, events: &mut Vec<SoccerEvent>) {
        self.still_s.0 += dt;
        if self.still_s.0 < self.still_s.1 {
            return;
        }
        let ball = (self.ball.at.0, self.ball.at.1);
        let may = self.still_s.0 - self.still_s.1 > ANYBODYS_AFTER_S;
        let by = (0..KICKERS)
            .filter(|number| may || side_of(*number) == side)
            .find(|number| apart(self.players[*number].at, ball) <= TAKES_M);
        if let Some(by) = by {
            self.phase = SoccerPhase::Play;
            self.gets(by);
            events.push(SoccerEvent::Touched);
        }
    }

    fn gets(&mut self, by: usize) {
        self.holder = Some(by);
        self.touched_at = self.players[by].at;
        self.held_s = 0.0;
        self.thinks_in_s = THINKS_EVERY_S;
        self.last = by;
        self.meant_for = None;
        self.ball.velocity = (0.0, 0.0, 0.0);
    }

    /// Sends the ball off from who has it, along a way, at a speed and so fast upward, in metres
    /// per second.
    fn kick(&mut self, (x, y): (f64, f64), m_s: f64, up_m_s: f64, events: &mut Vec<SoccerEvent>) {
        let Some(by) = self.holder.take() else {
            return;
        };
        self.ball.velocity = (x * m_s, y * m_s, up_m_s);
        self.players[by].lets_go_s = LETS_GO_S;
        self.last = by;
        self.is_tried = false;
        events.push(SoccerEvent::Kicked { by, m_s });
    }

    /// Whoever has the ball runs with it, passes or shoots.
    fn hold(
        &mut self,
        by: usize,
        hand: Option<SoccerHand>,
        dt: f64,
        events: &mut Vec<SoccerEvent>,
    ) {
        if let Some(hand) = hand {
            self.carry(by);
            if hand.kicks {
                let (m_s, up_m_s) = if hand.hard {
                    (self.rules.hard_kick_m_s, self.rules.hard_kick_m_s * 0.16)
                } else {
                    (self.rules.kick_m_s, self.rules.kick_m_s * 0.05)
                };
                self.kick(hand.looks, m_s, up_m_s, events);
            }
            return;
        }
        let here = self.players[by].at;
        let side = side_of(by);
        let goal = self.aims_at(by);
        let (_, goal_m) = way(here, goal);
        if Self::is_keeper(by) {
            self.carry(by);
            if self.held_s >= KEEPER_HOLDS_S {
                let to = self.best_mate(by);
                self.pass(by, to, 0.35, events);
            }
            return;
        }
        let other = self.nearest(1 - side, here, true);
        let (from_other, other_m) = way(self.players[other].at, here);
        // Round whoever comes, and on towards the goal.
        let (toward, _) = way(here, goal);
        let dodge = if other_m < PRESSED_M * 1.5 { 0.9 } else { 0.0 };
        let to = (
            here.0 + (toward.0 + from_other.0 * dodge) * 3.0,
            (here.1 + (toward.1 + from_other.1 * dodge) * 3.0)
                .clamp(-self.half_m.1 * 0.95, self.half_m.1 * 0.95),
        );
        self.go(by, to, self.rules.dribble_m_s, dt);
        self.carry(by);
        self.thinks_in_s -= dt;
        if self.thinks_in_s > 0.0 {
            return;
        }
        self.thinks_in_s = THINKS_EVERY_S;
        let within_m = self.rules.shoots_within_m * self.scale.max(0.5);
        if goal_m < within_m && self.rng.chance(0.25 + 0.6 * (1.0 - goal_m / within_m)) {
            let miss = self.rng.range(-1.0, 1.0) * self.rules.error_share * goal_m;
            let aim = (goal.0, self.rng.range(-0.85, 0.85) * self.goal_m.0 + miss);
            let (toward, long) = way(here, aim);
            let m_s = self.rules.shot_m_s.max(1.0);
            // So that it comes to the line at some height under the bar, or a little over it.
            let (high, in_s) = (self.rng.range(0.1, 1.3) * self.goal_m.1, long / m_s);
            let up_m_s = (high / in_s + 0.5 * G_M_S2 * in_s).clamp(0.0, 9.0);
            self.kick(toward, m_s, up_m_s, events);
        } else if other_m < PRESSED_M && self.rng.chance(PASSES) {
            let to = self.best_mate(by);
            self.pass(by, to, 0.04, events);
        }
    }

    /// Whoever runs with the ball pushes it on with every other step.
    fn runs_with_it(&mut self, events: &mut Vec<SoccerEvent>) {
        let Some(by) = self.holder else { return };
        let player = self.players[by];
        let in_hands = Self::is_keeper(by) && !player.taken;
        if !in_hands && apart(player.at, self.touched_at) >= TOUCHES_EVERY_M {
            self.touched_at = player.at;
            events.push(SoccerEvent::Touched);
        }
    }

    /// The ball runs ahead of who has it.
    fn carry(&mut self, by: usize) {
        let player = self.players[by];
        let ahead_m = DRIBBLES_AHEAD_M;
        let up_m = if Self::is_keeper(by) && !player.taken {
            0.9
        } else {
            self.rules.ball_m
        };
        self.ball.at = (
            player.at.0 + player.facing.0 * ahead_m,
            player.at.1 + player.facing.1 * ahead_m,
            up_m,
        );
    }

    /// Who of their side stands free and well forward.
    fn best_mate(&mut self, by: usize) -> usize {
        let side = side_of(by);
        let here = self.players[by].at;
        let mut best = (f64::NEG_INFINITY, by);
        for number in (side * SIDE + 1)..((side + 1) * SIDE) {
            if number == by {
                continue;
            }
            let at = self.players[number].at;
            let other = self.players[self.nearest(1 - side, at, false)].at;
            let forward = (at.0 - here.0) * ahead(side) / self.half_m.0;
            let free = (apart(at, other) / 8.0).min(1.0);
            let far = apart(at, here) / self.half_m.0;
            let counts =
                forward * 1.6 + free - (far - 0.35).max(0.0) * 2.0 + self.rng.range(0.0, 0.3);
            if counts > best.0 {
                best = (counts, number);
            }
        }
        best.1
    }

    fn pass(&mut self, by: usize, to: usize, lifts: f64, events: &mut Vec<SoccerEvent>) {
        let goes_to = self.players[to];
        let (toward, long) = way(self.players[by].at, goes_to.at);
        // Whoever is played for from outside speaks for themselves.
        if long >= CALLS_FROM_M && !goes_to.taken {
            events.push(SoccerEvent::Wanted { by: to });
        }
        let miss = self.rng.range(-0.11, 0.11);
        let toward = (toward.0 - toward.1 * miss, toward.1 + toward.0 * miss);
        let (a_metre, least, most) = PASS_M_S;
        let m_s = (long * a_metre + least).min(most);
        self.kick(toward, m_s, m_s * lifts, events);
        self.meant_for = Some(to);
    }

    /// Those of the other side who are at the ball may take it.
    fn tackle(&mut self, dt: f64, events: &mut Vec<SoccerEvent>) {
        let Some(by) = self.holder else { return };
        if Self::is_keeper(by) && !self.players[by].taken {
            return;
        }
        let ball = (self.ball.at.0, self.ball.at.1);
        let side = 1 - side_of(by);
        for number in (side * SIDE)..((side + 1) * SIDE) {
            let is_near = apart(self.players[number].at, ball) <= TACKLES_M;
            if is_near
                && self.players[number].lets_go_s <= 0.0
                && self.rng.chance(self.rules.tackles_a_s * dt)
            {
                self.players[by].lets_go_s = LETS_GO_S * 1.5;
                self.gets(number);
                events.push(SoccerEvent::Touched);
                return;
            }
        }
    }

    /// Whoever is at a ball that nobody has takes it.
    fn take(&mut self, events: &mut Vec<SoccerEvent>) {
        if self.holder.is_some() || self.ball.at.2 > TAKES_UNDER_M {
            return;
        }
        let ball = (self.ball.at.0, self.ball.at.1);
        let (x, y, _) = self.ball.velocity;
        // Nobody stops a hard shot by standing near its way.
        let reach_m = TAKES_M / (1.0 + x.hypot(y) / 14.0);
        let by = (0..KICKERS)
            .filter(|number| self.players[*number].lets_go_s <= 0.0)
            .map(|number| (apart(self.players[number].at, ball), number))
            .filter(|(away_m, _)| *away_m <= reach_m)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, by)) = by {
            self.gets(by);
            events.push(SoccerEvent::Touched);
        }
    }

    /// Moves a ball that nobody has.
    fn fly(&mut self, dt: f64, events: &mut Vec<SoccerEvent>) {
        let (vx, vy, vz) = self.ball.velocity;
        let at = &mut self.ball.at;
        *at = (
            at.0 + vx * dt,
            at.1 + vy * dt,
            at.2 + vz * dt - 0.5 * G_M_S2 * dt * dt,
        );
        self.ball.velocity.2 = vz - G_M_S2 * dt;
        if at.2 > self.rules.ball_m {
            return;
        }
        at.2 = self.rules.ball_m;
        if vz < -1.0 {
            let (up, on) = BOUNCE_KEEPS;
            self.ball.velocity = (vx * on, vy * on, -vz * up);
            events.push(SoccerEvent::Bounced { m_s: -vz });
            return;
        }
        let m_s = vx.hypot(vy);
        let slower = (m_s - (m_s * ROLL_SLOWS.0 + ROLL_SLOWS.1) * dt).max(0.0);
        let keeps = if m_s > 1e-6 { slower / m_s } else { 0.0 };
        self.ball.velocity = (vx * keeps, vy * keeps, 0.0);
    }

    /// A keeper tries for a shot that comes within their reach, once.
    fn keep(&mut self, events: &mut Vec<SoccerEvent>) {
        if self.is_tried {
            return;
        }
        let (at, velocity) = (self.ball.at, self.ball.velocity);
        for side in 0..2 {
            let number = side * SIDE;
            let keeper = self.players[number];
            let comes = velocity.0 * ahead(side) < 0.0;
            let before_m = (at.0 - keeper.at.0) * ahead(side);
            if keeper.taken
                || !comes
                || !(-0.2..REACH_M.2).contains(&before_m)
                || (at.1 - keeper.at.1).abs() > REACH_M.0 + self.goal_m.0 * 0.15
                || at.2 > REACH_M.1
            {
                continue;
            }
            self.is_tried = true;
            self.players[number].reaches_s = KEEPER_SEEN_S;
            if self.rng.chance(self.rules.keeper_holds) {
                self.gets(number);
                events.push(SoccerEvent::Held { by: number });
            }
            return;
        }
    }

    /// Sees to a ball that has gone over a line: a goal, or back into play from there.
    fn over_a_line(&mut self, events: &mut Vec<SoccerEvent>) {
        let (x, y, z) = self.ball.at;
        let (long, wide) = self.half_m;
        let radius = self.rules.ball_m;
        if x.abs() <= long + radius && y.abs() <= wide + radius {
            return;
        }
        let from = side_of(self.last);
        self.holder = None;
        if x.abs() > long + radius {
            // The side that attacks the end where it went over.
            let attacks = usize::from(x < 0.0);
            if y.abs() < self.goal_m.0 && z < self.goal_m.1 {
                self.goals[attacks] += 1;
                let goals = self.goals;
                let by = self.last;
                events.push(SoccerEvent::Goal {
                    to: attacks,
                    by,
                    goals,
                });
                if f64::from(goals[attacks]) >= self.rules.goals {
                    events.push(SoccerEvent::Won {
                        side: attacks,
                        goals,
                    });
                    self.goals = [0; 2];
                }
                self.put_down((0.0, 0.0), 1 - attacks, BACK_TO_PLACES_S);
                return;
            }
            let defends = 1 - attacks;
            let end = long * x.signum();
            let (at, to) = if from == attacks {
                let in_m = GOAL_KICK_M * self.scale.max(0.4);
                ((end - in_m * x.signum(), 2.0 * y.signum()), defends)
            } else {
                // A corner.
                let in_m = 0.5;
                (
                    (end - in_m * x.signum(), (wide - in_m) * y.signum()),
                    attacks,
                )
            };
            events.push(SoccerEvent::Out { to });
            self.put_down(at, to, LIES_STILL_S);
        } else {
            let to = 1 - from;
            events.push(SoccerEvent::Out { to });
            let at = (x.clamp(-long, long), (wide - 0.2) * y.signum());
            self.put_down(at, to, LIES_STILL_S);
        }
    }

    fn put_down(&mut self, at: (f64, f64), side: usize, still_s: f64) {
        self.ball.at = (at.0, at.1, self.rules.ball_m);
        self.ball.velocity = (0.0, 0.0, 0.0);
        self.holder = None;
        self.meant_for = None;
        self.phase = SoccerPhase::Still { side };
        self.still_s = (0.0, still_s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    #[test]
    fn two_sides_play_on_a_field_of_any_size_and_both_score() {
        for (scale, seed) in [(1.0, 3), (0.5, 4), (0.3, 5)] {
            let mut game = Soccer::new(SoccerRules::default(), scale, seed);
            let (mut kicks, mut held, mut out, mut won) = (0, 0, 0, 0);
            let (mut touches, mut bounces, mut calls) = (0, 0, 0);
            let mut scored = [0; 2];
            let mut still_s = 0.0_f64;
            for _ in 0..(60 * 60 * 60) {
                for event in game.step(DT, &[None; KICKERS]) {
                    match event {
                        SoccerEvent::Kicked { m_s, .. } => {
                            assert!((1.0..40.0).contains(&m_s), "{m_s}");
                            kicks += 1;
                        }
                        SoccerEvent::Touched => touches += 1,
                        SoccerEvent::Bounced { m_s } => {
                            assert!((1.0..20.0).contains(&m_s), "{m_s}");
                            bounces += 1;
                        }
                        SoccerEvent::Wanted { .. } => calls += 1,
                        SoccerEvent::Held { .. } => held += 1,
                        SoccerEvent::Out { .. } => out += 1,
                        SoccerEvent::Goal { to, .. } => scored[to] += 1,
                        SoccerEvent::Won { .. } => won += 1,
                    }
                }
                let (long, wide) = game.half_m();
                let at = game.ball().at;
                assert!(at.0.abs() < long + 1.0 && at.1.abs() < wide + 1.0, "{at:?}");
                assert!((0.0..14.0).contains(&at.2), "{at:?}");
                for player in game.players() {
                    assert!(player.at.0.abs() < long + 3.0 && player.at.1.abs() < wide + 3.0);
                    let long = player.facing.0.hypot(player.facing.1);
                    assert!((long - 1.0).abs() < 1e-6, "{player:?}");
                }
                let is_still = matches!(game.phase(), SoccerPhase::Still { .. });
                still_s = if is_still { still_s + DT } else { 0.0 };
                assert!(still_s < 30.0, "nobody fetches the ball at {at:?}");
            }
            let told = format!("{scale}: {kicks} kicks, {held} held, {out} out, {scored:?}, {won}");
            assert!(kicks > 200 && held > 3 && out > 3, "{told}");
            assert!(touches > kicks && bounces > 5, "{touches}, {bounces}");
            // On a small field nobody is far off.
            assert!(calls < kicks && (calls > 10 || scale < 1.0), "{calls}");
            assert!(scored[0] > 1 && scored[1] > 1, "{told}");
            assert!(scored[0] + scored[1] < 200, "{told}");
        }
    }

    #[test]
    fn somebody_who_joins_takes_the_ball_runs_with_it_and_scores() {
        let mut game = Soccer::new(SoccerRules::default(), 0.5, 9);
        let mut at = game.place_of(5);
        let (mut kicked, mut scored) = (0, 0);
        for _ in 0..(60 * 60 * 10) {
            let has_it = game.holder() == Some(5);
            let goal = game.aims_at(5);
            let ball = game.ball().at;
            let to = if has_it { goal } else { (ball.0, ball.1) };
            let (toward, long) = way(at, to);
            let m_s = 6.0;
            at = (at.0 + toward.0 * m_s * DT, at.1 + toward.1 * m_s * DT);
            let looks = if toward == (0.0, 0.0) {
                (1.0, 0.0)
            } else {
                toward
            };
            let mut hands = [None; KICKERS];
            hands[5] = Some(SoccerHand {
                at,
                looks,
                kicks: has_it && long < 9.0,
                hard: true,
            });
            for event in game.step(DT, &hands) {
                match event {
                    SoccerEvent::Kicked { by: 5, .. } => kicked += 1,
                    SoccerEvent::Goal { to: 0, by: 5, .. } => scored += 1,
                    _ => {}
                }
            }
        }
        assert!(kicked > 5 && scored > 1, "{kicked} kicks, {scored} goals");
    }

    #[test]
    fn a_ball_over_the_side_goes_to_the_others() {
        let mut game = Soccer::new(SoccerRules::default(), 0.4, 1);
        game.phase = SoccerPhase::Play;
        game.last = 2;
        game.ball.at = (3.0, game.half_m.1 + 0.5, 0.1);
        let mut events = Vec::new();
        game.over_a_line(&mut events);
        assert_eq!(events, [SoccerEvent::Out { to: 1 }]);
        assert_eq!(game.phase(), SoccerPhase::Still { side: 1 });
    }
}
