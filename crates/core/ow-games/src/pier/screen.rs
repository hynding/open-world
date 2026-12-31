//! The games on a screen, which is made of a few large coloured cells.

use super::{PierEvent, PierHands, PierStanding};
use ow_math::SeededRng;

/// How many cells a screen has across and down, and in all.
pub const SCREEN_WIDE: usize = 20;
/// How many cells a screen has down.
pub const SCREEN_HIGH: usize = 14;
/// How many cells a screen has in all.
pub const SCREEN_CELLS: usize = SCREEN_WIDE * SCREEN_HIGH;

/// The colour of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ScreenTint {
    /// Unlit.
    #[default]
    Dark,
    /// White.
    White,
    /// Red.
    Red,
    /// Orange.
    Orange,
    /// Yellow.
    Yellow,
    /// Green.
    Green,
    /// The blue of ice.
    Cyan,
    /// Blue.
    Blue,
}

impl ScreenTint {
    /// Every colour, in the order of their numbers.
    pub const ALL: [Self; 8] = [
        Self::Dark,
        Self::White,
        Self::Red,
        Self::Orange,
        Self::Yellow,
        Self::Green,
        Self::Cyan,
        Self::Blue,
    ];
}

/// What a screen shows, row by row from its upper left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Screen(pub [ScreenTint; SCREEN_CELLS]);

/// The digits, three cells wide and five high, a row in three bits from the top.
const DIGITS: [[u8; 5]; 10] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
];

impl Screen {
    /// A dark one.
    pub const DARK: Self = Self([ScreenTint::Dark; SCREEN_CELLS]);

    /// Lights a cell. One that is not on the screen is left out.
    pub fn light(&mut self, across: i32, down: i32, tint: ScreenTint) {
        let on =
            (0..SCREEN_WIDE as i32).contains(&across) && (0..SCREEN_HIGH as i32).contains(&down);
        if on {
            self.0[down as usize * SCREEN_WIDE + across as usize] = tint;
        }
    }

    /// A number in the middle of the screen.
    pub fn number(number: u32) -> Self {
        let mut screen = Self::DARK;
        let digits = number.min(99_999).to_string();
        let mut across = (SCREEN_WIDE as i32 - digits.len() as i32 * 4 + 1) / 2;
        for digit in digits
            .bytes()
            .filter_map(|it| DIGITS.get(usize::from(it.wrapping_sub(b'0'))))
        {
            for (down, row) in (4..).zip(digit) {
                for bit in 0..3 {
                    if row & (4 >> bit) != 0 {
                        screen.light(across + bit, down, ScreenTint::Orange);
                    }
                }
            }
            across += 4;
        }
        screen
    }
}

/// What the wall is made of: how many bricks in a row, how many cells each is wide, and in
/// which rows of the screen they are.
const BRICKS_ACROSS: usize = 10;
const BRICK_WIDE: usize = 2;
const BRICK_ROWS: [(usize, ScreenTint, u32); 4] = [
    (1, ScreenTint::Red, 40),
    (2, ScreenTint::Orange, 30),
    (3, ScreenTint::Yellow, 20),
    (4, ScreenTint::Green, 10),
];
/// The bat: how wide, in which row, and how fast it goes, in cells and cells per second.
const BAT_WIDE: f64 = 4.0;
const BAT_ROW: f64 = 13.0;
const BAT_CELLS_S: f64 = 17.0;
/// How fast the ball goes at first, with each brick more, and at most, in cells per second.
const BALL_CELLS_S: (f64, f64, f64) = (8.0, 0.12, 14.0);
const BALLS: u32 = 3;
/// A ball nobody sends off goes by itself after so long, in seconds.
const GOES_AFTER_S: f64 = 4.0;
const LOOKS_BACK_S: f64 = 1.5;

/// The wall and the ball.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Bricks {
    bricks: [[bool; BRICKS_ACROSS]; 4],
    /// The left end of the bat.
    bat: f64,
    /// The ball and how fast it goes, in cells across and down; at rest on the bat it does
    /// not go.
    ball: (f64, f64),
    goes: Option<(f64, f64)>,
    balls: u32,
    broken: u32,
    score: u32,
    waits_s: f64,
}

impl Default for Bricks {
    fn default() -> Self {
        Self {
            bricks: [[true; BRICKS_ACROSS]; 4],
            bat: (SCREEN_WIDE as f64 - BAT_WIDE) * 0.5,
            ball: (SCREEN_WIDE as f64 * 0.5, BAT_ROW - 0.5),
            goes: None,
            balls: BALLS,
            broken: 0,
            score: 0,
            waits_s: 0.0,
        }
    }
}

impl Bricks {
    pub(super) fn step(
        &mut self,
        hands: &PierHands,
        rng: &mut SeededRng,
        dt: f64,
        events: &mut Vec<PierEvent>,
    ) -> bool {
        self.waits_s += dt;
        if self.balls == 0 {
            return self.waits_s < LOOKS_BACK_S;
        }
        let wide = SCREEN_WIDE as f64;
        self.bat = (self.bat + hands.right.clamp(-1.0, 1.0) * BAT_CELLS_S * dt)
            .clamp(0.0, wide - BAT_WIDE);
        let speed = (BALL_CELLS_S.0 + BALL_CELLS_S.1 * f64::from(self.broken)).min(BALL_CELLS_S.2);
        let Some(mut goes) = self.goes else {
            self.ball = (self.bat + BAT_WIDE * 0.5, BAT_ROW - 0.5);
            if hands.presses || self.waits_s > GOES_AFTER_S {
                self.goes = Some((rng.range(-0.6, 0.6) * speed, -0.8 * speed));
                events.push(PierEvent::Blip);
            }
            return true;
        };
        let (from, to) = (
            self.ball,
            (self.ball.0 + goes.0 * dt, self.ball.1 + goes.1 * dt),
        );
        self.ball = to;
        if (to.0 < 0.0 && goes.0 < 0.0) || (to.0 > wide && goes.0 > 0.0) {
            goes.0 = -goes.0;
            events.push(PierEvent::Blip);
        }
        if to.1 < 0.0 && goes.1 < 0.0 {
            goes.1 = -goes.1;
            events.push(PierEvent::Blip);
        }
        if let Some(points) = self.breaks(to) {
            // Off its side when it came in beside it, and off its face otherwise.
            if (from.1.floor() - to.1.floor()).abs() < 0.5 {
                goes.0 = -goes.0;
            } else {
                goes.1 = -goes.1;
            }
            self.score += points;
            self.broken += 1;
            events.push(PierEvent::Scored(points));
            if self.bricks.iter().flatten().all(|stands| !stands) {
                self.bricks = [[true; BRICKS_ACROSS]; 4];
            }
        }
        let on_bat = (self.bat - 0.4..self.bat + BAT_WIDE + 0.4).contains(&to.0);
        if goes.1 > 0.0 && from.1 < BAT_ROW && to.1 >= BAT_ROW - 0.2 && on_bat {
            // The nearer to an end of the bat, the more to that side.
            let off = (to.0 - self.bat) / BAT_WIDE * 2.0 - 1.0;
            let lean = (off * 0.85).clamp(-0.85, 0.85);
            goes = (lean * speed, -(1.0 - lean * lean).sqrt() * speed);
            events.push(PierEvent::Blip);
        }
        self.goes = Some(goes);
        if to.1 > SCREEN_HIGH as f64 + 0.5 {
            self.goes = None;
            self.balls -= 1;
            self.waits_s = 0.0;
            events.push(PierEvent::Lost);
        }
        true
    }

    /// Takes out the brick at a place. Returns what it was worth.
    fn breaks(&mut self, (across, down): (f64, f64)) -> Option<u32> {
        if across < 0.0 || down < 0.0 {
            return None;
        }
        let row = BRICK_ROWS
            .iter()
            .position(|(row, ..)| *row == down as usize)?;
        let brick = self.bricks[row].get_mut(across as usize / BRICK_WIDE)?;
        std::mem::take(brick).then(|| BRICK_ROWS[row].2)
    }

    pub(super) fn standing(&self) -> PierStanding {
        PierStanding {
            left: self.balls,
            score: self.score,
            waits: self.balls == 0,
            ..PierStanding::default()
        }
    }

    /// Whether the ball waits on the bat, and how far to the right of its middle the ball is.
    pub(super) fn ball_off(&self) -> (bool, f64) {
        (self.goes.is_none(), self.ball.0 - self.bat - BAT_WIDE * 0.5)
    }

    pub(super) fn screen(&self) -> Screen {
        let mut screen = Screen::DARK;
        for ((row, tint, _), bricks) in BRICK_ROWS.iter().zip(&self.bricks) {
            for (brick, _) in bricks.iter().enumerate().filter(|(_, stands)| **stands) {
                for cell in 0..BRICK_WIDE {
                    let across = (brick * BRICK_WIDE + cell) as i32;
                    screen.light(across, *row as i32, *tint);
                }
            }
        }
        for cell in 0..BAT_WIDE as i32 {
            screen.light(
                self.bat.round() as i32 + cell,
                BAT_ROW as i32,
                ScreenTint::Cyan,
            );
        }
        let (across, down) = self.ball;
        screen.light(
            across.floor() as i32,
            down.floor() as i32,
            ScreenTint::White,
        );
        // The balls to come.
        for ball in 1..self.balls as i32 {
            screen.light(ball * 2 - 2, 0, ScreenTint::White);
        }
        screen
    }
}

/// How many cells a second the worm goes, at first, with each apple more, and at most.
const WORM_CELLS_S: (f64, f64, f64) = (5.0, 0.22, 11.0);
/// How long it is at first, and how much longer each apple makes it.
const WORM_LONG: usize = 4;
const WORM_GROWS: usize = 2;
const APPLE_POINTS: u32 = 10;
/// A stick pushed less than this turns nothing.
const PUSHED: f64 = 0.4;

/// The worm and its apple.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Worm {
    /// Where it is, from its head on.
    cells: Vec<(i32, i32)>,
    /// Which way it went last, and which way it is to go next.
    went: (i32, i32),
    turns: (i32, i32),
    /// Whether it has set out: it waits for the first push.
    has_begun: bool,
    apple: (i32, i32),
    grows: usize,
    eaten: u32,
    waits_s: f64,
    is_lost: bool,
}

impl Worm {
    pub(super) fn new(rng: &mut SeededRng) -> Self {
        let middle = (SCREEN_WIDE as i32 / 2, SCREEN_HIGH as i32 / 2);
        let mut worm = Self {
            cells: (0..WORM_LONG as i32)
                .map(|back| (middle.0 - back, middle.1))
                .collect(),
            went: (1, 0),
            turns: (1, 0),
            has_begun: false,
            apple: middle,
            grows: 0,
            eaten: 0,
            waits_s: 0.0,
            is_lost: false,
        };
        worm.apple = worm.place_for_apple(rng);
        worm
    }

    fn place_for_apple(&self, rng: &mut SeededRng) -> (i32, i32) {
        let free: Vec<(i32, i32)> = (0..SCREEN_CELLS as i32)
            .map(|cell| (cell % SCREEN_WIDE as i32, cell / SCREEN_WIDE as i32))
            .filter(|cell| !self.cells.contains(cell))
            .collect();
        free.get(rng.index(free.len().max(1)))
            .copied()
            .unwrap_or_default()
    }

    /// Whether the worm would live on that cell.
    pub(super) fn is_free(&self, cell: (i32, i32)) -> bool {
        let on =
            (0..SCREEN_WIDE as i32).contains(&cell.0) && (0..SCREEN_HIGH as i32).contains(&cell.1);
        // Its tail will have gone.
        let body = &self.cells[..self.cells.len() - usize::from(self.grows == 0)];
        on && !body.contains(&cell)
    }

    pub(super) fn head_and_apple(&self) -> ((i32, i32), (i32, i32), (i32, i32)) {
        (self.cells[0], self.apple, self.went)
    }

    pub(super) fn step(
        &mut self,
        hands: &PierHands,
        rng: &mut SeededRng,
        dt: f64,
        events: &mut Vec<PierEvent>,
    ) -> bool {
        /// Nobody waits for ever: it sets out by itself.
        const SETS_OUT_AFTER_S: f64 = 6.0;
        self.waits_s += dt;
        if self.is_lost {
            return self.waits_s < LOOKS_BACK_S;
        }
        let pushed = if hands.right.abs().max(hands.ahead.abs()) < PUSHED {
            None
        } else if hands.right.abs() >= hands.ahead.abs() {
            Some((hands.right.signum() as i32, 0))
        } else {
            Some((0, -hands.ahead.signum() as i32))
        };
        if let Some(turns) = pushed.filter(|to| *to != (-self.went.0, -self.went.1)) {
            self.turns = turns;
        }
        if !self.has_begun {
            self.has_begun = pushed.is_some() || hands.presses || self.waits_s > SETS_OUT_AFTER_S;
            if self.has_begun {
                self.waits_s = 0.0;
            }
            return true;
        }
        let (first, more, most) = WORM_CELLS_S;
        let speed = (first + more * f64::from(self.eaten)).min(most);
        if self.waits_s < 1.0 / speed {
            return true;
        }
        self.waits_s -= 1.0 / speed;
        let head = self.cells[0];
        let to = (head.0 + self.turns.0, head.1 + self.turns.1);
        self.went = self.turns;
        if !self.is_free(to) {
            self.is_lost = true;
            self.waits_s = 0.0;
            events.push(PierEvent::Lost);
            return true;
        }
        self.cells.insert(0, to);
        if self.grows > 0 {
            self.grows -= 1;
        } else {
            self.cells.pop();
        }
        if to == self.apple {
            self.eaten += 1;
            self.grows += WORM_GROWS;
            events.push(PierEvent::Scored(APPLE_POINTS));
            self.apple = self.place_for_apple(rng);
        }
        true
    }

    pub(super) fn standing(&self) -> PierStanding {
        PierStanding {
            left: u32::from(!self.is_lost),
            score: self.eaten * APPLE_POINTS,
            waits: self.is_lost,
            ..PierStanding::default()
        }
    }

    pub(super) fn screen(&self) -> Screen {
        let mut screen = Screen::DARK;
        let body = if self.is_lost {
            ScreenTint::Red
        } else {
            ScreenTint::Green
        };
        for (across, down) in &self.cells {
            screen.light(*across, *down, body);
        }
        screen.light(self.cells[0].0, self.cells[0].1, ScreenTint::Yellow);
        screen.light(self.apple.0, self.apple.1, ScreenTint::White);
        screen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f64 = 1.0 / 60.0;

    fn pushed(right: f64, ahead: f64) -> PierHands {
        PierHands {
            right,
            ahead,
            ..PierHands::default()
        }
    }

    #[test]
    fn a_number_is_written_in_the_middle() {
        let screen = Screen::number(17);
        let lit = |across: usize, down: usize| screen.0[down * SCREEN_WIDE + across];
        // The bar on top of the seven, and nothing at the edge.
        assert_eq!(lit(10, 4), ScreenTint::Orange);
        assert!((0..SCREEN_HIGH).all(|down| lit(0, down) == ScreenTint::Dark));
        assert_ne!(Screen::number(0), Screen::DARK);
    }

    #[test]
    fn a_ball_takes_bricks_out_and_is_lost_beside_the_bat() {
        let mut game = Bricks::default();
        let (mut rng, mut events) = (SeededRng::new(2), Vec::new());
        // The bat stays in the corner, and the ball comes down elsewhere sooner or later.
        while game.step(&pushed(-1.0, 0.0), &mut rng, DT, &mut events) {}
        assert_eq!(
            events.iter().filter(|it| **it == PierEvent::Lost).count(),
            3
        );
        assert!(game.score > 0);
        let stands = game.bricks.iter().flatten().filter(|it| **it).count();
        assert_eq!(stands as u32 + game.broken, 40);
    }

    #[test]
    fn the_worm_grows_with_an_apple_and_ends_at_the_wall() {
        let mut rng = SeededRng::new(2);
        let mut worm = Worm::new(&mut rng);
        worm.apple = (12, 7);
        let mut events = Vec::new();
        while worm.eaten == 0 {
            worm.step(&pushed(1.0, 0.0), &mut rng, DT, &mut events);
        }
        worm.apple = (0, 0);
        // It cannot turn back into itself.
        worm.step(&pushed(-1.0, 0.0), &mut rng, DT, &mut events);
        assert_eq!(worm.turns, (1, 0));
        while worm.step(&pushed(0.0, 1.0), &mut rng, DT, &mut events) {}
        assert_eq!(worm.cells.len(), WORM_LONG + WORM_GROWS);
        assert_eq!(worm.cells[0].1, 0);
        assert_eq!(events.last(), Some(&PierEvent::Lost));
    }
}
