//! A game of American football among people in a park: six to a side, and nobody is thrown to
//! the ground. Whoever has the ball is stopped by a touch.
//!
//! The middle of the field is at the origin. X runs along it, towards the end that the first
//! side attacks, Y across it and Z up from the grass, all in metres. The side with the ball
//! lines up behind it, its passer takes it and throws it to somebody who has run free, or hands
//! it to the runner beside them. Where the ball is stopped the next try begins. A side that
//! has not gone far enough in its tries gives the ball to the other, and who carries it over
//! the last line has scored.
//!
//! Every place is always filled. Whoever the caller does not play for is played here.

use crate::volleyball::{Ball, G_M_S2, apart};
use ow_math::SeededRng;
use ow_rules::rule_struct;

/// How many there are in a side. The first is the passer, the second has the ball between
/// their feet, and the last runs with it.
pub const SQUAD: usize = 6;
/// How many people play.
pub const GRIDDERS: usize = SQUAD * 2;
/// Half the length of a full field with the strips at both ends, half its width, and how long
/// each of those strips is, in metres.
const HALF_FIELD_M: (f64, f64) = (54.865, 24.385);
const END_M: f64 = 9.144;
/// How far each line across a field is from the next, in metres.
const LINES_APART_M: f64 = 9.144;
/// Where the side with the ball lines up: metres ahead of the ball, and shares of half the
/// width to the right of it.
const FORMS: [(f64, f64); SQUAD] = [
    (-1.5, 0.0),
    (-0.45, 0.0),
    (-0.8, -0.66),
    (-0.8, 0.66),
    (-1.4, 0.36),
    (-4.5, -0.1),
];
/// The same of the other side. The first stays back, the second runs at the passer, and the
/// others each stand before whom they run with.
const FACES: [(f64, f64); SQUAD] = [
    (15.0, 0.0),
    (4.5, -0.07),
    (5.0, -0.62),
    (5.0, 0.62),
    (5.0, 0.32),
    (7.0, -0.16),
];
/// The ways that are run for a pass: metres ahead, then metres ahead and to the middle of the
/// field.
const ROUTES: [[(f64, f64); 2]; 6] = [
    [(4.0, 0.0), (12.0, 9.0)],
    [(9.0, 0.0), (10.0, -6.5)],
    [(11.0, 0.0), (26.0, 10.0)],
    [(14.0, 0.0), (36.0, 1.0)],
    [(9.0, 0.0), (7.5, 1.0)],
    [(3.0, -2.0), (5.0, -8.0)],
];
/// How near to the line somebody in the middle runs at most, as a share of half the width.
const KEEPS_IN: f64 = 0.92;
/// How far back the passer goes with the ball, in metres.
const DROPS_BACK_M: f64 = 5.5;
/// How often the passer makes up their mind, and how long they wait before the first throw,
/// before a hard one and before any at all, in seconds.
const THINKS_EVERY_S: f64 = 0.25;
const WAITS_S: (f64, f64, f64) = (1.5, 3.0, 5.0);
/// How free somebody has to be for an easy throw, and for a hard one, in metres to the nearest
/// of the others.
const FREE_M: (f64, f64) = (2.8, 1.3);
/// Somebody of the other side nearer than this hurries the passer, in metres.
const HURRIED_M: f64 = 2.2;
/// How high the ball leaves the hand, and is caught, in metres.
const FROM_M: f64 = 1.9;
const CAUGHT_M: f64 = 1.35;
/// How near a ball has to come to be caught, how high up, and how near for a player, in metres.
const CATCHES_M: (f64, f64, f64) = (1.1, 2.4, 1.7);
/// How near somebody of the other side has to be to spoil a catch, in metres, and the share of
/// them they spoil.
const SPOILS_M: f64 = 1.4;
const SPOILS: f64 = 0.45;
/// Who a player throws to: those no farther than this from where they look, in radians.
const LOOKS_WITHIN_RAD: f64 = 0.45;
/// How far a player throws where they look if nobody is there, in metres.
const THROWS_M: f64 = 18.0;
/// How much faster somebody with the ball runs away from a touch than straight ahead counts.
const DODGES: f64 = 0.85;
/// How near the runner has to come to the passer to be given the ball, in metres.
const HANDS_OVER_M: f64 = 1.2;
/// Someone this near to their place is in it, in metres, and the most the others wait for a
/// player who is not, in seconds.
const IN_PLACE_M: f64 = 1.2;
const WAITED_FOR_S: f64 = 10.0;
/// The longest one try is played, in seconds.
const PLAYED_FOR_S: f64 = 30.0;
/// Points for being stopped behind the last line of one's own side: the others get them.
const SAFETY_POINTS: u32 = 2;

rule_struct! {
    /// How people play American football on the fields of a town, and how well.
    pub struct FootballRules under "football" {
        /// 1 has people playing; 0 leaves the fields empty.
        enabled: 1.0,
        /// The share of the fields that are in use at any time of the day.
        in_use_share: 0.6,
        /// The points that win.
        points: 21.0,
        /// How many a ball gives that is carried over the last line.
        touchdown_points: 7.0,
        /// How many tries a side has to go far enough.
        tries: 4.0,
        /// How far that is, in metres.
        to_gain_m: 9.144,
        /// How long there is between two tries, in seconds.
        between_s: 7.0,
        /// How fast people run without the ball, in metres per second.
        run_m_s: 6.0,
        /// How fast they run with it, in metres per second.
        carry_m_s: 5.6,
        /// How fast they go back to where they line up, in metres per second.
        jog_m_s: 3.2,
        /// How fast a throw is along the field, in metres per second.
        throw_m_s: 15.0,
        /// How far throws go past where they are meant to at most, in metres for each metre.
        error_share: 0.07,
        /// The share of the balls within reach that somebody holds.
        catches: 0.82,
        /// The share that one of the other side holds.
        intercepts: 0.12,
        /// The share of the tries in which the ball is handed to the runner.
        runs_share: 0.3,
        /// How near somebody has to be to touch whoever has the ball, in metres.
        touch_m: 1.0,
        /// How near to the lines somebody must be to join in, in metres.
        join_m: 4.0,
    }
}

/// Someone playing from outside: where they are and what they ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FootballHand {
    /// Where they stand, along and across the field, in metres.
    pub at: (f64, f64),
    /// Which way they look, as a unit vector along and across the field.
    pub looks: (f64, f64),
    /// Whether they have just asked to throw.
    pub throws: bool,
}

/// Someone on the field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gridder {
    /// Where they are, along and across the field, in metres.
    pub at: (f64, f64),
    /// Which way they face, as a unit vector along and across the field.
    pub facing: (f64, f64),
    /// Whether they are played for from outside.
    pub taken: bool,
    /// Their own speed, in metres per second.
    velocity: (f64, f64),
    /// How much of their way for a pass they have run: 0, 1 or 2 legs.
    leg: usize,
    /// How long their arms are still up, in seconds.
    reaches_s: f64,
    /// Whether they have tried for the ball that is in the air.
    has_tried: bool,
}

impl Gridder {
    /// Whether they reach for the ball with their arms.
    pub fn reaches(&self) -> bool {
        self.reaches_s > 0.0
    }
}

/// How the game stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FootballPhase {
    /// Both sides line up, and the next try begins in so many seconds.
    LinesUp(f64),
    /// Somebody has the ball, or it is in the air.
    Play,
}

/// Why a try has ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stopped {
    /// Somebody touched whoever had the ball.
    Touched,
    /// They ran over a line.
    Out,
    /// Nobody caught it.
    Dropped,
}

/// Something that happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FootballEvent {
    /// A try has begun.
    Begun,
    /// Somebody threw the ball.
    Thrown {
        /// Who.
        by: usize,
    },
    /// Somebody of the side that threw it caught it, or was handed it.
    Caught {
        /// Who.
        by: usize,
    },
    /// Somebody of the other side caught it.
    Intercepted {
        /// Who.
        by: usize,
    },
    /// A try has ended.
    Stopped {
        /// Why.
        how: Stopped,
        /// How far the side has come with it, in metres.
        gained_m: f64,
    },
    /// The side with the ball has gone far enough for new tries.
    FirstTry,
    /// The ball is the other side's now.
    Over {
        /// Whose, 0 or 1.
        to: usize,
    },
    /// It was carried over the last line.
    Touchdown {
        /// For which side it counts, 0 or 1.
        to: usize,
        /// Who had it.
        by: usize,
        /// The points of both sides.
        points: [u32; 2],
    },
    /// A side was stopped behind its own last line.
    Safety {
        /// Who gets the points, 0 or 1.
        to: usize,
        /// The points of both sides.
        points: [u32; 2],
    },
    /// A side has won, and the points begin again.
    Won {
        /// Which, 0 or 1.
        side: usize,
        /// The points of both sides.
        points: [u32; 2],
    },
}

/// Which side somebody is on, 0 or 1.
pub const fn squad_of(number: usize) -> usize {
    number / SQUAD % 2
}

/// A game on one field.
#[derive(Debug, Clone)]
pub struct Football {
    rules: FootballRules,
    half_m: (f64, f64),
    end_m: f64,
    ball: Ball,
    players: [Gridder; GRIDDERS],
    phase: FootballPhase,
    /// Which side has the ball, which try it is, 1 for the first, and how many there are.
    offense: usize,
    tries: u32,
    /// Where the try began and how far the side has to come, along the field, in metres, and
    /// where across it the ball lies.
    line_m: f64,
    gain_to_m: f64,
    spot_m: f64,
    /// How long the try has gone on, and until the passer makes up their mind, in seconds.
    for_s: f64,
    thinks_in_s: f64,
    holder: Option<usize>,
    /// Whether the ball is to be handed to the runner, until it was.
    is_handed: bool,
    /// Who threw the ball, whom it is meant for and where it comes down, while it is in the air.
    thrown: Option<(usize, usize, (f64, f64))>,
    routes: [usize; SQUAD],
    points: [u32; 2],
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

impl Football {
    /// People who have just come to a field, whose size is a share of a full one.
    pub fn new(rules: FootballRules, scale: f64, seed: u64) -> Self {
        let scale = if scale.is_finite() {
            scale.clamp(0.3, 1.0)
        } else {
            1.0
        };
        let mut rng = SeededRng::new(seed);
        let offense = rng.index(2);
        let mut game = Self {
            rules,
            half_m: (HALF_FIELD_M.0 * scale, HALF_FIELD_M.1 * scale),
            end_m: END_M * scale,
            ball: Ball {
                at: (0.0, 0.0, 0.1),
                velocity: (0.0, 0.0, 0.0),
            },
            players: [Gridder {
                at: (0.0, 0.0),
                facing: (1.0, 0.0),
                taken: false,
                velocity: (0.0, 0.0),
                leg: 0,
                reaches_s: 0.0,
                has_tried: false,
            }; GRIDDERS],
            phase: FootballPhase::LinesUp(rules.between_s),
            offense,
            tries: 1,
            line_m: 0.0,
            gain_to_m: 0.0,
            spot_m: 0.0,
            for_s: 0.0,
            thinks_in_s: 0.0,
            holder: None,
            is_handed: false,
            thrown: None,
            routes: [0; SQUAD],
            points: [0; 2],
            rng,
        };
        // Whoever comes by finds them in the middle of a game.
        game.begins_from(offense, 0.0);
        for number in 0..GRIDDERS {
            game.players[number].at = game.place_of(number);
            game.players[number].facing = (ahead(squad_of(number)), 0.0);
        }
        game
    }

    /// The ball.
    pub fn ball(&self) -> Ball {
        self.ball
    }

    /// Everyone there, the first side first.
    pub fn players(&self) -> &[Gridder; GRIDDERS] {
        &self.players
    }

    /// How the game stands.
    pub fn phase(&self) -> FootballPhase {
        self.phase
    }

    /// Who has the ball.
    pub fn holder(&self) -> Option<usize> {
        self.holder
    }

    /// Which side began the try with the ball, 0 or 1, and which try it is, 1 for the first.
    pub fn attempt(&self) -> (usize, u32) {
        (self.offense, self.tries)
    }

    /// The points of both sides.
    pub fn points(&self) -> [u32; 2] {
        self.points
    }

    /// Half the length and half the width of the field, in metres.
    pub fn half_m(&self) -> (f64, f64) {
        self.half_m
    }

    /// Where a ball in the air comes down, and who it is meant for.
    pub fn comes_to(&self) -> Option<((f64, f64), usize)> {
        self.thrown.map(|(_, to, at)| (at, to))
    }

    /// Whether somebody is the passer of the side with the ball and still has it behind the
    /// line.
    pub fn may_throw(&self, number: usize) -> bool {
        let side = squad_of(number);
        self.phase == FootballPhase::Play
            && self.holder == Some(number)
            && side == self.offense
            && (self.players[number].at.0 - self.line_m) * ahead(side) < 0.5
    }

    /// The middle of the last line that somebody's side attacks, along and across, in metres.
    pub fn aims_at(&self, number: usize) -> (f64, f64) {
        let over = self.half_m.0 - self.end_m * 0.5;
        let across = self.players[number % GRIDDERS].at.1;
        (ahead(squad_of(number)) * over, across)
    }

    /// Where somebody lines up for the next try, along and across the field, in metres.
    pub fn place_of(&self, number: usize) -> (f64, f64) {
        let number = number % GRIDDERS;
        let side = squad_of(number);
        let toward = ahead(self.offense);
        let forms = if side == self.offense { FORMS } else { FACES };
        let (on, across) = forms[number % SQUAD];
        let (long, wide) = self.half_m;
        // What is to the right of one side is to the left of the other.
        let across = across * wide * toward;
        let middle = self.spot_m * (1.0 - across.abs() / wide);
        (
            (self.line_m + on * toward).clamp(-long + 0.5, long - 0.5),
            (across + middle).clamp(-wide * 0.96, wide * 0.96),
        )
    }

    /// Goes on for `dt` seconds. `hands` are those played for from outside, by their number; the
    /// rest are played here. Gives what happened.
    pub fn step(
        &mut self,
        dt: f64,
        hands: &[Option<FootballHand>; GRIDDERS],
    ) -> Vec<FootballEvent> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        for (player, hand) in self.players.iter_mut().zip(hands) {
            player.taken = hand.is_some();
            player.reaches_s = (player.reaches_s - dt).max(0.0);
            if let Some(hand) = hand {
                let went = (hand.at.0 - player.at.0, hand.at.1 - player.at.1);
                let m_s = (went.0 / dt).hypot(went.1 / dt).max(1e-6);
                // Whoever has just joined has not run here at that speed.
                let share = (self.rules.run_m_s * 1.5 / m_s).min(1.0) / dt;
                player.velocity = (went.0 * share, went.1 * share);
                player.at = hand.at;
                player.facing = hand.looks;
            }
        }
        match self.phase {
            FootballPhase::LinesUp(left_s) => self.line_up(left_s - dt, dt, &mut events),
            FootballPhase::Play => {
                self.for_s += dt;
                self.everybody_goes(dt);
                if let Some(by) = self.holder {
                    self.hold(by, hands[by], dt, &mut events);
                } else {
                    self.fly(dt, &mut events);
                }
                self.ends(&mut events);
            }
        }
        events
    }

    fn go(&mut self, number: usize, to: (f64, f64), m_s: f64, dt: f64) {
        let ball = (self.ball.at.0, self.ball.at.1);
        let (long, wide) = self.half_m;
        // Only whoever has the ball has a reason to run off the field.
        let to = if self.holder == Some(number) {
            to
        } else {
            (to.0.clamp(-long, long), to.1.clamp(-wide, wide))
        };
        let player = &mut self.players[number];
        if player.taken {
            return;
        }
        let (toward, long) = way(player.at, to);
        let step = (m_s * dt).min(long);
        player.at.0 += toward.0 * step;
        player.at.1 += toward.1 * step;
        player.velocity = (toward.0 * step / dt, toward.1 * step / dt);
        let looks = if long > 0.25 {
            toward
        } else {
            way(player.at, ball).0
        };
        if looks != (0.0, 0.0) {
            player.facing = looks;
        }
    }

    /// Everybody goes to where they line up, and the try begins once they are there.
    fn line_up(&mut self, left_s: f64, dt: f64, events: &mut Vec<FootballEvent>) {
        self.phase = FootballPhase::LinesUp(left_s);
        for number in 0..GRIDDERS {
            let to = self.place_of(number);
            let is_far = apart(self.players[number].at, to) > 12.0;
            let m_s = if is_far {
                self.rules.run_m_s
            } else {
                self.rules.jog_m_s
            };
            self.go(number, to, m_s, dt);
            if !self.players[number].taken && apart(self.players[number].at, to) < 0.25 {
                self.players[number].facing = (ahead(squad_of(number)), 0.0);
            }
        }
        // The ball lies where the try begins, as soon as somebody is there to put it down.
        let at = (self.line_m, self.spot_m);
        let from = (self.ball.at.0, self.ball.at.1);
        let (toward, long) = way(from, at);
        let step = (self.rules.run_m_s * 1.6 * dt).min(long);
        let up_m = if long > 0.5 { 0.9 } else { 0.1 };
        self.ball.at = (from.0 + toward.0 * step, from.1 + toward.1 * step, up_m);
        self.ball.velocity = (0.0, 0.0, 0.0);
        let is_ready = (0..GRIDDERS).all(|number| {
            let is_near = apart(self.players[number].at, self.place_of(number)) < IN_PLACE_M;
            is_near || (self.players[number].taken && left_s < -WAITED_FOR_S)
        });
        // Nobody waits for a player who does not have to be anywhere.
        let passer = self.offense * SQUAD;
        let others = (0..GRIDDERS).filter(|number| !self.players[*number].taken);
        let are_ready = others
            .into_iter()
            .all(|number| apart(self.players[number].at, self.place_of(number)) < IN_PLACE_M);
        let begins = is_ready || (are_ready && !self.players[passer].taken);
        if left_s > 0.0 || long > 0.3 || !begins {
            return;
        }
        self.phase = FootballPhase::Play;
        self.for_s = 0.0;
        self.thinks_in_s = WAITS_S.0;
        self.holder = Some(passer);
        self.thrown = None;
        let runner = passer + SQUAD - 1;
        self.is_handed = !self.players[passer].taken
            && !self.players[runner].taken
            && self.rng.chance(self.rules.runs_share);
        for route in &mut self.routes {
            *route = self.rng.index(ROUTES.len());
        }
        for player in &mut self.players {
            player.leg = 0;
            player.has_tried = false;
        }
        events.push(FootballEvent::Begun);
    }

    /// Who of a side is nearest to a place, and how far off they are, in metres.
    fn nearest(&self, side: usize, to: (f64, f64)) -> (usize, f64) {
        let of = (side * SQUAD)..((side + 1) * SQUAD);
        of.map(|number| (number, apart(self.players[number].at, to)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or((side * SQUAD, f64::INFINITY))
    }

    /// Where somebody of the side with the ball is to run for a pass, by the leg they are on.
    fn route(&self, number: usize, leg: usize) -> (f64, f64) {
        let (from, toward) = (self.place_of(number), ahead(self.offense));
        let legs = ROUTES[self.routes[number % SQUAD] % ROUTES.len()];
        let (on, inward) = legs[leg.min(1)];
        let to_middle = if from.1 > 0.0 { -1.0 } else { 1.0 };
        let (long, wide) = self.half_m;
        (
            (from.0 + on * toward).clamp(-long * 0.97, long * 0.97),
            (from.1 + inward * to_middle).clamp(-wide * KEEPS_IN, wide * KEEPS_IN),
        )
    }

    /// Moves everybody who is played here and has not got the ball.
    fn everybody_goes(&mut self, dt: f64) {
        let run_m_s = self.rules.run_m_s;
        let carrier = self.holder.map(|by| (by, self.players[by]));
        let is_running = carrier.is_some_and(|(by, _)| !self.may_throw(by));
        for number in 0..GRIDDERS {
            if self.holder == Some(number) {
                continue;
            }
            let here = self.players[number].at;
            let side = squad_of(number);
            let seat = number % SQUAD;
            if let Some((_, meant_for, at)) = self.thrown {
                // Whoever it is meant for goes to where it comes down, and so do those near.
                let is_one = number == meant_for;
                let comes_near = side != self.offense && apart(here, at) < 9.0;
                let (to, share) = if is_one {
                    (at, 1.0)
                } else if comes_near {
                    (at, 0.9)
                } else {
                    (self.route(number, self.players[number].leg), 0.7)
                };
                let to = if side != self.offense && !comes_near {
                    at
                } else {
                    to
                };
                self.go(number, to, run_m_s * share, dt);
                continue;
            }
            let (by, carrier) = match carrier {
                Some(carrier) => carrier,
                None => continue,
            };
            if is_running {
                if squad_of(by) == side {
                    // With them, a little behind and to the side.
                    let across = if here.1 > carrier.at.1 { 4.0 } else { -4.0 };
                    let to = (carrier.at.0 - ahead(side) * 2.0, carrier.at.1 + across);
                    self.go(number, to, run_m_s * 0.75, dt);
                } else {
                    // To where they will be.
                    let in_s = (apart(here, carrier.at) / (run_m_s * 1.6)).min(2.0);
                    let to = (
                        carrier.at.0 + carrier.velocity.0 * in_s,
                        carrier.at.1 + carrier.velocity.1 * in_s,
                    );
                    self.go(number, to, run_m_s, dt);
                }
                continue;
            }
            if side == self.offense {
                let (to, share) = match seat {
                    // Between the passer and whoever runs at them.
                    1 => {
                        let rusher = self.players[(1 - side) * SQUAD + 1].at;
                        let to = (
                            (carrier.at.0 + rusher.0) * 0.5,
                            (carrier.at.1 + rusher.1) * 0.5,
                        );
                        (to, 0.6)
                    }
                    5 if self.is_handed => (carrier.at, 0.8),
                    _ => {
                        let leg = self.players[number].leg;
                        let to = self.route(number, leg);
                        if leg < 2 && apart(here, to) < 0.6 {
                            self.players[number].leg += 1;
                        }
                        (to, 0.95)
                    }
                };
                self.go(number, to, run_m_s * share, dt);
                continue;
            }
            let toward = ahead(self.offense);
            let (to, share) = match seat {
                0 => {
                    // Behind everybody, in the middle of them.
                    let deepest = (2..SQUAD)
                        .map(|seat| self.players[self.offense * SQUAD + seat].at)
                        .max_by(|a, b| (a.0 * toward).total_cmp(&(b.0 * toward)))
                        .unwrap_or(carrier.at);
                    let on = deepest.0 * toward + 6.0;
                    let on = on.max(self.line_m * toward + FACES[0].0);
                    ((on.min(self.half_m.0) * toward, deepest.1 * 0.5), 0.85)
                }
                1 => (carrier.at, if self.for_s > 1.0 { 0.62 } else { 0.25 }),
                _ => {
                    // Beside the one they run with, a little behind what those do.
                    let with = self.players[self.offense * SQUAD + seat];
                    let to = (
                        with.at.0 + toward * 1.2 - with.velocity.0 * 0.25,
                        with.at.1 - with.velocity.1 * 0.25,
                    );
                    (to, 0.93)
                }
            };
            self.go(number, to, run_m_s * share, dt);
        }
    }

    /// How free somebody of the side with the ball is for a throw, in metres to the nearest of
    /// the others, and how much they gain by it.
    fn worth(&self, number: usize) -> (f64, f64) {
        let player = self.players[number];
        let soon = (
            player.at.0 + player.velocity.0 * 0.6,
            player.at.1 + player.velocity.1 * 0.6,
        );
        let free_m = self.nearest(1 - self.offense, soon).1;
        let gains_m = (soon.0 - self.line_m) * ahead(self.offense);
        let waits = if player.taken { 3.0 } else { 0.0 };
        (free_m, free_m.min(6.0) * 1.5 + gains_m * 0.25 + waits)
    }

    /// Whoever has the ball throws it, hands it over or runs with it.
    fn hold(
        &mut self,
        by: usize,
        hand: Option<FootballHand>,
        dt: f64,
        events: &mut Vec<FootballEvent>,
    ) {
        let side = squad_of(by);
        if let Some(hand) = hand {
            if hand.throws && self.may_throw(by) {
                self.throw_where(by, hand.looks, events);
                return;
            }
            self.carry(by);
            return;
        }
        if !self.may_throw(by) {
            self.run(by, dt);
            self.carry(by);
            return;
        }
        let here = self.players[by].at;
        let runner = side * SQUAD + SQUAD - 1;
        if self.is_handed {
            if apart(self.players[runner].at, here) < HANDS_OVER_M {
                self.is_handed = false;
                self.holder = Some(runner);
                // From here on they run, wherever the line is.
                self.thinks_in_s = f64::INFINITY;
                events.push(FootballEvent::Caught { by: runner });
            }
            self.carry(self.holder.unwrap_or(by));
            return;
        }
        if self.thinks_in_s.is_infinite() {
            self.run(by, dt);
            self.carry(by);
            return;
        }
        let place = (self.line_m - ahead(side) * DROPS_BACK_M, self.spot_m);
        let (from_other, other_m) = {
            let (other, other_m) = self.nearest(1 - side, here);
            (way(self.players[other].at, here).0, other_m)
        };
        let to = if other_m < HURRIED_M * 1.6 {
            (here.0 + from_other.0 * 2.0, here.1 + from_other.1 * 2.0)
        } else {
            place
        };
        let long = self.half_m.0;
        let to = (to.0.clamp(-long * 0.98, long * 0.98), to.1);
        self.go(by, to, self.rules.run_m_s * 0.6, dt);
        self.players[by].facing = (ahead(side), 0.0);
        self.carry(by);
        self.thinks_in_s -= dt;
        if self.thinks_in_s > 0.0 {
            return;
        }
        self.thinks_in_s = THINKS_EVERY_S;
        let best = (side * SQUAD + 2..(side + 1) * SQUAD)
            .map(|number| (number, self.worth(number)))
            .max_by(|a, b| a.1.1.total_cmp(&b.1.1));
        let Some((to, (free_m, _))) = best else {
            return;
        };
        let (_, hard_s, any_s) = WAITS_S;
        let needs_m = if self.for_s > hard_s {
            FREE_M.1
        } else {
            FREE_M.0
        };
        if free_m > needs_m || self.for_s > any_s || other_m < HURRIED_M {
            self.throw_to(by, to, events);
        }
    }

    /// Runs with the ball, round whoever comes.
    fn run(&mut self, by: usize, dt: f64) {
        let side = squad_of(by);
        let here = self.players[by].at;
        let mut to = (ahead(side), 0.0);
        for other in (1 - side) * SQUAD..(2 - side) * SQUAD {
            let (from, far_m) = way(self.players[other].at, here);
            // Those behind are left behind.
            let is_before = (self.players[other].at.0 - here.0) * ahead(side) > -1.0;
            if far_m < 7.0 && is_before {
                let counts = DODGES * (1.0 - far_m / 7.0);
                to.0 += from.0 * counts * 0.6;
                to.1 += from.1 * counts * 1.6;
            }
        }
        // Away from the lines at the sides.
        let wide = self.half_m.1;
        let beside = (here.1 / wide).powi(5);
        to.1 -= beside * 1.5;
        // Nobody runs back.
        to.0 = (to.0 * ahead(side)).max(0.25) * ahead(side);
        let long = to.0.hypot(to.1).max(1e-6);
        let to = (here.0 + to.0 / long * 3.0, here.1 + to.1 / long * 3.0);
        self.go(by, to, self.rules.carry_m_s, dt);
    }

    /// The ball is in the arm of whoever has it.
    fn carry(&mut self, by: usize) {
        let player = self.players[by];
        let (x, y) = player.facing;
        self.ball.at = (
            player.at.0 + x * 0.22 + y * 0.2,
            player.at.1 + y * 0.22 - x * 0.2,
            1.15,
        );
        self.ball.velocity = (0.0, 0.0, 0.0);
    }

    /// A player throws to whom they look at, or that way if nobody is there.
    fn throw_where(&mut self, by: usize, looks: (f64, f64), events: &mut Vec<FootballEvent>) {
        let here = self.players[by].at;
        let side = squad_of(by);
        let seen = (side * SQUAD..(side + 1) * SQUAD)
            .filter(|number| *number != by)
            .map(|number| {
                let (toward, far_m) = way(here, self.players[number].at);
                let cos = (toward.0 * looks.0 + toward.1 * looks.1).clamp(-1.0, 1.0);
                (number, cos.acos(), far_m)
            })
            .filter(|(_, off_rad, far_m)| *off_rad < LOOKS_WITHIN_RAD && *far_m > 2.0)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((to, ..)) = seen {
            self.throw_to(by, to, events);
            return;
        }
        let at = (here.0 + looks.0 * THROWS_M, here.1 + looks.1 * THROWS_M);
        let to = (side * SQUAD..(side + 1) * SQUAD)
            .filter(|number| *number != by)
            .min_by(|a, b| {
                let away = |number: &usize| apart(self.players[*number].at, at);
                away(a).total_cmp(&away(b))
            });
        self.throw(by, (to.unwrap_or(by), at), events);
    }

    /// Throws to where somebody will be.
    fn throw_to(&mut self, by: usize, to: usize, events: &mut Vec<FootballEvent>) {
        let here = self.players[by].at;
        let meant = self.players[to];
        let mut at = meant.at;
        for _ in 0..3 {
            let in_s = self.flies_s(apart(here, at));
            at = (
                meant.at.0 + meant.velocity.0 * in_s,
                meant.at.1 + meant.velocity.1 * in_s,
            );
        }
        let (long, wide) = self.half_m;
        let miss_m = apart(here, at) * self.rules.error_share;
        let at = (
            at.0.clamp(-long * 0.98, long * 0.98) + self.rng.range(-miss_m, miss_m),
            at.1.clamp(-wide * 0.97, wide * 0.97) + self.rng.range(-miss_m, miss_m),
        );
        self.throw(by, (to, at), events);
    }

    /// How long a throw so far is in the air, in seconds.
    fn flies_s(&self, far_m: f64) -> f64 {
        // A short one is thrown more gently.
        let m_s = self.rules.throw_m_s.max(1.0) * (0.55 + 0.45 * (far_m / 20.0).min(1.25));
        (far_m / m_s).max(0.25)
    }

    fn throw(&mut self, by: usize, (to, at): (usize, (f64, f64)), events: &mut Vec<FootballEvent>) {
        let here = self.players[by].at;
        let in_s = self.flies_s(apart(here, at));
        self.holder = None;
        self.players[by].reaches_s = 0.5;
        self.ball.at = (here.0, here.1, FROM_M);
        self.ball.velocity = (
            (at.0 - here.0) / in_s,
            (at.1 - here.1) / in_s,
            (CAUGHT_M - FROM_M) / in_s + 0.5 * G_M_S2 * in_s,
        );
        self.thrown = Some((by, to, at));
        for player in &mut self.players {
            player.has_tried = false;
        }
        self.players[by].has_tried = true;
        events.push(FootballEvent::Thrown { by });
    }

    /// The ball is in the air until somebody has it or it falls.
    fn fly(&mut self, dt: f64, events: &mut Vec<FootballEvent>) {
        let (vx, vy, vz) = self.ball.velocity;
        let at = self.ball.at;
        self.ball.at = (
            at.0 + vx * dt,
            at.1 + vy * dt,
            at.2 + vz * dt - 0.5 * G_M_S2 * dt * dt,
        );
        self.ball.velocity.2 = vz - G_M_S2 * dt;
        let at = self.ball.at;
        let offense = self.offense;
        if at.2 <= 0.1 {
            self.ball.at.2 = 0.1;
            self.stop(Stopped::Dropped, events);
            return;
        }
        if at.2 > CATCHES_M.1 {
            return;
        }
        let plan = (at.0, at.1);
        let near = (0..GRIDDERS)
            .filter(|number| !self.players[*number].has_tried)
            .map(|number| (number, apart(self.players[number].at, plan)))
            .filter(|(number, far_m)| {
                let player = &self.players[*number];
                let reach_m = if player.taken {
                    CATCHES_M.2
                } else {
                    CATCHES_M.0
                };
                *far_m < reach_m
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((by, far_m)) = near else { return };
        // They wait until it is as near as it comes.
        let (vx, vy, _) = self.ball.velocity;
        let to = self.players[by].at;
        let comes_nearer = (to.0 - at.0) * vx + (to.1 - at.1) * vy > 0.0;
        if comes_nearer && far_m > 0.45 {
            return;
        }
        self.players[by].has_tried = true;
        self.players[by].reaches_s = 0.5;
        let side = squad_of(by);
        let chance = if side == offense {
            let is_spoilt = self.nearest(1 - side, to).1 < SPOILS_M;
            let share = if is_spoilt { 1.0 - SPOILS } else { 1.0 };
            self.rules.catches * share
        } else {
            self.rules.intercepts
        };
        let chance = if self.players[by].taken {
            chance.max(0.5) + 0.25
        } else {
            chance
        };
        if !self.rng.chance(chance.min(1.0)) {
            return;
        }
        self.holder = Some(by);
        self.thrown = None;
        self.thinks_in_s = f64::INFINITY;
        events.push(if side == offense {
            FootballEvent::Caught { by }
        } else {
            FootballEvent::Intercepted { by }
        });
    }

    /// Sees whether the one with the ball has scored, was touched or has run out.
    fn ends(&mut self, events: &mut Vec<FootballEvent>) {
        let Some(by) = self.holder else { return };
        let side = squad_of(by);
        let at = self.players[by].at;
        let (long, wide) = self.half_m;
        if at.0 * ahead(side) >= long - self.end_m && at.1.abs() <= wide {
            self.scored(by, events);
            return;
        }
        if at.1.abs() > wide || at.0.abs() > long {
            self.stop(Stopped::Out, events);
            return;
        }
        let (other, far_m) = self.nearest(1 - side, at);
        let reach_m = if self.players[other].taken {
            self.rules.touch_m * 1.5
        } else {
            self.rules.touch_m
        };
        if far_m < reach_m || self.for_s > PLAYED_FOR_S {
            self.stop(Stopped::Touched, events);
        }
    }

    fn counts(&mut self, side: usize, points: u32, events: &mut Vec<FootballEvent>) -> [u32; 2] {
        self.points[side] += points;
        let all = self.points;
        if f64::from(all[side]) >= self.rules.points {
            events.push(FootballEvent::Won { side, points: all });
            self.points = [0; 2];
        }
        all
    }

    fn scored(&mut self, by: usize, events: &mut Vec<FootballEvent>) {
        let to = squad_of(by);
        let points = self.rules.touchdown_points.clamp(0.0, 100.0) as u32;
        let mut after = Vec::new();
        let points = self.counts(to, points, &mut after);
        events.push(FootballEvent::Touchdown { to, by, points });
        events.append(&mut after);
        self.begins_from(1 - to, self.own_third(1 - to));
    }

    /// Where a side begins that is given the ball after the others have scored, along the
    /// field, in metres.
    fn own_third(&self, side: usize) -> f64 {
        -ahead(side) * (self.half_m.0 - self.end_m) * 0.5
    }

    /// Ends a try where the ball is.
    fn stop(&mut self, how: Stopped, events: &mut Vec<FootballEvent>) {
        let has_it = self.holder.map_or(self.offense, squad_of);
        let toward = ahead(has_it);
        let at = match (how, self.holder) {
            (Stopped::Dropped, _) | (_, None) => (self.line_m, self.spot_m),
            (_, Some(by)) => self.players[by].at,
        };
        let gained_m = (at.0 - self.line_m) * ahead(self.offense);
        let goal_m = self.half_m.0 - self.end_m;
        events.push(FootballEvent::Stopped { how, gained_m });
        if at.0 * toward <= -goal_m && self.holder.is_some() {
            let to = 1 - has_it;
            let mut after = Vec::new();
            let points = self.counts(to, SAFETY_POINTS, &mut after);
            events.push(FootballEvent::Safety { to, points });
            events.append(&mut after);
            self.begins_from(to, self.own_third(to));
            return;
        }
        if has_it != self.offense {
            events.push(FootballEvent::Over { to: has_it });
            self.begins_from(has_it, at.0);
            self.spot(at.1);
            return;
        }
        if (at.0 - self.gain_to_m) * toward >= 0.0 {
            events.push(FootballEvent::FirstTry);
            self.begins_from(has_it, at.0);
            self.spot(at.1);
            return;
        }
        if f64::from(self.tries) >= self.rules.tries.max(1.0) {
            let to = 1 - has_it;
            events.push(FootballEvent::Over { to });
            self.begins_from(to, at.0);
            self.spot(at.1);
            return;
        }
        self.tries += 1;
        self.lies_at(at.0);
        self.spot(at.1);
    }

    fn spot(&mut self, across_m: f64) {
        // A try begins no nearer to the side than a third of the way.
        let most = self.half_m.1 / 3.0;
        self.spot_m = across_m.clamp(-most, most);
    }

    /// The next try begins so far along the field.
    fn lies_at(&mut self, along_m: f64) {
        let most = self.half_m.0 - self.end_m - 1.0;
        self.line_m = along_m.clamp(-most, most);
        self.phase = FootballPhase::LinesUp(self.rules.between_s);
        self.holder = None;
        self.thrown = None;
        self.is_handed = false;
    }

    /// A side has its first try from so far along the field.
    fn begins_from(&mut self, side: usize, along_m: f64) {
        self.offense = side;
        self.tries = 1;
        self.spot_m = 0.0;
        self.lies_at(along_m);
        let goal_m = self.half_m.0 - self.end_m;
        let gain = self.line_m * ahead(side) + self.rules.to_gain_m;
        self.gain_to_m = gain.min(goal_m) * ahead(side);
    }

    /// How far the side with the ball has still to come in its tries, in metres.
    pub fn to_gain_m(&self) -> f64 {
        ((self.gain_to_m - self.line_m) * ahead(self.offense)).max(0.0)
    }

    /// How far it is from one line across the field to the next, in metres.
    pub const fn lines_apart_m() -> f64 {
        LINES_APART_M
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 30.0;
    const NOBODY: [Option<FootballHand>; GRIDDERS] = [None; GRIDDERS];

    #[test]
    fn two_sides_move_the_ball_up_and_down_and_score() {
        let (mut thrown, mut caught, mut lost, mut scored, mut won) = (0, 0, 0, 0, 0);
        let (mut tries, mut gained_m) = (0, 0.0);
        for seed in 0..6 {
            let mut game = Football::new(FootballRules::default(), 1.0, seed);
            for _ in 0..(900.0 / DT) as u32 {
                let was = game.players;
                let ball = game.ball.at;
                for event in game.step(DT, &NOBODY) {
                    match event {
                        FootballEvent::Thrown { .. } => thrown += 1,
                        FootballEvent::Caught { .. } => caught += 1,
                        FootballEvent::Intercepted { .. } => lost += 1,
                        FootballEvent::Touchdown { .. } => scored += 1,
                        FootballEvent::Won { .. } => won += 1,
                        FootballEvent::Stopped { gained_m: by_m, .. } => {
                            tries += 1;
                            gained_m += by_m;
                        }
                        _ => {}
                    }
                }
                for (was, is) in was.iter().zip(&game.players) {
                    assert!(apart(was.at, is.at) < 6.5 * DT, "{was:?} {is:?}");
                    assert!(is.at.0.abs() < 56.5 && is.at.1.abs() < 26.0, "{is:?}");
                }
                let went = (game.ball.at.0 - ball.0).hypot(game.ball.at.1 - ball.1);
                assert!(went < 1.9, "the ball leapt {went} m");
            }
        }
        println!(
            "{tries} tries, {thrown} thrown, {caught} caught, {lost} lost, {scored} scored, \
             {won} won, {:.1} m a try",
            gained_m / f64::from(tries)
        );
        assert!(tries > 250, "{tries}");
        assert!(
            caught * 2 > thrown && caught < tries,
            "{caught} of {thrown}"
        );
        assert!(lost * 6 < thrown, "{lost} of {thrown}");
        assert!(
            (12..tries / 5).contains(&scored) && won > 0,
            "{scored}, {won}"
        );
        assert!((2.5..11.0).contains(&(gained_m / f64::from(tries))));
    }

    #[test]
    fn a_player_who_runs_free_is_thrown_to_and_a_passer_throws_where_they_look() {
        let (mut caught, mut threw, mut held) = (0, 0, 0);
        for (seed, seat) in (0..8).flat_map(|seed| [(seed, 2), (seed, 0)]) {
            let mut game = Football::new(FootballRules::default(), 1.0, seed);
            let mut at = game.players[seat].at;
            for _ in 0..(120.0 / DT) as u32 {
                let mut hands = NOBODY;
                let is_ours = game.offense == 0;
                let to = match game.phase {
                    FootballPhase::LinesUp(_) => game.place_of(seat),
                    FootballPhase::Play if seat == 0 => at,
                    FootballPhase::Play => match game.comes_to() {
                        Some((to, _)) if is_ours => to,
                        _ => (game.line_m + 20.0, -12.0),
                    },
                };
                let (toward, long) = way(at, to);
                let step = (5.8 * DT).min(long);
                at = (at.0 + toward.0 * step, at.1 + toward.1 * step);
                let mut throws = false;
                let mut looks = (1.0, 0.0);
                if game.may_throw(seat) && game.for_s > 1.8 {
                    let mate = game.players[3].at;
                    looks = way(at, mate).0;
                    throws = true;
                }
                hands[seat] = Some(FootballHand { at, looks, throws });
                for event in game.step(DT, &hands) {
                    match event {
                        FootballEvent::Caught { by } if by == seat => caught += 1,
                        FootballEvent::Caught { .. } if seat == 0 && is_ours => held += 1,
                        FootballEvent::Thrown { by: 0 } if seat == 0 => threw += 1,
                        _ => {}
                    }
                }
            }
        }
        assert!(caught > 5, "{caught}");
        assert!(threw > 20 && held * 3 > threw, "{held} of {threw}");
    }

    #[test]
    fn four_tries_that_come_to_nothing_give_the_ball_away() {
        let mut game = Football::new(FootballRules::default(), 1.0, 3);
        game.begins_from(0, 0.0);
        let mut events = Vec::new();
        for _ in 0..4 {
            assert_eq!(game.offense, 0);
            game.stop(Stopped::Dropped, &mut events);
        }
        assert_eq!(events.last(), Some(&FootballEvent::Over { to: 1 }));
        assert_eq!((game.offense, game.tries), (1, 1));
        // Far enough, and there are new tries.
        game.holder = Some(SQUAD);
        game.players[SQUAD].at = (-12.0, 0.0);
        game.tries = 4;
        events.clear();
        game.stop(Stopped::Touched, &mut events);
        assert_eq!(events.last(), Some(&FootballEvent::FirstTry));
        assert_eq!((game.offense, game.tries), (1, 1));
    }
}
