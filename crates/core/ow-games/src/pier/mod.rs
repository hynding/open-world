//! The games of a pier: stalls where things are thrown for prizes, and the machines of an
//! arcade.
//!
//! Every game is seen from where it is played: X runs to the right of whoever plays, Y up
//! from the floor and -Z away from them, with its zero on the floor under the front edge of
//! the counter or the machine, all in metres. A game knows only that. Whoever runs it says
//! what the player's hands do ([`PierHands`]) and shows what moves ([`PierPart`]).

mod claw;
mod gophers;
mod regular;
mod roller;
mod screen;
mod stall;

pub use claw::{CLAW_FLOOR_M, CLAW_REACH_M};
pub use gophers::{GOPHER_TOP_M, gopher_hole_at};
pub use regular::PierRegular;
pub use roller::{ROLLER_CUPS, ROLLER_LANE_M, RollerCup, roller_board_at};
pub use screen::{SCREEN_CELLS, SCREEN_HIGH, SCREEN_WIDE, Screen, ScreenTint};
pub use stall::{BALLOON_M, BOTTLE_M, BOTTLES_AT_M, NECKS, neck_at, pier_balloon_at};

use claw::Claw;
use gophers::Gophers;
use ow_math::{DVec3, Quat, SeededRng};
use ow_rules::rule_struct;
use roller::Roller;
use screen::{Bricks, Worm};
use stall::Stall;

rule_struct! {
    /// The games of the pier.
    pub struct PierRules under "pier" {
        /// 1 has the stalls and the machines work; 0 has them stand there.
        enabled: 1.0,
        /// The hour the stalls and the arcade open, 0 to 24.
        from_hour: 10.0 => (0.0, 24.0),
        /// The hour they shut, 0 to 24.
        until_hour: 23.0 => (0.0, 24.0),
        /// What a go at a stall costs, in dollars.
        stall_price: 5.0 => (0.0, 1000.0),
        /// What a go at a machine costs, in dollars.
        machine_price: 1.0 => (0.0, 1000.0),
        /// How long the power of a throw takes to rise, and then again to fall, in seconds.
        rises_s: 1.2 => (0.2, 20.0),
        /// How far off a throw goes from where it was meant, in radians.
        hand_off_rad: 0.01 => (0.0, 1.0),
        /// How well the claw holds what it has taken right in the middle, 0 to 1.
        claw_grips: 0.8 => (0.0, 1.0),
        /// How many times the usual tickets the machines give.
        tickets_times: 1.0 => (0.0, 100.0),
        /// The share of the games, 0 to 1, that others play while a player is about.
        others_share: 0.45 => (0.0, 1.0),
        /// What a prize from the lowest shelf costs at the prize counter, in tickets.
        small_tickets: 25.0 => (1.0, 1.0e6),
        /// What one from the middle costs there, in tickets.
        middling_tickets: 100.0 => (1.0, 1.0e6),
        /// What one from the top costs there, in tickets.
        large_tickets: 300.0 => (1.0, 1.0e6),
    }
}

/// The power a throw is best let go at, 0 to 1.
pub const BEST_POWER: f64 = 0.7;
/// How high over the floor and how far before the front the eyes of whoever plays are, in
/// metres.
pub const PIER_EYE_M: (f64, f64) = (1.62, 0.12);
/// How far before the front whoever plays stands, in metres.
pub const PIER_STANDS_M: f64 = 0.45;
/// The pull of the Earth, in metres per second squared.
const GRAVITY_M_S2: f64 = 9.81;

/// A game of the pier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PierGameKind {
    /// Balls are thrown at bottles stacked on a shelf.
    Bottles,
    /// Rings are thrown over the necks of bottles.
    Rings,
    /// Darts are thrown at balloons.
    Balloons,
    /// Balls are rolled up a lane, over its end and into cups.
    Roller,
    /// A claw takes toys out of a glass case.
    Claw,
    /// Gophers come up out of holes and are hit with a mallet.
    Gophers,
    /// A wall is knocked down with a ball on a screen.
    Bricks,
    /// A worm eats apples on a screen and grows.
    Worm,
}

impl PierGameKind {
    /// Every game.
    pub const ALL: [Self; 8] = [
        Self::Bottles,
        Self::Rings,
        Self::Balloons,
        Self::Roller,
        Self::Claw,
        Self::Gophers,
        Self::Bricks,
        Self::Worm,
    ];

    /// What it is called.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bottles => "Milk bottles",
            Self::Rings => "Ring toss",
            Self::Balloons => "Balloon darts",
            Self::Roller => "Roll a ball",
            Self::Claw => "Claw crane",
            Self::Gophers => "Gopher garden",
            Self::Bricks => "Brick wall",
            Self::Worm => "Hungry worm",
        }
    }

    /// Whether it is a stall with somebody behind the counter, rather than a machine.
    pub fn is_stall(self) -> bool {
        matches!(self, Self::Bottles | Self::Rings | Self::Balloons)
    }
}

/// What the hands and eyes of whoever plays do in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PierHands {
    /// How far they push to the right, -1 to 1.
    pub right: f64,
    /// How far they push away from them, -1 to 1.
    pub ahead: f64,
    /// Which way they look, to the right of straight ahead and up, in radians.
    pub looks_rad: (f64, f64),
    /// Whether they press the button, or throw.
    pub presses: bool,
    /// The number they pick, 1 to 9, or 0.
    pub picks: u8,
}

/// Something that happened in a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PierEvent {
    /// Something was thrown or rolled off.
    Sent,
    /// A bottle, a pin or the wood was struck.
    Knocked,
    /// A ring went round a neck.
    Rung,
    /// A balloon burst.
    Popped,
    /// So many points were scored.
    Scored(u32),
    /// A throw came to nothing.
    Missed,
    /// The motor of the claw began to run.
    Motor,
    /// Something on a screen was touched.
    Blip,
    /// A ball, or the worm, was lost.
    Lost,
    /// The game is over.
    Over,
}

/// How large a prize is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PrizeSize {
    /// One from the lowest shelf.
    Small,
    /// One from the middle.
    Middling,
    /// One from the top.
    Large,
}

/// What a finished game gives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Winnings {
    /// Tickets, to be changed for prizes.
    pub tickets: u32,
    /// A prize from the shelves of a stall.
    pub prize: Option<PrizeSize>,
    /// The number of the toy the claw let fall into the chute.
    pub toy: Option<u8>,
}

/// What a part of a game that moves looks like.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PierLook {
    /// A milk bottle, by its middle.
    Bottle,
    /// A ring of rope lying flat.
    Ring,
    /// A balloon, and which of the colours it has.
    Balloon(u8),
    /// A dart that points along -Z.
    Dart,
    /// A ball that is thrown.
    Ball,
    /// A wooden ball that is rolled.
    WoodBall,
    /// A gopher, by its feet.
    Gopher,
    /// The mallet, by its head.
    Mallet,
    /// The claw, by the tips of its fingers.
    Claw,
    /// A toy in the case, by its feet, and which it is.
    Toy(u8),
}

/// A part of a game that moves, where it is now. It keeps its place in the list of parts
/// while the game goes on; one that is not to be seen has none.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PierPart {
    /// What it looks like.
    pub look: PierLook,
    /// Where it is, in metres as the game is seen.
    pub at: DVec3,
    /// How it is turned.
    pub turned: Quat,
}

impl PierPart {
    fn upright(look: PierLook, at: DVec3) -> Self {
        Self {
            look,
            at,
            turned: Quat::IDENTITY,
        }
    }
}

/// How a game stands, for whoever plays it to be told.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PierStanding {
    /// The power there is while a throw is held back, 0 to 1.
    pub power: Option<f64>,
    /// How many throws, balls or lives are left.
    pub left: u32,
    /// The points so far, or how many were hit.
    pub score: u32,
    /// How long there is yet, in seconds, in a game that ends by the clock.
    pub left_s: Option<f64>,
    /// Whether something is on its way, so that nothing can be done but watch.
    pub waits: bool,
}

/// The power of a throw, which rises and falls from the first press until the second.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Meter(Option<f64>);

impl Meter {
    fn power(self, rises_s: f64) -> Option<f64> {
        self.0.map(|held_s| {
            let turns = (held_s / rises_s.max(0.01)).rem_euclid(2.0);
            if turns < 1.0 { turns } else { 2.0 - turns }
        })
    }

    /// One tick. Returns the power the throw is let go with, when it is.
    fn step(&mut self, presses: bool, rises_s: f64, dt: f64) -> Option<f64> {
        match (&mut self.0, presses) {
            (Some(_), true) => {
                let power = self.power(rises_s);
                self.0 = None;
                power
            }
            (Some(held_s), false) => {
                *held_s += dt;
                None
            }
            (None, true) => {
                self.0 = Some(0.0);
                None
            }
            (None, false) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum State {
    Stall(Stall),
    Roller(Roller),
    Claw(Claw),
    Gophers(Gophers),
    Bricks(Bricks),
    Worm(Worm),
}

/// One game, from the coin to its end.
#[derive(Debug, Clone, PartialEq)]
pub struct PierGame {
    kind: PierGameKind,
    rules: PierRules,
    rng: SeededRng,
    state: State,
    over: bool,
}

impl PierGame {
    /// A game that has just begun. Games with the same number go the same way.
    pub fn new(kind: PierGameKind, rules: PierRules, seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let state = match kind {
            PierGameKind::Bottles | PierGameKind::Rings | PierGameKind::Balloons => {
                State::Stall(Stall::new(kind))
            }
            PierGameKind::Roller => State::Roller(Roller::default()),
            PierGameKind::Claw => State::Claw(Claw::new(&mut rng)),
            PierGameKind::Gophers => State::Gophers(Gophers::default()),
            PierGameKind::Bricks => State::Bricks(Bricks::default()),
            PierGameKind::Worm => State::Worm(Worm::new(&mut rng)),
        };
        Self {
            kind,
            rules,
            rng,
            state,
            over: false,
        }
    }

    /// Begins it anew. What is left in the case of the claw stays there, unless it is nearly
    /// empty.
    pub fn again(&mut self) {
        let seed = self.rng.next_u64();
        if let State::Claw(claw) = &mut self.state {
            claw.again(&mut self.rng);
            self.over = false;
        } else {
            *self = Self::new(self.kind, self.rules, seed);
        }
    }

    /// Which game it is.
    pub fn kind(&self) -> PierGameKind {
        self.kind
    }

    /// Whether it has come to its end.
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// One tick of `dt` seconds.
    pub fn step(&mut self, hands: &PierHands, dt: f64) -> Vec<PierEvent> {
        let mut events = Vec::new();
        if self.over {
            return events;
        }
        let (rules, rng) = (&self.rules, &mut self.rng);
        let goes_on = match &mut self.state {
            State::Stall(it) => it.step(hands, rules, rng, dt, &mut events),
            State::Roller(it) => it.step(hands, rules, rng, dt, &mut events),
            State::Claw(it) => it.step(hands, rules, rng, dt, &mut events),
            State::Gophers(it) => it.step(hands, rng, dt, &mut events),
            State::Bricks(it) => it.step(hands, rng, dt, &mut events),
            State::Worm(it) => it.step(hands, rng, dt, &mut events),
        };
        if !goes_on {
            self.over = true;
            events.push(PierEvent::Over);
        }
        events
    }

    /// How it stands.
    pub fn standing(&self) -> PierStanding {
        match &self.state {
            State::Stall(it) => it.standing(&self.rules),
            State::Roller(it) => it.standing(&self.rules),
            State::Claw(it) => it.standing(),
            State::Gophers(it) => it.standing(),
            State::Bricks(it) => it.standing(),
            State::Worm(it) => it.standing(),
        }
    }

    /// What it gives by now.
    pub fn winnings(&self) -> Winnings {
        /// How many points of each game are worth a ticket.
        const POINTS_A_TICKET: [u32; 4] = [15, 40, 40, 10];
        let score = self.standing().score;
        let tickets = |points: u32| {
            let times = f64::from(score / points) * self.rules.tickets_times;
            Winnings {
                tickets: times.round() as u32,
                ..Winnings::default()
            }
        };
        match &self.state {
            State::Stall(it) => Winnings {
                prize: it.prize(),
                ..Winnings::default()
            },
            State::Claw(it) => Winnings {
                toy: it.won(),
                ..Winnings::default()
            },
            State::Roller(_) => tickets(POINTS_A_TICKET[0]),
            State::Gophers(_) => tickets(POINTS_A_TICKET[1]),
            State::Bricks(_) => tickets(POINTS_A_TICKET[2]),
            State::Worm(_) => tickets(POINTS_A_TICKET[3]),
        }
    }

    /// What moves in it, where it is now. The list is as long all the game through.
    pub fn parts(&self) -> Vec<Option<PierPart>> {
        match &self.state {
            State::Stall(it) => it.parts(),
            State::Roller(it) => it.parts(),
            State::Claw(it) => it.parts(),
            State::Gophers(it) => it.parts(),
            State::Bricks(_) | State::Worm(_) => Vec::new(),
        }
    }

    /// What is on its screen, in the games that have one.
    pub fn screen(&self) -> Option<Screen> {
        match &self.state {
            State::Stall(_) | State::Claw(_) => None,
            State::Roller(_) | State::Gophers(_) => Some(Screen::number(self.standing().score)),
            State::Bricks(it) => Some(it.screen()),
            State::Worm(it) => Some(it.screen()),
        }
    }

    /// How far to the right of the middle whoever plays stands, in metres.
    pub fn stands_aside_m(&self) -> f64 {
        match &self.state {
            State::Stall(it) => it.aside_m(),
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    /// Plays a game as one of the town does, to its end.
    fn played(kind: PierGameKind, seed: u64) -> (PierGame, Vec<PierEvent>, f64) {
        let mut game = PierGame::new(kind, PierRules::default(), seed);
        let mut regular = PierRegular::new(seed);
        let count = game.parts().len();
        let (mut events, mut seconds) = (Vec::new(), 0.0);
        while !game.is_over() && seconds < 400.0 {
            let hands = regular.plays(&game, DT);
            events.extend(game.step(&hands, DT));
            seconds += DT;
            assert_eq!(game.parts().len(), count, "{kind:?}");
            for part in game.parts().into_iter().flatten() {
                assert!(part.at.is_finite(), "{kind:?}: {part:?}");
            }
        }
        (game, events, seconds)
    }

    #[test]
    fn whoever_knows_a_game_finishes_it_and_wins_now_and_then() {
        for kind in PierGameKind::ALL {
            let (mut won, mut scores, mut longest) = (0, 0, 0.0_f64);
            for seed in 0..40 {
                let (game, events, seconds) = played(kind, seed);
                assert!(game.is_over(), "{kind:?} {seed} went on for {seconds}");
                assert_eq!(events.last(), Some(&PierEvent::Over));
                won += u32::from(game.winnings() != Winnings::default());
                scores += game.standing().score;
                longest = longest.max(seconds);
            }
            let each = scores / 40;
            assert!(
                (6..=40).contains(&won) && longest < 300.0,
                "{kind:?}: {won} of 40 won, {each} each, {longest:.0} s"
            );
        }
    }

    #[test]
    fn the_same_number_plays_the_same_game() {
        for kind in PierGameKind::ALL {
            assert_eq!(played(kind, 7).0, played(kind, 7).0);
        }
    }

    #[test]
    fn nobody_wins_who_does_nothing() {
        for kind in PierGameKind::ALL {
            let mut game = PierGame::new(kind, PierRules::default(), 3);
            for _ in 0..60 * 60 {
                game.step(&PierHands::default(), DT);
            }
            assert_eq!(game.winnings(), Winnings::default(), "{kind:?}");
            // The ball on the screen goes off by itself in the end.
            let score = game.standing().score;
            assert!(score == 0 || kind == PierGameKind::Bricks, "{kind:?}");
        }
    }

    #[test]
    fn the_power_rises_and_falls_until_it_is_let_go() {
        let mut meter = Meter::default();
        assert_eq!(meter.step(true, 1.0, 0.1), None);
        for _ in 0..7 {
            assert_eq!(meter.step(false, 1.0, 0.1), None);
        }
        assert!((meter.power(1.0).unwrap() - 0.7).abs() < 1e-9);
        for _ in 0..6 {
            meter.step(false, 1.0, 0.1);
        }
        let power = meter.step(true, 1.0, 0.1).unwrap();
        assert!((power - 0.7).abs() < 1e-9, "{power}");
        assert_eq!(meter.power(1.0), None);
    }
}
