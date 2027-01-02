//! The tennis courts, the baskets, the fields and the diamonds of the map, the people who play
//! there and the players who join in.
//!
//! Where they are comes from the built tiles, which also draw them and make their nets solid.
//! The games themselves are `ow_games::Tennis`, `ow_games::Basketball`, `ow_games::Soccer`,
//! `ow_games::Football`, `ow_games::Baseball` and, where a diamond has no room for bases,
//! `ow_games::Catch`, which know only their own court. This module finds the courts near players, lets some of them be in use by
//! day and while it is dry, shows who plays and passes on what a player asks of the ball.

use super::volley::{HOURS, Lie, RAINED_OFF_MM_H, TOLD_FOR_S, dressed};
use super::{PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_agents::compass_words;
use ow_built::{GameCourt, PavedKind, game_courts};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{
    BALL_PLAYERS, BATTERS, Baseball, BaseballEvent, BaseballPhase, BaseballRules, Basketball,
    BasketballRules, BatHand, Batting, CATCHERS, Catch, CatchEvent, CatchHand, CatchRules,
    FIELDERS, Football, FootballEvent, FootballHand, FootballPhase, FootballRules, GRIDDERS,
    HoopEvent, HoopHand, HoopPhase, KICKERS, RALLIERS, SHOOTERS, SQUAD, Soccer, SoccerEvent,
    SoccerHand, SoccerPhase, SoccerRules, Stopped, Stroke, Tennis, TennisEvent, TennisFault,
    TennisPhase, TennisRules, VolleyballRules, side_of, squad_of,
};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, CarriedAt, NetId, PlayerInput, PrimitiveShape, StandIn};
use ow_sound::{Noise, NoiseKind};
use std::collections::{BTreeMap, BTreeSet};

/// People come to a court when a player is this near, in metres, and go when the last player has
/// gone half as far again.
const OUT_WITHIN_M: f64 = 130.0;
/// The most games there are at once near one another, for each of them is sent to all who see it.
const MOST_GAMES: usize = 3;
/// How many tiles are looked through for courts in one tick at most.
const TILES_A_TICK: usize = 1;
/// Someone who has joined and strays this many times the distance they may join from has left.
const STRAYS_BEYOND: f64 = 1.5;
/// How much farther off somebody may be who throws a ball to others, for it may fall, in metres.
const FETCHES_WITHIN_M: f64 = 8.0;
/// How much of the way a player looks to one side their stroke is sent, and how deep.
const LOOK_AIMS: f64 = 1.6;
const AIMED_BACK: f64 = 0.35;
/// How far into the court from the end line under a basket the ground is looked at, in metres,
/// and how far to all sides of that.
const HOOP_AHEAD_M: f64 = 5.0;
const HOOP_ROUND_M: (f64, f64) = (4.0, 4.0);
/// The share of a tennis court to each side of its middle that the ground is looked at.
const TENNIS_ROUND: f64 = 0.4;
/// How near to where they bat from somebody is who stands there, in metres.
const AT_THE_PLATE_M: f64 = 1.8;
/// The share of half a soccer field to each side of its middle that the ground is looked at.
const FIELD_ROUND: f64 = 0.8;
/// How far the infield of a diamond reaches round its middle, as a multiple of the way between
/// bases, and how far the ground is looked at from there.
const INFIELD: f64 = 0.9;
const INFIELD_ROUND: f64 = 0.8;
/// How far over or under a field somebody can be and still be on it, in metres.
const ON_THE_FIELD_M: f64 = 4.0;
/// How wide a racket is, how thick and how long, in metres.
const RACKET_M: [f32; 3] = [0.26, 0.022, 0.69];
/// How large the ball for tennis is drawn, in metres across: more than it is, so that it can be
/// followed.
const TENNIS_BALL_M: f32 = 0.1;
const TENNIS_BALL_COLOR: [f32; 4] = [0.75, 0.88, 0.12, 1.0];
/// How large the ball for soccer is drawn, in metres across.
const SOCCER_BALL_M: f32 = 0.24;
const SOCCER_BALL_COLOR: [f32; 4] = [0.9, 0.9, 0.88, 1.0];
/// The same for baseball: more than it is, so that it can be followed.
const BASEBALL_M: f32 = 0.12;
const BASEBALL_COLOR: [f32; 4] = [0.93, 0.92, 0.88, 1.0];
/// The same for the ball of American football, and its size in metres.
const GRIDIRON_BALL_COLOR: [f32; 4] = [0.3, 0.12, 0.05, 1.0];
const GRIDIRON_BALL_M: f32 = 0.34;
/// What the leather of the gloves looks like with which a baseball is caught.
const GLOVES: [[f32; 4]; 3] = [
    [0.3, 0.14, 0.05, 1.0],
    [0.08, 0.05, 0.04, 1.0],
    [0.45, 0.26, 0.11, 1.0],
];
const BAT_COLOR: [f32; 4] = [0.5, 0.3, 0.12, 1.0];
const BASKETBALL_COLOR: [f32; 4] = [0.72, 0.24, 0.05, 1.0];
/// What people wear, one after the other.
const SHIRTS: [[f32; 4]; 7] = [
    [0.86, 0.86, 0.84, 1.0],
    [0.1, 0.25, 0.55, 1.0],
    [0.62, 0.08, 0.1, 1.0],
    [0.06, 0.06, 0.07, 1.0],
    [0.12, 0.42, 0.24, 1.0],
    [0.85, 0.5, 0.08, 1.0],
    [0.4, 0.42, 0.45, 1.0],
];
/// What the two sides on a soccer field wear, and their keepers.
const KITS: [[[f32; 4]; 2]; 3] = [
    [[0.7, 0.05, 0.06, 1.0], [0.06, 0.16, 0.55, 1.0]],
    [[0.9, 0.72, 0.05, 1.0], [0.05, 0.3, 0.16, 1.0]],
    [[0.88, 0.88, 0.86, 1.0], [0.55, 0.1, 0.32, 1.0]],
];
const KIT_NAMES: [[&str; 2]; 3] = [["red", "blue"], ["yellow", "green"], ["white", "purple"]];
const KEEPERS: [[f32; 4]; 2] = [[0.9, 0.38, 0.04, 1.0], [0.2, 0.7, 0.25, 1.0]];
const RACKETS: [[f32; 4]; 3] = [
    [0.03, 0.03, 0.04, 1.0],
    [0.65, 0.05, 0.06, 1.0],
    [0.04, 0.2, 0.55, 1.0],
];
/// Mixed into the session's seed so that these games differ from other chance.
const SPORT_SALT: u64 = 0x7E22_15BA_5CE7_0011;

/// How the games on the map's courts have gone, kept as a resource of the server's world for
/// checks and tools to read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SportWatch {
    /// How many tennis courts and how many baskets have people at them now.
    pub in_use: (usize, usize),
    /// How many players have a place at one now.
    pub joined: usize,
    /// How many of them are on one side and on the other, in games with sides of several.
    pub sides: (usize, usize),
    /// How many times a tennis ball has been struck, and how many of those a player did.
    pub struck: (u32, u32),
    /// How many points of tennis have been won.
    pub points: u32,
    /// How many shots at a basket there have been, and how many of those were a player's.
    pub shots: (u32, u32),
    /// How many of them went in, and how many of a player's did.
    pub made: (u32, u32),
    /// How many soccer fields have people on them now.
    pub soccer_in_use: usize,
    /// How many times a ball was kicked there, and how many of those a player did.
    pub kicked: (u32, u32),
    /// How many goals there were, and how many of them a player scored.
    pub goals: (u32, u32),
    /// How many diamonds have people on them now.
    pub baseball_in_use: usize,
    /// How many times a ball was hit there, and how many of those a player did.
    pub hits: (u32, u32),
    /// How many runs there were, and how many of them a player made.
    pub runs: (u32, u32),
    /// How many are out there since the session began.
    pub outs: u32,
    /// How many football fields have people on them now.
    pub football_in_use: usize,
    /// How many times the ball was thrown or handed on there and caught, and how many of those
    /// a player caught.
    pub passes: (u32, u32),
    /// How many tries there were, and how many times the ball was carried over the last line.
    pub tries: u32,
    /// See `tries`.
    pub touchdowns: u32,
    /// How many rings of people who throw a ball to one another there are now.
    pub catch_in_use: usize,
    /// How many times a ball was caught there, and how many of those a player caught.
    pub caught: (u32, u32),
    /// Whether a player who has joined may strike or shoot now.
    pub may_play: bool,
    /// Where a player who has joined should be for the ball, in Earth-centred metres.
    pub be_at: Option<DVec3>,
    /// Where they look to send it: the basket, or the far side of the net.
    pub aim_at: Option<DVec3>,
}

/// The games there are.
enum Match {
    Tennis(Tennis),
    Hoops(Basketball),
    Soccer(Soccer),
    Baseball(Baseball),
    Football(Box<Football>),
    Catch(Catch),
}

/// Someone who plays, as they are drawn.
struct Seen {
    at: (f64, f64),
    facing: (f64, f64),
    up_m: f64,
    /// Swings a racket, or has the arms up for a shot.
    acts: bool,
}

impl Match {
    fn seats(&self) -> usize {
        match self {
            Self::Tennis(_) => RALLIERS,
            Self::Hoops(_) => SHOOTERS,
            Self::Soccer(_) => KICKERS,
            Self::Baseball(_) => BALL_PLAYERS,
            Self::Football(_) => GRIDDERS,
            Self::Catch(_) => CATCHERS,
        }
    }

    fn seen(&self) -> Vec<Seen> {
        match self {
            Self::Tennis(game) => game
                .players()
                .iter()
                .map(|player| Seen {
                    at: player.at,
                    facing: player.facing,
                    up_m: 0.0,
                    acts: player.swings(),
                })
                .collect(),
            Self::Hoops(game) => game
                .players()
                .iter()
                .map(|player| Seen {
                    at: player.at,
                    facing: player.facing,
                    up_m: player.up_m,
                    acts: player.shoots(),
                })
                .collect(),
            Self::Soccer(game) => game
                .players()
                .iter()
                .map(|player| Seen {
                    at: player.at,
                    facing: player.facing,
                    up_m: 0.0,
                    acts: player.reaches(),
                })
                .collect(),
            Self::Baseball(game) => game
                .players()
                .iter()
                .map(|player| Seen {
                    at: player.at,
                    facing: player.facing,
                    up_m: 0.0,
                    acts: player.swings(),
                })
                .collect(),
            Self::Football(game) => game
                .players()
                .iter()
                .map(|player| Seen {
                    at: player.at,
                    facing: player.facing,
                    up_m: 0.0,
                    acts: player.reaches(),
                })
                .collect(),
            Self::Catch(game) => game
                .players()
                .iter()
                .map(|player| Seen {
                    at: player.at,
                    facing: player.facing,
                    up_m: 0.0,
                    acts: player.reaches(),
                })
                .collect(),
        }
    }

    fn ball_at(&self) -> (f64, f64, f64) {
        match self {
            Self::Tennis(game) => game.ball().at,
            Self::Hoops(game) => game.ball().at,
            Self::Soccer(game) => game.ball().at,
            Self::Baseball(game) => game.ball().at,
            Self::Football(game) => game.ball().at,
            Self::Catch(game) => game.ball().at,
        }
    }

    /// Where a place on the court is waited at.
    fn waits_at(&self, seat: usize) -> (f64, f64) {
        match self {
            Self::Tennis(game) => game.home(seat),
            Self::Hoops(game) => game.waits_at(seat),
            Self::Soccer(game) => game.place_of(seat),
            Self::Baseball(game) => game.place_of(seat),
            Self::Football(game) => game.place_of(seat),
            Self::Catch(game) => game.place_of(seat),
        }
    }

    /// Whether a place is one that somebody may take who joins. Those on a field keep no goal,
    /// and those on a diamond bat.
    fn is_open(&self, seat: usize) -> bool {
        match self {
            Self::Soccer(_) => !Soccer::is_keeper(seat),
            Self::Baseball(_) => seat >= FIELDERS,
            _ => true,
        }
    }

    /// Which of two sides a place is on, in a game that has sides of several.
    fn side_of(&self, seat: usize) -> Option<usize> {
        match self {
            Self::Soccer(_) => Some(side_of(seat)),
            Self::Football(_) => Some(squad_of(seat)),
            _ => None,
        }
    }

    fn may_play(&self, seat: usize) -> bool {
        match self {
            Self::Tennis(game) => game.may_strike(seat),
            Self::Hoops(game) => game.turn() == seat && game.phase() == HoopPhase::Held,
            Self::Soccer(game) => game.holder() == Some(seat),
            Self::Baseball(game) => game.may_swing(seat) && game.is_over_the_plate(),
            Self::Football(game) => game.may_throw(seat),
            Self::Catch(game) => game.holder() == Some(seat),
        }
    }

    /// Where whoever has a place should be for the ball.
    fn be_at(&self, seat: usize) -> (f64, f64) {
        match self {
            Self::Tennis(game) => {
                let comes = game.players()[seat % RALLIERS].at.0 * game.ball().velocity.0 > 0.0;
                game.met_at()
                    .filter(|_| comes)
                    .unwrap_or_else(|| game.home(seat))
            }
            Self::Hoops(game) if game.turn() == seat && game.phase() == HoopPhase::Loose => {
                let at = game.ball().at;
                (at.0, at.1)
            }
            Self::Hoops(game) => game.waits_at(seat),
            Self::Soccer(game) if game.holder() == Some(seat) => game.aims_at(seat),
            Self::Soccer(game) => (game.ball().at.0, game.ball().at.1),
            Self::Baseball(game) => game.place_of(seat),
            Self::Football(game) => {
                let ball = game.ball().at;
                match (game.phase(), game.holder(), game.comes_to()) {
                    (FootballPhase::LinesUp(_), ..) => game.place_of(seat),
                    (_, Some(by), _) if by == seat => game.aims_at(seat),
                    (_, _, Some((at, _))) => at,
                    _ if game.attempt().0 != squad_of(seat) => (ball.0, ball.1),
                    // Free for a pass, between the others and the last line.
                    _ => {
                        let (line, across) = game.place_of(seat);
                        let (long, _) = game.half_m();
                        let ahead = if squad_of(seat) == 0 { 1.0 } else { -1.0 };
                        ((line + ahead * 14.0).clamp(-long, long), across)
                    }
                }
            }
            Self::Catch(game) if game.meant_for() == Some(seat) => {
                (game.ball().at.0, game.ball().at.1)
            }
            Self::Catch(game) => game.place_of(seat),
        }
    }

    /// Where whoever has a place on a field is.
    fn at_seat(&self, seat: usize) -> (f64, f64) {
        match self {
            Self::Soccer(game) => game.players()[seat % KICKERS].at,
            Self::Baseball(game) => game.players()[seat % BALL_PLAYERS].at,
            Self::Football(game) => game.players()[seat % GRIDDERS].at,
            Self::Catch(game) => game.players()[seat % CATCHERS].at,
            Self::Tennis(_) | Self::Hoops(_) => self.be_at(seat),
        }
    }

    /// How near to where they can join or go on playing somebody is, in metres: to the middle
    /// of a court, which lies at `middle`, to the lines of a field, or to the infield of a
    /// diamond. 0 is on it.
    fn off_m(&self, (lie, middle): (&Lie, DVec3), here: DVec3) -> f64 {
        let at = lie.of(here);
        let out = match self {
            Self::Soccer(game) => {
                let half = game.half_m();
                (at.0.abs() - half.0, at.1.abs() - half.1)
            }
            Self::Baseball(game) => {
                let second = game.base_at(2);
                let away_m = (at.0 - second.0 * 0.5).hypot(at.1);
                (away_m - game.base_m() * INFIELD, 0.0)
            }
            Self::Football(game) => {
                let half = game.half_m();
                (at.0.abs() - half.0, at.1.abs() - half.1)
            }
            Self::Catch(game) => (at.0.hypot(at.1) - game.ring_m(), 0.0),
            _ => return middle.distance(here),
        };
        let up_m = (here - lie.place(at.0, at.1, 0.0)).length();
        // Somebody on a bridge over it is not on it.
        if up_m > ON_THE_FIELD_M {
            return f64::INFINITY;
        }
        out.0.max(0.0).hypot(out.1.max(0.0))
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Tennis(_) => "tennis",
            Self::Hoops(_) => "basketball",
            Self::Soccer(_) => "soccer",
            Self::Baseball(_) => "baseball",
            Self::Football(_) => "football",
            Self::Catch(_) => "catch",
        }
    }
}

/// A game that is shown.
struct Playing {
    court: GameCourt,
    game: Match,
    lie: Lie,
    ball: Entity,
    locals: Vec<Entity>,
    /// The rackets of the locals, and of a player who has taken a place.
    rackets: Vec<Entity>,
    lent: Vec<(PeerId, NetId, Entity)>,
    /// The bats of those who bat, in turn, and who holds each.
    bats: Vec<(NetId, Entity)>,
    /// Who has taken which place, and who has pressed for the ball since the last tick.
    taken: Vec<Option<PeerId>>,
    asked: Vec<bool>,
    shirts: u64,
}

impl Playing {
    /// The places that somebody who joins may take.
    fn free(&self) -> impl Iterator<Item = usize> + '_ {
        let taken = self.taken.iter().enumerate();
        taken
            .filter(|(seat, by)| by.is_none() && self.game.is_open(*seat))
            .map(|(seat, _)| seat)
    }

    /// The middle of where they play.
    fn middle(&self) -> DVec3 {
        match self.game {
            Match::Tennis(_) => self.lie.middle,
            Match::Hoops(_) => self.lie.place(HOOP_AHEAD_M, 0.0, 0.0),
            Match::Soccer(_) | Match::Football(_) | Match::Catch(_) => self.lie.middle,
            Match::Baseball(ref game) => self.lie.place(game.base_at(2).0 * 0.5, 0.0, 0.0),
        }
    }

    fn join_m(&self, sports: &Sports) -> f64 {
        match self.game {
            Match::Tennis(_) => sports.tennis.join_m,
            Match::Hoops(_) => sports.basketball.join_m,
            Match::Soccer(_) => sports.soccer.join_m,
            Match::Baseball(_) => sports.baseball.join_m,
            Match::Football(_) => sports.football.join_m,
            Match::Catch(_) => sports.catch.join_m,
        }
    }

    fn shirt(&self, seat: usize) -> [f32; 4] {
        if matches!(self.game, Match::Soccer(_)) {
            let side = side_of(seat);
            return if Soccer::is_keeper(seat) {
                KEEPERS[side]
            } else {
                KITS[self.shirts as usize % KITS.len()][side]
            };
        }
        if matches!(self.game, Match::Football(_)) {
            return KITS[self.shirts as usize % KITS.len()][squad_of(seat)];
        }
        if matches!(self.game, Match::Baseball(_)) {
            let bats = usize::from(seat >= FIELDERS);
            return KITS[self.shirts as usize % KITS.len()][bats];
        }
        SHIRTS[(self.shirts as usize + seat * 3) % SHIRTS.len()]
    }

    fn clear(&self, world: &mut World) {
        let lent = self.lent.iter().map(|(.., entity)| entity);
        let bats = self.bats.iter().map(|(_, entity)| entity);
        let all = self.locals.iter().chain(&self.rackets);
        for entity in all.chain(lent).chain(bats) {
            world.despawn(*entity);
        }
        world.despawn(self.ball);
    }
}

/// The games on the map's courts.
pub(super) struct Sports {
    pub(super) tennis: TennisRules,
    pub(super) basketball: BasketballRules,
    pub(super) soccer: SoccerRules,
    pub(super) baseball: BaseballRules,
    pub(super) football: FootballRules,
    pub(super) catch: CatchRules,
    /// Whether people play volleyball, and the share of the map's courts that are in use.
    volleyball: (f64, f64),
    seed: u64,
    /// The courts of each built tile that is held.
    known: BTreeMap<TileId, Vec<GameCourt>>,
    playing: Vec<Playing>,
    /// Courts near a player that stay empty until everybody has gone.
    empty: Vec<GameCourt>,
    watch: SportWatch,
}

impl Sports {
    /// How many players are on one side and on the other, in games with sides of several.
    fn on_sides(&self) -> (usize, usize) {
        let mut sides = (0, 0);
        for one in &self.playing {
            for (seat, _) in (one.taken.iter().enumerate()).filter(|(_, who)| who.is_some()) {
                match one.game.side_of(seat) {
                    Some(0) => sides.0 += 1,
                    Some(_) => sides.1 += 1,
                    None => {}
                }
            }
        }
        sides
    }

    pub(super) fn new(
        tennis: TennisRules,
        (basketball, soccer, baseball): (BasketballRules, SoccerRules, BaseballRules),
        (football, catch): (FootballRules, CatchRules),
        volleyball: VolleyballRules,
        seed: u64,
    ) -> Self {
        Self {
            tennis,
            basketball,
            soccer,
            baseball,
            football,
            catch,
            volleyball: (volleyball.enabled, volleyball.in_use_share),
            seed: seed ^ SPORT_SALT,
            known: BTreeMap::new(),
            playing: Vec::new(),
            empty: Vec::new(),
            watch: SportWatch::default(),
        }
    }

    /// The game a player has a place in, and which place.
    fn of(&self, peer: PeerId) -> Option<(usize, usize)> {
        self.playing.iter().enumerate().find_map(|(index, one)| {
            let seat = one.taken.iter().position(|who| *who == Some(peer))?;
            Some((index, seat))
        })
    }

    /// The game that somebody at a place may join.
    fn in_reach(&self, here: DVec3) -> Option<usize> {
        let near = self.playing.iter().enumerate().filter_map(|(index, one)| {
            let away_m = one.game.off_m((&one.lie, one.middle()), here);
            (away_m <= one.join_m(self)).then_some((away_m, index))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }

    /// Whether people play there at all, and the share of its courts that are in use.
    fn rules_of(&self, court: &GameCourt) -> (f64, f64) {
        match court.kind {
            PavedKind::Tennis => (self.tennis.enabled, self.tennis.in_use_share),
            PavedKind::Soccer => (self.soccer.enabled, self.soccer.in_use_share),
            PavedKind::Football => (self.football.enabled, self.football.in_use_share),
            PavedKind::Baseball if court.ring_m.is_some() => {
                (self.catch.enabled, self.catch.in_use_share)
            }
            PavedKind::Baseball => (self.baseball.enabled, self.baseball.in_use_share),
            PavedKind::Volleyball => (self.volleyball.0, self.volleyball.1),
            _ => (self.basketball.enabled, self.basketball.in_use_share),
        }
    }
}

fn place_of(court: &GameCourt) -> Geodetic {
    Geodetic::from_degrees(court.point.latitude_deg, court.point.longitude_deg, 0.0)
}

/// A number that belongs to a court.
fn number_of(court: &GameCourt) -> u64 {
    let units = |degrees: f64| (degrees * 1e6).round() as i64 as u64;
    units(court.point.latitude_deg).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ units(court.point.longitude_deg).rotate_left(29)
}

fn why(fault: TennisFault) -> &'static str {
    match fault {
        TennisFault::TwoBounces => "it bounced twice",
        TennisFault::Out => "out",
        TennisFault::Net => "in the net",
    }
}

/// What came of a tick of one game.
#[derive(Default)]
struct News {
    /// What is heard where the ball is, and how hard in joules where that is heard.
    noises: Vec<(NoiseKind, f64)>,
    /// What those at some places call out.
    calls: Vec<(usize, NoiseKind)>,
    /// What each place is told.
    told: Vec<(usize, String)>,
}

impl News {
    /// Something is heard where the ball is.
    fn heard(&mut self, kind: NoiseKind) {
        self.noises.push((kind, 0.0));
    }

    /// The same of a ball of so many kilograms that is hit to, or comes down at, a speed in
    /// metres per second.
    fn heard_hit(&mut self, kind: NoiseKind, mass_kg: f64, m_s: f64) {
        self.noises.push((kind, 0.5 * mass_kg * m_s * m_s));
    }
}

/// What the balls weigh, in kilograms, how fast one is pushed on by who runs with it, and how
/// fast a bat sends one off, in metres per second.
const SOCCER_BALL_KG: f64 = 0.43;
const BASEBALL_KG: f64 = 0.145;
const PUSHED_ON_M_S: f64 = 4.0;
const BATTED_M_S: f64 = 36.0;
/// Who crouches behind the plate, and so calls what a pitch was, as there is no umpire to be seen.
const CATCHER: usize = 1;
/// How long it takes until what a pitch was is called, in ticks.
const JUDGES_TICKS: u64 = 36;
/// How high over the ground people call from, in metres.
const MOUTH_M: f64 = 1.6;

fn news_of_tennis(events: &[TennisEvent], game: &Tennis, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    let players = game.players();
    for event in events {
        match event {
            TennisEvent::Struck { by } => {
                watch.struck.0 += 1;
                watch.struck.1 += u32::from(players[*by].taken);
                news.heard(NoiseKind::Ball);
            }
            TennisEvent::Bounced => {}
            TennisEvent::Point { to, fault } => {
                watch.points += 1;
                let other = (to + 1) % RALLIERS;
                let why = why(*fault);
                news.told.push((*to, format!("Your point: {why}.")));
                news.told.push((other, format!("Their point: {why}.")));
            }
            TennisEvent::Game { to, games } => {
                let other = (to + 1) % RALLIERS;
                let (own, their) = (games[*to], games[other]);
                news.heard(NoiseKind::Cheer);
                news.told
                    .push((*to, format!("Your game. Games: {own} to {their}.")));
                news.told
                    .push((other, format!("Their game. Games: {their} to {own}.")));
            }
        }
    }
    news
}

fn news_of_hoops(events: &[HoopEvent], game: &Basketball, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    let players = game.players();
    for event in events {
        match event {
            HoopEvent::Bounced | HoopEvent::Rang => news.heard(NoiseKind::Ball),
            HoopEvent::Shot { by } => {
                watch.shots.0 += 1;
                watch.shots.1 += u32::from(players[*by].taken);
            }
            HoopEvent::Made { by, points } => {
                watch.made.0 += 1;
                watch.made.1 += u32::from(players[*by].taken);
                let said = if *points > 1 {
                    "It's in, from far out: two points."
                } else {
                    "It's in: one point."
                };
                news.told.push((*by, said.to_owned()));
            }
            HoopEvent::Missed { by } => news.told.push((*by, "Missed.".to_owned())),
            HoopEvent::Won { by, points } => {
                news.heard(NoiseKind::Cheer);
                news.told
                    .push((*by, format!("You won with {points} points.")));
            }
        }
    }
    news
}

fn news_of_soccer(events: &[SoccerEvent], game: &Soccer, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    let players = game.players();
    for event in events {
        match event {
            SoccerEvent::Kicked { by, m_s } => {
                watch.kicked.0 += 1;
                watch.kicked.1 += u32::from(players[*by].taken);
                news.heard_hit(NoiseKind::FootKick, SOCCER_BALL_KG, *m_s);
            }
            SoccerEvent::Touched => {
                news.heard_hit(NoiseKind::FootKick, SOCCER_BALL_KG, PUSHED_ON_M_S);
            }
            SoccerEvent::Bounced { m_s } => {
                news.heard_hit(NoiseKind::BallOnGrass, SOCCER_BALL_KG, *m_s);
            }
            SoccerEvent::Wanted { by } => news.calls.push((*by, NoiseKind::WantsBall)),
            SoccerEvent::Held { .. } => news.heard(NoiseKind::GlovesHold),
            SoccerEvent::Out { to } => {
                news.heard(NoiseKind::Whistle);
                for seat in 0..KICKERS {
                    let words = if side_of(seat) == *to {
                        "Out: your ball."
                    } else {
                        "Out: their ball."
                    };
                    news.told.push((seat, words.to_owned()));
                }
            }
            SoccerEvent::Goal { to, by, .. } => {
                watch.goals.0 += 1;
                let is_own = side_of(*by) != *to;
                watch.goals.1 += u32::from(players[*by].taken && !is_own);
                news.heard(NoiseKind::NetCatches);
                news.heard(NoiseKind::Cheer);
                for seat in 0..KICKERS {
                    let words = match side_of(seat) == *to {
                        true if seat == *by => "Goal! You scored.",
                        true => "Goal for your side!",
                        false => "Goal for the others.",
                    };
                    news.told.push((seat, words.to_owned()));
                }
            }
            SoccerEvent::Won { side, goals } => {
                news.heard(NoiseKind::WhistlePips);
                for seat in 0..KICKERS {
                    let own = side_of(seat);
                    let (ours, theirs) = (goals[own], goals[1 - own]);
                    let words = if own == *side {
                        format!("Your side won {ours} to {theirs}.")
                    } else {
                        format!("The others won {theirs} to {ours}.")
                    };
                    news.told.push((seat, words));
                }
            }
        }
    }
    news
}

fn news_of_football(events: &[FootballEvent], game: &Football, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    let players = game.players();
    let all = |words: &dyn Fn(usize) -> Option<&'static str>, news: &mut News| {
        for seat in 0..GRIDDERS {
            if let Some(words) = words(seat) {
                news.told.push((seat, words.to_owned()));
            }
        }
    };
    for event in events {
        match *event {
            FootballEvent::Begun => {
                watch.tries += 1;
                news.heard(NoiseKind::Whistle);
            }
            FootballEvent::Thrown { .. } => news.heard(NoiseKind::Ball),
            FootballEvent::Caught { by } | FootballEvent::Intercepted { by } => {
                watch.passes.0 += 1;
                watch.passes.1 += u32::from(players[by].taken);
                news.heard(NoiseKind::GlovesHold);
                news.told.push((by, "You have the ball: run!".to_owned()));
            }
            FootballEvent::Stopped { how, .. } => {
                let words = match how {
                    Stopped::Touched => "Touched: the ball is down there.",
                    Stopped::Out => "Over the line: the ball is down there.",
                    Stopped::Dropped => "Nobody caught it.",
                };
                all(&|_| Some(words), &mut news);
            }
            FootballEvent::FirstTry => all(
                &|seat| {
                    let is_ours = squad_of(seat) == game.attempt().0;
                    is_ours.then_some("Far enough: you have new tries.")
                },
                &mut news,
            ),
            FootballEvent::Over { to } => all(
                &|seat| {
                    Some(if squad_of(seat) == to {
                        "Your side has the ball now."
                    } else {
                        "The others have the ball now."
                    })
                },
                &mut news,
            ),
            FootballEvent::Touchdown { to, by, .. } => {
                watch.touchdowns += 1;
                news.heard(NoiseKind::Cheer);
                all(
                    &|seat| {
                        Some(match squad_of(seat) == to {
                            true if seat == by => "Touchdown! You carried it over.",
                            true => "Touchdown for your side!",
                            false => "Touchdown for the others.",
                        })
                    },
                    &mut news,
                );
            }
            FootballEvent::Safety { to, .. } => all(
                &|seat| {
                    Some(if squad_of(seat) == to {
                        "Stopped behind their own line: two points for you."
                    } else {
                        "Stopped behind your own line: two points for them."
                    })
                },
                &mut news,
            ),
            FootballEvent::Won { side, points } => {
                for seat in 0..GRIDDERS {
                    let own = squad_of(seat);
                    let (ours, theirs) = (points[own], points[1 - own]);
                    let words = if own == side {
                        format!("Your side won {ours} to {theirs}.")
                    } else {
                        format!("The others won {theirs} to {ours}.")
                    };
                    news.told.push((seat, words));
                }
            }
        }
    }
    news
}

fn news_of_catch(events: &[CatchEvent], game: &Catch, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    for event in events {
        match *event {
            CatchEvent::Thrown { .. } => {}
            CatchEvent::Caught { by, in_a_row } => {
                watch.caught.0 += 1;
                watch.caught.1 += u32::from(game.players()[by].taken);
                news.heard(NoiseKind::MittPops);
                // Every tenth is worth a word.
                if in_a_row % 10 == 0 {
                    for seat in 0..CATCHERS {
                        let words = format!("That is {in_a_row} in a row!");
                        news.told.push((seat, words));
                    }
                }
            }
            CatchEvent::Fell { by, in_a_row } => {
                let words = if in_a_row > 1 {
                    format!("It fell after {in_a_row}. Fetch it.")
                } else {
                    "It fell. Fetch it.".to_owned()
                };
                news.told.push((by, words));
            }
        }
    }
    news
}

/// What somebody on a football field is to do next.
fn football_prompt(game: &Football, seat: usize) -> &'static str {
    let (offense, _) = game.attempt();
    let side = squad_of(seat);
    match (game.phase(), game.holder()) {
        (FootballPhase::LinesUp(_), _) if offense == side => "Your ball: line up with the others",
        (FootballPhase::LinesUp(_), _) => "Their ball: line up before them",
        (_, Some(by)) if by == seat && game.may_throw(seat) => {
            "Q throws to whoever you look at, or run"
        }
        (_, Some(by)) if by == seat => "Run for the last line",
        (_, Some(by)) if squad_of(by) != side => "Touch whoever has the ball",
        (_, Some(_)) => "Run free of the others for a pass",
        (_, None) => match game.comes_to() {
            Some((_, to)) if to == seat => "It comes to you: run to where it falls",
            _ => "The ball is in the air",
        },
    }
}

/// How far it is from a place to another, in metres, and the compass word for the way there.
fn way_to(from: Geodetic, to: DVec3) -> (f64, &'static str) {
    let way = LocalFrame::at(from).to_local(to);
    (way.x.hypot(way.z), compass_words(way.x.atan2(-way.z)))
}

/// What a base is called, 1 to 3, or the plate.
fn base_name(base: u8) -> &'static str {
    match base {
        1 => "first base",
        2 => "second base",
        3 => "third base",
        _ => "the plate",
    }
}

fn news_of_baseball(events: &[BaseballEvent], game: &Baseball, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    let players = game.players();
    let taken = |by: usize| {
        let player = players.get(FIELDERS + by);
        u32::from(player.is_some_and(|player| player.taken))
    };
    for event in events {
        match *event {
            // An arm that throws is not heard from where anybody else stands.
            BaseballEvent::Thrown => {}
            BaseballEvent::Caught => news.heard(NoiseKind::MittPops),
            BaseballEvent::Bounced { m_s } => {
                news.heard_hit(NoiseKind::BallOnGrass, BASEBALL_KG, m_s);
            }
            BaseballEvent::Hit { by } => {
                watch.hits.0 += 1;
                watch.hits.1 += taken(by);
                news.heard_hit(NoiseKind::BatCracks, BASEBALL_KG, BATTED_M_S);
                news.told
                    .push((FIELDERS + by, "You hit it! Run to first base!".to_owned()));
            }
            BaseballEvent::Strike {
                by,
                strikes,
                is_foul,
                swung_off_s,
            } => {
                news.calls.push((CATCHER, NoiseKind::UmpireCalls));
                let words = match swung_off_s {
                    _ if is_foul => format!("Outside the lines: strike {strikes}."),
                    Some(off_s) if off_s < 0.0 => format!("Too early: strike {strikes}."),
                    Some(_) => format!("Too late: strike {strikes}."),
                    None => format!("That is strike {strikes}."),
                };
                news.told.push((FIELDERS + by, words));
            }
            BaseballEvent::Out { by, is_caught, .. } => {
                watch.outs += 1;
                news.calls.push((CATCHER, NoiseKind::UmpireCalls));
                let words = if is_caught {
                    "They caught it: you are out."
                } else {
                    "You are out."
                };
                news.told.push((FIELDERS + by, words.to_owned()));
            }
            BaseballEvent::Run { by, runs } => {
                watch.runs.0 += 1;
                watch.runs.1 += taken(by);
                let words = format!("You are home! That makes {runs}.");
                news.told.push((FIELDERS + by, words));
            }
            BaseballEvent::HomeRun { by } => {
                news.heard(NoiseKind::Cheer);
                news.told
                    .push((FIELDERS + by, "Out of the field: a home run!".to_owned()));
            }
            BaseballEvent::Inning { runs } => {
                news.heard(NoiseKind::Cheer);
                for seat in FIELDERS..BALL_PLAYERS {
                    let words = format!("Three are out. Your side made {runs}.");
                    news.told.push((seat, words));
                }
            }
        }
    }
    news
}

/// What somebody who bats is to do next. `off` says how far a place on the field is from them,
/// and which way.
fn batting_prompt(
    game: &Baseball,
    seat: usize,
    off: impl Fn((f64, f64)) -> (f64, &'static str),
) -> String {
    let batter = seat.saturating_sub(FIELDERS) % BATTERS;
    match game.batting()[batter] {
        Batting::Waits => "Wait for your turn to bat. E leaves the game".to_owned(),
        Batting::Up => {
            let (at, to) = (game.players()[seat % BALL_PLAYERS].at, game.place_of(seat));
            if (at.0 - to.0).hypot(at.1 - to.1) > AT_THE_PLATE_M {
                let (away_m, way) = off(to);
                format!("You are up: go to the plate, {away_m:.0} m to the {way}")
            } else if matches!(game.phase(), BaseballPhase::Pitched) {
                "Q swings as it comes over the plate".to_owned()
            } else {
                "Q swings. Watch the pitcher".to_owned()
            }
        }
        Batting::Runs(base) => {
            let (away_m, way) = off(game.base_at(base));
            format!("Run to {}, {away_m:.0} m to the {way}!", base_name(base))
        }
        Batting::On(_) => "Stay on the base until the next hit".to_owned(),
    }
}

impl PlayServer {
    /// What a player in a game is told.
    pub(super) fn sport_prompt(&self, peer: PeerId) -> Option<String> {
        let (index, seat) = self.sports.of(peer)?;
        let one = self.sports.playing.get(index)?;
        let here = self.players.get(&peer)?.place;
        let off = |at: (f64, f64)| way_to(here, one.lie.place(at.0, at.1, 0.0));
        Some(match &one.game {
            Match::Tennis(tennis) => {
                let other = (seat + 1) % RALLIERS;
                let doing = match tennis.phase() {
                    TennisPhase::Serving { by, .. } if by == seat => "Q serves",
                    _ if tennis.may_strike(seat) => "Q strikes it",
                    _ => "E leaves the game",
                };
                format!(
                    "You {}, them {}. {doing}",
                    tennis.called(seat),
                    tennis.called(other)
                )
            }
            Match::Hoops(hoops) => {
                let players = hoops.players();
                let own = players[seat % SHOOTERS].points;
                let best = players
                    .iter()
                    .enumerate()
                    .filter(|(number, _)| *number != seat)
                    .map(|(_, player)| player.points)
                    .max()
                    .unwrap_or(0);
                let doing = match hoops.phase() {
                    HoopPhase::Held if hoops.turn() == seat => {
                        "Face the basket: Q shoots, better with Space"
                    }
                    HoopPhase::Loose if hoops.turn() == seat => "Your turn: fetch the ball",
                    _ => "E leaves the game",
                };
                format!("You {own}, them {best}. {doing}")
            }
            Match::Soccer(soccer) => {
                let side = side_of(seat);
                let goals = soccer.goals();
                let (own, other) = (goals[side], goals[1 - side]);
                // A ball far off on a large field is hard to see, and both goals look the same.
                let ball = (soccer.ball().at.0, soccer.ball().at.1);
                let doing = match (soccer.holder(), soccer.phase()) {
                    (Some(by), _) if by == seat => {
                        let (goal_m, to) = off(soccer.aims_at(seat));
                        format!(
                            "Q kicks, harder with Space. Their goal is {goal_m:.0} m to the {to}"
                        )
                    }
                    (Some(by), _) if side_of(by) == side => "Your side has the ball".to_owned(),
                    (None, SoccerPhase::Still { side: whose }) if whose == side => {
                        let (ball_m, to) = off(ball);
                        format!("Your ball: run up to it, {ball_m:.0} m to the {to}")
                    }
                    (None, SoccerPhase::Still { .. }) => "E leaves the game".to_owned(),
                    _ => {
                        let (ball_m, to) = off(ball);
                        format!("Run up to the ball to take it, {ball_m:.0} m to the {to}")
                    }
                };
                format!("You {own}, them {other}. {doing}")
            }
            Match::Baseball(baseball) => {
                let (outs, runs) = baseball.counts();
                let doing = batting_prompt(baseball, seat, off);
                format!("Runs {runs}, outs {outs}. {doing}")
            }
            Match::Football(football) => {
                let side = squad_of(seat);
                let points = football.points();
                let (own, other) = (points[side], points[1 - side]);
                let doing = football_prompt(football, seat);
                format!("You {own}, them {other}. {doing}")
            }
            Match::Catch(catch) => {
                let row = catch.in_a_row();
                let doing = match (catch.holder(), catch.meant_for()) {
                    (Some(by), _) if by == seat => "Q throws it to whoever you look at",
                    (_, Some(to)) if to == seat && catch.has_fallen() => "Fetch the ball",
                    (_, Some(to)) if to == seat => "It comes to you",
                    _ => "E leaves the game",
                };
                format!("In a row: {row}. {doing}")
            }
        })
    }

    /// What a player beside a game with a place free is told.
    pub(super) fn sport_offer(&self, player: &Player) -> Option<String> {
        if player.character.mode != Mode::OnFoot {
            return None;
        }
        let index = self.sports.in_reach(player.place.to_ecef())?;
        let one = self.sports.playing.get(index)?;
        (one.free().next().is_some()).then(|| format!("Press E to play {}", one.game.name()))
    }

    /// The use key for someone in a game: they leave it. Returns whether they were in one.
    pub(super) fn leave_sport(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some((index, seat)) = self.sports.of(peer) else {
            return false;
        };
        if let Some(one) = self.sports.playing.get_mut(index) {
            one.taken[seat] = None;
            let name = one.game.name();
            context.ports.telemetry.log(
                Severity::Info,
                "play",
                &format!("a player left a game of {name}"),
            );
        }
        true
    }

    /// The use key beside a game. Returns whether they have joined.
    pub(super) fn join_sport(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        if player.character.mode != Mode::OnFoot || !player.character.is_alive() {
            return false;
        }
        let (here, net_id, place) = (player.place.to_ecef(), player.net_id, player.place);
        let index = self.sports.in_reach(here);
        let Some(one) = index.and_then(|index| self.sports.playing.get_mut(index)) else {
            return false;
        };
        // The free place nearest to where they stand, on the side of a friend who plays.
        let friends_side = (one.taken.iter().enumerate()).find_map(|(seat, who)| {
            let is_friend = who.is_some_and(|who| self.friends.are(peer, who));
            one.game.side_of(seat).filter(|_| is_friend)
        });
        let at = one.lie.of(here);
        let away = |seat: &usize| {
            let home = one.game.waits_at(*seat);
            (home.0 - at.0).hypot(home.1 - at.1)
        };
        let apart_from_them = |seat: &usize| {
            let side = one.game.side_of(*seat);
            friends_side.is_some_and(|theirs| side != Some(theirs))
        };
        let Some(seat) = one.free().min_by(|a, b| {
            let sides = apart_from_them(a).cmp(&apart_from_them(b));
            sides.then(away(a).total_cmp(&away(b)))
        }) else {
            return false;
        };
        one.taken[seat] = Some(peer);
        if matches!(one.game, Match::Tennis(_) | Match::Catch(_)) {
            let transform = Self::person_transform(place, 0.0);
            let racket = match one.game {
                Match::Catch(_) => glove_of(net_id, GLOVES[seat % GLOVES.len()]),
                _ => racket_of(net_id, RACKETS[seat % RACKETS.len()]),
            };
            let (entity, _) = spawn_replicated(context.world, transform, racket);
            one.lent.push((peer, net_id, entity));
        }
        if matches!(one.game, Match::Baseball(_)) {
            let transform = Self::person_transform(place, 0.0);
            let (entity, _) = spawn_replicated(context.world, transform, Appearance::Hidden);
            one.lent.push((peer, net_id, entity));
        }
        let told = match &one.game {
            Match::Soccer(soccer) => {
                let goal = soccer.aims_at(seat);
                let (_, to) = way_to(place, one.lie.place(goal.0, goal.1, 0.0));
                let kit = KIT_NAMES[one.shirts as usize % KIT_NAMES.len()][side_of(seat)];
                Some(format!(
                    "You play with those in {kit}. Their goal is to the {to}."
                ))
            }
            _ => None,
        };
        let name = one.game.name();
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player joined a game of {name}"),
        );
        if let Some(words) = told {
            self.tell_player(peer, &words, context);
        }
        true
    }

    /// The push key for someone in a game: they play the ball. Returns whether they are in one.
    pub(super) fn play_ball(&mut self, peer: PeerId) -> bool {
        let Some((index, seat)) = self.sports.of(peer) else {
            return false;
        };
        if let Some(one) = self.sports.playing.get_mut(index) {
            one.asked[seat] = true;
        }
        true
    }

    /// One tick of the games on the map's courts.
    pub(super) fn step_sports(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        self.find_courts();
        self.open_and_close(context);
        self.sports.watch = SportWatch {
            in_use: (0, 0),
            soccer_in_use: 0,
            baseball_in_use: 0,
            football_in_use: 0,
            catch_in_use: 0,
            joined: 0,
            sides: self.sports.on_sides(),
            may_play: false,
            be_at: None,
            aim_at: None,
            ..self.sports.watch
        };
        let person = self.person_appearance();
        let seconds = context.clock.simulated_seconds();
        for index in 0..self.sports.playing.len() {
            self.play_one(index, inputs, (dt, seconds), &person, context);
        }
        context.world.insert_resource(self.sports.watch);
    }

    /// Looks through the built tiles that have come for courts, one a tick.
    fn find_courts(&mut self) {
        let mut held = BTreeSet::new();
        let mut looked = 0;
        for tile in self.ground.built_tiles() {
            held.insert(tile.id);
            if looked < TILES_A_TICK && !self.sports.known.contains_key(&tile.id) {
                self.sports.known.insert(tile.id, game_courts(tile));
                looked += 1;
            }
        }
        self.sports.known.retain(|id, _| held.contains(id));
    }

    /// Lets people come to courts near players, and go from those nobody is near to.
    fn open_and_close(&mut self, context: &mut ServerContext<'_>) {
        let hour = self.hour(context.clock.simulated_seconds());
        let is_day = (HOURS.0..HOURS.1).contains(&hour);
        let skies = self.skies();
        let is_open = |at: DVec3| is_day && skies.at(at).rain_mm_h < RAINED_OFF_MM_H;
        let players: Vec<DVec3> = self
            .players
            .values()
            .map(|player| player.place.to_ecef())
            .collect();
        let nearest_m = |at: DVec3| {
            let away = players.iter().map(|player| player.distance(at));
            away.fold(f64::INFINITY, f64::min)
        };
        let mut playing = std::mem::take(&mut self.sports.playing);
        playing.retain(|one| {
            let (enabled, _) = self.sports.rules_of(&one.court);
            let stays = is_open(one.middle())
                && enabled >= 0.5
                && nearest_m(one.middle()) < OUT_WITHIN_M * 1.5;
            if !stays {
                one.clear(context.world);
            }
            stays
        });
        self.sports.playing = playing;
        let ground = &self.ground;
        // A court lies on the ground, which may be hundreds of metres over the ellipsoid.
        let stands_at = |court: &GameCourt| {
            let mut at = place_of(court);
            at.height_m = ground.height_m(at.latitude_rad, at.longitude_rad)?;
            Some(at.to_ecef())
        };
        self.sports
            .empty
            .retain(|court| stands_at(court).is_some_and(|at| nearest_m(at) < OUT_WITHIN_M * 1.5));
        if !is_day {
            return;
        }
        // One a tick, the nearest first.
        let mut next: Option<(f64, GameCourt)> = None;
        for court in self.sports.known.values().flatten() {
            let is_known = self.sports.empty.contains(court)
                || self.sports.playing.iter().any(|one| one.court == *court);
            if is_known || self.courts.has(place_of(court)) {
                continue;
            }
            let Some(at) = stands_at(court) else { continue };
            let away_m = nearest_m(at);
            if away_m < OUT_WITHIN_M
                && is_open(at)
                && next.is_none_or(|(nearest_m, _)| away_m < nearest_m)
            {
                next = Some((away_m, *court));
            }
        }
        let Some((_, court)) = next else { return };
        let (enabled, share) = self.sports.rules_of(&court);
        // Another few courts are in use every three hours.
        let watch = (hour / 3.0).floor() as u64;
        let mut chance = SeededRng::new(self.sports.seed ^ number_of(&court) ^ (watch << 7));
        let is_used = enabled >= 0.5
            && chance.next_f64() < share
            && self.sports.playing.len() + self.courts.mapped() < MOST_GAMES
            && !self.is_shared_basket(&court);
        let lie = is_used.then(|| self.lie_of_court(&court));
        match lie {
            Some(Some(_)) if court.kind == PavedKind::Volleyball => {
                let seed = chance.next_u64();
                self.courts
                    .open_mapped(place_of(&court), court.heading_rad, seed);
            }
            Some(Some(lie)) => {
                let one = self.set_up(court, lie, chance.next_u64(), context);
                self.sports.playing.push(one);
            }
            // The ground is not known yet: it is asked again.
            Some(None) => {}
            None => self.sports.empty.push(court),
        }
    }

    /// Whether somebody plays at the other basket of the same court.
    fn is_shared_basket(&self, court: &GameCourt) -> bool {
        let here = place_of(court).to_ecef();
        self.sports.playing.iter().any(|one| {
            one.court.kind == court.kind
                && court.kind == PavedKind::Basketball
                && place_of(&one.court).to_ecef().distance(here) < 30.0
                && (one.court.heading_rad - court.heading_rad).cos() < 0.0
        })
    }

    fn lie_of_court(&self, court: &GameCourt) -> Option<Lie> {
        let at = place_of(court);
        if court.kind == PavedKind::Soccer {
            let game = Soccer::new(self.sports.soccer, court.scale, 0);
            let (long_m, wide_m) = game.half_m();
            let reach_m = (long_m * FIELD_ROUND, wide_m * FIELD_ROUND);
            return self.lie_at(at, court.heading_rad, reach_m);
        }
        if court.kind == PavedKind::Football {
            let game = Football::new(self.sports.football, court.scale, 0);
            let (long_m, wide_m) = game.half_m();
            let reach_m = (long_m * FIELD_ROUND, wide_m * FIELD_ROUND);
            return self.lie_at(at, court.heading_rad, reach_m);
        }
        if let Some(room_m) = court.ring_m {
            let reach_m = Catch::new(self.sports.catch, room_m, 0).ring_m() * FIELD_ROUND;
            return self.lie_at(at, court.heading_rad, (reach_m, reach_m));
        }
        if court.kind == PavedKind::Baseball {
            let game = Baseball::new(self.sports.baseball, court.scale, 0);
            let (ahead_m, round_m) = (game.base_at(2).0 * 0.5, game.base_m() * INFIELD_ROUND);
            return self.lie_ahead(at, court.heading_rad, ahead_m, (round_m, round_m));
        }
        if court.kind == PavedKind::Tennis {
            let rules = &self.sports.tennis;
            let reach_m = (rules.long_m * TENNIS_ROUND, rules.wide_m * TENNIS_ROUND);
            return self.lie_at(at, court.heading_rad, reach_m);
        }
        self.lie_ahead(at, court.heading_rad, HOOP_AHEAD_M, HOOP_ROUND_M)
    }

    /// How a court lies whose own middle is at one end of it: the ground is looked at so far
    /// ahead of that, and so far round there, in metres.
    fn lie_ahead(
        &self,
        at: Geodetic,
        heading_rad: f64,
        ahead_m: f64,
        round_m: (f64, f64),
    ) -> Option<Lie> {
        let (sin, cos) = heading_rad.sin_cos();
        let ahead = DVec3::new(sin * ahead_m, 0.0, -cos * ahead_m);
        let middle = Geodetic::from_ecef(LocalFrame::at(at).to_world(ahead));
        let mut lie = self.lie_at(middle, heading_rad, round_m)?;
        lie.middle = lie.place(-ahead_m, 0.0, 0.0);
        Some(lie)
    }

    fn set_up(
        &self,
        court: GameCourt,
        lie: Lie,
        seed: u64,
        context: &mut ServerContext<'_>,
    ) -> Playing {
        let world = &mut *context.world;
        let start = Transform::from_translation(lie.middle);
        let (game, across_m, (ball, color)) = if court.kind == PavedKind::Tennis {
            let game = Tennis::new(self.sports.tennis, seed);
            (
                Match::Tennis(game),
                TENNIS_BALL_M,
                (Prop::TennisBall, TENNIS_BALL_COLOR),
            )
        } else if court.kind == PavedKind::Soccer {
            let game = Soccer::new(self.sports.soccer, court.scale, seed);
            (
                Match::Soccer(game),
                SOCCER_BALL_M,
                (Prop::SoccerBall, SOCCER_BALL_COLOR),
            )
        } else if court.kind == PavedKind::Football {
            let game = Football::new(self.sports.football, court.scale, seed);
            (
                Match::Football(Box::new(game)),
                GRIDIRON_BALL_M,
                (Prop::GridironBall, GRIDIRON_BALL_COLOR),
            )
        } else if let Some(room_m) = court.ring_m {
            let game = Catch::new(self.sports.catch, room_m, seed);
            (
                Match::Catch(game),
                BASEBALL_M,
                (Prop::TennisBall, BASEBALL_COLOR),
            )
        } else if court.kind == PavedKind::Baseball {
            let game = Baseball::new(self.sports.baseball, court.scale, seed);
            // There is no model of one: a tennis ball has the same size and seam.
            (
                Match::Baseball(game),
                BASEBALL_M,
                (Prop::TennisBall, BASEBALL_COLOR),
            )
        } else {
            let game = Basketball::new(self.sports.basketball, seed);
            let across_m = self.sports.basketball.ball_m as f32 * 2.0;
            (
                Match::Hoops(game),
                across_m,
                (Prop::Basketball, BASKETBALL_COLOR),
            )
        };
        let size = if ball == Prop::GridironBall {
            // The only one that is longer than it is wide.
            ball.size_m() * (across_m / ball.size_m().x)
        } else {
            Vec3::ONE * across_m
        };
        let ball = Appearance::Primitive {
            shape: PrimitiveShape::Prop(ball),
            size,
            color,
        };
        let person = self.person_appearance();
        let seats = game.seats();
        let mut one = Playing {
            court,
            lie,
            ball: spawn_replicated(world, start, ball).0,
            locals: Vec::new(),
            rackets: Vec::new(),
            lent: Vec::new(),
            bats: Vec::new(),
            taken: vec![None; seats],
            asked: vec![false; seats],
            shirts: seed % SHIRTS.len() as u64,
            game,
        };
        for seat in 0..seats {
            let look = dressed(&person, one.shirt(seat));
            let (local, net_id) = spawn_replicated(world, start, look);
            one.locals.push(local);
            if matches!(one.game, Match::Tennis(_)) {
                let racket = racket_of(net_id, RACKETS[(seat + 1) % RACKETS.len()]);
                one.rackets.push(spawn_replicated(world, start, racket).0);
            }
            if matches!(one.game, Match::Catch(_)) {
                let glove = glove_of(net_id, GLOVES[(seat + 1) % GLOVES.len()]);
                one.rackets.push(spawn_replicated(world, start, glove).0);
            }
            if matches!(one.game, Match::Baseball(_)) && seat >= FIELDERS {
                let (bat, _) = spawn_replicated(world, start, Appearance::Hidden);
                one.bats.push((net_id, bat));
            }
        }
        one
    }

    /// What the players at one court do, by their places. Whoever has gone, or gone off to do
    /// something else, is replaced by the local whose place it was.
    fn hands_at(&mut self, index: usize, inputs: &PlayerInputs) -> Vec<Option<(Hold, bool)>> {
        let Some(one) = self.sports.playing.get(index) else {
            return Vec::new();
        };
        // Somebody who fetches a ball that fell has not left.
        let fetches_m = match one.game {
            Match::Catch(_) => FETCHES_WITHIN_M,
            _ => 0.0,
        };
        let stray_m = one.join_m(&self.sports) * STRAYS_BEYOND + fetches_m;
        let (lie, middle, game) = (one.lie, one.middle(), &one.game);
        let players = &self.players;
        let hands: Vec<Option<(Hold, bool)>> = one
            .taken
            .iter()
            .zip(&one.asked)
            .map(|(who, asked)| {
                let peer = (*who)?;
                let player = players.get(&peer).filter(|player| {
                    player.character.is_alive()
                        && player.character.mode != Mode::Swimming
                        && player.driving.is_none()
                        && player.riding.is_none()
                        && player.air.is_none()
                        && game.off_m((&lie, middle), player.place.to_ecef()) <= stray_m
                })?;
                let input = inputs.of(peer).copied().unwrap_or_default();
                Some((Hold::of(player.place.to_ecef(), &input, &lie), *asked))
            })
            .collect();
        if let Some(one) = self.sports.playing.get_mut(index) {
            for (who, hand) in one.taken.iter_mut().zip(&hands) {
                if hand.is_none() {
                    *who = None;
                }
            }
            one.asked.fill(false);
        }
        hands
    }

    /// Plays one game for a tick of `dt` seconds and shows it.
    fn play_one(
        &mut self,
        index: usize,
        inputs: &PlayerInputs,
        (dt, seconds): (f64, f64),
        person: &Appearance,
        context: &mut ServerContext<'_>,
    ) {
        let hands = self.hands_at(index, inputs);
        let Some(one) = self.sports.playing.get_mut(index) else {
            return;
        };
        let watch = &mut self.sports.watch;
        let hand = |seat: usize| hands.get(seat).copied().flatten();
        let news = match &mut one.game {
            Match::Tennis(game) => {
                watch.in_use.0 += 1;
                let strokes: [Option<Stroke>; RALLIERS] = std::array::from_fn(|seat| {
                    let (hold, asked) = hand(seat)?;
                    let back = AIMED_BACK + if hold.jumps { 0.5 } else { 0.0 };
                    let across = hold.looks.1 * LOOK_AIMS;
                    Some(Stroke {
                        at: hold.at,
                        hit: asked.then_some((back, across)),
                    })
                });
                let events = game.step(dt, &strokes);
                news_of_tennis(&events, game, watch)
            }
            Match::Hoops(game) => {
                watch.in_use.1 += 1;
                let shots: [Option<HoopHand>; SHOOTERS] = std::array::from_fn(|seat| {
                    let (hold, asked) = hand(seat)?;
                    Some(HoopHand {
                        at: hold.at,
                        looks: hold.looks,
                        shoots: asked,
                        jumps: hold.jumps,
                    })
                });
                let events = game.step(dt, &shots);
                news_of_hoops(&events, game, watch)
            }
            Match::Soccer(game) => {
                watch.soccer_in_use += 1;
                let kicks: [Option<SoccerHand>; KICKERS] = std::array::from_fn(|seat| {
                    let (hold, asked) = hand(seat)?;
                    Some(SoccerHand {
                        at: hold.at,
                        looks: hold.looks,
                        kicks: asked,
                        hard: hold.jumps,
                    })
                });
                let events = game.step(dt, &kicks);
                news_of_soccer(&events, game, watch)
            }
            Match::Baseball(game) => {
                watch.baseball_in_use += 1;
                let bats: [Option<BatHand>; BATTERS] = std::array::from_fn(|batter| {
                    let (hold, asked) = hand(FIELDERS + batter)?;
                    Some(BatHand {
                        at: hold.at,
                        looks: hold.looks,
                        swings: asked,
                    })
                });
                let events = game.step(dt, &bats);
                news_of_baseball(&events, game, watch)
            }
            Match::Football(game) => {
                watch.football_in_use += 1;
                let throws: [Option<FootballHand>; GRIDDERS] = std::array::from_fn(|seat| {
                    let (hold, asked) = hand(seat)?;
                    Some(FootballHand {
                        at: hold.at,
                        looks: hold.looks,
                        throws: asked,
                    })
                });
                let events = game.step(dt, &throws);
                news_of_football(&events, game, watch)
            }
            Match::Catch(game) => {
                watch.catch_in_use += 1;
                let throws: [Option<CatchHand>; CATCHERS] = std::array::from_fn(|seat| {
                    let (hold, asked) = hand(seat)?;
                    Some(CatchHand {
                        at: hold.at,
                        looks: hold.looks,
                        throws: asked,
                    })
                });
                let events = game.step(dt, &throws);
                news_of_catch(&events, game, watch)
            }
        };
        let (x, y, z) = one.game.ball_at();
        let ground = &self.ground;
        // A field is too large to be as flat as a court: whoever is on it stands on the grass.
        let is_field = matches!(
            one.game,
            Match::Soccer(_) | Match::Baseball(_) | Match::Football(_) | Match::Catch(_)
        );
        let stands = |at: DVec3, up_m: f64| {
            let place = Geodetic::from_ecef(at);
            let height_m = is_field
                .then(|| ground.height_m(place.latitude_rad, place.longitude_rad))
                .flatten();
            height_m.map_or(at, |height_m| {
                let height_m = height_m + up_m;
                Geodetic { height_m, ..place }.to_ecef()
            })
        };
        let ball_at = stands(one.lie.place(x, y, z), z);
        for (kind, energy_j) in news.noises {
            self.noise.make(kind, ball_at, energy_j);
        }
        for (seat, kind) in news.calls {
            let at = one.game.at_seat(seat);
            let mouth = stands(one.lie.place(at.0, at.1, MOUTH_M), MOUTH_M);
            if kind == NoiseKind::UmpireCalls {
                // Whoever judges has to see it first.
                let call = Noise {
                    kind,
                    at: mouth,
                    energy_j: 0.0,
                };
                self.noise.make_later(call, JUDGES_TICKS);
            } else {
                self.noise.make(kind, mouth, 0.0);
            }
        }
        for (seat, said) in news.told {
            let peer = one.taken.get(seat).copied().flatten();
            if let Some(player) = peer.and_then(|peer| self.players.get_mut(&peer)) {
                player.said = Some((said, seconds + TOLD_FOR_S));
            }
        }
        if let Some(seat) = one.taken.iter().position(Option::is_some) {
            let at = one.game.be_at(seat);
            watch.may_play |= one.game.may_play(seat);
            watch.be_at = Some(one.lie.place(at.0, at.1, 0.0));
            let aim = match &one.game {
                Match::Tennis(game) => game.home((seat + 1) % RALLIERS),
                Match::Hoops(game) => game.ring(),
                Match::Soccer(game) => game.aims_at(seat),
                Match::Baseball(game) => game.base_at(2),
                // Whoever runs beside them for a pass.
                Match::Football(game) if game.may_throw(seat) => {
                    game.players()[squad_of(seat) * SQUAD + 2].at
                }
                Match::Football(game) => game.aims_at(seat),
                Match::Catch(game) => game.place_of((seat + 2) % CATCHERS),
            };
            watch.aim_at = Some(one.lie.place(aim.0, aim.1, 0.0));
        }
        watch.joined += one.taken.iter().flatten().count();
        show(one, (ball_at, &stands), person, context.world);
    }
}

/// Where a player is on a court, which way they look along and across it, and whether they jump.
#[derive(Clone, Copy)]
struct Hold {
    at: (f64, f64),
    looks: (f64, f64),
    jumps: bool,
}

impl Hold {
    fn of(at: DVec3, input: &PlayerInput, lie: &Lie) -> Self {
        let (sin, cos) = f64::from(input.heading_rad).sin_cos();
        let looks = LocalFrame::at_ecef(at).direction_to_world(DVec3::new(sin, 0.0, -cos));
        let looks = (looks.dot(lie.along), looks.dot(lie.across));
        let long = looks.0.hypot(looks.1).max(1e-6);
        Self {
            at: lie.of(at),
            looks: (looks.0 / long, looks.1 / long),
            jumps: input.jump,
        }
    }
}

fn racket_of(by: NetId, color: [f32; 4]) -> Appearance {
    Appearance::Carried {
        by,
        at: CarriedAt::Hand,
        shape: PrimitiveShape::Racket,
        size: Vec3::from_array(RACKET_M),
        color,
        lights_m: 0.0,
    }
}

fn glove_of(by: NetId, color: [f32; 4]) -> Appearance {
    Appearance::Carried {
        by,
        at: CarriedAt::Hand,
        shape: PrimitiveShape::Prop(Prop::BaseballGlove),
        size: Prop::BaseballGlove.size_m(),
        color,
        lights_m: 0.0,
    }
}

/// Has whoever is up hold a bat, and nobody else.
fn show_bats(one: &Playing, world: &mut World) {
    let Match::Baseball(game) = &one.game else {
        return;
    };
    let mut show = |entity: Entity, by: NetId, is_held: bool| {
        let wanted = if is_held {
            Appearance::Carried {
                by,
                at: CarriedAt::Hand,
                shape: PrimitiveShape::Prop(Prop::Bat),
                size: Prop::Bat.size_m(),
                color: BAT_COLOR,
                lights_m: 0.0,
            }
        } else {
            Appearance::Hidden
        };
        if let Some(look) = world.get_mut::<Appearance>(entity)
            && *look != wanted
        {
            *look = wanted;
        }
    };
    for (batter, (by, bat)) in one.bats.iter().enumerate() {
        let is_up = game.batting().get(batter) == Some(&Batting::Up);
        let who = one.taken.get(FIELDERS + batter).copied().flatten();
        show(*bat, *by, is_up && who.is_none());
        let lent = one.lent.iter().find(|(peer, ..)| Some(*peer) == who);
        if let Some((_, by, bat)) = lent {
            show(*bat, *by, is_up);
        }
    }
}

/// Shows a game as it is now.
fn show(
    one: &mut Playing,
    (ball_at, stands): (DVec3, &dyn Fn(DVec3, f64) -> DVec3),
    person: &Appearance,
    world: &mut World,
) {
    if let Some(transform) = world.get_mut::<Transform>(one.ball) {
        transform.translation = ball_at;
    }
    let acting = if matches!(one.game, Match::Tennis(_) | Match::Baseball(_)) {
        StandIn::Striking
    } else {
        StandIn::Guarding
    };
    for (seat, seen) in one.game.seen().into_iter().enumerate() {
        let Some(entity) = one.locals.get(seat).copied() else {
            continue;
        };
        let at = stands(one.lie.place(seen.at.0, seen.at.1, seen.up_m), seen.up_m);
        let frame = LocalFrame::at_ecef(at);
        let ahead = one.lie.along * seen.facing.0 + one.lie.across * seen.facing.1;
        let ahead = frame.direction_to_local(ahead);
        let turned = DQuat::from_rotation_y(-ahead.x.atan2(-ahead.z));
        let turned_at =
            Transform::from_translation(at).with_rotation((frame.orientation() * turned).as_quat());
        let bat = seat
            .checked_sub(FIELDERS)
            .and_then(|batter| one.bats.get(batter))
            .map(|(_, bat)| *bat);
        for entity in [Some(entity), one.rackets.get(seat).copied(), bat] {
            if let Some(transform) = entity.and_then(|it| world.get_mut::<Transform>(it)) {
                *transform = turned_at;
            }
        }
        // The local whose place a player has taken sits out.
        let mut wanted = Appearance::Hidden;
        if one.taken[seat].is_none() {
            wanted = dressed(person, one.shirt(seat));
            if let Appearance::Figure { kind, .. } = &mut wanted
                && seen.acts
            {
                *kind = acting;
            }
        }
        if let Some(look) = world.get_mut::<Appearance>(entity)
            && *look != wanted
        {
            *look = wanted;
        }
    }
    show_bats(one, world);
    let taken = &one.taken;
    one.lent.retain(|(peer, _, entity)| {
        let stays = taken.contains(&Some(*peer));
        if !stays {
            world.despawn(*entity);
        }
        stays
    });
}
