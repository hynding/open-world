//! Chess tables outdoors: people play each other there by day, some wait for somebody to
//! play against, and any player may sit down on a free stool.
//!
//! White sits on stool 0 and looks the way the table faces; black sits opposite on stool 1.
//! A move is picked with four choices: the column and the row of the piece, and then those
//! of where it goes.

use super::offered::Sight;
use super::town::market::solid_of;
use super::town::{Panel, given};
use super::{PlayServer, Player};
use crate::chess_mesh::{STOOL_AT_M, chess_table_solids};
use crate::{PlayerInputs, ServerContext, spawn_replicated};
use ow_agents::{Identity, identity};
use ow_character::Mode;
use ow_entity::{Entity, World};
use ow_games::{Chess, ChessMove, ChessPiece, ChessRules, ChessSide, ChessState, square_name};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, SeededRng, Vec3};
use ow_port_net::PeerId;
use ow_port_physics::{BodyId, PhysicsPort};
use ow_port_telemetry::Severity;
use ow_session::{Appearance, Dents, StandIn};
use std::collections::BTreeMap;
use std::f64::consts::PI;

/// How near a player a table is set up, and beyond which it is taken away, in metres.
const SET_UP_WITHIN_M: f64 = 160.0;
const TAKEN_BEYOND_M: f64 = 200.0;
/// How near a player has to be for those at a table to stay on after hours, in metres.
const STAY_WITHIN_M: f64 = 60.0;
/// How near a stool one has to be to sit down, in metres.
const REACH_M: f64 = 1.4;
/// How far to the side of a stool whoever gets up stands, in metres.
const STANDS_ASIDE_M: f64 = 0.7;
/// A stick pushed less than this is not a step.
const STEPS_FROM: f32 = 0.3;
/// Rain above this has nobody sit there, in millimetres an hour.
const RAINED_OFF_MM_H: f64 = 0.3;
/// Mixed into the session's number for who sits where.
const CHESS_SALT: u64 = 0x0063_6865_7373;
/// The colours those at the tables wear.
const COATS: [[f32; 4]; 5] = [
    [0.12, 0.16, 0.28, 1.0],
    [0.42, 0.12, 0.08, 1.0],
    [0.2, 0.26, 0.14, 1.0],
    [0.5, 0.44, 0.32, 1.0],
    [0.1, 0.1, 0.11, 1.0],
];

/// Where a chess table stands in the world.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedChessTable {
    /// The place. Its height does not count.
    pub at: Geodetic,
    /// The compass direction whoever has white looks, in radians.
    pub faces_rad: f64,
}

/// Somebody from the town who sits at a table.
struct Sitter {
    who: Identity,
    entity: Entity,
    /// How many moves ahead they see, and how far off they judge one, in hundredths of a
    /// pawn.
    sees: u32,
    slips: f64,
}

/// A table that is set up.
struct Table {
    foot: Geodetic,
    faces_rad: f64,
    entity: Entity,
    men: Entity,
    solid: Option<BodyId>,
    sitters: [Option<Sitter>; 2],
    chess: Chess,
    /// How long until whoever of the town is to move does, or until the pieces are set up
    /// again after a game, in seconds.
    waits_s: f64,
    /// The last thing that was said or done there.
    told: String,
    /// The number of the day the sitters came, and how many games were begun since.
    day: i64,
    games: u64,
}

/// The chess tables near players, by their places in the configuration.
pub(super) struct Tables {
    pub(super) rules: ChessRules,
    out: BTreeMap<usize, Table>,
    watch: ChessWatch,
}

/// What goes on at the chess tables, kept as a resource of the server's world for checks and
/// tools to read.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChessWatch {
    /// The tables that are set up: where each is, how many sit at it and how many moves have
    /// been made in the game there.
    pub tables: Vec<(Geodetic, usize, u32)>,
    /// How many games have come to an end in this session.
    pub ended: u32,
    /// How many of those a player won.
    pub won_by_players: u32,
}

impl Tables {
    pub(super) fn new(rules: ChessRules) -> Self {
        Self {
            rules,
            out: BTreeMap::new(),
            watch: ChessWatch::default(),
        }
    }
}

/// The side whoever sits on a stool has.
fn side_of(stool: usize) -> ChessSide {
    if stool == 0 {
        ChessSide::White
    } else {
        ChessSide::Black
    }
}

fn stool_of(side: ChessSide) -> usize {
    usize::from(side == ChessSide::Black)
}

/// The letter of a piece: a capital for white.
fn letter(side: ChessSide, piece: ChessPiece) -> char {
    let letter = match piece {
        ChessPiece::Pawn => 'p',
        ChessPiece::Knight => 'n',
        ChessPiece::Bishop => 'b',
        ChessPiece::Rook => 'r',
        ChessPiece::Queen => 'q',
        ChessPiece::King => 'k',
    };
    match side {
        ChessSide::White => letter.to_ascii_uppercase(),
        ChessSide::Black => letter,
    }
}

/// How the pieces of a game look.
fn look_of(chess: &Chess) -> Appearance {
    let mut squares = [0; 32];
    for square in 0..64_u8 {
        let what = chess.on(square).map_or(0, |(side, piece)| {
            let piece = match piece {
                ChessPiece::Pawn => 1,
                ChessPiece::Knight => 2,
                ChessPiece::Bishop => 3,
                ChessPiece::Rook => 4,
                ChessPiece::Queen => 5,
                ChessPiece::King => 6,
            };
            piece + if side == ChessSide::White { 0 } else { 6 }
        });
        let shift = if square.is_multiple_of(2) { 0 } else { 4 };
        squares[usize::from(square / 2)] |= what << shift;
    }
    Appearance::Chessmen {
        squares,
        last: chess.last().map_or([0; 2], |way| [way.from, way.to]),
    }
}

impl Table {
    /// Where whoever sits on a stool is, and the compass direction they look, in radians.
    fn stool(&self, stool: usize) -> (Geodetic, f64) {
        let looks_rad = self.faces_rad + if stool == 0 { 0.0 } else { PI };
        let back = ow_character::heading_vector(looks_rad) * -f64::from(STOOL_AT_M);
        let at = Geodetic::from_ecef(LocalFrame::at(self.foot).to_world(back));
        let at = Geodetic::new(at.latitude_rad, at.longitude_rad, self.foot.height_m);
        (at, looks_rad)
    }

    fn vanish(self, world: &mut World, physics: &mut dyn PhysicsPort) {
        let sitters = self.sitters.into_iter().flatten().map(|one| one.entity);
        for entity in [self.entity, self.men].into_iter().chain(sitters) {
            world.despawn(entity);
        }
        if let Some(body) = self.solid {
            let _ = physics.remove_body(body);
        }
    }

    /// Sets the pieces up for another game.
    fn begins(&mut self, world: &mut World) {
        self.chess = Chess::new();
        self.games += 1;
        self.shows(world);
    }

    fn shows(&self, world: &mut World) {
        let _ = world.insert(self.men, look_of(&self.chess));
    }
}

impl PlayServer {
    /// Who of the players sits at a table, by stool.
    fn players_at(&self, table: usize) -> [Option<PeerId>; 2] {
        let mut at = [None; 2];
        for (peer, player) in &self.players {
            if let Some((_, stool)) = player.at_chess.filter(|(which, _)| *which == table)
                && let Some(held) = at.get_mut(stool)
            {
                *held = Some(*peer);
            }
        }
        at
    }

    /// The free stool a player could sit down on.
    fn stool_near(&self, player: &Player) -> Option<(usize, usize)> {
        if !Self::has_hands_free(player) || player.character.mode != Mode::OnFoot {
            return None;
        }
        let here = player.place.to_ecef();
        let mut nearest: Option<(f64, (usize, usize))> = None;
        for (index, table) in &self.chess.out {
            if table.foot.to_ecef().distance(here) > REACH_M * 2.0 {
                continue;
            }
            let players = self.players_at(*index);
            for stool in 0..2 {
                if table.sitters[stool].is_some() || players[stool].is_some() {
                    continue;
                }
                let away_m = table.stool(stool).0.to_ecef().distance(here);
                if away_m < REACH_M && nearest.is_none_or(|(least, _)| away_m < least) {
                    nearest = Some((away_m, (*index, stool)));
                }
            }
        }
        nearest.map(|(_, stool)| stool)
    }

    /// The chess table a player could sit down at.
    pub(super) fn chess_sight(&self, player: &Player) -> Option<Sight> {
        let (index, _) = self.stool_near(player)?;
        Some(Sight::Entity(self.chess.out.get(&index)?.entity))
    }

    /// What whoever sits opposite somebody is called, if anybody does.
    fn opposite(&self, table: usize, stool: usize) -> Option<String> {
        let other = 1 - stool.min(1);
        let of_town = self.chess.out.get(&table)?.sitters[other].as_ref();
        if let Some(sitter) = of_town {
            return Some(given(&sitter.who).to_owned());
        }
        self.players_at(table)[other].map(|_| "another player".to_owned())
    }

    /// What the use control would do at a chess table.
    pub(super) fn chess_prompt(&self, player: &Player) -> Option<String> {
        if player.at_chess.is_some() {
            return Some(if player.panel == Panel::Closed {
                "Press E to go on with the game. Move to get up".to_owned()
            } else {
                String::new()
            });
        }
        let (table, stool) = self.stool_near(player)?;
        Some(match self.opposite(table, stool) {
            Some(name) => format!("Press E to play chess with {name}"),
            None => "Press E to sit down at the chess table".to_owned(),
        })
    }

    /// The use control at a chess table. Returns whether the press was used up.
    pub(super) fn use_chess(&mut self, peer: PeerId, context: &mut ServerContext<'_>) -> bool {
        let Some(player) = self.players.get(&peer) else {
            return false;
        };
        let open = Panel::Chess {
            picks: Vec::new(),
            said: String::new(),
        };
        if player.at_chess.is_some() {
            if let Some(player) = self.players.get_mut(&peer) {
                player.panel = if player.panel == Panel::Closed {
                    open
                } else {
                    Panel::Closed
                };
            }
            return true;
        }
        let Some((index, stool)) = self.stool_near(player) else {
            return false;
        };
        let is_alone = self.opposite(index, stool).is_none();
        if let Some(player) = self.players.get_mut(&peer) {
            player.at_chess = Some((index, stool));
            player.panel = open;
            player.fighter.bout.call_off();
        }
        if let Some(table) = self.chess.out.get_mut(&index) {
            table.told.clear();
            table.begins(context.world);
            table.waits_s = self.chess.rules.thinks_least_s;
        }
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            if is_alone {
                "a player sat down at a chess table"
            } else {
                "a player sat down to a game of chess"
            },
        );
        true
    }

    /// Has a player get up from a chess table. The game there is over.
    fn gets_up_from_chess(&mut self, peer: PeerId, context: &mut ServerContext<'_>) {
        let Some((index, stool)) = self
            .players
            .get_mut(&peer)
            .and_then(|player| player.at_chess.take())
        else {
            return;
        };
        let Some(table) = self.chess.out.get_mut(&index) else {
            return;
        };
        let (at, looks_rad) = table.stool(stool);
        table.told = "The other player has got up.".to_owned();
        table.waits_s = self.chess.rules.thinks_least_s;
        if table.chess.moves() > 0 {
            table.begins(context.world);
        }
        let aside = ow_character::heading_vector(looks_rad + PI * 0.5) * STANDS_ASIDE_M;
        let beside = Geodetic::from_ecef(LocalFrame::at(at).to_world(aside));
        let ground_m =
            self.ground
                .surface_m(beside.latitude_rad, beside.longitude_rad, at.height_m);
        if let Some(player) = self.players.get_mut(&peer) {
            player.place = Geodetic {
                height_m: ground_m.unwrap_or(at.height_m),
                ..beside
            };
            if matches!(player.panel, Panel::Chess { .. }) {
                player.panel = Panel::Closed;
            }
        }
    }

    /// The lines of the panel of a game: who is played, the board from the player's side,
    /// and what the next choice picks.
    pub(super) fn chess_lines(&self, player: &Player, picks: &[u8], said: &str) -> Vec<String> {
        let Some((index, stool)) = player.at_chess else {
            return Vec::new();
        };
        let Some(table) = self.chess.out.get(&index) else {
            return Vec::new();
        };
        let side = side_of(stool);
        let opposite = self.opposite(index, stool);
        let whose = match side {
            ChessSide::White => "You have the white pieces",
            ChessSide::Black => "You have the black pieces",
        };
        let mut lines = vec![match &opposite {
            Some(name) => format!("Chess with {name}. {whose}"),
            None => format!("Nobody sits opposite yet. {whose}"),
        }];
        lines.push(if said.is_empty() {
            table.told.clone()
        } else {
            said.to_owned()
        });
        // The row nearest to the player is the lowest line.
        for down in 0..8_u8 {
            let row = if side == ChessSide::White {
                7 - down
            } else {
                down
            };
            let mut line = String::from("  ");
            for across in 0..8_u8 {
                let column = if side == ChessSide::White {
                    across
                } else {
                    7 - across
                };
                let what = table.chess.on(row * 8 + column);
                line.push(what.map_or('.', |(side, piece)| letter(side, piece)));
                line.push(' ');
            }
            line.push_str(&format!(" {}", row + 1));
            lines.push(line);
        }
        lines.push(if side == ChessSide::White {
            "  a b c d e f g h".to_owned()
        } else {
            "  h g f e d c b a".to_owned()
        });
        let state = table.chess.state();
        lines.push(match (state, picks) {
            (ChessState::GoesOn { .. }, _) if opposite.is_none() => {
                "Waiting for somebody to sit down".to_owned()
            }
            (ChessState::GoesOn { .. }, _) if table.chess.to_move() != side => {
                "It is the other's move".to_owned()
            }
            (ChessState::GoesOn { .. }, []) => {
                "Your move. Which column is the piece in: 1 to 8 for a to h".to_owned()
            }
            (ChessState::GoesOn { .. }, [_]) => {
                "And which row is it in: 1 to 8, or 9 to pick again".to_owned()
            }
            (ChessState::GoesOn { .. }, [column, row]) => format!(
                "From {}. To which column: 1 to 8, or 9 to pick again",
                square_name(row * 8 + column)
            ),
            (ChessState::GoesOn { .. }, _) => {
                "And to which row: 1 to 8, or 9 to pick again".to_owned()
            }
            _ => "The pieces are being set up again".to_owned(),
        });
        lines
    }

    /// Takes a choice of a player at a chess table: `line` is a column or a row, 0 to 7, and
    /// 8 begins the move again.
    pub(super) fn choose_at_chess(
        &mut self,
        peer: PeerId,
        mut picks: Vec<u8>,
        line: usize,
        context: &mut ServerContext<'_>,
    ) {
        let Some((index, stool)) = self.players.get(&peer).and_then(|player| player.at_chess)
        else {
            return;
        };
        let has_other = self.opposite(index, stool).is_some();
        let rules = self.chess.rules;
        let Some(table) = self.chess.out.get_mut(&index) else {
            return;
        };
        let side = side_of(stool);
        if !has_other || table.chess.to_move() != side {
            return;
        }
        let mut said = String::new();
        match u8::try_from(line) {
            Ok(pick) if pick < 8 => picks.push(pick),
            _ => picks.clear(),
        }
        if let [column, row] = picks[..]
            && table
                .chess
                .on(row * 8 + column)
                .is_none_or(|(whose, _)| whose != side)
        {
            said = format!(
                "None of your pieces is on {}",
                square_name(row * 8 + column)
            );
            picks.clear();
        }
        if let [from_column, from_row, to_column, to_row] = picks[..] {
            let (from, to) = (from_row * 8 + from_column, to_row * 8 + to_column);
            let way = table
                .chess
                .allowed()
                .into_iter()
                .find(|way| (way.from, way.to) == (from, to));
            picks.clear();
            match way {
                Some(way) => {
                    let mut rng = self.rng_of(index, 1);
                    self.moves_at(index, way, context);
                    if let Some(table) = self.chess.out.get_mut(&index) {
                        table.waits_s = thinks_s(&rules, &mut rng);
                    }
                }
                None => {
                    said = format!(
                        "That piece may not go from {} to {} now",
                        square_name(from),
                        square_name(to)
                    );
                }
            }
        }
        if let Some(player) = self.players.get_mut(&peer) {
            player.panel = Panel::Chess { picks, said };
        }
    }

    /// Numbers of a table's own for what happens next there.
    fn rng_of(&self, index: usize, what: u64) -> SeededRng {
        let (games, moves) = self.chess.out.get(&index).map_or((0, 0), |table| {
            (table.games, u64::from(table.chess.moves()))
        });
        SeededRng::new(self.config.weather_seed ^ CHESS_SALT)
            .fork(index as u64)
            .fork(games)
            .fork(moves)
            .fork(what)
    }

    /// Makes a move at a table and says what came of it.
    fn moves_at(&mut self, index: usize, way: ChessMove, context: &mut ServerContext<'_>) {
        let players = self.players_at(index);
        let Some(table) = self.chess.out.get_mut(&index) else {
            return;
        };
        let side = table.chess.to_move();
        let words = table.chess.words(way);
        if !table.chess.play(way) {
            return;
        }
        table.shows(context.world);
        let stool = stool_of(side);
        let name = |stool: usize| match table.sitters[stool].as_ref() {
            Some(sitter) => given(&sitter.who).to_owned(),
            None => "Player".to_owned(),
        };
        let mover = name(stool);
        let state = table.chess.state();
        table.told = match state {
            ChessState::GoesOn { check: false } => format!("{mover}: {words}"),
            ChessState::GoesOn { check: true } => format!("{mover}: {words}. Check!"),
            ChessState::Won(_) => format!("{mover}: {words}. Checkmate!"),
            ChessState::Drawn => format!("{mover}: {words}. It is a draw"),
        };
        if matches!(state, ChessState::GoesOn { .. }) {
            return;
        }
        table.waits_s = self.chess.rules.looks_back_s;
        let is_won = matches!(state, ChessState::Won(_));
        self.chess.watch.ended += 1;
        self.chess.watch.won_by_players += u32::from(is_won && players[stool].is_some());
        let moves = table.chess.moves();
        let how = match (state, players[stool].is_some()) {
            (ChessState::Won(_), true) => "a player won a game of chess",
            (ChessState::Won(_), false) => "somebody won a game of chess",
            _ => "a game of chess ended in a draw",
        };
        context.ports.telemetry.log(
            Severity::Info,
            "play",
            &format!("{how} after {moves} moves"),
        );
    }

    /// One tick of the chess tables.
    pub(super) fn step_chess(
        &mut self,
        inputs: &PlayerInputs,
        dt: f64,
        context: &mut ServerContext<'_>,
    ) {
        if self.config.chess_tables.is_empty() || self.chess.rules.enabled < 0.5 {
            return;
        }
        self.set_tables_up(context);
        let mut up = Vec::new();
        for (peer, player) in &mut self.players {
            let Some((index, stool)) = player.at_chess else {
                continue;
            };
            let input = inputs.of(*peer).copied().unwrap_or_default();
            let ends = input.forward.abs() > STEPS_FROM
                || input.right.abs() > STEPS_FROM
                || input.jump
                || player.composure.is_down()
                || !player.character.is_alive();
            let Some(table) = self.chess.out.get(&index).filter(|_| !ends) else {
                up.push(*peer);
                continue;
            };
            let (at, looks_rad) = table.stool(stool);
            player.place = at;
            player.character.facing_rad = looks_rad;
            player.character.velocity = DVec3::ZERO;
            player.speed_m_s = 0.0;
            player.climb_m_s = 0.0;
            player.above_m = 0.0;
        }
        for peer in up {
            self.gets_up_from_chess(peer, context);
        }
        let tables: Vec<usize> = self.chess.out.keys().copied().collect();
        for index in tables {
            self.step_table(index, dt, context);
        }
        self.chess.watch.tables = self
            .chess
            .out
            .iter()
            .map(|(index, table)| {
                let players = self.players_at(*index).into_iter().flatten().count();
                let sit = table.sitters.iter().flatten().count() + players;
                (table.foot, sit, table.chess.moves())
            })
            .collect();
        context.world.insert_resource(self.chess.watch.clone());
    }

    /// One tick of a table: whoever of the town is to move thinks, and moves.
    fn step_table(&mut self, index: usize, dt: f64, context: &mut ServerContext<'_>) {
        let players = self.players_at(index);
        let rules = self.chess.rules;
        let mut rng = self.rng_of(index, 0);
        let Some(table) = self.chess.out.get_mut(&index) else {
            return;
        };
        let is_full =
            (0..2).all(|stool| players[stool].is_some() || table.sitters[stool].is_some());
        let goes_on = matches!(table.chess.state(), ChessState::GoesOn { .. });
        let mover = table.sitters[stool_of(table.chess.to_move())].as_ref();
        if !is_full || (goes_on && mover.is_none()) {
            return;
        }
        table.waits_s -= dt;
        if table.waits_s > 0.0 {
            return;
        }
        table.waits_s = thinks_s(&rules, &mut rng);
        if !goes_on {
            table.told = "Another game".to_owned();
            table.begins(context.world);
            return;
        }
        let way = mover.and_then(|sitter| {
            let most = rules.most_positions.clamp(1.0, 100_000.0) as u32;
            table.chess.think(sitter.sees, most, sitter.slips, &mut rng)
        });
        if let Some(way) = way {
            self.moves_at(index, way, context);
        }
    }

    /// Sets up the tables near players, has people come to them and go home, and takes the
    /// others away.
    fn set_tables_up(&mut self, context: &mut ServerContext<'_>) {
        /// How often it is looked, in ticks.
        const LOOKS_EVERY_TICKS: u64 = 30;
        if !context.clock.tick().0.is_multiple_of(LOOKS_EVERY_TICKS) {
            return;
        }
        let local_hours = self.local_hours(context.clock.simulated_seconds());
        let (day, hour) = (
            (local_hours / 24.0).floor() as i64,
            local_hours.rem_euclid(24.0),
        );
        let rules = self.chess.rules;
        let is_open = (rules.from_hour..rules.until_hour).contains(&hour)
            && self.weather.rain_mm_h < RAINED_OFF_MM_H;
        let watchers = self.watchers();
        let away_m = |at: Geodetic| {
            let at = at.to_ecef();
            watchers
                .iter()
                .map(|watcher| watcher.distance(at))
                .fold(f64::MAX, f64::min)
        };
        let physics = context.ports.physics.as_mut();
        let far: Vec<usize> = self
            .chess
            .out
            .iter()
            .filter(|(_, table)| away_m(table.foot) > TAKEN_BEYOND_M)
            .map(|(index, _)| *index)
            .collect();
        for index in far {
            if let Some(table) = self.chess.out.remove(&index) {
                table.vanish(context.world, physics);
            }
        }
        for (index, placed) in self.config.chess_tables.iter().enumerate() {
            let at = placed.at;
            if self.chess.out.contains_key(&index)
                || away_m(at) > SET_UP_WITHIN_M
                || Self::is_ceded(&self.ceded, at.to_ecef())
                || !self.ground.is_ready_at(at.latitude_rad, at.longitude_rad)
            {
                continue;
            }
            let under = self
                .ground
                .surface_m(at.latitude_rad, at.longitude_rad, 0.0);
            let Some(height_m) = under else {
                continue;
            };
            let foot = Geodetic::new(at.latitude_rad, at.longitude_rad, height_m);
            let stands = Self::person_transform(foot, placed.faces_rad);
            let look = figure(
                StandIn::ChessTable,
                crate::chess_mesh::CHESS_TABLE_M,
                [1.0; 4],
            );
            let chess = Chess::new();
            let table = Table {
                foot,
                faces_rad: placed.faces_rad,
                entity: spawn_replicated(context.world, stands, look).0,
                men: spawn_replicated(context.world, stands, look_of(&chess)).0,
                solid: solid_of(physics, foot, placed.faces_rad, &chess_table_solids()),
                sitters: [None, None],
                chess,
                waits_s: rules.thinks_least_s,
                told: String::new(),
                day: day - 1,
                games: 0,
            };
            self.chess.out.insert(index, table);
        }
        let person_m = self.person_size();
        let seed = self.config.weather_seed ^ CHESS_SALT;
        let sat: Vec<usize> = self
            .players
            .values()
            .filter_map(|player| player.at_chess)
            .map(|(table, _)| table)
            .collect();
        for (index, table) in &mut self.chess.out {
            let has_sitters = table.sitters.iter().any(Option::is_some);
            if !is_open && has_sitters && away_m(table.foot) > STAY_WITHIN_M {
                for sitter in table.sitters.iter_mut().filter_map(Option::take) {
                    context.world.despawn(sitter.entity);
                }
                table.begins(context.world);
            }
            if !is_open || table.day == day || has_sitters || sat.contains(index) {
                continue;
            }
            table.day = day;
            let mut rng = SeededRng::new(seed).fork(*index as u64).fork(day as u64);
            let drawn = rng.next_f64();
            // One who waits leaves white to whoever comes.
            let stools: &[usize] = if drawn < rules.play_share {
                &[0, 1]
            } else if drawn < rules.play_share + rules.waits_share {
                &[1]
            } else {
                &[]
            };
            for stool in stools {
                let who = identity(rng.next_u64());
                let (at, looks_rad) = table.stool(*stool);
                let color = COATS[rng.index(COATS.len())];
                let skill = rng.next_f64();
                let best = rules.best_sees.clamp(1.0, 3.0);
                let look = figure(StandIn::Sitting, person_m, color);
                let stands = Self::person_transform(at, looks_rad);
                table.sitters[*stool] = Some(Sitter {
                    who,
                    entity: spawn_replicated(context.world, stands, look).0,
                    sees: (1.0 + skill * best).floor().clamp(1.0, best) as u32,
                    slips: rules.worst_slips.max(0.0) * (1.0 - skill),
                });
            }
            if !stools.is_empty() {
                context.ports.telemetry.log(
                    Severity::Info,
                    "play",
                    &format!(
                        "{} at a chess table at {:.6}, {:.6}",
                        if stools.len() > 1 {
                            "two people play"
                        } else {
                            "somebody waits for a game"
                        },
                        table.foot.latitude_deg(),
                        table.foot.longitude_deg()
                    ),
                );
            }
        }
    }
}

/// How long somebody thinks about a move, in seconds.
fn thinks_s(rules: &ChessRules, rng: &mut SeededRng) -> f64 {
    let least_s = rules.thinks_least_s.max(0.0);
    least_s + (rules.thinks_most_s - least_s).max(0.0) * rng.next_f64()
}

fn figure(kind: StandIn, size: Vec3, color: [f32; 4]) -> Appearance {
    Appearance::Figure {
        kind,
        size,
        color,
        ground_drop: 0.0,
        dents: Dents::NONE,
    }
}
