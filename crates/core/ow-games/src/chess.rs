//! Chess: the board, every rule of how the pieces move and how a game ends, and how
//! someone who knows it picks a move.
//!
//! A square is a number from 0 to 63: its column, `a` to `h`, plus eight times its row,
//! where row 0 is the one nearest to whoever has the white pieces.

use ow_math::SeededRng;
use ow_rules::rule_struct;
use std::fmt::Write;

rule_struct! {
    /// The people who play chess at the tables outdoors.
    pub struct ChessRules under "chess" {
        /// 1 has tables where people play chess; 0 has none.
        enabled: 1.0,
        /// The hour people come to the tables, 0 to 24.
        from_hour: 9.0,
        /// The hour they go home, 0 to 24.
        until_hour: 20.0,
        /// The share of the tables, 0 to 1, where two people play each other.
        play_share: 0.4,
        /// The share of the tables, 0 to 1, where one waits for somebody to play against.
        waits_share: 0.45,
        /// The least time somebody thinks about a move, in seconds.
        thinks_least_s: 1.5,
        /// The longest time somebody thinks about a move, in seconds.
        thinks_most_s: 6.0,
        /// How long the end of a game is looked at before the pieces are set up again, in
        /// seconds.
        looks_back_s: 12.0,
        /// How many moves ahead the best of them see: 1, 2 or 3.
        best_sees: 2.0,
        /// How far off the worst of them judge a move, in hundredths of a pawn.
        worst_slips: 260.0,
        /// How many positions somebody looks at, at the most, to find a move.
        most_positions: 2500.0,
    }
}

/// How many squares there are along a side.
const SIDE: i32 = 8;
/// After so many moves by either side without a pawn moved or a piece taken, it is a draw.
const QUIET_MOVES_DRAW: u32 = 100;
/// So many times the same position is a draw.
const TIMES_SEEN_DRAW: usize = 3;
/// What a lost game is worth, in hundredths of a pawn: more than all the pieces.
const LOST: i32 = 100_000;
/// How far takes are looked at beyond the depth thought to, in moves.
const TAKES_BEYOND: u32 = 4;

/// Whose piece it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChessSide {
    /// Whoever moves first.
    White,
    /// Whoever moves second.
    Black,
}

impl ChessSide {
    /// The other one.
    pub fn other(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }

    /// The way its pawns go, in rows, and the row its pieces start on.
    fn ahead(self) -> (i32, i32) {
        match self {
            Self::White => (1, 0),
            Self::Black => (-1, SIDE - 1),
        }
    }
}

/// A kind of piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ChessPiece {
    /// Goes one ahead, or two at first, and takes aslant.
    Pawn,
    /// Leaps two one way and one the other.
    Knight,
    /// Goes aslant.
    Bishop,
    /// Goes straight.
    Rook,
    /// Goes straight and aslant.
    Queen,
    /// Goes one square any way, and must never be left where it can be taken.
    King,
}

impl ChessPiece {
    /// Its name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Pawn => "pawn",
            Self::Knight => "knight",
            Self::Bishop => "bishop",
            Self::Rook => "rook",
            Self::Queen => "queen",
            Self::King => "king",
        }
    }

    /// What it is worth, in hundredths of a pawn.
    fn worth(self) -> i32 {
        match self {
            Self::Pawn => 100,
            Self::Knight => 320,
            Self::Bishop => 330,
            Self::Rook => 500,
            Self::Queen => 900,
            Self::King => 0,
        }
    }
}

/// The ways a piece goes straight and aslant, and how a knight leaps, in columns and rows.
const STRAIGHT: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const ASLANT: [(i32, i32); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const LEAPS: [(i32, i32); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];

/// A move from a square to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ChessMove {
    /// Where the piece stands.
    pub from: u8,
    /// Where it goes. A king who castles goes two columns.
    pub to: u8,
    /// What a pawn that reaches the far side becomes.
    pub becomes: Option<ChessPiece>,
}

/// How a game stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChessState {
    /// It goes on, and the king of whoever is to move may be attacked.
    GoesOn {
        /// Whether it is.
        check: bool,
    },
    /// This side has won: the other's king cannot get away.
    Won(ChessSide),
    /// Nobody has won and nobody can, or the same went on for too long.
    Drawn,
}

type Square = Option<(ChessSide, ChessPiece)>;

/// A position: where every piece is, who is to move and what else counts.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Position {
    squares: [Square; 64],
    to_move: ChessSide,
    /// Whether white and black may still castle towards column `h` and towards `a`.
    castles: [[bool; 2]; 2],
    /// The square a pawn has just gone over, which a pawn may take it on.
    passed: Option<u8>,
}

/// A game of chess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chess {
    now: Position,
    /// The positions since a pawn was last moved or a piece taken.
    seen: Vec<Position>,
    last: Option<ChessMove>,
    moves: u32,
}

fn at(column: i32, row: i32) -> Option<u8> {
    ((0..SIDE).contains(&column) && (0..SIDE).contains(&row)).then_some((row * SIDE + column) as u8)
}

fn column_and_row(square: u8) -> (i32, i32) {
    (i32::from(square) % SIDE, i32::from(square) / SIDE)
}

/// The name of a square, such as `e4`.
pub fn square_name(square: u8) -> String {
    let (column, row) = column_and_row(square.min(63));
    let letter = char::from(b'a' + column as u8);
    format!("{letter}{}", row + 1)
}

impl Position {
    fn start() -> Self {
        use ChessPiece::{Bishop, King, Knight, Pawn, Queen, Rook};
        let mut squares = [None; 64];
        for (column, piece) in [Rook, Knight, Bishop, Queen, King, Bishop, Knight, Rook]
            .into_iter()
            .enumerate()
        {
            squares[column] = Some((ChessSide::White, piece));
            squares[column + 8] = Some((ChessSide::White, Pawn));
            squares[column + 48] = Some((ChessSide::Black, Pawn));
            squares[column + 56] = Some((ChessSide::Black, piece));
        }
        Self {
            squares,
            to_move: ChessSide::White,
            castles: [[true; 2]; 2],
            passed: None,
        }
    }

    fn on(&self, square: u8) -> Square {
        self.squares.get(usize::from(square)).copied().flatten()
    }

    fn put(&mut self, square: u8, what: Square) {
        if let Some(held) = self.squares.get_mut(usize::from(square)) {
            *held = what;
        }
    }

    /// Whether `side` could take whatever stands on a square.
    fn is_attacked(&self, square: u8, side: ChessSide) -> bool {
        let (column, row) = column_and_row(square);
        let is_there = |away: (i32, i32), pieces: &[ChessPiece]| {
            at(column + away.0, row + away.1)
                .and_then(|from| self.on(from))
                .is_some_and(|(whose, piece)| whose == side && pieces.contains(&piece))
        };
        let (ahead, _) = side.ahead();
        if [-1, 1]
            .into_iter()
            .any(|aside| is_there((aside, -ahead), &[ChessPiece::Pawn]))
            || LEAPS
                .into_iter()
                .any(|away| is_there(away, &[ChessPiece::Knight]))
            || STRAIGHT
                .into_iter()
                .chain(ASLANT)
                .any(|away| is_there(away, &[ChessPiece::King]))
        {
            return true;
        }
        let comes_along = |ways: [(i32, i32); 4], piece: ChessPiece| {
            ways.into_iter().any(|(x, y)| {
                (1..SIDE)
                    .map_while(|steps| at(column + x * steps, row + y * steps))
                    .find_map(|from| self.on(from))
                    .is_some_and(|(whose, found)| {
                        whose == side && (found == piece || found == ChessPiece::Queen)
                    })
            })
        };
        comes_along(STRAIGHT, ChessPiece::Rook) || comes_along(ASLANT, ChessPiece::Bishop)
    }

    fn is_in_check(&self, side: ChessSide) -> bool {
        let king = Some((side, ChessPiece::King));
        let stands = self.squares.iter().position(|square| *square == king);
        stands.is_some_and(|square| self.is_attacked(square as u8, side.other()))
    }

    /// Every way the pieces of whoever is to move can go, whether or not that leaves
    /// their king to be taken. With `takes_only`, only what takes something.
    fn ways(&self, takes_only: bool) -> Vec<ChessMove> {
        let mut found = Vec::with_capacity(48);
        for square in 0..64 {
            if let Some((side, piece)) = self.on(square)
                && side == self.to_move
            {
                self.ways_of(square, piece, takes_only, &mut found);
            }
        }
        found
    }

    fn ways_of(&self, from: u8, piece: ChessPiece, takes_only: bool, found: &mut Vec<ChessMove>) {
        let (column, row) = column_and_row(from);
        let side = self.to_move;
        let mut slides = |ways: &[(i32, i32)], most: i32| {
            for (x, y) in ways {
                for to in (1..=most).map_while(|steps| at(column + x * steps, row + y * steps)) {
                    let there = self.on(to);
                    if there.is_some_and(|(whose, _)| whose == side) {
                        break;
                    }
                    if there.is_some() || !takes_only {
                        found.push(ChessMove {
                            from,
                            to,
                            becomes: None,
                        });
                    }
                    if there.is_some() {
                        break;
                    }
                }
            }
        };
        match piece {
            ChessPiece::Knight => slides(&LEAPS, 1),
            ChessPiece::Bishop => slides(&ASLANT, SIDE),
            ChessPiece::Rook => slides(&STRAIGHT, SIDE),
            ChessPiece::Queen => {
                slides(&STRAIGHT, SIDE);
                slides(&ASLANT, SIDE);
            }
            ChessPiece::King => {
                slides(&STRAIGHT, 1);
                slides(&ASLANT, 1);
                if !takes_only {
                    self.castling(from, found);
                }
            }
            ChessPiece::Pawn => self.pawn_ways(from, takes_only, found),
        }
    }

    fn pawn_ways(&self, from: u8, takes_only: bool, found: &mut Vec<ChessMove>) {
        let (column, row) = column_and_row(from);
        let side = self.to_move;
        let (ahead, home) = side.ahead();
        let last_row = if home == 0 { SIDE - 1 } else { 0 };
        let mut goes = |to: u8| {
            if column_and_row(to).1 == last_row {
                for becomes in [
                    ChessPiece::Queen,
                    ChessPiece::Knight,
                    ChessPiece::Rook,
                    ChessPiece::Bishop,
                ] {
                    found.push(ChessMove {
                        from,
                        to,
                        becomes: Some(becomes),
                    });
                }
            } else {
                found.push(ChessMove {
                    from,
                    to,
                    becomes: None,
                });
            }
        };
        for aside in [-1, 1] {
            let Some(to) = at(column + aside, row + ahead) else {
                continue;
            };
            let takes = self.on(to).is_some_and(|(whose, _)| whose != side);
            if takes || self.passed == Some(to) {
                goes(to);
            }
        }
        let free = |to: Option<u8>| to.filter(|to| self.on(*to).is_none());
        let one = free(at(column, row + ahead));
        if let Some(to) = one.filter(|to| !takes_only || column_and_row(*to).1 == last_row) {
            goes(to);
        }
        if row == home + ahead
            && !takes_only
            && one.is_some()
            && let Some(to) = free(at(column, row + 2 * ahead))
        {
            goes(to);
        }
    }

    fn castling(&self, king: u8, found: &mut Vec<ChessMove>) {
        let side = self.to_move;
        let foe = side.other();
        let may = self.castles[side as usize];
        let is_free = |square: u8| self.on(square).is_none();
        let is_safe = |square: u8| !self.is_attacked(square, foe);
        let ways = [
            (may[0], [king + 1, king + 2], king + 2),
            (
                may[1],
                [king.wrapping_sub(1), king.wrapping_sub(2)],
                king.wrapping_sub(3),
            ),
        ];
        for (may, over, also_free) in ways {
            if may
                && over
                    .into_iter()
                    .all(|square| is_free(square) && is_safe(square))
                && is_free(also_free)
                && is_safe(king)
            {
                found.push(ChessMove {
                    from: king,
                    to: over[1],
                    becomes: None,
                });
            }
        }
    }

    /// The position after a move. Returns whether that took something or moved a pawn too.
    fn after(&self, way: ChessMove) -> (Self, bool) {
        let mut next = self.clone();
        let Some((side, piece)) = self.on(way.from) else {
            return (next, false);
        };
        let (ahead, home) = side.ahead();
        let takes = self.on(way.to).is_some();
        next.put(way.from, None);
        next.put(way.to, Some((side, way.becomes.unwrap_or(piece))));
        next.passed = None;
        let (from_column, from_row) = column_and_row(way.from);
        let (to_column, to_row) = column_and_row(way.to);
        match piece {
            ChessPiece::Pawn => {
                if self.passed == Some(way.to)
                    && let Some(taken) = at(to_column, to_row - ahead)
                {
                    next.put(taken, None);
                }
                if (to_row - from_row).abs() == 2 {
                    next.passed = at(from_column, from_row + ahead);
                }
            }
            ChessPiece::King => {
                next.castles[side as usize] = [false; 2];
                if (to_column - from_column).abs() == 2 {
                    // The rook comes to the king's other side.
                    let (corner, beside) = if to_column > from_column {
                        (SIDE - 1, to_column - 1)
                    } else {
                        (0, to_column + 1)
                    };
                    if let (Some(corner), Some(beside)) = (at(corner, home), at(beside, home)) {
                        next.put(corner, None);
                        next.put(beside, Some((side, ChessPiece::Rook)));
                    }
                }
            }
            _ => {}
        }
        // A rook that has left its corner, or was taken there, castles no more.
        for square in [way.from, way.to] {
            match square {
                0 => next.castles[0][1] = false,
                7 => next.castles[0][0] = false,
                56 => next.castles[1][1] = false,
                63 => next.castles[1][0] = false,
                _ => {}
            }
        }
        next.to_move = side.other();
        (next, takes || piece == ChessPiece::Pawn)
    }

    /// Every move the rules allow, with the position after it.
    fn allowed(&self, takes_only: bool) -> Vec<(ChessMove, Position)> {
        self.ways(takes_only)
            .into_iter()
            .map(|way| (way, self.after(way).0))
            .filter(|(_, next)| !next.is_in_check(self.to_move))
            .collect()
    }

    /// How well whoever is to move stands, in hundredths of a pawn: their pieces against
    /// the other's, and how near the middle those stand.
    fn stands(&self) -> i32 {
        let mut sum = 0;
        for square in 0..64 {
            let Some((side, piece)) = self.on(square) else {
                continue;
            };
            let (column, row) = column_and_row(square);
            let edge = (column.min(SIDE - 1 - column)).min(row.min(SIDE - 1 - row));
            let (ahead, home) = side.ahead();
            let gone = (row - home) * ahead;
            let place = match piece {
                ChessPiece::Pawn => {
                    let is_central = (2..=5).contains(&column);
                    gone * if is_central { 8 } else { 4 }
                }
                ChessPiece::Knight => edge * 14,
                ChessPiece::Bishop => edge * 8 + i32::from(gone > 0) * 8,
                ChessPiece::Rook => i32::from(gone == 6) * 20,
                ChessPiece::Queen => edge * 3,
                // Behind its pawns, away from the middle.
                ChessPiece::King => i32::from(gone == 0 && !(3..=5).contains(&column)) * 25,
            };
            let worth = piece.worth() + place;
            sum += if side == self.to_move { worth } else { -worth };
        }
        sum
    }

    /// Whether neither side has enough left to win with.
    fn is_bare(&self) -> bool {
        let mut small = 0;
        for (_, piece) in self.squares.iter().flatten() {
            match piece {
                ChessPiece::King => {}
                ChessPiece::Knight | ChessPiece::Bishop => small += 1,
                _ => return false,
            }
        }
        small < 2
    }
}

/// Looks a few moves ahead without going on for ever.
struct Thinks {
    /// How many more positions may be looked at.
    left: u32,
}

impl Thinks {
    /// What a position is worth to whoever is to move, when both play as well as this sees.
    /// `most` and `least` are what the two are sure of already.
    fn worth(&mut self, position: &Position, depth: u32, least: i32, most: i32, ply: i32) -> i32 {
        self.left = self.left.saturating_sub(1);
        let mut best = least;
        let takes_only = depth <= TAKES_BEYOND;
        let stands = position.stands();
        if takes_only {
            // Nobody has to take.
            best = best.max(stands);
            if best >= most || depth == 0 {
                return stands;
            }
        }
        if self.left == 0 {
            return stands;
        }
        let mut ways = position.allowed(takes_only);
        if ways.is_empty() {
            return match (takes_only, position.is_in_check(position.to_move)) {
                (true, _) => stands,
                (false, true) => ply - LOST,
                (false, false) => 0,
            };
        }
        sort_ways(position, &mut ways);
        for (_, next) in ways {
            let worth = -self.worth(&next, depth - 1, -most, -best, ply + 1);
            best = best.max(worth);
            if best >= most {
                break;
            }
        }
        best
    }
}

/// Puts the moves that take the most with the least first, which ends the search sooner.
fn sort_ways(position: &Position, ways: &mut [(ChessMove, Position)]) {
    let worth = |square: u8| position.on(square).map_or(0, |(_, piece)| piece.worth());
    ways.sort_by_key(|(way, _)| {
        let taken = worth(way.to);
        let promoted = way.becomes.map_or(0, ChessPiece::worth);
        -(taken * 10 - if taken > 0 { worth(way.from) } else { 0 } + promoted)
    });
}

impl Default for Chess {
    fn default() -> Self {
        Self::new()
    }
}

impl Chess {
    /// A game with every piece where it starts.
    pub fn new() -> Self {
        Self {
            now: Position::start(),
            seen: Vec::new(),
            last: None,
            moves: 0,
        }
    }

    /// Who is to move.
    pub fn to_move(&self) -> ChessSide {
        self.now.to_move
    }

    /// What stands on a square, 0 to 63.
    pub fn on(&self, square: u8) -> Option<(ChessSide, ChessPiece)> {
        self.now.on(square)
    }

    /// The last move that was made.
    pub fn last(&self) -> Option<ChessMove> {
        self.last
    }

    /// How many moves both sides have made.
    pub fn moves(&self) -> u32 {
        self.moves
    }

    /// Every move the rules allow now.
    pub fn allowed(&self) -> Vec<ChessMove> {
        if !matches!(self.state(), ChessState::GoesOn { .. }) {
            return Vec::new();
        }
        let ways = self.now.allowed(false);
        ways.into_iter().map(|(way, _)| way).collect()
    }

    /// Makes a move. Returns whether the rules allow it; if not, nothing changes.
    pub fn play(&mut self, way: ChessMove) -> bool {
        if !self.allowed().contains(&way) {
            return false;
        }
        let (next, starts_anew) = self.now.after(way);
        let was = std::mem::replace(&mut self.now, next);
        if starts_anew {
            self.seen.clear();
        } else {
            self.seen.push(was);
        }
        self.last = Some(way);
        self.moves += 1;
        true
    }

    /// How the game stands.
    pub fn state(&self) -> ChessState {
        let side = self.now.to_move;
        let check = self.now.is_in_check(side);
        if self.now.allowed(false).is_empty() {
            return if check {
                ChessState::Won(side.other())
            } else {
                ChessState::Drawn
            };
        }
        let again = self.seen.iter().filter(|seen| **seen == self.now).count();
        if again + 1 >= TIMES_SEEN_DRAW
            || self.seen.len() as u32 >= QUIET_MOVES_DRAW
            || self.now.is_bare()
        {
            return ChessState::Drawn;
        }
        ChessState::GoesOn { check }
    }

    /// The move somebody makes who looks `depth` moves ahead (at least 1), over at most
    /// `positions` positions, and may be off by `slips` hundredths of a pawn about each.
    /// `None` when the game is over.
    pub fn think(
        &self,
        depth: u32,
        positions: u32,
        slips: f64,
        rng: &mut SeededRng,
    ) -> Option<ChessMove> {
        if !matches!(self.state(), ChessState::GoesOn { .. }) {
            return None;
        }
        let mut ways = self.now.allowed(false);
        sort_ways(&self.now, &mut ways);
        let mut thinks = Thinks {
            left: positions.max(1),
        };
        let slips = slips.max(0.0);
        let mut best: Option<(i32, ChessMove)> = None;
        // Whatever may still be the best once it is off by as much as it can be.
        let margin = slips.ceil() as i32 * 2;
        for (way, next) in ways {
            let sure = best.map_or(-LOST * 2, |(worth, _)| worth - margin);
            let deep = depth.max(1) - 1 + TAKES_BEYOND;
            let seen = self.seen.contains(&next);
            let worth = if seen {
                0
            } else {
                -thinks.worth(&next, deep, -LOST * 2, -sure, 1)
            };
            let off = (rng.range(-1.0, 1.0) * slips) as i32;
            if best.is_none_or(|(most, _)| worth + off > most) {
                best = Some((worth + off, way));
            }
        }
        best.map(|(_, way)| way)
    }

    /// A move in words, such as `knight g1 to f3` or `pawn e4 takes d5`, for the position
    /// before it is made.
    pub fn words(&self, way: ChessMove) -> String {
        let Some((side, piece)) = self.now.on(way.from) else {
            return String::new();
        };
        let (from_column, _) = column_and_row(way.from);
        let (to_column, _) = column_and_row(way.to);
        if piece == ChessPiece::King && (to_column - from_column).abs() == 2 {
            return "castles".to_owned();
        }
        let takes = self.now.on(way.to).is_some_and(|(whose, _)| whose != side)
            || (piece == ChessPiece::Pawn && from_column != to_column);
        let how = if takes { "takes" } else { "to" };
        let mut words = format!(
            "{} {} {how} {}",
            piece.name(),
            square_name(way.from),
            square_name(way.to)
        );
        if let Some(becomes) = way.becomes {
            let _ = write!(words, ", now a {}", becomes.name());
        }
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A position from the first four fields of its usual notation.
    fn position(words: &str) -> Position {
        let mut fields = words.split(' ');
        let mut squares = [None; 64];
        for (down, line) in fields.next().unwrap().split('/').enumerate() {
            let mut column = 0;
            for letter in line.chars() {
                if let Some(empty) = letter.to_digit(10) {
                    column += empty as usize;
                    continue;
                }
                let piece = match letter.to_ascii_lowercase() {
                    'p' => ChessPiece::Pawn,
                    'n' => ChessPiece::Knight,
                    'b' => ChessPiece::Bishop,
                    'r' => ChessPiece::Rook,
                    'q' => ChessPiece::Queen,
                    _ => ChessPiece::King,
                };
                let side = if letter.is_uppercase() {
                    ChessSide::White
                } else {
                    ChessSide::Black
                };
                squares[(7 - down) * 8 + column] = Some((side, piece));
                column += 1;
            }
        }
        let to_move = if fields.next() == Some("w") {
            ChessSide::White
        } else {
            ChessSide::Black
        };
        let castles = fields.next().unwrap();
        let passed = fields.next().and_then(|name| {
            let name = name.as_bytes();
            at(i32::from(name[0]) - 97, i32::from(*name.get(1)?) - 49)
        });
        Position {
            squares,
            to_move,
            castles: [['K', 'Q'], ['k', 'q']].map(|side| side.map(|way| castles.contains(way))),
            passed,
        }
    }

    fn game(words: &str) -> Chess {
        Chess {
            now: position(words),
            ..Chess::new()
        }
    }

    fn count(position: &Position, depth: u32) -> usize {
        let ways = position.allowed(false);
        if depth == 1 {
            return ways.len();
        }
        ways.iter().map(|(_, next)| count(next, depth - 1)).sum()
    }

    /// How many ways there are to play so many moves is known for these positions, which
    /// between them hold every rule.
    #[test]
    fn as_many_moves_are_allowed_as_there_should_be() {
        let castling = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
        let passing = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -";
        let becoming = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -";
        let start = Position::start();
        assert_eq!(
            [1, 2, 3].map(|depth| count(&start, depth)),
            [20, 400, 8_902]
        );
        assert_eq!([1, 2].map(|d| count(&position(castling), d)), [48, 2_039]);
        assert_eq!(
            [1, 2, 3].map(|d| count(&position(passing), d)),
            [14, 191, 2_812]
        );
        assert_eq!(
            [1, 2, 3].map(|d| count(&position(becoming), d)),
            [6, 264, 9_467]
        );
    }

    #[test]
    fn a_king_who_cannot_get_away_has_lost_and_one_who_cannot_move_has_not() {
        let mut fools = Chess::new();
        for (from, to) in [(13, 21), (52, 36), (14, 30), (59, 31)] {
            assert!(fools.play(ChessMove {
                from,
                to,
                becomes: None
            }));
        }
        assert_eq!(fools.state(), ChessState::Won(ChessSide::Black));
        assert!(fools.allowed().is_empty());
        let stale = game("7k/5Q2/6K1/8/8/8/8/8 b - -");
        assert_eq!(stale.state(), ChessState::Drawn);
        let bare = game("7k/8/6K1/8/8/8/3N4/8 b - -");
        assert_eq!(bare.state(), ChessState::Drawn);
    }

    #[test]
    fn the_same_position_three_times_is_a_draw() {
        let mut chess = Chess::new();
        for round in 0..2 {
            assert_eq!(
                chess.state(),
                ChessState::GoesOn { check: false },
                "{round}"
            );
            for (from, to) in [(6, 21), (62, 45), (21, 6), (45, 62)] {
                assert!(chess.play(ChessMove {
                    from,
                    to,
                    becomes: None
                }));
            }
        }
        assert_eq!(chess.state(), ChessState::Drawn);
        assert_eq!(chess.moves(), 8);
    }

    #[test]
    fn whoever_thinks_takes_what_is_free_and_ends_the_game_when_they_can() {
        let mut rng = SeededRng::new(3);
        // A queen that stands there for the taking, and a rook that ends it.
        let free = game("k7/8/8/3q4/4P3/8/8/K7 w - -");
        let way = free.think(2, 4_000, 0.0, &mut rng).unwrap();
        assert_eq!(free.words(way), "pawn e4 takes d5");
        let ends = game("6k1/5ppp/8/8/8/8/8/K3R3 w - -");
        let way = ends.think(2, 4_000, 0.0, &mut rng).unwrap();
        assert_eq!(ends.words(way), "rook e1 to e8");
        let mut over = ends.clone();
        assert!(over.play(way));
        assert_eq!(over.state(), ChessState::Won(ChessSide::White));
        assert_eq!(over.think(2, 4_000, 0.0, &mut rng), None);
        // A pawn on its way becomes a queen.
        let far = game("8/P6k/8/8/8/8/8/K7 w - -");
        let way = far.think(1, 4_000, 0.0, &mut rng).unwrap();
        assert_eq!(far.words(way), "pawn a7 to a8, now a queen");
    }

    #[test]
    fn whoever_looks_further_ahead_wins_from_whoever_slips() {
        let mut won = 0;
        for seed in 0..3 {
            let mut rng = SeededRng::new(seed);
            let mut chess = Chess::new();
            while let ChessState::GoesOn { .. } = chess.state() {
                if chess.moves() > 240 {
                    break;
                }
                let way = match chess.to_move() {
                    ChessSide::White => chess.think(2, 1_500, 5.0, &mut rng),
                    ChessSide::Black => chess.think(1, 300, 400.0, &mut rng),
                };
                assert!(chess.play(way.unwrap()));
            }
            won += u32::from(chess.state() == ChessState::Won(ChessSide::White));
        }
        assert!(won >= 2, "won {won} of 3");
    }

    #[test]
    fn moves_are_told_in_words() {
        let chess = Chess::new();
        let way = |from, to| ChessMove {
            from,
            to,
            becomes: None,
        };
        assert_eq!(chess.words(way(6, 21)), "knight g1 to f3");
        assert_eq!(square_name(63), "h8");
        let castles = game("4k3/8/8/8/8/8/8/R3K2R w KQ -");
        let ways: Vec<String> = castles
            .allowed()
            .into_iter()
            .map(|way| castles.words(way))
            .collect();
        assert_eq!(ways.iter().filter(|way| *way == "castles").count(), 2);
    }
}
