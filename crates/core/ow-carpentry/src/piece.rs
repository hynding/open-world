//! One panel: where on the grid it is, how it lies there, and which one somebody means.

use ow_math::{DVec3, Quat, Vec3};
use std::f64::consts::FRAC_PI_2;

/// How wide and how long a square of the grid is, in metres.
pub const CELL_M: f64 = 2.4;
/// How far one step of the grid is above another, in metres. A wall is two steps high and
/// a ramp goes up one.
pub const STEP_M: f64 = 1.2;
/// How thick a panel is, in metres.
pub const PANEL_THICK_M: f64 = 0.1;
/// What a panel weighs with the posts that hold it, in kilograms.
pub const PANEL_KG: f64 = 35.0;

/// How many steps a wall is high.
const WALL_STEPS: i16 = 2;
/// How far before somebody the square is that they mean, in metres.
const AHEAD_M: f64 = 1.7;
/// How near the edge of a square somebody stands when they mean the one beyond, in metres.
const AT_EDGE_M: f64 = 0.45;
/// Looking up or down further than this means the step above or below, and looking up
/// further than the last means a ceiling, in radians.
const LOOKS_UP_RAD: f64 = 0.2;
const LOOKS_DOWN_RAD: f64 = -0.7;
const LOOKS_OVER_RAD: f64 = 0.55;
/// How far under a step feet may be and still be on it, as a share of a step.
const ON_STEP: f64 = 0.35;

/// What a panel is put up as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PieceKind {
    /// A floor, or a ceiling.
    Floor,
    /// A wall along one edge of a square.
    Wall,
    /// A way up from one step to the next.
    Ramp,
}

/// Every kind, in the order somebody goes through them.
pub const KINDS: [PieceKind; 3] = [PieceKind::Floor, PieceKind::Wall, PieceKind::Ramp];

impl PieceKind {
    /// The kind that comes after this one.
    pub fn next(self) -> Self {
        match self {
            Self::Floor => Self::Wall,
            Self::Wall => Self::Ramp,
            Self::Ramp => Self::Floor,
        }
    }

    /// The word for it with its article, for a line of text.
    pub fn name(self) -> &'static str {
        match self {
            Self::Floor => "a floor",
            Self::Wall => "a wall",
            Self::Ramp => "a ramp",
        }
    }
}

/// One panel on the grid of its structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Piece {
    /// What it is.
    pub kind: PieceKind,
    /// The square it is on: how many to the right of the first and how many ahead.
    pub right: i8,
    /// See `right`.
    pub ahead: i8,
    /// How many steps above the first its lower side is.
    pub up: i8,
    /// A quarter turn to the right for each: the way a ramp goes up, or which edge of its
    /// square a wall is on, 0 being the one ahead. 0 or 1 for a wall and 0 for a floor.
    pub turn: u8,
}

/// How a panel lies: in metres to the right (x), up (y) and backwards (z) of the grid's
/// first corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lies {
    /// Where its middle is, in metres.
    pub middle_m: DVec3,
    /// How it is turned.
    pub turned: Quat,
    /// How large it is before it is turned, in metres: lying flat, with its upper side up.
    pub size_m: Vec3,
}

/// A corner of the grid: squares to the right, squares ahead and steps up.
pub(crate) type Corner = (i16, i16, i16);

impl Piece {
    /// A panel of a kind on a square, with a wall named by the one way there is to name it.
    pub fn new(kind: PieceKind, (right, ahead, up): (i8, i8, i8), turn: u8) -> Self {
        let turn = turn % 4;
        let (right, ahead, turn) = match (kind, turn) {
            (PieceKind::Floor, _) => (right, ahead, 0),
            // The near edge of a square is the far one of the square before it.
            (PieceKind::Wall, 2) => (right, ahead.saturating_sub(1), 0),
            (PieceKind::Wall, 3) => (right.saturating_sub(1), ahead, 1),
            _ => (right, ahead, turn),
        };
        Self {
            kind,
            right,
            ahead,
            up,
            turn,
        }
    }

    /// Its corners on the grid, the lower ones first.
    pub(crate) fn corners(self) -> [Corner; 4] {
        let (r, a, u) = (
            i16::from(self.right),
            i16::from(self.ahead),
            i16::from(self.up),
        );
        match self.kind {
            PieceKind::Floor => [(r, a, u), (r + 1, a, u), (r + 1, a + 1, u), (r, a + 1, u)],
            PieceKind::Wall => {
                let ends = if self.turn == 0 {
                    [(r, a + 1), (r + 1, a + 1)]
                } else {
                    [(r + 1, a), (r + 1, a + 1)]
                };
                let [low, high] = [u, u + WALL_STEPS].map(|up| ends.map(|(r, a)| (r, a, up)));
                [low[0], low[1], high[0], high[1]]
            }
            PieceKind::Ramp => {
                let edges = [
                    [(r, a), (r + 1, a)],
                    [(r, a), (r, a + 1)],
                    [(r, a + 1), (r + 1, a + 1)],
                    [(r + 1, a), (r + 1, a + 1)],
                ];
                let turn = usize::from(self.turn % 4);
                let low = edges[turn].map(|(r, a)| (r, a, u));
                let high = edges[(turn + 2) % 4].map(|(r, a)| (r, a, u + 1));
                [low[0], low[1], high[0], high[1]]
            }
        }
    }

    /// How it lies on its grid.
    pub fn lies(self) -> Lies {
        let corners = self.corners().map(|(right, ahead, up)| {
            DVec3::new(
                f64::from(right) * CELL_M,
                f64::from(up) * STEP_M,
                -f64::from(ahead) * CELL_M,
            )
        });
        let sum = corners.iter().fold(DVec3::ZERO, |sum, at| sum + *at);
        let middle_m = sum * 0.25;
        let turn = -f64::from(self.turn) * FRAC_PI_2;
        let (cell, thick) = (CELL_M as f32, PANEL_THICK_M as f32);
        let under = DVec3::new(0.0, -PANEL_THICK_M * 0.5, 0.0);
        match self.kind {
            // What is walked on has its upper side at the step.
            PieceKind::Floor => Lies {
                middle_m: middle_m + under,
                turned: Quat::IDENTITY,
                size_m: Vec3::new(cell, thick, cell),
            },
            PieceKind::Wall => Lies {
                middle_m,
                // Its boards face whoever put it up.
                turned: Quat::from_rotation_y(turn as f32)
                    * Quat::from_rotation_x(FRAC_PI_2 as f32),
                size_m: Vec3::new(cell, thick, f32::from(WALL_STEPS) * STEP_M as f32),
            },
            PieceKind::Ramp => {
                let rises_rad = (STEP_M / CELL_M).atan();
                Lies {
                    middle_m: middle_m + under,
                    turned: Quat::from_rotation_y(turn as f32)
                        * Quat::from_rotation_x(rises_rad as f32),
                    size_m: Vec3::new(cell, thick, STEP_M.hypot(CELL_M) as f32),
                }
            }
        }
    }

    /// The four bytes it is kept in.
    pub fn to_bytes(self) -> [u8; 4] {
        let kind = match self.kind {
            PieceKind::Floor => 0,
            PieceKind::Wall => 1,
            PieceKind::Ramp => 2,
        };
        let [right, ahead, up] = [self.right, self.ahead, self.up].map(|value| value as u8);
        [kind * 4 + self.turn % 4, right, ahead, up]
    }

    /// The panel that bytes tell of, or `None` when there is no such kind.
    pub fn read([kind, right, ahead, up]: [u8; 4]) -> Option<Self> {
        let turn = kind % 4;
        let kind = *KINDS.get(usize::from(kind / 4))?;
        let at = (right as i8, ahead as i8, up as i8);
        Some(Self::new(kind, at, turn))
    }
}

/// The panel of a kind that somebody means who stands with their feet at `feet_m` on the
/// grid, in metres as in [`Lies`], and looks along `heading_rad`, clockwise from the way
/// ahead on the grid, and up by `pitch_rad`.
pub fn aimed_at(kind: PieceKind, feet_m: DVec3, heading_rad: f64, pitch_rad: f64) -> Piece {
    let turn = (heading_rad / FRAC_PI_2).round().rem_euclid(4.0) as u8;
    let square = |along_m: f64| (along_m / CELL_M).floor();
    let clamped = |value: f64| value.clamp(f64::from(i8::MIN), f64::from(i8::MAX)) as i8;
    let step = (feet_m.y / STEP_M + ON_STEP).floor();
    let (right_m, ahead_m) = (feet_m.x, -feet_m.z);
    let up = |over: f64| {
        clamped(if pitch_rad > LOOKS_OVER_RAD {
            step + f64::from(WALL_STEPS)
        } else if pitch_rad > LOOKS_UP_RAD {
            step + over
        } else if pitch_rad < LOOKS_DOWN_RAD {
            step - over
        } else {
            step
        })
    };
    if kind == PieceKind::Wall {
        // The edge of the square they stand on that they look at, or the one beyond it.
        let (r, a) = (square(right_m), square(ahead_m));
        let (over_right, over_ahead) = (right_m - r * CELL_M, ahead_m - a * CELL_M);
        let left_m = match turn {
            0 => CELL_M - over_ahead,
            1 => CELL_M - over_right,
            2 => over_ahead,
            _ => over_right,
        };
        let further = if left_m < AT_EDGE_M { 1.0 } else { 0.0 };
        let (to_right, to_ahead) = way(turn);
        let at = (
            clamped(r + to_right * further),
            clamped(a + to_ahead * further),
            up(0.0),
        );
        return Piece::new(kind, at, turn);
    }
    let own = (square(right_m), square(ahead_m));
    if kind == PieceKind::Floor && pitch_rad > LOOKS_OVER_RAD {
        // A ceiling over their own head.
        return Piece::new(kind, (clamped(own.0), clamped(own.1), up(1.0)), turn);
    }
    let (sin, cos) = heading_rad.sin_cos();
    let mut meant = (
        square(right_m + sin * AHEAD_M),
        square(ahead_m + cos * AHEAD_M),
    );
    if meant == own {
        let (to_right, to_ahead) = way(turn);
        meant = (own.0 + to_right, own.1 + to_ahead);
    }
    Piece::new(kind, (clamped(meant.0), clamped(meant.1), up(1.0)), turn)
}

/// Squares to the right and ahead for one square in the way of a quarter turn.
fn way(turn: u8) -> (f64, f64) {
    match turn % 4 {
        0 => (0.0, 1.0),
        1 => (1.0, 0.0),
        2 => (0.0, -1.0),
        _ => (-1.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panel_lies_with_its_corners_where_the_grid_says() {
        for kind in KINDS {
            for turn in 0..4 {
                let piece = Piece::new(kind, (2, -3, 1), turn);
                let lies = piece.lies();
                let half = lies.size_m * 0.5;
                for (right, ahead, up) in piece.corners() {
                    let corner = DVec3::new(
                        f64::from(right) * CELL_M,
                        f64::from(up) * STEP_M,
                        -f64::from(ahead) * CELL_M,
                    );
                    let near = [-1.0_f32, 1.0]
                        .into_iter()
                        .flat_map(|x| [-1.0_f32, 1.0].map(|y| (x, y)))
                        .flat_map(|(x, y)| [-1.0_f32, 1.0].map(|z| Vec3::new(x, y, z)))
                        .map(|way| {
                            let out = Vec3::new(way.x * half.x, way.y * half.y, way.z * half.z);
                            (lies.middle_m + (lies.turned * out).as_dvec3()).distance(corner)
                        })
                        .fold(f64::MAX, f64::min);
                    assert!(near < PANEL_THICK_M, "{piece:?} {near}");
                }
                assert_eq!(Piece::read(piece.to_bytes()), Some(piece));
            }
        }
        assert_eq!(Piece::read([200, 0, 0, 0]), None);
    }

    #[test]
    fn a_wall_between_two_squares_is_the_same_from_either_side() {
        let from_here = Piece::new(PieceKind::Wall, (0, 0, 0), 0);
        assert_eq!(from_here, Piece::new(PieceKind::Wall, (0, 1, 0), 2));
        let beside = Piece::new(PieceKind::Wall, (4, 2, 0), 1);
        assert_eq!(beside, Piece::new(PieceKind::Wall, (5, 2, 0), 3));
    }

    #[test]
    fn somebody_means_what_is_before_them() {
        // In the middle of the first square, looking ahead and level.
        let feet = DVec3::new(1.2, 0.05, -1.2);
        let floor = aimed_at(PieceKind::Floor, feet, 0.1, -0.1);
        assert_eq!((floor.right, floor.ahead, floor.up), (0, 1, 0));
        let over = aimed_at(PieceKind::Floor, feet, 0.1, 0.8);
        assert_eq!((over.ahead, over.up), (0, 2));
        let wall = aimed_at(PieceKind::Wall, feet, FRAC_PI_2, 0.0);
        assert_eq!(wall, Piece::new(PieceKind::Wall, (0, 0, 0), 1));
        // At the edge it is the next one.
        let at_edge = DVec3::new(2.2, 0.05, -1.2);
        let wall = aimed_at(PieceKind::Wall, at_edge, FRAC_PI_2, 0.0);
        assert_eq!(wall, Piece::new(PieceKind::Wall, (1, 0, 0), 1));
        // To the left, and one step up.
        let ramp = aimed_at(PieceKind::Ramp, DVec3::new(1.2, 1.2, -1.2), -FRAC_PI_2, 0.0);
        assert_eq!((ramp.right, ramp.ahead, ramp.up, ramp.turn), (-1, 0, 1, 3));
    }

    #[test]
    fn a_ramp_goes_up_the_way_somebody_looks() {
        for turn in 0..4_u8 {
            let lies = Piece::new(PieceKind::Ramp, (0, 0, 0), turn).lies();
            let ahead = lies.turned * Vec3::new(0.0, 0.0, -1.0);
            let (right, forward) = way(turn);
            let along = f64::from(ahead.x) * right - f64::from(ahead.z) * forward;
            assert!(ahead.y > 0.4 && along > 0.8, "{turn}: {ahead:?}");
        }
    }

    #[test]
    fn the_kinds_come_round_again() {
        let mut kind = PieceKind::Floor;
        for _ in KINDS {
            assert!(!kind.name().is_empty());
            kind = kind.next();
        }
        assert_eq!(kind, PieceKind::Floor);
    }
}
