//! The tennis courts and the baskets of the map, the people who play there and the players who
//! join in.
//!
//! Where they are comes from the built tiles, which also draw them and make their nets solid.
//! The games themselves are `ow_games::Tennis` and `ow_games::Basketball`, which know only
//! their own court. This module finds the courts near players, lets some of them be in use by
//! day and while it is dry, shows who plays and passes on what a player asks of the ball.

use super::volley::{HOURS, Lie, RAINED_OFF_MM_H, TOLD_FOR_S, dressed};
use super::{PlayServer, Player};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_built::{GameCourt, PavedKind, game_courts};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{
    Basketball, BasketballRules, HoopEvent, HoopHand, HoopPhase, RALLIERS, SHOOTERS, Stroke,
    Tennis, TennisEvent, TennisFault, TennisPhase, TennisRules, VolleyballRules,
};
use ow_geo::{Geodetic, LocalFrame, TileId};
use ow_math::{DQuat, DVec3, SeededRng, Transform, Vec3};
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_props::Prop;
use ow_session::{Appearance, CarriedAt, PlayerInput, PrimitiveShape, StandIn};
use ow_sound::NoiseKind;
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
/// How much of the way a player looks to one side their stroke is sent, and how deep.
const LOOK_AIMS: f64 = 1.6;
const AIMED_BACK: f64 = 0.35;
/// How far into the court from the end line under a basket the ground is looked at, in metres,
/// and how far to all sides of that.
const HOOP_AHEAD_M: f64 = 5.0;
const HOOP_ROUND_M: (f64, f64) = (4.0, 4.0);
/// The share of a tennis court to each side of its middle that the ground is looked at.
const TENNIS_ROUND: f64 = 0.4;
/// How wide a racket is, how thick and how long, in metres.
const RACKET_M: [f32; 3] = [0.26, 0.022, 0.69];
/// How large the ball for tennis is drawn, in metres across: more than it is, so that it can be
/// followed.
const TENNIS_BALL_M: f32 = 0.1;
const TENNIS_BALL_COLOR: [f32; 4] = [0.75, 0.88, 0.12, 1.0];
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
    /// How many times a tennis ball has been struck, and how many of those a player did.
    pub struck: (u32, u32),
    /// How many points of tennis have been won.
    pub points: u32,
    /// How many shots at a basket there have been, and how many of those were a player's.
    pub shots: (u32, u32),
    /// How many of them went in, and how many of a player's did.
    pub made: (u32, u32),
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
        }
    }

    fn ball_at(&self) -> (f64, f64, f64) {
        match self {
            Self::Tennis(game) => game.ball().at,
            Self::Hoops(game) => game.ball().at,
        }
    }

    /// Where a place on the court is waited at.
    fn waits_at(&self, seat: usize) -> (f64, f64) {
        match self {
            Self::Tennis(game) => game.home(seat),
            Self::Hoops(game) => game.waits_at(seat),
        }
    }

    fn may_play(&self, seat: usize) -> bool {
        match self {
            Self::Tennis(game) => game.may_strike(seat),
            Self::Hoops(game) => game.turn() == seat && game.phase() == HoopPhase::Held,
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
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::Tennis(_) => "tennis",
            Self::Hoops(_) => "basketball",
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
    lent: Vec<(PeerId, Entity)>,
    /// Who has taken which place, and who has pressed for the ball since the last tick.
    taken: Vec<Option<PeerId>>,
    asked: Vec<bool>,
    shirts: u64,
}

impl Playing {
    /// The middle of where they play.
    fn middle(&self) -> DVec3 {
        match self.game {
            Match::Tennis(_) => self.lie.middle,
            Match::Hoops(_) => self.lie.place(HOOP_AHEAD_M, 0.0, 0.0),
        }
    }

    fn join_m(&self, sports: &Sports) -> f64 {
        match self.game {
            Match::Tennis(_) => sports.tennis.join_m,
            Match::Hoops(_) => sports.basketball.join_m,
        }
    }

    fn shirt(&self, seat: usize) -> [f32; 4] {
        SHIRTS[(self.shirts as usize + seat * 3) % SHIRTS.len()]
    }

    fn clear(&self, world: &mut World) {
        let lent = self.lent.iter().map(|(_, entity)| entity);
        for entity in self.locals.iter().chain(&self.rackets).chain(lent) {
            world.despawn(*entity);
        }
        world.despawn(self.ball);
    }
}

/// The games on the map's courts.
pub(super) struct Sports {
    pub(super) tennis: TennisRules,
    pub(super) basketball: BasketballRules,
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
    pub(super) fn new(
        tennis: TennisRules,
        basketball: BasketballRules,
        volleyball: VolleyballRules,
        seed: u64,
    ) -> Self {
        Self {
            tennis,
            basketball,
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
            let away_m = one.middle().distance(here);
            (away_m <= one.join_m(self)).then_some((away_m, index))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, index)| index)
    }

    /// Whether people play there at all, and the share of its courts that are in use.
    fn rules_of(&self, kind: PavedKind) -> (f64, f64) {
        match kind {
            PavedKind::Tennis => (self.tennis.enabled, self.tennis.in_use_share),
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
    noises: Vec<NoiseKind>,
    /// What each place is told.
    told: Vec<(usize, String)>,
}

fn news_of_tennis(events: &[TennisEvent], game: &Tennis, watch: &mut SportWatch) -> News {
    let mut news = News::default();
    let players = game.players();
    for event in events {
        match event {
            TennisEvent::Struck { by } => {
                watch.struck.0 += 1;
                watch.struck.1 += u32::from(players[*by].taken);
                news.noises.push(NoiseKind::Ball);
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
                news.noises.push(NoiseKind::Cheer);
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
            HoopEvent::Bounced | HoopEvent::Rang => news.noises.push(NoiseKind::Ball),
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
                news.noises.push(NoiseKind::Cheer);
                news.told
                    .push((*by, format!("You won with {points} points.")));
            }
        }
    }
    news
}

impl PlayServer {
    /// What a player in a game is told.
    pub(super) fn sport_prompt(&self, peer: PeerId) -> Option<String> {
        let (index, seat) = self.sports.of(peer)?;
        let game = &self.sports.playing.get(index)?.game;
        Some(match game {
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
        })
    }

    /// What a player beside a game with a place free is told.
    pub(super) fn sport_offer(&self, player: &Player) -> Option<String> {
        if player.character.mode != Mode::OnFoot {
            return None;
        }
        let index = self.sports.in_reach(player.place.to_ecef())?;
        let one = self.sports.playing.get(index)?;
        one.taken
            .iter()
            .any(Option::is_none)
            .then(|| format!("Press E to play {}", one.game.name()))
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
        // The free place nearest to where they stand.
        let at = one.lie.of(here);
        let away = |seat: &usize| {
            let home = one.game.waits_at(*seat);
            (home.0 - at.0).hypot(home.1 - at.1)
        };
        let free = (0..one.game.seats()).filter(|seat| one.taken[*seat].is_none());
        let Some(seat) = free.min_by(|a, b| away(a).total_cmp(&away(b))) else {
            return false;
        };
        one.taken[seat] = Some(peer);
        if matches!(one.game, Match::Tennis(_)) {
            let transform = Self::person_transform(place, 0.0);
            let racket = racket_of(net_id, RACKETS[seat % RACKETS.len()]);
            let (entity, _) = spawn_replicated(context.world, transform, racket);
            one.lent.push((peer, entity));
        }
        let name = one.game.name();
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("a player joined a game of {name}"),
        );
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
            joined: 0,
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
            let (enabled, _) = self.sports.rules_of(one.court.kind);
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
        let (enabled, share) = self.sports.rules_of(court.kind);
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
        if court.kind == PavedKind::Tennis {
            let rules = &self.sports.tennis;
            let reach_m = (rules.long_m * TENNIS_ROUND, rules.wide_m * TENNIS_ROUND);
            return self.lie_at(at, court.heading_rad, reach_m);
        }
        let (sin, cos) = court.heading_rad.sin_cos();
        let ahead = DVec3::new(sin * HOOP_AHEAD_M, 0.0, -cos * HOOP_AHEAD_M);
        let middle = Geodetic::from_ecef(LocalFrame::at(at).to_world(ahead));
        let mut lie = self.lie_at(middle, court.heading_rad, HOOP_ROUND_M)?;
        lie.middle = lie.place(-HOOP_AHEAD_M, 0.0, 0.0);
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
        } else {
            let game = Basketball::new(self.sports.basketball, seed);
            let across_m = self.sports.basketball.ball_m as f32 * 2.0;
            (
                Match::Hoops(game),
                across_m,
                (Prop::Basketball, BASKETBALL_COLOR),
            )
        };
        let ball = Appearance::Primitive {
            shape: PrimitiveShape::Prop(ball),
            size: Vec3::ONE * across_m,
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
        }
        one
    }

    /// What the players at one court do, by their places. Whoever has gone, or gone off to do
    /// something else, is replaced by the local whose place it was.
    fn hands_at(&mut self, index: usize, inputs: &PlayerInputs) -> Vec<Option<(Hold, bool)>> {
        let Some(one) = self.sports.playing.get(index) else {
            return Vec::new();
        };
        let stray_m = one.join_m(&self.sports) * STRAYS_BEYOND;
        let (lie, middle) = (one.lie, one.middle());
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
                        && player.place.to_ecef().distance(middle) <= stray_m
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
        };
        let (x, y, z) = one.game.ball_at();
        let ball_at = one.lie.place(x, y, z);
        for noise in news.noises {
            self.noise.make(noise, ball_at, 0.0);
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
            };
            watch.aim_at = Some(one.lie.place(aim.0, aim.1, 0.0));
        }
        watch.joined += one.taken.iter().flatten().count();
        show(one, ball_at, person, context.world);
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

fn racket_of(by: ow_session::NetId, color: [f32; 4]) -> Appearance {
    Appearance::Carried {
        by,
        at: CarriedAt::Hand,
        shape: PrimitiveShape::Racket,
        size: Vec3::from_array(RACKET_M),
        color,
        lights_m: 0.0,
    }
}

/// Shows a game as it is now.
fn show(one: &mut Playing, ball_at: DVec3, person: &Appearance, world: &mut World) {
    if let Some(transform) = world.get_mut::<Transform>(one.ball) {
        transform.translation = ball_at;
    }
    let acting = if matches!(one.game, Match::Tennis(_)) {
        StandIn::Striking
    } else {
        StandIn::Guarding
    };
    for (seat, seen) in one.game.seen().into_iter().enumerate() {
        let Some(entity) = one.locals.get(seat).copied() else {
            continue;
        };
        let at = one.lie.place(seen.at.0, seen.at.1, seen.up_m);
        let frame = LocalFrame::at_ecef(at);
        let ahead = one.lie.along * seen.facing.0 + one.lie.across * seen.facing.1;
        let ahead = frame.direction_to_local(ahead);
        let turned = DQuat::from_rotation_y(-ahead.x.atan2(-ahead.z));
        let stands =
            Transform::from_translation(at).with_rotation((frame.orientation() * turned).as_quat());
        for entity in [Some(entity), one.rackets.get(seat).copied()] {
            if let Some(transform) = entity.and_then(|it| world.get_mut::<Transform>(it)) {
                *transform = stands;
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
    let taken = &one.taken;
    one.lent.retain(|(peer, entity)| {
        let stays = taken.contains(&Some(*peer));
        if !stays {
            world.despawn(*entity);
        }
        stays
    });
}
